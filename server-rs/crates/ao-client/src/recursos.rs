//! Recursos del juego cargados para dibujar: índices (`ao-recursos`), texturas de
//! `Graficos/*.bmp` (se cargan la primera vez que se usan), imágenes de `Interfaces/` y fuentes.

use ao_recursos::aspectos::{de_16_bits, Puesto};
use ao_recursos::indices::{self, Cabeza, Cuerpo, Fx, Graficos, Stream};
use ao_recursos::tinte;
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
    /// Los de `cascos.ind`, `armas.dat` y `escudos.dat` y, desde el 1001, los de los aspectos de la tienda (D-596, D-631).
    pub cascos: Vec<[i32; 4]>,
    pub armas: Vec<[i32; 4]>,
    pub escudos: Vec<[i32; 4]>,
    /// El brillo de los aspectos de armas, por animación.
    pub brillos_arma: HashMap<i16, ao_recursos::aspectos::Brillo>,
    /// D-642: a qué altura queda la silla de cada montura sin jinete, mirando al norte, este, sur y oeste.
    pub sillas: HashMap<i16, [i16; 4]>,
    pub fxs: Vec<Fx>,
    pub streams: Vec<Stream>,
    /// C-206: dónde quedó cada `Graficos/<n>.bmp` (índice `n`; `None` = todavía no se cargó,
    /// `Some(None)` = no existe o no se pudo leer).
    texturas: Vec<Option<Option<Lugar>>>,
    /// D-609: los que se pidieron de otro color.
    tenidos: HashMap<(u32, u8), Option<Lugar>>,
    /// Qué parte de cada skin cambia de color (D-630).
    tintes: tinte::Zonas,
    /// Cuántos gráficos hay cargados (para [`Self::liberar_texturas_si_hace_falta`]).
    cargadas: usize,
    /// C-206: hojas grandes donde se juntan los gráficos chicos (ver [`Atlas`]).
    hojas: Vec<(Texture2D, Atlas)>,
    /// C-206: qué píxeles de cada `Graficos/<n>.bmp` no son transparentes (para saber si un
    /// techo o un árbol tapa el nombre de un personaje, ver [`Self::opaco`]).
    mascaras: Vec<Option<Mascara>>,
    /// C-213: decodifica en otro hilo los gráficos del mapa antes de que se vean.
    adelantos: Option<Adelantos>,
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
    /// Suma luz de un solo color con la forma del dibujo: el brillo de los aspectos de armas (D-596).
    pub silueta: Option<Material>,
    /// D-638: los dibujos de los efectos de fondo de las skins, desde la primera vez que se ven.
    efectos: Option<std::rc::Rc<crate::efectos::Hoja>>,
    /// C-251: las caras hechas con una foto.
    pub caras: crate::caras::Caras,
}

/// C-213: hilo que lee y decodifica `Graficos/<n>.bmp`; subirlo a la placa de video (rápido)
/// queda para el hilo del juego.
struct Adelantos {
    pedir: std::sync::mpsc::Sender<u32>,
    listos: std::sync::mpsc::Receiver<(u32, Option<ao_recursos::imagen::Rgba>)>,
    /// Pedidos sin recibir.
    en_vuelo: usize,
}

impl Adelantos {
    fn nuevo(dir: &Path) -> Option<Adelantos> {
        let (pedir, pedidos) = std::sync::mpsc::channel::<u32>();
        let (listo, listos) = std::sync::mpsc::channel();
        let dir = dir.to_path_buf();
        std::thread::Builder::new()
            .name("graficos".into())
            .spawn(move || {
                // Termina solo cuando se cierra el cliente (se corta el canal).
                for n in pedidos {
                    let img = leer(&dir, &format!("Graficos/{n}.bmp"))
                        .and_then(|b| ao_recursos::imagen::decodificar_con_negro_transparente(&b))
                        .ok();
                    if listo.send((n, img)).is_err() {
                        break;
                    }
                }
            })
            .ok()?;
        Some(Adelantos { pedir, listos, en_vuelo: 0 })
    }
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

const FRAG_SILUETA: &str = r#"#version 100
varying lowp vec4 color;
varying lowp vec2 uv;
uniform sampler2D Texture;
void main() {
    lowp float a = step(0.5, texture2D(Texture, uv).a) * color.a;
    gl_FragColor = vec4(color.rgb * a, a);
}"#;

/// Cuánto se corre un gráfico más ancho o más alto que una baldosa: se apoya abajo y al centro (`Draw_Grh`).
pub fn centrado(g: &indices::GrhData) -> (f32, f32) {
    let (tw, th) = (g.tile_ancho(), g.tile_alto());
    (if tw != 1.0 { 16.0 - (tw * 16.0).floor() } else { 0.0 }, if th != 1.0 { 32.0 - (th * 32.0).floor() } else { 0.0 })
}

/// Un material que suma luz.
fn material_que_suma(fragment: &str) -> Option<Material> {
    let pipeline_params =
        PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::One, BlendFactor::One)), ..Default::default() };
    load_material(ShaderSource::Glsl { vertex: VERT_ADITIVO, fragment }, MaterialParams { pipeline_params, ..Default::default() })
        .map_err(|e| crate::registro::error(&format!("material aditivo: {e}")))
        .ok()
}

impl Recursos {
    pub fn cargar(dir: &Path) -> Result<Recursos, String> {
        let mut graficos = Graficos::leer(&leer(dir, "Init/graficos.ind")?);
        if let Ok(b) = leer(dir, "Init/minimap.dat") {
            graficos.leer_minimapa(&b);
        }
        let mut cuerpos = indices::leer_cuerpos(&leer(dir, "Init/personajes.ind")?);
        let cabezas = indices::leer_cabezas(&leer(dir, "Init/cabezas.ind")?);
        let fxs = indices::leer_fxs(&leer(dir, "Init/fxs.ind").unwrap_or_default());
        let texto = |rel: &str| ao_recursos::recursos::leer_texto(&ao_recursos::buscar(dir, rel));
        let anims = |rel, pref, total| de_16_bits(indices::leer_anims_dat(&texto(rel), pref, total));
        let mut puesto = Puesto {
            armas: anims("Init/armas.dat", "ARMA", "NumArmas"),
            escudos: anims("Init/escudos.dat", "ESC", "NumEscudos"),
            cascos: de_16_bits(indices::leer_cabezas(&leer(dir, "Init/cascos.ind").unwrap_or_default())),
        };
        // Sin estos archivos se juega igual: no se ven los aspectos, y la ropa es la de `personajes.ind`.
        let (mut brillos_arma, mut sillas) = (HashMap::new(), HashMap::new());
        for (lista, en_el_cliente) in ao_recursos::aspectos::LISTAS {
            match ao_recursos::aspectos::leer(lista, &texto(en_el_cliente)) {
                Ok(a) => {
                    a.sumar(&mut graficos, &mut cuerpos, &mut puesto);
                    brillos_arma.extend(a.brillos);
                    sillas.extend(a.sillas);
                }
                Err(e) => crate::registro::error(&e),
            }
        }
        // Sin esto se juega igual: las skins se ven todas del color en que se dibujaron.
        let tintes = tinte::Zonas::leer(&texto(tinte::LISTA.1)).unwrap_or_else(|e| {
            crate::registro::error(&e);
            Default::default()
        });
        let Puesto { armas, escudos, cascos } = puesto;
        let streams = indices::leer_streams(&texto("Init/particulas.ini"));
        let fuente = load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans.ttf"))
            .map_err(|e| format!("fuente: {e}"))?;
        let fuente_negrita =
            load_ttf_font_from_bytes(include_bytes!("../assets/DejaVuSans-Bold.ttf"))
                .map_err(|e| format!("fuente: {e}"))?;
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
            brillos_arma,
            sillas,
            efectos: None,
            escudos,
            fxs,
            streams,
            texturas: Vec::new(),
            tenidos: HashMap::new(),
            tintes,
            cargadas: 0,
            hojas: Vec::new(),
            mascaras: Vec::new(),
            interfaces: HashMap::new(),
            pixeles: HashMap::new(),
            adelantos: None,
            hq: HashMap::new(),
            fondo_ventanas: None,
            fuente,
            fuente_negrita,
            aditivo: material_que_suma(FRAG_ADITIVO),
            silueta: material_que_suma(FRAG_SILUETA),
            caras: Default::default(),
        })
    }

    /// Dónde está `Graficos/<n>.bmp` (negro transparente): en una hoja del atlas o en una
    /// textura propia si es grande. `None` si no existe o no se puede leer. La primera vez lo
    /// decodifica y lo sube a la placa de video.
    fn lugar(&mut self, n: u32) -> Option<Lugar> {
        if let Some(Some(l)) = self.texturas.get(n as usize) {
            return l.clone();
        }
        let l = match leer(&self.dir, &format!("Graficos/{n}.bmp"))
            .and_then(|b| ao_recursos::imagen::decodificar_con_negro_transparente(&b))
        {
            Ok(img) => Some(img),
            Err(e) => {
                crate::registro::error(&format!("gráfico {n}: {e}"));
                None
            }
        };
        self.guardar(n, l)
    }

    /// Sube un gráfico decodificado (o anota que no existe) y arma su máscara.
    fn guardar(&mut self, n: u32, img: Option<ao_recursos::imagen::Rgba>) -> Option<Lugar> {
        let l = img.map(|img| {
            self.anotar_mascara(n, &img);
            self.subir(img.ancho, img.alto, &img.px)
        });
        let i = n as usize;
        if self.texturas.len() <= i {
            self.texturas.resize(i + 1, None);
        }
        self.texturas[i] = Some(l.clone());
        self.cargadas += 1;
        l
    }

    fn anotar_mascara(&mut self, n: u32, img: &ao_recursos::imagen::Rgba) {
        let i = n as usize;
        if self.mascaras.len() <= i {
            self.mascaras.resize(i + 1, None);
        }
        self.mascaras[i] = Some(Mascara::de_rgba(img.ancho, img.alto, &img.px));
    }

    /// El `archivo` del gráfico `grh`, del color que diga el número (D-609).
    fn lugar_de(&mut self, grh: i32, archivo: u32) -> Option<Lugar> {
        let color = tinte::partir(grh).1;
        if color == 0 {
            return self.lugar(archivo);
        }
        if let Some(l) = self.tenidos.get(&(archivo, color)) {
            return l.clone();
        }
        let img = leer(&self.dir, &format!("Graficos/{archivo}.bmp")).and_then(|b| ao_recursos::imagen::decodificar_con_negro_transparente(&b));
        let l = img.ok().map(|mut img| {
            self.anotar_mascara(archivo, &img);
            self.tintes.tenir(archivo, img.ancho, &mut img.px, color);
            self.subir(img.ancho, img.alto, &img.px)
        });
        self.tenidos.insert((archivo, color), l.clone());
        self.cargadas += 1;
        l
    }

    /// D-596: el brillo del aspecto que lleva en el arma, del color del aspecto (D-609).
    pub fn brillo_del_arma(&self, v: &crate::mundo::Vista) -> Option<ao_recursos::aspectos::Brillo> {
        let b = self.brillos_arma.get(&v.arma).copied()?;
        let color = (v.tintes[1] as usize).checked_sub(1).and_then(|i| tinte::COLORES.get(i));
        Some(color.map_or(b, |&rgb| ao_recursos::aspectos::Brillo { rgb, ..b }))
    }

    pub fn hoja_efectos(&mut self) -> std::rc::Rc<crate::efectos::Hoja> {
        self.efectos.get_or_insert_with(|| std::rc::Rc::new(crate::efectos::Hoja::nueva())).clone()
    }

    /// ¿Ya se cargó (o se sabe que no existe) `Graficos/<n>.bmp`?
    pub fn cargado(&self, n: u32) -> bool {
        matches!(self.texturas.get(n as usize), Some(Some(_)))
    }

    /// C-213: guarda un gráfico adelantado (como mucho uno por cuadro) y dice si se puede pedir
    /// otro.
    pub fn recibir_adelanto(&mut self) -> bool {
        if self.adelantos.is_none() {
            self.adelantos = Adelantos::nuevo(&self.dir);
        }
        let Some(a) = &mut self.adelantos else { return false };
        let listo = a.listos.try_recv().ok();
        if listo.is_some() {
            a.en_vuelo = a.en_vuelo.saturating_sub(1);
        }
        let libre = a.en_vuelo < 2;
        if let Some((n, Some(img))) = listo {
            // Los que no se pudieron leer se anotan (y registran) recién si se ven.
            if !self.cargado(n) {
                self.guardar(n, Some(img));
            }
        }
        libre
    }

    /// C-213: pide decodificar `Graficos/<n>.bmp` en el otro hilo.
    pub fn adelantar(&mut self, n: u32) {
        if let Some(a) = &mut self.adelantos {
            if a.pedir.send(n).is_ok() {
                a.en_vuelo += 1;
            }
        }
    }

    /// C-206: sube una imagen a una hoja del atlas (con un borde de 1 píxel que repite el de
    /// la imagen, para que al estirarla no se cuele lo de al lado) o, si es grande o las hojas
    /// están llenas, a una textura propia como antes.
    fn subir(&mut self, ancho: u32, alto: u32, px: &[u8]) -> Lugar {
        let propia = |px: &[u8]| {
            let t = textura_rgba(ancho as u16, alto as u16, px);
            t.set_filter(FilterMode::Nearest);
            Lugar {
                tex: t,
                x: 0.0,
                y: 0.0,
            }
        };
        // `COVERAO_SIN_ATLAS`: como antes, una textura por archivo (para comparar).
        static SIN_ATLAS: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let sin_atlas = *SIN_ATLAS.get_or_init(|| std::env::var_os("COVERAO_SIN_ATLAS").is_some());
        if sin_atlas || ancho > ATLAS_MAX_LADO || alto > ATLAS_MAX_LADO || ancho == 0 || alto == 0 {
            return propia(px);
        }
        let (w, h) = (ancho + 2, alto + 2);
        let mut sitio = None;
        for (k, (_, a)) in self.hojas.iter_mut().enumerate() {
            if let Some(p) = a.ubicar(w, h) {
                sitio = Some((k, p));
                break;
            }
        }
        if sitio.is_none() && self.hojas.len() < ATLAS_MAX_HOJAS {
            let t = textura_rgba(
                ATLAS_LADO as u16,
                ATLAS_LADO as u16,
                &vec![0u8; (ATLAS_LADO * ATLAS_LADO * 4) as usize],
            );
            t.set_filter(FilterMode::Nearest);
            let mut a = Atlas::new(ATLAS_LADO);
            let p = a.ubicar(w, h);
            self.hojas.push((t, a));
            sitio = p.map(|p| (self.hojas.len() - 1, p));
        }
        let Some((k, (x, y))) = sitio else {
            return propia(px);
        };
        let img = Image {
            bytes: con_borde(ancho, alto, px),
            width: w as u16,
            height: h as u16,
        };
        let tex = self.hojas[k].0.clone();
        tex.update_part(&img, x as i32, y as i32, w as i32, h as i32);
        Lugar {
            tex,
            x: (x + 1) as f32,
            y: (y + 1) as f32,
        }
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
        let img = if let Some(n) = clave
            .strip_prefix('@')
            .or_else(|| reemplazo_incrustado(clave))
        {
            ao_recursos::imagen::decodificar(bytes_incrustada(n)).ok()
        } else {
            leer(&self.dir, &format!("Interfaces/{clave}"))
                .and_then(|b| ao_recursos::imagen::decodificar(&b))
                .ok()
        };
        let img = img.map(std::rc::Rc::new);
        self.pixeles.insert(clave.to_string(), img.clone());
        img
    }

    /// La imagen `nombre` de `Interfaces/` (o `@nombre` para una incrustada) reescalada con
    /// Lanczos a `ancho`×`alto` píxeles físicos, para dibujarla 1:1 sin el borroneo del filtro
    /// lineal al agrandar. Si `generar` es `false` sólo devuelve la que ya esté hecha a ese
    /// tamaño (mientras se arrastra el borde de la ventana no se recalcula en cada cuadro).
    pub fn interfaz_hq(
        &mut self,
        nombre: &str,
        ancho: u32,
        alto: u32,
        generar: bool,
    ) -> Option<Texture2D> {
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
        let t = textura_incrustada(nombre);
        self.interfaces.insert(clave, t.clone());
        t
    }

    /// Libera las texturas (al cambiar de mapa, si hay demasiadas cargadas).
    pub fn liberar_texturas_si_hace_falta(&mut self) {
        self.caras.liberar_si_hace_falta();
        // C-213: eran 1500; como ahora se cargan los de todo el mapa, se llega antes.
        if self.cargadas > 1000 {
            self.texturas.clear();
            self.tenidos.clear();
            self.hojas.clear();
            self.mascaras.clear();
            self.cargadas = 0;
        }
    }

    /// Dibuja el cuadro `cuadro` (desde 0) del gráfico `grh` con la esquina en (x, y), como
    /// `Device_Box_Textured_Render`. Si `centrar`, aplica el centrado de `Draw_Grh`
    /// (gráficos más anchos o altos que una baldosa se apoyan abajo y al centro).
    pub fn dibujar_grh(
        &mut self,
        grh: i32,
        cuadro: usize,
        x: f32,
        y: f32,
        color: Color,
        centrar: bool,
    ) {
        let Some(anim) = self.graficos.get(grh) else {
            return;
        };
        let (dx, dy) = if centrar { centrado(anim) } else { (0.0, 0.0) };
        let (x, y) = (x + dx, y + dy);
        let Some(g) = self.graficos.cuadro(grh, cuadro) else {
            return;
        };
        let (archivo, sx, sy, w, h) = (g.archivo, g.sx, g.sy, g.ancho, g.alto);
        let Some(l) = self.lugar_de(grh, archivo) else {
            return;
        };
        draw_texture_ex(
            &l.tex,
            x.round(),
            y.round(),
            color,
            DrawTextureParams {
                source: Some(Rect::new(
                    l.x + sx as f32,
                    l.y + sy as f32,
                    w as f32,
                    h as f32,
                )),
                ..Default::default()
            },
        );
    }

    /// Las `filas` (desde cuál y cuántas) de un gráfico, cada una donde iría con el gráfico entero en (x, y), agrandado `e` veces.
    pub fn dibujar_filas(&mut self, grh: i32, cuadro: usize, (desde, n): (u16, u16), (x, y): (f32, f32), e: f32, color: Color) {
        let Some(g) = self.graficos.cuadro(grh, cuadro) else { return };
        let (archivo, sx, sy, w, n) = (g.archivo, g.sx, g.sy, g.ancho as f32, n.min(g.alto.saturating_sub(desde)) as f32);
        let Some(l) = self.lugar_de(grh, archivo) else { return };
        let source = Some(Rect::new(l.x + sx as f32, l.y + (sy + desde) as f32, w, n));
        draw_texture_ex(&l.tex, x, y + desde as f32 * e, color, DrawTextureParams { source, dest_size: Some(vec2(w * e, n * e)), ..Default::default() });
    }

    /// C-251: la cabeza de una cara propia mirando a `lado` (0 a 3), donde iría un `Grh` de cabeza.
    pub fn dibujar_cabeza_propia(&self, id: i32, lado: usize, x: f32, y: f32, escala: f32, color: Color) {
        let Some(t) = self.caras.dibujo(id, ao_protocol::cara::CABEZA) else { return };
        let l = ao_protocol::cara::LADO_CABEZA as f32;
        let p = DrawTextureParams { source: Some(Rect::new(lado as f32 * l, 0.0, l, l)), dest_size: Some(vec2(l * escala, l * escala)), ..Default::default() };
        draw_texture_ex(t, x, y, color, p);
    }

    /// Como [`Self::dibujar_grh`] pero con mezcla aditiva (`alpha_blend = True` de
    /// `Device_Box_Textured_Render`: `D3DBLEND_ONE`/`D3DBLEND_ONE`). Así se dibujan en VB6 las
    /// auras de armas/escudos/cuerpos (`plusGrh`) y los FX de los personajes: el fondo negro
    /// (y los tonos casi negros del borde del brillo) no tapa lo de abajo, sólo suma luz.
    pub fn dibujar_grh_aditivo(
        &mut self,
        grh: i32,
        cuadro: usize,
        x: f32,
        y: f32,
        color: Color,
        centrar: bool,
    ) {
        match self.aditivo.clone() {
            Some(m) => {
                gl_use_material(&m);
                self.dibujar_grh(grh, cuadro, x, y, color, centrar);
                gl_use_default_material();
            }
            None => self.dibujar_grh(grh, cuadro, x, y, color, centrar),
        }
    }

    /// D-596: la forma del cuadro, de un solo color y sumando luz, con la esquina en (x, y) y a `e` por píxel. Cada
    /// capa: el corrimiento, las filas del dibujo que se ven y el color.
    pub fn dibujar_siluetas(&mut self, (grh, cuadro): (i32, usize), (x, y): (f32, f32), e: f32, capas: impl Iterator<Item = (Vec2, std::ops::Range<u16>, Color)>) {
        let (Some(m), Some(g)) = (self.silueta.clone(), self.graficos.cuadro(grh, cuadro).cloned()) else { return };
        let Some(l) = self.lugar_de(grh, g.archivo) else { return };
        gl_use_material(&m);
        for (corre, filas, color) in capas {
            let (de, hasta) = (filas.start.min(g.alto) as f32, filas.end.min(g.alto) as f32);
            if hasta > de {
                let p = DrawTextureParams {
                    source: Some(Rect::new(l.x + g.sx as f32, l.y + g.sy as f32 + de, g.ancho as f32, hasta - de)),
                    dest_size: Some(vec2(g.ancho as f32, hasta - de) * e),
                    ..Default::default()
                };
                draw_texture_ex(&l.tex, x + corre.x * e, y + (corre.y + de) * e, color, p);
            }
        }
        gl_use_default_material();
    }

    /// Los píxeles del cuadro que tienen dibujo. Vacío si todavía no se cargó.
    pub fn puntos_dibujados(&self, grh: i32, cuadro: usize) -> Vec<(u32, u32)> {
        let Some(g) = self.graficos.cuadro(grh, cuadro) else { return Vec::new() };
        let Some(Some(m)) = self.mascaras.get(g.archivo as usize) else { return Vec::new() };
        let (ancho, alto) = (g.ancho as u32, g.alto as u32);
        (0..alto).flat_map(|y| (0..ancho).map(move |x| (x, y))).filter(|&(x, y)| m.opaco(g.sx as u32 + x, g.sy as u32 + y)).collect()
    }

    /// Varios con mezcla aditiva, uno tras otro: dibujo, centro, escala, giro y color.
    pub fn dibujar_aditivos(&mut self, capas: impl Iterator<Item = (i32, f32, f32, f32, f32, Color)>) {
        let material = self.aditivo.clone();
        if let Some(m) = &material {
            gl_use_material(m);
        }
        for (grh, cx, cy, escala, giro, color) in capas {
            let Some(g) = self.graficos.cuadro(grh, 0) else { continue };
            let (w, h) = (g.ancho as f32 * escala, g.alto as f32 * escala);
            self.dibujar_grh_escalado(grh, 0, cx - w / 2.0, cy - h / 2.0, w, h, color, giro);
        }
        if material.is_some() {
            gl_use_default_material();
        }
    }

    /// Varios gráficos con un color por esquina (arriba a la izquierda y en el sentido del reloj), como los vértices de
    /// `Device_Box_Textured_Render`.
    pub fn dibujar_cuadros(&mut self, cuadros: &[Cuadro], colores: [Color; 4]) {
        /// Los que entran en un pedido de macroquad.
        const JUNTOS: usize = 512;
        let mut m = Mesh { vertices: Vec::new(), indices: Vec::new(), texture: None };
        for c in cuadros {
            let Some(g) = self.graficos.cuadro(c.grh, c.cuadro).cloned() else { continue };
            let Some(l) = self.lugar(g.archivo) else { continue };
            if m.texture.as_ref() != Some(&l.tex) || m.vertices.len() >= JUNTOS * 4 {
                draw_mesh(&m);
                m.vertices.clear();
                m.indices.clear();
            }
            let (sx, sy) = (l.x + g.sx as f32, l.y + g.sy as f32);
            let (tw, th) = (l.tex.width(), l.tex.height());
            let (medio, gira) = (c.en.center(), Vec2::from_angle(c.giro));
            let n = m.vertices.len() as u16;
            for (k, (a, b)) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].into_iter().enumerate() {
                let p = medio + gira.rotate(vec2((a - 0.5) * c.en.w, (b - 0.5) * c.en.h));
                m.vertices.push(Vertex::new(p.x, p.y, 0.0, (sx + a * g.ancho as f32) / tw, (sy + b * g.alto as f32) / th, colores[k]));
            }
            m.indices.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
            m.texture = Some(l.tex);
        }
        draw_mesh(&m);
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
        let Some(l) = self.lugar_de(grh, archivo) else {
            return;
        };
        draw_texture_ex(
            &l.tex,
            x,
            y,
            color,
            DrawTextureParams {
                source: Some(Rect::new(
                    l.x + sx as f32,
                    l.y + sy as f32,
                    w as f32,
                    h as f32,
                )),
                dest_size: Some(vec2(ancho, alto)),
                rotation: rotacion,
                ..Default::default()
            },
        );
    }

    /// C-206: ¿el gráfico `grh` (cuadro `cuadro`) dibujado con [`Self::dibujar_grh`] en
    /// (x, y), centrado, tapa el punto `punto` con un píxel no transparente? (`false` si el
    /// gráfico todavía no se cargó).
    pub fn opaco(&self, grh: i32, cuadro: usize, x: f32, y: f32, punto: (f32, f32)) -> bool {
        let Some(anim) = self.graficos.get(grh) else {
            return false;
        };
        let (dx, dy) = centrado(anim);
        let (x, y) = (x + dx, y + dy);
        let Some(g) = self.graficos.cuadro(grh, cuadro) else {
            return false;
        };
        let lx = (punto.0 - x.round()).floor();
        let ly = (punto.1 - y.round()).floor();
        if lx < 0.0 || ly < 0.0 || lx >= g.ancho as f32 || ly >= g.alto as f32 {
            return false;
        }
        match self.mascaras.get(g.archivo as usize) {
            Some(Some(m)) => m.opaco(g.sx as u32 + lx as u32, g.sy as u32 + ly as u32),
            _ => false,
        }
    }

    /// Cantidad de cuadros de un gráfico (1 si es simple, 0 si no existe).
    pub fn cuadros(&self, grh: i32) -> usize {
        self.graficos.get(grh).map(|g| g.frames.len()).unwrap_or(0)
    }

    /// Rectángulo (x, y, ancho, alto) que ocupa un gráfico dibujado con
    /// [`Self::dibujar_grh`] en (x, y).
    pub fn rect_grh(
        &self,
        grh: i32,
        x: f32,
        y: f32,
        centrar: bool,
    ) -> Option<(f32, f32, f32, f32)> {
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

/// C-206: dónde se dibuja un gráfico de `Graficos/`: la textura (una hoja del atlas o la suya
/// propia) y la esquina de la imagen adentro.
#[derive(Clone)]
struct Lugar {
    tex: Texture2D,
    x: f32,
    y: f32,
}

/// C-206: un bit por píxel de una imagen: 1 si no es transparente.
#[derive(Clone)]
pub struct Mascara {
    ancho: u32,
    alto: u32,
    bits: Vec<u64>,
}

impl Mascara {
    pub fn de_rgba(ancho: u32, alto: u32, px: &[u8]) -> Mascara {
        let mut bits = vec![0u64; (ancho as usize * alto as usize).div_ceil(64)];
        for (i, p) in px.chunks_exact(4).enumerate().take(ancho as usize * alto as usize) {
            if p[3] != 0 {
                bits[i / 64] |= 1 << (i % 64);
            }
        }
        Mascara { ancho, alto, bits }
    }

    pub fn opaco(&self, x: u32, y: u32) -> bool {
        if x >= self.ancho || y >= self.alto {
            return false;
        }
        let i = (y * self.ancho + x) as usize;
        self.bits[i / 64] & (1 << (i % 64)) != 0
    }
}

/// Lado de las hojas del atlas (4096: cualquier placa de video de PC lo acepta).
const ATLAS_LADO: u32 = 4096;
/// Las imágenes más grandes que esto van en una textura propia.
const ATLAS_MAX_LADO: u32 = 1024;
/// Como mucho estas hojas (64 MB cada una); después, texturas propias como antes.
const ATLAS_MAX_HOJAS: usize = 6;

/// C-206: reparto de una hoja del atlas en estantes (filas de alto fijo que se llenan de
/// izquierda a derecha). Los gráficos son casi todos cuadrados de 32 a 1024, así que se pierde
/// poco. Antes cada `Graficos/<n>.bmp` era una textura aparte y macroquad cortaba la tanda de
/// dibujo cada vez que cambiaba (casi en cada baldosa y en cada parte de cada personaje):
/// cientos de llamadas de dibujo por cuadro. Con las imágenes juntas en pocas hojas el mundo
/// entero sale en unas pocas.
#[derive(Debug, Clone, PartialEq)]
pub struct Atlas {
    lado: u32,
    /// (y, alto, x libre) de cada estante.
    estantes: Vec<(u32, u32, u32)>,
    y_libre: u32,
}

impl Atlas {
    pub fn new(lado: u32) -> Atlas {
        Atlas {
            lado,
            estantes: Vec::new(),
            y_libre: 0,
        }
    }

    /// Lugar para un rectángulo de `w`×`h` (esquina superior izquierda), o `None` si no entra.
    /// Usa el estante más bajo donde entra (que no sea más del doble de alto) o abre uno nuevo.
    pub fn ubicar(&mut self, w: u32, h: u32) -> Option<(u32, u32)> {
        if w > self.lado || h > self.lado {
            return None;
        }
        let mejor = self
            .estantes
            .iter_mut()
            .filter(|e| e.1 >= h && e.1 <= h * 2 && self.lado - e.2 >= w)
            .min_by_key(|e| e.1);
        if let Some(e) = mejor {
            let p = (e.2, e.0);
            e.2 += w;
            return Some(p);
        }
        if self.lado - self.y_libre < h {
            return None;
        }
        let y = self.y_libre;
        self.estantes.push((y, h, w));
        self.y_libre += h;
        Some((0, y))
    }
}

/// Copia de una imagen RGBA con un borde de 1 píxel que repite el de la orilla (como
/// `CLAMP_TO_EDGE`, lo que hacía cada textura suelta).
fn con_borde(ancho: u32, alto: u32, px: &[u8]) -> Vec<u8> {
    let (w, h) = (ancho as usize + 2, alto as usize + 2);
    let mut out = vec![0u8; w * h * 4];
    for y in 0..h {
        let sy = y.saturating_sub(1).min(alto as usize - 1);
        for x in 0..w {
            let sx = x.saturating_sub(1).min(ancho as usize - 1);
            let s = (sy * ancho as usize + sx) * 4;
            out[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(&px[s..s + 4]);
        }
    }
    out
}

/// Un gráfico para [`Recursos::dibujar_cuadros`]: el cuadro, dónde y girado cuánto (radianes, alrededor del centro).
pub struct Cuadro {
    pub grh: i32,
    pub cuadro: usize,
    pub en: Rect,
    pub giro: f32,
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

    /// Índice de cuadro (desde 0) para dibujar: redondeado, como el VB6 (truncando no se veía el último).
    pub fn indice(&self) -> usize {
        (self.cuadro.round() as usize).saturating_sub(1)
    }
}

/// Nombres de las imágenes incrustadas (ver [`Recursos::incrustada`]).
#[cfg(test)]
const INCRUSTADAS: [&str; 18] = [
    "conjuros",
    "lanzador-fondo",
    "lanzador-logo",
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
    "menu-battle",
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
        // C-224: el menú con los atajos del battle.
        "menu-battle.jpg" => Some("menu-battle"),
        "estisticas.jpg" => Some("estisticas"),
        _ => None,
    }
}

/// Una imagen incrustada en el programa, sin guardarla (para antes de abrir los recursos).
pub fn textura_incrustada(nombre: &str) -> Option<Texture2D> {
    let img = ao_recursos::imagen::decodificar(bytes_incrustada(nombre)).ok()?;
    let t = textura_rgba(img.ancho as u16, img.alto as u16, &img.px);
    t.set_filter(FilterMode::Linear);
    Some(t)
}

fn bytes_incrustada(nombre: &str) -> &'static [u8] {
    match nombre {
        // C-286: los efectos de los hechizos (`tools/graficos_nuevos/conjuros.py`).
        "conjuros" => include_bytes!("../assets/conjuros.png"),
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
        // C-309: la pintura del castillo sin letras y el logo suelto, para el lanzador.
        "lanzador-fondo" => include_bytes!("../assets/lanzador/fondo.jpg"),
        "lanzador-logo" => include_bytes!("../assets/lanzador/logo.png"),
        "creapj" => include_bytes!("../assets/clasica/creapj.jpg"),
        // C-195: las tablas de madera del panel oscuro (`assets/clasica/logo/madera.py`).
        "panel-madera" => include_bytes!("../assets/clasica/panel-madera.jpg"),
        // C-197: ver [`reemplazo_incrustado`].
        "menu" => include_bytes!("../assets/clasica/menu.jpg"),
        "menu-battle" => include_bytes!("../assets/clasica/menu-battle.jpg"),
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
        assert!(
            !cerca(normal(pasto, casi_negro, rojo), pasto, 0.1),
            "con mezcla normal tapa"
        );
        assert!(
            cerca(aditivo(pasto, casi_negro, rojo), pasto, 0.04),
            "con aditiva casi no cambia"
        );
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
            let img = ao_recursos::imagen::decodificar(bytes_incrustada(n))
                .unwrap_or_else(|e| panic!("{n}: {e}"));
            assert!(img.ancho > 0 && img.alto > 0, "{n}");
        }
        assert!(bytes_incrustada("otra").is_empty());
        // Los fondos con el logo reemplazan a los de `Interfaces/` y miden lo mismo (800×600).
        for n in ["conectar.jpg", "Cuenta.JPG", "creapj.jpg"] {
            let img = ao_recursos::imagen::decodificar(bytes_incrustada(
                reemplazo_incrustado(n).unwrap(),
            ))
            .unwrap();
            assert_eq!((img.ancho, img.alto), (800, 600), "{n}");
        }
        assert_eq!(reemplazo_incrustado("Main.jpg"), None);
    }
}

#[cfg(test)]
mod tests_atlas {
    use super::*;

    /// C-206: los rectángulos del atlas no se pisan, quedan adentro de la hoja y cuando no
    /// entra más devuelve `None`.
    #[test]
    fn atlas_reparte_sin_pisar() {
        let mut a = Atlas::new(256);
        let pedidos = [(34u32, 34u32), (34, 34), (130, 130), (66, 66), (34, 34), (66, 66), (258, 10), (130, 130)];
        let mut puestos: Vec<(u32, u32, u32, u32)> = Vec::new();
        for (w, h) in pedidos {
            if let Some((x, y)) = a.ubicar(w, h) {
                assert!(x + w <= 256 && y + h <= 256, "fuera de la hoja: {x},{y} {w}x{h}");
                for &(px, py, pw, ph) in &puestos {
                    let pisa = x < px + pw && px < x + w && y < py + ph && py < y + h;
                    assert!(!pisa, "{x},{y} {w}x{h} pisa {px},{py} {pw}x{ph}");
                }
                puestos.push((x, y, w, h));
            }
        }
        // Más ancho que la hoja: no entra.
        assert_eq!(Atlas::new(256).ubicar(258, 10), None);
        // Se llena: 64 de 32×32 en 256×256 y el siguiente ya no entra.
        let mut b = Atlas::new(256);
        for _ in 0..64 {
            assert!(b.ubicar(32, 32).is_some());
        }
        assert_eq!(b.ubicar(32, 32), None);
    }

    /// El borde repite la orilla de la imagen y la máscara marca los píxeles no transparentes.
    #[test]
    fn borde_y_mascara() {
        // 2×1: rojo opaco y negro transparente.
        let px = [255, 0, 0, 255, 0, 0, 0, 0];
        let b = con_borde(2, 1, &px);
        assert_eq!(b.len(), 4 * 3 * 4);
        // Fila de arriba (borde) = fila de la imagen con sus orillas repetidas.
        assert_eq!(&b[0..4], &[255, 0, 0, 255]);
        assert_eq!(&b[4..8], &[255, 0, 0, 255]);
        assert_eq!(&b[8..12], &[0, 0, 0, 0]);
        assert_eq!(&b[12..16], &[0, 0, 0, 0]);
        let m = Mascara::de_rgba(2, 1, &px);
        assert!(m.opaco(0, 0));
        assert!(!m.opaco(1, 0));
        assert!(!m.opaco(2, 0));
        assert!(!m.opaco(0, 1));
    }
}
