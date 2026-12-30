//! Interfaz inmediata sobre un lienzo virtual de 800×600 (el tamaño del cliente VB6) que se
//! agranda a la ventana manteniendo la proporción. Los textos se dibujan al tamaño real de la
//! pantalla para que se vean nítidos.

use macroquad::prelude::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

pub const ANCHO: f32 = 800.0;
pub const ALTO: f32 = 600.0;

pub const C_FONDO: Color = Color::new(0.07, 0.06, 0.05, 0.94);
pub const C_FONDO2: Color = Color::new(0.13, 0.11, 0.09, 0.96);
pub const C_BORDE: Color = Color::new(0.62, 0.50, 0.28, 1.0);
pub const C_BORDE_OSCURO: Color = Color::new(0.30, 0.24, 0.14, 1.0);
pub const C_TEXTO: Color = Color::new(0.92, 0.88, 0.78, 1.0);
pub const C_TITULO: Color = Color::new(0.98, 0.82, 0.45, 1.0);
pub const C_GRIS: Color = Color::new(0.6, 0.6, 0.6, 1.0);
pub const C_ROJO: Color = Color::new(0.90, 0.32, 0.26, 1.0);
pub const C_SELEC: Color = Color::new(0.55, 0.40, 0.15, 0.55);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}

impl R {
    pub fn contiene(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y < self.y + self.h
    }
}

/// Opciones de un campo de texto.
#[derive(Clone, Copy, Default)]
pub struct OpcCampo {
    pub clave: bool,
    pub max: usize,
    pub solo_numeros: bool,
}

pub struct Ui {
    pub escala: f32,
    pub ox: f32,
    pub oy: f32,
    /// Posición del mouse en el lienzo virtual.
    pub mouse: Vec2,
    pub click: bool,
    pub click_der: bool,
    /// Clic de la ruedita.
    pub click_medio: bool,
    pub soltado: bool,
    pub doble_click: bool,
    pub rueda: f32,
    pub boton_abajo: bool,
    /// Algo de la interfaz ya usó el click de este cuadro.
    pub click_usado: bool,
    pub foco: Option<u64>,
    campos_previos: Vec<u64>,
    campos: Vec<u64>,
    chars: Vec<char>,
    ultimo_click: (f64, Vec2),
    borrar_desde: f64,
    borrar_ultimo: f64,
    pub tab: bool,
    pub enter: bool,
    pub escape: bool,
    pub fuente: Font,
    pub negrita: Font,
    /// Texto de ayuda (tooltip) a dibujar al final del cuadro.
    pub ayuda: Option<String>,
    /// El desplegable abierto y lo que se eligió en el cuadro anterior (C-276).
    pub(crate) desplegado: Option<crate::desplegable::Desplegado>,
    pub(crate) desplegado_elegido: Option<(u64, usize)>,
    /// Ids de botones apretados (para dibujar el estado presionado).
    pub apretado: Option<u64>,
    /// Cuadros seguidos en que el campo con foco no se dibujó (se suelta el foco a los 2).
    foco_huerfano: u8,
    /// Campos de texto como los del cliente viejo (fondo negro, borde gris, letras blancas).
    pub clasico: bool,
    /// Controles con el aspecto de Windows clásico (los formularios VB6 sin imagen de fondo:
    /// gris, barra de título azul, listas y campos blancos, letra negra).
    pub windows: bool,
    /// Colores (fondo, texto) del próximo [`Ui::campo`], para los `TextBox` del viejo con
    /// `BackColor` propio (gris en comercio y bóveda). Se consume en ese campo.
    pub campo_colores: Option<(Color, Color)>,
    /// Liberation Sans (normal y negrita): mismo ancho que Arial, muy parecida en tamaño a la
    /// Tahoma del cliente viejo. Se usa en la interfaz clásica ([`Ui::tipografia_clasica`]).
    pub fuente_c: Font,
    pub negrita_c: Font,
    /// DejaVu Serif Bold: títulos de las ventanas con el estilo medieval.
    pub serif: Font,
    /// Textos con las fuentes de la interfaz clásica (Liberation) en vez de DejaVu.
    pub tipografia_clasica: bool,
    /// Clásica mejorada: textos con sombra, barras con degradé, imágenes reescaladas con buena
    /// calidad y el mundo con "sharp bilinear" (ver `[video] clasica_mejorada`).
    pub mejorado: bool,
    /// La ayuda emergente puede salirse del lienzo de 800×600 (el lanzador ocupa toda la ventana).
    pub toda_la_ventana: bool,
    /// Controles con el estilo medieval de la clásica mejorada (el de `launcher.jpg`: fondo del
    /// castillo oscurecido, marcos plateados, letras claras, tildes rojas).
    pub medieval: bool,
    /// Fondo de las ventanas medievales (el castillo de `Main.jpg`).
    pub fondo_ventana: Option<Texture2D>,
    /// Botones con el estilo del panel oscuro ([`Ui::boton_oscuro`], C-195): las pantallas de
    /// cuenta y los diálogos.
    pub oscuro: bool,
    /// Tablas de madera del panel oscuro (`assets/clasica/panel-madera.jpg`).
    pub madera: Option<Texture2D>,
    /// D-418: medidas de textos, textos acortados y partidos en líneas ya calculados, y las
    /// letras ya rasterizadas por tamaño (ver [`CacheTexto`]).
    cache_texto: RefCell<CacheTexto>,
}

/// D-418: el "hasher" de los mapas de [`CacheTexto`]: las claves ya son un hash de 64 bits.
#[derive(Default)]
struct HashClave(u64);

impl Hasher for HashClave {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, b: &[u8]) {
        for x in b {
            self.0 = (self.0 ^ *x as u64).wrapping_mul(0x100000001b3);
        }
    }
    fn write_u64(&mut self, v: u64) {
        self.0 = v;
    }
}

type MapaClave<V> = HashMap<u64, V, BuildHasherDefault<HashClave>>;

/// Entradas de cada mapa de [`CacheTexto`] antes de vaciarlo (textos que ya no se ven).
const MAX_CACHE_TEXTO: usize = 4096;

/// D-418: lo que se recuerda de los textos para no rehacerlo en cada cuadro. Medir un texto con
/// macroquad busca cada letra en dos tablas (con SipHash); las listas de comercio y bóveda lo
/// hacían varias veces por renglón y por cuadro (`acortar` medía el texto una vez por letra).
/// Además, la primera vez que se dibuja una letra nueva a un tamaño nuevo macroquad la
/// rasteriza y vuelve a subir *toda* la textura de letras a la placa de video: al abrir
/// Opciones eso pasaba decenas de veces en un cuadro (el tirón al abrir las ventanas). Ahora,
/// la primera vez que se usa una letra a un tamaño se rasterizan juntas todas las letras
/// comunes ([`LETRAS_COMUNES`]) y hay una sola subida.
#[derive(Default)]
struct CacheTexto {
    medidas: MapaClave<TextDimensions>,
    acortados: MapaClave<String>,
    envueltos: MapaClave<Vec<String>>,
    /// Por letra (índice de [`Ui::fuente_por_id`]), los tamaños en píxeles (bit por tamaño,
    /// hasta 255) con las letras comunes ya rasterizadas.
    preparadas: [[u64; 4]; FUENTES],
    /// Próximo tamaño a precalentar en [`Ui::precalentar_letras`].
    precalentar: usize,
    /// Escala con la que se armó la lista de tamaños a precalentar.
    escala_precalentada: f32,
    pendientes: Vec<(u8, u16)>,
    /// Veces que se rasterizaron las letras comunes de un tamaño (para la prueba de
    /// rendimiento, `bench.rs`).
    preparaciones: u64,
}

/// Cantidad de letras distintas de la interfaz ([`Ui::fuente_por_id`]).
const FUENTES: usize = 5;
/// Índice de la serif de los títulos en [`Ui::fuente_por_id`].
const SERIF: u8 = 4;

/// D-418: letras que se rasterizan juntas la primera vez que se usa un tamaño: ASCII y lo que
/// lleva el castellano.
const LETRAS_COMUNES: &str = " !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~áéíóúÁÉÍÓÚñÑüÜ¿¡°ºª·…–—«»";

/// D-418: tamaños de letra (en píxeles del lienzo 800×600) que más usa la interfaz: se
/// rasterizan de a uno por cuadro al empezar ([`Ui::precalentar_letras`]).
const TAMANOS_COMUNES: [f32; 14] = [
    8.0, 9.0, 10.0, 10.5, 11.0, 11.5, 12.0, 12.5, 13.0, 14.0, 15.0, 16.0, 18.0, 20.0,
];

/// Hash FNV-1a de 64 bits de `s` con los parámetros `p` delante.
fn clave_texto(p: &[u64], s: &str) -> u64 {
    let mut h = HashClave(0xcbf29ce484222325);
    for v in p {
        h.write(&v.to_le_bytes());
    }
    h.write(s.as_bytes());
    h.0
}

fn guardar<V>(m: &mut MapaClave<V>, k: u64, v: V) {
    if m.len() >= MAX_CACHE_TEXTO {
        m.clear();
    }
    m.insert(k, v);
}

/// Alineación horizontal de un texto dentro de una caja (`Alignment` de los `Label` de VB).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Alin {
    Izq,
    Centro,
    Der,
}

/// Cómo se dibuja un texto en una caja del HUD.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Trazo {
    /// Sin nada (como los `Label` del viejo).
    Plano,
    /// Sombra de 1 píxel abajo a la derecha.
    Sombra,
    /// Contorno oscuro (textos sobre barras de colores).
    Contorno,
}

/// Colores del estilo medieval (los de `launcher.jpg` y los marcos de `Main.jpg`).
pub const M_TEXTO: Color = Color::new(0.93, 0.91, 0.86, 1.0);
pub const M_TITULO: Color = Color::new(0.95, 0.80, 0.48, 1.0);
pub const M_APAGADO: Color = Color::new(0.55, 0.54, 0.52, 1.0);
pub const M_PLATA: Color = Color::new(0.80, 0.80, 0.82, 1.0);
pub const M_PLATA_OSC: Color = Color::new(0.33, 0.33, 0.36, 1.0);
pub const M_SELEC: Color = Color::new(0.52, 0.09, 0.07, 0.95);
pub const M_ROJO: Color = Color::new(0.86, 0.10, 0.08, 1.0);

/// Colores de los controles de Windows clásico.
pub const W_GRIS: Color = Color::new(212.0 / 255.0, 208.0 / 255.0, 200.0 / 255.0, 1.0);
pub const W_SOMBRA: Color = Color::new(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0);
pub const W_OSCURO: Color = Color::new(64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0);
pub const W_AZUL: Color = Color::new(10.0 / 255.0, 36.0 / 255.0, 106.0 / 255.0, 1.0);
pub const W_SELEC: Color = Color::new(0.0, 0.0, 128.0 / 255.0, 1.0);

/// Entrada de un cuadro guardada mientras un aviso la tapa (ver [`Ui::tomar_entrada`]).
#[derive(Default)]
pub struct Entrada {
    click: bool,
    click_der: bool,
    click_medio: bool,
    doble_click: bool,
    rueda: f32,
    tab: bool,
    enter: bool,
    escape: bool,
    chars: Vec<char>,
}

/// Hash simple para ids de widgets.
pub fn id(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

impl Ui {
    pub fn new(fuente: Font, negrita: Font) -> Ui {
        let cargar = |b: &[u8]| {
            let mut f = load_ttf_font_from_bytes(b).expect("fuente incluida");
            // Cada letra se dibuja 1:1 con su rasterizado: sin filtro queda nítida aunque caiga
            // en media posición.
            f.set_filter(FilterMode::Nearest);
            f
        };
        let fuente_c = cargar(include_bytes!("../assets/LiberationSans-Regular.ttf"));
        let negrita_c = cargar(include_bytes!("../assets/LiberationSans-Bold.ttf"));
        let serif = cargar(include_bytes!("../assets/DejaVuSerif-Bold.ttf"));
        Ui {
            escala: 1.0,
            ox: 0.0,
            oy: 0.0,
            mouse: Vec2::ZERO,
            click: false,
            click_der: false,
            click_medio: false,
            soltado: false,
            doble_click: false,
            rueda: 0.0,
            boton_abajo: false,
            click_usado: false,
            foco: None,
            campos_previos: Vec::new(),
            campos: Vec::new(),
            chars: Vec::new(),
            ultimo_click: (0.0, Vec2::ZERO),
            borrar_desde: 0.0,
            borrar_ultimo: 0.0,
            tab: false,
            enter: false,
            escape: false,
            fuente,
            negrita,
            ayuda: None,
            desplegado: None,
            desplegado_elegido: None,
            apretado: None,
            foco_huerfano: 0,
            clasico: false,
            windows: false,
            campo_colores: None,
            fuente_c,
            negrita_c,
            serif,
            tipografia_clasica: false,
            mejorado: false,
            toda_la_ventana: false,
            medieval: false,
            fondo_ventana: None,
            oscuro: false,
            madera: None,
            cache_texto: RefCell::new(CacheTexto::default()),
        }
    }

    /// D-418: índice de la letra de los textos ([`Ui::fuente_por_id`]).
    fn fuente_id(&self, negrita: bool) -> u8 {
        match (self.tipografia_clasica, negrita) {
            (false, false) => 0,
            (false, true) => 1,
            (true, false) => 2,
            (true, true) => 3,
        }
    }

    fn fuente_por_id(&self, id: u8) -> &Font {
        match id {
            0 => &self.fuente,
            1 => &self.negrita,
            2 => &self.fuente_c,
            3 => &self.negrita_c,
            _ => &self.serif,
        }
    }

    /// Tamaño en píxeles de la letra de `tam` (píxeles del lienzo).
    fn tam_px(&self, tam: f32) -> u16 {
        (tam * self.escala).round().clamp(4.0, 200.0) as u16
    }

    /// D-418: la primera vez que se usa la letra `id` al tamaño `fs`, rasteriza todas las letras
    /// comunes juntas (una sola subida de la textura de letras en vez de una por texto).
    fn preparar_letras(&self, id: u8, fs: u16) {
        let (i, bit) = ((fs / 64) as usize, 1u64 << (fs % 64));
        {
            let mut c = self.cache_texto.borrow_mut();
            let Some(fila) = c.preparadas.get_mut(id as usize) else {
                return;
            };
            if fila[i.min(3)] & bit != 0 {
                return;
            }
            fila[i.min(3)] |= bit;
            c.preparaciones += 1;
        }
        static LETRAS: std::sync::OnceLock<Vec<char>> = std::sync::OnceLock::new();
        let letras = LETRAS.get_or_init(|| LETRAS_COMUNES.chars().collect());
        self.fuente_por_id(id).populate_font_cache(letras, fs);
    }

    /// D-418: rasteriza un tamaño de letra común por cuadro (los de [`TAMANOS_COMUNES`] con las
    /// letras de la interfaz actual), para que abrir una ventana por primera vez no tenga que
    /// hacerlo. Se rehace si cambia la escala (otro tamaño de ventana).
    pub fn precalentar_letras(&self) {
        let siguiente = {
            let mut c = self.cache_texto.borrow_mut();
            if (c.escala_precalentada - self.escala).abs() > 1e-4 {
                c.escala_precalentada = self.escala;
                c.precalentar = 0;
                let mut p = Vec::new();
                for id in [self.fuente_id(false), self.fuente_id(true), SERIF] {
                    for t in TAMANOS_COMUNES {
                        let fs = self.tam_px(t);
                        if !p.contains(&(id, fs)) {
                            p.push((id, fs));
                        }
                    }
                }
                c.pendientes = p;
            }
            let k = c.precalentar;
            c.precalentar += 1;
            c.pendientes.get(k).copied()
        };
        if let Some((id, fs)) = siguiente {
            self.preparar_letras(id, fs);
        }
    }

    /// Veces que se rasterizaron las letras comunes de un tamaño (prueba de rendimiento).
    pub fn preparaciones_letras(&self) -> u64 {
        self.cache_texto.borrow().preparaciones
    }

    /// D-418: `measure_text` recordado (la letra `id` a `fs` píxeles).
    fn medir(&self, s: &str, id: u8, fs: u16) -> TextDimensions {
        let k = clave_texto(&[id as u64, fs as u64], s);
        if let Some(d) = self.cache_texto.borrow().medidas.get(&k) {
            return *d;
        }
        self.preparar_letras(id, fs);
        let d = measure_text(s, Some(self.fuente_por_id(id)), fs, 1.0);
        guardar(&mut self.cache_texto.borrow_mut().medidas, k, d);
        d
    }

    /// Escala de la pantalla (píxeles físicos por píxel lógico; 1 salvo con DPI alto).
    pub fn dpi(&self) -> f32 {
        macroquad::miniquad::window::dpi_scale().max(0.5)
    }

    /// Redondea una coordenada lógica de la pantalla al píxel físico más cercano.
    pub fn px(&self, v: f32) -> f32 {
        let d = self.dpi();
        (v * d).round() / d
    }

    /// Rectángulo del lienzo en píxeles físicos enteros: (x, y, ancho, alto).
    pub fn rect_fisico(&self, a: R) -> (i32, i32, i32, i32) {
        let d = self.dpi();
        let x0 = (self.x(a.x) * d).round() as i32;
        let y0 = (self.y(a.y) * d).round() as i32;
        let x1 = (self.x(a.x + a.w) * d).round() as i32;
        let y1 = (self.y(a.y + a.h) * d).round() as i32;
        (x0, y0, (x1 - x0).max(1), (y1 - y0).max(1))
    }

    fn fuente_de(&self, negrita: bool) -> &Font {
        match (self.tipografia_clasica, negrita) {
            (true, true) => &self.negrita_c,
            (true, false) => &self.fuente_c,
            (false, true) => &self.negrita,
            (false, false) => &self.fuente,
        }
    }

    /// Al principio de cada cuadro: escala, mouse y teclado.
    pub fn comenzar(&mut self) {
        let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
        self.escala = (sw / ANCHO).min(sh / ALTO).max(0.1);
        self.ox = ((sw - ANCHO * self.escala) / 2.0).floor();
        self.oy = ((sh - ALTO * self.escala) / 2.0).floor();
        let (mx, my) = mouse_position();
        self.mouse = vec2((mx - self.ox) / self.escala, (my - self.oy) / self.escala);
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.click_der = is_mouse_button_pressed(MouseButton::Right);
        self.click_medio = is_mouse_button_pressed(MouseButton::Middle);
        self.soltado = is_mouse_button_released(MouseButton::Left);
        self.boton_abajo = is_mouse_button_down(MouseButton::Left);
        self.doble_click = false;
        if self.click {
            let t = get_time();
            if t - self.ultimo_click.0 < 0.35 && self.ultimo_click.1.distance(self.mouse) < 6.0 {
                self.doble_click = true;
                self.ultimo_click.0 = 0.0;
            } else {
                self.ultimo_click = (t, self.mouse);
            }
        }
        self.rueda = mouse_wheel().1;
        self.click_usado = false;
        self.chars.clear();
        // Con Control apretado (Ctrl+A, Ctrl+C...) la letra no se escribe en el campo. AltGr
        // llega como Control+Alt en Windows y escribe @, #, [...: ésos sí pasan.
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        while let Some(c) = get_char_pressed() {
            if !c.is_control() && !(ctrl && !alt) {
                self.chars.push(c);
            }
        }
        self.tab = is_key_pressed(KeyCode::Tab);
        self.enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        self.escape = is_key_pressed(KeyCode::Escape);
        if self.tab && !self.campos_previos.is_empty() {
            let i = self
                .foco
                .and_then(|f| self.campos_previos.iter().position(|&x| x == f))
                .map(|i| (i + 1) % self.campos_previos.len())
                .unwrap_or(0);
            self.foco = Some(self.campos_previos[i]);
        }
        self.campos_previos = std::mem::take(&mut self.campos);
        self.ayuda = None;
        if !self.boton_abajo && !self.click {
            self.apretado = None;
        }
        self.desplegado_tomar();
    }

    /// Al final del cuadro: dibuja el desplegable abierto y la ayuda emergente.
    pub fn terminar(&mut self) {
        self.desplegado_dibujar();
        match self.foco {
            Some(f) if !self.campos.contains(&f) => {
                self.foco_huerfano += 1;
                if self.foco_huerfano >= 2 {
                    self.foco = None;
                    self.foco_huerfano = 0;
                }
            }
            _ => self.foco_huerfano = 0,
        }
        if let Some(a) = self.ayuda.take() {
            // Varias líneas (separadas con '\n'): la primera en negrita si hay más de una.
            let lineas: Vec<&str> = a.lines().collect();
            let varias = lineas.len() > 1;
            let tam = 12.0;
            let alto_l = 15.0;
            let w = lineas
                .iter()
                .enumerate()
                .map(|(i, l)| self.ancho_texto_ex(l, tam, varias && i == 0))
                .fold(0.0, f32::max)
                + 12.0;
            let h = lineas.len() as f32 * alto_l + 6.0;
            let (mx, my) = if self.toda_la_ventana { (self.ox / self.escala, self.oy / self.escala) } else { (0.0, 0.0) };
            let x = (self.mouse.x + 14.0).min(ANCHO + mx - w - 2.0).max(2.0 - mx);
            let mut y = self.mouse.y + 18.0;
            if y + h > ALTO + my - 2.0 {
                y = (self.mouse.y - h - 6.0).max(2.0 - my);
            }
            let caja = r(x, y, w, h);
            let (m, win) = (self.medieval, self.windows);
            self.medieval = false;
            self.windows = false;
            self.rect(caja, Color::new(0.03, 0.03, 0.04, 0.93));
            if self.tipografia_clasica {
                self.bisel(caja, true);
            } else {
                self.borde(caja, C_BORDE_OSCURO);
            }
            for (i, l) in lineas.iter().enumerate() {
                let col = if varias && i == 0 { M_TITULO } else { C_TEXTO };
                self.texto_ex(
                    l,
                    x + 6.0,
                    y + 3.0 + i as f32 * alto_l,
                    tam,
                    col,
                    varias && i == 0,
                );
            }
            (self.medieval, self.windows) = (m, win);
        }
    }

    pub fn x(&self, v: f32) -> f32 {
        self.ox + v * self.escala
    }
    pub fn y(&self, v: f32) -> f32 {
        self.oy + v * self.escala
    }
    pub fn s(&self, v: f32) -> f32 {
        v * self.escala
    }

    /// Si `tapar`, saca el mouse y el teclado de este cuadro (lo que se dibuje hasta
    /// [`Ui::devolver_entrada`] no los ve): así un aviso encima no deja que el click o el Enter
    /// lleguen a la pantalla de abajo.
    pub fn tomar_entrada(&mut self, tapar: bool) -> Option<Entrada> {
        if !tapar {
            return None;
        }
        let e = Entrada {
            click: std::mem::take(&mut self.click),
            click_der: std::mem::take(&mut self.click_der),
            click_medio: std::mem::take(&mut self.click_medio),
            doble_click: std::mem::take(&mut self.doble_click),
            rueda: std::mem::take(&mut self.rueda),
            tab: std::mem::take(&mut self.tab),
            enter: std::mem::take(&mut self.enter),
            escape: std::mem::take(&mut self.escape),
            chars: std::mem::take(&mut self.chars),
        };
        Some(e)
    }

    pub fn devolver_entrada(&mut self, e: Option<Entrada>) {
        if let Some(e) = e {
            self.click = e.click;
            self.click_der = e.click_der;
            self.click_medio = e.click_medio;
            self.doble_click = e.doble_click;
            self.rueda = e.rueda;
            self.tab = e.tab;
            self.enter = e.enter;
            self.escape = e.escape;
            self.chars = e.chars;
            self.click_usado = false;
        }
    }

    /// Recorta lo que se dibuje después a la zona `a` (coordenadas 800×600); `None` lo quita.
    pub fn recortar(&self, a: Option<R>) {
        let clip = a.map(|a| self.rect_fisico(a));
        unsafe { get_internal_gl() }.quad_gl.scissor(clip);
    }

    /// Rectángulo `a` en coordenadas lógicas de la pantalla con los bordes en píxeles físicos
    /// enteros (así dos cajas vecinas no se pisan ni dejan rayas) y al menos 1 píxel de lado.
    fn ajustado(&self, a: R) -> (f32, f32, f32, f32) {
        let d = self.dpi();
        let x0 = (self.x(a.x) * d).round();
        let y0 = (self.y(a.y) * d).round();
        let mut x1 = (self.x(a.x + a.w) * d).round();
        let mut y1 = (self.y(a.y + a.h) * d).round();
        if a.w > 0.0 && x1 <= x0 {
            x1 = x0 + 1.0;
        }
        if a.h > 0.0 && y1 <= y0 {
            y1 = y0 + 1.0;
        }
        (x0 / d, y0 / d, (x1 - x0) / d, (y1 - y0) / d)
    }

    pub fn rect(&self, a: R, c: Color) {
        // Los formularios escritos para Windows pintan sus fondos con los grises y blancos del
        // sistema: con el estilo medieval pasan a cajas oscuras translúcidas.
        let c = if self.medieval {
            if c == W_GRIS {
                Color::new(0.08, 0.08, 0.10, 0.55)
            } else if c == WHITE {
                Color::new(0.0, 0.0, 0.0, 0.70)
            } else if c == W_SELEC || c == W_AZUL {
                M_SELEC
            } else {
                c
            }
        } else {
            c
        };
        let (x, y, w, h) = self.ajustado(a);
        draw_rectangle(x, y, w, h, c);
    }

    /// P-251: la casilla elegida. Va después del ícono y antes de la cantidad, para no taparla: una luz
    /// apenas dorada y un filete fino.
    pub fn elegida(&self, a: R) {
        self.rect(a, Color::new(1.0, 0.82, 0.45, 0.13));
        self.borde_de(a, Color::new(0.97, 0.80, 0.46, 0.80), 0.6);
    }

    pub fn borde(&self, a: R, c: Color) {
        self.borde_de(a, c, 1.0);
    }

    fn borde_de(&self, a: R, c: Color, grueso: f32) {
        let (x, y, w, h) = self.ajustado(a);
        let g = if self.mejorado {
            (self.s(grueso) * self.dpi()).round().max(1.0) / self.dpi()
        } else {
            self.s(grueso).max(1.0)
        };
        draw_rectangle(x, y, w, g, c);
        draw_rectangle(x, y + h - g, w, g, c);
        draw_rectangle(x, y + g, g, h - 2.0 * g, c);
        draw_rectangle(x + w - g, y + g, g, h - 2.0 * g, c);
    }

    pub fn imagen(&self, t: &Texture2D, a: R, c: Color) {
        let (x, y, w, h) = self.ajustado(a);
        draw_texture_ex(
            t,
            x,
            y,
            c,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
    }

    /// Dibuja la parte `fuente` (en píxeles de la textura) de `t` estirada en `a`.
    pub fn imagen_parte(&self, t: &Texture2D, fuente: R, a: R, c: Color) {
        let (x, y, w, h) = self.ajustado(a);
        let source = Some(Rect::new(fuente.x, fuente.y, fuente.w, fuente.h));
        draw_texture_ex(
            t,
            x,
            y,
            c,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                source,
                ..Default::default()
            },
        );
    }

    /// Dibuja la textura `t` (ya del tamaño en píxeles físicos de `a`, ver
    /// [`Ui::rect_fisico`]) 1:1, sin reescalar.
    pub fn imagen_fisica(&self, t: &Texture2D, a: R, c: Color) {
        let (x0, y0, w, h) = self.rect_fisico(a);
        let d = self.dpi();
        draw_texture_ex(
            t,
            x0 as f32 / d,
            y0 as f32 / d,
            c,
            DrawTextureParams {
                dest_size: Some(vec2(w as f32 / d, h as f32 / d)),
                ..Default::default()
            },
        );
    }

    fn params(&self, tam: f32, color: Color, negrita: bool) -> TextParams<'_> {
        let fs = self.tam_px(tam);
        self.preparar_letras(self.fuente_id(negrita), fs);
        TextParams {
            font: Some(self.fuente_de(negrita)),
            font_size: fs,
            font_scale: 1.0,
            color,
            ..Default::default()
        }
    }

    /// Texto con la esquina superior izquierda en (x, y). `tam` en píxeles del lienzo.
    pub fn texto(&self, s: &str, x: f32, y: f32, tam: f32, c: Color) {
        self.texto_ex(s, x, y, tam, c, false);
    }

    pub fn texto_ex(&self, s: &str, x: f32, y: f32, tam: f32, c: Color, negrita: bool) {
        if s.is_empty() {
            return;
        }
        let c = self.color_texto(c);
        if self.medieval {
            // Sobre el fondo texturado de las ventanas medievales, una sombra leve.
            let d = 1.0 / self.dpi();
            let p = self.params(tam, Color::new(0.0, 0.0, 0.0, c.a * 0.7), negrita);
            draw_text_ex(
                s,
                self.px(self.x(x)) + d,
                self.px(self.y(y + tam * 0.82)) + d,
                p,
            );
        }
        let p = self.params(tam, c, negrita);
        draw_text_ex(s, self.px(self.x(x)), self.px(self.y(y + tam * 0.82)), p);
    }

    /// Texto en la caja `a` (coordenadas 800×600) como un `Label` de VB: alineado a lo ancho
    /// según `alin` y centrado a lo alto (la altura de las mayúsculas y los números queda en el
    /// medio de la caja, al píxel). Si no entra a lo ancho se achica la letra hasta que entre,
    /// así ningún número se sale de su recuadro.
    #[allow(clippy::too_many_arguments)]
    pub fn texto_caja(
        &self,
        s: &str,
        a: R,
        alin: Alin,
        tam: f32,
        c: Color,
        negrita: bool,
        trazo: Trazo,
    ) {
        if s.is_empty() {
            return;
        }
        let c = self.color_texto(c);
        let mut fs = self.tam_px(tam);
        let ancho_max = (a.w - 1.0) * self.escala;
        let id = self.fuente_id(negrita);
        let f = self.fuente_de(negrita);
        let mut w = self.medir(s, id, fs).width;
        while w > ancho_max && fs > 5 {
            fs -= 1;
            w = self.medir(s, id, fs).width;
        }
        // Altura de las mayúsculas/números: la del "0" medido (sin descendentes).
        let cap = self.medir("0", id, fs).offset_y;
        let x = match alin {
            Alin::Izq => self.x(a.x),
            Alin::Centro => self.x(a.x + a.w / 2.0) - w / 2.0,
            Alin::Der => self.x(a.x + a.w) - w,
        };
        let base = self.y(a.y + a.h / 2.0) + cap / 2.0;
        let (x, base) = (self.px(x), self.px(base));
        let d = 1.0 / self.dpi();
        let p = |col: Color| TextParams {
            font: Some(f),
            font_size: fs,
            font_scale: 1.0,
            color: col,
            ..Default::default()
        };
        match trazo {
            Trazo::Plano => {}
            Trazo::Sombra => {
                draw_text_ex(s, x + d, base + d, p(Color::new(0.0, 0.0, 0.0, c.a * 0.85)));
            }
            Trazo::Contorno => {
                let o = Color::new(0.0, 0.0, 0.0, c.a * 0.8);
                for (dx, dy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d)] {
                    draw_text_ex(s, x + dx, base + dy, p(o));
                }
                draw_text_ex(s, x + d, base + d, p(Color::new(0.0, 0.0, 0.0, c.a * 0.5)));
            }
        }
        draw_text_ex(s, x, base, p(c));
    }

    /// Rectángulo con degradé vertical (arriba `c1`, abajo `c2`).
    pub fn rect_degradado(&self, a: R, c1: Color, c2: Color) {
        let (x0, y0) = (self.px(self.x(a.x)), self.px(self.y(a.y)));
        let (x1, y1) = (self.px(self.x(a.x + a.w)), self.px(self.y(a.y + a.h)));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh {
            vertices: vec![v(x0, y0, c1), v(x1, y0, c1), v(x1, y1, c2), v(x0, y1, c2)],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }

    /// Relleno de una barra del HUD (vida, maná...) en la caja `a` con la fracción `f`. Con
    /// [`Ui::mejorado`] lleva degradé, brillo arriba y borde limpio al píxel; si no, es el
    /// `Shape` plano del viejo.
    pub fn relleno_barra(&self, a: R, f: f32, c: Color) {
        let f = f.clamp(0.0, 1.0);
        if f <= 0.0 {
            return;
        }
        let lleno = r(a.x, a.y, a.w * f, a.h);
        if !self.mejorado {
            self.rect(lleno, c);
            return;
        }
        let mezclar = |c: Color, k: f32| {
            Color::new(
                (c.r * k).min(1.0),
                (c.g * k).min(1.0),
                (c.b * k).min(1.0),
                c.a,
            )
        };
        let claro = Color::new(
            c.r + (1.0 - c.r) * 0.35,
            c.g + (1.0 - c.g) * 0.35,
            c.b + (1.0 - c.b) * 0.35,
            1.0,
        );
        let medio = r(lleno.x, lleno.y, lleno.w, lleno.h * 0.45);
        self.rect_degradado(medio, claro, c);
        self.rect_degradado(
            r(lleno.x, medio.y + medio.h, lleno.w, lleno.h - medio.h),
            c,
            mezclar(c, 0.55),
        );
        // Brillo de 1 píxel arriba y borde derecho más oscuro (corte limpio).
        let d = 1.0 / self.dpi() / self.escala;
        self.rect(
            r(lleno.x, lleno.y, lleno.w, d),
            Color::new(1.0, 1.0, 1.0, 0.35),
        );
        if f < 1.0 {
            self.rect(
                r(lleno.x + lleno.w - d, lleno.y, d, lleno.h),
                mezclar(c, 0.5),
            );
        }
    }

    /// Con [`Ui::windows`], los colores de texto de la interfaz nueva (claros sobre fondo oscuro)
    /// pasan a los de Windows (negro sobre gris).
    fn color_texto(&self, c: Color) -> Color {
        if self.medieval {
            // Los formularios escritos para Windows (letra negra sobre gris) pasan a letra clara
            // sobre el fondo oscuro.
            return if c == C_TEXTO || c == BLACK {
                M_TEXTO
            } else if c == C_TITULO {
                M_TITULO
            } else if c == C_GRIS || c == W_SOMBRA {
                M_APAGADO
            } else {
                c
            };
        }
        if !self.windows {
            return c;
        }
        if c == C_TEXTO || c == C_TITULO {
            BLACK
        } else if c == C_GRIS {
            W_SOMBRA
        } else {
            c
        }
    }

    /// Borde 3D de Windows: `alto` = levantado (botones, ventanas), si no hundido (campos).
    pub fn borde3d(&self, a: R, alto: bool) {
        if self.medieval {
            self.bisel(a, alto);
            return;
        }
        let (c1, c2, c3, c4) = if alto {
            (W_GRIS, WHITE, W_OSCURO, W_SOMBRA)
        } else {
            (W_SOMBRA, W_OSCURO, WHITE, W_GRIS)
        };
        let lado = |x: f32, y: f32, w: f32, h: f32, c: Color| self.rect(r(x, y, w, h), c);
        lado(a.x, a.y, a.w, 1.0, c1);
        lado(a.x, a.y, 1.0, a.h, c1);
        lado(a.x + 1.0, a.y + 1.0, a.w - 2.0, 1.0, c2);
        lado(a.x + 1.0, a.y + 1.0, 1.0, a.h - 2.0, c2);
        lado(a.x, a.y + a.h - 1.0, a.w, 1.0, c3);
        lado(a.x + a.w - 1.0, a.y, 1.0, a.h, c3);
        lado(a.x + 1.0, a.y + a.h - 2.0, a.w - 2.0, 1.0, c4);
        lado(a.x + a.w - 2.0, a.y + 1.0, 1.0, a.h - 2.0, c4);
    }

    /// Marco con título (`Frame` de VB).
    pub fn marco(&self, a: R, titulo: &str) {
        if self.medieval {
            self.marco_medieval(a, titulo);
            return;
        }
        self.rect(r(a.x, a.y + 6.0, a.w, 1.0), W_SOMBRA);
        self.rect(r(a.x, a.y + 6.0, 1.0, a.h - 6.0), W_SOMBRA);
        self.rect(r(a.x, a.y + a.h - 2.0, a.w, 1.0), W_SOMBRA);
        self.rect(r(a.x + a.w - 2.0, a.y + 6.0, 1.0, a.h - 6.0), W_SOMBRA);
        self.rect(r(a.x + 1.0, a.y + 7.0, a.w - 3.0, 1.0), WHITE);
        self.rect(r(a.x + 1.0, a.y + 7.0, 1.0, a.h - 9.0), WHITE);
        self.rect(r(a.x, a.y + a.h - 1.0, a.w, 1.0), WHITE);
        self.rect(r(a.x + a.w - 1.0, a.y + 6.0, 1.0, a.h - 6.0), WHITE);
        if !titulo.is_empty() {
            let w = self.ancho_texto(titulo, 11.0);
            self.rect(r(a.x + 7.0, a.y, w + 4.0, 13.0), W_GRIS);
            self.texto(titulo, a.x + 9.0, a.y, 11.0, BLACK);
        }
    }

    /// Texto con contorno oscuro (nombres y diálogos sobre el mapa).
    pub fn texto_contorno(&self, s: &str, x: f32, y: f32, tam: f32, c: Color, negrita: bool) {
        if s.is_empty() {
            return;
        }
        let sombra = Color::new(0.0, 0.0, 0.0, c.a * 0.85);
        let d = if self.mejorado {
            1.0 / self.dpi()
        } else {
            (self.escala * 0.9).max(1.0)
        };
        let bx = self.px(self.x(x));
        let by = self.px(self.y(y + tam * 0.82));
        for (dx, dy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d)] {
            draw_text_ex(s, bx + dx, by + dy, self.params(tam, sombra, negrita));
        }
        draw_text_ex(s, bx, by, self.params(tam, c, negrita));
    }

    pub fn ancho_texto(&self, s: &str, tam: f32) -> f32 {
        self.ancho_texto_ex(s, tam, false)
    }

    pub fn ancho_texto_ex(&self, s: &str, tam: f32, negrita: bool) -> f32 {
        self.medir(s, self.fuente_id(negrita), self.tam_px(tam))
            .width
            / self.escala
    }

    pub fn texto_centrado(&self, s: &str, cx: f32, y: f32, tam: f32, c: Color) {
        let w = self.ancho_texto(s, tam);
        self.texto(s, cx - w / 2.0, y, tam, c);
    }

    /// Parte un texto en líneas que entren en `ancho`.
    /// El texto tal cual si entra en `ancho`; si no, cortado con "...".
    pub fn acortar(&self, s: &str, ancho: f32, tam: f32) -> String {
        if self.ancho_texto(s, tam) <= ancho {
            return s.to_string();
        }
        // D-418: se recuerda (antes medía el texto una vez por letra en cada cuadro).
        let k = clave_texto(
            &[
                1,
                self.fuente_id(false) as u64,
                ancho.to_bits() as u64,
                tam.to_bits() as u64,
                self.escala.to_bits() as u64,
            ],
            s,
        );
        if let Some(t) = self.cache_texto.borrow().acortados.get(&k) {
            return t.clone();
        }
        let mut t: String = s.to_string();
        while !t.is_empty() && self.ancho_texto(&format!("{}...", t.trim_end()), tam) > ancho {
            t.pop();
        }
        let t = format!("{}...", t.trim_end());
        guardar(&mut self.cache_texto.borrow_mut().acortados, k, t.clone());
        t
    }

    pub fn envolver(&self, s: &str, ancho: f32, tam: f32) -> Vec<String> {
        self.envolver_ex(s, ancho, tam, false)
    }

    /// Como [`Self::envolver`], midiendo con la letra en negrita si `negrita` (si no, los
    /// textos en negrita se pasaban del borde: los anuncios del torneo en la consola).
    pub fn envolver_ex(&self, s: &str, ancho: f32, tam: f32, negrita: bool) -> Vec<String> {
        // D-418: se recuerda (los avisos y la consola se parten en cada cuadro).
        let k = clave_texto(
            &[
                2,
                self.fuente_id(negrita) as u64,
                ancho.to_bits() as u64,
                tam.to_bits() as u64,
                self.escala.to_bits() as u64,
            ],
            s,
        );
        if let Some(v) = self.cache_texto.borrow().envueltos.get(&k) {
            return v.clone();
        }
        let out = self.envolver_sin_cache(s, ancho, tam, negrita);
        guardar(&mut self.cache_texto.borrow_mut().envueltos, k, out.clone());
        out
    }

    fn envolver_sin_cache(&self, s: &str, ancho: f32, tam: f32, negrita: bool) -> Vec<String> {
        let mut out = Vec::new();
        for parrafo in s.split('\n') {
            let mut linea = String::new();
            for palabra in parrafo.split(' ') {
                let prueba = if linea.is_empty() {
                    palabra.to_string()
                } else {
                    format!("{linea} {palabra}")
                };
                if self.ancho_texto_ex(&prueba, tam, negrita) > ancho && !linea.is_empty() {
                    out.push(std::mem::take(&mut linea));
                    linea = palabra.to_string();
                } else {
                    linea = prueba;
                }
                // Palabras más largas que la línea: se cortan.
                while self.ancho_texto_ex(&linea, tam, negrita) > ancho && linea.chars().count() > 1
                {
                    let mut corte = linea.clone();
                    let mut resto = String::new();
                    while self.ancho_texto_ex(&corte, tam, negrita) > ancho
                        && corte.chars().count() > 1
                    {
                        let c = corte.pop().unwrap_or(' ');
                        resto.insert(0, c);
                    }
                    out.push(corte);
                    linea = resto;
                }
            }
            out.push(linea);
        }
        out
    }

    /// Marco con fondo y borde dorado.
    pub fn panel(&self, a: R) {
        if self.medieval {
            self.fondo_medieval(a);
            self.bisel(a, true);
            return;
        }
        if self.windows {
            self.rect(a, W_GRIS);
            self.borde3d(a, true);
            return;
        }
        self.rect(a, C_FONDO);
        self.borde(a, C_BORDE);
        self.borde(
            r(a.x + 2.0, a.y + 2.0, a.w - 4.0, a.h - 4.0),
            C_BORDE_OSCURO,
        );
    }

    /// Ventana con título. Devuelve `true` si se apretó la cruz de cerrar.
    pub fn ventana(&mut self, a: R, titulo: &str) -> bool {
        if self.medieval {
            return self.ventana_medieval(a, titulo);
        }
        if self.windows {
            return self.ventana_windows(a, titulo);
        }
        self.panel(a);
        self.rect(r(a.x + 3.0, a.y + 3.0, a.w - 6.0, 20.0), C_FONDO2);
        self.texto_ex(titulo, a.x + 10.0, a.y + 6.0, 13.0, C_TITULO, true);
        let cerrar = r(a.x + a.w - 22.0, a.y + 5.0, 16.0, 16.0);
        let hover = cerrar.contiene(self.mouse);
        self.rect(
            cerrar,
            if hover {
                Color::new(0.5, 0.1, 0.1, 1.0)
            } else {
                C_FONDO
            },
        );
        self.borde(cerrar, C_BORDE_OSCURO);
        self.texto_centrado("x", cerrar.x + 8.0, cerrar.y + 1.0, 12.0, C_TEXTO);
        let mut cerro = false;
        if self.click && hover && !self.click_usado {
            self.click_usado = true;
            cerro = true;
        }
        // El click dentro de la ventana NO se consume acá: lo usan los controles que se dibujan
        // después. Lo que está debajo se protege con las zonas del cuadro anterior.
        cerro
    }

    /// Ventana de Windows clásico: `a` es el área de cliente (como `ClientWidth/Height` del
    /// formulario) y la barra de título de 18 px va arriba, por fuera.
    fn ventana_windows(&mut self, a: R, titulo: &str) -> bool {
        let marco = r(a.x - 3.0, a.y - 22.0, a.w + 6.0, a.h + 25.0);
        self.rect(marco, W_GRIS);
        self.borde3d(marco, true);
        self.rect(r(a.x, a.y - 19.0, a.w, 18.0), W_AZUL);
        self.texto_ex(titulo, a.x + 4.0, a.y - 16.0, 11.0, WHITE, true);
        let cerrar = r(a.x + a.w - 18.0, a.y - 17.0, 16.0, 14.0);
        self.rect(cerrar, W_GRIS);
        self.borde3d(cerrar, !(cerrar.contiene(self.mouse) && self.boton_abajo));
        self.texto_centrado("x", cerrar.x + 8.0, cerrar.y + 0.0, 11.0, BLACK);
        let mut cerro = false;
        if self.click && cerrar.contiene(self.mouse) && !self.click_usado {
            self.click_usado = true;
            cerro = true;
        }
        cerro
    }

    /// Botón con texto. Devuelve `true` al hacer click.
    pub fn boton(&mut self, a: R, texto: &str) -> bool {
        self.boton_ex(a, texto, true)
    }

    pub fn boton_ex(&mut self, a: R, texto: &str, habilitado: bool) -> bool {
        let hid = id(texto) ^ ((a.x as u64) << 20) ^ ((a.y as u64) << 40);
        let hover = a.contiene(self.mouse) && habilitado;
        let mut ok = false;
        if hover && self.click && !self.click_usado {
            self.click_usado = true;
            self.apretado = Some(hid);
            ok = true;
        }
        let presionado = self.apretado == Some(hid) && self.boton_abajo;
        if self.oscuro {
            self.dibujar_boton_oscuro(a, texto, habilitado, hover, presionado && hover);
            return ok;
        }
        if self.medieval {
            self.boton_medieval(a, texto, habilitado, hover, presionado && hover);
            return ok;
        }
        if self.windows {
            self.rect(a, W_GRIS);
            self.borde3d(a, !(presionado && hover));
            let tam = 11.0;
            let w = self.ancho_texto(texto, tam);
            let d = if presionado && hover { 1.0 } else { 0.0 };
            let (x, y) = (a.x + (a.w - w) / 2.0 + d, a.y + (a.h - tam) / 2.0 - 1.0 + d);
            if habilitado {
                self.texto(texto, x, y, tam, BLACK);
            } else {
                self.texto(texto, x + 1.0, y + 1.0, tam, WHITE);
                self.texto(texto, x, y, tam, W_SOMBRA);
            }
            return ok;
        }
        let fondo = if !habilitado {
            Color::new(0.12, 0.12, 0.12, 0.9)
        } else if presionado {
            Color::new(0.30, 0.22, 0.10, 1.0)
        } else if hover {
            Color::new(0.24, 0.19, 0.11, 1.0)
        } else {
            Color::new(0.16, 0.13, 0.09, 1.0)
        };
        self.rect(a, fondo);
        self.borde(a, if hover { C_TITULO } else { C_BORDE });
        let tam = if a.h < 18.0 { 11.0 } else { 13.0 };
        let w = self.ancho_texto(texto, tam);
        let col = if habilitado { C_TEXTO } else { C_GRIS };
        self.texto(
            texto,
            a.x + (a.w - w) / 2.0,
            a.y + (a.h - tam) / 2.0 - 1.0,
            tam,
            col,
        );
        ok
    }

    /// Casilla de verificación.
    pub fn casilla(&mut self, x: f32, y: f32, texto: &str, valor: &mut bool) -> bool {
        let caja = r(x, y, 14.0, 14.0);
        let w = self.ancho_texto(texto, 12.0);
        let zona = r(x, y, 20.0 + w, 14.0);
        if self.medieval {
            let w = self.ancho_texto(texto, 12.0);
            let zona = r(x, y - 1.0, 20.0 + w, 15.0);
            self.tilde(r(x, y, 13.0, 13.0), *valor, true);
            self.texto(texto, x + 19.0, y, 12.0, M_TEXTO);
            if self.click && !self.click_usado && zona.contiene(self.mouse) {
                self.click_usado = true;
                *valor = !*valor;
                return true;
            }
            return false;
        }
        if self.windows {
            let caja = r(x, y, 13.0, 13.0);
            self.rect(caja, WHITE);
            self.borde3d(caja, false);
            if *valor {
                for k in 0..3 {
                    let k = k as f32;
                    self.rect(r(x + 3.0 + k, y + 5.0 + k, 1.0, 3.0), BLACK);
                    self.rect(r(x + 6.0 + k, y + 6.0 - k, 1.0, 3.0), BLACK);
                }
                self.rect(r(x + 9.0, y + 3.0, 1.0, 3.0), BLACK);
            }
            self.texto(texto, x + 18.0, y, 11.0, BLACK);
            if self.click && !self.click_usado && zona.contiene(self.mouse) {
                self.click_usado = true;
                *valor = !*valor;
                return true;
            }
            return false;
        }
        self.rect(caja, C_FONDO2);
        self.borde(caja, C_BORDE);
        if *valor {
            self.rect(r(x + 3.0, y + 3.0, 8.0, 8.0), C_TITULO);
        }
        self.texto(texto, x + 20.0, y, 12.0, C_TEXTO);
        if self.click && !self.click_usado && zona.contiene(self.mouse) {
            self.click_usado = true;
            *valor = !*valor;
            return true;
        }
        false
    }

    /// Campo de texto editable. Devuelve `true` si se apretó Enter con el foco puesto.
    pub fn campo(&mut self, nombre: &str, a: R, valor: &mut String, o: OpcCampo) -> bool {
        let fid = id(nombre);
        self.campos.push(fid);
        if self.click && !self.click_usado && a.contiene(self.mouse) {
            self.foco = Some(fid);
            self.click_usado = true;
        }
        let con_foco = self.foco == Some(fid);
        let propios = self.campo_colores.take();
        if let Some((fondo, _)) = propios {
            self.rect(a, fondo);
        } else if self.medieval {
            self.rect(a, Color::new(0.0, 0.0, 0.0, 0.72));
            self.bisel(a, false);
            if con_foco {
                self.borde(
                    r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0),
                    Color::new(0.95, 0.80, 0.48, 0.45),
                );
            }
        } else if self.windows {
            self.rect(a, WHITE);
            self.borde3d(a, false);
        } else {
            self.rect(a, Color::new(0.02, 0.02, 0.02, 0.95));
        }
        if self.windows || self.medieval || propios.is_some() {
        } else if self.clasico {
            self.borde(a, Color::from_rgba(110, 110, 110, 255));
        } else {
            self.borde(a, if con_foco { C_TITULO } else { C_BORDE_OSCURO });
        }
        let mut enter = false;
        if con_foco {
            for &c in &self.chars {
                if o.max > 0 && valor.chars().count() >= o.max {
                    break;
                }
                if o.solo_numeros && !c.is_ascii_digit() {
                    continue;
                }
                valor.push(c);
            }
            let t = get_time();
            if is_key_pressed(KeyCode::Backspace) {
                valor.pop();
                self.borrar_desde = t;
                self.borrar_ultimo = t;
            } else if is_key_down(KeyCode::Backspace)
                && t - self.borrar_desde > 0.45
                && t - self.borrar_ultimo > 0.04
            {
                valor.pop();
                self.borrar_ultimo = t;
            }
            if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(KeyCode::V)
            {
                if let Some(p) = pegar() {
                    for c in p.chars().filter(|c| !c.is_control()) {
                        if o.max > 0 && valor.chars().count() >= o.max {
                            break;
                        }
                        valor.push(c);
                    }
                }
            }
            enter = self.enter;
        }
        let mostrado: String = if o.clave {
            "*".repeat(valor.chars().count())
        } else {
            valor.clone()
        };
        let tam = if self.medieval {
            (a.h - 7.0).clamp(10.0, 12.0)
        } else if self.clasico || self.windows {
            (a.h - 6.0).clamp(10.0, 12.0)
        } else {
            (a.h - 8.0).clamp(10.0, 14.0)
        };
        let col = if let Some((_, t)) = propios {
            t
        } else if self.medieval {
            M_TEXTO
        } else if self.windows {
            BLACK
        } else if self.clasico {
            WHITE
        } else {
            C_TEXTO
        };
        // Campo alto (noticias, descripción): varias líneas desde arriba, mostrando el final.
        if a.h >= 30.0 && !o.clave {
            let alto = tam + 3.0;
            let caben = (((a.h - 6.0) / alto).floor() as usize).max(1);
            let mut lineas = self.envolver(&mostrado, a.w - 10.0, tam);
            if lineas.is_empty() {
                lineas.push(String::new());
            }
            let desde = lineas.len().saturating_sub(caben);
            for (i, l) in lineas[desde..].iter().enumerate() {
                self.texto(l, a.x + 4.0, a.y + 3.0 + i as f32 * alto, tam, col);
            }
            if con_foco && (get_time() * 2.0) as i64 % 2 == 0 {
                let i = lineas.len() - 1 - desde;
                let ult = &lineas[lineas.len() - 1];
                let cx = a.x + 5.0 + self.ancho_texto(ult, tam);
                self.rect(r(cx, a.y + 3.0 + i as f32 * alto, 1.0, tam + 2.0), col);
            }
            return enter;
        }
        // P-03: en un campo angosto (la cantidad entre − y + de la bóveda y el comercio) un
        // número que no entra se achica hasta que entre entero ("1000" se veía "000"); un texto
        // largo que ni así entra muestra el final.
        let (tam, pad) = tam_que_entra(&mostrado, a.w, tam, |t, s| self.ancho_texto(t, s));
        let mut vis = mostrado.clone();
        while self.ancho_texto(&vis, tam) > a.w - 2.0 * pad - 2.0 && !vis.is_empty() {
            vis.remove(0);
        }
        let ty = a.y + (a.h - tam) / 2.0 - 1.0;
        self.texto(&vis, a.x + pad, ty, tam, col);
        if con_foco && (get_time() * 2.0) as i64 % 2 == 0 {
            let cx = a.x + pad + 1.0 + self.ancho_texto(&vis, tam);
            self.rect(r(cx, ty, 1.0, tam + 2.0), col);
        }
        enter
    }

    /// Campo de varias líneas (`TextBox` con `MultiLine`): Enter agrega un renglón (`\n`) en vez
    /// de aceptar. Muestra el final del texto si no entra. `max` = cantidad máxima de letras.
    pub fn campo_multilinea(&mut self, nombre: &str, a: R, valor: &mut String, max: usize) {
        let fid = id(nombre);
        self.campos.push(fid);
        if self.click && !self.click_usado && a.contiene(self.mouse) {
            self.foco = Some(fid);
            self.click_usado = true;
        }
        let con_foco = self.foco == Some(fid);
        if self.medieval {
            self.rect(a, Color::new(0.0, 0.0, 0.0, 0.72));
            self.bisel(a, false);
            if con_foco {
                self.borde(
                    r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0),
                    Color::new(0.95, 0.80, 0.48, 0.45),
                );
            }
        } else if self.windows {
            self.rect(a, WHITE);
            self.borde3d(a, false);
        } else {
            self.rect(a, Color::new(0.02, 0.02, 0.02, 0.95));
            self.borde(a, if con_foco { C_TITULO } else { C_BORDE_OSCURO });
        }
        if con_foco {
            let lleno = |v: &String| max > 0 && v.chars().count() >= max;
            for &c in &self.chars {
                if lleno(valor) {
                    break;
                }
                valor.push(c);
            }
            if self.enter {
                self.enter = false;
                if !lleno(valor) {
                    valor.push('\n');
                }
            }
            let t = get_time();
            if is_key_pressed(KeyCode::Backspace) {
                valor.pop();
                self.borrar_desde = t;
                self.borrar_ultimo = t;
            } else if is_key_down(KeyCode::Backspace)
                && t - self.borrar_desde > 0.45
                && t - self.borrar_ultimo > 0.04
            {
                valor.pop();
                self.borrar_ultimo = t;
            }
            if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(KeyCode::V)
            {
                if let Some(p) = pegar() {
                    for c in p.chars().filter(|c| *c == '\n' || !c.is_control()) {
                        if lleno(valor) {
                            break;
                        }
                        valor.push(c);
                    }
                }
            }
        }
        let tam = 11.0;
        let col = if self.medieval {
            M_TEXTO
        } else if self.windows {
            BLACK
        } else {
            C_TEXTO
        };
        let alto = tam + 3.0;
        let caben = (((a.h - 6.0) / alto).floor() as usize).max(1);
        let mut lineas = self.envolver(valor, a.w - 10.0, tam);
        if lineas.is_empty() {
            lineas.push(String::new());
        }
        let desde = lineas.len().saturating_sub(caben);
        for (i, l) in lineas[desde..].iter().enumerate() {
            self.texto(l, a.x + 4.0, a.y + 3.0 + i as f32 * alto, tam, col);
        }
        if con_foco && (get_time() * 2.0) as i64 % 2 == 0 {
            let i = lineas.len() - 1 - desde;
            let cx = a.x + 5.0 + self.ancho_texto(&lineas[lineas.len() - 1], tam);
            self.rect(r(cx, a.y + 3.0 + i as f32 * alto, 1.0, tam + 2.0), col);
        }
    }

    /// Lista con selección. Devuelve `Some(i)` si se hizo click en un elemento (y si fue doble
    /// click, el segundo valor es `true`).
    pub fn lista(
        &mut self,
        a: R,
        items: &[String],
        selec: Option<usize>,
        scroll: &mut usize,
        alto_item: f32,
    ) -> Option<(usize, bool)> {
        if self.medieval {
            self.rect(a, Color::new(0.0, 0.0, 0.0, 0.62));
            self.bisel(a, false);
        } else if self.windows {
            self.rect(a, WHITE);
            self.borde3d(a, false);
        } else {
            self.rect(a, Color::new(0.02, 0.02, 0.02, 0.9));
            self.borde(a, C_BORDE_OSCURO);
        }
        let visibles = ((a.h - 4.0) / alto_item).floor().max(1.0) as usize;
        if a.contiene(self.mouse) && self.rueda != 0.0 {
            if self.rueda > 0.0 {
                *scroll = scroll.saturating_sub(1);
            } else {
                *scroll += 1;
            }
        }
        *scroll = (*scroll).min(items.len().saturating_sub(visibles));
        let mut res = None;
        for (k, it) in items.iter().enumerate().skip(*scroll).take(visibles) {
            let fila = r(
                a.x + 2.0,
                a.y + 2.0 + (k - *scroll) as f32 * alto_item,
                a.w - 4.0,
                alto_item,
            );
            let sel = selec == Some(k);
            if sel {
                self.rect(
                    fila,
                    if self.medieval {
                        M_SELEC
                    } else if self.windows {
                        W_SELEC
                    } else {
                        C_SELEC
                    },
                );
            } else if fila.contiene(self.mouse) && !self.windows {
                self.rect(fila, Color::new(1.0, 1.0, 1.0, 0.06));
            }
            let tam = (alto_item - 3.0).min(if self.medieval {
                12.0
            } else if self.windows {
                11.0
            } else {
                13.0
            });
            let barra = if items.len() > visibles {
                if self.medieval {
                    8.0
                } else if self.windows {
                    18.0
                } else {
                    8.0
                }
            } else {
                0.0
            };
            let t = self.acortar(it, fila.w - 6.0 - barra, tam);
            let col = if self.windows && sel { WHITE } else { C_TEXTO };
            self.texto(
                &t,
                fila.x + 3.0,
                fila.y + (alto_item - tam) / 2.0 - 1.0,
                tam,
                col,
            );
            if self.click && !self.click_usado && fila.contiene(self.mouse) {
                self.click_usado = true;
                res = Some((k, self.doble_click));
            }
        }
        if items.len() > visibles {
            let total = items.len() as f32;
            let h = (a.h * visibles as f32 / total).max(10.0);
            let y = a.y + (a.h - h) * (*scroll as f32 / (total - visibles as f32).max(1.0));
            if self.medieval {
                self.rect(
                    r(a.x + a.w - 7.0, a.y + 2.0, 5.0, a.h - 4.0),
                    Color::new(0.0, 0.0, 0.0, 0.5),
                );
                let b = r(
                    a.x + a.w - 7.0,
                    y.clamp(a.y + 2.0, a.y + a.h - 2.0 - h),
                    5.0,
                    h.min(a.h - 4.0),
                );
                self.rect_degradado(b, M_PLATA, M_PLATA_OSC);
            } else if self.windows {
                self.rect(
                    r(a.x + a.w - 18.0, a.y + 2.0, 16.0, a.h - 4.0),
                    Color::new(0.92, 0.92, 0.9, 1.0),
                );
                let b = r(
                    a.x + a.w - 18.0,
                    y.clamp(a.y + 2.0, a.y + a.h - 2.0 - h),
                    16.0,
                    h.min(a.h - 4.0),
                );
                self.rect(b, W_GRIS);
                self.borde3d(b, true);
            } else {
                self.rect(r(a.x + a.w - 4.0, y, 3.0, h), C_BORDE);
            }
        }
        res
    }

    // ------------------------------------------------------------------ Estilo medieval

    /// Grosor de 1 píxel del lienzo redondeado a píxeles físicos (al menos 1), en unidades
    /// del lienzo.
    fn linea(&self) -> f32 {
        let d = self.dpi() * self.escala;
        (d.round().max(1.0)) / d
    }

    /// Bisel plateado de los marcos de `Main.jpg` / `launcher.jpg`: `alto` = levantado (luz
    /// arriba a la izquierda), si no hundido.
    pub fn bisel(&self, a: R, alto: bool) {
        let g = self.linea();
        let claro = Color::new(0.86, 0.86, 0.90, 0.80);
        let oscuro = Color::new(0.02, 0.02, 0.03, 0.85);
        let (c1, c2) = if alto {
            (claro, oscuro)
        } else {
            (oscuro, claro)
        };
        let ajust = |x: f32, y: f32, w: f32, h: f32, c: Color| {
            let (x, y, w, h) = self.ajustado(r(x, y, w, h));
            draw_rectangle(x, y, w, h, c);
        };
        ajust(a.x, a.y, a.w, g, c1);
        ajust(a.x, a.y + g, g, a.h - g, c1);
        ajust(a.x + g, a.y + a.h - g, a.w - g, g, c2);
        ajust(a.x + a.w - g, a.y + g, g, a.h - 2.0 * g, c2);
    }

    /// Fondo de una ventana medieval: el castillo de `Main.jpg` oscurecido.
    fn fondo_medieval(&self, a: R) {
        if let Some(t) = &self.fondo_ventana {
            self.imagen(t, a, WHITE);
            self.rect(a, Color::new(0.02, 0.03, 0.05, 0.60));
        } else {
            self.rect_degradado(
                a,
                Color::new(0.16, 0.18, 0.21, 0.97),
                Color::new(0.06, 0.07, 0.09, 0.97),
            );
        }
    }

    /// Rectángulo exterior (con título y borde) de una ventana cuya área de cliente es `a`.
    pub fn marco_ventana(&self, a: R) -> R {
        if self.medieval {
            r(a.x - 6.0, a.y - 30.0, a.w + 12.0, a.h + 36.0)
        } else if self.windows {
            r(a.x - 3.0, a.y - 22.0, a.w + 6.0, a.h + 25.0)
        } else {
            a
        }
    }

    /// Texto con la letra de los títulos (serif negrita) y sombra.
    pub fn texto_titulo(&self, s: &str, cx: f32, y: f32, tam: f32, c: Color) {
        if s.is_empty() {
            return;
        }
        let fs = self.tam_px(tam);
        let w = self.medir(s, SERIF, fs).width;
        let x = self.px(self.x(cx) - w / 2.0);
        let base = self.px(self.y(y + tam * 0.82));
        let d = (self.escala.round().max(1.0)) / self.dpi();
        let p = |col: Color| TextParams {
            font: Some(&self.serif),
            font_size: fs,
            font_scale: 1.0,
            color: col,
            ..Default::default()
        };
        draw_text_ex(s, x + d, base + d, p(Color::new(0.0, 0.0, 0.0, 0.9)));
        draw_text_ex(s, x, base, p(c));
    }

    /// Ventana medieval: `a` es el área de cliente; el título (24 px) y el borde van por fuera.
    fn ventana_medieval(&mut self, a: R, titulo: &str) -> bool {
        let m = self.marco_ventana(a);
        self.rect(
            r(m.x + 4.0, m.y + 5.0, m.w, m.h),
            Color::new(0.0, 0.0, 0.0, 0.45),
        );
        self.fondo_medieval(m);
        self.bisel(m, true);
        self.bisel(r(m.x + 3.0, m.y + 3.0, m.w - 6.0, m.h - 6.0), false);
        let barra = r(m.x + 4.0, m.y + 4.0, m.w - 8.0, 22.0);
        self.rect_degradado(
            barra,
            Color::new(1.0, 1.0, 1.0, 0.10),
            Color::new(0.0, 0.0, 0.0, 0.30),
        );
        self.rect(
            r(barra.x, barra.y + barra.h, barra.w, self.linea()),
            Color::new(0.86, 0.86, 0.90, 0.45),
        );
        self.texto_titulo(titulo, m.x + m.w / 2.0, barra.y + 4.0, 14.0, M_TITULO);
        let cerrar = r(barra.x + barra.w - 20.0, barra.y + 3.0, 17.0, 16.0);
        let hover = cerrar.contiene(self.mouse);
        self.rect(
            cerrar,
            if hover {
                Color::new(0.55, 0.08, 0.06, 0.95)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.45)
            },
        );
        self.bisel(cerrar, !(hover && self.boton_abajo));
        self.cruz(cerrar, if hover { WHITE } else { M_PLATA });
        let mut cerro = false;
        if self.click && hover && !self.click_usado {
            self.click_usado = true;
            cerro = true;
        }
        cerro
    }

    /// Una X dibujada con líneas (botón de cerrar).
    fn cruz(&self, a: R, c: Color) {
        let g = (1.6 * self.escala).max(1.5);
        let m = a.w.min(a.h) * 0.28;
        let (cx, cy) = (a.x + a.w / 2.0, a.y + a.h / 2.0);
        draw_line(
            self.x(cx - m),
            self.y(cy - m),
            self.x(cx + m),
            self.y(cy + m),
            g,
            c,
        );
        draw_line(
            self.x(cx - m),
            self.y(cy + m),
            self.x(cx + m),
            self.y(cy - m),
            g,
            c,
        );
    }

    /// Botón medieval: caja translúcida con bisel plateado y letra clara (dorada al pasar).
    fn boton_medieval(&self, a: R, texto: &str, habilitado: bool, hover: bool, abajo: bool) {
        let (c1, c2) = if !habilitado {
            (
                Color::new(0.16, 0.16, 0.17, 0.75),
                Color::new(0.08, 0.08, 0.09, 0.8),
            )
        } else if abajo {
            (
                Color::new(0.06, 0.05, 0.04, 0.92),
                Color::new(0.20, 0.17, 0.12, 0.92),
            )
        } else if hover {
            (
                Color::new(0.44, 0.38, 0.27, 0.92),
                Color::new(0.17, 0.14, 0.09, 0.92),
            )
        } else {
            (
                Color::new(0.32, 0.32, 0.35, 0.88),
                Color::new(0.09, 0.09, 0.11, 0.90),
            )
        };
        self.rect_degradado(a, c1, c2);
        self.bisel(a, !abajo);
        let tam = if a.h < 20.0 { 11.0 } else { 12.0 };
        let col = if !habilitado {
            M_APAGADO
        } else if hover {
            M_TITULO
        } else {
            M_TEXTO
        };
        let d = if abajo { 1.0 } else { 0.0 };
        self.texto_caja(
            texto,
            r(a.x + 3.0 + d, a.y + d, a.w - 6.0, a.h),
            Alin::Centro,
            tam,
            col,
            true,
            Trazo::Sombra,
        );
    }

    /// Casilla de verificación medieval: caja negra hundida con la tilde roja del viejo
    /// (`correron.jpg`).
    pub fn tilde(&self, a: R, valor: bool, habilitado: bool) {
        self.rect(
            a,
            Color::new(0.0, 0.0, 0.0, if habilitado { 0.75 } else { 0.35 }),
        );
        self.bisel(a, false);
        if valor {
            let p = |fx: f32, fy: f32| vec2(self.x(a.x + a.w * fx), self.y(a.y + a.h * fy));
            let (p1, p2, p3) = (p(0.18, 0.52), p(0.42, 0.78), p(0.92, 0.10));
            let g = (2.2 * self.escala).max(2.0);
            let borde = Color::new(0.0, 0.0, 0.0, 0.9);
            draw_line(p1.x, p1.y, p2.x, p2.y, g + 2.0, borde);
            draw_line(p2.x, p2.y, p3.x, p3.y, g + 2.0, borde);
            let c = if habilitado {
                M_ROJO
            } else {
                Color::new(0.45, 0.2, 0.2, 1.0)
            };
            draw_line(p1.x, p1.y, p2.x, p2.y, g, c);
            draw_line(p2.x, p2.y, p3.x, p3.y, g, c);
        }
    }

    /// Casilla deshabilitada (gris) con su texto.
    pub fn tilde_gris(&self, x: f32, y: f32, texto: &str) {
        if self.medieval {
            self.tilde(r(x, y, 13.0, 13.0), false, false);
            self.texto(texto, x + 19.0, y, 12.0, M_APAGADO);
        } else {
            let c = r(x, y, 13.0, 13.0);
            draw_rectangle(self.x(c.x), self.y(c.y), self.s(c.w), self.s(c.h), W_GRIS);
            self.borde3d(c, false);
            self.texto(
                texto,
                x + 18.0,
                y,
                11.0,
                if self.windows { W_SOMBRA } else { C_GRIS },
            );
        }
    }

    /// `Frame` medieval: caja translúcida hundida con el título dorado arriba.
    fn marco_medieval(&self, a: R, titulo: &str) {
        let caja = r(a.x, a.y + 6.0, a.w, a.h - 6.0);
        if self.oscuro {
            use crate::oscuro::{O_DORADO_OSC, O_TITULO};
            self.rect(caja, Color::new(0.0, 0.0, 0.0, 0.35));
            self.borde(caja, O_DORADO_OSC);
            if !titulo.is_empty() {
                let placa = r(a.x + 8.0, a.y, self.ancho_texto_ex(titulo, 12.0, true) + 10.0, 13.0);
                self.rect(placa, Color::new(0.10, 0.07, 0.05, 1.0));
                self.texto_caja(titulo, placa, Alin::Centro, 12.0, O_TITULO, true, Trazo::Sombra);
            }
            return;
        }
        self.rect(caja, Color::new(0.0, 0.0, 0.0, 0.30));
        self.bisel(caja, false);
        self.bisel(
            r(caja.x + 1.0, caja.y + 1.0, caja.w - 2.0, caja.h - 2.0),
            true,
        );
        if !titulo.is_empty() {
            let w = self.ancho_texto_ex(titulo, 12.0, true);
            let placa = r(a.x + 8.0, a.y, w + 10.0, 13.0);
            self.rect_degradado(
                placa,
                Color::new(0.20, 0.20, 0.23, 0.98),
                Color::new(0.07, 0.07, 0.09, 0.98),
            );
            self.bisel(placa, true);
            self.texto_caja(
                titulo,
                placa,
                Alin::Centro,
                11.0,
                M_TITULO,
                true,
                Trazo::Sombra,
            );
        }
    }

    /// Pestaña medieval (como Inventario / Conjuros / Menú). Devuelve `true` al hacer clic.
    pub fn pestana(&mut self, a: R, texto: &str, elegida: bool) -> bool {
        let hover = a.contiene(self.mouse);
        if self.oscuro {
            let toco = self.boton_oscuro(a, texto, true);
            if elegida {
                self.rect(r(a.x + 3.0, a.y + a.h + 1.0, a.w - 6.0, 2.0), crate::oscuro::O_TITULO);
            }
            return toco;
        }
        if !self.medieval {
            let caja = if elegida {
                r(a.x, a.y - 2.0, a.w, a.h + 2.0)
            } else {
                a
            };
            self.rect(caja, W_GRIS);
            self.borde3d(caja, true);
            self.texto_caja(
                texto,
                caja,
                Alin::Centro,
                11.0,
                BLACK,
                elegida,
                Trazo::Plano,
            );
            if self.click && hover && !self.click_usado {
                self.click_usado = true;
                return true;
            }
            return false;
        }
        let (c1, c2) = if elegida {
            (
                Color::new(0.40, 0.36, 0.28, 0.95),
                Color::new(0.12, 0.11, 0.09, 0.6),
            )
        } else if hover {
            (
                Color::new(0.28, 0.28, 0.30, 0.9),
                Color::new(0.08, 0.08, 0.10, 0.9),
            )
        } else {
            (
                Color::new(0.18, 0.18, 0.20, 0.9),
                Color::new(0.05, 0.05, 0.06, 0.9),
            )
        };
        self.rect_degradado(a, c1, c2);
        self.bisel(a, true);
        let col = if elegida {
            M_TITULO
        } else if hover {
            M_TEXTO
        } else {
            M_APAGADO
        };
        self.texto_caja(texto, a, Alin::Centro, 12.0, col, true, Trazo::Sombra);
        if self.click && hover && !self.click_usado {
            self.click_usado = true;
            return true;
        }
        false
    }

    /// Barra deslizable 0..100 con el estilo del momento. Devuelve `true` si cambió.
    pub fn deslizador(&mut self, a: R, v: &mut u8, habilitado: bool) -> bool {
        let antes = *v;
        if self.medieval {
            let surco = r(a.x, a.y + a.h / 2.0 - 3.0, a.w, 6.0);
            self.rect(surco, Color::new(0.0, 0.0, 0.0, 0.75));
            self.bisel(surco, false);
            let f = *v as f32 / 100.0;
            if habilitado {
                self.relleno_barra_m(r(
                    surco.x + 1.0,
                    surco.y + 1.0,
                    (surco.w - 2.0) * f,
                    surco.h - 2.0,
                ));
            }
            let pulgar = r(a.x + (a.w - 10.0) * f, a.y, 10.0, a.h);
            self.rect_degradado(
                pulgar,
                if habilitado { M_PLATA } else { M_APAGADO },
                M_PLATA_OSC,
            );
            self.bisel(pulgar, true);
        } else {
            self.rect(a, Color::new(0.92, 0.92, 0.9, 1.0));
            let pista = r(a.x + a.h, a.y, a.w - 2.0 * a.h, a.h);
            let x = pista.x + (pista.w - a.h) * (*v as f32 / 100.0);
            let pulgar = r(x, a.y, a.h, a.h);
            self.rect(pulgar, W_GRIS);
            self.borde3d(pulgar, true);
            for (b, t) in [
                (r(a.x, a.y, a.h, a.h), "<"),
                (r(a.x + a.w - a.h, a.y, a.h, a.h), ">"),
            ] {
                self.rect(b, W_GRIS);
                self.borde3d(b, true);
                self.texto_centrado(
                    t,
                    b.x + b.w / 2.0,
                    b.y + (b.h - 11.0) / 2.0 - 1.0,
                    11.0,
                    if habilitado { BLACK } else { W_SOMBRA },
                );
                if habilitado && self.click && !self.click_usado && b.contiene(self.mouse) {
                    self.click_usado = true;
                    *v = if t == "<" {
                        v.saturating_sub(10)
                    } else {
                        (*v + 10).min(100)
                    };
                }
            }
        }
        let pista = if self.medieval {
            a
        } else {
            r(a.x + a.h, a.y, a.w - 2.0 * a.h, a.h)
        };
        let ancho_pulgar = if self.medieval { 10.0 } else { a.h };
        if habilitado && self.boton_abajo && pista.contiene(self.mouse) {
            *v = (((self.mouse.x - pista.x - ancho_pulgar / 2.0) / (pista.w - ancho_pulgar))
                * 100.0)
                .round()
                .clamp(0.0, 100.0) as u8;
            self.click_usado = true;
        }
        *v != antes
    }

    fn relleno_barra_m(&self, a: R) {
        if a.w <= 0.0 {
            return;
        }
        self.rect_degradado(
            a,
            Color::new(0.95, 0.30, 0.22, 1.0),
            Color::new(0.45, 0.05, 0.03, 1.0),
        );
    }

    /// Barra de progreso con texto.
    pub fn barra(&self, a: R, valor: f32, max: f32, color: Color, texto: &str) {
        self.rect(a, Color::new(0.0, 0.0, 0.0, 0.8));
        let f = if max > 0.0 {
            (valor / max).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.rect(r(a.x + 1.0, a.y + 1.0, (a.w - 2.0) * f, a.h - 2.0), color);
        self.borde(a, C_BORDE_OSCURO);
        let tam = (a.h - 3.0).clamp(8.0, 12.0);
        let w = self.ancho_texto(texto, tam);
        self.texto_contorno(
            texto,
            a.x + (a.w - w) / 2.0,
            a.y + (a.h - tam) / 2.0 - 1.0,
            tam,
            WHITE,
            false,
        );
    }

    /// El mouse está sobre `a` y no lo tapa otra cosa: muestra `texto` como ayuda.
    pub fn ayuda_si(&mut self, a: R, texto: &str) {
        if a.contiene(self.mouse) {
            self.ayuda = Some(texto.to_string());
        }
    }
}

/// Texto del portapapeles (sólo en Windows y X11 a través de miniquad).
fn pegar() -> Option<String> {
    macroquad::miniquad::window::clipboard_get()
}

/// P-03: tamaño de letra y margen para que `texto` entre en un campo de ancho `w`: el margen
/// normal (4) y el tamaño `tam` si entra; si no, un margen de 2 y la letra más chica que haga
/// falta, hasta 7. `ancho(t, tam)` mide el texto.
pub fn tam_que_entra(
    texto: &str,
    w: f32,
    tam: f32,
    ancho: impl Fn(&str, f32) -> f32,
) -> (f32, f32) {
    if ancho(texto, tam) <= w - 10.0 {
        return (tam, 4.0);
    }
    let mut t = tam;
    while t > 7.0 && ancho(texto, t) > w - 6.0 {
        t -= 0.5;
    }
    (t, 2.0)
}
