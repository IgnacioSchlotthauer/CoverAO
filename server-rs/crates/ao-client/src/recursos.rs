//! Recursos del juego cargados para dibujar: índices (`ao-recursos`), texturas de
//! `Graficos/*.bmp` (se cargan la primera vez que se usan), imágenes de `Interfaces/` y fuentes.

use ao_recursos::indices::{self, Cabeza, Cuerpo, Fx, Graficos, Stream};
use macroquad::miniquad::{BlendFactor, BlendState, Equation};
use macroquad::prelude::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Velocidad base del motor VB6 (`engineBaseSpeed`): `timerTicksPerFrame = ms * 0.018`.
pub const VELOCIDAD_BASE: f32 = 0.018;

pub struct Recursos {
    pub dir: PathBuf,
    pub graficos: Graficos,
    pub cuerpos: Vec<Cuerpo>,
    pub cabezas: Vec<Cabeza>,
    pub cascos: Vec<Cabeza>,
    pub armas: Vec<[i16; 4]>,
    pub escudos: Vec<[i16; 4]>,
    pub fxs: Vec<Fx>,
    pub streams: Vec<Stream>,
    texturas: HashMap<u32, Option<Texture2D>>,
    interfaces: HashMap<String, Option<Texture2D>>,
    /// Píxeles de las imágenes de `Interfaces/` (para reescalarlas con calidad).
    pixeles: HashMap<String, Option<std::rc::Rc<ao_recursos::imagen::Rgba>>>,
    /// Imágenes reescaladas al tamaño en píxeles físicos en que se dibujan (una por imagen).
    hq: HashMap<String, (u32, u32, Texture2D)>,
    /// Fondo de las ventanas medievales.
    fondo_ventanas: Option<Option<Texture2D>>,
    pub fuente: Font,
    pub fuente_negrita: Font,
    /// Material de mezcla aditiva (partículas con `AlphaBlend`).
    pub aditivo: Option<Material>,
}

fn leer(dir: &Path, rel: &str) -> Result<Vec<u8>, String> {
    let p = ao_recursos::buscar(dir, rel);
    std::fs::read(&p).map_err(|e| format!("No se pudo leer {}: {e}", p.display()))
}

/// ¿Esta carpeta tiene los recursos del juego?
pub fn es_carpeta_de_recursos(d: &Path) -> bool {
    ao_recursos::buscar(d, "Init/graficos.ind").is_file()
        && ao_recursos::buscar(d, "Graficos").is_dir()
}

/// Busca la carpeta de recursos: la configurada, junto al ejecutable, `Cliente/` al lado, o
/// subiendo desde la carpeta actual (para correr desde el repo).
/// D-418: texturas creadas desde que arrancó el cliente (para la prueba de rendimiento de las
/// ventanas, `bench.rs`: ninguna ventana abierta debería crear texturas en cada cuadro).
pub static TEXTURAS_CREADAS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Textura RGBA nueva (cuenta en [`TEXTURAS_CREADAS`]).
pub fn textura_rgba(ancho: u16, alto: u16, px: &[u8]) -> Texture2D {
    TEXTURAS_CREADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Texture2D::from_rgba8(ancho, alto, px)
}

/// Lienzo nuevo (cuenta en [`TEXTURAS_CREADAS`]).
pub fn lienzo(ancho: u32, alto: u32) -> RenderTarget {
    TEXTURAS_CREADAS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    render_target(ancho, alto)
}

pub fn buscar_carpeta(configurada: &str) -> Option<PathBuf> {
    let mut candidatas: Vec<PathBuf> = Vec::new();
    if !configurada.trim().is_empty() {
        candidatas.push(PathBuf::from(configurada.trim()));
    }
    let exe = crate::config::carpeta_exe();
    candidatas.push(exe.clone());
    candidatas.push(exe.join("Cliente"));
    if let Ok(mut d) = std::env::current_dir() {
        loop {
            candidatas.push(d.clone());
            candidatas.push(d.join("Cliente"));
            if !d.pop() {
                break;
            }
        }
    }
    let mut d = exe;
    while d.pop() {
        candidatas.push(d.join("Cliente"));
    }
    candidatas.into_iter().find(|d| es_carpeta_de_recursos(d))
}

const VERT_ADITIVO: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
varying lowp vec2 uv;
varying lowp vec4 color;
uniform mat4 Model;
uniform mat4 Projection;
void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
}"#;

const FRAG_ADITIVO: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    lowp vec4 c = texture2D(Texture, uv) * color;
    gl_FragColor = vec4(c.rgb * c.a, c.a);
}"#;

impl Recursos {
    pub fn cargar(dir: &Path) -> Result<Recursos, String> {
        let mut graficos = Graficos::leer(&leer(dir, "Init/graficos.ind")?);
        if let Ok(b) = leer(dir, "Init/minimap.dat") {
            graficos.leer_minimapa(&b);
        }
        let cuerpos = indices::leer_cuerpos(&leer(dir, "Init/personajes.ind")?);
        let cabezas = indices::leer_cabezas(&leer(dir, "Init/cabezas.ind")?);
        let cascos = indices::leer_cabezas(&leer(dir, "Init/cascos.ind").unwrap_or_default());
        let fxs = indices::leer_fxs(&leer(dir, "Init/fxs.ind").unwrap_or_default());
        let texto = |rel: &str| {
            ao_recursos::recursos::leer_texto(&ao_recursos::buscar(dir, rel))
        };
        let armas = indices::leer_anims_dat(&texto("Init/armas.dat"), "ARMA", "NumArmas");
        let escudos = indices::leer_anims_dat(&texto("Init/escudos.dat"), "ESC", "NumEscudos");
        let streams = indices::leer_streams(&texto("Init/particulas.ini"));
        let fuente = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans.ttf"))
            .map_err(|e| format!("fuente: {e}"))?;
        let fuente_negrita =
            load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans-Bold.ttf"))
                .map_err(|e| format!("fuente: {e}"))?;
        let aditivo = load_material(
            ShaderSource::Glsl {
                vertex: VERT_ADITIVO,
                fragment: FRAG_ADITIVO,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .map_err(|e| crate::registro::error(&format!("material aditivo: {e}")))
        .ok();
        crate::registro::info(&format!(
            "recursos en {}: {} gráficos, {} cuerpos, {} cabezas, {} cascos, {} armas, {} escudos, {} fx, {} partículas",
            dir.display(),
            graficos.cantidad(),
            cuerpos.len(),
            cabezas.len(),
            cascos.len(),
            armas.len(),
            escudos.len(),
            fxs.len(),
            streams.len()
        ));
        Ok(Recursos {
            dir: dir.to_path_buf(),
            graficos,
            cuerpos,
            cabezas,
            cascos,
            armas,
            escudos,
            fxs,
            streams,
            texturas: HashMap::new(),
            interfaces: HashMap::new(),
            pixeles: HashMap::new(),
            hq: HashMap::new(),
            fondo_ventanas: None,
            fuente,
            fuente_negrita,
            aditivo,
        })
    }

    /// Textura de `Graficos/<n>.bmp` (negro transparente). `None` si no existe o no se puede leer.
    pub fn textura(&mut self, n: u32) -> Option<Texture2D> {
        if let Some(t) = self.texturas.get(&n) {
            return t.clone();
        }
        let t = leer(&self.dir, &format!("Graficos/{n}.bmp"))
            .and_then(|b| ao_recursos::imagen::decodificar_con_negro_transparente(&b))
            .map(|img| {
                let t = textura_rgba(img.ancho as u16, img.alto as u16, &img.px);
                t.set_filter(FilterMode::Nearest);
                t
            });
        let t = match t {
            Ok(t) => Some(t),
            Err(e) => {
                crate::registro::error(&format!("gráfico {n}: {e}"));
                None
            }
        };
        self.texturas.insert(n, t.clone());
        t
    }

    /// Imagen de `Interfaces/<nombre>` (con extensión).
    pub fn interfaz(&mut self, nombre: &str) -> Option<Texture2D> {
        if let Some(t) = self.interfaces.get(nombre) {
            return t.clone();
        }
        if let Some(n) = reemplazo_incrustado(nombre) {
            let t = self.incrustada(n);
            self.interfaces.insert(nombre.to_string(), t.clone());
            return t;
        }
        let t = leer(&self.dir, &format!("Interfaces/{nombre}"))
            .and_then(|b| ao_recursos::imagen::decodificar(&b))
            .map(|img| {
                let t = textura_rgba(img.ancho as u16, img.alto as u16, &img.px);
                t.set_filter(FilterMode::Linear);
                t
            })
            .ok();
        self.interfaces.insert(nombre.to_string(), t.clone());
        t
    }

    fn pixeles_de(&mut self, clave: &str) -> Option<std::rc::Rc<ao_recursos::imagen::Rgba>> {
        if let Some(p) = self.pixeles.get(clave) {
            return p.clone();
        }
        let img = if let Some(n) = clave.strip_prefix('@').or_else(|| reemplazo_incrustado(clave)) {
            ao_recursos::imagen::decodificar(bytes_incrustada(n)).ok()
        } else {
            leer(&self.dir, &format!("Interfaces/{clave}")).and_then(|b| ao_recursos::imagen::decodificar(&b)).ok()
        };
        let img = img.map(std::rc::Rc::new);
        self.pixeles.insert(clave.to_string(), img.clone());
        img
    }

    /// La imagen `nombre` de `Interfaces/` (o `@nombre` para una incrustada) reescalada con
    /// Lanczos a `ancho`×`alto` píxeles físicos, para dibujarla 1:1 sin el borroneo del filtro
    /// lineal al agrandar. Si `generar` es `false` sólo devuelve la que ya esté hecha a ese
    /// tamaño (mientras se arrastra el borde de la ventana no se recalcula en cada cuadro).
    pub fn interfaz_hq(&mut self, nombre: &str, ancho: u32, alto: u32, generar: bool) -> Option<Texture2D> {
        if let Some((w, h, t)) = self.hq.get(nombre) {
            if *w == ancho && *h == alto {
                return Some(t.clone());
            }
        }
        if !generar || ancho == 0 || alto == 0 || ancho > 8192 || alto > 8192 {
            return None;
        }
        let img = self.pixeles_de(nombre)?;
        let px = crate::reescalar::reescalar(&img.px, img.ancho, img.alto, ancho, alto)?;
        let t = textura_rgba(ancho as u16, alto as u16, &px);
        t.set_filter(FilterMode::Nearest);
        self.hq.insert(nombre.to_string(), (ancho, alto, t.clone()));
        Some(t)
    }

    /// Fondo de las ventanas con el estilo medieval: el castillo de `Main.jpg` (la parte que
    /// tapa el mundo) suavizado, para que las letras se lean encima.
    pub fn fondo_ventanas(&mut self) -> Option<Texture2D> {
        if let Some(t) = &self.fondo_ventanas {
            return t.clone();
        }
        let t = self.pixeles_de("Main.jpg").and_then(|img| {
            let (x0, y0, w, h) = (14u32, 137u32, 544u32, 416u32);
            if img.ancho < x0 + w || img.alto < y0 + h {
                return None;
            }
            let mut px = Vec::with_capacity((w * h * 4) as usize);
            for y in y0..y0 + h {
                let i = ((y * img.ancho + x0) * 4) as usize;
                px.extend_from_slice(&img.px[i..i + (w * 4) as usize]);
            }
            let px = crate::reescalar::desenfocar(&px, w, h, 1.5)?;
            let t = textura_rgba(w as u16, h as u16, &px);
            t.set_filter(FilterMode::Linear);
            Some(t)
        });
        self.fondo_ventanas = Some(t.clone());
        t
    }

    /// Imagen que viene dentro del ejecutable (`assets/clasica/`): las que el cliente viejo
    /// guardaba en sus `.frx` (íconos de los modos, mapa del mundo).
    pub fn incrustada(&mut self, nombre: &str) -> Option<Texture2D> {
        let clave = format!("@{nombre}");
        if let Some(t) = self.interfaces.get(&clave) {
            return t.clone();
        }
        let bytes = bytes_incrustada(nombre);
        let t = ao_recursos::imagen::decodificar(bytes)
            .map(|img| {
                let t = textura_rgba(img.ancho as u16, img.alto as u16, &img.px);
                t.set_filter(FilterMode::Linear);
                t
            })
            .ok();
        self.interfaces.insert(clave, t.clone());
        t
    }

    /// Libera las texturas (al cambiar de mapa, si hay demasiadas cargadas).
    pub fn liberar_texturas_si_hace_falta(&mut self) {
        if self.texturas.len() > 1500 {
            self.texturas.clear();
        }
    }

    /// Dibuja el cuadro `cuadro` (desde 0) del gráfico `grh` con la esquina en (x, y), como
    /// `Device_Box_Textured_Render`. Si `centrar`, aplica el centrado de `Draw_Grh`
    /// (gráficos más anchos o altos que una baldosa se apoyan abajo y al centro).
    pub fn dibujar_grh(&mut self, grh: i32, cuadro: usize, x: f32, y: f32, color: Color, centrar: bool) {
        let Some(anim) = self.graficos.get(grh) else {
            return;
        };
        let (tw_anim, th_anim) = (anim.tile_ancho(), anim.tile_alto());
        let Some(g) = self.graficos.cuadro(grh, cuadro) else {
            return;
        };
        let (archivo, sx, sy, w, h) = (g.archivo, g.sx, g.sy, g.ancho, g.alto);
        let (mut x, mut y) = (x, y);
        if centrar {
            if tw_anim != 1.0 {
                x = x - (tw_anim * 16.0).floor() + 16.0;
            }
            if th_anim != 1.0 {
                y = y - (th_anim * 32.0).floor() + 32.0;
            }
        }
        let Some(t) = self.textura(archivo) else {
            return;
        };
        draw_texture_ex(
            &t,
            x.round(),
            y.round(),
            color,
            DrawTextureParams {
                source: Some(Rect::new(sx as f32, sy as f32, w as f32, h as f32)),
                ..Default::default()
            },
        );
    }

    /// Como [`Self::dibujar_grh`] pero con mezcla aditiva (`alpha_blend = True` de
    /// `Device_Box_Textured_Render`: `D3DBLEND_ONE`/`D3DBLEND_ONE`). Así se dibujan en VB6 las
    /// auras de armas/escudos/cuerpos (`plusGrh`) y los FX de los personajes: el fondo negro
    /// (y los tonos casi negros del borde del brillo) no tapa lo de abajo, sólo suma luz.
    pub fn dibujar_grh_aditivo(&mut self, grh: i32, cuadro: usize, x: f32, y: f32, color: Color, centrar: bool) {
        match self.aditivo.clone() {
            Some(m) => {
                gl_use_material(&m);
                self.dibujar_grh(grh, cuadro, x, y, color, centrar);
                gl_use_default_material();
            }
            None => self.dibujar_grh(grh, cuadro, x, y, color, centrar),
        }
    }

    /// Como [`Self::dibujar_grh`] pero escalado a `ancho`×`alto` (íconos del inventario,
    /// partículas con `resize`) y con rotación en radianes.
    #[allow(clippy::too_many_arguments)]
    pub fn dibujar_grh_escalado(
        &mut self,
        grh: i32,
        cuadro: usize,
        x: f32,
        y: f32,
        ancho: f32,
        alto: f32,
        color: Color,
        rotacion: f32,
    ) {
        let Some(g) = self.graficos.cuadro(grh, cuadro) else {
            return;
        };
        let (archivo, sx, sy, w, h) = (g.archivo, g.sx, g.sy, g.ancho, g.alto);
        let Some(t) = self.textura(archivo) else {
            return;
        };
        draw_texture_ex(
            &t,
            x,
            y,
            color,
            DrawTextureParams {
                source: Some(Rect::new(sx as f32, sy as f32, w as f32, h as f32)),
                dest_size: Some(vec2(ancho, alto)),
                rotation: rotacion,
                ..Default::default()
            },
        );
    }

    /// Cantidad de cuadros de un gráfico (1 si es simple, 0 si no existe).
    pub fn cuadros(&self, grh: i32) -> usize {
        self.graficos.get(grh).map(|g| g.frames.len()).unwrap_or(0)
    }

    /// Rectángulo (x, y, ancho, alto) que ocupa un gráfico dibujado con
    /// [`Self::dibujar_grh`] en (x, y).
    pub fn rect_grh(&self, grh: i32, x: f32, y: f32, centrar: bool) -> Option<(f32, f32, f32, f32)> {
        let anim = self.graficos.get(grh)?;
        let (mut x, mut y) = (x, y);
        if centrar {
            if anim.tile_ancho() != 1.0 {
                x = x - (anim.tile_ancho() * 16.0).floor() + 16.0;
            }
            if anim.tile_alto() != 1.0 {
                y = y - (anim.tile_alto() * 32.0).floor() + 32.0;
            }
        }
        Some((x, y, anim.ancho as f32, anim.alto as f32))
    }

    /// Tamaño en píxeles de un gráfico.
    pub fn tamano(&self, grh: i32) -> (f32, f32) {
        self.graficos
            .get(grh)
            .map(|g| (g.ancho as f32, g.alto as f32))
            .unwrap_or((0.0, 0.0))
    }
}

/// Estado de animación de un gráfico (`Grh` del VB6: `FrameCounter`, `Started`, `Loops`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Anim {
    pub grh: i32,
    /// Contador de cuadro, desde 1 como en el VB6.
    pub cuadro: f32,
    pub iniciada: bool,
    /// -1 = infinito.
    pub vueltas: i32,
}

impl Anim {
    /// `InitGrh` con `Started = 2` (arranca sola si tiene varios cuadros).
    pub fn nueva(r: &Recursos, grh: i32) -> Anim {
        let n = r.cuadros(grh);
        Anim {
            grh,
            cuadro: 1.0,
            iniciada: n > 1,
            vueltas: if n > 1 { -1 } else { 0 },
        }
    }

    /// `InitGrh` con `Started = 0` (cuerpos, cabezas, armas: se animan al caminar).
    pub fn quieta(grh: i32) -> Anim {
        Anim {
            grh,
            cuadro: 1.0,
            iniciada: false,
            vueltas: 0,
        }
    }

    /// Avanza como `Draw_Grh` con `Animate = 1`: `FrameCounter += ticks * 0.5`.
    pub fn avanzar(&mut self, r: &Recursos, ms: f32) {
        if !self.iniciada {
            return;
        }
        let n = r.cuadros(self.grh) as f32;
        if n <= 0.0 {
            return;
        }
        self.cuadro += ms * VELOCIDAD_BASE * 0.5;
        if self.cuadro > n {
            self.cuadro = 1.0 + (self.cuadro % n).floor();
            if self.vueltas != -1 {
                if self.vueltas > 0 {
                    self.vueltas -= 1;
                } else {
                    self.iniciada = false;
                }
            }
        }
    }

    /// Índice de cuadro (desde 0) para dibujar.
    pub fn indice(&self) -> usize {
        (self.cuadro.floor() as usize).saturating_sub(1)
    }
}

/// Nombres de las imágenes incrustadas (ver [`Recursos::incrustada`]).
#[cfg(test)]
const INCRUSTADAS: [&str; 14] = [
    "modocombate",
    "nomodocombate",
    "modoseguro",
    "nomodoseguro",
    "modorol",
    "nomodorol",
    "mapa-superficie",
    "mapa-inframundo",
    "conectar",
    "cuenta",
    "creapj",
    "panel-madera",
    "menu",
    "estisticas",
];

/// C-195: imágenes de `Interfaces/` con el nombre del juego dibujado, que se reemplazan por las
/// incrustadas (con [`crate::app::NOMBRE_JUEGO`], hechas con
/// `assets/clasica/logo/rehacer_logo.py`). Las de `Interfaces/` no se tocan: el cliente viejo
/// las sigue usando.
pub fn reemplazo_incrustado(nombre: &str) -> Option<&'static str> {
    match nombre.to_ascii_lowercase().as_str() {
        "conectar.jpg" => Some("conectar"),
        "cuenta.jpg" => Some("cuenta"),
        "creapj.jpg" => Some("creapj"),
        // C-197: la pestaña Menú con el botón Familiar y Estadísticas sin la caja del familiar
        // (`assets/clasica/logo/menu_familiar.py`).
        "menu.jpg" => Some("menu"),
        "estisticas.jpg" => Some("estisticas"),
        _ => None,
    }
}

fn bytes_incrustada(nombre: &str) -> &'static [u8] {
    match nombre {
        "modocombate" => include_bytes!("../assets/clasica/modocombate.bmp"),
        "nomodocombate" => include_bytes!("../assets/clasica/nomodocombate.bmp"),
        "modoseguro" => include_bytes!("../assets/clasica/modoseguro.bmp"),
        "nomodoseguro" => include_bytes!("../assets/clasica/nomodoseguro.bmp"),
        "modorol" => include_bytes!("../assets/clasica/modorol.bmp"),
        "nomodorol" => include_bytes!("../assets/clasica/nomodorol.bmp"),
        "mapa-superficie" => include_bytes!("../assets/clasica/mapa-superficie.bmp"),
        "mapa-inframundo" => include_bytes!("../assets/clasica/mapa-inframundo.bmp"),
        // C-195: los fondos con el logo del juego (ver [`reemplazo_incrustado`]).
        "conectar" => include_bytes!("../assets/clasica/conectar.jpg"),
        "cuenta" => include_bytes!("../assets/clasica/cuenta.jpg"),
        "creapj" => include_bytes!("../assets/clasica/creapj.jpg"),
        // C-195: las tablas de madera del panel oscuro (`assets/clasica/logo/madera.py`).
        "panel-madera" => include_bytes!("../assets/clasica/panel-madera.jpg"),
        // C-197: ver [`reemplazo_incrustado`].
        "menu" => include_bytes!("../assets/clasica/menu.jpg"),
        "estisticas" => include_bytes!("../assets/clasica/estisticas.jpg"),
        _ => &[],
    }
}

#[cfg(test)]
mod tests_mezcla {
    /// Lo que hace `FRAG_ADITIVO` + `BlendState(One, One)` con un píxel (0..=1).
    fn aditivo(fondo: [f32; 3], tex: [f32; 4], color: [f32; 4]) -> [f32; 3] {
        let a = tex[3] * color[3];
        std::array::from_fn(|i| (fondo[i] + tex[i] * color[i] * a).min(1.0))
    }

    /// Mezcla normal de macroquad (`SrcAlpha`, `OneMinusSrcAlpha`).
    fn normal(fondo: [f32; 3], tex: [f32; 4], color: [f32; 4]) -> [f32; 3] {
        let a = tex[3] * color[3];
        std::array::from_fn(|i| tex[i] * color[i] * a + fondo[i] * (1.0 - a))
    }

    fn cerca(a: [f32; 3], b: [f32; 3], tol: f32) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol)
    }

    /// El fondo casi negro de un aura (no es negro puro, así que el color key no lo vuelve
    /// transparente) con mezcla normal tapa el suelo con un recuadro oscuro; con la aditiva de
    /// VB6 apenas suma luz y lo de abajo se sigue viendo. El negro puro (alfa 0 por el color
    /// key) no suma nada.
    #[test]
    fn fondo_oscuro_del_aura_no_tapa_con_mezcla_aditiva() {
        let pasto = [0.25, 0.45, 0.15];
        let rojo = [1.0, 0.2, 0.0, 1.0];
        let casi_negro = [0.03, 0.02, 0.02, 1.0];
        assert!(!cerca(normal(pasto, casi_negro, rojo), pasto, 0.1), "con mezcla normal tapa");
        assert!(cerca(aditivo(pasto, casi_negro, rojo), pasto, 0.04), "con aditiva casi no cambia");
        let negro_key = [0.0, 0.0, 0.0, 0.0];
        assert_eq!(aditivo(pasto, negro_key, rojo), pasto);
        // El espiral sí se ve (suma rojo).
        let espiral = [0.9, 0.6, 0.6, 1.0];
        let r = aditivo(pasto, espiral, rojo);
        assert!(r[0] > 0.9 && r[1] >= pasto[1]);
    }
}

#[cfg(test)]
mod tests_incrustadas {
    use super::*;

    /// Las imágenes de la interfaz clásica que van dentro del ejecutable se pueden leer.
    #[test]
    fn incrustadas_se_decodifican() {
        for n in INCRUSTADAS {
            let img = ao_recursos::imagen::decodificar(bytes_incrustada(n)).unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(img.ancho > 0 && img.alto > 0, "{n}");
        }
        assert!(bytes_incrustada("otra").is_empty());
        // Los fondos con el logo reemplazan a los de `Interfaces/` y miden lo mismo (800×600).
        for n in ["conectar.jpg", "Cuenta.JPG", "creapj.jpg"] {
            let img = ao_recursos::imagen::decodificar(bytes_incrustada(reemplazo_incrustado(n).unwrap())).unwrap();
            assert_eq!((img.ancho, img.alto), (800, 600), "{n}");
        }
        assert_eq!(reemplazo_incrustado("Main.jpg"), None);
    }
}
