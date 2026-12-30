//! D-445 (P-16): ventana de la casa de subastas (pedido del dueño: "falta un HUD para la
//! subasta, tené en cuenta todos los features que tendría").
//!
//! Se abre al hacer clic en el Subastador o con `/SUBASTA` (el servidor manda
//! [`PaqueteExtra::CasaSubastas`](ao_protocol::PaqueteExtra::CasaSubastas) con `abrir`) y se
//! actualiza sola cuando cambia algo. Las acciones son comandos `CASA ...` del servidor nuevo
//! (`ao-game/src/casa_subastas.rs`); el diseño está en `docs-migracion/SUBASTA.md`.
//!
//! Solapas:
//! - **Comprar**: los lotes con ícono, cantidad, vendedor, precio, "comprar ya" y tiempo; buscar
//!   por nombre, filtrar por tipo, nivel, lo que puede usar la clase y "comprar ya", y ordenar.
//!   A la derecha el lote elegido: datos del objeto, oferta mínima (regla del aumento), ofertar,
//!   comprar ya y cancelar (si es propio y sin ofertas).
//! - **Vender**: el inventario en cuadros; cantidad, precio inicial, "comprar ya" opcional,
//!   duración (con su comisión) y lo que se cobra al vender.
//! - **Mis ventas** y **Mis ofertas**: lo propio en venta y aquello en lo que se ofertó (vas
//!   ganando / te superaron), más las terminadas. Lo que se gana y el oro de lo vendido llegan
//!   por correo.

use ao_protocol::extra::{estado_lote, resultado_lote, LoteSubasta, LoteTerminado, ReglasCasa};
use macroquad::prelude::*;

use crate::app::{App, Item, CLASES};
use crate::datos_juego::{miles, DatosJuego};
use crate::gm_mod::normalizar;
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};

// ------------------------------------------------------------------ Lógica (sin pantalla)

/// Categorías del filtro por tipo: nombre y `ObjType`s (vacío: todos; "Otros": lo que no
/// entra en ninguna).
pub const TIPOS: [(&str, &[u8]); 10] = [
    ("Todo", &[]),
    ("Armas", &[2, 46]),
    ("Flechas", &[32]),
    ("Armaduras", &[3]),
    ("Cascos", &[17]),
    ("Escudos", &[16]),
    ("Anillos", &[18, 47]),
    ("Pociones", &[11, 50, 1, 13]),
    ("Materiales", &[14, 23, 29, 30, 33, 34, 42]),
    ("Otros", &[]),
];
const TIPO_OTROS: usize = 9;

/// ¿El tipo `t` entra en la categoría `c` de [`TIPOS`]?
pub fn en_categoria(t: u8, c: usize) -> bool {
    match c {
        0 => true,
        TIPO_OTROS => !TIPOS[1..TIPO_OTROS].iter().any(|(_, ts)| ts.contains(&t)),
        c => TIPOS.get(c).is_some_and(|(_, ts)| ts.contains(&t)),
    }
}

pub const ORDENES: [&str; 6] = ["Terminan antes", "Terminan después", "Más baratos", "Más caros", "Por nombre", "Por nivel"];

/// Precio que se ve: la mejor oferta o, sin ofertas, el inicial.
pub fn precio_actual(l: &LoteSubasta) -> i32 {
    if l.oferta > 0 {
        l.oferta
    } else {
        l.precio_inicial
    }
}

/// Filtros de "Comprar".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filtro {
    pub texto: String,
    pub tipo: usize,
    /// Nivel máximo del objeto (vacío: cualquiera).
    pub nivel_max: String,
    pub solo_compra_ya: bool,
    pub orden: usize,
}

/// Índices de `lotes` que pasan el filtro, en el orden pedido. `usable` dice si la clase del
/// personaje puede usar el lote (para "Sólo lo que puedo usar").
pub fn filtrar(lotes: &[LoteSubasta], f: &Filtro, usable: &dyn Fn(&LoteSubasta) -> bool) -> Vec<usize> {
    let q = normalizar(f.texto.trim());
    let palabras: Vec<&str> = q.split_whitespace().collect();
    let nivel: Option<u8> = f.nivel_max.trim().parse().ok();
    let mut v: Vec<usize> = lotes
        .iter()
        .enumerate()
        .filter(|(_, l)| {
            let n = normalizar(&l.nombre);
            palabras.iter().all(|p| n.contains(p) || normalizar(&l.vendedor).contains(p))
                && en_categoria(l.tipo, f.tipo)
                && nivel.map_or(true, |m| l.nivel <= m)
                && (!f.solo_compra_ya || l.compra_ya > 0)
                && usable(l)
        })
        .map(|(i, _)| i)
        .collect();
    match f.orden {
        1 => v.sort_by_key(|&i| (std::cmp::Reverse(lotes[i].restante_s), lotes[i].id)),
        2 => v.sort_by_key(|&i| (precio_actual(&lotes[i]), lotes[i].restante_s)),
        3 => v.sort_by_key(|&i| (std::cmp::Reverse(precio_actual(&lotes[i])), lotes[i].restante_s)),
        4 => v.sort_by_key(|&i| (normalizar(&lotes[i].nombre), lotes[i].restante_s)),
        5 => v.sort_by_key(|&i| (lotes[i].nivel, lotes[i].restante_s)),
        _ => v.sort_by_key(|&i| (lotes[i].restante_s, lotes[i].id)),
    }
    v
}

/// "2 d 3 h", "5 h 12 min", "12 min", "45 s" o "Terminada".
pub fn texto_tiempo(s: i64) -> String {
    match s {
        s if s <= 0 => "Terminada".into(),
        s if s < 60 => format!("{s} s"),
        s if s < 3600 => format!("{} min", s / 60),
        s if s < 86_400 => format!("{} h {} min", s / 3600, s % 3600 / 60),
        s => format!("{} d {} h", s / 86_400, s % 86_400 / 3600),
    }
}

/// Segundos que le quedan a un lote que tenía `restante_s` hace `pasado` segundos.
pub fn restante(restante_s: i32, pasado: f64) -> i64 {
    restante_s as i64 - pasado.max(0.0) as i64
}

/// Comisión de publicar (la misma cuenta que el servidor).
pub fn comision(reglas: &ReglasCasa, inicial: i64, horas: u16) -> Option<i64> {
    let pct = reglas.duraciones.iter().find(|d| d.0 == horas)?.1 as i64;
    Some((inicial.max(0) * pct / 100).max(reglas.comision_minima as i64))
}

/// Lo que recibe el vendedor por una venta de `precio`.
pub fn neto(reglas: &ReglasCasa, precio: i64) -> i64 {
    precio - precio * reglas.comision_venta_pct as i64 / 100
}

/// Lee un número escrito (acepta puntos de miles; vacío = `None`).
fn numero(s: &str) -> Option<i64> {
    let t: String = s.trim().chars().filter(|c| *c != '.').collect();
    t.parse().ok()
}

/// `CASA PUBLICAR slot cantidad inicial compra_ya horas`.
#[allow(clippy::too_many_arguments)]
pub fn comando_publicar(slot: Option<usize>, it: Option<&Item>, cant: &str, inicial: &str, compra_ya: &str, horas: Option<u16>, oro: i64, reglas: &ReglasCasa) -> Result<String, String> {
    let (Some(s), Some(it)) = (slot, it.filter(|i| !i.vacio())) else { return Err("Elegí un objeto de tu inventario.".into()) };
    if it.equipado {
        return Err("No podés subastar algo que tenés equipado.".into());
    }
    let Some(c) = numero(cant).filter(|c| (1..=it.cantidad as i64).contains(c)) else {
        return Err(format!("La cantidad va de 1 a {}.", it.cantidad));
    };
    let Some(ini) = numero(inicial).filter(|v| *v > 0) else { return Err("Poné el precio inicial.".into()) };
    let ya = if compra_ya.trim().is_empty() { 0 } else { numero(compra_ya).unwrap_or(-1) };
    if ya != 0 && ya <= ini {
        return Err("\"Comprar ya\" tiene que ser mayor que el precio inicial (o quedar vacío).".into());
    }
    let Some(h) = horas else { return Err("Elegí la duración.".into()) };
    let Some(com) = comision(reglas, ini, h) else { return Err("Elegí la duración.".into()) };
    if oro < com {
        return Err(format!("Necesitás {} de oro encima para la comisión.", miles(com)));
    }
    Ok(format!("CASA PUBLICAR {} {c} {ini} {ya} {h}", s + 1))
}

/// El oro que ya tengo puesto en el lote, si voy ganando.
fn ya_puesto(l: &LoteSubasta) -> i64 {
    if l.estado == estado_lote::GANANDO {
        l.oferta as i64
    } else {
        0
    }
}

/// `CASA OFERTAR id monto` (o el motivo por el que no).
pub fn comando_ofertar(l: &LoteSubasta, monto: &str, oro: i64) -> Result<String, String> {
    if l.estado == estado_lote::MIO {
        return Err("Es tu subasta.".into());
    }
    let Some(m) = numero(monto) else { return Err(format!("Ofertá al menos {}.", miles(l.minima as i64))) };
    if m < l.minima as i64 {
        return Err(format!("La oferta mínima es {}.", miles(l.minima as i64)));
    }
    // Quien va ganando paga sólo la diferencia (D-648).
    if m - ya_puesto(l) > oro {
        return Err("No tenés ese oro encima.".into());
    }
    Ok(format!("CASA OFERTAR {} {m}", l.id))
}

// ------------------------------------------------------------------ Ventana

pub const SOLAPAS: [&str; 4] = ["Comprar", "Vender", "Mis ventas", "Mis ofertas"];
const S_EXPLORAR: usize = 0;
const S_PUBLICAR: usize = 1;
const S_MIAS: usize = 2;
const S_OFERTAS: usize = 3;
/// Recordatorio del pie de la ventana.
const PIE: &str = "Lo que ganás y el oro de lo que vendés llegan por correo: en un buzón, o con /CORREO frente a un banquero.";

/// La ventana de la casa de subastas.
#[derive(Default)]
pub struct VSubasta {
    pub solapa: usize,
    pub reglas: ReglasCasa,
    pub lotes: Vec<LoteSubasta>,
    pub historial: Vec<LoteTerminado>,
    /// Cuándo llegaron los datos (`get_time`).
    pub recibido: f64,
    pub filtro: Filtro,
    pub mi_clase: bool,
    /// Se ve la fila de filtros de más.
    con_filtros: bool,
    pub sel: Option<i32>,
    pub scroll: usize,
    pub scroll_term: usize,
    pub monto: String,
    pub slot: Option<usize>,
    pub scroll_inv: usize,
    pub cant: String,
    pub inicial: String,
    pub compra_ya: String,
    pub duracion: usize,
    pub aviso: Option<(String, bool)>,
}

const FILA: f32 = 38.0;

/// Color del estado de un lote para el que mira.
fn color_estado(e: u8) -> Option<(Color, &'static str)> {
    match e {
        estado_lote::MIO => Some((O_TITULO, "Tuya")),
        estado_lote::GANANDO => Some((Color::new(0.45, 0.90, 0.45, 1.0), "Vas ganando")),
        estado_lote::SUPERADO => Some((Color::new(1.0, 0.45, 0.35, 1.0), "Te superaron")),
        _ => None,
    }
}

impl App {
    /// Llegó [`ao_protocol::PaqueteExtra::CasaSubastas`].
    pub fn recibir_casa(&mut self, abrir: bool, reglas: ReglasCasa, lotes: Vec<LoteSubasta>, historial: Vec<LoteTerminado>) {
        if self.v.subasta.is_none() && !abrir {
            return;
        }
        let v = self.v.subasta.get_or_insert_with(|| VSubasta { duracion: 1, cant: "1".into(), ..Default::default() });
        if v.duracion >= reglas.duraciones.len() {
            v.duracion = 0;
        }
        v.reglas = reglas;
        v.lotes = lotes;
        v.historial = historial;
        v.recibido = get_time();
        if v.sel.is_some_and(|id| !v.lotes.iter().any(|l| l.id == id)) {
            v.sel = None;
        }
        if abrir {
            self.v.al_frente(crate::app::Vid::Subasta);
        }
    }

    /// Cierra la ventana y le avisa al servidor que no mande más actualizaciones.
    pub fn cerrar_subasta(&mut self) {
        if self.v.subasta.take().is_some() {
            self.comando_extra("CASA CERRAR");
        }
        self.ui.foco = None;
    }

    pub fn v_subasta(&mut self) {
        let Some(mut v) = self.v.subasta.take() else { return };
        let a = r(30.0, 22.0, 740.0, 556.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Casa de subastas");
        let accion = self.subasta_cuerpo(a, y0, &mut v);
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            self.v.subasta = Some(v);
            self.cerrar_subasta();
            return;
        }
        self.v.subasta = Some(v);
        if let Some(c) = accion {
            self.comando_extra(c);
        }
    }

    pub(crate) fn sb_texto(&self, s: &str, x: f32, y: f32, w: f32, tam: f32, c: Color) {
        let t = self.ui.acortar(s, w, tam);
        self.ui.texto_caja(&t, r(x, y, w, tam + 4.0), Alin::Izq, tam, c, false, Trazo::Sombra);
    }

    fn sb_texto_der(&self, s: &str, x: f32, y: f32, w: f32, tam: f32, c: Color) {
        self.ui.texto_caja(s, r(x, y, w, tam + 4.0), Alin::Der, tam, c, false, Trazo::Sombra);
    }

    /// ¿La clase del personaje puede usar el objeto `obj`? (Sin datos o sin clase: sí.)
    fn sb_usable(datos: Option<&DatosJuego>, clase: u8, obj: i16) -> bool {
        let Some(c) = CLASES.get((clase as usize).wrapping_sub(1)) else { return true };
        let Some(o) = datos.and_then(|d| d.objeto(obj as i32)) else { return true };
        let c = normalizar(c);
        !o.clases_prohibidas.iter().any(|p| normalizar(p) == c)
    }

    fn subasta_cuerpo(&mut self, a: R, y0: f32, v: &mut VSubasta) -> Option<String> {
        let x0 = a.x + 16.0;
        let ancho = a.w - 32.0;
        let mut y = y0;
        if let Some(i) = self.fila_solapas(r(x0, y, 500.0, 24.0), 120.0, &SOLAPAS, Some(v.solapa)) {
            (v.solapa, v.scroll, v.aviso) = (i, 0, None);
            self.ui.foco = None;
        }
        let oro = format!("Tu oro: {}", miles(self.user.oro as i64));
        self.sb_texto_der(&oro, x0, y + 4.0, ancho - 104.0, 13.0, O_TITULO);
        let mut accion = None;
        if self.ui.boton_oscuro(r(x0 + ancho - 96.0, y, 96.0, 24.0), "Actualizar", true) {
            accion = Some("CASA LISTA".to_string());
        }
        y += 34.0;
        let pie = a.y + a.h - 30.0;
        let cuerpo = r(x0, y, ancho, pie - 6.0 - y);
        let datos = self.datos_juego();
        let r2 = match v.solapa {
            S_PUBLICAR => self.sb_publicar(cuerpo, v),
            S_MIAS | S_OFERTAS => self.sb_propias(cuerpo, v, datos.as_deref()),
            S_EXPLORAR => self.sb_explorar(cuerpo, v, datos.as_deref()),
            _ => None,
        };
        accion = r2.or(accion);
        // Pie: aviso o recordatorio.
        let (t, c) = match &v.aviso {
            Some((t, true)) => (t.clone(), Color::new(1.0, 0.55, 0.45, 1.0)),
            Some((t, false)) => (t.clone(), O_TEXTO),
            None => (PIE.to_string(), O_APAGADO),
        };
        self.sb_texto(&t, x0, pie, ancho, 12.0, c);
        if let Some(c) = &accion {
            if c.starts_with("CASA OFERTAR") || c.starts_with("CASA COMPRAR") || c.starts_with("CASA PUBLICAR") || c.starts_with("CASA CANCELAR") {
                v.aviso = Some(("Enviado. La respuesta aparece en la consola.".into(), false));
            }
        }
        accion
    }

    /// Una fila de lote (ícono, nombre, vendedor, precio, tiempo). Devuelve si se hizo clic.
    fn sb_fila_lote(&mut self, f: R, l: &LoteSubasta, elegida: bool, pasado: f64) -> bool {
        let hover = f.contiene(self.ui.mouse);
        if elegida {
            self.ui.rect(f, ui::C_SELEC);
        } else if hover {
            self.ui.rect(f, Color::new(1.0, 0.9, 0.6, 0.07));
        }
        let cant = l.cantidad.to_string();
        let cant = (l.cantidad > 1).then_some((cant.as_str(), WHITE));
        self.casillero(r(f.x + 2.0, f.y + 2.0, 34.0, 34.0), l.grh as i32, &l.nombre, cant, None, false);
        let w = f.w - 44.0 - 150.0;
        let (col, est) = color_estado(l.estado).unwrap_or((O_TEXTO, ""));
        self.sb_texto(&l.nombre, f.x + 42.0, f.y + 3.0, w, 12.5, col);
        let mut sub = format!("{} · {} oferta{}", l.vendedor, l.ofertas, if l.ofertas == 1 { "" } else { "s" });
        if l.nivel > 0 {
            sub = format!("Nivel {} · {sub}", l.nivel);
        }
        if !est.is_empty() {
            sub = format!("{est} · {sub}");
        }
        self.sb_texto(&sub, f.x + 42.0, f.y + 20.0, w, 11.0, O_APAGADO);
        let px = f.x + f.w - 150.0;
        self.sb_texto_der(&miles(precio_actual(l) as i64), px, f.y + 3.0, 80.0, 12.5, O_TITULO);
        if l.compra_ya > 0 {
            self.sb_texto_der(&format!("Ya {}", miles(l.compra_ya as i64)), px, f.y + 20.0, 80.0, 11.0, Color::new(0.55, 0.85, 1.0, 1.0));
        }
        let t = texto_tiempo(restante(l.restante_s, pasado));
        let urgente = restante(l.restante_s, pasado) < 600;
        self.sb_texto_der(&t, px + 80.0, f.y + 11.0, 66.0, 11.0, if urgente { Color::new(1.0, 0.55, 0.35, 1.0) } else { O_TEXTO });
        if hover && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            return true;
        }
        false
    }

    /// Lista con desplazamiento: las filas visibles (índice, caja).
    pub(crate) fn sb_filas(&mut self, a: R, n: usize, alto: f32, scroll: &mut usize) -> Vec<(usize, R)> {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.borde(a, O_DORADO_OSC);
        let visibles = ((a.h - 4.0) / alto).floor().max(1.0) as usize;
        let max = n.saturating_sub(visibles);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            *scroll = if self.ui.rueda > 0.0 { scroll.saturating_sub(1) } else { (*scroll + 1).min(max) };
        }
        *scroll = (*scroll).min(max);
        if max > 0 {
            let h = (a.h * visibles as f32 / n as f32).max(12.0);
            let by = a.y + (a.h - h) * (*scroll as f32 / max as f32);
            self.ui.rect(r(a.x + a.w - 5.0, by, 3.0, h), O_DORADO_OSC);
        }
        (*scroll..n.min(*scroll + visibles)).map(|i| (i, r(a.x + 2.0, a.y + 2.0 + (i - *scroll) as f32 * alto, a.w - 10.0, alto))).collect()
    }

    fn sb_explorar(&mut self, c: R, v: &mut VSubasta, d: Option<&DatosJuego>) -> Option<String> {
        let mut y = c.y;
        // C-276: a la vista, buscar, el tipo y el orden; lo demás, en "Filtros".
        self.ui.campo("subasta.busca", r(c.x, y, 190.0, 22.0), &mut v.filtro.texto, OpcCampo { clave: false, max: 30, solo_numeros: false });
        if v.filtro.texto.is_empty() && self.ui.foco != Some(ui::id("subasta.busca")) {
            self.sb_texto("Buscar", c.x + 6.0, y + 3.0, 170.0, 12.0, O_APAGADO);
        }
        let tipos = TIPOS.map(|t| t.0);
        if let Some(i) = self.ui.desplegable("subasta.tipo", r(c.x + 198.0, y, 120.0, 22.0), &tipos, v.filtro.tipo) {
            (v.filtro.tipo, v.scroll) = (i, 0);
        }
        if let Some(i) = self.ui.desplegable("subasta.orden", r(c.x + 326.0, y, 140.0, 22.0), &ORDENES, v.filtro.orden) {
            (v.filtro.orden, v.scroll) = (i, 0);
        }
        let puestos = [v.mi_clase, v.filtro.solo_compra_ya, !v.filtro.nivel_max.trim().is_empty()].iter().filter(|&&p| p).count();
        let t = if puestos > 0 { format!("Filtros ({puestos})") } else { "Filtros".into() };
        if self.ui.boton_oscuro(r(c.x + 474.0, y, 90.0, 22.0), &t, true) {
            v.con_filtros = !v.con_filtros;
        }
        if v.con_filtros {
            y += 28.0;
            self.ui.casilla(c.x, y + 3.0, "Sólo lo que usa mi clase", &mut v.mi_clase);
            self.ui.casilla(c.x + 190.0, y + 3.0, "Con precio de compra ya", &mut v.filtro.solo_compra_ya);
            self.etiqueta_oscura("Nivel hasta", c.x + 380.0, y + 4.0);
            self.ui.campo("subasta.nivel", r(c.x + 458.0, y, 40.0, 22.0), &mut v.filtro.nivel_max, OpcCampo { clave: false, max: 3, solo_numeros: true });
        }
        y += 30.0;
        let clase = if v.mi_clase { self.user.mini.clase } else { 0 };
        let usable = |l: &LoteSubasta| Self::sb_usable(d, clase, l.obj);
        let idx = filtrar(&v.lotes, &v.filtro, &usable);
        let lista = r(c.x, y, 430.0, c.y + c.h - y);
        let pasado = get_time() - v.recibido;
        if idx.is_empty() {
            self.ui.rect(lista, Color::new(0.0, 0.0, 0.0, 0.55));
            self.ui.borde(lista, O_DORADO_OSC);
            let t = if v.lotes.is_empty() { "No hay subastas abiertas. ¡Publicá la primera!" } else { "Nada coincide con el filtro." };
            self.ui.texto_caja(t, lista, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
        }
        for (k, f) in self.sb_filas(lista, idx.len(), FILA, &mut v.scroll) {
            let l = v.lotes[idx[k]].clone();
            if self.sb_fila_lote(f, &l, v.sel == Some(l.id), pasado) {
                if v.sel != Some(l.id) {
                    v.monto = l.minima.to_string();
                }
                v.sel = Some(l.id);
            }
        }
        let det = r(c.x + 444.0, lista.y, c.w - 444.0, lista.h);
        self.sb_detalle(det, v, d)
    }

    /// El lote elegido y lo que se puede hacer con él.
    fn sb_detalle(&mut self, a: R, v: &mut VSubasta, d: Option<&DatosJuego>) -> Option<String> {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.borde(a, O_DORADO_OSC);
        let Some(l) = v.sel.and_then(|id| v.lotes.iter().find(|l| l.id == id)).cloned() else {
            self.ui.texto_caja("Elegí una subasta de la lista.", a, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
            return None;
        };
        let x = a.x + 10.0;
        let w = a.w - 20.0;
        let icono = r(x, a.y + 10.0, 68.0, 68.0);
        self.ui.rect(icono, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(icono, O_DORADO_OSC);
        if l.grh > 0 && self.r.graficos.get(l.grh as i32).is_some() {
            self.grh_ui(l.grh as i32, icono.x + 2.0, icono.y + 2.0, 64.0, 64.0, WHITE);
        }
        let tx = icono.x + 76.0;
        let tw = a.x + a.w - 10.0 - tx;
        for (k, s) in self.ui.envolver_ex(&l.nombre, tw, 13.5, true).iter().take(2).enumerate() {
            self.ui.texto_caja(s, r(tx, a.y + 10.0 + k as f32 * 17.0, tw, 17.0), Alin::Izq, 13.5, O_TITULO, true, Trazo::Sombra);
        }
        let o = d.and_then(|d| d.objeto(l.obj as i32));
        let tipo = o.map(|o| o.tipo_nombre.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Objeto".into());
        self.sb_texto(&format!("{} × {tipo}", l.cantidad), tx, a.y + 46.0, tw, 11.0, O_APAGADO);
        if let Some((c, t)) = color_estado(l.estado) {
            self.sb_texto(t, tx, a.y + 62.0, tw, 12.0, c);
        }
        let mut y = a.y + 86.0;
        let pasado = get_time() - v.recibido;
        let mut filas: Vec<(&str, String)> = vec![
            ("Vendedor", l.vendedor.clone()),
            ("Inicial", miles(l.precio_inicial as i64)),
            ("Oferta", if l.oferta > 0 { format!("{} ({} ofertas)", miles(l.oferta as i64), l.ofertas) } else { "sin ofertas".into() }),
            ("Termina en", texto_tiempo(restante(l.restante_s, pasado))),
        ];
        if l.compra_ya > 0 {
            filas.push(("Comprar ya", miles(l.compra_ya as i64)));
        }
        if let Some(o) = o {
            if !o.efecto.is_empty() {
                filas.push(("Efecto", o.efecto.clone()));
            }
            if l.nivel > 0 {
                filas.push(("Nivel", l.nivel.to_string()));
            }
            if !o.clases_prohibidas.is_empty() {
                filas.push(("No la usan", o.clases_prohibidas.join(", ")));
            }
        }
        for (k, t) in filas {
            self.etiqueta_oscura(k, x, y);
            self.sb_texto(&t, x + 84.0, y, w - 84.0, 12.0, O_TEXTO);
            y += 18.0;
        }
        let mut accion = None;
        let y = a.y + a.h - 128.0;
        if l.estado == estado_lote::MIO {
            let t = if l.oferta > 0 { "Ya tiene ofertas: no se puede cancelar." } else { "Sin ofertas todavía. Podés cancelarla (la comisión no vuelve)." };
            for (k, s) in self.ui.envolver(t, w, 11.0).iter().take(2).enumerate() {
                self.sb_texto(s, x, y + k as f32 * 14.0, w, 11.0, O_APAGADO);
            }
            if self.ui.boton_oscuro(r(x, y + 40.0, w, 26.0), "Cancelar subasta", l.oferta == 0) && l.oferta == 0 {
                accion = Some(format!("CASA CANCELAR {}", l.id));
            }
            return accion;
        }
        let pct = v.reglas.aumento_minimo_pct;
        self.sb_texto(&format!("Oferta mínima: {} (+{pct} % sobre la mejor)", miles(l.minima as i64)), x, y, w, 11.5, O_TITULO);
        let campo = r(x, y + 20.0, w - 150.0, 24.0);
        self.ui.campo("subasta.monto", campo, &mut v.monto, OpcCampo { clave: false, max: 9, solo_numeros: true });
        if self.ui.boton_oscuro(r(campo.x + campo.w + 6.0, campo.y, 62.0, 24.0), "Mínima", true) {
            v.monto = l.minima.to_string();
        }
        let of = comando_ofertar(&l, &v.monto, self.user.oro as i64);
        if self.ui.boton_oscuro(r(campo.x + campo.w + 74.0, campo.y, 76.0, 24.0), "Ofertar", of.is_ok()) {
            match of {
                Ok(cmd) => accion = Some(cmd),
                Err(e) => v.aviso = Some((e, true)),
            }
        } else if let Err(e) = &of {
            if !v.monto.trim().is_empty() {
                self.sb_texto(e, x, y + 48.0, w, 11.0, Color::new(1.0, 0.55, 0.45, 1.0));
            }
        }
        if l.compra_ya > 0 {
            let alcanza = self.user.oro as i64 >= l.compra_ya as i64 - ya_puesto(&l);
            if self.ui.boton_oscuro(r(x, y + 66.0, w, 26.0), &format!("Comprar ya por {}", miles(l.compra_ya as i64)), alcanza) && alcanza {
                accion = Some(format!("CASA COMPRAR {}", l.id));
            }
        }
        self.sb_texto("El oro se descuenta al ofertar; si te superan, vuelve por correo.", x, y + 98.0, w, 10.5, O_APAGADO);
        accion
    }

    fn sb_publicar(&mut self, c: R, v: &mut VSubasta) -> Option<String> {
        use crate::grilla;
        self.etiqueta_oscura("Tu inventario", c.x, c.y);
        let total = self.inv.len();
        let cols = 6;
        let filas = 6;
        let g = self.grilla(c.x, c.y + 20.0, cols, filas, total, &mut v.scroll_inv);
        for (i, celda) in g.celdas.clone() {
            let it = self.inv[i].clone();
            if it.vacio() {
                continue;
            }
            let cant = it.cantidad.to_string();
            let cant = (it.cantidad > 1).then_some((cant.as_str(), grilla::BLANCO));
            self.casillero(celda, it.grh as i32, &it.nombre, cant, it.equipado.then_some("E"), v.slot == Some(i));
        }
        if let Some((i, _)) = g.click {
            if self.inv.get(i).is_some_and(|it| !it.vacio()) {
                if v.slot != Some(i) {
                    v.cant = self.inv[i].cantidad.to_string();
                }
                v.slot = Some(i);
            }
        }
        let mias = v.lotes.iter().filter(|l| l.estado == estado_lote::MIO).count();
        let (gw, gh) = grilla::tamano(cols, filas);
        let mut ny = c.y + 28.0 + gh;
        let notas = [
            format!("Tenés que estar al lado del Subastador. Nivel mínimo {}.", v.reglas.nivel_minimo),
            format!("Subastas abiertas: {mias} de {}.", v.reglas.max_por_jugador),
            "No se subastan objetos equipados (E), de newbie ni de facción.".to_string(),
        ];
        for n in notas {
            for s in self.ui.envolver(&n, gw, 11.0) {
                self.sb_texto(&s, c.x, ny, gw, 11.0, O_APAGADO);
                ny += 14.0;
            }
        }
        // Formulario.
        let x = c.x + gw + 24.0;
        let w = c.x + c.w - x;
        let mut y = c.y;
        let it = v.slot.and_then(|i| self.inv.get(i)).cloned().filter(|i| !i.vacio());
        match &it {
            Some(it) => {
                self.ui.texto_caja(&self.ui.acortar(&it.nombre, w, 15.0), r(x, y, w, 20.0), Alin::Izq, 15.0, O_TITULO, true, Trazo::Sombra);
                self.sb_texto(&format!("Tenés {}", miles(it.cantidad as i64)), x, y + 20.0, w, 11.0, O_APAGADO);
            }
            None => self.sb_texto("Elegí un objeto del inventario.", x, y + 4.0, w, 13.0, O_APAGADO),
        }
        y += 44.0;
        let campo = |s: &mut Self, y: f32, etiqueta: &str, id: &str, valor: &mut String, ayuda: &str| {
            s.etiqueta_oscura(etiqueta, x, y + 4.0);
            s.ui.campo(id, r(x + 130.0, y, 130.0, 24.0), valor, OpcCampo { clave: false, max: 9, solo_numeros: true });
            s.sb_texto(ayuda, x + 268.0, y + 5.0, w - 268.0, 11.0, O_APAGADO);
        };
        campo(self, y, "Cantidad", "subasta.cant", &mut v.cant, "");
        if let Some(it) = &it {
            if self.ui.boton_oscuro(r(x + 268.0, y, 60.0, 24.0), "Todo", true) {
                v.cant = it.cantidad.to_string();
            }
        }
        y += 32.0;
        campo(self, y, "Precio inicial", "subasta.inicial", &mut v.inicial, "la primera oferta");
        y += 32.0;
        campo(self, y, "Comprar ya", "subasta.ya", &mut v.compra_ya, "opcional, mayor al inicial");
        y += 38.0;
        self.etiqueta_oscura("Duración", x, y);
        y += 20.0;
        let n = v.reglas.duraciones.len().max(1) as f32;
        let bw = ((w - (n - 1.0) * 6.0) / n).floor();
        for (i, (h, p)) in v.reglas.duraciones.clone().iter().enumerate() {
            let b = r(x + i as f32 * (bw + 6.0), y, bw, 26.0);
            if self.ui.boton_oscuro(b, &format!("{h} h · {p} %"), true) {
                v.duracion = i;
            }
            if v.duracion == i {
                self.ui.borde(r(b.x - 1.0, b.y - 1.0, b.w + 2.0, b.h + 2.0), O_TITULO);
            }
        }
        y += 38.0;
        let horas = v.reglas.duraciones.get(v.duracion).map(|d| d.0);
        let ini = numero(&v.inicial).unwrap_or(0);
        let com = horas.and_then(|h| comision(&v.reglas, ini, h)).unwrap_or(0);
        let resumen = [
            ("Comisión al publicar", format!("{} (no se devuelve)", miles(com))),
            ("Al vender se descuenta", format!("{} %", v.reglas.comision_venta_pct)),
            ("Si se vende al inicial", format!("recibís {}", miles(neto(&v.reglas, ini)))),
        ];
        for (k, t) in resumen {
            self.etiqueta_oscura(k, x, y);
            self.sb_texto(&t, x + 170.0, y, w - 170.0, 12.0, O_TEXTO);
            y += 20.0;
        }
        y += 10.0;
        let cmd = comando_publicar(v.slot, it.as_ref(), &v.cant, &v.inicial, &v.compra_ya, horas, self.user.oro as i64, &v.reglas);
        if let Err(e) = &cmd {
            self.sb_texto(e, x, y, w, 11.5, Color::new(1.0, 0.55, 0.45, 1.0));
        }
        y += 22.0;
        if self.ui.boton_oscuro(r(x, y, w, 30.0), "Publicar", cmd.is_ok()) {
            if let Ok(c) = cmd {
                v.slot = None;
                v.inicial.clear();
                v.compra_ya.clear();
                return Some(c);
            }
        }
        None
    }

    /// "Mis ventas" o "Mis ofertas": las abiertas arriba y las terminadas abajo.
    fn sb_propias(&mut self, c: R, v: &mut VSubasta, d: Option<&DatosJuego>) -> Option<String> {
        let ofertas = v.solapa == S_OFERTAS;
        let idx: Vec<usize> = v
            .lotes
            .iter()
            .enumerate()
            .filter(|(_, l)| if ofertas { matches!(l.estado, estado_lote::GANANDO | estado_lote::SUPERADO) } else { l.estado == estado_lote::MIO })
            .map(|(i, _)| i)
            .collect();
        let term: Vec<LoteTerminado> = v
            .historial
            .iter()
            .filter(|h| if ofertas { h.resultado == resultado_lote::COMPRADA } else { h.resultado != resultado_lote::COMPRADA })
            .cloned()
            .collect();
        let iz = 430.0;
        self.etiqueta_oscura(if ofertas { "Donde ofertaste" } else { "En venta" }, c.x, c.y);
        let alto_abiertas = ((c.h - 40.0) * 0.55).floor();
        let lista = r(c.x, c.y + 18.0, iz, alto_abiertas);
        let pasado = get_time() - v.recibido;
        if idx.is_empty() {
            self.ui.rect(lista, Color::new(0.0, 0.0, 0.0, 0.55));
            self.ui.borde(lista, O_DORADO_OSC);
            let t = if ofertas {
                "No ofertaste en ninguna subasta abierta.".to_string()
            } else {
                format!("No tenés subastas abiertas. Publicá desde la solapa \"{}\".", SOLAPAS[S_PUBLICAR])
            };
            self.ui.texto_caja(&t, lista, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
        }
        for (k, f) in self.sb_filas(lista, idx.len(), FILA, &mut v.scroll) {
            let l = v.lotes[idx[k]].clone();
            if self.sb_fila_lote(f, &l, v.sel == Some(l.id), pasado) {
                if v.sel != Some(l.id) {
                    v.monto = l.minima.to_string();
                }
                v.sel = Some(l.id);
            }
        }
        let ty = lista.y + lista.h + 8.0;
        self.etiqueta_oscura("Terminadas", c.x, ty);
        let lt = r(c.x, ty + 18.0, iz, c.y + c.h - ty - 18.0);
        if term.is_empty() {
            self.ui.rect(lt, Color::new(0.0, 0.0, 0.0, 0.55));
            self.ui.borde(lt, O_DORADO_OSC);
            self.ui.texto_caja("Todavía nada.", lt, Alin::Centro, 12.0, O_APAGADO, false, Trazo::Sombra);
        }
        for (k, f) in self.sb_filas(lt, term.len(), FILA, &mut v.scroll_term) {
            let h = &term[k];
            let cant = h.cantidad.to_string();
            let cant = (h.cantidad > 1).then_some((cant.as_str(), WHITE));
            self.casillero(r(f.x + 2.0, f.y + 2.0, 34.0, 34.0), h.grh as i32, &h.nombre, cant, None, false);
            let (t, col) = match h.resultado {
                resultado_lote::VENDIDA => (format!("Vendida a {} por {}", h.otro, miles(h.precio as i64)), Color::new(0.45, 0.90, 0.45, 1.0)),
                resultado_lote::COMPRADA => (format!("Ganada a {} por {}", h.otro, miles(h.precio as i64)), Color::new(0.45, 0.90, 0.45, 1.0)),
                resultado_lote::VENCIDA => ("Venció sin ofertas: volvió por correo".to_string(), O_APAGADO),
                _ => ("Cancelada: volvió por correo".to_string(), O_APAGADO),
            };
            self.sb_texto(&h.nombre, f.x + 42.0, f.y + 3.0, f.w - 130.0, 12.5, O_TEXTO);
            self.sb_texto(&t, f.x + 42.0, f.y + 20.0, f.w - 46.0, 11.0, col);
            self.sb_texto_der(&format!("hace {}", texto_tiempo(h.hace_s as i64)), f.x, f.y + 3.0, f.w - 4.0, 11.0, O_APAGADO);
        }
        let det = r(c.x + iz + 14.0, c.y, c.w - iz - 14.0, c.h);
        self.sb_detalle(det, v, d)
    }
}

/// Modo de demostración: `subasta SOLAPA` abre la casa con lotes de mentira.
pub fn demo(app: &mut App, arg: &str) {
    let reglas = ReglasCasa { duraciones: vec![(6, 1), (12, 2), (24, 3), (48, 5)], comision_minima: 10, comision_venta_pct: 5, aumento_minimo_pct: 5, nivel_minimo: 10, max_por_jugador: 10 };
    let l = |id, obj, grh, nombre: &str, tipo, nivel, cantidad, vendedor: &str, ini, oferta, ofertas, ya, rest, estado| LoteSubasta {
        id,
        obj,
        grh,
        nombre: nombre.into(),
        tipo,
        nivel,
        cantidad,
        vendedor: vendedor.into(),
        precio_inicial: ini,
        oferta,
        ofertas,
        minima: if oferta > 0 { oferta + (oferta * 5 / 100).max(1) } else { ini },
        compra_ya: ya,
        restante_s: rest,
        estado,
    };
    let lotes = vec![
        l(12, 2, 504, "Espada Larga", 2, 0, 1, "Rustico", 1000, 1500, 3, 5000, 3 * 3600 + 720, estado_lote::GANANDO),
        l(15, 38, 542, "Poción Roja", 11, 0, 250, "Morgolock", 500, 0, 0, 900, 11 * 3600, estado_lote::NINGUNO),
        l(17, 195, 605, "Armadura de Placas Completa", 3, 30, 1, "Ana María", 25_000, 27_500, 4, 0, 420, estado_lote::SUPERADO),
        l(18, 132, 559, "Casco de Campeón", 17, 25, 1, "Prueba", 8000, 0, 0, 15_000, 40 * 3600, estado_lote::MIO),
        l(21, 386, 724, "Lingote de Hierro", 29, 0, 120, "Pepe", 2400, 2600, 1, 0, 20 * 3600, estado_lote::NINGUNO),
        l(23, 652, 5203, "Escudo Legendario", 16, 40, 1, "Rustico", 90_000, 0, 0, 150_000, 47 * 3600, estado_lote::NINGUNO),
        l(24, 976, 879, "Anillo del Carisma (+10)", 18, 0, 1, "Pepe", 3000, 3300, 2, 6000, 5 * 3600, estado_lote::NINGUNO),
        l(25, 480, 752, "Flecha", 32, 0, 500, "Morgolock", 300, 0, 0, 0, 23 * 3600, estado_lote::NINGUNO),
    ];
    let historial = vec![
        LoteTerminado { obj: 37, grh: 541, nombre: "Poción Azul".into(), cantidad: 100, precio: 1800, resultado: resultado_lote::VENDIDA, otro: "Pepe".into(), hace_s: 7200 },
        LoteTerminado { obj: 164, grh: 588, nombre: "Espada Corta".into(), cantidad: 1, precio: 0, resultado: resultado_lote::VENCIDA, otro: String::new(), hace_s: 90_000 },
        LoteTerminado { obj: 127, grh: 565, nombre: "Hacha de Leñador".into(), cantidad: 1, precio: 750, resultado: resultado_lote::COMPRADA, otro: "Rustico".into(), hace_s: 3000 },
    ];
    app.v.subasta = None;
    app.recibir_casa(true, reglas, lotes, historial);
    if let Some(v) = app.v.subasta.as_mut() {
        v.solapa = arg.trim().parse::<usize>().unwrap_or(0).min(SOLAPAS.len() - 1);
        v.sel = Some(if v.solapa == S_MIAS { 18 } else { 12 });
        v.monto = "1575".into();
        if v.solapa == S_PUBLICAR {
            v.slot = app.inv.iter().position(|i| !i.vacio() && !i.equipado);
            v.cant = "10".into();
            v.inicial = "2500".into();
            v.compra_ya = "6000".into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-308: quien va ganando paga sólo la diferencia; y los textos dicen dónde están las cosas.
    #[test]
    fn subir_la_propia_oferta() {
        let mut l = lote(7, "Espada", 2, 1, 1000, 1000, 5000, 3600);
        l.minima = 1050;
        assert!(comando_ofertar(&l, "1050", 50).is_err());
        l.estado = estado_lote::GANANDO;
        assert_eq!(comando_ofertar(&l, "1050", 50).as_deref(), Ok("CASA OFERTAR 7 1050"));
        assert!(comando_ofertar(&l, "1051", 50).is_err());
        assert!(PIE.contains("/CORREO") && PIE.contains("buzón"));
        assert_eq!(SOLAPAS[S_PUBLICAR], "Vender");
    }

    #[allow(clippy::too_many_arguments)]
    fn lote(id: i32, nombre: &str, tipo: u8, nivel: u8, ini: i32, oferta: i32, ya: i32, rest: i32) -> LoteSubasta {
        LoteSubasta { id, nombre: nombre.into(), tipo, nivel, precio_inicial: ini, oferta, compra_ya: ya, restante_s: rest, minima: ini, vendedor: "Pepe".into(), ..Default::default() }
    }

    fn ejemplo() -> Vec<LoteSubasta> {
        vec![
            lote(1, "Espada Larga", 2, 0, 1000, 1500, 5000, 300),
            lote(2, "Poción Roja", 11, 0, 50, 0, 0, 100),
            lote(3, "Armadura de Placas", 3, 30, 20_000, 0, 30_000, 9000),
            lote(4, "Espada de Plata", 2, 30, 8000, 0, 0, 50),
            lote(5, "Lingote de Hierro", 29, 0, 10, 0, 0, 7000),
            lote(6, "Barca", 31, 0, 500, 0, 0, 10),
        ]
    }

    #[test]
    fn filtrar_y_ordenar() {
        let ls = ejemplo();
        let todo = |_: &LoteSubasta| true;
        // Por defecto: lo que termina antes primero.
        assert_eq!(filtrar(&ls, &Filtro::default(), &todo), vec![5, 3, 1, 0, 4, 2]);
        // Texto sin tildes ni mayúsculas (también por vendedor).
        let f = Filtro { texto: "ESPADA".into(), ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![3, 0]);
        let f = Filtro { texto: "pocion".into(), ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![1]);
        let f = Filtro { texto: "pepe".into(), ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo).len(), 6);
        // Tipo, nivel y "comprar ya".
        let f = Filtro { tipo: 1, ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![3, 0]);
        let f = Filtro { tipo: 8, ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![4]);
        let f = Filtro { tipo: TIPO_OTROS, ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![5]);
        let f = Filtro { nivel_max: "10".into(), ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![5, 1, 0, 4]);
        let f = Filtro { solo_compra_ya: true, ..Default::default() };
        assert_eq!(filtrar(&ls, &f, &todo), vec![0, 2]);
        // Clase.
        assert_eq!(filtrar(&ls, &Filtro::default(), &|l: &LoteSubasta| l.tipo != 2), vec![5, 1, 4, 2]);
        // Órdenes: precio (la oferta si hay), nombre, nivel, los que terminan después.
        let o = |orden| filtrar(&ls, &Filtro { orden, ..Default::default() }, &todo);
        assert_eq!(o(2), vec![4, 1, 5, 0, 3, 2]);
        assert_eq!(o(3), vec![2, 3, 0, 5, 1, 4]);
        assert_eq!(o(4), vec![2, 5, 3, 0, 4, 1]);
        assert_eq!(o(1), vec![2, 4, 0, 1, 3, 5]);
        assert_eq!(o(5)[4..], [3, 2]);
    }

    #[test]
    fn tiempos_y_comisiones() {
        assert_eq!(texto_tiempo(0), "Terminada");
        assert_eq!(texto_tiempo(45), "45 s");
        assert_eq!(texto_tiempo(750), "12 min");
        assert_eq!(texto_tiempo(5 * 3600 + 720), "5 h 12 min");
        assert_eq!(texto_tiempo(2 * 86_400 + 3 * 3600), "2 d 3 h");
        assert_eq!(restante(100, 30.7), 70);
        let reglas = ReglasCasa { duraciones: vec![(6, 1), (12, 2)], comision_minima: 10, comision_venta_pct: 5, ..Default::default() };
        assert_eq!(comision(&reglas, 10_000, 12), Some(200));
        assert_eq!(comision(&reglas, 100, 6), Some(10));
        assert_eq!(comision(&reglas, 100, 24), None);
        assert_eq!(neto(&reglas, 1500), 1425);
        for (t, c) in [(2u8, 1usize), (46, 1), (32, 2), (11, 7), (29, 8), (31, TIPO_OTROS)] {
            assert!(en_categoria(t, c) && en_categoria(t, 0), "{t} {c}");
        }
        assert!(!en_categoria(2, TIPO_OTROS));
    }

    #[test]
    fn comandos() {
        let reglas = ReglasCasa { duraciones: vec![(6, 1), (12, 2)], comision_minima: 10, comision_venta_pct: 5, ..Default::default() };
        let it = Item { obj: 38, nombre: "Poción Roja".into(), cantidad: 100, ..Default::default() };
        let p = |cant: &str, ini: &str, ya: &str, h: Option<u16>, oro: i64| comando_publicar(Some(4), Some(&it), cant, ini, ya, h, oro, &reglas);
        assert_eq!(p("10", "1.000", "", Some(12), 100).unwrap(), "CASA PUBLICAR 5 10 1000 0 12");
        assert_eq!(p("100", "1000", "5000", Some(6), 100).unwrap(), "CASA PUBLICAR 5 100 1000 5000 6");
        assert!(p("101", "1000", "", Some(6), 100).is_err());
        assert!(p("0", "1000", "", Some(6), 100).is_err());
        assert!(p("1", "", "", Some(6), 100).is_err());
        assert!(p("1", "1000", "1000", Some(6), 100).is_err());
        assert!(p("1", "1000", "", None, 100).is_err());
        assert!(p("1", "1000", "", Some(12), 19).is_err());
        assert!(comando_publicar(None, None, "1", "1", "", Some(6), 100, &reglas).is_err());
        let eq = Item { equipado: true, ..it.clone() };
        assert!(comando_publicar(Some(0), Some(&eq), "1", "10", "", Some(6), 100, &reglas).unwrap_err().contains("equipado"));
        let l = LoteSubasta { id: 7, minima: 1050, ..Default::default() };
        assert_eq!(comando_ofertar(&l, "1050", 2000).unwrap(), "CASA OFERTAR 7 1050");
        assert!(comando_ofertar(&l, "1049", 2000).is_err());
        assert!(comando_ofertar(&l, "1500", 1000).is_err());
        assert!(comando_ofertar(&l, "", 1000).is_err());
        assert!(comando_ofertar(&LoteSubasta { estado: estado_lote::MIO, ..l }, "2000", 5000).is_err());
    }
}
