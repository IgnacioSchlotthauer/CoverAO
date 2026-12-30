//! El lanzador: lo primero que se ve al abrir el juego (C-309, P-326).
//!
//! Ocupa toda la ventana, de cualquier forma: la pintura del castillo de fondo, las últimas novedades en tarjetas, y
//! abajo qué se está haciendo, cuánto falta y el botón Jugar. Corre antes de abrir los recursos del juego (en Windows un
//! archivo abierto no se puede reemplazar), así que todo lo que dibuja viene incrustado en el programa.
//!
//! La actualización la lleva [`crate::actualizar`]; acá sólo se dibuja y se avisa qué tocó el jugador.

use std::collections::VecDeque;

use ao_update::{Fase, Progreso, Resultado};
use macroquad::prelude::*;

use crate::config::Config;
use crate::datos_juego::miles;
use crate::novedades::{self, n_cambios, Dia, Lista};
use crate::ui::{self, r, Alin, Trazo, Ui, R};

const ORO: Color = Color::new(0.95, 0.76, 0.36, 1.0);
const FILO: Color = Color::new(0.78, 0.62, 0.34, 0.55);
/// Tarjetas a la vista.
const TARJETAS: usize = 4;
/// Las dos antorchas de la puerta, en la pintura.
const ANTORCHAS: [(f32, f32); 2] = [(467.0, 648.0), (752.0, 602.0)];
/// Medida de la pintura.
const FONDO: (f32, f32) = (1600.0, 1200.0);

/// Los dibujos de las tarjetas (`tools/graficos_nuevos/lanzador.py`: escenas del juego). El que no está, o el de
/// una novedad más nueva que el programa, muestra el castillo.
const DIBUJOS: [(&str, &[u8]); 10] = [
    ("reliquias", include_bytes!("../assets/lanzador/reliquias.jpg")),
    ("flechas", include_bytes!("../assets/lanzador/flechas.jpg")),
    ("ejercitos", include_bytes!("../assets/lanzador/ejercitos.jpg")),
    ("monturas", include_bytes!("../assets/lanzador/monturas.jpg")),
    ("criaturas", include_bytes!("../assets/lanzador/criaturas.jpg")),
    ("oficios", include_bytes!("../assets/lanzador/oficios.jpg")),
    ("ciudad", include_bytes!("../assets/lanzador/ciudad.jpg")),
    ("skins", include_bytes!("../assets/lanzador/skins.jpg")),
    ("combate", include_bytes!("../assets/lanzador/combate.jpg")),
    ("taller", include_bytes!("../assets/lanzador/taller.jpg")),
];

#[cfg(test)]
pub fn hay_dibujo(nombre: &str) -> bool {
    nombre == "castillo" || DIBUJOS.iter().any(|d| d.0 == nombre)
}

/// Lo que pidió el jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pedido {
    Jugar,
    CrearCuenta,
    /// Revisar todos los archivos.
    Reparar,
    /// Buscar otra vez después de un error.
    Reintentar,
}

#[derive(Default)]
enum Vista {
    #[default]
    Inicio,
    /// La lista de cambios: de una tarjeta o de todas.
    Leer { titulo: String, dias: Vec<Dia>, todas: bool },
    Opciones,
}

/// A qué ritmo baja: los bytes de los últimos segundos.
#[derive(Default)]
struct Ritmo(VecDeque<(f64, u64)>);

impl Ritmo {
    const SEGUNDOS: f64 = 4.0;

    /// Bytes por segundo; `None` mientras no hay con qué medir.
    fn medir(&mut self, t: f64, bytes: u64) -> Option<f64> {
        if self.0.back().is_some_and(|u| u.1 > bytes) {
            self.0.clear();
        }
        // Una muestra cada décima de segundo alcanza.
        if !self.0.back().is_some_and(|u| t - u.0 < 0.1) {
            self.0.push_back((t, bytes));
        }
        while self.0.len() > 1 && t - self.0[0].0 > Self::SEGUNDOS {
            self.0.pop_front();
        }
        let (t0, b0) = *self.0.front()?;
        (t - t0 >= 1.0 && bytes > b0).then(|| (bytes - b0) as f64 / (t - t0))
    }
}

pub struct Lanzador {
    ui: Ui,
    letra: Font,
    fondo: Option<Texture2D>,
    logo: Option<Texture2D>,
    /// Un resplandor redondo, para las antorchas.
    luz: Texture2D,
    dibujos: Vec<(String, Texture2D)>,
    /// Las novedades que ya tenía el jugador.
    viejas: Vec<Dia>,
    /// Las que se muestran, y cuáles no vio todavía.
    secciones: Vec<Dia>,
    sin_ver: Vec<(String, String)>,
    /// Ya se leyeron las que trae el parche.
    adelanto: bool,
    elegida: usize,
    vista: Vista,
    lista: Lista,
    ritmo: Ritmo,
    version: String,
    /// Las opciones como están en el disco, para no pisar lo que guarde otro juego abierto.
    base: Config,
    /// Cuándo empezó el cuadro.
    desde: f64,
}

/// Lo que se ve de la ventana, en las medidas de [`Ui`]: por lo menos 800×600.
fn visible(ui: &Ui) -> R {
    r(-ui.ox / ui.escala, -ui.oy / ui.escala, screen_width() / ui.escala, screen_height() / ui.escala)
}

/// Qué parte de una imagen de `t` tapa una caja de `a` sin deformarse. `foco` (0 a 1): qué se conserva al recortar.
fn cubrir(t: (f32, f32), a: (f32, f32), foco: (f32, f32)) -> R {
    let k = (a.0 / t.0).max(a.1 / t.1);
    let (w, h) = (a.0 / k, a.1 / k);
    r((t.0 - w) * foco.0, (t.1 - h) * foco.1, w, h)
}

/// El alto del panel con una lista de `lista` (0: todavía no se midió) en un lugar de `lugar`, que con la ventana
/// achicada al mínimo puede ser negativo.
fn alto_de_lectura(lista: f32, lugar: f32) -> f32 {
    if lista > 0.0 { (lista + 74.0).max(150.0).min(lugar) } else { lugar }
}

/// ¿La ventana está minimizada? Windows la deja de un píxel, y se sigue dibujando.
fn minimizada() -> bool {
    screen_width() < 32.0 || screen_height() < 32.0
}

/// Cuánto ocupa el texto de la novedad elegida en un ancho `w`.
fn ancho_texto(w: f32) -> f32 {
    (w * 0.50).min(430.0)
}

/// "3,2 MB", "840 KB".
fn peso(b: f64) -> String {
    if b < 1_048_576.0 {
        format!("{:.0} KB", (b / 1024.0).ceil())
    } else {
        format!("{:.1} MB", b / 1_048_576.0).replace('.', ",")
    }
}

/// "40 segundos", "3 minutos".
fn falta(s: f64) -> String {
    match s.ceil() as i64 {
        ..=1 => "1 segundo".into(),
        s @ 2..=89 => format!("{s} segundos"),
        s => format!("{} minutos", (s + 30) / 60),
    }
}

/// Lo que dice abajo: qué se está haciendo, el detalle y cuánto va (`None`: no se sabe).
fn estado(p: &Progreso, res: Option<&Resultado>, ritmo: Option<f64>) -> (String, String, Option<f32>) {
    if let Some(res) = res {
        let (t, d, f) = match res {
            Resultado::SinServidor(_) => {
                ("No se pudo buscar actualizaciones", "El servidor no responde. Podés entrar igual con la versión que tenés.".to_string(), 0.0)
            }
            Resultado::Fallo(m) => {
                let mut l = m.trim_end_matches('.').chars();
                let m: String = l.next().into_iter().flat_map(char::to_uppercase).chain(l).collect();
                ("No se pudo actualizar", format!("{m}. Podés entrar igual."), 0.0)
            }
            Resultado::Reparado { .. } => ("Archivos revisados", res.mensaje(), 1.0),
            Resultado::Actualizado { .. } => ("Actualización instalada", "Tenés la última versión.".to_string(), 1.0),
            // No se buscó (se apagó en las opciones), o el servidor no publica ninguna.
            Resultado::SinActualizaciones => ("Listo para jugar", "Se entra con la versión que tenés instalada.".to_string(), 1.0),
            Resultado::AlDia { .. } => ("El juego está al día", "Tenés la última versión.".to_string(), 1.0),
        };
        return (t.into(), d, Some(f));
    }
    let archivos = || format!("{} de {} archivos", miles(p.archivos_hechos.min(p.archivos_total) as i64), miles(p.archivos_total as i64));
    let (t, d) = match p.fase {
        Fase::Buscando => ("Buscando actualizaciones", "Preguntando al servidor si hay algo nuevo".to_string()),
        Fase::Comparando => ("Revisando los archivos del juego", archivos()),
        Fase::Descargando => {
            let mut d = format!("{} de {}", peso(p.bytes_hechos as f64), peso(p.bytes_total as f64));
            if let Some(v) = ritmo {
                let f = falta(p.bytes_total.saturating_sub(p.bytes_hechos) as f64 / v);
                let quedan = if f == "1 segundo" { "falta" } else { "faltan" };
                d += &format!("  ·  {} por segundo  ·  {quedan} {f}", peso(v));
            }
            ("Bajando la actualización", d)
        }
        Fase::Verificando => ("Comprobando lo que se bajó", archivos()),
        Fase::Aplicando => ("Instalando la actualización", archivos()),
        Fase::Listo => ("Terminando", String::new()),
    };
    let f = (p.bytes_total > 0 || p.archivos_total > 0).then(|| p.fraccion());
    (t.into(), d, f)
}

/// La fecha sin el año, para una tarjeta: "30 de diciembre".
fn sin_anio(f: &str) -> &str {
    f.rsplit_once(" de ").filter(|(_, a)| a.chars().all(|c| c.is_ascii_digit())).map_or(f, |x| x.0)
}

/// "30 DIC", para la esquina de una tarjeta.
fn fecha_corta(f: &str) -> String {
    let mut p = sin_anio(f).split(" de ");
    match (p.next(), p.next()) {
        (Some(d), Some(m)) => format!("{d} {}", m.chars().take(3).collect::<String>().to_uppercase()),
        _ => f.to_uppercase(),
    }
}

/// El título de una tarjeta: el de la parte o, si el día no está partido, la fecha.
fn titulo_de(d: &Dia) -> String {
    if d.titulo.is_empty() { format!("Novedades del {}", sin_anio(&d.fecha)) } else { d.titulo.clone() }
}

/// Un resplandor redondo y blando.
fn resplandor() -> Texture2D {
    const N: usize = 64;
    let mut px = Vec::with_capacity(N * N * 4);
    for i in 0..N * N {
        let (x, y) = ((i % N) as f32 - 31.5, (i / N) as f32 - 31.5);
        let a = (1.0 - (x * x + y * y).sqrt() / 31.5).max(0.0);
        px.extend([255, 255, 255, (a * a * 255.0) as u8]);
    }
    let t = crate::recursos::textura_rgba(N as u16, N as u16, &px);
    t.set_filter(FilterMode::Linear);
    t
}

/// La pintura del castillo en toda la ventana.
pub fn castillo(ui: &Ui, t: &Texture2D, c: Color) {
    let v = visible(ui);
    ui.imagen_parte(t, cubrir((t.width(), t.height()), (v.w, v.h), (0.5, 0.42)), v, c);
}

/// Las secciones de `nuevas` que tienen algo que no está en `viejas`.
fn cuales(nuevas: &[Dia], viejas: &[Dia]) -> Vec<(String, String)> {
    if viejas.is_empty() || nuevas == viejas {
        return Vec::new();
    }
    novedades::sin_ver(nuevas.to_vec(), viejas).into_iter().map(|d| (d.fecha, d.titulo)).collect()
}

impl Lanzador {
    /// `actuales`: las novedades de la carpeta del juego. `vistas`: las que había la última vez que se tocó Jugar
    /// (vacías: no se sabe).
    pub fn nuevo(actuales: Vec<Dia>, vistas: &[Dia], version: String, cfg: &Config) -> Option<Self> {
        let letra = |b: &[u8]| {
            let mut f = load_ttf_font_from_bytes(b).ok()?;
            f.set_filter(FilterMode::Nearest);
            Some(f)
        };
        let mut ui = Ui::new(letra(include_bytes!("../assets/DejaVuSans.ttf"))?, letra(include_bytes!("../assets/DejaVuSans-Bold.ttf"))?);
        (ui.mejorado, ui.toda_la_ventana) = (true, true);
        Some(Self {
            ui,
            letra: letra(include_bytes!("../assets/clasica/logo/AlmendraSC-Regular.ttf"))?,
            fondo: crate::recursos::textura_incrustada("lanzador-fondo"),
            logo: crate::recursos::textura_incrustada("lanzador-logo"),
            luz: resplandor(),
            dibujos: Vec::new(),
            sin_ver: cuales(&actuales, vistas),
            viejas: if vistas.is_empty() { actuales.clone() } else { vistas.to_vec() },
            secciones: actuales,
            adelanto: false,
            elegida: 0,
            vista: Vista::Inicio,
            lista: Lista::default(),
            ritmo: Ritmo::default(),
            version,
            base: cfg.clone(),
            desde: get_time(),
        })
    }

    pub fn poner_version(&mut self, v: String) {
        self.version = v;
    }

    /// Con la búsqueda terminada, hasta que el jugador toca algo.
    pub async fn esperar(&mut self, p: &Progreso, res: &Resultado, cfg: &mut Config) -> Pedido {
        loop {
            let pedido = self.cuadro(p, Some(res), cfg, false);
            self.siguiente(cfg).await;
            if let Some(q) = pedido {
                return q;
            }
        }
    }

    /// Muestra el cuadro. Sin sincronizar con la pantalla no pasa de 60 por segundo, y minimizado de 10: esto queda
    /// abierto hasta que alguien toca Jugar.
    pub async fn siguiente(&self, cfg: &Config) {
        next_frame().await;
        let v = &cfg.video;
        if minimizada() {
            crate::frenar(self.desde, 10);
        } else if !v.vsync || v.fps_maximo > 0 {
            crate::frenar(self.desde, if v.fps_maximo > 0 { v.fps_maximo.min(60) } else { 60 });
        }
    }

    /// Guarda las opciones. Si otro juego abierto guardó algo mientras tanto, se conserva.
    fn guardar(&mut self, cfg: &mut Config) {
        let ruta = crate::config::carpeta_exe().join(crate::config::ARCHIVO);
        if let Some(disco) = Config::leer_si_esta(&ruta).filter(|d| *d != self.base) {
            *cfg = Config::fusionar(&self.base, cfg, &disco);
        }
        match cfg.guardar(&ruta) {
            Ok(()) => self.base = cfg.clone(),
            Err(e) => crate::registro::error(&format!("no se pudieron guardar las opciones: {e}")),
        }
    }

    // ------------------------------------------------------------------ letra de los títulos

    fn tam(&self, tam: f32) -> u16 {
        (tam * self.ui.escala).round().clamp(6.0, 200.0) as u16
    }

    fn ancho(&self, s: &str, tam: f32) -> f32 {
        measure_text(s, Some(&self.letra), self.tam(tam), 1.0).width / self.ui.escala
    }

    /// Texto con la letra del logo, con sombra. (x, y): la esquina de arriba a la izquierda.
    fn titulo(&self, s: &str, x: f32, y: f32, tam: f32, c: Color) {
        let fs = self.tam(tam);
        let (px, py) = (self.ui.px(self.ui.x(x)), self.ui.px(self.ui.y(y + tam * 0.80)));
        let d = (self.ui.escala * 1.2).max(1.0);
        for (dx, dy, color) in [(d, d * 1.4, Color::new(0.0, 0.0, 0.0, 0.85 * c.a)), (0.0, 0.0, c)] {
            draw_text_ex(s, px + dx, py + dy, TextParams { font: Some(&self.letra), font_size: fs, font_scale: 1.0, color, ..Default::default() });
        }
    }

    /// Parte `s` en renglones de `ancho` como mucho, hasta `max`; lo que no entra termina en puntos.
    fn partir(&self, s: &str, ancho: f32, tam: f32, max: usize) -> Vec<String> {
        partir(s, max, &|t| self.ancho(t, tam) <= ancho)
    }

    /// Letra chica en mayúsculas, separada.
    fn espaciado(&self, s: &str, mut x: f32, y: f32, tam: f32, c: Color) {
        let mut b = [0; 4];
        for l in s.to_uppercase().chars() {
            let l = l.encode_utf8(&mut b);
            self.ui.texto_ex(l, x, y, tam, c, true);
            x += self.ui.ancho_texto_ex(l, tam, true) + 1.6;
        }
    }

    // ------------------------------------------------------------------ piezas

    /// Degradé de izquierda a derecha.
    fn degrade(&self, a: R, c1: Color, c2: Color) {
        let (x0, x1, y0, y1) = (self.ui.x(a.x), self.ui.x(a.x + a.w), self.ui.y(a.y), self.ui.y(a.y + a.h));
        let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh { vertices: vec![v(x0, y0, c1), v(x1, y0, c2), v(x1, y1, c2), v(x0, y1, c1)], indices: vec![0, 1, 2, 0, 2, 3], texture: None });
    }

    /// ¿Se tocó `a`?
    fn toco(&mut self, a: R) -> bool {
        let si = a.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado;
        self.ui.click_usado |= si;
        si
    }

    /// Texto que se puede tocar. Termina en `derecha`; devuelve dónde empieza y si se tocó.
    fn enlace(&mut self, t: &str, derecha: f32, y: f32, tam: f32) -> (f32, bool) {
        let w = self.ui.ancho_texto(t, tam);
        let a = r(derecha - w - 4.0, y - 5.0, w + 8.0, tam + 11.0);
        let encima = a.contiene(self.ui.mouse);
        self.ui.texto_contorno(t, derecha - w, y, tam, if encima { ORO } else { ui::M_TEXTO }, false);
        if encima {
            self.ui.rect(r(derecha - w, y + tam + 3.0, w, 1.0), ORO);
        }
        (derecha - w, self.toco(a))
    }

    /// Botón con marco dorado y fondo oscuro.
    fn boton(&mut self, a: R, t: &str) -> bool {
        let encima = a.contiene(self.ui.mouse);
        self.ui.rect(a, if encima { Color::new(0.30, 0.21, 0.08, 0.92) } else { Color::new(0.03, 0.03, 0.03, 0.62) });
        self.ui.borde(a, if encima { ORO } else { Color { a: 0.9, ..FILO } });
        self.ui.texto_caja(t, a, Alin::Centro, 12.0, if encima { WHITE } else { ORO }, true, Trazo::Sombra);
        self.toco(a)
    }

    /// Un panel oscuro con el filo del juego.
    fn panel(&self, a: R) {
        self.ui.rect(r(a.x + 3.0, a.y + 4.0, a.w, a.h), Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.rect(a, Color::new(0.025, 0.025, 0.03, 0.88));
        self.ui.borde(a, FILO);
    }

    fn tilde(&self, a: R, v: bool) {
        self.ui.tilde(a, v, true);
        self.ui.borde(a, Color { a: 0.9, ..FILO });
    }

    fn casilla(&mut self, x: f32, y: f32, t: &str, v: &mut bool) -> bool {
        let a = r(x - 2.0, y - 3.0, 26.0 + self.ui.ancho_texto(t, 12.0), 19.0);
        let encima = a.contiene(self.ui.mouse);
        self.tilde(r(x, y, 13.0, 13.0), *v);
        self.ui.texto_contorno(t, x + 20.0, y, 12.0, if encima { WHITE } else { ui::M_TEXTO }, false);
        let toco = self.toco(a);
        if toco {
            *v = !*v;
        }
        toco
    }

    /// El dibujo de una tarjeta en `a`, recortado sin deformarlo.
    fn dibujo(&mut self, nombre: &str, a: R, c: Color) {
        if let Some((_, b)) = DIBUJOS.iter().find(|d| d.0 == nombre) {
            if !self.dibujos.iter().any(|d| d.0 == nombre) {
                if let Ok(i) = ao_recursos::imagen::decodificar(b) {
                    let t = crate::recursos::textura_rgba(i.ancho as u16, i.alto as u16, &i.px);
                    t.set_filter(FilterMode::Linear);
                    self.dibujos.push((nombre.to_string(), t));
                }
            }
            if let Some((_, t)) = self.dibujos.iter().find(|d| d.0 == nombre) {
                self.ui.imagen_parte(t, cubrir((t.width(), t.height()), (a.w, a.h), (0.5, 0.5)), a, c);
                return;
            }
        }
        if let Some(t) = &self.fondo {
            // La puerta del castillo, con las antorchas.
            let k = t.width() / FONDO.0;
            let f = cubrir((760.0 * k, 520.0 * k), (a.w, a.h), (0.4, 0.55));
            self.ui.imagen_parte(t, r(f.x + 250.0 * k, f.y + 330.0 * k, f.w, f.h), a, c);
        }
    }

    // ------------------------------------------------------------------ el cuadro

    /// Dibuja un cuadro. `res`: `Some` cuando terminó. `entrando`: se tocó Jugar y se está abriendo el juego.
    pub fn cuadro(&mut self, p: &Progreso, res: Option<&Resultado>, cfg: &mut Config, entrando: bool) -> Option<Pedido> {
        clear_background(BLACK);
        self.desde = get_time();
        if minimizada() {
            return None;
        }
        self.ui.comenzar();
        self.leer_adelanto(p);
        let v = visible(&self.ui);
        self.pintura(v);
        let m = if v.w > 900.0 { 44.0 } else { 30.0 };
        let abajo = r(v.x, v.y + v.h - 100.0, v.w, 100.0);
        let medio = r(v.x + m, v.y + 68.0, v.w - 2.0 * m, abajo.y - v.y - 68.0 - 16.0);
        if matches!(self.vista, Vista::Inicio) && !self.secciones.is_empty() {
            // Una sombra detrás del texto de la derecha.
            let x = medio.x + medio.w - ancho_texto(medio.w);
            let (nada, negro) = (Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.0, 0.0, 0.0, 0.50));
            self.degrade(r(x - 150.0, v.y, 150.0, v.h), nada, negro);
            self.ui.rect(r(x, v.y, v.x + v.w - x, v.h), negro);
        }
        let mut pedido = self.arriba(v, m, res, cfg);
        match std::mem::take(&mut self.vista) {
            Vista::Inicio => self.inicio(medio),
            Vista::Leer { titulo, dias, todas } => self.leer(medio, titulo, dias, todas),
            Vista::Opciones => self.opciones(medio, cfg),
        }
        pedido = self.abajo(abajo, m, p, res, cfg, entrando).or(pedido);
        if self.ui.escape {
            self.vista = Vista::Inicio;
        }
        self.ui.terminar();
        pedido
    }

    /// Las novedades que trae el parche, apenas llegan.
    fn leer_adelanto(&mut self, p: &Progreso) {
        let Some(a) = p.adelanto.as_ref().filter(|_| !self.adelanto) else { return };
        self.adelanto = true;
        let nuevas = novedades::leer(&std::fs::read_to_string(a).unwrap_or_default());
        if nuevas.is_empty() {
            return;
        }
        self.sin_ver = cuales(&nuevas, &self.viejas);
        self.secciones = nuevas;
        self.elegida = 0;
        if matches!(self.vista, Vista::Leer { .. }) {
            self.vista = Vista::Inicio;
        }
    }

    fn pintura(&mut self, v: R) {
        let Some(t) = &self.fondo else { return };
        castillo(&self.ui, t, WHITE);
        let (parte, hora) = (cubrir((t.width(), t.height()), (v.w, v.h), (0.5, 0.42)), get_time() as f32);
        // Las antorchas tiemblan.
        let k = v.w / parte.w;
        for (i, (x, y)) in ANTORCHAS.into_iter().enumerate() {
            let fase = i as f32 * 2.3;
            let f = 0.5 + 0.22 * (hora * 7.0 + fase).sin() + 0.16 * (hora * 13.0 + fase * 1.7).sin() + 0.08 * (hora * 29.0).sin();
            let lado = (150.0 + 26.0 * f) * k;
            let (cx, cy) = (v.x + (x - parte.x) * k, v.y + (y - parte.y) * k);
            self.ui.imagen(&self.luz, r(cx - lado / 2.0, cy - lado / 2.0, lado, lado), Color::new(1.0, 0.52, 0.16, 0.16 + 0.20 * f));
        }
        // Nieve: cada copo sale siempre del mismo lugar y el viento lo corre.
        for i in 0..70 {
            let azar = |n: u32| ((i as u32 + 1).wrapping_mul(2_654_435_761).rotate_left(n * 7) % 10_007) as f32 / 10_007.0;
            let (vel, tam) = (14.0 + 26.0 * azar(1), 0.7 + 1.3 * azar(2));
            let y = (azar(3) * v.h + hora * vel) % v.h;
            let x = (azar(4) * v.w + hora * vel * 0.55 + 9.0 * (hora * 0.8 + azar(5) * 6.0).sin()) % v.w;
            draw_circle(self.ui.x(v.x + x), self.ui.y(v.y + y), self.ui.s(tam), Color::new(0.92, 0.95, 1.0, 0.18 + 0.30 * azar(6)));
        }
        let negro = |a: f32| Color::new(0.0, 0.0, 0.0, a);
        self.ui.rect_degradado(r(v.x, v.y, v.w, 90.0), negro(0.82), negro(0.0));
        self.ui.rect_degradado(r(v.x, v.y + v.h - 300.0, v.w, 200.0), negro(0.0), negro(0.72));
    }

    /// El logo, las solapas y los enlaces.
    fn arriba(&mut self, v: R, m: f32, res: Option<&Resultado>, cfg: &mut Config) -> Option<Pedido> {
        let mut x = v.x + m;
        if let Some(t) = &self.logo {
            let h = 36.0;
            let w = h * t.width() / t.height();
            self.ui.imagen(t, r(x, v.y + 13.0, w, h), WHITE);
            x += w + 30.0;
        }
        let listo = res.is_some();
        let (leyendo, opciones) = (matches!(self.vista, Vista::Leer { .. } | Vista::Inicio), matches!(self.vista, Vista::Opciones));
        let mut pedido = None;
        for (i, t) in ["Novedades", "Opciones", "Reparar"].into_iter().enumerate() {
            let w = self.ui.ancho_texto_ex(t, 13.5, true);
            let a = r(x - 8.0, v.y + 16.0, w + 16.0, 30.0);
            let elegida = [leyendo, opciones, false][i];
            let puede = i != 2 || listo;
            let encima = a.contiene(self.ui.mouse) && puede;
            let c = if elegida { ORO } else if encima { WHITE } else if puede { ui::M_TEXTO } else { ui::M_APAGADO };
            self.ui.texto_contorno(t, x, v.y + 24.0, 13.5, c, true);
            if elegida || encima {
                self.ui.rect(r(x, v.y + 44.0, w, 2.0), if elegida { ORO } else { Color { a: 0.5, ..ORO } });
            }
            if i == 2 {
                self.ui.ayuda_si(a, "Revisa todos los archivos del juego y baja los que falten o estén dañados");
            }
            if puede && self.toco(a) {
                match i {
                    0 => self.vista = Vista::Inicio,
                    1 => self.vista = Vista::Opciones,
                    _ => pedido = Some(Pedido::Reparar),
                }
            }
            x += w + 26.0;
        }
        let mut derecha = v.x + v.w - m;
        let y = v.y + 24.0;
        for (t, url) in [("Foro", cfg.juego.foro.clone()), ("Manual", cfg.juego.manual.clone()), ("Sitio web", cfg.sitio().to_string())] {
            if crate::pantalla::url_valida(&url) {
                let (x, toco) = self.enlace(t, derecha, y, 12.5);
                derecha = x - 22.0;
                if toco {
                    let _ = crate::pantalla::abrir_url(&url);
                }
            }
        }
        if listo && self.enlace("Crear cuenta", derecha, y, 12.5).1 {
            pedido = Some(Pedido::CrearCuenta);
        }
        pedido
    }

    /// La novedad elegida, grande, y las tarjetas.
    fn inicio(&mut self, a: R) {
        let n = self.secciones.len().min(TARJETAS);
        if n == 0 {
            self.titulo("Bienvenido", a.x + a.w * 0.52, a.y + 20.0, 38.0, WHITE);
            for (i, l) in ["Argentum Online clásico, como lo recordás.", "En un momento vas a ver acá las novedades."].into_iter().enumerate() {
                self.ui.texto_contorno(l, a.x + a.w * 0.52, a.y + 72.0 + i as f32 * 20.0, 14.0, ui::M_TEXTO, false);
            }
            return;
        }
        let sep = 12.0;
        let alto = 142.0;
        let w = (a.w - sep * (TARJETAS as f32 - 1.0)) / TARJETAS as f32;
        let y = a.y + a.h - alto;
        let mut leer = None;
        for i in 0..n {
            if self.tarjeta(i, r(a.x + i as f32 * (w + sep), y, w, alto)) {
                (self.elegida, leer) = (i, Some(i));
            }
        }
        // Arriba, sobre la montaña oscura: el castillo queda a la vista.
        let ancho = ancho_texto(a.w);
        let x = a.x + a.w - ancho;
        let d = self.secciones[self.elegida.min(n - 1)].clone();
        let nueva = self.es_nueva(&d);
        let que = if nueva { "Lo nuevo de esta actualización" } else if self.elegida == 0 { "Último parche" } else { "Novedades" };
        let mut yy = a.y + 8.0;
        self.espaciado(&format!("{que} · {}", sin_anio(&d.fecha)), x, yy, 10.0, ORO);
        yy += 20.0;
        for l in self.partir(&titulo_de(&d), ancho, 34.0, 2) {
            self.titulo(&l, x, yy, 34.0, Color::new(1.0, 0.98, 0.93, 1.0));
            yy += 36.0;
        }
        yy += 8.0;
        let boton = 30.0;
        let entran = (((y - 14.0 - boton - 12.0 - yy) / 18.0).floor() as usize).clamp(1, 6);
        let texto = d.cambios.first().map(|c| c.texto.as_str()).unwrap_or_default();
        for l in partir(texto, entran, &|t| self.ui.ancho_texto(t, 13.0) <= ancho) {
            self.ui.texto_contorno(&l, x, yy, 13.0, ui::M_TEXTO, false);
            yy += 18.0;
        }
        let t = if d.cuantos() == 1 { "Ver todas las novedades".to_string() } else { format!("Ver los {}", n_cambios(d.cuantos())) };
        let wb = self.ui.ancho_texto_ex(&t, 12.0, true) + 34.0;
        if self.boton(r(x, yy + 10.0, wb, boton), &t) {
            leer = Some(self.elegida);
        }
        if let Some(i) = leer {
            let mut d = self.secciones[i].clone();
            let titulo = titulo_de(&d);
            // Ya está arriba del panel.
            d.titulo.clear();
            self.abrir(titulo, vec![d], false);
        }
    }

    fn es_nueva(&self, d: &Dia) -> bool {
        self.sin_ver.iter().any(|(f, t)| *f == d.fecha && *t == d.titulo)
    }

    fn abrir(&mut self, titulo: String, dias: Vec<Dia>, todas: bool) {
        self.lista = Lista::default();
        self.vista = Vista::Leer { titulo, dias, todas };
    }

    /// Una tarjeta. `true` si se tocó.
    fn tarjeta(&mut self, i: usize, a: R) -> bool {
        let d = self.secciones[i].clone();
        let encima = a.contiene(self.ui.mouse);
        let elegida = self.elegida == i;
        let a = if encima { r(a.x, a.y - 3.0, a.w, a.h) } else { a };
        self.panel(a);
        let foto = r(a.x + 1.0, a.y + 1.0, a.w - 2.0, 80.0);
        let luz = if encima || elegida { 1.0 } else { 0.78 };
        self.dibujo(&d.dibujo, foto, Color::new(luz, luz, luz, 1.0));
        self.ui.rect_degradado(r(foto.x, foto.y + 50.0, foto.w, 30.0), Color::new(0.0, 0.0, 0.0, 0.0), Color::new(0.025, 0.025, 0.03, 0.88));
        // La fecha, y si no la vio, que es nueva.
        let nueva = self.es_nueva(&d);
        let t = if nueva { "NUEVO".to_string() } else { fecha_corta(&d.fecha) };
        let w = self.ui.ancho_texto_ex(&t, 9.0, true) + 12.0;
        let b = r(foto.x + 7.0, foto.y + 7.0, w, 16.0);
        self.ui.rect(b, if nueva { Color::new(0.62, 0.12, 0.07, 0.95) } else { Color::new(0.03, 0.03, 0.03, 0.80) });
        self.ui.borde(b, FILO);
        self.ui.texto_caja(&t, b, Alin::Centro, 9.0, if nueva { WHITE } else { ORO }, true, Trazo::Sombra);
        for (k, l) in self.partir(&titulo_de(&d), a.w - 22.0, 17.0, 2).into_iter().enumerate() {
            self.titulo(&l, a.x + 11.0, foto.y + foto.h + 2.0 + k as f32 * 18.0, 17.0, if elegida { ORO } else { ui::M_TEXTO });
        }
        self.ui.texto(&n_cambios(d.cuantos()), a.x + 11.0, a.y + a.h - 18.0, 10.5, Color::new(0.68, 0.65, 0.58, 1.0));
        if encima || elegida {
            self.ui.borde(a, if elegida { ORO } else { Color { a: 0.8, ..ORO } });
        }
        self.toco(a)
    }

    /// La lista de cambios.
    fn leer(&mut self, a: R, titulo: String, dias: Vec<Dia>, todas: bool) {
        let w = a.w.min(760.0);
        let h = alto_de_lectura(self.lista.alto(), a.h);
        let a = r(a.x + (a.w - w) / 2.0, a.y, w, h);
        self.panel(a);
        let t = self.partir(&titulo, a.w - 300.0, 24.0, 1).join("");
        self.titulo(&t, a.x + 18.0, a.y + 12.0, 24.0, ORO);
        let volver = self.boton(r(a.x + a.w - 88.0, a.y + 11.0, 74.0, 25.0), "Volver");
        let otras = !todas && self.boton(r(a.x + a.w - 256.0, a.y + 11.0, 160.0, 25.0), "Todas las novedades");
        self.ui.rect(r(a.x + 14.0, a.y + 45.0, a.w - 28.0, 1.0), FILO);
        self.lista.dibujar(&mut self.ui, &dias, r(a.x + 10.0, a.y + 50.0, a.w - 18.0, a.h - 60.0), &|_| None);
        if otras {
            self.abrir("Todas las novedades".into(), self.secciones.clone(), true);
        } else if !volver {
            self.vista = Vista::Leer { titulo, dias, todas };
        }
    }

    fn opciones(&mut self, a: R, cfg: &mut Config) {
        let c = r(a.x + (a.w - 470.0) / 2.0, a.y + 14.0, 470.0, 222.0);
        self.panel(c);
        self.titulo("Opciones", c.x + 20.0, c.y + 14.0, 26.0, ORO);
        let (x, mut y) = (c.x + 22.0, c.y + 60.0);
        let mut cambio = false;
        for (t, v) in [
            ("Buscar actualizaciones al abrir el juego", &mut cfg.juego.actualizar_al_iniciar),
            ("Con el juego al día, entrar sin tocar Jugar", &mut cfg.juego.entrar_directo),
            ("Música", &mut cfg.sonido.musica),
            ("Efectos de sonido", &mut cfg.sonido.efectos),
        ] {
            cambio |= self.casilla(x, y, t, v);
            y += 26.0;
        }
        self.ui.texto("La pantalla, las teclas, el mouse y el volumen están adentro, en Opciones.", x, y + 8.0, 11.5, Color::new(0.68, 0.65, 0.58, 1.0));
        let volver = self.boton(r(c.x + c.w - 88.0, c.y + 15.0, 74.0, 25.0), "Volver");
        if cambio {
            self.guardar(cfg);
        }
        if !volver {
            self.vista = Vista::Opciones;
        }
    }

    /// Qué se está haciendo, la barra y el botón Jugar.
    fn abajo(&mut self, a: R, m: f32, p: &Progreso, res: Option<&Resultado>, cfg: &mut Config, entrando: bool) -> Option<Pedido> {
        self.ui.rect(a, Color::new(0.025, 0.022, 0.02, 0.94));
        self.ui.rect(r(a.x, a.y, a.w, 1.0), FILO);
        let ritmo = if p.fase == Fase::Descargando && res.is_none() { self.ritmo.medir(get_time(), p.bytes_hechos) } else { None };
        let (titulo, detalle, f) = estado(p, res, ritmo);
        let b = r(a.x + a.w - m - 204.0, a.y + 14.0, 204.0, 52.0);
        let (x, w) = (a.x + m, b.x - a.x - m - 30.0);
        self.ui.texto_ex(&titulo, x, a.y + 14.0, 14.5, ui::M_TEXTO, true);
        if let Some(f) = f.filter(|_| res.is_none()) {
            let t = format!("{:.0} %", (f * 100.0).floor());
            self.ui.texto_ex(&t, x + w - self.ui.ancho_texto_ex(&t, 14.5, true), a.y + 14.0, 14.5, ORO, true);
        }
        self.barra(r(x, a.y + 38.0, w, 12.0), f);
        let mal = matches!(res, Some(Resultado::SinServidor(_) | Resultado::Fallo(_)));
        let mut pedido = None;
        let mut entra = w;
        let otra = if mal { Some("Reintentar") } else { matches!(res, Some(Resultado::SinActualizaciones)).then_some("Buscar actualizaciones") };
        if let Some(t) = otra.filter(|_| !entrando) {
            let (desde, toco) = self.enlace(t, x + w, a.y + 57.0, 12.0);
            entra = desde - x - 14.0;
            if toco {
                pedido = Some(Pedido::Reintentar);
            }
        }
        let d = self.ui.acortar(&detalle, entra, 12.0);
        self.ui.texto(&d, x, a.y + 57.0, 12.0, if mal { Color::new(1.0, 0.66, 0.50, 1.0) } else { Color::new(0.80, 0.77, 0.70, 1.0) });
        if d != detalle {
            self.ui.ayuda_si(r(x, a.y + 54.0, entra, 18.0), &detalle);
        }
        let ver = self.ui.acortar(&self.version, w, 10.5);
        self.ui.texto(&ver, x, a.y + 77.0, 10.5, ui::M_APAGADO);

        let t = match res {
            _ if entrando => "Entrando",
            Some(_) => "Jugar",
            None if p.fase == Fase::Buscando => "Buscando",
            None => "Actualizando",
        };
        if self.boton_jugar(b, t, res.is_some() && !entrando) || (res.is_some() && !entrando && self.ui.enter) {
            pedido = Some(Pedido::Jugar);
        }
        let t = "Entrar solo si está al día";
        let wt = 20.0 + self.ui.ancho_texto(t, 11.0);
        let xt = b.x + (b.w - wt) / 2.0;
        let zona = r(xt - 3.0, b.y + b.h + 5.0, wt + 6.0, 20.0);
        self.tilde(r(xt, b.y + b.h + 9.0, 12.0, 12.0), cfg.juego.entrar_directo);
        self.ui.texto(t, xt + 18.0, b.y + b.h + 9.0, 11.0, if zona.contiene(self.ui.mouse) { WHITE } else { Color::new(0.80, 0.77, 0.70, 1.0) });
        if self.toco(zona) {
            cfg.juego.entrar_directo = !cfg.juego.entrar_directo;
            self.guardar(cfg);
        }
        pedido
    }

    /// La barra tallada. Sin saber cuánto falta, un tramo que va y viene.
    fn barra(&self, a: R, f: Option<f32>) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.8));
        let hora = get_time() as f32;
        let (x, w) = match f {
            Some(f) => (0.0, a.w * f.clamp(0.0, 1.0)),
            None => {
                let largo = a.w * 0.24;
                ((a.w - largo) * (0.5 - 0.5 * (hora * 1.7).cos()), largo)
            }
        };
        let lleno = r(a.x + x, a.y, w, a.h);
        self.ui.rect_degradado(lleno, Color::new(0.93, 0.74, 0.32, 1.0), Color::new(0.52, 0.33, 0.08, 1.0));
        self.ui.rect(r(lleno.x, lleno.y, lleno.w, a.h * 0.30), Color::new(1.0, 1.0, 1.0, 0.16));
        // Un reflejo que la recorre mientras trabaja.
        if f.is_some_and(|f| f < 1.0) && w > 8.0 {
            let largo = 70.0;
            let c = lleno.x - largo + (hora * 0.45).fract() * (w + largo);
            let (ini, fin) = (c.max(lleno.x), (c + largo).min(lleno.x + w));
            let medio = (c + largo / 2.0).clamp(ini.min(fin), fin.max(ini));
            let (nada, luz) = (Color::new(1.0, 0.95, 0.75, 0.0), Color::new(1.0, 0.95, 0.75, 0.45));
            if fin > ini {
                self.degrade(r(ini, a.y, medio - ini, a.h), nada, luz);
                self.degrade(r(medio, a.y, fin - medio, a.h), luz, nada);
            }
        }
        self.ui.bisel(a, false);
    }

    /// El botón grande. Mientras no se puede entrar va apagado, con una rueda que gira.
    fn boton_jugar(&mut self, a: R, t: &str, puede: bool) -> bool {
        let encima = puede && a.contiene(self.ui.mouse);
        let abajo = encima && self.ui.boton_abajo;
        let (c1, c2) = match (puede, abajo, encima) {
            (false, ..) => (Color::new(0.17, 0.14, 0.10, 1.0), Color::new(0.08, 0.07, 0.05, 1.0)),
            (_, true, _) => (Color::new(0.42, 0.24, 0.06, 1.0), Color::new(0.68, 0.42, 0.13, 1.0)),
            (_, _, true) => (Color::new(0.96, 0.68, 0.26, 1.0), Color::new(0.58, 0.32, 0.08, 1.0)),
            _ => (Color::new(0.82, 0.54, 0.18, 1.0), Color::new(0.46, 0.25, 0.06, 1.0)),
        };
        if puede {
            let late = 0.10 + 0.06 * (get_time() as f32 * 2.2).sin() + if encima { 0.12 } else { 0.0 };
            self.ui.imagen(&self.luz, r(a.x - 46.0, a.y - 34.0, a.w + 92.0, a.h + 68.0), Color::new(1.0, 0.66, 0.24, late));
        }
        self.ui.rect(r(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0), Color::new(0.02, 0.015, 0.01, 1.0));
        self.ui.rect_degradado(a, c1, c2);
        self.ui.bisel(a, !abajo);
        let filo = if puede { Color::new(1.0, 0.86, 0.52, 0.55) } else { Color::new(0.55, 0.48, 0.36, 0.30) };
        self.ui.borde(r(a.x + 4.0, a.y + 4.0, a.w - 8.0, a.h - 8.0), filo);
        for (x, y) in [(a.x + 4.0, a.y + 4.0), (a.x + a.w - 9.0, a.y + 4.0), (a.x + 4.0, a.y + a.h - 9.0), (a.x + a.w - 9.0, a.y + a.h - 9.0)] {
            self.ui.rect(r(x, y, 5.0, 5.0), filo);
        }
        let tam = if puede { 32.0 } else { 22.0 };
        let rueda = if puede { 0.0 } else { 26.0 };
        let w = self.ancho(t, tam) + rueda;
        let (x, d) = (a.x + (a.w - w) / 2.0, if abajo { 1.0 } else { 0.0 });
        if !puede {
            let (cx, cy) = (x + 9.0, a.y + a.h / 2.0);
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::FRAC_PI_4;
                let luz = ((i as f32 / 8.0 - get_time() as f32 * 1.1).rem_euclid(1.0)).powf(1.6);
                draw_circle(self.ui.x(cx + ang.cos() * 7.0), self.ui.y(cy + ang.sin() * 7.0), self.ui.s(1.7), Color::new(0.95, 0.80, 0.50, 0.18 + 0.75 * luz));
            }
        }
        let c = if puede { Color::new(1.0, 0.98, 0.90, 1.0) } else { Color::new(0.78, 0.70, 0.55, 1.0) };
        self.titulo(t, x + rueda, a.y + (a.h - tam) / 2.0 + d + tam * 0.02, tam, c);
        puede && self.toco(a)
    }
}

/// Parte `s` por palabras en hasta `max` renglones que `entra`n; si no alcanza, el último termina en puntos.
fn partir(s: &str, max: usize, entra: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut v: Vec<String> = Vec::new();
    let mut linea = String::new();
    for p in s.split_whitespace() {
        let con = if linea.is_empty() { p.to_string() } else { format!("{linea} {p}") };
        if linea.is_empty() || entra(&con) {
            linea = con;
            continue;
        }
        if v.len() + 1 == max {
            // No entra más: se saca lo que haga falta para los puntos.
            while !entra(&format!("{linea}...")) {
                match linea.rsplit_once(' ') {
                    Some((a, _)) => linea = a.to_string(),
                    None => break,
                }
            }
            v.push(format!("{}...", linea.trim_end_matches([',', '.', ':', ';'])));
            return v;
        }
        v.push(std::mem::replace(&mut linea, p.to_string()));
    }
    if !linea.is_empty() {
        v.push(linea);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dice_que_hace_sin_nombres_de_archivo() {
        let mut p = Progreso { fase: Fase::Buscando, ..Default::default() };
        assert_eq!(estado(&p, None, None).2, None, "no se sabe cuánto falta");
        p = Progreso { fase: Fase::Comparando, archivo: "Recursos/WAV/305.wav".into(), archivos_hechos: 4169, archivos_total: 5393, ..Default::default() };
        let (t, d, f) = estado(&p, None, None);
        assert_eq!((t.as_str(), d.as_str()), ("Revisando los archivos del juego", "4.169 de 5.393 archivos"));
        assert!((f.unwrap() - 0.773).abs() < 0.001);
        p = Progreso { fase: Fase::Descargando, bytes_hechos: 12 << 20, bytes_total: 88 << 20, archivos_total: 9, ..Default::default() };
        assert_eq!(estado(&p, None, None).1, "12,0 MB de 88,0 MB");
        assert_eq!(estado(&p, None, Some(2_097_152.0)).1, "12,0 MB de 88,0 MB  ·  2,0 MB por segundo  ·  faltan 38 segundos");
        assert!(estado(&p, None, Some(1e9)).1.ends_with("falta 1 segundo"));
        let (t, d, _) = estado(&p, Some(&Resultado::Fallo("error de disco: lleno.".into())), None);
        assert_eq!((t.as_str(), d.as_str()), ("No se pudo actualizar", "Error de disco: lleno. Podés entrar igual."));
        assert_eq!(estado(&p, Some(&Resultado::AlDia { version: 3 }), None).0, "El juego está al día");
    }

    #[test]
    fn el_ritmo_sale_de_los_ultimos_segundos() {
        let mut v = Ritmo::default();
        assert_eq!(v.medir(0.0, 0), None);
        for i in 1..=100 {
            v.medir(i as f64 / 10.0, i * 100);
        }
        assert!((v.medir(10.1, 10_100).unwrap() - 1000.0).abs() < 1.0);
        // Se frena: a los pocos segundos ya no cuenta lo de antes. Y al empezar otra tanda, de nuevo.
        assert_eq!(v.medir(20.0, 10_100), None);
        assert_eq!(v.medir(20.1, 5), None);
        assert_eq!((falta(0.2), falta(89.0), falta(100.0), falta(600.0)), ("1 segundo".into(), "89 segundos".into(), "2 minutos".into(), "10 minutos".into()));
    }

    /// Minimizar con la lista abierta cerraba el juego: no quedaba alto para el panel.
    #[test]
    fn la_lista_no_se_cae_sin_lugar() {
        assert_eq!(alto_de_lectura(400.0, -174.0), -174.0);
        assert_eq!(alto_de_lectura(20.0, 500.0), 150.0);
        assert_eq!(alto_de_lectura(900.0, 500.0), 500.0);
        assert_eq!(alto_de_lectura(0.0, 500.0), 500.0);
    }

    #[test]
    fn el_fondo_tapa_cualquier_ventana() {
        for a in [(1600.0, 900.0), (800.0, 600.0), (600.0, 1200.0), (3440.0, 1440.0)] {
            let f = cubrir(FONDO, a, (0.5, 0.42));
            assert!(f.x >= -0.01 && f.y >= -0.01 && f.x + f.w <= FONDO.0 + 0.01 && f.y + f.h <= FONDO.1 + 0.01, "{a:?}");
            assert!((f.w / f.h - a.0 / a.1).abs() < 0.001, "sin deformar: {a:?}");
        }
    }

    #[test]
    fn los_textos_largos_terminan_en_puntos() {
        let entra = |t: &str| t.chars().count() <= 12;
        assert_eq!(partir("uno dos tres", 2, &entra), ["uno dos tres"]);
        assert_eq!(partir("uno dos tres cuatro, cinco seis", 2, &entra), ["uno dos tres", "cuatro..."]);
        assert_eq!(partir("supercalifragilístico", 2, &entra), ["supercalifragilístico"]);
        assert!(partir("", 2, &entra).is_empty());
        assert_eq!(sin_anio("30 de diciembre de 2026"), "30 de diciembre");
        assert_eq!(sin_anio("30 de diciembre"), "30 de diciembre");
        assert_eq!(fecha_corta("30 de diciembre de 2026"), "30 DIC");
    }
}
