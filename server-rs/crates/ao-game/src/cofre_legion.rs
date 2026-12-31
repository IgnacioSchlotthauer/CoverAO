//! D-663 (P-336): el Cofre de la Legión (`docs-migracion/PLAN-COFRE-CREDITOS.md`). Se paga con créditos y trae un premio al azar. Los
//! premios y sus porcentajes están en `Dat/Cofres.dat` ([`ao_data::cofre_legion`]).
//!
//! - **El sorteo**: el servidor arma la tabla de esa cuenta ([`Fila`]), que es la misma que manda a la ventana, saca un número con
//!   `getrandom` y mira en qué fila cae. Cobrar, sortear y anotar es una sola operación del libro ([`ao_creditos::cofres`]).
//! - **Los objetos y el oro** quedan en espera en la cuenta y pasan al personaje como en el mercado: primero se anota a cuál van, después
//!   el personaje se guarda con ellos y con una marca, y recién ahí se dan por entregados. Si se corta en el medio, la marca dice si
//!   llegaron ([`World::cofre_revisar`]).
//! - **Los fragmentos** son un contador de la cuenta: los dan los jefes y encontrar un Cofre de Reliquias, y se cambian por las mismas
//!   armas.

use crate::consts::MAXORO;
use crate::inv::Obj;
use crate::mercado::{asegurar, con_marca, tiene_marca, SEC};
use crate::mercado_web::miles;
use crate::npc::Npc;
use crate::premium::{DIA_S, NO_ANDA};
use crate::send::font;
use crate::world::World;
use ao_creditos::cofres::{Abierto, Abrir, Canjeado, Cuenta, Da, Entrega, Seguidos, Tirada, POR_ARMA, POR_COLGANTE};
use ao_creditos::{Compra, COLOR};
use ao_data::cofre_legion::{CofreLegion, Premio};
use ao_data::consts::NUMCLASES;
use ao_data::objs::efecto_magico;
use ao_data::tienda::Tipo;
use ao_protocol::cofre::{que, Canje, Cofre, Espera, Premio as Ver, PARTES};
use ao_protocol::extra::VERSION_COFRE;
use ao_protocol::tienda::tinte;
use ao_protocol::PaqueteExtra;
use vb6compat::ini::ProfileFile;

/// El que cobra del jefe sin haber hecho su parte de la pelea junta fragmentos desde este nivel: es para el que cura, no para llevar
/// personajes nuevos.
const NIVEL_DE_COMPANERO: u8 = 40;
/// Lo que espera lugar, como mucho en la ventana.
const MAX_ESPERA: usize = 20;
const NO_HAY: &str = "El Cofre de la Legión no está disponible en este momento.";

/// Una fila de la tabla: lo que se ve, y lo que puede salir si cae ahí, todo con la misma chance.
#[derive(Debug, Clone)]
struct Fila {
    ver: Ver,
    salen: Vec<(Ver, Da)>,
}

/// Las filas de `partes` que se reparten lo que hay en `salen`, una para cada cosa. Lo que no da justo va a las primeras.
fn una_por_cosa(partes: i32, salen: Vec<(Ver, Da)>) -> Vec<Fila> {
    let n = salen.len().max(1) as i32;
    salen
        .into_iter()
        .enumerate()
        .map(|(i, (mut v, da))| {
            v.partes = partes / n + ((i as i32) < partes % n) as i32;
            Fila { ver: v.clone(), salen: vec![(v, da)] }
        })
        .collect()
}

/// Lo que sale con el número `n` (de 0 a [`PARTES`] - 1) y, dentro de la fila, con `m`. Las garantías van antes: primero el arma, y el
/// colgante queda para el próximo.
fn sortear(tabla: &[Fila], c: &CofreLegion, s: Seguidos, n: i32, m: u64) -> (Tirada, Da) {
    let de = |q: u8| tabla.iter().filter(move |f| f.ver.que == q);
    let mut garantia = "";
    let mut toca = None;
    if s.sin_arma + 1 >= c.garantia_arma as i64 {
        toca = de(que::ARMA).next();
        garantia = POR_ARMA;
    }
    let colgantes = de(que::COLGANTE).count();
    if toca.is_none() && colgantes > 0 && s.sin_colgante + 1 >= c.garantia_colgante as i64 {
        toca = de(que::COLGANTE).nth((m % colgantes as u64) as usize);
        garantia = POR_COLGANTE;
    }
    let fila = toca.unwrap_or_else(|| {
        garantia = "";
        let mut hasta = 0;
        let cae = |f: &&Fila| {
            hasta += f.ver.partes;
            n < hasta
        };
        tabla.iter().find(cae).unwrap_or(&tabla[tabla.len() - 1])
    });
    let (v, da) = &fila.salen[(m % fila.salen.len() as u64) as usize];
    let t = Tirada {
        numero: n as i64,
        partes: PARTES as i64,
        garantia: garantia.into(),
        que: v.que as i64,
        premio: v.nombre.clone(),
        detalle: v.detalle.clone(),
        objeto: v.objeto as i64,
        icono: v.icono as i64,
        sin_colgante: if v.que == que::COLGANTE { 0 } else { s.sin_colgante + 1 },
        sin_arma: if [que::ARMA, que::LEGENDARIA].contains(&v.que) { 0 } else { s.sin_arma + 1 },
    };
    (t, da.clone())
}

/// Un número parejo de 0 a [`PARTES`] - 1, y otro de 64 bits. `None`: el sistema no da azar, y entonces no se sortea.
fn al_azar() -> Option<(i32, u64)> {
    let mut b = [0u8; 8];
    let mut uno = || getrandom::getrandom(&mut b).ok().map(|()| u64::from_le_bytes(b));
    // Los del final se tiran de nuevo: con ellos, los primeros números saldrían un poco más.
    let justo = u64::MAX - u64::MAX % PARTES as u64;
    loop {
        let x = uno()?;
        if x < justo {
            return Some(((x % PARTES as u64) as i32, uno()?));
        }
    }
}

fn pedido_valido(p: &str) -> bool {
    (8..=40).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// La marca que deja en el personaje. Con la fecha: si el libro se restaura de una copia, los números vuelven a empezar más abajo.
fn marca(e: &Entrega) -> String {
    format!("C{}.{}", e.id, e.cuando)
}

fn ver(t: &Tirada) -> Ver {
    Ver { que: t.que as u8, nombre: t.premio.clone(), detalle: t.detalle.clone(), partes: 0, objeto: t.objeto as i16, icono: t.icono as i32 }
}

impl World {
    /// `None`: apagado, sin tienda o sin `Cofres.dat`.
    fn cofre_datos(&self) -> Option<&CofreLegion> {
        self.data.cofre_legion.as_ref().filter(|_| self.opts.cofres && self.opts.premium && self.premium.libro.is_some() && !self.en_battle())
    }

    fn cofre_log(&self, m: &str) {
        self.append_log("Cofres.log", &[format!("{} {m}", self.fecha_hora())]);
    }

    /// Las cuentas con algún personaje del staff no abren cofres ni juntan fragmentos: los créditos se los dan ellos.
    fn cofre_del_staff(&self, cuenta: &str) -> bool {
        ao_data::server_ini::es_del_staff(&self.paths.staff_ini(), &self.personajes_de_cuenta(cuenta))
    }

    /// Desde cuándo se cuentan los de hoy y los de este mes, en la hora del servidor.
    fn cofre_desde(&self) -> (i64, i64) {
        let dia = self.premium_dia();
        let del_mes = crate::clan::civil_de_dias(dia).2 - 1;
        let empieza = |d: i64| d * DIA_S - self.opts.utc_offset_secs;
        (empieza(dia), empieza(dia - del_mes))
    }

    /// Lo de la cuenta. Si algo quedó a medio entregar, primero lo resuelve.
    fn cofre_cuenta(&mut self, cuenta: &str) -> Option<Cuenta> {
        let (dia, mes) = self.cofre_desde();
        let c = self.con_libro(|l| l.cofres_de(cuenta, dia, mes))?;
        if c.entregas.iter().all(|e| e.personaje.is_empty()) {
            return Some(c);
        }
        self.cofre_revisar();
        self.con_libro(|l| l.cofres_de(cuenta, dia, mes))
    }

    // ------------------------------------------------------------------ la tabla

    fn cofre_detalle(&self, oi: i16) -> String {
        let Ok(o) = self.obj(oi) else { return String::new() };
        let mut t = if o.efecto_magico == efecto_magico::DANO_MAGICO { format!("DM +{}", o.cuanto_aumento) } else { format!("Golpe {}/{}", o.min_hit, o.max_hit) };
        if let Some((p, cuanto)) = o.potenciador {
            t += &format!(": {}", p.texto(cuanto, o));
        }
        t
    }

    fn cofre_objeto(&self, q: u8, oi: i16, cantidad: i16) -> (Ver, Da) {
        let nombre = self.obj(oi).map_or(String::new(), |o| o.name.clone());
        let detalle = if [que::ARMA, que::LEGENDARIA].contains(&q) { self.cofre_detalle(oi) } else { String::new() };
        let v = Ver { que: q, nombre: if cantidad > 1 { format!("{cantidad} x {nombre}") } else { nombre.clone() }, detalle, objeto: oi, ..Default::default() };
        (v, Da::Objeto { objeto: oi as i64, cantidad: cantidad as i64, nombre })
    }

    /// El arma del cofre de esa clase, y sus legendarias.
    fn cofre_armas(&self, c: &CofreLegion, clase: u8) -> (Vec<i16>, Vec<i16>) {
        let suyas = |v: &[i16]| v.iter().copied().filter(|&oi| self.clase_usa(clase as i32, oi)).collect();
        (suyas(&c.armas), suyas(&c.legendarias))
    }

    /// Las clases que tienen arma y legendaria.
    fn cofre_clases(&self, c: &CofreLegion) -> Vec<u8> {
        (1..=NUMCLASES)
            .filter(|&k| {
                let (a, l) = self.cofre_armas(c, k);
                a.len() == 1 && !l.is_empty()
            })
            .collect()
    }

    /// La tabla de una cuenta que tiene `compras`, con las armas de `clase`. Suma siempre [`PARTES`].
    fn cofre_tabla(&self, c: &CofreLegion, clase: u8, compras: &[Compra]) -> Vec<Fila> {
        let t = &self.data.tienda;
        let tiene = self.aspectos_de(compras);
        let (armas, legendarias) = self.cofre_armas(c, clase);
        let fragmentos = |n: i32, por_que: &str| {
            let v = Ver { que: que::FRAGMENTOS, nombre: format!("{n} fragmentos"), detalle: por_que.into(), ..Default::default() };
            (v, Da::Fragmentos(n as i64))
        };
        let producto = |q: u8, id: i16, nombre: String, tipo: &'static str, datos: String| {
            let v = Ver { que: q, nombre: nombre.clone(), icono: t.producto(id).map_or(0, |p| p.icono), ..Default::default() };
            (v, Da::Producto { producto: id as i64, nombre, tipo, datos })
        };
        let mut filas = Vec::new();
        for &(premio, partes) in &c.premios {
            // Muchas cosas posibles en una fila sola, o los fragmentos si ya no queda ninguna.
            let en_una = |nombre: &str, q: u8, salen: Vec<(Ver, Da)>, si_no: (Ver, Da)| {
                let ver = if salen.is_empty() { si_no.0.clone() } else { Ver { que: q, nombre: nombre.into(), ..Default::default() } };
                Fila { ver: Ver { partes, ..ver }, salen: if salen.is_empty() { vec![si_no] } else { salen } }
            };
            match premio {
                Premio::Colgante => {
                    let faltan = c.colgantes.iter().filter(|x| !tiene.contains(x)).filter_map(|&x| t.producto(x));
                    let v: Vec<_> = faltan.map(|p| producto(que::COLGANTE, p.id, p.nombre.clone(), Tipo::Colgante.texto(), String::new())).collect();
                    let v = if v.is_empty() { vec![fragmentos(c.fragmentos.sin_colgante, "Ya tenés todos los colgantes")] } else { v };
                    filas.extend(una_por_cosa(partes, v));
                }
                Premio::Arma => filas.extend(una_por_cosa(partes, armas.iter().map(|&oi| self.cofre_objeto(que::ARMA, oi, 1)).collect())),
                Premio::Legendaria => filas.extend(una_por_cosa(partes, legendarias.iter().map(|&oi| self.cofre_objeto(que::LEGENDARIA, oi, 1)).collect())),
                Premio::Fragmentos(n) => filas.extend(una_por_cosa(partes, vec![fragmentos(n, "")])),
                Premio::Objeto(oi, n) => filas.extend(una_por_cosa(partes, vec![self.cofre_objeto(que::OBJETO, oi, n)])),
                Premio::Oro(n) => {
                    let nombre = format!("{} monedas de oro", miles(n as i64));
                    let v = Ver { que: que::ORO, nombre: nombre.clone(), ..Default::default() };
                    filas.extend(una_por_cosa(partes, vec![(v, Da::Objeto { objeto: 0, cantidad: n as i64, nombre })]));
                }
                Premio::Color => {
                    let mut v = Vec::new();
                    for p in tiene.iter().filter_map(|&x| t.producto(x)).filter(|p| p.tipo.es_aspecto()) {
                        let suyos = self.colores_de(compras, p.id);
                        for (i, color) in tinte::NOMBRES.iter().enumerate().skip(1).filter(|(i, _)| suyos & (1 << i) == 0) {
                            v.push(producto(que::COLOR, p.id, format!("{} ({color})", p.nombre), COLOR, i.to_string()));
                        }
                    }
                    let si_no = if tiene.iter().any(|&x| t.producto(x).is_some_and(|p| p.tipo.es_aspecto())) { "Ya tenés todos los colores de tus skins" } else { "Con una skin tuya, un color para ella" };
                    filas.push(en_una("Un color para una de tus skins", que::COLOR, v, fragmentos(c.fragmentos.sin_color, si_no)));
                }
                Premio::Skin(hasta) => {
                    let dia = self.premium_dia();
                    let faltan: Vec<_> = t.productos.iter().filter(|p| p.tipo == Tipo::Arma && p.precio <= hasta && p.se_vende(dia) && !tiene.contains(&p.id)).collect();
                    // De las armas de esa clase, mientras quede alguna.
                    let suyas: Vec<_> = faltan.iter().copied().filter(|p| p.objetos.iter().any(|&oi| self.clase_usa(clase as i32, oi))).collect();
                    let v = if suyas.is_empty() { faltan } else { suyas };
                    let v = v.into_iter().map(|p| producto(que::SKIN, p.id, p.nombre.clone(), Tipo::Arma.texto(), String::new())).collect();
                    filas.push(en_una("Una skin de arma que no tengas", que::SKIN, v, fragmentos(c.fragmentos.sin_skin, "Ya tenés todas las skins de arma sencillas")));
                }
            }
        }
        filas
    }

    // ------------------------------------------------------------------ la ventana

    /// La clase elegida en la ventana, o la del personaje.
    fn cofre_clase(&self, ui: i16, clases: &[u8]) -> u8 {
        let u = &self.users[ui as usize];
        [u.premium.cofre_clase, u.clase as u8].into_iter().find(|k| clases.contains(k)).or(clases.first().copied()).unwrap_or(0)
    }

    /// Manda el cofre al que lo entiende. `salio`: lo que acaba de salir.
    pub(crate) fn cofre_mandar(&mut self, ui: i16, salio: Option<Ver>) {
        if self.users[ui as usize].cliente_nuevo_version < VERSION_COFRE {
            return;
        }
        let Some(c) = self.cofre_datos().cloned() else { return };
        let clases = self.cofre_clases(&c);
        if clases.is_empty() {
            return;
        }
        let (cuenta, clase) = (self.cuenta_de_usuario(ui), self.cofre_clase(ui, &clases));
        let (Some(de), Some(compras)) = (self.cofre_cuenta(&cuenta), self.con_libro(|l| l.compras(&cuenta))) else { return };
        let motivo = if self.cofre_del_staff(&cuenta) {
            "Las cuentas del staff no abren cofres.".to_string()
        } else if de.hoy >= c.por_dia as i64 {
            format!("Hoy ya abriste {}: mañana podés abrir más.", de.hoy)
        } else if de.mes >= c.por_mes as i64 {
            format!("Este mes ya abriste {}: el mes que viene podés abrir más.", de.mes)
        } else {
            String::new()
        };
        let corto = |n: i64| n.clamp(0, u8::MAX as i64) as u8;
        let tabla = self.cofre_tabla(&c, clase, &compras);
        let quedan = tabla.iter().any(|f| f.ver.que == que::COLGANTE);
        // Si las dos garantías caen en el mismo cofre, ése trae el arma y el colgante sale en el siguiente (`sortear`).
        let faltan = |garantia: u8, van: i64| (garantia as i64 - van).max(1);
        let empatan = c.garantia_colgante > 0 && c.garantia_arma > 0 && faltan(c.garantia_colgante, de.seguidos.sin_colgante) == faltan(c.garantia_arma, de.seguidos.sin_arma);
        let (armas, legendarias) = self.cofre_armas(&c, clase);
        let canje = |oi: i16, legendaria: bool| Canje {
            objeto: oi,
            nombre: self.obj(oi).map_or(String::new(), |o| o.name.clone()),
            detalle: self.cofre_detalle(oi),
            legendaria,
            cuesta: if legendaria { c.fragmentos.legendaria } else { c.fragmentos.arma },
        };
        let p = Cofre {
            precio: c.precio,
            solo_regalo: self.opts.cofres_solo_regalo,
            motivo,
            clase,
            canjes: armas.iter().map(|&o| canje(o, false)).chain(legendarias.iter().map(|&o| canje(o, true))).collect(),
            premios: tabla.into_iter().map(|f| f.ver).collect(),
            clases,
            colgante: (corto(de.seguidos.sin_colgante), if quedan { c.garantia_colgante + empatan as u8 } else { 0 }),
            arma: (corto(de.seguidos.sin_arma), c.garantia_arma),
            hoy: (corto(de.hoy), c.por_dia),
            mes: (corto(de.mes), c.por_mes),
            fragmentos: de.fragmentos.clamp(0, i32::MAX as i64) as i32,
            jefes_hoy: (corto(de.jefes_hoy), corto(c.fragmentos.por_dia as i64)),
            espera: de
                .entregas
                .iter()
                .take(MAX_ESPERA)
                .map(|e| Espera { id: e.id as i32, objeto: e.objeto as i16, cantidad: e.cantidad as i32, nombre: e.nombre.clone() })
                .collect(),
            salio,
        };
        self.write_raw(ui, &PaqueteExtra::Cofre(Box::new(p)).bytes());
    }

    /// `/TIENDA COFRE ...` ([`ao_protocol::cofre`]).
    pub(crate) fn comando_cofre(&mut self, ui: i16, args: &str) {
        if self.cofre_datos().is_none() {
            return self.info(ui, NO_HAY);
        }
        if self.users[ui as usize].cliente_nuevo_version < VERSION_COFRE {
            return self.info(ui, "Salió una versión nueva: cerrá el juego y volvé a abrirlo para usar el cofre.");
        }
        let a: Vec<&str> = args.split_whitespace().collect();
        let num = |i: usize| a.get(i).and_then(|x| x.parse::<i64>().ok()).unwrap_or(-1);
        let texto = |i: usize| a.get(i).copied().unwrap_or("");
        let r = match texto(0).to_uppercase().as_str() {
            "" | "VER" => {
                self.users[ui as usize].premium.cofre_clase = num(1).clamp(0, NUMCLASES as i64) as u8;
                Ok(None)
            }
            "ABRIR" => self.cofre_abrir(ui, num(1).clamp(0, 255) as u8, texto(2), num(3)).map(Some),
            "CANJEAR" => self.cofre_canjear(ui, num(1).clamp(0, i16::MAX as i64) as i16, texto(2), num(3)).map(|()| None),
            "RETIRAR" => self.cofre_retirar(ui, num(1)).map(|()| None),
            _ => Err("Comando desconocido.".into()),
        };
        let salio = r.unwrap_or_else(|m| {
            self.write_show_message_box(ui, &m);
            None
        });
        // Los créditos y lo que quedó en la cuenta, y después el cofre con lo que salió.
        if texto(0).eq_ignore_ascii_case("ABRIR") {
            self.tienda_mandar_productos(ui, false);
        }
        self.cofre_mandar(ui, salio);
    }

    // ------------------------------------------------------------------ abrir

    fn cofre_abrir(&mut self, ui: i16, clase: u8, pedido: &str, visto: i64) -> Result<Ver, String> {
        if !pedido_valido(pedido) {
            return Err("No se entendió el pedido. Volvé a intentarlo.".into());
        }
        let c = self.cofre_datos().cloned().ok_or(NO_HAY)?;
        let cuenta = self.cuenta_de_usuario(ui);
        // Antes que nada: si se cortó la conexión, ya se cobró y el que lo pide de nuevo tiene que ver qué le salió.
        if let Some(t) = self.con_libro(|l| l.cofre_del_pedido(&cuenta, pedido)).ok_or(NO_ANDA)? {
            self.cofre_entregar_lo_que_entre(ui, &cuenta);
            return Ok(ver(&t));
        }
        if self.cofre_del_staff(&cuenta) {
            return Err("Las cuentas del staff no abren cofres.".into());
        }
        if visto != c.precio as i64 {
            return Err(format!("El precio cambió: ahora sale {} créditos. Fijate y volvé a intentarlo.", c.precio));
        }
        if !self.cofre_clases(&c).contains(&clase) {
            return Err("Elegí para qué clase son las armas.".into());
        }
        let compras = self.con_libro(|l| l.compras(&cuenta)).ok_or(NO_ANDA)?;
        let tabla = self.cofre_tabla(&c, clase, &compras);
        let suma: i32 = tabla.iter().map(|f| f.ver.partes).sum();
        if suma != PARTES || tabla.iter().any(|f| f.salen.is_empty()) {
            tracing::error!("Cofre de la Legión: la tabla de {cuenta} para la clase {clase} suma {suma} y no {PARTES}");
            return Err(NO_HAY.into());
        }
        let (n, m) = self.premium.cofre_numero.or_else(al_azar).ok_or(NO_HAY)?;
        let (dia, mes) = self.cofre_desde();
        let nombre = self.users[ui as usize].name.clone();
        let a = Abrir {
            cuenta: &cuenta,
            personaje: &nombre,
            pedido,
            precio: c.precio as i64,
            version: c.version as i64,
            clase: clase as i64,
            solo_regalo: self.opts.cofres_solo_regalo,
            dia: (dia, c.por_dia as i64),
            mes: (mes, c.por_mes as i64),
        };
        let ahora = self.premium_ahora();
        let t = match self.con_libro(|l| l.abrir_cofre(&a, ahora, |s| sortear(&tabla, &c, s, n, m))) {
            None => return Err("No se pudo abrir y no se cobró nada. Probá más tarde.".into()),
            Some(Abierto::SinSaldo) if self.opts.cofres_solo_regalo => return Err("No te alcanzan los créditos de regalo.".into()),
            Some(Abierto::SinSaldo) => return Err("No te alcanzan los créditos.".into()),
            Some(Abierto::TopeDelDia) => return Err(format!("Se abren hasta {} por día: mañana podés abrir más.", c.por_dia)),
            Some(Abierto::TopeDelMes) => return Err(format!("Se abren hasta {} por mes.", c.por_mes)),
            Some(Abierto::Repetido(t) | Abierto::Hecho(t)) => t,
        };
        self.premium_copiar_pronto();
        self.cofre_log(&format!("{cuenta} ({nombre}) abrió uno por {} créditos: {} [{} de {PARTES}{}]", c.precio, t.premio, t.numero, if t.garantia.is_empty() { String::new() } else { format!(", garantía de {}", t.garantia) }));
        self.premium_recargar(&cuenta);
        self.tienda_refrescar_a_los_otros(ui, &cuenta);
        self.cofre_entregar_lo_que_entre(ui, &cuenta);
        Ok(ver(&t))
    }

    fn cofre_canjear(&mut self, ui: i16, objeto: i16, pedido: &str, visto: i64) -> Result<(), String> {
        if !pedido_valido(pedido) {
            return Err("No se entendió el pedido. Volvé a intentarlo.".into());
        }
        let c = self.cofre_datos().ok_or(NO_HAY)?;
        let cuesta = if c.armas.contains(&objeto) {
            c.fragmentos.arma
        } else if c.legendarias.contains(&objeto) {
            c.fragmentos.legendaria
        } else {
            return Err("Eso no se cambia por fragmentos.".into());
        };
        if visto != cuesta as i64 {
            return Err(format!("Ahora cuesta {cuesta} fragmentos. Fijate y volvé a intentarlo."));
        }
        let cuenta = self.cuenta_de_usuario(ui);
        if self.cofre_del_staff(&cuenta) {
            return Err("Las cuentas del staff no juntan fragmentos.".into());
        }
        let nombre = self.obj(objeto).map_err(|_| NO_HAY)?.name.clone();
        let ahora = self.premium_ahora();
        match self.con_libro(|l| l.canjear(&cuenta, pedido, cuesta as i64, (objeto as i64, &nombre), ahora)).ok_or(NO_ANDA)? {
            Canjeado::NoAlcanza => return Err(format!("No te alcanzan los fragmentos: hacen falta {cuesta}.")),
            Canjeado::Hecho => {
                let quien = self.users[ui as usize].name.clone();
                self.cofre_log(&format!("{cuenta} ({quien}) cambió {cuesta} fragmentos por {nombre}"));
            }
            Canjeado::Repetido => {}
        }
        self.premium_copiar_pronto();
        self.cofre_entregar_lo_que_entre(ui, &cuenta);
        Ok(())
    }

    // ------------------------------------------------------------------ entregar

    /// Todo lo que espera, mientras haya lugar. Si lo último no entra, se le dice que queda esperando.
    fn cofre_entregar_lo_que_entre(&mut self, ui: i16, cuenta: &str) {
        let hay = self.cofre_cuenta(cuenta).map_or(Vec::new(), |c| c.entregas);
        let ultima = hay.last().map_or(0, |e| e.id);
        for e in hay {
            let que = nombre_de(&e);
            match self.cofre_entregar(ui, cuenta, &e) {
                Ok(true) => self.write_console_msg(1, ui, &format!("Recibiste {que}."), font::GUILD),
                Ok(false) if e.id != ultima => {}
                Ok(false) => self.write_console_msg(1, ui, &format!("{que} no te entra: queda esperando en la Tienda Legión, solapa Cofre."), font::INFO),
                Err(m) => return self.info(ui, &m),
            }
        }
    }

    fn cofre_retirar(&mut self, ui: i16, id: i64) -> Result<(), String> {
        let cuenta = self.cuenta_de_usuario(ui);
        let e = self.cofre_cuenta(&cuenta).ok_or(NO_ANDA)?.entregas.into_iter().find(|e| e.id == id).ok_or("Eso ya lo retiraste.")?;
        if !self.cofre_entregar(ui, &cuenta, &e)? {
            return Err(if e.objeto == 0 { "No podés llevar tanto oro encima: guardá una parte en el banco." } else { "No tenés lugar en el inventario." }.into());
        }
        self.write_console_msg(1, ui, &format!("Recibiste {}.", nombre_de(&e)), font::GUILD);
        Ok(())
    }

    /// Al entrar al juego: si le quedó algo esperando lugar, se lo recuerda.
    pub(crate) fn cofre_al_entrar(&mut self, ui: i16) {
        if self.cofre_datos().is_none() {
            return;
        }
        let cuenta = self.cuenta_de_usuario(ui);
        match self.cofre_cuenta(&cuenta).map_or(0, |c| c.entregas.len()) {
            0 => {}
            1 => self.info(ui, "Tenés algo ganado esperando lugar en tu inventario: está en la Tienda Legión, solapa Cofre."),
            n => self.info(ui, &format!("Tenés {n} cosas ganadas esperando lugar en tu inventario: están en la Tienda Legión, solapa Cofre.")),
        }
    }

    /// Para el staff: cuántos abrió la cuenta y cuántos fragmentos tiene.
    pub(crate) fn cofre_resumen(&mut self, cuenta: &str) -> Option<String> {
        self.cofre_datos()?;
        let c = self.cofre_cuenta(cuenta)?;
        Some(format!("Cofres: {} este mes, {} hoy. Fragmentos: {}. Esperando lugar: {}.", c.mes, c.hoy, c.fragmentos, c.entregas.len()))
    }

    /// Pasa la entrega al personaje. `Ok(false)`: no entra, y sigue esperando.
    fn cofre_entregar(&mut self, ui: i16, cuenta: &str, e: &Entrega) -> Result<bool, String> {
        if self.users[ui as usize].flags.comerciando {
            return Err("Terminá primero lo que estás comerciando: lo que ganaste te espera en la Tienda Legión, solapa Cofre.".into());
        }
        // Antes de escribir en el libro: con el inventario lleno, cada intento serían dos esperas de disco por cosa.
        if !self.cofre_entra(ui, e) {
            return Ok(false);
        }
        let (id, nombre) = (e.id, self.users[ui as usize].name.clone());
        let e = self.con_libro(|l| l.entrega_toma(cuenta, id, &nombre)).ok_or(NO_ANDA)?.ok_or("Eso ya lo retiraste.")?;
        let marca = marca(&e);
        // El libro puede venir de una copia de antes de entregarlo.
        let ya = self.personajes_de_cuenta(cuenta).iter().any(|p| self.mercado_hecho(p, &marca));
        self.cofre_corta(CorteCofre::Anotado)?;
        let r = if ya { Ok(true) } else { self.cofre_poner(ui, &e, &marca) };
        self.cofre_corta(CorteCofre::Guardado)?;
        self.con_libro(|l| l.entrega_termina(id, r == Ok(true)));
        if r == Ok(true) {
            self.cofre_log(&format!("{cuenta}: {nombre} recibió {} (entrega {id}{})", nombre_de(&e), if ya { ", ya la tenía" } else { "" }));
        }
        r
    }

    fn cofre_corta(&self, en: CorteCofre) -> Result<(), String> {
        if self.premium.cofre_corte == Some(en) { Err("corte de prueba".into()) } else { Ok(()) }
    }

    fn cofre_entra(&self, ui: i16, e: &Entrega) -> bool {
        match e.objeto as i16 {
            0 => self.users[ui as usize].stats.gld.saturating_add(e.cantidad as i32) <= MAXORO,
            oi => self.entra_premio(ui, &[(oi, e.cantidad as i16)]),
        }
    }

    /// Lo pone en el inventario o en el oro y guarda el personaje con la marca. Con `Err` queda como estaba.
    fn cofre_poner(&mut self, ui: i16, e: &Entrega, marca: &str) -> Result<bool, String> {
        let (objeto, cantidad) = (e.objeto as i16, e.cantidad as i32);
        let u = &self.users[ui as usize];
        let antes = (u.invent.clone(), u.stats.gld, u.mercado.clone());
        if objeto == 0 {
            self.users[ui as usize].stats.gld += cantidad;
        } else if !self.meter_item_en_inventario(ui, Obj { amount: cantidad as i16, obj_index: objeto }) {
            return Ok(false);
        }
        self.users[ui as usize].mercado = con_marca(&antes.2, marca);
        self.guardar_ahora(ui);
        let path = self.paths.charfile(&self.users[ui as usize].name);
        let guardo = tiene_marca(&ProfileFile::load(&path).get(SEC, "Hechas"), marca);
        if guardo {
            asegurar(&path);
        } else {
            tracing::error!("Cofre de la Legión: no se pudo guardar {} con {marca}", path.display());
            let u = &mut self.users[ui as usize];
            (u.invent, u.stats.gld, u.mercado) = antes;
            if let Err(e) = self.update_user_inv(true, ui, 0) {
                tracing::debug!("Cofre: {e}");
            }
        }
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ao_protocol::ServerPacket::UpdateGold { gld });
        if guardo { Ok(true) } else { Err("No se pudo guardar el personaje: lo que ganaste te espera en la Tienda Legión, solapa Cofre.".into()) }
    }

    /// Las entregas que quedaron por la mitad: la marca del personaje dice si llegaron. Al arrancar, y si aparece alguna.
    pub(crate) fn cofre_revisar(&mut self) {
        for e in self.con_libro(|l| l.entregas_a_medias()).unwrap_or_default() {
            let llego = self.mercado_hecho(&e.personaje, &marca(&e));
            self.cofre_log(&format!("{}: la entrega {} a {} había quedado sin terminar, {}", e.cuenta, e.id, e.personaje, if llego { "llegó" } else { "vuelve a esperar" }));
            self.con_libro(|l| l.entrega_termina(e.id, llego));
        }
    }

    // ------------------------------------------------------------------ fragmentos

    /// Los de un jefe, para los que pelearon con él: una vez por cuenta y hasta el tope del día.
    pub(crate) fn cofre_fragmentos_de_jefe(&mut self, jefe: &Npc, ui: i16) {
        if ui <= 0 || jefe.flags.reaparece_min == 0 || jefe.maestro_user > 0 {
            return;
        }
        let Some(f) = self.cofre_datos().map(|c| c.fragmentos.clone()) else { return };
        let Some(&cuantos) = f.jefes.get(&(jefe.numero as i32)) else { return };
        let (dia, ahora) = (self.cofre_desde().0, self.premium_ahora());
        let mut cuentas = Vec::new();
        for (u, peleo) in self.pelearon_con_el_jefe(jefe, ui) {
            let cuenta = self.cuenta_de_usuario(u);
            if !peleo && self.users[u as usize].stats.elv < NIVEL_DE_COMPANERO || cuentas.contains(&cuenta) || self.cofre_del_staff(&cuenta) {
                continue;
            }
            let dio = self.con_libro(|l| l.fragmentos_de_jefe(&cuenta, cuantos as i64, &jefe.name, (dia, f.por_dia as i64), ahora));
            match dio {
                Some(0) => self.info(u, &format!("Hoy ya juntaste los {} fragmentos que dan los jefes por día.", f.por_dia)),
                Some(n) => self.cofre_avisar_fragmentos(u, &cuenta, n),
                None => {}
            }
            cuentas.push(cuenta);
        }
    }

    /// Los del Cofre de Reliquias que acaba de encontrar `ui`.
    pub(crate) fn cofre_fragmentos_de_reliquias(&mut self, ui: i16, nombre: &str) {
        let Some(n) = self.cofre_datos().map(|c| c.fragmentos.cofre_de_reliquias as i64) else { return };
        let (cuenta, ahora) = (self.cuenta_de_usuario(ui), self.premium_ahora());
        if !self.cofre_del_staff(&cuenta) && self.con_libro(|l| l.fragmentos_de_reliquias(&cuenta, n, nombre, ahora)).is_some() {
            self.cofre_avisar_fragmentos(ui, &cuenta, n);
        }
    }

    fn cofre_avisar_fragmentos(&mut self, ui: i16, cuenta: &str, n: i64) {
        let tiene = self.cofre_cuenta(cuenta).map_or(n, |c| c.fragmentos);
        self.aviso_dorado(1, ui, &format!("+{n} fragmentos: ya tenés {tiene}. Se cambian por armas en la Tienda Legión, solapa Cofre."));
        self.tienda_refrescar(ui);
    }
}

/// Dónde se corta una entrega, en las pruebas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CorteCofre {
    /// Anotado en el libro a quién va, y el personaje como estaba.
    Anotado,
    /// El personaje se guardó y el libro todavía no lo sabe.
    Guardado,
}

fn nombre_de(e: &Entrega) -> String {
    if e.objeto == 0 || e.cantidad == 1 { e.nombre.clone() } else { format!("{} x {}", e.cantidad, e.nombre) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fila(q: u8, partes: i32, cosas: usize) -> Fila {
        let v = |i: usize| (Ver { que: q, nombre: format!("{q}.{i}"), partes, ..Default::default() }, Da::Fragmentos(i as i64));
        Fila { ver: v(0).0, salen: (0..cosas).map(v).collect() }
    }

    fn datos() -> CofreLegion {
        CofreLegion { garantia_colgante: 10, garantia_arma: 50, ..Default::default() }
    }

    fn tabla() -> Vec<Fila> {
        use que::*;
        [(COLGANTE, 12_000, 1), (COLGANTE, 12_000, 1), (ARMA, 2400, 1), (LEGENDARIA, 1200, 1), (FRAGMENTOS, 62_400, 1), (COLOR, 30_000, 7)].map(|(q, p, n)| fila(q, p, n)).into()
    }

    #[test]
    fn un_millon_de_cofres_dan_lo_que_dice_la_tabla() {
        let (t, c) = (tabla(), datos());
        let mut salio = std::collections::BTreeMap::<String, i32>::new();
        const N: i32 = 1_000_000;
        for _ in 0..N {
            let (n, m) = al_azar().unwrap();
            // Sin garantías de por medio: cada uno como si fuera el primero.
            let r = sortear(&t, &c, Seguidos::default(), n, m).0;
            *salio.entry(if r.que == que::COLGANTE as i64 { format!("{}", n / 12_000) } else { r.premio }).or_default() += 1;
        }
        let cerca = |quien: &str, por: f64| {
            let (hay, va) = (salio[quien] as f64, N as f64 * por / 100.0);
            // Cinco desvíos: falla una vez cada dos millones.
            assert!((hay - va).abs() < 5.0 * va.sqrt(), "{quien}: {hay} y no {va}");
        };
        for (q, por) in [("0", 10.0), ("1", 10.0), ("2.0", 2.0), ("3.0", 1.0), ("4.0", 52.0)] {
            cerca(q, por);
        }
        (0..7).for_each(|i| cerca(&format!("8.{i}"), 25.0 / 7.0));
    }

    #[test]
    fn cada_numero_cae_en_su_fila() {
        let (t, c) = (tabla(), datos());
        let que = |n| sortear(&t, &c, Seguidos::default(), n, 0).0.que as u8;
        assert_eq!([0, 23_999, 24_000, 26_399, 26_400, 27_599, 27_600, 89_999, 90_000, PARTES - 1].map(que), [1, 1, 2, 2, 3, 3, 4, 4, 8, 8]);
    }

    #[test]
    fn las_garantias() {
        let (t, c) = (tabla(), datos());
        let s = |sin_colgante, sin_arma| Seguidos { sin_colgante, sin_arma };
        let r = |t: &[Fila], s, n| {
            let x = sortear(t, &c, s, n, 1).0;
            (x.que as u8, x.garantia, x.sin_colgante, x.sin_arma)
        };
        let ultimo = PARTES - 1;
        assert_eq!(r(&t, s(8, 48), ultimo), (que::COLOR, "".into(), 9, 49));
        assert_eq!(r(&t, s(9, 48), ultimo), (que::COLGANTE, POR_COLGANTE.into(), 0, 49));
        // Las dos a la vez: el arma, y el colgante en el que sigue.
        assert_eq!(r(&t, s(9, 49), ultimo), (que::ARMA, POR_ARMA.into(), 10, 0));
        assert_eq!(r(&t, s(10, 0), ultimo), (que::COLGANTE, POR_COLGANTE.into(), 0, 1));
        // Una legendaria también cuenta como arma, y con todos los colgantes no hay garantía.
        assert_eq!(r(&t, s(0, 10), 26_400), (que::LEGENDARIA, "".into(), 1, 0));
        assert_eq!(r(&t[2..], s(500, 0), ultimo), (que::COLOR, "".into(), 501, 1));
    }

    #[test]
    fn se_reparte_justo() {
        for n in 1..=7 {
            let v = (0..n).map(|_| (Ver::default(), Da::Fragmentos(1))).collect();
            let f = una_por_cosa(24_000, v);
            assert_eq!((f.len(), f.iter().map(|f| f.ver.partes).sum::<i32>()), (n, 24_000));
        }
    }
}
