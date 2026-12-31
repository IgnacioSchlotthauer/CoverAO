//! D-445 (P-16): casa de subastas (`[compat] casa_subastas`, con `subastas` y `correo`).
//!
//! Pedido del dueño: "falta un HUD para la subasta, tené en cuenta todos los features que
//! tendría". La subasta de D-179 es una sola a la vez para todo el servidor; con la opción, el
//! Subastador pasa a ser una casa de subastas con muchos lotes a la vez y una ventana en el
//! cliente nuevo ([`PaqueteExtra::CasaSubastas`]). Diseño completo en
//! `docs-migracion/SUBASTA.md`.
//!
//! - **Publicar** (al lado del Subastador, nivel [`NIVEL_MIN`]): un objeto del inventario (no
//!   equipado, no de newbie, no de facción, que se caiga al morir), cantidad, precio inicial,
//!   "comprar ya" opcional (mayor que el inicial) y la duración de [`DURACIONES`], que fija la
//!   comisión de publicación (un porcentaje del precio inicial, mínimo [`COMISION_MIN`]; no se
//!   devuelve). Hasta [`MAX_POR_JUGADOR`] abiertas por jugador y [`MAX_LOTES_CASA`] en total.
//! - **Ofertar** (desde cualquier lado, con oro encima): al menos [`LoteCasa::minima`] (el
//!   inicial, o la mejor oferta + [`AUMENTO_MIN_PCT`] %). El oro queda retenido; si alguien la
//!   supera, vuelve por correo. Una oferta en los últimos [`PRORROGA_S`] segundos la estira.
//!   Una oferta que llega al "comprar ya" compra.
//! - **Comprar ya**: paga el precio y termina la subasta en el momento.
//! - **Cancelar**: el vendedor, mientras no tenga ofertas (la comisión no vuelve).
//! - **Vencimiento**: con ofertas, el objeto va por correo al ganador y el oro (menos
//!   [`COMISION_VENTA_PCT`] %) al vendedor; sin ofertas, el objeto vuelve al vendedor.
//! - Nadie puede ofertar en lo suyo. Todo se valida en el servidor (oro, objeto, cantidades).
//! - Avisos por consola a los que están conectados (superado, vendido, ganado, vencido) y
//!   cartas del Subastador; la ventana abierta se actualiza sola.
//! - Todo se guarda en `Subastas/casa.txt` (lotes, historial y el próximo número) y sobrevive a
//!   un reinicio; el vencimiento es por hora real.
//!
//! Comandos del cliente nuevo (`PaqueteExtraCliente::Comando`): `CASA ABRIR`, `CASA LISTA`,
//! `CASA CERRAR`, `CASA PUBLICAR slot cantidad inicial compra_ya horas`, `CASA OFERTAR id
//! monto`, `CASA COMPRAR id` y `CASA CANCELAR id`. Con la opción, `/SUBASTA` abre la ventana,
//! `/SUBASTAR slot cantidad precio` publica por [`DURACION_POR_DEFECTO_H`] horas sin "comprar
//! ya" y `/OFERTAR id monto` oferta.

use crate::consts::MAXORO;
use crate::inv::{distancia, Obj};
use crate::send::font;
use crate::sociales::NO_HABILITADO;
use crate::subastas::NPC_SUBASTADOR;
use crate::world::World;
use ao_protocol::extra::{estado_lote, resultado_lote, LoteSubasta, LoteTerminado, ReglasCasa, MAX_HISTORIAL_CASA, MAX_LOTES_CASA};
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::VbResult;

/// (horas, % del precio inicial que se cobra al publicar).
pub const DURACIONES: [(u16, u8); 4] = [(6, 1), (12, 2), (24, 3), (48, 5)];
/// Duración de `/SUBASTAR` escrito en el chat.
pub const DURACION_POR_DEFECTO_H: u16 = 12;
/// Comisión mínima al publicar.
pub const COMISION_MIN: i32 = 10;
/// Porcentaje del precio final que se descuenta al vendedor.
pub const COMISION_VENTA_PCT: u8 = 5;
/// Cada oferta supera a la anterior al menos en este porcentaje (mínimo 1 moneda).
pub const AUMENTO_MIN_PCT: u8 = 5;
/// Nivel para publicar.
pub const NIVEL_MIN: u8 = 10;
/// Subastas abiertas a la vez por jugador.
pub const MAX_POR_JUGADOR: u8 = 10;
/// Una oferta con menos de esto por terminar la estira hasta esto.
pub const PRORROGA_S: i64 = 120;
/// Subastas terminadas que se guardan (de todos).
pub const MAX_HISTORIAL_GUARDADO: usize = 500;
const ARCHIVO: &str = "Subastas/casa.txt";
const EMISOR: &str = "Subastador";

/// Comisión de publicar con precio inicial `inicial` por `horas` (`None` si la duración no
/// existe).
pub fn comision_publicacion(inicial: i32, horas: u16) -> Option<i32> {
    let pct = DURACIONES.iter().find(|d| d.0 == horas)?.1 as i64;
    Some(((inicial.max(0) as i64 * pct / 100) as i32).max(COMISION_MIN))
}

/// Lo que recibe el vendedor por una venta de `precio`.
pub fn neto_venta(precio: i32) -> i32 {
    precio - (precio as i64 * COMISION_VENTA_PCT as i64 / 100) as i32
}

/// Un lote en venta.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoteCasa {
    pub id: i32,
    pub vendedor: String,
    pub obj: i16,
    pub cant: i16,
    pub inicial: i32,
    /// 0 = sin "comprar ya".
    pub compra_ya: i32,
    /// Mejor oferta (0 = ninguna).
    pub oferta: i32,
    pub ofertante: String,
    pub ofertas: i16,
    /// Hora de cierre (segundos desde 1970).
    pub vence: i64,
    /// Los que ofertaron alguna vez.
    pub postores: Vec<String>,
}

impl LoteCasa {
    /// Lo mínimo que hay que ofertar.
    pub fn minima(&self) -> i32 {
        if self.ofertante.is_empty() {
            self.inicial
        } else {
            let m = self.oferta as i64;
            (m + (m * AUMENTO_MIN_PCT as i64 / 100).max(1)).min(MAXORO as i64) as i32
        }
    }
}

/// Una subasta terminada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Terminada {
    pub vendedor: String,
    /// Vacío si venció o se canceló.
    pub comprador: String,
    pub obj: i16,
    pub cant: i16,
    pub precio: i32,
    /// [`resultado_lote::VENCIDA`], [`resultado_lote::CANCELADA`] o
    /// [`resultado_lote::VENDIDA`] (vendida a `comprador`).
    pub resultado: u8,
    pub cuando: i64,
}

/// Estado de la casa.
#[derive(Debug, Clone, Default)]
pub struct Casa {
    pub cargada: bool,
    pub proximo: i32,
    pub lotes: Vec<LoteCasa>,
    pub historial: Vec<Terminada>,
    /// Los que tienen la ventana abierta (índice y nombre, para no mandarle a otro que entró
    /// en el mismo índice).
    pub mirando: Vec<(i16, String)>,
    /// Segundos que se suman a la hora real (para las pruebas).
    pub desfase_s: i64,
}

impl Casa {
    /// El archivo: `N\tpróximo`, una línea `L\t...` por lote y `H\t...` por terminada.
    pub fn a_texto(&self) -> String {
        let mut s = format!("N\t{}\n", self.proximo);
        for l in &self.lotes {
            s += &format!(
                "L\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                l.id,
                l.vendedor,
                l.obj,
                l.cant,
                l.inicial,
                l.compra_ya,
                l.oferta,
                l.ofertante,
                l.ofertas,
                l.vence,
                l.postores.join(",")
            );
        }
        for h in &self.historial {
            s += &format!("H\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n", h.vendedor, h.comprador, h.obj, h.cant, h.precio, h.resultado, h.cuando);
        }
        s
    }

    /// Lee el archivo (las líneas que no se entienden se saltean).
    pub fn de_texto(s: &str) -> Casa {
        let mut c = Casa { cargada: true, ..Default::default() };
        for linea in s.lines() {
            let p: Vec<&str> = linea.split('\t').collect();
            match p.first().copied() {
                Some("N") if p.len() >= 2 => c.proximo = p[1].parse().unwrap_or(0),
                Some("L") if p.len() >= 12 => {
                    let l = (|| {
                        Some(LoteCasa {
                            id: p[1].parse().ok()?,
                            vendedor: p[2].to_string(),
                            obj: p[3].parse().ok()?,
                            cant: p[4].parse().ok()?,
                            inicial: p[5].parse().ok()?,
                            compra_ya: p[6].parse().ok()?,
                            oferta: p[7].parse().ok()?,
                            ofertante: p[8].to_string(),
                            ofertas: p[9].parse().ok()?,
                            vence: p[10].parse().ok()?,
                            postores: p[11].split(',').filter(|x| !x.is_empty()).map(String::from).collect(),
                        })
                    })();
                    if let Some(l) = l.filter(|l| !l.vendedor.is_empty() && l.obj > 0 && l.cant > 0) {
                        c.lotes.push(l);
                    }
                }
                Some("H") if p.len() >= 8 => {
                    let h = (|| {
                        Some(Terminada {
                            vendedor: p[1].to_string(),
                            comprador: p[2].to_string(),
                            obj: p[3].parse().ok()?,
                            cant: p[4].parse().ok()?,
                            precio: p[5].parse().ok()?,
                            resultado: p[6].parse().ok()?,
                            cuando: p[7].parse().ok()?,
                        })
                    })();
                    c.historial.extend(h);
                }
                _ => {}
            }
        }
        let max_id = c.lotes.iter().map(|l| l.id).max().unwrap_or(0);
        c.proximo = c.proximo.max(max_id + 1).max(1);
        c
    }

    fn lote(&self, id: i32) -> Option<&LoteCasa> {
        self.lotes.iter().find(|l| l.id == id)
    }
}

/// Reglas que se muestran en la ventana.
pub fn reglas() -> ReglasCasa {
    ReglasCasa {
        duraciones: DURACIONES.to_vec(),
        comision_minima: COMISION_MIN,
        comision_venta_pct: COMISION_VENTA_PCT,
        aumento_minimo_pct: AUMENTO_MIN_PCT,
        nivel_minimo: NIVEL_MIN,
        max_por_jugador: MAX_POR_JUGADOR,
    }
}

/// Mismo nombre de personaje (sin distinguir mayúsculas).
fn mismo(a: &str, b: &str) -> bool {
    !a.is_empty() && a.to_uppercase() == b.to_uppercase()
}

/// Lo que `quien` ya tiene puesto en `l`: si va ganando, subir la oferta o comprar ya le cuesta sólo la diferencia.
fn ya_puesto(l: &LoteCasa, quien: &str) -> i32 {
    if mismo(&l.ofertante, quien) {
        l.oferta
    } else {
        0
    }
}

/// El tipo con el que la casa clasifica `o`: su `ObjType`, pero los cascos y los escudos, que en los datos
/// son armaduras con `SubTipo` 1 y 2, van con el 17 y el 16.
fn tipo_de_lote(o: &ao_data::objs::ObjData) -> u8 {
    match (o.obj_type, o.sub_tipo) {
        (3, 1) => 17,
        (3, 2) => 16,
        (t, _) => t.clamp(0, 255) as u8,
    }
}

impl World {
    /// Hora de la casa (segundos desde 1970, más el desfase de las pruebas).
    pub fn casa_ahora(&self) -> i64 {
        let real = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
        real + self.sociales.casa.desfase_s
    }

    fn casa_cargar(&mut self) {
        if self.sociales.casa.cargada {
            return;
        }
        let desfase = self.sociales.casa.desfase_s;
        let texto = std::fs::read_to_string(self.paths.save(ARCHIVO)).unwrap_or_default();
        let mut c = Casa::de_texto(&texto);
        c.desfase_s = desfase;
        c.mirando = std::mem::take(&mut self.sociales.casa.mirando);
        self.sociales.casa = c;
    }

    /// D-550: un personaje cambió de nombre.
    pub(crate) fn casa_renombrar(&mut self, viejo: &str, nuevo: &str) {
        self.casa_cargar();
        let c = &mut self.sociales.casa;
        let lotes = c.lotes.iter_mut().flat_map(|l| [&mut l.vendedor, &mut l.ofertante].into_iter().chain(l.postores.iter_mut()));
        let terminadas = c.historial.iter_mut().flat_map(|t| [&mut t.vendedor, &mut t.comprador]);
        let mut hay = false;
        for n in lotes.chain(terminadas).filter(|n| n.eq_ignore_ascii_case(viejo)) {
            *n = nuevo.to_string();
            hay = true;
        }
        if hay {
            self.casa_guardar();
        }
    }

    /// D-566: ¿vende algo o tiene la mejor oferta en algún lote?
    pub(crate) fn casa_participa(&mut self, nombre: &str) -> bool {
        self.casa_cargar();
        self.sociales.casa.lotes.iter().any(|l| mismo(&l.vendedor, nombre) || mismo(&l.ofertante, nombre))
    }

    fn casa_guardar(&mut self) {
        let p = self.paths.save(ARCHIVO);
        let texto = self.sociales.casa.a_texto();
        let r = (|| -> std::io::Result<()> {
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, texto)?;
            std::fs::rename(&tmp, &p)
        })();
        if let Err(e) = r {
            tracing::error!("No se pudo guardar la casa de subastas {}: {e}", p.display());
        }
    }

    fn casa_habilitada(&mut self, ui: i16) -> bool {
        if self.opts.casa_subastas && self.opts.subastas && self.opts.correo {
            self.casa_cargar();
            true
        } else {
            self.info(ui, NO_HABILITADO);
            false
        }
    }

    fn casa_nombre_obj(&self, oi: i16) -> String {
        self.obj(oi).map(|o| o.name.clone()).unwrap_or_else(|_| format!("objeto {oi}"))
    }

    /// Avisa por consola a `nombre` si está conectado.
    fn casa_avisar(&mut self, nombre: &str, m: &str) {
        let ui = self.usuario_conectado(nombre);
        if ui > 0 {
            self.write_console_msg(1, ui, m, font::GUILD);
        }
    }

    fn casa_log(&mut self, m: String) {
        let l = format!("{} {m}", self.fecha_hora());
        self.append_log("Subastas.log", &[l]);
    }

    fn casa_entiende(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= ao_protocol::extra::VERSION_CASA_SUBASTAS
    }

    /// El paquete de la casa para `ui`.
    pub fn casa_paquete(&self, ui: i16, abrir: bool) -> PaqueteExtra {
        let yo = self.users[ui as usize].name.clone();
        let ahora = self.casa_ahora();
        let c = &self.sociales.casa;
        let mut lotes: Vec<&LoteCasa> = c.lotes.iter().collect();
        lotes.sort_by_key(|l| (l.vence, l.id));
        let lotes = lotes
            .into_iter()
            .take(MAX_LOTES_CASA)
            .map(|l| {
                let (grh, tipo, nivel, nombre) = match self.obj(l.obj) {
                    // Cascos y escudos son armaduras con `SubTipo`: van con el número que la casa filtra (D-587).
                    Ok(o) => (o.grh_index, tipo_de_lote(o), o.min_elv, o.name.clone()),
                    Err(_) => (0, 0, 0, format!("objeto {}", l.obj)),
                };
                let estado = if mismo(&l.vendedor, &yo) {
                    estado_lote::MIO
                } else if mismo(&l.ofertante, &yo) {
                    estado_lote::GANANDO
                } else if l.postores.iter().any(|p| mismo(p, &yo)) {
                    estado_lote::SUPERADO
                } else {
                    estado_lote::NINGUNO
                };
                LoteSubasta {
                    id: l.id,
                    obj: l.obj,
                    grh,
                    nombre,
                    tipo,
                    nivel,
                    cantidad: l.cant,
                    vendedor: l.vendedor.clone(),
                    precio_inicial: l.inicial,
                    oferta: l.oferta,
                    ofertas: l.ofertas,
                    minima: l.minima(),
                    compra_ya: l.compra_ya,
                    restante_s: (l.vence - ahora).clamp(0, i32::MAX as i64) as i32,
                    estado,
                }
            })
            .collect();
        let historial = c
            .historial
            .iter()
            .rev()
            .filter_map(|h| {
                let (resultado, otro) = if mismo(&h.vendedor, &yo) {
                    let r = if h.resultado == resultado_lote::VENDIDA && !h.comprador.is_empty() { resultado_lote::VENDIDA } else { h.resultado };
                    (r, h.comprador.clone())
                } else if !h.comprador.is_empty() && mismo(&h.comprador, &yo) {
                    (resultado_lote::COMPRADA, h.vendedor.clone())
                } else {
                    return None;
                };
                let (grh, nombre) = match self.obj(h.obj) {
                    Ok(o) => (o.grh_index, o.name.clone()),
                    Err(_) => (0, format!("objeto {}", h.obj)),
                };
                Some(LoteTerminado {
                    obj: h.obj,
                    grh,
                    nombre,
                    cantidad: h.cant,
                    precio: h.precio,
                    resultado,
                    otro,
                    hace_s: (ahora - h.cuando).clamp(0, i32::MAX as i64) as i32,
                })
            })
            .take(MAX_HISTORIAL_CASA)
            .collect();
        PaqueteExtra::CasaSubastas { abrir, reglas: reglas(), lotes, historial }
    }

    /// Manda la casa a `ui` (si su cliente la entiende).
    fn casa_mandar(&mut self, ui: i16, abrir: bool) {
        if self.casa_entiende(ui) {
            let b = self.casa_paquete(ui, abrir).bytes();
            self.write_raw(ui, &b);
        }
    }

    /// Actualiza la ventana de los que la tienen abierta.
    fn casa_refrescar(&mut self) {
        let mirando = std::mem::take(&mut self.sociales.casa.mirando);
        let mut siguen = Vec::new();
        for (ui, n) in mirando {
            let ok = ui > 0 && (ui as usize) < self.users.len() && self.users[ui as usize].flags.user_logged && self.users[ui as usize].name == n;
            if ok {
                self.casa_mandar(ui, false);
                siguen.push((ui, n));
            }
        }
        self.sociales.casa.mirando = siguen;
    }

    /// Abre la ventana (clic en el Subastador o `/SUBASTA`).
    pub fn casa_abrir(&mut self, ui: i16) {
        if !self.casa_habilitada(ui) {
            return;
        }
        if !self.casa_entiende(ui) {
            let n = self.sociales.casa.lotes.len();
            self.info(ui, &format!("Subastas> Hay {n} subastas abiertas. La casa de subastas se usa con el cliente nuevo."));
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.sociales.casa.mirando.retain(|(i, _)| *i != ui);
        self.sociales.casa.mirando.push((ui, n));
        self.casa_mandar(ui, true);
    }

    /// `CASA ...` del cliente nuevo.
    pub fn comando_casa(&mut self, ui: i16, args: &str) -> VbResult<()> {
        let (sub, resto) = args.trim().split_once(' ').unwrap_or((args.trim(), ""));
        let nums: Vec<i64> = resto.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        match sub.to_uppercase().as_str() {
            "ABRIR" => self.casa_abrir(ui),
            "LISTA" => {
                if self.casa_habilitada(ui) {
                    self.casa_mandar(ui, false);
                }
            }
            "CERRAR" => self.sociales.casa.mirando.retain(|(i, _)| *i != ui),
            "PUBLICAR" if nums.len() == 5 => self.casa_publicar(ui, nums[0], nums[1], nums[2], nums[3], nums[4])?,
            "OFERTAR" if nums.len() == 2 => self.casa_ofertar(ui, nums[0], nums[1])?,
            "COMPRAR" if nums.len() == 1 => self.casa_comprar(ui, nums[0])?,
            "CANCELAR" if nums.len() == 1 => self.casa_cancelar(ui, nums[0]),
            _ => self.info(ui, "Uso: CASA ABRIR | PUBLICAR slot cantidad inicial compra_ya horas | OFERTAR id monto | COMPRAR id | CANCELAR id."),
        }
        Ok(())
    }

    /// `/SUBASTAR slot cantidad precio` con la casa: publica por la duración por defecto.
    pub fn casa_subastar_chat(&mut self, ui: i16, args: &str) -> VbResult<()> {
        let p: Vec<i64> = args.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if p.len() != 3 {
            self.info(ui, "Elegí un objeto del inventario y escribí /SUBASTAR PRECIO [CANTIDAD], o usá la ventana del Subastador.");
            return Ok(());
        }
        self.casa_publicar(ui, p[0], p[1], p[2], 0, DURACION_POR_DEFECTO_H as i64)
    }

    /// `/OFERTAR id monto` con la casa.
    pub fn casa_ofertar_chat(&mut self, ui: i16, args: &str) -> VbResult<()> {
        let p: Vec<i64> = args.split_whitespace().filter_map(|x| x.parse().ok()).collect();
        if p.len() != 2 {
            self.info(ui, "Para ofertar abrí /SUBASTA, elegí el objeto y tocá Ofertar.");
            return Ok(());
        }
        self.casa_ofertar(ui, p[0], p[1])
    }

    /// Publica un objeto del inventario.
    pub fn casa_publicar(&mut self, ui: i16, slot: i64, cant: i64, inicial: i64, compra_ya: i64, horas: i64) -> VbResult<()> {
        if !self.casa_habilitada(ui) {
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let es_subastador = tn > 0 && self.npc(tn as i32).map(|n| n.npc_type == NPC_SUBASTADOR).unwrap_or(false);
        if !es_subastador {
            self.info(ui, "Para publicar tenés que hacer clic en el Subastador.");
            return Ok(());
        }
        if distancia(self.npcs[tn as usize].pos, self.users[ui as usize].pos) > 3 {
            self.info(ui, "Estás demasiado lejos del Subastador.");
            return Ok(());
        }
        if self.users[ui as usize].stats.elv < NIVEL_MIN {
            self.info(ui, &format!("Tenés que ser nivel {NIVEL_MIN} para subastar."));
            return Ok(());
        }
        let Some(comision) = u16::try_from(horas).ok().and_then(|h| comision_publicacion(inicial.clamp(0, MAXORO as i64) as i32, h)) else {
            self.info(ui, "Duración incorrecta.");
            return Ok(());
        };
        if !(1..=MAXORO as i64).contains(&inicial) {
            self.info(ui, "El precio inicial tiene que ser mayor a cero.");
            return Ok(());
        }
        if compra_ya != 0 && !(inicial + 1..=MAXORO as i64).contains(&compra_ya) {
            self.info(ui, "El precio de \"comprar ya\" tiene que ser mayor que el inicial.");
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        let mias = self.sociales.casa.lotes.iter().filter(|l| mismo(&l.vendedor, &yo)).count();
        if mias >= MAX_POR_JUGADOR as usize {
            self.info(ui, &format!("Ya tenés {MAX_POR_JUGADOR} subastas abiertas. Esperá a que termine alguna."));
            return Ok(());
        }
        if self.sociales.casa.lotes.len() >= MAX_LOTES_CASA {
            self.info(ui, "La casa de subastas está llena. Probá más tarde.");
            return Ok(());
        }
        let max = self.users[ui as usize].invent.max_slots as i64;
        if !(1..=max).contains(&slot) || !self.users[ui as usize].invent.valido(slot as i32) || cant < 1 {
            self.info(ui, "Elegí un objeto del inventario.");
            return Ok(());
        }
        let s = *self.users[ui as usize].invent.slot(slot as i32)?;
        if s.obj_index <= 0 || (s.amount as i64) < cant {
            self.info(ui, "No tenés esa cantidad.");
            return Ok(());
        }
        if s.equipped != 0 {
            self.info(ui, "No podés subastar algo que tenés equipado.");
            return Ok(());
        }
        let o = self.obj(s.obj_index)?;
        let de_faccion = o.real == 1 || o.caos == 1 || o.milicia == 1;
        if o.newbie == 1 || de_faccion || !self.item_se_cae(s.obj_index)? {
            self.info(ui, "Ese objeto no se puede subastar.");
            return Ok(());
        }
        if self.users[ui as usize].stats.gld < comision {
            self.info(ui, &format!("Necesitás {comision} monedas de oro encima para la comisión de publicación."));
            return Ok(());
        }
        let cant = cant as i16;
        self.users[ui as usize].stats.gld -= comision;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        self.quitar_user_inv_item(ui, slot as u8, cant)?;
        self.update_user_inv(false, ui, slot as u8)?;
        self.guardar_ahora(ui);
        let id = self.sociales.casa.proximo.max(1);
        self.sociales.casa.proximo = id + 1;
        let vence = self.casa_ahora() + horas * 3600;
        self.sociales.casa.lotes.push(LoteCasa {
            id,
            vendedor: yo.clone(),
            obj: s.obj_index,
            cant,
            inicial: inicial as i32,
            compra_ya: compra_ya as i32,
            vence,
            ..Default::default()
        });
        self.casa_guardar();
        let n = self.casa_nombre_obj(s.obj_index);
        self.info(ui, &format!("Subastas> Publicaste {cant} {n} (subasta {id}, {horas} horas). Pagaste {comision} monedas de comisión."));
        self.casa_log(format!("{yo} publica #{id}: {} x{cant} desde {inicial} (ya {compra_ya}) {horas}h, comision {comision}", s.obj_index));
        self.casa_refrescar();
        Ok(())
    }

    /// Devuelve por correo el oro de la mejor oferta de `l` a quien la hizo.
    fn casa_devolver_oferta(&mut self, l: &LoteCasa) {
        if l.ofertante.is_empty() || l.oferta <= 0 {
            return;
        }
        let n = self.casa_nombre_obj(l.obj);
        let t = format!("Tu oferta por {} {n} (subasta {}) fue superada. Te devolvemos tus {} monedas de oro.", l.cant, l.id, l.oferta);
        self.correo_sistema(&l.ofertante, EMISOR, &t, None, l.oferta);
        let aviso = format!("Subastas> Superaron tu oferta por {} {n}. Tu oro vuelve por correo.", l.cant);
        self.casa_avisar(&l.ofertante.clone(), &aviso);
    }

    /// Valida que `ui` pueda pagar `monto` por el lote `id`; devuelve el lote.
    fn casa_validar_pago(&mut self, ui: i16, id: i64, monto: i64) -> Option<LoteCasa> {
        let Some(l) = i32::try_from(id).ok().and_then(|id| self.sociales.casa.lote(id)).cloned() else {
            self.info(ui, "Esa subasta ya no existe.");
            return None;
        };
        let yo = self.users[ui as usize].name.clone();
        if mismo(&yo, &l.vendedor) {
            self.info(ui, "No podés ofertar en tu propia subasta.");
            return None;
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return None;
        }
        if !(1..=MAXORO as i64).contains(&monto) || (self.users[ui as usize].stats.gld as i64) < monto - ya_puesto(&l, &yo) as i64 {
            self.info(ui, "No tenés esa cantidad de oro encima.");
            return None;
        }
        Some(l)
    }

    fn casa_cobrar(&mut self, ui: i16, monto: i32) {
        self.users[ui as usize].stats.gld -= monto;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
    }

    /// Oferta `monto` por el lote `id`.
    pub fn casa_ofertar(&mut self, ui: i16, id: i64, monto: i64) -> VbResult<()> {
        if !self.casa_habilitada(ui) {
            return Ok(());
        }
        let Some(l) = self.casa_validar_pago(ui, id, monto.min(i32::MAX as i64).max(0)) else { return Ok(()) };
        if l.compra_ya > 0 && monto >= l.compra_ya as i64 {
            return self.casa_comprar(ui, id);
        }
        if monto < l.minima() as i64 {
            self.info(ui, &format!("Tu oferta tiene que ser de al menos {} monedas de oro.", l.minima()));
            return Ok(());
        }
        let monto = monto as i32;
        let yo = self.users[ui as usize].name.clone();
        let puesto = ya_puesto(&l, &yo);
        self.casa_cobrar(ui, monto - puesto);
        self.guardar_ahora(ui);
        if puesto == 0 {
            self.casa_devolver_oferta(&l);
        }
        let ahora = self.casa_ahora();
        if let Some(x) = self.sociales.casa.lotes.iter_mut().find(|x| x.id == l.id) {
            x.oferta = monto;
            x.ofertante = yo.clone();
            x.ofertas = x.ofertas.saturating_add(1);
            if !x.postores.iter().any(|p| mismo(p, &yo)) {
                x.postores.push(yo.clone());
            }
            if x.vence - ahora < PRORROGA_S {
                x.vence = ahora + PRORROGA_S;
            }
        }
        self.casa_guardar();
        let n = self.casa_nombre_obj(l.obj);
        self.info(ui, &format!("Subastas> Ofertaste {monto} monedas de oro por {} {n}. Si te superan, el oro vuelve por correo.", l.cant));
        self.casa_avisar(&l.vendedor.clone(), &format!("Subastas> {yo} ofertó {monto} por tu {} {n}.", l.cant));
        self.casa_log(format!("{yo} oferta {monto} en #{}", l.id));
        self.casa_refrescar();
        Ok(())
    }

    /// "Comprar ya".
    pub fn casa_comprar(&mut self, ui: i16, id: i64) -> VbResult<()> {
        if !self.casa_habilitada(ui) {
            return Ok(());
        }
        let precio = i32::try_from(id).ok().and_then(|i| self.sociales.casa.lote(i)).map(|l| l.compra_ya).unwrap_or(0);
        let Some(l) = self.casa_validar_pago(ui, id, precio.max(1) as i64) else { return Ok(()) };
        if l.compra_ya <= 0 {
            self.info(ui, "Esa subasta no tiene \"comprar ya\".");
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        let puesto = ya_puesto(&l, &yo);
        self.casa_cobrar(ui, (l.compra_ya - puesto).max(0));
        self.guardar_ahora(ui);
        if puesto == 0 {
            self.casa_devolver_oferta(&l);
        }
        self.sociales.casa.lotes.retain(|x| x.id != l.id);
        self.casa_vender(&l, &yo, l.compra_ya);
        self.casa_guardar();
        self.casa_refrescar();
        Ok(())
    }

    /// El vendedor cancela una subasta sin ofertas.
    pub fn casa_cancelar(&mut self, ui: i16, id: i64) {
        if !self.casa_habilitada(ui) {
            return;
        }
        let yo = self.users[ui as usize].name.clone();
        let Some(l) = i32::try_from(id).ok().and_then(|id| self.sociales.casa.lote(id)).cloned() else {
            self.info(ui, "Esa subasta ya no existe.");
            return;
        };
        if !mismo(&l.vendedor, &yo) {
            self.info(ui, "Sólo el vendedor puede cancelar la subasta.");
            return;
        }
        if !l.ofertante.is_empty() {
            self.info(ui, "No se puede cancelar una subasta con ofertas.");
            return;
        }
        self.sociales.casa.lotes.retain(|x| x.id != l.id);
        let n = self.casa_nombre_obj(l.obj);
        let t = format!("Cancelaste la subasta de {} {n}. Te devolvemos el objeto.", l.cant);
        self.correo_sistema(&l.vendedor, EMISOR, &t, Some(Obj { obj_index: l.obj, amount: l.cant }), 0);
        self.casa_historial(&l, "", 0, resultado_lote::CANCELADA);
        self.info(ui, &format!("Subastas> Cancelaste la subasta de {} {n}; el objeto vuelve por correo.", l.cant));
        self.casa_log(format!("{yo} cancela #{}", l.id));
        self.casa_guardar();
        self.casa_refrescar();
    }

    fn casa_historial(&mut self, l: &LoteCasa, comprador: &str, precio: i32, resultado: u8) {
        let cuando = self.casa_ahora();
        let h = &mut self.sociales.casa.historial;
        h.push(Terminada { vendedor: l.vendedor.clone(), comprador: comprador.into(), obj: l.obj, cant: l.cant, precio, resultado, cuando });
        if h.len() > MAX_HISTORIAL_GUARDADO {
            let sobran = h.len() - MAX_HISTORIAL_GUARDADO;
            h.drain(..sobran);
        }
    }

    /// Entrega una venta: el objeto a `comprador` y el oro (menos la comisión) al vendedor.
    fn casa_vender(&mut self, l: &LoteCasa, comprador: &str, precio: i32) {
        let n = self.casa_nombre_obj(l.obj);
        let neto = neto_venta(precio);
        let t = format!("¡Ganaste la subasta de {} {n} por {precio} monedas de oro!", l.cant);
        self.correo_sistema(comprador, EMISOR, &t, Some(Obj { obj_index: l.obj, amount: l.cant }), 0);
        let t = format!(
            "Vendiste {} {n} en la subasta a {comprador} por {precio} monedas de oro. Con la comisión del {COMISION_VENTA_PCT} % te quedan {neto}.",
            l.cant
        );
        self.correo_sistema(&l.vendedor, EMISOR, &t, None, neto);
        self.casa_avisar(comprador, &format!("Subastas> ¡Ganaste {} {n} por {precio}! Te llega por correo.", l.cant));
        self.casa_avisar(&l.vendedor.clone(), &format!("Subastas> Vendiste {} {n} a {comprador} por {precio}. El oro te llega por correo.", l.cant));
        self.casa_historial(l, comprador, precio, resultado_lote::VENDIDA);
        self.casa_log(format!("cierre #{}: {} x{} de {} a {comprador} por {precio} (neto {neto})", l.id, l.obj, l.cant, l.vendedor));
    }

    /// Cierra las subastas vencidas a la hora `ahora`.
    pub fn casa_vencer(&mut self, ahora: i64) {
        let (vencidas, siguen): (Vec<LoteCasa>, Vec<LoteCasa>) = std::mem::take(&mut self.sociales.casa.lotes).into_iter().partition(|l| l.vence <= ahora);
        self.sociales.casa.lotes = siguen;
        if vencidas.is_empty() {
            return;
        }
        for l in &vencidas {
            if l.ofertante.is_empty() {
                let n = self.casa_nombre_obj(l.obj);
                let t = format!("Nadie ofertó por tu subasta de {} {n}. Te devolvemos el objeto.", l.cant);
                self.correo_sistema(&l.vendedor, EMISOR, &t, Some(Obj { obj_index: l.obj, amount: l.cant }), 0);
                self.casa_avisar(&l.vendedor.clone(), &format!("Subastas> Tu subasta de {} {n} terminó sin ofertas; el objeto vuelve por correo.", l.cant));
                self.casa_historial(l, "", 0, resultado_lote::VENCIDA);
                self.casa_log(format!("vence #{} sin ofertas: {} x{} vuelve a {}", l.id, l.obj, l.cant, l.vendedor));
            } else {
                let (c, p) = (l.ofertante.clone(), l.oferta);
                self.casa_vender(l, &c, p);
            }
        }
        self.casa_guardar();
        self.casa_refrescar();
    }

    /// Cada segundo.
    pub fn casa_segundo(&mut self) {
        self.casa_cargar();
        if self.sociales.casa.lotes.is_empty() {
            return;
        }
        let ahora = self.casa_ahora();
        if self.sociales.casa.lotes.iter().any(|l| l.vence <= ahora) {
            self.casa_vencer(ahora);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comisiones_y_minima() {
        assert_eq!(comision_publicacion(1000, 6), Some(10));
        assert_eq!(comision_publicacion(10_000, 12), Some(200));
        assert_eq!(comision_publicacion(10_000, 48), Some(500));
        assert_eq!(comision_publicacion(10, 24), Some(COMISION_MIN));
        assert_eq!(comision_publicacion(1000, 7), None);
        assert_eq!(neto_venta(1000), 950);
        assert_eq!(neto_venta(19), 19);
        let l = LoteCasa { inicial: 1000, ..Default::default() };
        assert_eq!(l.minima(), 1000);
        let l = LoteCasa { oferta: 1000, ofertante: "Ana".into(), ..l };
        assert_eq!(l.minima(), 1050);
        let l = LoteCasa { oferta: 10, ..l };
        assert_eq!(l.minima(), 11);
    }

    #[test]
    fn archivo_ida_y_vuelta() {
        let c = Casa {
            cargada: true,
            proximo: 8,
            lotes: vec![
                LoteCasa {
                    id: 3,
                    vendedor: "Ana María".into(),
                    obj: 2,
                    cant: 1,
                    inicial: 1000,
                    compra_ya: 5000,
                    oferta: 1200,
                    ofertante: "Pepe".into(),
                    ofertas: 2,
                    vence: 1_800_000_000,
                    postores: vec!["Juan".into(), "Pepe".into()],
                },
                LoteCasa { id: 7, vendedor: "Juan".into(), obj: 38, cant: 100, inicial: 50, vence: 1_800_000_100, ..Default::default() },
            ],
            historial: vec![Terminada { vendedor: "Ana María".into(), comprador: "Pepe".into(), obj: 2, cant: 1, precio: 900, resultado: 0, cuando: 1_700_000_000 }],
            ..Default::default()
        };
        let d = Casa::de_texto(&c.a_texto());
        assert_eq!((d.proximo, &d.lotes, &d.historial), (8, &c.lotes, &c.historial));
        // El próximo número nunca repite uno en uso; líneas rotas se saltean.
        let d = Casa::de_texto("N\t1\nL\t9\tPepe\t2\t1\t10\t0\t0\t\t0\t5\t\nL\troto\nH\tx\n");
        assert_eq!((d.proximo, d.lotes.len(), d.historial.len()), (10, 1, 0));
    }
}
