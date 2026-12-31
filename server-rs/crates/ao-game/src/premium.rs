//! D-550: la tienda por créditos. Vende apariencia y comodidad, y colgantes con una mejora chica que sólo
//! cuenta contra criaturas (D-551). Las estadísticas siguen siendo las del equipo de verdad.
//!
//! Los créditos y las compras son de la cuenta y viven en `creditos.db` ([`ao_creditos::Libro`]); qué
//! se vende y a cuánto, en `Dat/Tienda.dat` ([`ao_data::tienda`]). Lo que cada personaje tiene puesto
//! va en su charfile (`[ASPECTOS]`).
//!
//! Un aspecto no toca `Char`: al que lo entiende se le manda aparte
//! ([`PaqueteExtra::Aspecto`]) cómo se ve el personaje, y el `.exe` viejo ve el equipo real. Así
//! ninguna otra parte del juego se entera.
//!
//! Los cambios (cabeza, género, nombre) se cobran primero y se marcan como aplicados después: si el
//! servidor se cae en el medio, se terminan al volver a entrar o al arrancar.

use crate::inv::cuerpo_desnudo;
use crate::send::{console_msg, font, Datos, SendTarget};
use crate::sociales::ahora_unix;
use crate::tcp::ascii_validos;
use crate::world::World;
use ao_creditos::{Bolsillo, Compra, Comprado, Libro, Pedido, COLOR, TODOS};
use ao_data::accounts::normalize_name;
use ao_data::consts::{player_type, race, MAX_BANCOINVENTORY_SLOTS};
use ao_data::tienda::{Efecto, Producto, Tipo};
use ao_protocol::extra::{VERSION_BENEFICIOS, VERSION_COLORES, VERSION_COLORES_TIENDA, VERSION_FOTO_ELEGIDA, VERSION_JINETE, VERSION_PREMIUM, VERSION_TIENDA};
use ao_protocol::tienda::{self as pt, tinte};
use ao_protocol::PaqueteExtra;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// `NpcType` del vendedor de la Tienda Legión (libre en los datos de CoverAO).
pub const NPC_TIENDA: i32 = 19;
const DISTANCIA: i32 = 5;
const SEC: &str = "ASPECTOS";
pub(crate) const DIA_S: i64 = 86_400;
/// Hasta cuándo se devuelve un aspecto sin usar.
const DEVOLUCION_S: i64 = DIA_S;
/// Entre dos cambios de cara gratis (D-626).
const ESPERA_CARA_GRATIS_MS: u32 = 10_000;
const CARA_LISTA: &str = "Listo: así te ven todos desde ahora.";
/// Cada cuánto se puede cambiar de nombre, y cuánto queda guardado el viejo para quien lo dejó.
const ENTRE_NOMBRES_S: i64 = 30 * DIA_S;
const NOMBRE_RESERVADO_S: i64 = 90 * DIA_S;
/// Los permisos del staff y los que aprueban ventas van por nombre: sólo los tiene el dueño del personaje.
pub(crate) const NOMBRE_DEL_STAFF: &str = "Ese nombre está reservado.";
/// Lugares para personajes y pestañas de bóveda que se pueden comprar.
const MAX_LUGARES: usize = 5;
const MAX_PESTANIAS: usize = pt::PESTANIAS_BOVEDA as usize - 1;
/// Cada cuánto se copia el libro para el backup, en segundos.
const COPIA_S: u32 = 6 * 3600;
/// Compras que muestra la ventana.
const MAX_COMPRAS: usize = 40;
/// D-626: los créditos que devuelve Premium.
const CREDITOS_POR_SEMANA: i64 = 75;
const SEMANAS_PREMIUM: i64 = 4;
const LARGO_NOMBRE: usize = 20;

/// Por qué no sirve un nombre de personaje nuevo, si no sirve.
pub(crate) fn nombre_invalido(nuevo: &str) -> Option<String> {
    (nuevo.is_empty() || nuevo.len() > LARGO_NOMBRE || !ascii_validos(nuevo) || crate::tcp::nombre_mal_armado(nuevo))
        .then(|| format!("El nombre lleva sólo letras sin acentos y espacios, hasta {LARGO_NOMBRE}."))
}
/// Lo que se aplica al comprarlo (`Tipo::es_cambio`), como queda en el libro.
pub(crate) const CAMBIOS: [&str; 3] = ["Cabeza", "Genero", "Nombre"];

pub(crate) const NO_ANDA: &str = "La tienda no está disponible en este momento.";

/// Estado en memoria del mundo.
#[derive(Default)]
pub struct Premium {
    pub libro: Option<Libro>,
    /// Segundos hasta la próxima copia.
    copia_en: u32,
    /// Los que tienen la tienda abierta (y su nombre, por si el lugar pasó a otro), y cómo les llegó cada producto.
    mirando: Vec<(i16, String, HashMap<i16, u64>)>,
    /// Los dibujos de las caras (`caras.rs`), cabeza y retrato, como viajan.
    pub(crate) caras: std::collections::HashMap<i32, [Vec<u8>; 2]>,
    /// Las fotos que mandó cada cuenta: el día y cuántas (`fotos.rs`).
    pub(crate) fotos_hoy: std::collections::HashMap<String, (i64, u8)>,
    /// Los dibujos que se pusieron y el staff ya sabe: compra y número.
    pub(crate) fotos_avisadas: std::collections::HashSet<(i64, u8)>,
    /// Desfase del reloj, para las pruebas.
    pub desfase_s: i64,
    /// Para las pruebas: el número del próximo cofre, y dónde se corta una entrega (`cofre_legion.rs`).
    pub cofre_numero: Option<(i32, u64)>,
    pub cofre_corte: Option<crate::cofre_legion::CorteCofre>,
}

/// Lo de cada personaje conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoPremium {
    /// El charfile ya se leyó: hay que guardar `puestos`.
    cargado: bool,
    /// Desde cuándo puede volver a cambiarse la cara sin pagar.
    cara_gratis_desde: Option<u32>,
    /// Aspectos de la cuenta, y los que lleva este personaje.
    pub tiene: BTreeSet<i16>,
    pub puestos: Vec<i16>,
    /// D-609: el color de los que no van como se dibujaron, los lleve puestos o no.
    pub colores: BTreeMap<i16, u8>,
    /// Centésimas de punto del colgante que todavía no llegaron a uno.
    resto: i32,
    /// D-656: los manuales de experiencia.
    pub manuales: crate::manuales::Manuales,
    /// D-663: para qué clase mira las armas del cofre (0: la suya).
    pub(crate) cofre_clase: u8,
    /// Lo último que se mandó al área.
    enviado: pt::Aspecto,
}

/// Una skin, un conjunto o un color, listo para cobrar.
struct Venta {
    nombre: String,
    tipo: &'static str,
    precio: i32,
}

/// Los colores (un bit por cada uno) que dan los `datos` de una compra (D-639).
fn colores_en(datos: &str) -> u8 {
    if datos == TODOS {
        return tinte::TODOS;
    }
    datos.parse::<usize>().ok().filter(|c| (1..tinte::NOMBRES.len()).contains(c)).map_or(0, |c| 1 << c)
}

/// Lo que la cuenta tiene de más.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Extras {
    lugares: usize,
    pestanias: usize,
    atajos: bool,
}

fn vigentes(compras: &[Compra], tipo: Tipo) -> impl Iterator<Item = &Compra> {
    compras.iter().filter(move |c| !c.devuelta && c.tipo == tipo.texto())
}

/// `Colores` de `[ASPECTOS]`: `producto:color`, separados por comas.
pub(crate) fn leer_colores(f: &ProfileFile) -> BTreeMap<i16, u8> {
    let uno = |x: &str| x.split_once(':').and_then(|(p, c)| Some((p.trim().parse().ok()?, c.trim().parse().ok()?)));
    f.get(SEC, "Colores").split(',').filter_map(uno).filter(|&(_, c): &(i16, u8)| (1..tinte::NOMBRES.len()).contains(&(c as usize))).collect()
}

/// `nombre cantidad motivo`: el nombre puede tener espacios, así que manda el primer número.
fn partir_dar(args: &str) -> Option<(String, i64, String)> {
    let p: Vec<&str> = args.split_whitespace().collect();
    let i = p.iter().position(|x| x.parse::<i64>().is_ok())?;
    let (nombre, motivo) = (p[..i].join(" "), p[i + 1..].join(" "));
    (!nombre.is_empty() && !motivo.is_empty()).then(|| (nombre, p[i].parse().unwrap_or(0), motivo))
}

impl World {
    // ------------------------------------------------------------------ el libro

    /// Al arrancar: abre el libro y termina los cambios de nombre que quedaron a medias.
    pub fn premium_abrir(&mut self) {
        if !self.opts.premium || self.en_battle() {
            return;
        }
        let p = self.paths.save("creditos.db");
        match self.premium_desde_copia(&p) {
            Ok(true) => tracing::warn!("Faltaba {}: se empieza desde Dat/creditos-copia.db.", p.display()),
            Ok(false) => {}
            Err(e) => {
                tracing::error!("No se pudo recuperar el libro de créditos desde la copia: {e}. La tienda queda apagada.");
                return;
            }
        }
        match Libro::abrir(&p) {
            Ok(l) => self.premium.libro = Some(l),
            Err(e) => {
                tracing::error!("No se pudo abrir {}: {e}. La tienda queda apagada.", p.display());
                return;
            }
        }
        if let Err(e) = std::fs::create_dir_all(self.paths.save("Fotos")) {
            tracing::error!("No se pudo crear la carpeta Fotos: {e}");
        }
        for c in self.con_libro(|l| l.pendientes(&["Nombre"])).unwrap_or_default() {
            self.premium_terminar_nombre(&c);
        }
        self.cofre_revisar();
        // Después de los nombres: borra los dibujos de quien ya no está en la cuenta.
        self.fotos_limpiar();
    }

    /// D-647: el respaldo trae `Dat/creditos-copia.db` y no el libro. Con uno vacío se perdería todo, y al primer segundo también la copia.
    pub(crate) fn premium_desde_copia(&self, libro: &std::path::Path) -> std::io::Result<bool> {
        let copia = self.paths.save("Dat/creditos-copia.db");
        if libro.exists() || !copia.is_file() {
            return Ok(false);
        }
        // Los de un libro que ya no está: SQLite se los aplicaría a éste.
        for resto in ["creditos.db-wal", "creditos.db-shm"] {
            let _ = std::fs::remove_file(self.paths.save(resto));
        }
        let tmp = libro.with_extension("recuperando");
        std::fs::copy(&copia, &tmp)?;
        std::fs::rename(&tmp, libro)?;
        Ok(true)
    }

    /// Usa el libro. Un error queda en el log y devuelve `None`.
    pub(crate) fn con_libro<T>(&mut self, f: impl FnOnce(&mut Libro) -> ao_creditos::Res<T>) -> Option<T> {
        let l = self.premium.libro.as_mut()?;
        match f(l) {
            Ok(v) => Some(v),
            Err(e) => {
                tracing::error!("Libro de créditos: {e}");
                None
            }
        }
    }

    pub(crate) fn premium_ahora(&self) -> i64 {
        ahora_unix() + self.premium.desfase_s
    }

    /// El día en la hora del servidor.
    pub(crate) fn premium_dia(&self) -> i64 {
        (self.premium_ahora() + self.opts.utc_offset_secs).div_euclid(DIA_S)
    }

    pub(crate) fn cuenta_de_usuario(&self, ui: i16) -> String {
        normalize_name(&self.users[ui as usize].account)
    }

    fn entiende_tienda(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_TIENDA
    }

    fn entiende_colores(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_COLORES
    }

    fn entiende_beneficios(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_BENEFICIOS
    }

    fn compras_de(&mut self, cuenta: &str) -> Vec<Compra> {
        self.con_libro(|l| l.compras(cuenta)).unwrap_or_default()
    }

    fn extras_de(&mut self, cuenta: &str) -> Extras {
        let c = self.compras_de(cuenta);
        Extras {
            lugares: vigentes(&c, Tipo::Lugar).count().min(MAX_LUGARES),
            pestanias: vigentes(&c, Tipo::Boveda).count().min(MAX_PESTANIAS),
            atajos: vigentes(&c, Tipo::Atajos).count() > 0,
        }
    }

    /// D-585: ¿la cuenta compró las listas de compras?
    pub(crate) fn tiene_listas_de_compras(&mut self, ui: i16) -> bool {
        let cuenta = self.cuenta_de_usuario(ui);
        self.extras_de(&cuenta).atajos
    }

    /// Las casillas de bóveda de cada personaje de la cuenta.
    pub(crate) fn casillas_de_boveda(&mut self, cuenta: &str) -> usize {
        MAX_BANCOINVENTORY_SLOTS as usize * (1 + self.extras_de(cuenta).pestanias)
    }

    /// D-545 y D-550: los personajes que entran en la cuenta (0: sin tope).
    pub(crate) fn tope_personajes(&mut self, cuenta: &str) -> usize {
        match self.opts.max_personajes_cuenta {
            0 => 0,
            n => n + self.extras_de(&normalize_name(cuenta)).lugares,
        }
    }

    // ------------------------------------------------------------------ Premium y las caras (D-626)

    /// Lo que cuesta suelta una cara de ese nivel. `None`: no se vende, así que la elige cualquiera.
    fn precio_de_cara(&self, nivel: u8) -> Option<i32> {
        let dia = self.premium_dia();
        self.premium.libro.as_ref()?;
        self.data.tienda.productos.iter().find(|p| p.tipo == Tipo::Cabeza && p.clase == nivel && p.se_vende(dia)).map(|p| p.precio_hoy(dia))
    }

    /// Por qué no puede crear un personaje con esa cara. `None`: puede.
    pub(crate) fn cara_reservada(&mut self, cuenta: &str, cabeza: i16) -> Option<&'static str> {
        let nivel = pt::nivel_de_cara(cabeza);
        if nivel == pt::nivel_cara::LIBRE || self.precio_de_cara(nivel).is_none() {
            return None;
        }
        if nivel == pt::nivel_cara::TIENDA {
            return Some("Esa cara se compra en la Tienda Legión: creá el personaje con otra y cambiala desde adentro.");
        }
        let compras = self.compras_de(&normalize_name(cuenta));
        (premium_hasta(&compras) <= self.premium_ahora()).then_some("Esa cara es de Premium. Elegí otra, o comprala en la Tienda Legión desde adentro.")
    }

    /// Los créditos de regalo de cada semana de Premium que ya empezó. Se puede repetir: cada semana se da una vez.
    fn premium_semanas(&mut self, cuenta: &str) {
        let ahora = self.premium_ahora();
        let compras = self.compras_de(cuenta);
        for (id, desde) in premiums(&compras) {
            // D-663: si se pagó con créditos comprados, éstos también lo son. Si no, pasando por Premium servirían para abrir cofres.
            let comprado = compras.iter().any(|c| c.id == id && c.pagado.comprados > 0);
            let bolsillo = if comprado { Bolsillo::Comprados } else { Bolsillo::Regalo };
            for k in 0..SEMANAS_PREMIUM {
                if desde + k * 7 * DIA_S <= ahora {
                    let referencia = format!("premium-{id}-{k}");
                    self.con_libro(|l| l.acreditar(cuenta, bolsillo, CREDITOS_POR_SEMANA, "premium", "Créditos de Premium", "premium", Some(&referencia), ahora));
                }
            }
        }
    }

    /// Le dice al cliente lo que su cuenta tiene de más: en la pantalla de personajes, al entrar y al
    /// comprar.
    pub(crate) fn write_beneficios(&mut self, ui: i16, cuenta: &str) {
        if self.premium.libro.is_none() || !self.entiende_beneficios(ui) {
            return;
        }
        let e = self.extras_de(cuenta);
        let p = PaqueteExtra::Beneficios {
            personajes: self.tope_personajes(cuenta).min(u8::MAX as usize) as u8,
            boveda: pt::LUGARES_PESTANIA * (1 + e.pestanias as u8),
            atajos: if e.atajos { pt::LISTAS_COMPRAS } else { 1 },
        };
        self.write_raw(ui, &p.bytes());
        let (cara_premium, cara_tienda) = (self.precio_de_cara(pt::nivel_cara::PREMIUM), self.precio_de_cara(pt::nivel_cara::TIENDA));
        if self.users[ui as usize].cliente_nuevo_version >= VERSION_PREMIUM && (cara_premium.is_some() || cara_tienda.is_some()) {
            let queda = premium_hasta(&self.compras_de(cuenta)) - self.premium_ahora();
            let p = PaqueteExtra::Premium {
                horas: (queda.max(0) as u64).div_ceil(3600).min(i32::MAX as u64) as i32,
                cara_premium: cara_premium.unwrap_or(0),
                cara_tienda: cara_tienda.unwrap_or(0),
            };
            self.write_raw(ui, &p.bytes());
        }
    }

    // ------------------------------------------------------------------ entrar y guardar

    /// Con el charfile leído y antes de aparecer en el mapa: lo que tiene la cuenta y lo que este
    /// personaje lleva puesto.
    pub(crate) fn premium_al_entrar(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        u.premium = EstadoPremium::default();
        u.banco_invent.max_slots = MAX_BANCOINVENTORY_SLOTS;
        u.cara = Default::default();
        let nombre = u.name.clone();
        self.premium.mirando.retain(|m| m.0 != ui);
        if self.premium.libro.is_none() {
            return;
        }
        let cuenta = self.cuenta_de_usuario(ui);
        self.premium_semanas(&cuenta);
        let compras = self.compras_de(&cuenta);
        let tiene = self.aspectos_de(&compras);
        let f = ProfileFile::load(&self.paths.charfile(&nombre));
        let puestos = f.get(SEC, "Puestos").split(',').filter_map(|x| x.trim().parse().ok()).filter(|p| tiene.contains(p)).collect();
        let mut colores = leer_colores(&f);
        colores.retain(|&p, &mut c| tiene.contains(&p) && self.colores_de(&compras, p) & (1 << c) != 0);
        self.users[ui as usize].premium = EstadoPremium { cargado: true, tiene, puestos, colores, manuales: crate::manuales::Manuales::leer(&f), ..Default::default() };
        if self.entiende_beneficios(ui) {
            let p = vigentes(&compras, Tipo::Boveda).count().min(MAX_PESTANIAS) as u8;
            self.users[ui as usize].banco_invent.max_slots = MAX_BANCOINVENTORY_SLOTS * (1 + p);
        }
        self.write_beneficios(ui, &cuenta);
        let puesto = self.aspecto_de(ui);
        self.users[ui as usize].premium.enviado = puesto;
        self.cara_al_entrar(ui, &f);
    }

    /// Al terminar de entrar: aplica un cambio de cabeza o de género que se cobró y quedó sin hacer.
    pub(crate) fn premium_terminar_cambios(&mut self, ui: i16) -> VbResult<()> {
        let (cuenta, nombre) = (self.cuenta_de_usuario(ui), self.users[ui as usize].name.clone());
        for c in self.con_libro(|l| l.pendientes(&CAMBIOS[..2])).unwrap_or_default() {
            if c.cuenta == cuenta && c.personaje.eq_ignore_ascii_case(&nombre) {
                self.premium_cabeza(ui, &c.datos)?;
                self.con_libro(|l| l.marcar_usada(c.id));
            }
        }
        self.manual_al_entrar(ui);
        self.cofre_al_entrar(ui);
        Ok(())
    }

    /// Después de `SaveUser`: `[ASPECTOS]` y `[CARA]` en el charfile.
    pub(crate) fn guardar_premium(&self, ui: i16, path: &std::path::Path) {
        let e = &self.users[ui as usize].premium;
        if !e.cargado {
            return;
        }
        let mut f = ProfileFile::load(path);
        let v = e.puestos.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(",");
        let c = e.colores.iter().map(|(p, c)| format!("{p}:{c}")).collect::<Vec<_>>().join(",");
        let [m1, m2] = e.manuales.claves();
        let claves = [(SEC, "Puestos", v), (SEC, "Colores", c), m1, m2];
        if !self.guardar_cara(ui, &mut f) && claves.iter().all(|(s, k, v)| f.get(s, k) == *v) {
            return;
        }
        for (s, k, v) in claves {
            f.set(s, k, (!v.is_empty()).then_some(v.as_str()));
        }
        if let Err(err) = f.save(path) {
            tracing::error!("No se pudieron guardar los aspectos de {}: {err}", self.users[ui as usize].name);
        }
    }

    // ------------------------------------------------------------------ aspectos

    /// Los aspectos que dan esas compras.
    pub(crate) fn aspectos_de(&self, compras: &[Compra]) -> BTreeSet<i16> {
        compras
            .iter()
            .filter(|c| !c.devuelta && c.tipo != COLOR)
            .flat_map(|c| self.data.tienda.piezas(c.producto as i16))
            .filter(|&p| self.data.tienda.producto(p).is_some_and(|p| p.tipo.se_pone()))
            .collect()
    }

    /// Los colores del aspecto `id` que son de la cuenta: un bit por cada uno.
    pub(crate) fn colores_de(&self, compras: &[Compra], id: i16) -> u8 {
        let da = |c: &&Compra| if c.tipo == COLOR { c.producto == id as i64 } else { self.data.tienda.piezas(c.producto as i16).contains(&id) };
        compras.iter().filter(|c| !c.devuelta).filter(da).fold(0, |m, c| m | colores_en(&c.datos))
    }

    /// Lo que falta pagar para tener todos los colores de `p`, si ya se tienen los de `tiene`.
    fn precio_de_los_que_faltan(&self, p: &Producto, tiene: u8) -> i32 {
        let (t, faltan) = (&self.data.tienda, (tinte::TODOS & !tiene).count_ones() as i32);
        (faltan * t.precio_color(p)).min(t.precio_colores(p))
    }

    /// Los colores de una skin o de un conjunto, como los ve la cuenta. `o`: su oferta.
    fn colores_ofrecidos(&self, p: &Producto, o: &pt::Producto, compras: &[Compra]) -> Option<pt::Colores> {
        let t = &self.data.tienda;
        let mut c = pt::Colores { producto: p.id, ..Default::default() };
        if p.tipo == Tipo::Conjunto {
            if o.estado == pt::estado::SE_PUEDE {
                let sueltos: i32 = t.piezas(p.id).iter().filter_map(|&x| t.producto(x)).map(|x| self.precio_de_los_que_faltan(x, self.colores_de(compras, x.id))).sum();
                c.todos = o.precio + sueltos.min(t.precio_colores(p));
            }
        } else if p.tipo.es_aspecto() {
            c.tiene = self.colores_de(compras, p.id);
            c.uno = t.precio_color(p);
            c.todos = self.precio_de_los_que_faltan(p, c.tiene) + if o.estado == pt::estado::SE_PUEDE { o.precio } else { 0 };
        } else {
            return None;
        }
        Some(c)
    }

    /// Lo que se compra con `dato`: la skin (o el conjunto) con un color o con todos, o sólo los colores si ya es suya.
    fn venta_de_colores(&self, p: &Producto, o: &pt::Producto, compras: &[Compra], dato: &str) -> Result<Venta, String> {
        let pide = colores_en(dato);
        let c = self.colores_ofrecidos(p, o, compras).filter(|_| pide != 0).ok_or("No se entendió la compra. Volvé a intentarlo.")?;
        let todos = dato == TODOS;
        let nombre = if todos { format!("{} (todos los colores)", p.nombre) } else { format!("{} ({})", p.nombre, tinte::NOMBRES[pide.trailing_zeros() as usize]) };
        if o.estado == pt::estado::SE_PUEDE {
            if !todos && c.uno == 0 {
                return Err("Un conjunto se compra como se dibujó o con todos los colores.".into());
            }
            return Ok(Venta { nombre, tipo: p.tipo.texto(), precio: if todos { c.todos } else { o.precio + c.uno } });
        }
        if o.estado != pt::estado::YA_LO_TIENE || p.tipo == Tipo::Conjunto {
            return Err(o.motivo.clone());
        }
        if pide & !c.tiene == 0 {
            return Err(if todos { "Ya tenés todos sus colores." } else { "Ese color ya es tuyo." }.into());
        }
        Ok(Venta { nombre, tipo: COLOR, precio: if todos { c.todos } else { c.uno.min(c.todos) } })
    }

    /// Los aspectos que compró una cuenta.
    pub(crate) fn aspectos_de_cuenta(&mut self, cuenta: &str) -> BTreeSet<i16> {
        let c = self.compras_de(cuenta);
        self.aspectos_de(&c)
    }

    fn es_raza_baja(&self, ui: i16) -> bool {
        let r = self.users[ui as usize].raza;
        r == race::ENANO as i32 || r == race::GNOMO as i32
    }

    /// Cómo se ve `ui` en lugar de su equipo. Cada pieza sólo vale mientras se está viendo la real: la ropa, ni
    /// muerto, ni en barca, ni montado, ni transformado, ni con esa ranura vacía.
    pub(crate) fn aspecto_de(&self, ui: i16) -> pt::Aspecto {
        let u = &self.users[ui as usize];
        let mut a = pt::Aspecto::default();
        for p in u.premium.puestos.iter().filter_map(|&p| self.data.tienda.producto(p)) {
            let se_ve = |oi: i16, f: &dyn Fn(&ao_data::objs::ObjData) -> bool| oi > 0 && self.obj(oi).is_ok_and(f);
            let (donde, n, oi) = match p.tipo {
                Tipo::Armadura => (&mut a.cuerpo, p.cuerpo[self.es_raza_baja(ui) as usize], u.invent.armour_eqp_obj_index),
                Tipo::Arma => (&mut a.arma, p.arma, u.invent.weapon_eqp_obj_index),
                Tipo::Escudo => (&mut a.escudo, p.escudo, u.invent.escudo_eqp_obj_index),
                Tipo::Casco => (&mut a.casco, p.casco, u.invent.casco_eqp_obj_index),
                // D-633: montado o navegando el cuerpo es el de la montura o el de la barca.
                Tipo::Montura if u.flags.montando == 1 => (&mut a.cuerpo, p.cuerpo[self.es_raza_baja(ui) as usize], u.invent.montura_obj_index),
                Tipo::Barca if u.flags.navegando == 1 && u.flags.muerto == 0 => (&mut a.cuerpo, p.cuerpo[0], u.invent.barco_obj_index),
                _ => continue,
            };
            let puesto = se_ve(oi, &|o| {
                p.tapa(oi, o)
                    && match p.tipo {
                        Tipo::Armadura | Tipo::Montura => o.ropaje == u.ch.body,
                        // Sin `barcas_propias`, la Galera y el Galeón llevan el cuerpo de la Barca.
                        Tipo::Barca => ao_protocol::cuerpos::es_barca(u.ch.body),
                        Tipo::Arma => o.weapon_anim == u.ch.weapon_anim,
                        Tipo::Escudo => o.shield_anim == u.ch.shield_anim,
                        _ => o.casco_anim == u.ch.casco_anim,
                    }
            });
            // El de esa pieza le gana al de todas las de su clase (D-596, D-631).
            if puesto && (*donde == 0 || !p.objetos.is_empty()) {
                *donde = pt::tinte::con(n, u.premium.colores.get(&p.id).copied().unwrap_or(0));
            }
        }
        // D-553: el casco taparía la cara propia. 2 es sin casco.
        if u.ch.casco_anim > 2 && self.cara_sin_casco(ui) {
            a.casco = 2;
        }
        a
    }

    /// D-642: qué ropa se le ve a `ui` arriba de la montura, y la skin que lleva encima. (0, 0) si no va montado.
    pub(crate) fn jinete_de(&self, ui: i16) -> (i16, i16) {
        let u = &self.users[ui as usize];
        // El GM que se hace invisible montado cambia de cuerpo un rato: al volver hay que avisar de nuevo.
        if u.flags.montando != 1 || u.flags.muerto != 0 || !ao_protocol::cuerpos::es_montura(u.ch.body) {
            return (0, 0);
        }
        let oi = u.invent.armour_eqp_obj_index;
        let Some(o) = self.obj(oi).ok().filter(|_| oi > 0) else { return (crate::inv::cuerpo_desnudo(u.genero, u.raza), 0) };
        let mut skin = 0;
        for p in u.premium.puestos.iter().filter_map(|&p| self.data.tienda.producto(p)).filter(|p| p.tipo == Tipo::Armadura && p.tapa(oi, o)) {
            // La de esa pieza le gana a la de todas las de su clase, como en `aspecto_de`.
            if skin == 0 || !p.objetos.is_empty() {
                skin = pt::tinte::con(p.cuerpo[self.es_raza_baja(ui) as usize], u.premium.colores.get(&p.id).copied().unwrap_or(0));
            }
        }
        (o.ropaje, skin)
    }

    fn paquete_jinete(&self, ui: i16, (ropa, aspecto): (i16, i16)) -> Vec<u8> {
        PaqueteExtra::Jinete { char_index: self.users[ui as usize].ch.char_index, ropa, aspecto }.bytes()
    }

    /// Avisa al área si `ui` montó o se cambió la ropa montado.
    pub(crate) fn jinete_revisar(&mut self, ui: i16) {
        if self.users[ui as usize].ch.char_index == 0 {
            return;
        }
        let ahora = self.jinete_de(ui);
        if std::mem::replace(&mut self.users[ui as usize].jinete_enviado, ahora) != ahora && ahora != (0, 0) {
            let b = self.paquete_jinete(ui, ahora);
            self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_JINETE, nuevo: &b, viejo: &[] });
        }
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`.
    pub(crate) fn write_jinete(&mut self, para: i16, ui: i16) {
        let v = &self.users[para as usize];
        let j = self.jinete_de(ui);
        if v.cliente_nuevo && v.cliente_nuevo_version >= VERSION_JINETE && j != (0, 0) {
            let b = self.paquete_jinete(ui, j);
            self.write_raw(para, &b);
        }
    }

    // ------------------------------------------------------------------ colgantes (D-551)

    /// El % del colgante de `efecto` que lleva puesto `ui` (0: no lleva, o no actúa acá).
    fn colgante(&self, ui: i16, efecto: Efecto) -> i32 {
        if ui <= 0 || self.premium.libro.is_none() || self.en_battle() {
            return 0;
        }
        let puestos = &self.users[ui as usize].premium.puestos;
        puestos.iter().filter_map(|&p| self.data.tienda.producto(p)).find(|p| p.efecto == efecto).map_or(0, |p| p.cuanto)
    }

    /// ¿Lleva puesto un colgante de la tienda que da `efecto`?
    pub(crate) fn lleva_colgante(&self, ui: i16, efecto: Efecto) -> bool {
        self.colgante(ui, efecto) > 0
    }

    /// El `por` % de `n`. Lo que no llega a un punto se guarda para la próxima.
    fn parte_del_colgante(&mut self, ui: i16, n: i32, por: i32) -> i32 {
        let resto = &mut self.users[ui as usize].premium.resto;
        let t = n.max(0) as i64 * por as i64 + *resto as i64;
        *resto = (t % 100) as i32;
        (t / 100) as i32
    }

    /// `ui` le sacó `dano` puntos de vida a la criatura `ni`. Contra los jefes no hace nada, ni contra
    /// las mascotas de otro.
    pub(crate) fn colgante_al_danar(&mut self, ui: i16, ni: i16, dano: i32) {
        let n = &self.npcs[ni as usize];
        if dano <= 0 || n.maestro_user != 0 || n.flags.reaparece_min != 0 {
            return;
        }
        let (vida, mana) = (self.colgante(ui, Efecto::Vida), self.colgante(ui, Efecto::Mana));
        if vida > 0 {
            let mas = self.parte_del_colgante(ui, dano, vida);
            let st = &mut self.users[ui as usize].stats;
            if mas > 0 && st.min_hp > 0 && st.min_hp < st.max_hp {
                st.min_hp = st.min_hp.saturating_add(mas as _).min(st.max_hp);
                self.write_update_hp(ui);
            }
        } else if mana > 0 {
            let mas = self.parte_del_colgante(ui, dano, mana);
            let st = &mut self.users[ui as usize].stats;
            if mas > 0 && st.min_hp > 0 && st.min_man < st.max_man {
                st.min_man = st.min_man.saturating_add(mas as _).min(st.max_man);
                let v = st.min_man;
                self.write(ui, &ao_protocol::ServerPacket::UpdateMana { min_man: v });
            }
        }
    }

    /// El oro que le toca a `ui` de una criatura que daba `oro`.
    pub(crate) fn colgante_oro(&mut self, ui: i16, oro: i32) -> i32 {
        match self.colgante(ui, Efecto::Oro) {
            0 => oro,
            por => oro.saturating_add(self.parte_del_colgante(ui, oro, por)),
        }
    }

    /// Cuánto más seguido caen los objetos de lo que mata `ui`, en %.
    pub(crate) fn colgante_botin(&self, ui: i16) -> i32 {
        self.colgante(ui, Efecto::Botin)
    }

    fn paquete_aspecto(&self, ui: i16, aspecto: pt::Aspecto) -> Vec<u8> {
        PaqueteExtra::Aspecto { char_index: self.users[ui as usize].ch.char_index, aspecto }.bytes()
    }

    /// Si `ui` se ve distinto que la última vez, avisa al área. Después de cada `ChangeUserChar`.
    pub(crate) fn aspecto_revisar(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if u.premium.puestos.is_empty() && !u.cara.mia.sin_casco && u.premium.enviado == pt::Aspecto::default() || u.ch.char_index == 0 {
            return;
        }
        let a = self.aspecto_de(ui);
        if a == self.users[ui as usize].premium.enviado {
            return;
        }
        self.users[ui as usize].premium.enviado = a;
        // El que no sabe de colores lo ve como se dibujó.
        let liso = a.partir().0;
        let b = self.paquete_aspecto(ui, liso);
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_TIENDA, nuevo: &b, viejo: &[] });
        if a != liso {
            let b = self.paquete_aspecto(ui, a);
            self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_COLORES, nuevo: &b, viejo: &[] });
        }
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`: su aspecto, si lleva alguno.
    pub(crate) fn write_aspecto(&mut self, para: i16, ui: i16) {
        let u = &self.users[ui as usize];
        if u.premium.puestos.is_empty() && !u.cara.mia.sin_casco || !self.entiende_tienda(para) {
            return;
        }
        let a = self.aspecto_de(ui);
        if a != pt::Aspecto::default() {
            let b = self.paquete_aspecto(ui, if self.entiende_colores(para) { a } else { a.partir().0 });
            self.write_raw(para, &b);
        }
    }

    /// Que la copia del backup se haga dentro de un minuto. Si se restaurara una copia vieja del libro con
    /// personajes nuevos, faltaría lo que estaba en venta (D-565).
    pub(crate) fn premium_copiar_pronto(&mut self) {
        self.premium.copia_en = self.premium.copia_en.min(60);
    }

    /// Una vez por segundo: lo que cambió de aspecto sin pasar por `ChangeUserChar`.
    pub(crate) fn premium_segundo(&mut self) {
        if self.premium.libro.is_some() {
            if self.premium.copia_en == 0 {
                self.premium.copia_en = COPIA_S;
                // En `Dat/`, que el backup diario ya se lleva.
                let p = self.paths.save("Dat/creditos-copia.db");
                self.con_libro(|l| l.copiar(&p));
            }
            self.premium.copia_en -= 1;
            if self.premium.copia_en % 3600 == 0 {
                self.fotos_limpiar();
            }
        }
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged {
                self.aspecto_revisar(ui);
                self.brillo_revisar(ui);
                self.jinete_revisar(ui);
                self.cara_segundo(ui);
                self.manual_segundo(ui);
            }
        }
    }

    // ------------------------------------------------------------------ la ventana

    /// ¿Se puede usar la tienda? Si no, dice por qué.
    fn tienda_atiende(&mut self, ui: i16) -> bool {
        let m = if !self.opts.premium || self.en_battle() {
            crate::sociales::NO_HABILITADO
        } else if !self.entiende_beneficios(ui) {
            "La tienda se usa con el cliente nuevo."
        } else if !self.entiende_tienda(ui) {
            "Salió una versión nueva: cerrá el juego y volvé a abrirlo para usar la tienda."
        } else if self.premium.libro.is_none() {
            NO_ANDA
        } else {
            return true;
        };
        self.info(ui, m);
        false
    }

    /// Clic en el vendedor.
    pub fn tienda_hablar_vendedor(&mut self, ui: i16, ni: i16) {
        if crate::inv::distancia(self.npcs[ni as usize].pos, self.users[ui as usize].pos) > DISTANCIA {
            self.info(ui, "Estás demasiado lejos del vendedor.");
        } else if self.tienda_atiende(ui) {
            self.tienda_mandar(ui, true);
        }
    }

    /// `/TIENDA ...` (`ao_protocol::tienda`).
    pub fn comando_tienda(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.tienda_atiende(ui) {
            return Ok(());
        }
        let (que, resto) = args.split_once(' ').unwrap_or((args, ""));
        let resto = resto.trim();
        let r = match que.to_uppercase().as_str() {
            "COFRE" => {
                self.comando_cofre(ui, resto);
                return Ok(());
            }
            "" | "ABRIR" => {
                self.tienda_mandar(ui, true);
                return Ok(());
            }
            "COMPRAR" => self.tienda_comprar(ui, resto)?,
            // `USAR producto color`; sin el color, el que ya tenía.
            "USAR" => {
                let (id, color) = resto.split_once(' ').unwrap_or((resto, ""));
                self.tienda_poner(ui, id.parse().unwrap_or(0), true, color.trim().parse().ok())
            }
            "SACAR" => self.tienda_poner(ui, resto.parse().unwrap_or(0), false, None),
            "DEVOLVER" => self.tienda_devolver(ui, resto.parse().unwrap_or(0)),
            _ => Err("Comando desconocido.".into()),
        };
        match r {
            Ok(m) if !m.is_empty() => self.write_console_msg(1, ui, &m, font::GUILD),
            Ok(_) => {}
            Err(m) if !m.is_empty() => self.write_show_message_box(ui, &m),
            Err(_) => {}
        }
        // Un cambio de nombre lo dejó en la pantalla de personajes.
        if self.users[ui as usize].flags.user_logged {
            self.tienda_mandar(ui, false);
        }
        Ok(())
    }

    /// Si tiene la tienda abierta, se la manda de nuevo.
    pub(crate) fn tienda_refrescar(&mut self, ui: i16) {
        if self.premium.mirando.iter().any(|m| m.0 == ui && m.1 == self.users[ui as usize].name) {
            self.tienda_mandar(ui, false);
        }
    }

    /// Lo mismo a los otros personajes conectados de la cuenta: cambió el saldo y lo que puede salir del cofre.
    pub(crate) fn tienda_refrescar_a_los_otros(&mut self, ui: i16, cuenta: &str) {
        for o in 1..=self.last_user {
            if o != ui && self.users[o as usize].flags.user_logged && self.cuenta_de_usuario(o) == cuenta {
                self.tienda_refrescar(o);
            }
        }
    }

    fn tienda_mandar(&mut self, ui: i16, abrir: bool) {
        self.tienda_mandar_productos(ui, abrir);
        self.cofre_mandar(ui, None);
    }

    pub(crate) fn tienda_mandar_productos(&mut self, ui: i16, abrir: bool) {
        let cuenta = self.cuenta_de_usuario(ui);
        if abrir {
            self.premium_semanas(&cuenta); // Al que sigue conectado cuando empieza la semana.
        }
        let (Some(saldo), Some(compras)) = (self.con_libro(|l| l.saldo(&cuenta)), self.con_libro(|l| l.compras(&cuenta))) else {
            self.info(ui, NO_ANDA);
            return;
        };
        let (dia, ahora) = (self.premium_dia(), self.premium_ahora());
        let e = &self.users[ui as usize].premium;
        let mut colores = Vec::new();
        let mut productos = Vec::new();
        for p in self.data.tienda.productos.iter().filter(|p| p.se_vende(dia) || e.tiene.contains(&p.id)) {
            let o = self.oferta(ui, p, &compras, dia);
            colores.extend(self.colores_ofrecidos(p, &o, &compras));
            productos.push(o);
        }
        let de_a_poco = self.users[ui as usize].cliente_nuevo_version >= VERSION_COLORES_TIENDA;
        let parcial = self.tienda_lo_nuevo(ui, &mut productos, !abrir && de_a_poco);
        let e = &self.users[ui as usize].premium;
        let acotar = |n: i64| n.clamp(i32::MIN as i64, i32::MAX as i64) as i32;
        let t = pt::Tienda {
            abrir,
            comprados: acotar(saldo.comprados),
            regalo: acotar(saldo.regalo),
            productos,
            mios: e.tiene.iter().map(|&producto| pt::Mio { producto, puesto: e.puestos.contains(&producto) }).collect(),
            compras: compras
                .iter()
                .take(MAX_COMPRAS)
                .map(|c| pt::Compra {
                    id: c.id as i32,
                    fecha: self.premium_fecha(c.cuando),
                    nombre: c.nombre.clone(),
                    personaje: c.personaje.clone(),
                    precio: acotar(c.precio),
                    devuelta: c.devuelta,
                    horas: if self.foto_sin_vuelta(&compras, c).is_some() { 0 } else { horas_para_devolver(c, ahora) },
                })
                .collect(),
        };
        if self.entiende_colores(ui) {
            let c = self.users[ui as usize].premium.colores.iter().map(|(&p, &c)| (p, c)).collect();
            self.write_raw(ui, &PaqueteExtra::Colores(c).bytes());
        }
        if de_a_poco {
            self.write_raw(ui, &PaqueteExtra::ColoresTienda { parcial, colores }.bytes());
        }
        self.write_raw(ui, &PaqueteExtra::Tienda(Box::new(t)).bytes());
    }

    /// Anota qué productos ve `ui`. Si ya los tenía y no se fue ninguno deja sólo los que cambiaron y devuelve `true`: son
    /// cientos y ponerse una skin no cambia casi nada.
    fn tienda_lo_nuevo(&mut self, ui: i16, productos: &mut Vec<pt::Producto>, puede: bool) -> bool {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let como = |p: &pt::Producto| {
            let mut h = DefaultHasher::new();
            p.hash(&mut h);
            h.finish()
        };
        let nombre = self.users[ui as usize].name.clone();
        let ahora: HashMap<i16, u64> = productos.iter().map(|p| (p.id, como(p))).collect();
        let antes = self.premium.mirando.iter().position(|m| m.0 == ui).map(|i| self.premium.mirando.swap_remove(i));
        let antes = antes.filter(|m| puede && m.1 == nombre && m.2.keys().all(|k| ahora.contains_key(k)));
        if let Some(m) = &antes {
            productos.retain(|p| m.2.get(&p.id) != ahora.get(&p.id));
        }
        self.premium.mirando.push((ui, nombre, ahora));
        antes.is_some()
    }

    pub(crate) fn premium_fecha(&self, t: i64) -> String {
        let t = t + self.opts.utc_offset_secs;
        let (_, m, d) = crate::clan::civil_de_dias(t.div_euclid(DIA_S));
        let s = t.rem_euclid(DIA_S);
        format!("{d:02}/{m:02} {:02}:{:02}", s / 3600, s / 60 % 60)
    }

    /// Un producto como lo ve `ui`: cuánto le sale y si lo puede comprar.
    fn oferta(&self, ui: i16, p: &Producto, compras: &[Compra], dia: i64) -> pt::Producto {
        let e = &self.users[ui as usize].premium;
        let t = &self.data.tienda;
        let mut precio = p.precio_hoy(dia);
        let mut antes = if p.en_oferta(dia) { p.precio } else { 0 };
        let premium = premium_hasta(compras) - self.premium_ahora();
        if p.tipo == Tipo::Cabeza && p.clase == pt::nivel_cara::PREMIUM && premium > 0 {
            (precio, antes) = (0, p.precio);
        }
        let mut descripcion = p.descripcion.clone();
        if p.tipo == Tipo::Premium && premium > 0 {
            let dias = (premium as u64).div_ceil(DIA_S as u64);
            let queda = if dias == 1 { "Te queda 1 día".into() } else { format!("Te quedan {dias} días") };
            descripcion += &format!(" {queda}: si lo comprás de nuevo se suman {}.", Tipo::DIAS_PREMIUM);
        }
        let mut no_manual = None;
        if p.tipo == Tipo::Manual {
            let (texto, no) = self.manual_en_tienda(ui, p);
            descripcion += &texto;
            no_manual = no;
        }
        let piezas = if p.tipo.se_pone() || p.tipo == Tipo::Conjunto { t.piezas(p.id) } else { Vec::new() };
        let faltan: Vec<&Producto> = piezas.iter().filter(|x| !e.tiene.contains(x)).filter_map(|&x| t.producto(x)).collect();
        if p.tipo == Tipo::Conjunto && faltan.len() < piezas.len() {
            // El que ya tiene piezas no las paga dos veces.
            let sueltas: i32 = faltan.iter().map(|x| x.precio_hoy(dia)).sum();
            if sueltas < precio {
                (precio, antes) = (sueltas, 0);
            }
        }
        let tengo = |tipo| vigentes(compras, tipo).count();
        let (estado, motivo) = if !p.se_vende(dia) {
            (pt::estado::YA_LO_TIENE, "Ya no se vende, y es tuyo.".to_string())
        } else if !piezas.is_empty() && faltan.is_empty() {
            (pt::estado::YA_LO_TIENE, "Ya es de tu cuenta.".into())
        } else {
            match p.tipo {
                Tipo::Atajos if tengo(Tipo::Atajos) > 0 => (pt::estado::YA_LO_TIENE, "Ya es de tu cuenta.".into()),
                Tipo::Boveda if tengo(Tipo::Boveda) >= MAX_PESTANIAS => (pt::estado::YA_LO_TIENE, "Ya tenés todas las pestañas.".into()),
                Tipo::Lugar if tengo(Tipo::Lugar) >= MAX_LUGARES => (pt::estado::YA_LO_TIENE, "Ya tenés todos los lugares.".into()),
                Tipo::Foto if self.foto_sin_hacer(compras, &self.users[ui as usize].name).is_some() => {
                    let m = if self.hay_servicio_de_fotos() { "Ya la compraste: mandá tu foto." } else { "Ya la compraste: pasale la foto a alguien del staff para que te la haga." };
                    (pt::estado::NO, m.into())
                }
                Tipo::Foto if self.foto_le_quedan(compras, &self.users[ui as usize].name) > 0 => {
                    let m = if self.users[ui as usize].cliente_nuevo_version >= VERSION_FOTO_ELEGIDA {
                        "Todavía te quedan dibujos de la que compraste: usalos antes de comprar otra."
                    } else {
                        "Te quedan dibujos de la que compraste. Para usarlos, cerrá el juego y volvé a abrirlo, así se actualiza."
                    };
                    (pt::estado::NO, m.into())
                }
                Tipo::Lugar if self.opts.max_personajes_cuenta == 0 => (pt::estado::NO, "Acá no hay límite de personajes.".into()),
                _ => no_manual.map_or((pt::estado::SE_PUEDE, String::new()), |m| (pt::estado::NO, m)),
            }
        };
        let mut aspecto = pt::Aspecto::default();
        let clase = if piezas.len() == 1 || p.tipo == Tipo::Cabeza { p.clase } else { 0 };
        for x in piezas.iter().filter_map(|&x| t.producto(x)) {
            match x.tipo {
                Tipo::Armadura | Tipo::Montura => aspecto.cuerpo = x.cuerpo[self.es_raza_baja(ui) as usize],
                Tipo::Barca => aspecto.cuerpo = x.cuerpo[0],
                Tipo::Arma if aspecto.arma == 0 => aspecto.arma = x.arma,
                Tipo::Escudo => aspecto.escudo = x.escudo,
                Tipo::Casco => aspecto.casco = x.casco,
                _ => {}
            }
        }
        pt::Producto {
            id: p.id,
            tipo: p.tipo as u8,
            nombre: p.nombre.clone(),
            descripcion,
            precio,
            antes,
            icono: p.icono,
            destacado: p.destacado,
            dias: p.hasta.map_or(-1, |h| (h - dia).clamp(0, i16::MAX as i64) as i16),
            aspecto,
            clase,
            sobre: p.objetos.iter().filter_map(|&o| self.obj(o).ok()).map(|o| o.name.clone()).collect(),
            incluye: p.incluye.clone(),
            estado,
            motivo,
        }
    }

    // ------------------------------------------------------------------ comprar

    /// `COMPRAR producto pedido precio [dato]`. `Err`: por qué no.
    fn tienda_comprar(&mut self, ui: i16, args: &str) -> VbResult<Result<String, String>> {
        let mut a = args.splitn(4, ' ');
        let id: i16 = a.next().and_then(|x| x.parse().ok()).unwrap_or(0);
        let pedido = a.next().unwrap_or("").to_string();
        let visto: i32 = a.next().and_then(|x| x.parse().ok()).unwrap_or(-1);
        let dato = a.next().unwrap_or("").trim().to_string();
        if !(8..=40).contains(&pedido.len()) || !pedido.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Ok(Err("No se entendió la compra. Volvé a intentarlo.".into()));
        }
        let cuenta = self.cuenta_de_usuario(ui);
        let (dia, ahora) = (self.premium_dia(), self.premium_ahora());
        let Some(compras) = self.con_libro(|l| l.compras(&cuenta)) else { return Ok(Err(NO_ANDA.into())) };
        // De una skin que ya no se vende, el que la tiene puede comprar los colores.
        let suya = !dato.is_empty() && self.users[ui as usize].premium.tiene.contains(&id);
        let Some(p) = self.data.tienda.producto(id).filter(|p| p.se_vende(dia) || suya).cloned() else {
            return Ok(Err("Eso ya no está a la venta.".into()));
        };
        let o = self.oferta(ui, &p, &compras, dia);
        let venta = if (p.tipo.es_aspecto() || p.tipo == Tipo::Conjunto) && !dato.is_empty() {
            match self.venta_de_colores(&p, &o, &compras, &dato) {
                Ok(v) => v,
                Err(m) => return Ok(Err(m)),
            }
        } else if o.estado != pt::estado::SE_PUEDE {
            return Ok(Err(o.motivo));
        } else {
            Venta { nombre: p.nombre.clone(), tipo: p.tipo.texto(), precio: o.precio }
        };
        if venta.precio != visto {
            return Ok(Err(format!("El precio cambió: ahora sale {} créditos. Fijate y volvé a intentarlo.", venta.precio)));
        }
        if let Err(m) = self.premium_revisar_dato(ui, &p, &dato) {
            return Ok(Err(m));
        }
        if o.precio == 0 && p.tipo == Tipo::Cabeza {
            // Gratis con Premium: no es una compra. Con una espera, porque cada cambio guarda el personaje.
            let ahora = self.get_tick_count();
            let falta = self.users[ui as usize].premium.cara_gratis_desde.map_or(0, |t| t.wrapping_sub(ahora) as i32);
            if falta > 0 {
                return Ok(Err(format!("Esperá {} segundos para volver a cambiarla.", (falta as u32).div_ceil(1000))));
            }
            self.premium_cabeza(ui, &dato)?;
            self.cara_usar(ui, false);
            self.users[ui as usize].premium.cara_gratis_desde = Some(ahora.wrapping_add(ESPERA_CARA_GRATIS_MS));
            return Ok(Ok(CARA_LISTA.into()));
        }
        let nombre = self.users[ui as usize].name.clone();
        let hecho = self.con_libro(|l| {
            l.comprar(
                &Pedido {
                    cuenta: &cuenta,
                    personaje: &nombre,
                    producto: id as i64,
                    nombre: &venta.nombre,
                    tipo: venta.tipo,
                    precio: venta.precio as i64,
                    pedido: &pedido,
                    datos: &dato,
                },
                ahora,
            )
        });
        let compra = match hecho {
            None => return Ok(Err("No se pudo hacer la compra y no se cobró nada. Probá más tarde.".into())),
            Some(Comprado::SinSaldo) => return Ok(Err("No te alcanzan los créditos.".into())),
            Some(Comprado::Repetida(_)) => return Ok(Ok("Esa compra ya estaba hecha: no se cobró de nuevo.".into())),
            Some(Comprado::Hecha(id)) => id,
        };
        self.premium_log(&format!("{cuenta} ({nombre}) compró {} por {} créditos, compra {compra} {dato}", venta.nombre, venta.precio));
        let m = match p.tipo {
            Tipo::Cabeza | Tipo::Genero => {
                self.premium_cabeza(ui, &dato)?;
                self.con_libro(|l| l.marcar_usada(compra));
                // La que eligió recién se tiene que ver.
                self.cara_usar(ui, false);
                CARA_LISTA
            }
            Tipo::Nombre => {
                self.premium_cambiar_nombre(ui, compra);
                return Ok(Ok(String::new()));
            }
            Tipo::Foto => {
                self.write_foto(ui, "");
                if self.hay_servicio_de_fotos() {
                    "Listo: ya podés mandar tu foto desde la Tienda Legión, en Tu cara."
                } else {
                    self.cara_comprada(&cuenta, &nombre);
                    "Pasale a alguien del staff una foto tuya de frente. Cuando esté lista te avisamos y te ven así todos."
                }
            }
            Tipo::Boveda => {
                self.users[ui as usize].banco_invent.max_slots += MAX_BANCOINVENTORY_SLOTS;
                self.write_beneficios(ui, &cuenta);
                "Listo: tu bóveda tiene una pestaña más, y la tienen todos los personajes de tu cuenta."
            }
            Tipo::Manual => {
                self.manual_aplicar(ui, compra, true, (p.cuanto, p.horas));
                if let Some((por, _)) = self.users[ui as usize].premium.manuales.en_uso().filter(|m| m.0 > p.cuanto) {
                    return Ok(Ok(format!("Listo: empieza cuando se termine el de +{por} %, que suma más.")));
                }
                "Listo: suma desde la próxima criatura, y el tiempo corre sólo mientras cazás."
            }
            Tipo::Premium => {
                self.premium_semanas(&cuenta);
                self.write_beneficios(ui, &cuenta);
                "Listo: ya tenés Premium en toda la cuenta."
            }
            Tipo::Lugar | Tipo::Atajos => {
                self.write_beneficios(ui, &cuenta);
                if p.tipo == Tipo::Lugar { "Listo: tenés lugar para un personaje más." } else { "Listo: tenés tres listas de compras más grandes en el Proveedor." }
            }
            _ => {
                self.premium_recargar(&cuenta);
                self.tienda_refrescar_a_los_otros(ui, &cuenta);
                if venta.tipo == COLOR { "Listo: ya lo podés elegir cuando te la pongas." } else { "Listo: ya es de tu cuenta. Ponételo desde Mis cosas." }
            }
        };
        Ok(Ok(format!("{} ({} créditos). {m}", venta.nombre, venta.precio)))
    }

    /// Vuelve a leer lo que tienen los personajes conectados de la cuenta (dos a la vez, si se puede).
    pub(crate) fn premium_recargar(&mut self, cuenta: &str) {
        let compras = self.compras_de(cuenta);
        let tiene = self.aspectos_de(&compras);
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged && self.users[ui as usize].premium.cargado && self.cuenta_de_usuario(ui) == cuenta {
                let mut colores = std::mem::take(&mut self.users[ui as usize].premium.colores);
                colores.retain(|&p, &mut c| tiene.contains(&p) && self.colores_de(&compras, p) & (1 << c) != 0);
                let e = &mut self.users[ui as usize].premium;
                e.puestos.retain(|p| tiene.contains(p));
                e.colores = colores;
                e.tiene = tiene.clone();
                self.aspecto_revisar(ui);
            }
        }
    }

    /// Lo que hay que elegir antes de pagar, y si se puede ahora.
    fn premium_revisar_dato(&mut self, ui: i16, p: &Producto, dato: &str) -> Result<(), String> {
        let tipo = p.tipo;
        if !tipo.es_cambio() {
            return Ok(());
        }
        let u = &self.users[ui as usize];
        let f = &u.flags;
        if f.muerto == 1 {
            return Err("¡¡Estás muerto!!".into());
        }
        if f.navegando == 1 || f.montando == 1 || f.metamorfosis == 1 {
            return Err("Hacelo a pie y sin estar transformado.".into());
        }
        let (raza, genero, clase) = (u.raza, u.genero, u.clase);
        match tipo {
            Tipo::Nombre => self.premium_revisar_nombre(ui, dato),
            _ => {
                let g = if tipo == Tipo::Genero { 3 - genero } else { genero };
                let c: i16 = dato.parse().unwrap_or(0);
                if !pt::cabezas_para(raza, g, clase).contains(&c) {
                    Err("Elegí una cabeza de la lista.".into())
                } else if tipo == Tipo::Cabeza && c == u.orig_char.head {
                    Err("Ya tenés esa cabeza.".into())
                } else if tipo == Tipo::Cabeza && p.clase != 0 && p.clase != pt::nivel_de_cara(c) {
                    Err(format!("Esa cara es {}: se compra en otro lugar de la tienda.", pt::clase::nombre(pt::tipo::CABEZA, pt::nivel_de_cara(c))))
                } else if tipo == Tipo::Genero && self.cara_reservada(&self.cuenta_de_usuario(ui), c).is_some() {
                    Err("Esa cara no viene con el cambio de género: elegí otra.".into())
                } else {
                    Ok(())
                }
            }
        }
    }

    // ------------------------------------------------------------------ cabeza y género

    /// Aplica una cabeza comprada, con el género al que pertenece. Se puede repetir.
    fn premium_cabeza(&mut self, ui: i16, dato: &str) -> VbResult<()> {
        let cabeza: i16 = dato.parse().unwrap_or(0);
        let u = &mut self.users[ui as usize];
        let Some(genero) = [1, 2].into_iter().find(|&g| pt::cabezas_para(u.raza, g, u.clase).contains(&cabeza)) else { return Ok(()) };
        u.orig_char.head = cabeza;
        if u.flags.muerto == 0 {
            u.ch.head = cabeza;
        }
        u.genero = genero;
        // Se saca lo que ya no puede usar.
        let inv = &self.users[ui as usize].invent;
        for s in [inv.armour_eqp_slot, inv.casco_eqp_slot, inv.escudo_eqp_slot, inv.weapon_eqp_slot] {
            let oi = if s > 0 { self.users[ui as usize].invent.object[s as usize - 1].obj_index } else { 0 };
            if oi > 0 && !self.sexo_puede_usar_item(ui, oi) {
                self.desequipar(ui, s)?;
            }
        }
        let u = &mut self.users[ui as usize];
        if u.flags.desnudo == 1 && u.flags.muerto == 0 && u.flags.navegando == 0 && u.flags.montando == 0 {
            u.ch.body = cuerpo_desnudo(u.genero, u.raza);
        }
        self.refresh_user_char(ui);
        self.guardar_ahora(ui);
        Ok(())
    }

    /// Guarda al personaje que sigue jugando. D-645: después de dar o recibir algo que del otro lado se escribe en el disco en el momento
    /// (una carta, un lote, el banco de un desconectado), para que un corte no lo duplique ni lo pierda. En la sala de un reto o de un
    /// torneo se guarda donde estaba, como al salir, y con lo que puso: la apuesta sólo existe en memoria.
    pub(crate) fn guardar_ahora(&mut self, ui: i16) {
        let es = |n: &String| n.eq_ignore_ascii_case(&self.users[ui as usize].name);
        let apuesta = self.sociales.reto.as_ref().filter(|r| es(&r.a) || es(&r.b)).map_or(0, |r| r.oro);
        let inscripcion = self.torneos.actual.as_ref().filter(|t| !t.en_curso && t.inscriptos.iter().any(es)).map_or(0, |t| t.inscripcion);
        let u = &mut self.users[ui as usize];
        let (pos, gld) = (u.pos, u.stats.gld);
        if u.flags.en_duelo == 1 || u.flags.en_death == 1 {
            u.pos = u.aux_pos;
        }
        u.stats.gld = gld.saturating_add(apuesta).saturating_add(inscripcion);
        let n = u.name.to_uppercase();
        self.save_user(ui, &n, "", "");
        let u = &mut self.users[ui as usize];
        (u.pos, u.stats.gld) = (pos, gld);
    }

    // ------------------------------------------------------------------ nombre

    fn premium_revisar_nombre(&mut self, ui: i16, nuevo: &str) -> Result<(), String> {
        let u = &self.users[ui as usize];
        let (viejo, cuenta) = (u.name.clone(), self.cuenta_de_usuario(ui));
        let ocupado = u.flags.comerciando || u.counters.saliendo || u.counters.pena > 0 || u.flags.en_duelo == 1 || u.flags.en_death == 1;
        if self.es_gm(ui) {
            return Err("Los permisos del staff van por nombre: un GM no puede cambiárselo.".into());
        }
        if let Some(m) = nombre_invalido(nuevo) {
            return Err(m);
        }
        if nuevo.eq_ignore_ascii_case(&viejo) {
            return Err("Ya te llamás así.".into());
        }
        if ocupado || self.espera_combate_runa(ui) > 0 || !self.en_zona_segura_salir(ui) {
            return Err("El nombre se cambia en una zona segura, sin pelear ni comerciar.".into());
        }
        if self.nombre_del_staff(nuevo) {
            return Err("Ese nombre está reservado.".into());
        }
        if let Some(m) = self.nombre_no_disponible(nuevo, &cuenta) {
            return Err(m);
        }
        let ahora = self.premium_ahora();
        let falta = self.con_libro(|l| l.ultimo_cambio(&viejo)).ok_or(NO_ANDA)?.map_or(0, |t| t + ENTRE_NOMBRES_S - ahora);
        if falta > 0 {
            return Err(format!("Ya cambiaste el nombre hace poco. Podés de nuevo en {} días.", (falta + DIA_S - 1) / DIA_S));
        }
        Ok(())
    }

    /// Un nombre con permisos en `Server.ini`: del staff o de los que aprueban ventas.
    pub(crate) fn nombre_con_permisos(&self, nombre: &str) -> bool {
        self.nombre_del_staff(nombre) || self.mercado_nombrados().iter().any(|n| n.eq_ignore_ascii_case(nombre))
    }

    /// Por qué la cuenta no puede ponerle `nombre` a un personaje (crear uno o cambiárselo).
    pub(crate) fn nombre_no_disponible(&mut self, nombre: &str, cuenta: &str) -> Option<String> {
        if self.paths.charfile(nombre).exists() {
            return Some("Ya existe un personaje con ese nombre.".into());
        }
        if self.nombre_de_battle_ajeno(nombre, cuenta) {
            return Some("Ese nombre lo usa un personaje del Battle de otra cuenta.".into());
        }
        // D-565 y D-613: con ese nombre se aprueban ventas o se es GM; si el personaje no existe, que no lo
        // tome cualquiera.
        if self.nombre_con_permisos(nombre) {
            return Some(NOMBRE_DEL_STAFF.into());
        }
        let desde = self.premium_ahora() - NOMBRE_RESERVADO_S;
        let de = self.con_libro(|l| l.dejado_por(nombre, desde)).flatten()?;
        (de != normalize_name(cuenta)).then(|| "Ese nombre lo dejó otro jugador hace poco y sigue reservado.".into())
    }

    /// Cobrado el cambio de nombre: el personaje sale del juego (así se guarda y nadie más lo tiene en
    /// memoria), se cambia en todos lados y el jugador queda en su lista de personajes.
    fn premium_cambiar_nombre(&mut self, ui: i16, compra: i64) {
        let Some(Some(c)) = self.con_libro(|l| l.compra(compra)) else { return };
        self.cerrar_para_panel(ui);
        let ok = self.premium_terminar_nombre(&c);
        let m = if ok {
            format!("Listo: ahora te llamás {}. Entrá de nuevo con tu personaje.", c.datos)
        } else {
            "No se pudo cambiar el nombre. Tus créditos volvieron a tu cuenta.".into()
        };
        self.write_show_message_box(ui, &m);
        self.volver_al_panel(ui);
    }

    /// Hace el cambio de nombre de una compra con el personaje desconectado. Se puede repetir: lo que
    /// ya estaba hecho queda igual. Si no se puede, devuelve los créditos.
    fn premium_terminar_nombre(&mut self, c: &Compra) -> bool {
        let ahora = self.premium_ahora();
        let (viejo, nuevo) = (c.personaje.as_str(), c.datos.as_str());
        if viejo.eq_ignore_ascii_case(nuevo) {
            // Se cortó justo antes de marcarla: ya estaba todo hecho.
            self.con_libro(|l| l.marcar_usada(c.id));
            return true;
        }
        if let Err(e) = self.renombrar_personaje(&c.cuenta, viejo, nuevo) {
            tracing::error!("Cambio de nombre de {viejo} a {nuevo} (compra {}): {e}", c.id);
            self.con_libro(|l| l.devolver(c.id, "sistema", ahora));
            self.premium_log(&format!("{} no pudo cambiar {viejo} por {nuevo}: se devolvió la compra {}", c.cuenta, c.id));
            return false;
        }
        self.con_libro(|l| l.marcar_usada(c.id));
        self.premium_log(&format!("{}: {viejo} ahora se llama {nuevo}", c.cuenta));
        true
    }

    /// Cambia el nombre de un personaje desconectado en todos lados. Se puede repetir.
    pub(crate) fn renombrar_personaje(&mut self, cuenta: &str, viejo: &str, nuevo: &str) -> std::io::Result<()> {
        let ahora = self.premium_ahora();
        let (de, a) = (self.paths.charfile(viejo), self.paths.charfile(nuevo));
        match (de.is_file(), a.is_file()) {
            (true, false) => {
                self.correo_apartar(nuevo);
                std::fs::rename(&de, &a)?;
            }
            (false, true) => {}
            _ => return Err(std::io::Error::other("no está el personaje o el nombre ya está usado")),
        }
        self.renombrar_en_cuenta(cuenta, viejo, nuevo);
        self.amigos_renombrar(viejo, nuevo);
        self.parejas_renombrar(viejo, nuevo);
        self.correo_renombrar(viejo, nuevo);
        self.casa_renombrar(viejo, nuevo);
        self.subasta_renombrar(viejo, nuevo);
        self.con_libro(|l| l.ventas_renombrar(viejo, nuevo));
        self.buscados_renombrar(viejo, nuevo);
        self.mutes_renombrar(viejo, nuevo);
        self.clan_renombrar(viejo, nuevo);
        self.torneo_renombrar(viejo, nuevo);
        self.con_libro(|l| l.renombrar(cuenta, viejo, nuevo, ahora));
        Ok(())
    }

    fn renombrar_en_cuenta(&self, cuenta: &str, viejo: &str, nuevo: &str) {
        let p = self.paths.account(cuenta);
        let mut f = ProfileFile::load(&p);
        let n: i32 = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
        let suyo = (1..=n).map(|i| format!("PJ{i}")).find(|k| f.get("PJS", k).trim().eq_ignore_ascii_case(viejo));
        if let Some(k) = suyo {
            f.set("PJS", &k, Some(nuevo));
            if let Err(e) = crate::claves::guardar_cuenta(&p, &f) {
                tracing::error!("No se pudo guardar la cuenta {}: {e}", p.display());
            }
        }
    }

    // ------------------------------------------------------------------ mis cosas

    fn tienda_poner(&mut self, ui: i16, id: i16, poner: bool, color: Option<u8>) -> Result<String, String> {
        if !self.users[ui as usize].premium.tiene.contains(&id) {
            return Err("Eso no es de tu cuenta.".into());
        }
        let Some(p) = self.data.tienda.producto(id).cloned() else { return Err(NO_ANDA.into()) };
        let cuenta = self.cuenta_de_usuario(ui);
        let compras = self.compras_de(&cuenta);
        let color = color.filter(|&c| p.tipo.es_aspecto() && (c as usize) < tinte::NOMBRES.len());
        if color.is_some_and(|c| c > 0 && self.colores_de(&compras, id) & (1 << c) == 0) {
            return Err("Ese color todavía no es tuyo. Se compra en la Tienda Legión: si no lo ves ahí, cerrá el juego y volvé a abrirlo para que se actualice.".into());
        }
        let mut puestos = self.users[ui as usize].premium.puestos.clone();
        // Uno por lugar y por pieza (D-586, D-596): cada arma, la armadura y la túnica, cada una con el suyo.
        puestos.retain(|&x| {
            x != id && self.data.tienda.producto(x).is_some_and(|o| !poner || !p.choca(o))
        });
        if poner {
            puestos.push(id);
            // De un color comprado aparte, sólo si es el que se puso.
            let lleva = color.or(self.users[ui as usize].premium.colores.get(&id).copied()).unwrap_or(0);
            for c in compras.iter().filter(|c| !c.devuelta && !c.usada) {
                let usa = c.tipo != COLOR || lleva > 0 && colores_en(&c.datos) & (1 << lleva) != 0;
                if usa && self.data.tienda.piezas(c.producto as i16).contains(&id) {
                    self.con_libro(|l| l.marcar_usada(c.id));
                }
            }
        }
        let e = &mut self.users[ui as usize].premium;
        e.puestos = puestos;
        match color {
            Some(0) => {
                e.colores.remove(&id);
            }
            Some(c) => {
                e.colores.insert(id, c);
            }
            None => {}
        }
        self.aspecto_revisar(ui);
        Ok(String::new())
    }

    pub(crate) fn tienda_devolver(&mut self, ui: i16, id: i64) -> Result<String, String> {
        let (cuenta, ahora) = (self.cuenta_de_usuario(ui), self.premium_ahora());
        let c = self.con_libro(|l| l.compra(id)).ok_or(NO_ANDA)?.filter(|c| c.cuenta == cuenta).ok_or("Esa compra no es de tu cuenta.")?;
        let compras = self.compras_de(&cuenta);
        if let Some(m) = self.foto_sin_vuelta(&compras, &c).filter(|_| !c.usada) {
            return Err(m.into());
        }
        // Lo que se compró después sobre esto: sus colores, y (D-646) lo que salió más barato por ya tenerlo, un conjunto o todos los colores.
        let t = &self.data.tienda;
        let mias = t.piezas(c.producto as i16);
        // Lo que salieron los colores de `x` con lo que la cuenta ya tenía, sin contar la compra `sin`.
        let colores = |x: &Compra, sin: i64| -> i32 {
            let antes: Vec<Compra> = compras.iter().filter(|y| y.id < x.id && y.id != sin).cloned().collect();
            let faltan = |id: i16| t.producto(id).map_or(0, |p| self.precio_de_los_que_faltan(p, self.colores_de(&antes, id)));
            match t.producto(x.producto as i16) {
                Some(p) if p.tipo == Tipo::Conjunto => t.piezas(p.id).into_iter().map(faltan).sum::<i32>().min(t.precio_colores(p)),
                _ => faltan(x.producto as i16),
            }
        };
        let depende = |x: &&Compra| {
            let sobre_esto = !x.devuelta && !x.premio && x.id > c.id && t.piezas(x.producto as i16).iter().any(|p| mias.contains(p));
            sobre_esto
                && if c.tipo == COLOR { x.datos == TODOS && colores(x, c.id) > colores(x, 0) } else { x.tipo == COLOR || x.tipo == Tipo::Conjunto.texto() }
        };
        if let Some(x) = compras.iter().find(depende) {
            return Err(match x.tipo == COLOR && c.tipo != COLOR {
                true => "Primero devolvé los colores que le compraste aparte.".into(),
                false => format!("{} te salió más barato por ya tener esto: primero devolvé esa compra.", x.nombre),
            });
        }
        if horas_para_devolver(&c, ahora) == 0 {
            return Err("Sólo se devuelve lo que no usaste (aspectos, colgantes y la cara que todavía no te pusiste), durante las 24 horas siguientes a la compra.".into());
        }
        let nombre = self.users[ui as usize].name.clone();
        self.con_libro(|l| l.devolver(id, &nombre, ahora)).ok_or(NO_ANDA)?.ok_or("Esa compra ya estaba devuelta.")?;
        self.premium_log(&format!("{cuenta} ({nombre}) devolvió {}, compra {id}", c.nombre));
        self.foto_devuelta(id);
        self.write_foto(ui, "");
        self.premium_recargar(&cuenta);
        self.tienda_refrescar_a_los_otros(ui, &cuenta);
        Ok(format!("Devolviste {}: volvieron {} créditos.", c.nombre, c.precio))
    }

    // ------------------------------------------------------------------ staff

    pub(crate) fn premium_log(&self, m: &str) {
        self.append_log("Creditos.log", &[format!("{} {m}", self.fecha_hora())]);
    }

    /// Sólo el rango más alto. A los demás se les contesta como si no existiera.
    pub(crate) fn premium_staff(&mut self, ui: i16) -> bool {
        if self.users[ui as usize].flags.privilegios & (player_type::ADMIN | player_type::DIOS) == 0 {
            self.info(ui, "Comando desconocido.");
            return false;
        }
        if self.premium.libro.is_none() {
            self.info(ui, NO_ANDA);
            return false;
        }
        true
    }

    /// La cuenta de un personaje, esté conectado o no.
    pub(crate) fn cuenta_de_personaje(&self, nombre: &str) -> Option<String> {
        let ui = self.usuario_conectado(nombre);
        if ui > 0 {
            return Some(self.cuenta_de_usuario(ui));
        }
        let archivos = std::fs::read_dir(self.paths.save("Cuentas")).into_iter().flatten().flatten();
        archivos.map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("cnt"))).find_map(|p| {
            let f = ProfileFile::load(&p);
            let n: i32 = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
            (1..=n)
                .any(|i| f.get("PJS", &format!("PJ{i}")).trim().eq_ignore_ascii_case(nombre.trim()))
                .then(|| normalize_name(&p.file_stem().unwrap_or_default().to_string_lossy()))
        })
    }

    /// `/CREDITOS nombre`: saldo, últimos movimientos, compras y nombres anteriores.
    pub fn staff_creditos(&mut self, ui: i16, nombre: &str) {
        if !self.premium_staff(ui) {
            return;
        }
        let Some(cuenta) = self.cuenta_de_personaje(nombre) else {
            self.info(ui, "Va así: /CREDITOS nombre. No encontré ese personaje en ninguna cuenta.");
            return;
        };
        let (Some(s), Some(m), Some(c), Some(h)) = (
            self.con_libro(|l| l.saldo(&cuenta)),
            self.con_libro(|l| l.movimientos(&cuenta, 8)),
            self.con_libro(|l| l.compras(&cuenta)),
            self.con_libro(|l| l.historial(nombre)),
        ) else {
            return self.info(ui, NO_ANDA);
        };
        self.info(ui, &format!("Cuenta {cuenta}: {} créditos ({} comprados y {} de regalo).", s.total(), s.comprados, s.regalo));
        for x in m {
            let f = self.premium_fecha(x.cuando);
            self.info(ui, &format!("  {f} {:+} {} ({}, {})", x.monto.total(), x.detalle, x.tipo, x.quien));
        }
        for x in c.iter().filter(|x| !x.devuelta).take(8) {
            self.info(ui, &format!("  Compra {}: {} por {} ({})", x.id, x.nombre, x.precio, x.personaje));
        }
        for x in h {
            let f = self.premium_fecha(x.cuando);
            self.info(ui, &format!("  {f} {} pasó a llamarse {}", x.viejo, x.nuevo));
        }
        if let Some(t) = self.cofre_resumen(&cuenta) {
            self.info(ui, &t);
        }
    }

    /// `/DARCREDITOS nombre cantidad motivo`: van al bolsillo de regalo. Con una cantidad negativa se
    /// sacan (hasta dejarlo en cero).
    pub fn staff_dar_creditos(&mut self, ui: i16, args: &str) {
        if !self.premium_staff(ui) {
            return;
        }
        let Some((nombre, cantidad, motivo)) = partir_dar(args) else {
            return self.info(ui, "Va así: /DARCREDITOS nombre cantidad motivo.");
        };
        let nombre = if nombre.eq_ignore_ascii_case("yo") { self.users[ui as usize].name.clone() } else { nombre };
        let Some(cuenta) = self.cuenta_de_personaje(&nombre) else {
            return self.info(ui, "No encontré ese personaje en ninguna cuenta.");
        };
        if cantidad == 0 || cantidad.abs() > 100_000 {
            return self.info(ui, "La cantidad va de 1 a 100000.");
        }
        let (quien, ahora) = (self.users[ui as usize].name.clone(), self.premium_ahora());
        let Some(antes) = self.con_libro(|l| l.saldo(&cuenta)) else { return self.info(ui, NO_ANDA) };
        let cantidad = cantidad.max(-antes.regalo.max(0));
        let motivo = crate::sociales::limpiar_texto(&motivo, 120);
        let Some(s) = self.con_libro(|l| l.acreditar(&cuenta, Bolsillo::Regalo, cantidad, "staff", &motivo, &quien, None, ahora)) else {
            return self.info(ui, NO_ANDA);
        };
        let linea = format!("{quien} le dio {cantidad} créditos a {nombre} (cuenta {cuenta}): {motivo}. Queda en {}", s.total());
        self.premium_log(&linea);
        self.log_gm(&quien, &linea);
        self.info(ui, &format!("Listo: {nombre} tiene {} créditos.", s.total()));
        let t = self.usuario_conectado(&nombre);
        if t > 0 && cantidad > 0 {
            self.write_console_msg(1, t, &format!("Recibiste {cantidad} créditos: {motivo}. Los gastás en la Tienda Legión (/TIENDA)."), font::GUILD);
        }
        if t > 0 {
            self.tienda_refrescar(t);
        }
        let hoy = self.premium_dia() * DIA_S - self.opts.utc_offset_secs;
        let dados = self.con_libro(|l| l.dados_por(&quien, hoy)).unwrap_or(0);
        if self.opts.premium_tope_diario > 0 && dados > self.opts.premium_tope_diario && cantidad > 0 {
            let m = format!("[Créditos] {quien} ya dio {dados} créditos hoy (el tope para avisar es {}).", self.opts.premium_tope_diario);
            tracing::warn!("{m}");
            self.send_data(SendTarget::ToAdmins, 0, &console_msg(1, &m, font::GM));
        }
    }

    /// `/DEVOLVER compra`: devuelve cualquier compra que se pueda deshacer.
    pub fn staff_devolver(&mut self, ui: i16, args: &str) {
        if !self.premium_staff(ui) {
            return;
        }
        let Some(c) = args.trim().parse().ok().and_then(|id| self.con_libro(|l| l.compra(id)).flatten()) else {
            return self.info(ui, "Va así: /DEVOLVER número de compra. Los números salen en /CREDITOS nombre.");
        };
        if let Some(m) = self.no_se_devuelve(&c) {
            return self.info(ui, &m);
        }
        let (quien, ahora) = (self.users[ui as usize].name.clone(), self.premium_ahora());
        match self.con_libro(|l| l.devolver(c.id, &quien, ahora)) {
            Some(Some(_)) => {
                let linea = format!("{quien} devolvió la compra {} de {}: {} ({} créditos)", c.id, c.cuenta, c.nombre, c.precio);
                self.premium_log(&linea);
                self.log_gm(&quien, &linea);
                self.foto_terminada(c.id);
                self.premium_recargar(&c.cuenta);
                self.info(ui, &format!("Listo: volvieron {} créditos a la cuenta {}.", c.precio, c.cuenta));
            }
            Some(None) => self.info(ui, "Esa compra ya estaba devuelta."),
            None => self.info(ui, NO_ANDA),
        }
    }

    /// Lo que no se puede deshacer sin perder algo del jugador.
    fn no_se_devuelve(&mut self, c: &Compra) -> Option<String> {
        if c.devuelta {
            return Some("Esa compra ya estaba devuelta.".into());
        }
        let conectado = (1..=self.last_user).any(|i| self.users[i as usize].flags.user_logged && self.cuenta_de_usuario(i) == c.cuenta);
        match c.tipo.as_str() {
            t if c.premio || t == ao_creditos::cofres::COFRE => Some("Un cofre abierto no se devuelve, ni lo que trajo. Si hace falta, dale los créditos con /DARCREDITOS.".into()),
            "Nombre" if c.usada => Some("El nombre ya se cambió. Si hace falta, dale los créditos con /DARCREDITOS.".into()),
            "Foto" if c.usada => Some("Ya se puso uno de los dibujos. Si hace falta, sacásela con /SACARCARA y dale los créditos con /DARCREDITOS.".into()),
            "Lugar" => {
                let tiene = ao_data::accounts::num_pjs(&self.paths, &c.cuenta);
                (tiene >= self.tope_personajes(&c.cuenta)).then(|| "Ese lugar está ocupado: primero tiene que borrar un personaje.".into())
            }
            "Premium" => Some("Los créditos de Premium se dan de a uno por semana. Si hace falta, dale los créditos con /DARCREDITOS.".into()),
            "Manual" if c.usada => Some("Las horas ya están en el personaje. Si hace falta, dale los créditos con /DARCREDITOS.".into()),
            "Boveda" if conectado => Some("Tiene que estar desconectado.".into()),
            "Boveda" => {
                let ultima = MAX_BANCOINVENTORY_SLOTS as usize * self.extras_de(&c.cuenta).pestanias;
                let f = ProfileFile::load(&self.paths.account(&c.cuenta));
                let n: i32 = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
                (1..=n)
                    .map(|i| f.get("PJS", &format!("PJ{i}")).trim().to_string())
                    .find(|pj| {
                        let ch = ProfileFile::load(&self.paths.charfile(pj));
                        (1..=MAX_BANCOINVENTORY_SLOTS as usize).any(|s| !ch.get("BovedaExtra", &format!("Obj{}", ultima + s)).trim().is_empty())
                    })
                    .map(|pj| format!("{pj} tiene cosas en esa pestaña: primero tiene que sacarlas."))
            }
            _ => None,
        }
    }

    /// ¿`nombre` está en las listas del staff de `Server.ini`?
    pub(crate) fn nombre_del_staff(&self, nombre: &str) -> bool {
        ao_data::server_ini::es_del_staff(&self.paths.staff_ini(), &[nombre.to_string()])
    }

    /// Los cambios cobrados que esperan aplicarse (para las pruebas).
    pub fn premium_pendientes(&mut self) -> usize {
        self.con_libro(|l| l.pendientes(&CAMBIOS)).map_or(0, |v| v.len())
    }
}

/// Cada compra de Premium y desde cuándo corre: la que se hace con otra en marcha empieza cuando ésa termina.
fn premiums(compras: &[Compra]) -> Vec<(i64, i64)> {
    let mut v: Vec<&Compra> = vigentes(compras, Tipo::Premium).collect();
    v.sort_by_key(|c| (c.cuando, c.id));
    let mut fin = 0;
    v.into_iter()
        .map(|c| {
            let desde = c.cuando.max(fin);
            fin = desde + Tipo::DIAS_PREMIUM * DIA_S;
            (c.id, desde)
        })
        .collect()
}

/// Hasta cuándo tiene Premium (0: nunca tuvo).
fn premium_hasta(compras: &[Compra]) -> i64 {
    premiums(compras).last().map_or(0, |p| p.1 + Tipo::DIAS_PREMIUM * DIA_S)
}

/// Horas que quedan para devolver la compra (0: no se puede).
fn horas_para_devolver(c: &Compra, ahora: i64) -> u8 {
    let sirve = c.tipo == COLOR || Tipo::TODOS.iter().any(|t| t.1 == c.tipo && (t.0.se_pone() || matches!(t.0, Tipo::Conjunto | Tipo::Foto)));
    if !sirve || c.usada || c.devuelta || c.premio {
        return 0;
    }
    ((c.cuando + DEVOLUCION_S - ahora).clamp(0, DEVOLUCION_S) as u64).div_ceil(3600) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dar_creditos_con_espacios_en_el_nombre() {
        assert_eq!(partir_dar("Ana Paz 500 prueba con amigos"), Some(("Ana Paz".into(), 500, "prueba con amigos".into())));
        assert_eq!(partir_dar("Ana -20 me pasé"), Some(("Ana".into(), -20, "me pasé".into())));
        assert_eq!((partir_dar("Ana 500"), partir_dar("500 motivo"), partir_dar("Ana"), partir_dar("")), (None, None, None, None));
    }

    #[test]
    fn plazo_para_devolver() {
        let c = |tipo: Tipo, usada, devuelta| Compra {
            id: 1,
            cuando: 1000,
            cuenta: "A".into(),
            personaje: "P".into(),
            producto: 1,
            nombre: "X".into(),
            tipo: tipo.texto().into(),
            precio: 500,
            pagado: ao_creditos::Saldo { comprados: 0, regalo: 500 },
            datos: String::new(),
            usada,
            devuelta,
            premio: false,
        };
        let a = c(Tipo::Armadura, false, false);
        assert_eq!((horas_para_devolver(&a, 1000), horas_para_devolver(&a, 1000 + DIA_S - 1), horas_para_devolver(&a, 1000 + DIA_S)), (24, 1, 0));
        assert_eq!(horas_para_devolver(&c(Tipo::Armadura, true, false), 1000), 0);
        assert_eq!(horas_para_devolver(&c(Tipo::Conjunto, false, true), 1000), 0);
        assert_eq!(horas_para_devolver(&c(Tipo::Boveda, false, false), 1000), 0);
    }

    #[test]
    fn los_numeros_son_los_del_protocolo() {
        use pt::tipo::*;
        let n = [ARMADURA, ARMA, ESCUDO, CASCO, CONJUNTO, CABEZA, GENERO, NOMBRE, LUGAR, BOVEDA, ATAJOS, COLGANTE, FOTO, PREMIUM, MONTURA, BARCA, MANUAL];
        assert_eq!(Tipo::TODOS.map(|t| t.0 as u8), n);
        assert_eq!(CAMBIOS, [Tipo::Cabeza, Tipo::Genero, Tipo::Nombre].map(|t| t.texto()));
    }
}
