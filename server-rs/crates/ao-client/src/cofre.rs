//! C-316 (P-336): la solapa *Cofre* de la Tienda Legión, con el Cofre de la Legión (`docs-migracion/PLAN-COFRE-CREDITOS.md`).
//!
//! A la izquierda, la tabla entera de premios con los porcentajes de esa cuenta, que son los que usa el servidor para sortear. A
//! la derecha, el cofre: para qué clase son las armas, cuánto falta para que una salga segura, el botón y los fragmentos.
//!
//! Lo que sale lo dice el servidor y se muestra de una, sin ruleta ni "casi": es una regla del plan. Cada cofre lleva un número al
//! azar que se repite hasta saber qué salió. Así un doble clic, una espera larga o un corte no cobran dos.

use ao_protocol::cofre::{que, Canje, Cofre, Espera, Premio};
use macroquad::prelude::*;

use crate::app::{App, Item, Vid, CLASES};
use crate::datos_juego::miles;
use crate::info_objetos::Lugar;
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::tienda::{pedido_nuevo, BIEN, MAL};
use crate::ui::{r, Alin, Trazo, R};

/// El de abrir el Cofre de Reliquias (`ao-game/src/cofres.rs`) y su dibujo.
const SND_ABRE: i32 = 589;
const GRH_COFRE: i32 = 17464;
/// Cuánto se espera al servidor antes de dejar tocar de nuevo. Lo que se manda después lleva el mismo número.
const PACIENCIA: f64 = 10.0;
/// Lo que tarda en aclararse lo que salió.
const APARECE: f64 = 0.35;

/// Un canje mandado del que no se sabe si se hizo.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Canjeando {
    objeto: i16,
    pedido: String,
    /// Los fragmentos que tenía: con menos, se hizo.
    tenia: i32,
}

/// Lo del cofre que sigue aunque se cierre la ventana.
#[derive(Default)]
pub struct MiCofre {
    /// `None`: este servidor no lo tiene.
    d: Option<Cofre>,
    /// Lo que salió y cuándo llegó. Queda a la vista hasta que se vuelve a la tabla.
    salio: Option<(Premio, f64)>,
    /// El número del cofre que se mandó abrir y todavía no dijo qué trajo.
    abrir: Option<String>,
    /// No se sabe si ése se abrió: se cortó la conexión o el servidor tardó demasiado.
    dudoso: bool,
    canje: Option<Canjeando>,
    /// Desde cuándo se espera una respuesta.
    espera: Option<f64>,
    /// La clase que se pidió ver.
    clase: Option<u8>,
    scroll: usize,
    scroll_canjes: usize,
    scroll_espera: usize,
}

impl MiCofre {
    pub fn hay(&self) -> bool {
        self.d.is_some()
    }

    /// Llegó [`ao_protocol::PaqueteExtra::Cofre`]. Devuelve si trae lo que salió.
    fn recibir(&mut self, mut d: Cofre, t: f64) -> bool {
        let salio = d.salio.take().filter(|p| !p.nombre.is_empty());
        (self.espera, self.clase) = (None, None);
        let canjeo = self.canje.take_if(|c| d.fragmentos < c.tenia).is_some();
        d.premios.iter_mut().for_each(|p| sin_dm(&mut p.nombre, &p.detalle));
        d.canjes.iter_mut().for_each(|c| sin_dm(&mut c.nombre, &c.detalle));
        self.d = Some(d);
        // Sin un pedido pendiente es la respuesta repetida de un cofre que ya se mostró.
        let Some(mut p) = salio.filter(|_| self.abrir.is_some() || canjeo) else { return false };
        sin_dm(&mut p.nombre, &p.detalle);
        (self.abrir, self.dudoso, self.salio) = (None, false, Some((p, t)));
        true
    }

    /// Se cortó la conexión o salió el personaje. Los pedidos quedan: si se vuelve a intentar, van con el mismo número.
    pub fn se_corto(&mut self) {
        let dudoso = self.dudoso || self.espera.is_some() && self.abrir.is_some();
        *self = Self { abrir: self.abrir.take(), canje: self.canje.take(), dudoso, ..Default::default() };
    }

    /// ¿Hay algo mandado sin respuesta?
    fn ocupado(&mut self, t: f64) -> bool {
        if self.espera.is_some_and(|d| t - d >= PACIENCIA) {
            (self.espera, self.clase) = (None, None);
            self.dudoso |= self.abrir.is_some();
        }
        self.espera.is_some()
    }

    /// El número con el que se manda abrir. `None`: ya se mandó y se espera la respuesta.
    fn pedir_abrir(&mut self, t: f64) -> Option<String> {
        if self.ocupado(t) {
            return None;
        }
        self.espera = Some(t);
        Some(self.abrir.get_or_insert_with(pedido_nuevo).clone())
    }

    /// Lo mismo para un canje: el de la misma arma repite el número hasta que bajan los fragmentos.
    fn pedir_canje(&mut self, objeto: i16, t: f64) -> Option<String> {
        if self.ocupado(t) {
            return None;
        }
        self.espera = Some(t);
        let tenia = self.d.as_ref().map_or(0, |d| d.fragmentos);
        if self.canje.as_ref().map_or(true, |c| c.objeto != objeto) {
            self.canje = Some(Canjeando { objeto, pedido: pedido_nuevo(), tenia });
        }
        self.canje.as_ref().map(|c| c.pedido.clone())
    }

    /// ¿Hay un cofre que se cortó y no se sabe qué trajo? Ése se puede volver a pedir sin créditos o con el tope lleno: el servidor lo contesta sin cobrar.
    fn en_duda(&self) -> bool {
        self.dudoso && self.abrir.is_some()
    }

    pub fn volver_a_la_tabla(&mut self) {
        self.salio = None;
    }
}

/// Con qué se paga: los créditos comprados y los de regalo.
pub type Bolsillos = (i64, i64);

/// Los créditos que cuentan para el cofre.
fn alcanza_con(c: &Cofre, (comprados, regalo): Bolsillos) -> i64 {
    if c.solo_regalo { regalo } else { comprados + regalo }
}

fn creditos(c: &Cofre) -> &'static str {
    if c.solo_regalo { "créditos de regalo" } else { "créditos" }
}

/// Por qué no se puede abrir.
fn por_que_no(c: &Cofre, b: Bolsillos) -> Option<String> {
    if !c.motivo.is_empty() {
        return Some(c.motivo.clone());
    }
    let faltan = c.precio as i64 - alcanza_con(c, b);
    (faltan > 0).then(|| format!("Te faltan {} {}.", miles(faltan), creditos(c)))
}

/// "Colgante seguro en 7 cofres más": `c` son los que abrió sin que saliera y al cuánto sale. `None`: no hay garantía.
fn contador(que: &str, c: (u8, u8)) -> Option<String> {
    (c.1 > 0).then(|| match c.1.saturating_sub(c.0) {
        0 | 1 => format!("{que} en el próximo cofre"),
        n => format!("{que} en {n} cofres más"),
    })
}

fn de_donde_salen(c: &Cofre) -> String {
    let jefes = if c.jefes_hoy.1 > 0 { format!("los jefes ({} de {} hoy) y ", c.jefes_hoy.0, c.jefes_hoy.1) } else { String::new() };
    format!("Te los dan {jefes}los Cofres de Reliquias que encontrás.")
}

fn nombre_clase(c: u8) -> &'static str {
    CLASES.get((c as usize).wrapping_sub(1)).copied().unwrap_or("tu clase")
}

fn es_arma(p: &Premio) -> bool {
    matches!(p.que, que::ARMA | que::LEGENDARIA)
}

/// Los báculos llevan el daño mágico en el nombre: si el detalle ya lo dice, se saca para que entre en un renglón.
fn sin_dm(nombre: &mut String, detalle: &str) {
    if let Some(i) = nombre.find(" (DM ").filter(|_| detalle.starts_with("DM ")) {
        nombre.truncate(i);
    }
}

/// "Cofre de Pociones (2)", "300.000 de oro".
fn que_espera(e: &Espera) -> String {
    match e.cantidad {
        n if e.objeto == 0 => format!("{} de oro", miles(n as i64)),
        n if n > 1 => format!("{} ({})", e.nombre, miles(n as i64)),
        _ => e.nombre.clone(),
    }
}

/// ¿Lo que salió no entró y hay que retirarlo?
fn no_entro(p: &Premio, c: &Cofre) -> bool {
    let objeto = if p.que == que::ORO { 0 } else { p.objeto };
    matches!(p.que, que::ARMA | que::LEGENDARIA | que::OBJETO | que::ORO) && c.espera.iter().any(|e| e.objeto == objeto)
}

/// Dónde quedó lo que salió.
fn donde_quedo(p: &Premio, c: &Cofre) -> String {
    match p.que {
        que::COLGANTE => "Ya es de tu cuenta: te lo ponés en Mis cosas.".into(),
        que::SKIN => "Ya es de tu cuenta: te la ponés en Mis cosas.".into(),
        que::COLOR => "Ya es de tu cuenta: lo elegís en Mis cosas.".into(),
        que::FRAGMENTOS => format!("Con éstos tenés {}.", miles(c.fragmentos as i64)),
        _ if no_entro(p, c) => "No te entró: retiralo acá al lado cuando tengas lugar.".into(),
        que::ORO => "Ya se sumó a tu oro.".into(),
        _ => "Ya está en tu inventario.".into(),
    }
}

/// Alto de cada renglón para que los `n` premios entren en `alto` sin moverse. Con más de catorce, hay que moverlos.
fn alto_de_premio(n: usize, alto: f32) -> f32 {
    ((alto - 4.0) / n.max(1) as f32).floor().clamp(28.0, 38.0)
}

/// Lo que se confirma antes de gastar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Pregunta {
    Abrir { clase: u8, precio: i32 },
    Canjear(Canje),
}

impl Pregunta {
    /// El título, el texto y el botón.
    pub fn texto(&self, m: &MiCofre, b: Bolsillos) -> (&'static str, String, &'static str) {
        let vacio = Cofre::default();
        let c = m.d.as_ref().unwrap_or(&vacio);
        match self {
            Pregunta::Abrir { .. } if m.en_duda() && por_que_no(c, b).is_some() => {
                ("Ver qué trajo", "Se cortó cuando abrías un cofre.\nSi se llegó a abrir, vas a ver qué trajo.\nNo se cobra otro.".into(), "Ver")
            }
            Pregunta::Abrir { clase, precio } => {
                let tenes = alcanza_con(c, b);
                let antes = if m.dudoso { "\nEl anterior se cortó: si se llegó a abrir, vas a ver qué trajo y no se cobra otro." } else { "" };
                let t = format!(
                    "Un cofre por {} {}.\nLas armas son para {}.\nTenés {} y te quedan {}.\nLo que sale es al azar y no se devuelve.{antes}",
                    miles(*precio as i64),
                    creditos(c),
                    nombre_clase(*clase),
                    miles(tenes),
                    miles(tenes - *precio as i64)
                );
                ("Abrir un cofre", t, "Abrir")
            }
            Pregunta::Canjear(x) => {
                let t = format!(
                    "{} por {} fragmentos.\nTenés {} y te quedan {}.\nNo se puede deshacer.",
                    x.nombre,
                    miles(x.cuesta as i64),
                    miles(c.fragmentos as i64),
                    miles(c.fragmentos as i64 - x.cuesta as i64)
                );
                ("Canjear fragmentos", t, "Canjear")
            }
        }
    }
}

impl App {
    pub fn recibir_cofre(&mut self, c: Cofre) {
        if self.cofre.recibir(c, get_time()) {
            self.son.wav(SND_ABRE, 0);
        }
    }

    /// Se dijo que sí.
    pub fn cofre_confirmado(&mut self, p: Pregunta) {
        let t = get_time();
        match p {
            Pregunta::Abrir { clase, precio } => {
                if let Some(pedido) = self.cofre.pedir_abrir(t) {
                    self.comando_extra(format!("TIENDA COFRE ABRIR {clase} {pedido} {precio}"));
                }
            }
            Pregunta::Canjear(c) => {
                if let Some(pedido) = self.cofre.pedir_canje(c.objeto, t) {
                    self.comando_extra(format!("TIENDA COFRE CANJEAR {} {pedido} {}", c.objeto, c.cuesta));
                }
            }
        }
    }

    /// La solapa. Devuelve lo que hay que preguntar.
    pub(crate) fn tl_cofre(&mut self, izq: R, der: R, b: Bolsillos) -> Option<Pregunta> {
        let mut m = std::mem::take(&mut self.cofre);
        let mut pregunta = None;
        if let Some(d) = m.d.take() {
            match m.salio.clone() {
                Some((p, desde)) => {
                    if self.co_salio(izq, &d, &p, get_time() - desde) {
                        m.volver_a_la_tabla();
                    }
                }
                None => self.co_tabla(izq, &d, &mut m.scroll),
            }
            pregunta = self.co_abrir(der, &d, &mut m, b);
            m.d = Some(d);
        }
        self.cofre = m;
        pregunta
    }

    /// El dibujo de un objeto: el que dicen los datos del juego.
    fn co_grh(&mut self, objeto: i16) -> i32 {
        self.datos_juego().and_then(|d| d.objeto(objeto as i32).map(|o| o.grh)).unwrap_or(0)
    }

    /// Un gráfico entero adentro de `c`, sin estirarlo.
    fn co_dibujo(&mut self, grh: i32, c: R) {
        let (w, h) = self.r.tamano(grh);
        if w > 0.0 && h > 0.0 {
            let s = (c.w / w).min(c.h / h);
            self.grh_ui(grh, c.x + (c.w - w * s) / 2.0, c.y + (c.h - h * s) / 2.0, w * s, h * s, WHITE);
        }
    }

    fn co_icono(&mut self, c: R, p: &Premio) {
        self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.6));
        self.ui.borde(c, if es_arma(p) { O_DORADO } else { O_DORADO_OSC });
        // El grande, tres veces justas el dibujo.
        let m = if c.w > 100.0 { 4.0 } else { 1.0 };
        let c = r(c.x + m, c.y + m, c.w - 2.0 * m, c.h - 2.0 * m);
        let grh = match p.objeto {
            _ if p.icono > 0 => p.icono,
            0 => 0,
            o => self.co_grh(o),
        };
        let grh = match p.que {
            _ if grh > 0 => grh,
            // Los que no son un objeto y vienen sin dibujo.
            que::COLGANTE => 15558,
            que::FRAGMENTOS => 701,
            que::ORO => 511,
            que::SKIN => 12813,
            que::COLOR => {
                // Una paleta: seis de los colores de las skins.
                let (l, x0, y0) = (c.w / 4.0, c.x + c.w / 8.0, c.y + c.h / 4.0);
                for (i, &[x, y, z]) in ao_recursos::tinte::COLORES.iter().take(6).enumerate() {
                    let k = r(x0 + (i % 3) as f32 * l, y0 + (i / 3) as f32 * l, l - 1.0, l - 1.0);
                    self.ui.rect_degradado(k, Color::from_rgba(x, y, z, 255), Color::from_rgba(x / 2, y / 2, z / 2, 255));
                }
                return;
            }
            _ => GRH_COFRE,
        };
        self.co_dibujo(grh, c);
    }

    /// Con el mouse encima de `a`: el cartel de siempre si se conoce el objeto o, si no entró, el texto entero.
    fn co_ayuda(&mut self, a: R, objeto: i16, nombre: &str, detalle: &str, corto: bool) {
        if !a.contiene(self.ui.mouse) {
            return;
        }
        if objeto > 0 && self.datos_juego().is_some_and(|d| d.objeto(objeto as i32).is_some()) {
            let it = Item { obj: objeto, nombre: nombre.into(), cantidad: 1, puede_usar: true, ..Default::default() };
            self.ayuda_item(&it, Lugar::Tienda);
        } else if corto {
            self.ui.ayuda = Some(format!("{nombre}\n{detalle}").trim_end().into());
        }
    }

    /// Un texto de un renglón que, si no entra, termina en puntos. Devuelve si se cortó.
    fn co_renglon(&self, s: &str, a: R, c: Color, tam: f32) -> bool {
        // Con lo justo, la letra se achicaría.
        let t = self.ui.acortar(s, a.w - 3.0, tam);
        self.tl_texto(&t, a, c, Alin::Izq, tam);
        t != s
    }

    /// Todos los premios, con lo que puede salir cada uno.
    fn co_tabla(&mut self, a: R, d: &Cofre, scroll: &mut usize) {
        self.etiqueta_oscura("Lo que puede salir", a.x, a.y);
        let caja = r(a.x, a.y + 18.0, a.w, a.h - 18.0);
        let alto = alto_de_premio(d.premios.len(), caja.h);
        if self.flechas_para(Vid::Tienda, "tienda.nombre") {
            match self.flecha().1 {
                -1 => *scroll = scroll.saturating_sub(1),
                1 => *scroll += 1,
                _ => {}
            }
        }
        for (i, f) in self.sb_filas(caja, d.premios.len(), alto, scroll) {
            let p = &d.premios[i];
            let arma = es_arma(p);
            if arma {
                self.ui.degradado_h(r(f.x, f.y + 1.0, f.w, f.h - 2.0), Color::new(1.0, 0.80, 0.35, 0.24), Color::new(1.0, 0.80, 0.35, 0.05));
            }
            let l = (f.h - 4.0).min(32.0);
            self.co_icono(r(f.x + 3.0, f.y + (f.h - l) / 2.0, l, l), p);
            let (x, w) = (f.x + l + 11.0, f.w - l - 11.0 - 56.0);
            // El nombre y el detalle, juntos y en el medio.
            let y = f.y + (f.h - 27.0) / 2.0;
            let corto = if p.detalle.is_empty() {
                self.co_renglon(&p.nombre, r(x, f.y, w, f.h), if arma { O_TITULO } else { O_TEXTO }, 12.5)
            } else {
                let n = self.co_renglon(&p.nombre, r(x, y, w, 15.0), if arma { O_TITULO } else { O_TEXTO }, 12.5);
                self.co_renglon(&p.detalle, r(x, y + 14.0, w, 13.0), O_APAGADO, 10.5) || n
            };
            self.tl_texto(&p.por_ciento(), r(f.x + f.w - 54.0, f.y, 48.0, f.h), if arma { O_TITULO } else { O_TEXTO }, Alin::Der, 13.0);
            self.co_ayuda(f, p.objeto, &p.nombre, &p.detalle, corto);
        }
    }

    /// Lo que salió, en el lugar de la tabla. Devuelve si se quiere volver.
    fn co_salio(&mut self, a: R, d: &Cofre, p: &Premio, pasado: f64) -> bool {
        self.ui.rect_degradado(a, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
        self.ui.borde(a, if es_arma(p) { O_DORADO } else { O_DORADO_OSC });
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        self.tl_texto("Te salió", r(x, a.y + 44.0, w, 18.0), O_APAGADO, Alin::Centro, 13.0);
        let icono = r(a.x + (a.w - 104.0) / 2.0, a.y + 74.0, 104.0, 104.0);
        self.co_icono(icono, p);
        let mut y = a.y + 198.0;
        for l in self.ui.envolver_ex(&p.nombre, w, 18.0, true) {
            self.ui.texto_caja(&l, r(x, y, w, 24.0), Alin::Centro, 18.0, O_TITULO, true, Trazo::Sombra);
            y += 24.0;
        }
        y = self.tl_parrafo(&p.detalle, r(x, y + 4.0, w, 40.0), O_TEXTO, Alin::Centro, 12.5);
        let color = if no_entro(p, d) { O_TITULO } else { BIEN };
        self.tl_parrafo(&donde_quedo(p, d), r(x, y + 12.0, w, 40.0), color, Alin::Centro, 12.0);
        // Se aclara: lo de abajo ya está dibujado.
        let falta = 1.0 - (pasado / APARECE).clamp(0.0, 1.0) as f32;
        if falta > 0.0 {
            self.ui.rect(r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0), Color::new(0.06, 0.05, 0.04, falta));
        }
        self.co_ayuda(icono, p.objeto, &p.nombre, "", false);
        self.cm_boton(r(a.x + (a.w - 140.0) / 2.0, a.y + a.h - 44.0, 140.0, 26.0), "Volver a la tabla", true)
    }

    /// La columna de la derecha.
    fn co_abrir(&mut self, a: R, d: &Cofre, m: &mut MiCofre, b: Bolsillos) -> Option<Pregunta> {
        let t = get_time();
        let ocupado = m.ocupado(t);
        let mut pregunta = None;

        let c = r(a.x, a.y, a.w, 98.0);
        self.ui.rect_degradado(c, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
        self.ui.borde(c, O_DORADO_OSC);
        self.co_dibujo(GRH_COFRE, r(c.x + 12.0, c.y + 17.0, 64.0, 64.0));
        let (x, w) = (c.x + 90.0, c.w - 98.0);
        self.tl_texto("Armas para:", r(x, c.y + 8.0, 70.0, 20.0), O_TEXTO, Alin::Izq, 12.0);
        let clase = m.clase.unwrap_or(d.clase);
        let nombres: Vec<&str> = d.clases.iter().map(|&c| nombre_clase(c)).collect();
        let sel = d.clases.iter().position(|&c| c == clase);
        if let Some(i) = self.ui.desplegable("tienda.cofre", r(x + 72.0, c.y + 8.0, w - 72.0, 20.0), &nombres, sel.unwrap_or(usize::MAX)) {
            // Con algo en camino se sigue viendo la de antes: la tabla que se ve es la que se sortea.
            if let Some(&n) = d.clases.get(i).filter(|_| !ocupado) {
                (m.clase, m.espera) = (Some(n), Some(t));
                self.comando_extra(format!("TIENDA COFRE VER {n}"));
            }
        }
        let cuantos = [contador("Colgante seguro", d.colgante), contador("Arma segura", d.arma)];
        let mut y = c.y + 35.0;
        for l in cuantos.iter().flatten() {
            self.tl_texto(l, r(x, y, w, 16.0), O_TEXTO, Alin::Izq, 12.0);
            y += 16.0;
        }
        let l = format!("Hoy {} de {} · este mes {} de {}", d.hoy.0, d.hoy.1, d.mes.0, d.mes.1);
        self.tl_texto(&l, r(x, c.y + 72.0, w, 16.0), O_APAGADO, Alin::Izq, 11.0);

        let mut y = c.y + c.h + 7.0;
        let no = por_que_no(d, b);
        let boton = r(a.x + a.w - 180.0, y, 180.0, 28.0);
        self.tl_parrafo("Lo que sale es al azar\ny no se devuelve.", r(a.x, y, a.w - 190.0, 28.0), O_APAGADO, Alin::Izq, 11.0);
        let texto = match &no {
            Some(_) if m.en_duda() => "Ver qué trajo".to_string(),
            _ => format!("{} ({} créditos)", if m.salio.is_some() { "Abrir otro" } else { "Abrir" }, miles(d.precio as i64)),
        };
        if self.cm_boton(boton, &texto, (no.is_none() || m.en_duda()) && !ocupado) {
            // Se paga con los porcentajes a la vista.
            m.volver_a_la_tabla();
            pregunta = Some(Pregunta::Abrir { clase: d.clase, precio: d.precio });
        }
        y += 33.0;
        // Una respuesta rápida no alcanza a mostrar el aviso. Los dos van en el mismo lugar, así lo de abajo no se mueve.
        let l = match m.espera {
            Some(desde) if t - desde > 0.4 => "Esperando la respuesta del servidor...",
            _ if d.solo_regalo => "Por ahora se paga sólo con créditos de regalo.",
            _ => "",
        };
        self.tl_texto(l, r(a.x, y, a.w, 14.0), O_APAGADO, Alin::Izq, 11.0);
        y += 15.0;
        if let Some(l) = no {
            y = self.tl_parrafo(&l, r(a.x, y, a.w, 30.0), MAL, Alin::Izq, 12.0);
        }
        y += 7.0;

        if !d.espera.is_empty() {
            self.etiqueta_oscura("Esperando lugar en tu inventario", a.x, y);
            let alto = d.espera.len().min(3) as f32 * 22.0 + 4.0;
            let caja = r(a.x, y + 17.0, a.w, alto);
            for (i, f) in self.sb_filas(caja, d.espera.len(), 22.0, &mut m.scroll_espera) {
                let e = &d.espera[i];
                let grh = if e.objeto == 0 { 511 } else { self.co_grh(e.objeto) };
                self.co_dibujo(grh, r(f.x + 4.0, f.y + 2.0, 18.0, 18.0));
                let n = que_espera(e);
                let corto = self.co_renglon(&n, r(f.x + 28.0, f.y, f.w - 104.0, f.h), O_TEXTO, 12.0);
                if self.cm_boton(r(f.x + f.w - 70.0, f.y + 2.0, 68.0, 18.0), "Retirar", !ocupado) {
                    m.espera = Some(t);
                    self.comando_extra(format!("TIENDA COFRE RETIRAR {}", e.id));
                }
                self.co_ayuda(r(f.x, f.y, f.w - 74.0, f.h), e.objeto, &n, "", corto);
            }
            y += 17.0 + alto + 8.0;
        }

        self.etiqueta_oscura(&format!("Fragmentos: {}", miles(d.fragmentos as i64)), a.x, y);
        y = self.tl_parrafo(&de_donde_salen(d), r(a.x, y + 17.0, a.w, 28.0), O_APAGADO, Alin::Izq, 11.0) + 4.0;
        if d.canjes.is_empty() {
            return pregunta;
        }
        let caja = r(a.x, y, a.w, a.y + a.h - y);
        let alto = ((caja.h - 4.0) / d.canjes.len() as f32).floor().clamp(29.0, 36.0);
        let alto_caja = (d.canjes.len() as f32 * alto + 4.0).min(caja.h);
        for (i, f) in self.sb_filas(r(caja.x, caja.y, caja.w, alto_caja), d.canjes.len(), alto, &mut m.scroll_canjes) {
            let x = &d.canjes[i];
            let l = (f.h - 4.0).min(32.0);
            let p = Premio { que: if x.legendaria { que::LEGENDARIA } else { que::ARMA }, objeto: x.objeto, ..Default::default() };
            self.co_icono(r(f.x + 3.0, f.y + (f.h - l) / 2.0, l, l), &p);
            let (tx, w) = (f.x + l + 10.0, f.w - l - 10.0 - 106.0);
            let y = f.y + (f.h - 27.0) / 2.0;
            let n = self.co_renglon(&x.nombre, r(tx, y, w, 15.0), if x.legendaria { O_TITULO } else { O_TEXTO }, 12.0);
            let corto = self.co_renglon(&x.detalle, r(tx, y + 14.0, w, 13.0), O_APAGADO, 10.5) || n;
            let boton = r(f.x + f.w - 100.0, f.y + (f.h - 22.0) / 2.0, 98.0, 22.0);
            if self.cm_boton(boton, &format!("Canjear ({})", miles(x.cuesta as i64)), !ocupado && d.fragmentos >= x.cuesta) {
                pregunta = Some(Pregunta::Canjear(x.clone()));
            }
            self.co_ayuda(r(f.x, f.y, f.w - 104.0, f.h), x.objeto, &x.nombre, &x.detalle, corto);
        }
        pregunta
    }
}

/// `premium cofre [QUÉ...]` en las pruebas de pantalla (`bench.rs`). Devuelve la pregunta abierta, si se pidió una.
pub fn demo(app: &mut App, arg: &str) -> Option<Pregunta> {
    let con = |x: &str| arg.split_whitespace().any(|p| p == x);
    let nigromante = con("nigromante");
    let p = |que, nombre: &str, detalle: &str, partes, objeto, icono| Premio { que, nombre: nombre.into(), detalle: detalle.into(), partes, objeto, icono };
    let (arma, legendarias) = if nigromante {
        ((2135, "Báculo del Último Aliento (DM +16)", "DM +16"), vec![(2139, "Báculo de las Horas (DM +15)", "DM +15: los hechizos salen un 4 % más seguido")])
    } else {
        (
            (2124, "Juramento del León", "Golpe 26/34"),
            vec![(2136, "Filo de la Tormenta Blanca", "Golpe 25/33: pega un 5 % más seguido"), (2137, "Invierno Quieto", "Golpe 24/32: 15 de cada 100 golpes paralizan 4 segundos (no a los jefes)")],
        )
    };
    let uno = 1200;
    let mut premios = vec![
        p(que::COLGANTE, "Colgante del Vampiro", "", 5 * uno, 0, 15558),
        p(que::COLGANTE, "Colgante de la Luna Azul", "", 5 * uno, 0, 15559),
        p(que::COLGANTE, "Colgante de Midas", "", 5 * uno, 0, 15560),
        p(que::COLGANTE, "Colgante del Buscador", "", 5 * uno, 0, 15561),
        p(que::ARMA, arma.1, arma.2, 2 * uno, arma.0, 0),
    ];
    if con("menos") {
        premios.drain(..3);
        premios[0].partes = 20 * uno;
    }
    premios.extend(legendarias.iter().map(|l| p(que::LEGENDARIA, l.1, l.2, uno / legendarias.len() as i32, l.0, 0)));
    premios.extend([
        p(que::FRAGMENTOS, "5 fragmentos", "", 25 * uno, 0, 0),
        p(que::OBJETO, "2 x Cofre de Pociones", "", 20 * uno, 2089, 0),
        p(que::COLOR, "Un color para una de tus skins", "", 15 * uno, 0, 0),
        p(que::ORO, "300.000 monedas de oro", "", 10 * uno, 0, 0),
        p(que::SKIN, "Una skin de arma que no tengas", "", 5 * uno, 0, 0),
        p(que::OBJETO, "Pendiente del Sacrificio", "", 2 * uno, 1081, 0),
    ]);
    if con("catorce") {
        premios.push(p(que::OBJETO, "Un premio con un nombre tan largo que no entra en el renglón", "Y un detalle que tampoco entra, para ver cómo se corta en la tabla", uno, 0, 0));
    }
    let canje = |&(objeto, nombre, detalle): &(i16, &str, &str), legendaria| Canje { objeto, nombre: nombre.into(), detalle: detalle.into(), legendaria, cuesta: if legendaria { 480 } else { 240 } };
    let espera = [(2124, 1, "Juramento del León"), (0, 300_000, "300.000 monedas de oro"), (2089, 2, "Cofre de Pociones"), (1081, 1, "Pendiente del Sacrificio"), (2135, 1, "Báculo del Último Aliento (DM +16)")];
    let espera = espera.iter().cycle().zip(1..).map(|(&(objeto, cantidad, n), id)| Espera { id, objeto, cantidad, nombre: n.into() });
    let salio = match arg {
        _ if con("salio") => Some(premios.iter().find(|p| p.que == que::OBJETO).cloned()),
        _ if con("arma") => Some(premios.iter().find(|p| p.que == que::ARMA).cloned()),
        _ if con("fragmentos") => Some(premios.iter().find(|p| p.que == que::FRAGMENTOS).cloned()),
        _ => None,
    };
    let d = Cofre {
        precio: 250,
        solo_regalo: !con("todos"),
        motivo: if con("apagado") { "Hoy ya abriste los 10 de tu cuenta. Mañana podés abrir más.".into() } else { String::new() },
        clase: if nigromante { 18 } else { 3 },
        clases: vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 17, 18],
        canjes: std::iter::once(canje(&arma, false)).chain(legendarias.iter().map(|l| canje(l, true))).collect(),
        premios,
        colgante: if con("menos") { (0, 0) } else { (3, 10) },
        arma: (41, 50),
        hoy: if con("apagado") { (10, 10) } else { (2, 10) },
        mes: if con("apagado") { (17, 30) } else { (7, 30) },
        fragmentos: if con("pobre") { 0 } else { 323 },
        jefes_hoy: if con("pobre") { (0, 6) } else { (5, 6) },
        espera: espera.take(if con("espera") { 8 } else if con("uno") { 1 } else { 0 }).collect(),
        salio: salio.flatten(),
    };
    let (clase, precio, c) = (d.clase, d.precio, d.canjes[0].clone());
    app.cofre = MiCofre { abrir: d.salio.is_some().then(String::new), ..Default::default() };
    app.recibir_cofre(d);
    app.cofre.dudoso = con("dudoso");
    match arg {
        _ if con("preguntar") => Some(Pregunta::Abrir { clase, precio }),
        _ if con("canjear") => Some(Pregunta::Canjear(c)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn salio(nombre: &str) -> Option<Premio> {
        Some(Premio { nombre: nombre.into(), ..Default::default() })
    }

    /// Mientras se paga sólo con los de regalo, los comprados no cuentan.
    #[test]
    fn con_que_se_paga() {
        let c = Cofre { precio: 250, solo_regalo: true, ..Default::default() };
        assert_eq!(por_que_no(&c, (0, 250)), None);
        assert_eq!(por_que_no(&c, (9000, 200)).unwrap(), "Te faltan 50 créditos de regalo.");
        let c = Cofre { solo_regalo: false, ..c };
        assert_eq!(por_que_no(&c, (100, 150)), None);
        assert_eq!(por_que_no(&c, (100, 100)).unwrap(), "Te faltan 50 créditos.");
        // Lo que dice el servidor va primero.
        let c = Cofre { motivo: "Hoy ya abriste 10.".into(), ..c };
        assert_eq!((por_que_no(&c, (0, 0)).unwrap(), por_que_no(&c, (0, 9000)).unwrap()), (c.motivo.clone(), c.motivo.clone()));
    }

    #[test]
    fn los_contadores() {
        let c = |x| contador("Colgante seguro", x);
        assert_eq!(c((3, 10)).unwrap(), "Colgante seguro en 7 cofres más");
        assert_eq!(c((0, 10)).unwrap(), "Colgante seguro en 10 cofres más");
        assert_eq!(c((9, 10)).unwrap(), "Colgante seguro en el próximo cofre");
        // Si bajó la garantía y ya se había pasado.
        assert_eq!(c((12, 10)).unwrap(), "Colgante seguro en el próximo cofre");
        assert_eq!(c((4, 0)), None);
        let d = Cofre { jefes_hoy: (5, 6), ..Default::default() };
        assert_eq!(de_donde_salen(&d), "Te los dan los jefes (5 de 6 hoy) y los Cofres de Reliquias que encontrás.");
        assert_eq!(de_donde_salen(&Cofre::default()), "Te los dan los Cofres de Reliquias que encontrás.");
    }

    /// El mismo número hasta saber qué salió, y uno nuevo para el siguiente.
    #[test]
    fn un_cofre_no_se_paga_dos_veces() {
        let mut m = MiCofre::default();
        m.recibir(Cofre::default(), 0.0);
        let a = m.pedir_abrir(1.0).unwrap();
        assert!((8..=40).contains(&a.len()) && a.bytes().all(|b| b.is_ascii_alphanumeric()), "{a}");
        // Doble clic.
        assert_eq!(m.pedir_abrir(1.1), None);
        // Llegó otra cosa en el medio (los fragmentos de un jefe): se puede tocar de nuevo, con el mismo número.
        assert!(!m.recibir(Cofre::default(), 1.2));
        assert_eq!((m.pedir_abrir(1.3).as_ref(), m.dudoso), (Some(&a), false));
        // El servidor no contesta.
        assert!(m.ocupado(1.3 + PACIENCIA - 0.1) && !m.dudoso);
        assert_eq!((m.pedir_abrir(1.3 + PACIENCIA).as_ref(), m.dudoso), (Some(&a), true));
        // Se corta y vuelve a entrar.
        m.dudoso = false;
        m.se_corto();
        assert!(!m.hay() && m.dudoso);
        assert!(!m.recibir(Cofre::default(), 30.0));
        assert_eq!(m.pedir_abrir(31.0), Some(a.clone()));
        assert!(m.recibir(Cofre { salio: salio("Oro"), ..Default::default() }, 32.0));
        assert_eq!((m.salio.as_ref().unwrap().0.nombre.as_str(), m.dudoso, m.d.as_ref().unwrap().salio.is_none()), ("Oro", false, true));
        // La respuesta repetida no tapa nada ni vuelve a sonar.
        m.volver_a_la_tabla();
        assert!(!m.recibir(Cofre { salio: salio("Oro"), ..Default::default() }, 32.1) && m.salio.is_none());
        assert_ne!(m.pedir_abrir(33.0).unwrap(), a);
        // Salir del juego sin nada en camino no deja dudas.
        let mut m = MiCofre::default();
        m.se_corto();
        assert!(!m.dudoso);
    }

    /// Lo que salió queda a la vista aunque llegue algo más.
    #[test]
    fn lo_que_salio_queda() {
        let mut m = MiCofre::default();
        m.pedir_abrir(0.0);
        assert!(m.recibir(Cofre { salio: salio("Oro"), ..Default::default() }, 1.0));
        assert!(!m.recibir(Cofre { fragmentos: 3, ..Default::default() }, 2.0));
        assert_eq!(m.salio.as_ref().map(|s| s.1), Some(1.0));
        // Uno sin nombre no es un premio.
        m.pedir_abrir(3.0);
        assert!(!m.recibir(Cofre { salio: salio(""), ..Default::default() }, 4.0));
        assert!(m.abrir.is_some());
    }

    #[test]
    fn un_canje_no_se_hace_dos_veces() {
        let con = |fragmentos| Cofre { fragmentos, ..Default::default() };
        let mut m = MiCofre::default();
        m.recibir(con(500), 0.0);
        let a = m.pedir_canje(7, 1.0).unwrap();
        assert_eq!((m.pedir_canje(7, 1.1), m.pedir_abrir(1.1)), (None, None));
        // No se hizo: el mismo número. Otra arma es otro canje.
        m.recibir(con(500), 2.0);
        assert_eq!(m.pedir_canje(7, 3.0), Some(a.clone()));
        m.recibir(con(260), 4.0);
        let b = m.pedir_canje(7, 5.0).unwrap();
        assert_ne!(a, b);
        m.recibir(con(260), 6.0);
        assert_ne!(m.pedir_canje(8, 7.0).unwrap(), b);
        // Se cortó, pero se había hecho.
        m.se_corto();
        m.recibir(con(20), 8.0);
        assert_eq!(m.canje, None);
    }

    #[test]
    fn lo_que_se_pregunta() {
        let d = Cofre { precio: 250, solo_regalo: true, fragmentos: 300, ..Default::default() };
        let mut m = MiCofre { d: Some(d), ..Default::default() };
        let abrir = Pregunta::Abrir { clase: 3, precio: 250 };
        let t = abrir.texto(&m, (5000, 1450)).1;
        assert_eq!(t, "Un cofre por 250 créditos de regalo.\nLas armas son para Guerrero.\nTenés 1.450 y te quedan 1.200.\nLo que sale es al azar y no se devuelve.");
        m.dudoso = true;
        assert!(abrir.texto(&m, (0, 250)).1.contains("no se cobra otro"));
        // Se cortó con los últimos créditos: se puede preguntar igual qué trajo.
        assert!(!m.en_duda());
        m.abrir = Some("abcdefgh".into());
        assert!(m.en_duda() && abrir.texto(&m, (0, 250)).1.starts_with("Un cofre por"));
        let (titulo, t, boton) = abrir.texto(&m, (0, 10));
        assert_eq!((titulo, boton), ("Ver qué trajo", "Ver"));
        assert!(t.contains("No se cobra otro") && !t.contains('-'), "{t}");
        let c = Canje { objeto: 7, nombre: "Dos Lunas".into(), cuesta: 240, ..Default::default() };
        assert_eq!(Pregunta::Canjear(c).texto(&m, (0, 0)).1, "Dos Lunas por 240 fragmentos.\nTenés 300 y te quedan 60.\nNo se puede deshacer.");
    }

    #[test]
    fn el_dano_magico_se_dice_una_vez() {
        let n = |nombre: &str, detalle: &str| {
            let mut n = nombre.to_string();
            sin_dm(&mut n, detalle);
            n
        };
        assert_eq!(n("Báculo del Último Aliento (DM +16)", "DM +16"), "Báculo del Último Aliento");
        assert_eq!(n("Báculo del Último Aliento (DM +16)", ""), "Báculo del Último Aliento (DM +16)");
        assert_eq!(n("Dos Lunas", "Golpe 17/22"), "Dos Lunas");
    }

    #[test]
    fn donde_queda_cada_cosa() {
        let e = |objeto, cantidad| Espera { id: 1, objeto, cantidad, nombre: "Cofre de Pociones".into() };
        assert_eq!([e(0, 300_000), e(9, 2), e(9, 1)].map(|e| que_espera(&e)), ["300.000 de oro", "Cofre de Pociones (2)", "Cofre de Pociones"]);
        let p = |que, objeto| Premio { que, objeto, ..Default::default() };
        let c = Cofre { espera: vec![e(9, 2)], fragmentos: 1128, ..Default::default() };
        assert!(donde_quedo(&p(que::OBJETO, 9), &c).starts_with("No te entró"));
        assert_eq!(donde_quedo(&p(que::ARMA, 8), &c), "Ya está en tu inventario.");
        assert_eq!(donde_quedo(&p(que::ORO, 0), &c), "Ya se sumó a tu oro.");
        assert_eq!(donde_quedo(&p(que::FRAGMENTOS, 0), &c), "Con éstos tenés 1.128.");
        assert_eq!((nombre_clase(3), nombre_clase(18), nombre_clase(0)), ("Guerrero", "Nigromante", "tu clase"));
    }

    /// Los catorce premios entran sin mover la lista.
    #[test]
    fn la_tabla_entra_entera() {
        let alto = 402.0;
        for n in [1, 9, 13, 14] {
            assert!(alto_de_premio(n, alto) * n as f32 + 4.0 <= alto, "{n}");
        }
        assert_eq!(alto_de_premio(30, alto), 28.0);
    }
}
