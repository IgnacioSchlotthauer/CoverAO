//! C-252: la ventana donde el jugador hace su cara con una foto (D-554): la elige o la arrastra al juego, la
//! encuadra, la manda y elige uno de los dibujos. Se abre desde la Tienda Legión o con `/FOTO`.
//!
//! La foto sale de acá recortada a la cara, cifrada y sin los datos del archivo ([`ao_protocol::foto`]). La
//! dibuja un servicio aparte del servidor, que tarda un par de minutos.

use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver};

use ao_protocol::cara::{CABEZA, RETRATO};
use ao_protocol::foto::{estado, INTENTOS, LADO};
use image::{imageops, RgbImage};
use macroquad::prelude::*;

use crate::app::{App, Vid};
use crate::datos_juego::miles;
use crate::mundo::{Vista, ESTE, NORTE, OESTE, SUR};
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::recursos::textura_rgba;
use crate::ui::{r, Alin, Trazo, R};

const BIEN: Color = Color::new(0.45, 0.85, 0.45, 1.0);
const MAL: Color = Color::new(1.0, 0.42, 0.36, 1.0);
/// Lado más grande con el que se guarda la foto abierta.
const MAX_LADO: u32 = 1400;
const MAX_ARCHIVO: usize = 60 * 1024 * 1024;
/// Lo más cerca que se puede encuadrar, en píxeles de la foto.
const MIN_LADO: f32 = 110.0;
/// Segundos entre pedazos: la foto sale en unos cuatro segundos sin trabar el juego.
const PASO: f64 = 0.04;
/// Lo que se espera la respuesta del servidor después del último pedazo.
const ESPERA: f64 = 20.0;
/// Los dibujos para elegir llegan con id -1 y -2 y se guardan con estos.
const ID_DIBUJO: i32 = i32::MAX - 1;

/// Cómo va, según el servidor ([`ao_protocol::PaqueteExtra::CaraFoto`]).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MiFoto {
    pub servicio: bool,
    pub estado: u8,
    pub quedan: u8,
    pub dibujos: u8,
}

/// Lo que hay que hacer cuando llegue la tienda, que se pidió desde esta ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlAbrirTienda {
    Ventana,
    Comprar,
}

/// El cuadrado de la foto que se usa, en píxeles.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Encuadre {
    x: f32,
    y: f32,
    lado: f32,
}

impl Encuadre {
    /// Al abrirla: todo el ancho, más bien arriba, que es donde suele estar la cara.
    fn de(w: f32, h: f32) -> Self {
        let lado = w.min(h);
        Self { x: (w - lado) / 2.0, y: (h - lado) * 0.2, lado }
    }

    fn limitar(&mut self, w: f32, h: f32) {
        let max = w.min(h);
        self.lado = self.lado.clamp(MIN_LADO.min(max), max);
        self.x = self.x.clamp(0.0, w - self.lado);
        self.y = self.y.clamp(0.0, h - self.lado);
    }

    /// Cambia el tamaño dejando quieto el punto (`fx`, `fy`) del recuadro (de 0 a 1).
    fn acercar(&mut self, veces: f32, fx: f32, fy: f32, w: f32, h: f32) {
        let antes = self.lado;
        self.lado /= veces;
        self.limitar(w, h);
        self.x += (antes - self.lado) * fx;
        self.y += (antes - self.lado) * fy;
        self.limitar(w, h);
    }
}

/// La foto abierta.
struct Abierta {
    img: RgbImage,
    t: Texture2D,
    e: Encuadre,
}

/// La foto que está saliendo.
struct Envio {
    cola: VecDeque<String>,
    total: usize,
    proximo: f64,
    vence: f64,
}

#[derive(Default)]
pub struct VFoto {
    abierta: Option<Abierta>,
    /// Se está eligiendo o abriendo en otro hilo.
    llega: Option<Receiver<Result<Option<RgbImage>, String>>>,
    es_mia: bool,
    aviso: String,
    /// Dónde se agarró la foto para moverla.
    agarre: Option<Vec2>,
    envio: Option<Envio>,
    /// Al comprar, mandarla.
    mandar_al_comprar: bool,
    /// Pidió otra foto teniendo un dibujo hecho.
    otra: bool,
    /// Eligió un dibujo: cuando el servidor contesta bien, se cierra.
    eligio: bool,
    /// Está en "Ninguna me gusta".
    devolver: bool,
}

impl VFoto {
    /// La abre en otro hilo; [`App::foto_cuadro`] la recibe.
    fn abrir(&mut self, de: De) {
        if self.llega.is_none() {
            let (tx, rx) = channel();
            std::thread::spawn(move || tx.send(abrir(de)));
            (self.llega, self.otra) = (Some(rx), true);
            self.aviso.clear();
        }
    }
}

// -------------------------------------------------------------------- abrir la foto

enum De {
    Archivo(PathBuf),
    Bytes(Vec<u8>),
    /// Preguntar cuál con la ventana del sistema.
    Elegir,
}

fn abrir(de: De) -> Result<Option<RgbImage>, String> {
    let b = match de {
        De::Bytes(b) => b,
        De::Archivo(p) => leer_archivo(&p)?,
        De::Elegir => match crate::pantalla::elegir_archivo("Elegí tu foto", "Fotos", &["jpg", "jpeg", "png", "webp"])? {
            Some(p) => leer_archivo(&p)?,
            None => return Ok(None),
        },
    };
    leer(&b).map(Some)
}

fn leer_archivo(p: &std::path::Path) -> Result<Vec<u8>, String> {
    let no = |_| "No se pudo abrir ese archivo.".to_string();
    if std::fs::metadata(p).map_err(no)?.len() > MAX_ARCHIVO as u64 {
        return Err("Esa foto es demasiado grande.".into());
    }
    std::fs::read(p).map_err(no)
}

/// La imagen, derecha y de hasta [`MAX_LADO`].
fn leer(b: &[u8]) -> Result<RgbImage, String> {
    use image::ImageFormat as F;
    let f = image::guess_format(b).ok().filter(|f| matches!(f, F::Jpeg | F::Png | F::WebP));
    let Some(f) = f else {
        // Las del iPhone.
        let heic = b.get(4..8) == Some(b"ftyp");
        return Err(if heic { "Esa foto es HEIC, de iPhone. Guardala como JPG o mandátela por WhatsApp y usá esa." } else { "Tiene que ser una foto JPG o PNG." }.into());
    };
    let mut l = image::io::Reader::with_format(std::io::Cursor::new(b), f);
    let mut tope = image::io::Limits::default();
    (tope.max_image_width, tope.max_image_height) = (Some(16_000), Some(16_000));
    l.limits(tope);
    let img = l.decode().map_err(|_| "No se pudo leer esa foto. Probá con otra.".to_string())?;
    let (w, h) = (img.width(), img.height());
    if w.min(h) < MIN_LADO as u32 {
        return Err("Esa foto es muy chica. Probá con otra.".into());
    }
    let img = if w.max(h) > MAX_LADO { img.thumbnail(MAX_LADO, MAX_LADO) } else { img };
    let img = img.to_rgb8();
    let o = if f == F::Jpeg { orientacion(b) } else { 1 };
    Ok(derecha(img, o))
}

fn derecha(i: RgbImage, orientacion: u16) -> RgbImage {
    match orientacion {
        2 => imageops::flip_horizontal(&i),
        3 => imageops::rotate180(&i),
        4 => imageops::flip_vertical(&i),
        5 => imageops::flip_horizontal(&imageops::rotate90(&i)),
        6 => imageops::rotate90(&i),
        7 => imageops::flip_horizontal(&imageops::rotate270(&i)),
        8 => imageops::rotate270(&i),
        _ => i,
    }
}

/// Cómo estaba el teléfono al sacar la foto (la etiqueta 0x112 del Exif de un JPEG; 1: derecho).
fn orientacion(b: &[u8]) -> u16 {
    fn buscar(b: &[u8]) -> Option<u16> {
        let mut p = 2;
        let exif = loop {
            let (marca, largo) = (b.get(p..p + 2)?, u16::from_be_bytes([*b.get(p + 2)?, *b.get(p + 3)?]) as usize);
            // Ya empezó la imagen.
            if marca[0] != 0xFF || marca[1] == 0xDA || largo < 2 {
                return None;
            }
            let datos = b.get(p + 4..p + 2 + largo)?;
            if marca[1] == 0xE1 && datos.starts_with(b"Exif\0\0") {
                break &datos[6..];
            }
            p += 2 + largo;
        };
        let al_reves = exif.starts_with(b"II");
        let u16_en = |p: usize| Some(exif.get(p..p + 2)?).map(|x| if al_reves { u16::from_le_bytes([x[0], x[1]]) } else { u16::from_be_bytes([x[0], x[1]]) });
        let u32_en = |p: usize| Some(exif.get(p..p + 4)?).map(|x| if al_reves { u32::from_le_bytes([x[0], x[1], x[2], x[3]]) } else { u32::from_be_bytes([x[0], x[1], x[2], x[3]]) });
        let ifd = u32_en(4)? as usize;
        let n = u16_en(ifd)? as usize;
        (0..n).map(|k| ifd + 2 + 12 * k).find(|&e| u16_en(e) == Some(0x112)).and_then(|e| u16_en(e + 8))
    }
    buscar(b).filter(|o| (1..=8).contains(o)).unwrap_or(1)
}

/// Lo encuadrado, como viaja.
fn recortar(img: &RgbImage, e: Encuadre) -> Vec<u8> {
    let l = (e.lado.round() as u32).clamp(1, img.width().min(img.height()));
    let (x, y) = ((e.x.round() as u32).min(img.width() - l), (e.y.round() as u32).min(img.height() - l));
    let c = imageops::crop_imm(img, x, y, l, l).to_image();
    ao_protocol::foto::de_rgb(&imageops::resize(&c, LADO as u32, LADO as u32, imageops::FilterType::Triangle))
}

/// En qué anda la ventana.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Paso {
    /// Elegir la foto y encuadrarla.
    Foto,
    Mandando,
    Dibujando,
    /// Hay dibujos para ponerse.
    Elegir,
}

fn paso(m: MiFoto, mandando: bool, otra: bool) -> Paso {
    if mandando {
        Paso::Mandando
    } else if m.estado == estado::DIBUJANDO {
        Paso::Dibujando
    } else if m.dibujos > 0 && !(otra && (m.quedan > 0 || m.estado == estado::ELEGIDA)) {
        Paso::Elegir
    } else {
        Paso::Foto
    }
}

impl App {
    /// Llegó [`ao_protocol::PaqueteExtra::CaraFoto`].
    pub fn recibir_foto(&mut self, m: MiFoto, aviso: String) {
        let antes = std::mem::replace(&mut self.foto, m);
        let recien = m.estado == estado::COMPRADA && matches!(antes.estado, estado::NADA | estado::ELEGIDA);
        if recien && m.servicio && self.v.tienda.is_some() {
            // La acaba de comprar: lo que sigue es la foto.
            self.v.foto.get_or_insert_with(VFoto::default);
            self.v.al_frente(Vid::Foto);
        }
        let Some(v) = self.v.foto.as_mut() else { return };
        if v.envio.as_ref().is_some_and(|e| e.cola.is_empty()) || !aviso.is_empty() {
            v.envio = None;
        }
        if !aviso.is_empty() || m.estado != antes.estado {
            v.aviso = aviso;
        }
        if m.dibujos > antes.dibujos {
            // Llegó el dibujo de esta: la próxima es otra foto.
            (v.otra, v.abierta) = (false, None);
        }
        let eligio = std::mem::take(&mut v.eligio);
        if v.aviso.is_empty() && eligio || m.estado == estado::NADA && antes.dibujos > 0 {
            // Se puso uno (ya se lo ve en el juego) o lo devolvió.
            self.v.foto = None;
        } else if recien && std::mem::take(&mut v.mandar_al_comprar) && v.aviso.is_empty() {
            // Si vino un aviso (ésta no se devuelve), que lo lea y la mande después.
            if let Some(mut v) = self.v.foto.take() {
                self.foto_mandar(&mut v);
                self.v.foto = Some(v);
            }
        }
    }

    /// Un dibujo para elegir viene con id negativo.
    pub fn id_de_dibujo(id: i32) -> i32 {
        if id < 0 { ID_DIBUJO + id } else { id }
    }

    /// `/FOTO`: la tienda y esta ventana.
    pub fn pedir_foto(&mut self) {
        self.foto_al_abrir = Some(AlAbrirTienda::Ventana);
        self.comando_extra("TIENDA");
    }

    pub fn abrir_foto(&mut self) {
        if self.v.foto.is_none() {
            self.v.foto = Some(VFoto::default());
        }
        self.v.al_frente(Vid::Foto);
        // Puede haber cambiado (y los dibujos se olvidan al cambiar de mapa).
        self.comando_extra("FOTO ESTADO");
    }

    /// Llegó la tienda.
    pub fn foto_con_la_tienda(&mut self) {
        match self.foto_al_abrir.take() {
            Some(AlAbrirTienda::Ventana) => self.abrir_foto(),
            Some(AlAbrirTienda::Comprar) => self.tienda_preguntar_foto(),
            None => {}
        }
    }

    fn foto_mandar(&self, v: &mut VFoto) {
        let Some(foto) = v.abierta.as_ref().map(|a| recortar(&a.img, a.e)) else { return };
        v.aviso.clear();
        match self.sellar(&foto) {
            Some(s) => {
                let cola: VecDeque<String> = ao_protocol::cara::en_pedazos("FOTO SUBIR", &s).into();
                v.envio = Some(Envio { total: cola.len(), cola, proximo: get_time(), vence: f64::MAX });
            }
            None => v.aviso = "No se pudo mandar la foto de forma segura. Salí y volvé a entrar al juego.".into(),
        }
    }

    /// Una vez por cuadro: lo que soltaron sobre el juego, la foto que se estaba abriendo y la que se manda.
    pub fn foto_cuadro(&mut self) {
        // La ventana del staff atiende lo suyo (`caras_cuadro`).
        if self.v.cara.is_none() {
            let soltadas = get_dropped_files();
            if let Some(f) = soltadas.into_iter().next().filter(|_| self.v.foto.is_some() || self.v.tienda.is_some()) {
                if self.v.foto.is_none() {
                    self.abrir_foto();
                }
                let de = match (f.path, f.bytes) {
                    (_, Some(b)) => De::Bytes(b),
                    (Some(p), None) => De::Archivo(p),
                    _ => return,
                };
                let m = self.foto;
                if let Some(v) = self.v.foto.as_mut().filter(|v| paso(m, v.envio.is_some(), true) == Paso::Foto) {
                    v.abrir(de);
                }
            }
        }
        let Some(v) = self.v.foto.as_mut() else { return };
        let mut abrio = false;
        if let Some(x) = v.llega.as_ref().and_then(|c| c.try_recv().ok()) {
            v.llega = None;
            match x {
                Ok(Some(img)) => {
                    let px: Vec<u8> = img.pixels().flat_map(|p| [p[0], p[1], p[2], 255]).collect();
                    let t = textura_rgba(img.width() as u16, img.height() as u16, &px);
                    t.set_filter(FilterMode::Linear);
                    let e = Encuadre::de(img.width() as f32, img.height() as f32);
                    (v.abierta, v.es_mia) = (Some(Abierta { img, t, e }), false);
                    abrio = true;
                }
                Ok(None) => {}
                Err(m) => v.aviso = m,
            }
        }
        let ahora = get_time();
        let mut sale = None;
        if let Some(e) = v.envio.as_mut() {
            if ahora >= e.proximo {
                e.proximo = ahora + PASO;
                sale = e.cola.pop_front();
                if sale.is_some() && e.cola.is_empty() {
                    e.vence = ahora + ESPERA;
                }
            }
            if ahora > e.vence {
                v.envio = None;
                v.aviso = "El servidor no contestó. Probá de nuevo.".into();
            }
        }
        if let Some(s) = sale {
            self.comando_extra(s);
        }
        if abrio {
            // Por si hay algo que avisar antes de que la mande.
            self.comando_extra("FOTO ESTADO");
        }
    }

    // ---------------------------------------------------------------- la ventana

    /// Lo que dice y si se puede apretar el botón de la tienda que abre esta ventana.
    pub fn foto_boton_de_tienda(&self) -> &'static str {
        match paso(self.foto, false, false) {
            Paso::Dibujando => "Estamos dibujando tu cara...",
            Paso::Elegir if self.foto.estado == estado::ELEGIDA => "Cambiar de dibujo",
            Paso::Elegir => "Ver tu cara dibujada",
            _ if self.foto.estado == estado::COMPRADA => "Cargar mi foto",
            _ => "Elegir mi foto",
        }
    }

    pub fn v_foto(&mut self) {
        let Some(mut v) = self.v.foto.take() else { return };
        let a = r(96.0, 62.0, 608.0, 446.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Tu cara con tu foto");
        let izq = r(a.x + 22.0, y0 + 2.0, 270.0, 270.0);
        let der = r(izq.x + izq.w + 18.0, izq.y, a.w - 44.0 - izq.w - 18.0, izq.h);
        let abajo = r(izq.x, izq.y + izq.h + 10.0, a.w - 44.0, a.y + a.h - izq.y - izq.h - 26.0);
        match paso(self.foto, v.envio.is_some(), v.otra) {
            Paso::Foto => {
                self.ft_recuadro(izq, &mut v, true);
                self.ft_ejemplo(der);
                self.ft_mandar(abajo, &mut v);
            }
            p @ (Paso::Mandando | Paso::Dibujando) => {
                self.ft_recuadro(izq, &mut v, false);
                self.ft_ejemplo(der);
                self.ft_espera(abajo, &v, p);
            }
            Paso::Elegir if v.devolver => self.ft_devolver(r(izq.x, izq.y, a.w - 44.0, a.y + a.h - izq.y - 16.0), &mut v),
            Paso::Elegir => self.ft_dibujos(r(izq.x, izq.y, a.w - 44.0, a.y + a.h - izq.y - 16.0), &mut v),
        }
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            // Lo que se está mandando sigue: no se corta la foto por cerrar la ventana.
            if v.envio.is_none() {
                return;
            }
        }
        if self.v.foto.is_none() {
            self.v.foto = Some(v);
        }
    }

    fn ft_fondo(&mut self, a: R) {
        self.ui.rect_degradado(a, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
        self.ui.borde(a, O_DORADO_OSC);
    }

    /// El cuadrado de la izquierda: elegir la foto o, ya elegida, moverla y acercarla.
    fn ft_recuadro(&mut self, a: R, v: &mut VFoto, tocar: bool) {
        self.ft_fondo(a);
        let sobre = tocar && a.contiene(self.ui.mouse);
        let Some(f) = v.abierta.as_mut() else {
            let abriendo = v.llega.is_some();
            // Los guiones de "soltá acá".
            let c = Color::new(0.85, 0.7, 0.4, if sobre { 0.9 } else { 0.5 });
            let m = r(a.x + 14.0, a.y + 14.0, a.w - 28.0, a.h - 28.0);
            let paso = m.w / 21.0;
            for k in (0..21).step_by(2) {
                let d = k as f32 * paso;
                self.ui.rect(r(m.x + d, m.y, paso, 1.5), c);
                self.ui.rect(r(m.x + d, m.y + m.h - 1.5, paso, 1.5), c);
                self.ui.rect(r(m.x, m.y + d, 1.5, paso), c);
                self.ui.rect(r(m.x + m.w - 1.5, m.y + d, 1.5, paso), c);
            }
            if !tocar {
                return;
            }
            let t = if abriendo { "Abriendo la foto..." } else { "Arrastrá tu foto hasta acá" };
            self.ui.texto_caja(t, r(a.x, a.y + 66.0, a.w, 22.0), Alin::Centro, 16.0, O_TITULO, true, Trazo::Sombra);
            if !abriendo {
                self.tl_texto("o", r(a.x, a.y + 92.0, a.w, 18.0), O_APAGADO, Alin::Centro, 13.0);
                if self.cm_boton(r(a.x + a.w / 2.0 - 75.0, a.y + 118.0, 150.0, 34.0), "Elegir foto", true) {
                    v.abrir(De::Elegir);
                }
            }
            self.tl_parrafo("De frente, con buena luz y una sola cara. JPG o PNG.", r(a.x + 40.0, a.y + 176.0, a.w - 80.0, 40.0), O_TEXTO, Alin::Centro, 12.0);
            return;
        };
        let (w, h) = (f.img.width() as f32, f.img.height() as f32);
        if tocar {
            let fr = (self.ui.mouse - vec2(a.x, a.y)) / a.w;
            if sobre && self.ui.rueda != 0.0 {
                f.e.acercar(if self.ui.rueda > 0.0 { 1.1 } else { 1.0 / 1.1 }, fr.x, fr.y, w, h);
                self.ui.rueda = 0.0;
            }
            if !self.ui.boton_abajo {
                v.agarre = None;
            } else if let Some(p) = v.agarre {
                let d = (self.ui.mouse - p) * f.e.lado / a.w;
                (f.e.x, f.e.y) = (f.e.x - d.x, f.e.y - d.y);
                f.e.limitar(w, h);
                v.agarre = Some(self.ui.mouse);
            } else if sobre && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                v.agarre = Some(self.ui.mouse);
            }
        }
        let s = self.ui.escala;
        let source = Some(Rect::new(f.e.x, f.e.y, f.e.lado, f.e.lado));
        let p = DrawTextureParams { source, dest_size: Some(vec2(a.w * s, a.h * s)), ..Default::default() };
        draw_texture_ex(&f.t, self.ui.x(a.x), self.ui.y(a.y), if tocar { WHITE } else { GRAY }, p);
        self.ui.borde(a, O_DORADO_OSC);
        if !tocar {
            return;
        }
        // La guía: la cara adentro del óvalo.
        let (cx, cy) = (self.ui.x(a.x + a.w / 2.0), self.ui.y(a.y + a.h * 0.5));
        for (g, c) in [(3.0, Color::new(0.0, 0.0, 0.0, 0.35)), (1.5, Color::new(1.0, 0.9, 0.6, 0.75))] {
            draw_ellipse_lines(cx, cy, a.w * 0.31 * s, a.h * 0.40 * s, 0.0, g * s, c);
        }
        for (x, t, k) in [(a.x + 6.0, "-", 1.0 / 1.15), (a.x + 36.0, "+", 1.15)] {
            if self.cm_boton(r(x, a.y + a.h - 30.0, 26.0, 24.0), t, true) {
                f.e.acercar(k, 0.5, 0.5, w, h);
            }
        }
        if self.cm_boton(r(a.x + a.w - 92.0, a.y + a.h - 30.0, 86.0, 24.0), "Otra foto", v.llega.is_none()) {
            v.abrir(De::Elegir);
        }
    }

    /// A la derecha, cómo queda: la de ejemplo.
    fn ft_ejemplo(&mut self, a: R) {
        let id = self.cara_de_ejemplo();
        self.ui.texto_caja("Así queda", r(a.x, a.y - 2.0, a.w, 18.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        self.ft_como_queda(r(a.x, a.y + 20.0, a.w, 116.0), id);
        let mut y = a.y + 144.0;
        for t in [
            "1. Elegí tu foto y ponela en el óvalo: se arrastra con el mouse y se acerca con la rueda.",
            "2. Dibujamos la cabeza de tu personaje y un retrato. Tarda un par de minutos y mientras podés jugar.",
            "3. Mirá cómo quedó y ponétela. Si no te gusta, podés probar con otra: va incluido.",
        ] {
            y = self.tl_parrafo(t, r(a.x, y, a.w, 40.0), O_TEXTO, Alin::Izq, 12.0) + 5.0;
        }
    }

    /// El retrato y el personaje con esa cara, girando.
    fn ft_como_queda(&mut self, a: R, id: i32) {
        self.r.caras.hace_falta(id, RETRATO);
        self.ft_fondo(a);
        // A tamaño justo, que son píxeles: 96 o 144.
        let l = if a.h > 186.0 && a.w > 310.0 { 144.0 } else { 96.0 };
        self.tl_retrato(r(a.x + 8.0, a.y + if a.h > 140.0 { 6.0 } else { (a.h - l) / 2.0 }, l, l), id);
        let base = self.tl_maniqui();
        let vista = Vista { cara: id, casco: 2, ..base };
        let rumbo = [SUR, ESTE, NORTE, OESTE][(get_time() / 1.6) as usize % 4];
        let c = r(a.x + l + 8.0, a.y + 2.0, a.w - l - 12.0, a.h - 4.0);
        self.dibujar_personaje_ui(&vista, rumbo, false, c, if a.h > 140.0 { 2.0 } else { 1.6 }, c);
    }

    /// Abajo: que la foto sea suya, y mandarla (o comprarla antes).
    fn ft_mandar(&mut self, a: R, v: &mut VFoto) {
        let hay = v.abierta.is_some();
        let m = self.foto;
        if hay {
            self.ui.casilla(a.x, a.y + 4.0, "Soy yo en la foto y soy mayor de 18 años", &mut v.es_mia);
            self.tl_texto("La usamos para dibujarte y se borra. No la ve ningún otro jugador.", r(a.x, a.y + 23.0, a.w - 200.0, 16.0), O_APAGADO, Alin::Izq, 11.0);
        }
        let comprada = m.estado == estado::COMPRADA || m.estado == estado::ELEGIDA && m.quedan > 0;
        let b = r(a.x + a.w - 190.0, a.y + 4.0, 190.0, 34.0);
        let precio = self.tienda_precio_foto();
        let t = match (comprada, precio) {
            (true, _) => "Dibujar mi cara".to_string(),
            (false, Some(p)) => format!("Comprar por {} créditos", miles(p as i64)),
            _ => "Comprar".into(),
        };
        let puede = !comprada || hay && v.es_mia && m.servicio;
        if self.cm_boton(b, &t, puede && (!hay || v.es_mia)) {
            self.ui.foco = None;
            if comprada {
                self.foto_mandar(v);
            } else {
                v.mandar_al_comprar = hay && m.servicio;
                self.foto_al_abrir = Some(AlAbrirTienda::Comprar);
                if self.v.tienda.is_some() {
                    self.foto_con_la_tienda();
                } else {
                    self.comando_extra("TIENDA");
                }
            }
        }
        let (t, c) = if !v.aviso.is_empty() {
            (v.aviso.clone(), MAL)
        } else if !m.servicio {
            ("Por ahora la cara la dibuja el staff: después de comprarla, pasale tu foto a un GM.".into(), O_TITULO)
        } else if !comprada && m.dibujos > 0 {
            (format!("Una compra nueva trae otros {INTENTOS} dibujos. La cara que tenés queda hasta que te pongas uno de los nuevos."), O_TEXTO)
        } else if m.dibujos > 0 {
            let t = if m.quedan == 1 { "Es tu última foto" } else { "Te quedan dos fotos" };
            (format!("{t}. Los dibujos anteriores no se pierden: después elegís cuál te ponés."), O_TEXTO)
        } else {
            (format!("Incluye {INTENTOS} dibujos. Si no te ponés ninguno, se devuelve. Si la foto no sirve, no perdés un dibujo."), O_APAGADO)
        };
        self.tl_parrafo(&t, r(a.x, a.y + 50.0, a.w, 40.0), c, Alin::Centro, 12.0);
        if m.dibujos > 0 && self.cm_boton(r(a.x + a.w / 2.0 - 80.0, a.y + a.h - 24.0, 160.0, 24.0), "Volver al dibujo", true) {
            v.otra = false;
        }
    }

    fn ft_espera(&mut self, a: R, v: &VFoto, p: Paso) {
        let (t, c, f) = match (p, &v.envio) {
            (Paso::Mandando, Some(e)) => ("Mandando tu foto...", "Va cifrada.", (e.total - e.cola.len()) as f32 / e.total.max(1) as f32),
            _ => ("Estamos dibujando tu cara", "Tarda un par de minutos. Podés cerrar esta ventana y seguir jugando: te avisamos cuando esté.", -1.0),
        };
        self.ui.texto_caja(t, r(a.x, a.y, a.w, 20.0), Alin::Centro, 15.0, O_TITULO, true, Trazo::Sombra);
        let b = r(a.x + 90.0, a.y + 28.0, a.w - 180.0, 10.0);
        self.ui.rect(b, Color::new(0.0, 0.0, 0.0, 0.7));
        let lleno = Color::new(0.85, 0.65, 0.3, 1.0);
        if f >= 0.0 {
            self.ui.rect(r(b.x, b.y, b.w * f, b.h), lleno);
        } else {
            // No se sabe cuánto falta: una franja que va y viene.
            let x = (get_time() as f32 * 0.9).sin() * 0.5 + 0.5;
            self.ui.rect(r(b.x + (b.w - 70.0) * x, b.y, 70.0, b.h), lleno);
        }
        self.ui.borde(b, O_DORADO_OSC);
        self.tl_parrafo(c, r(a.x, a.y + 48.0, a.w, 34.0), O_TEXTO, Alin::Centro, 12.0);
    }

    /// Los dibujos hechos, para ponerse uno.
    fn ft_dibujos(&mut self, a: R, v: &mut VFoto) {
        let m = self.foto;
        let n = m.dibujos.max(1) as f32;
        let w = if m.dibujos == 1 { 340.0 } else { (a.w - (n - 1.0) * 14.0) / n };
        let x0 = a.x + (a.w - n * w - (n - 1.0) * 14.0) / 2.0;
        let puesta = m.estado == estado::ELEGIDA;
        let t = match (puesta, m.dibujos) {
            (true, _) => "Tus dibujos: te ponés el que quieras",
            (_, 1) => "¡Quedó lista! ¿Te gusta?",
            _ => "¿Cuál te gusta más?",
        };
        self.ui.texto_caja(t, r(a.x, a.y, a.w, 22.0), Alin::Centro, 16.0, O_TITULO, true, Trazo::Sombra);
        for k in 1..=m.dibujos as i32 {
            let id = Self::id_de_dibujo(-k);
            let c = r(x0 + (k - 1) as f32 * (w + 14.0), a.y + 32.0, w, 190.0);
            self.ft_como_queda(c, id);
            // De frente, de espaldas y los dos perfiles, para verla bien.
            if let Some(t) = self.r.caras.dibujo(id, CABEZA).cloned() {
                for (j, lado) in [2, 1, 0, 3].into_iter().enumerate() {
                    self.dibujar_textura_cara(&t, Some(lado), r(c.x + 8.0 + j as f32 * 30.0, c.y + c.h - 34.0, 28.0, 28.0));
                }
            }
            if self.cm_boton(r(c.x + c.w / 2.0 - 65.0, c.y + c.h + 10.0, 130.0, 30.0), "Ponérmela", true) {
                v.eligio = true;
                v.aviso.clear();
                self.comando_extra(format!("FOTO ELEGIR {k}"));
            }
        }
        let y = a.y + 280.0;
        let t = if puesta {
            "Así te van a ver todos los jugadores. El retrato lo ven al hacerte clic, y vos en Estadísticas."
        } else {
            "Si te ponés una ya no se devuelve la compra, pero después podés cambiar por otro de tus dibujos. El retrato lo ven al hacerte clic, y vos en Estadísticas."
        };
        self.tl_parrafo(t, r(a.x + 40.0, y, a.w - 80.0, 32.0), O_TEXTO, Alin::Centro, 12.0);
        let otra = match (m.quedan, puesta) {
            (0, false) => None,
            (0, true) => Some(("Comprar más dibujos", "Los de esta compra ya los usaste.")),
            (1, _) => Some(("Probar con otra foto", "Te queda una, incluida en la compra.")),
            _ => Some(("Probar con otra foto", "Te quedan dos, incluidas en la compra.")),
        };
        let medio = a.x + a.w / 2.0;
        if let Some((t, _)) = otra {
            let x = if puesta { medio - 90.0 } else { medio - 186.0 };
            if self.cm_boton(r(x, y + 38.0, 180.0, 28.0), t, m.servicio) {
                (v.otra, v.abierta) = (true, None);
            }
        }
        if !puesta {
            let x = if otra.is_some() { medio + 6.0 } else { medio - 90.0 };
            v.devolver = self.cm_boton(r(x, y + 38.0, 180.0, 28.0), "Ninguna me gusta", true);
        }
        if let Some((_, t)) = otra {
            self.tl_texto(t, r(a.x, y + 70.0, a.w, 16.0), O_APAGADO, Alin::Centro, 11.0);
        }
        if !v.aviso.is_empty() {
            self.tl_texto(&v.aviso.clone(), r(a.x, y + 88.0, a.w, 16.0), if m.estado == estado::NADA { BIEN } else { MAL }, Alin::Centro, 12.0);
        }
    }

    /// "Ninguna me gusta": qué pasa si la devuelve.
    fn ft_devolver(&mut self, a: R, v: &mut VFoto) {
        let quedan = self.foto.quedan;
        self.ui.texto_caja("¿No te gusta ninguna?", r(a.x, a.y + 60.0, a.w, 24.0), Alin::Centro, 18.0, O_TITULO, true, Trazo::Sombra);
        let mut t = String::from("Te devolvemos los créditos y se borran los dibujos. Se puede dentro de las 24 horas de la compra y una vez cada 30 días.");
        if quedan > 0 {
            t += if quedan == 1 { "\n\nAntes podés probar con otra foto: te queda una, ya pagada." } else { "\n\nAntes podés probar con otra foto: te quedan dos, ya pagadas." };
        }
        self.tl_parrafo(&t, r(a.x + 90.0, a.y + 100.0, a.w - 180.0, 110.0), O_TEXTO, Alin::Centro, 13.0);
        let (medio, y) = (a.x + a.w / 2.0, a.y + 272.0);
        if self.cm_boton(r(medio - 186.0, y, 180.0, 30.0), "Devolver", true) {
            self.comando_extra("FOTO DEVOLVER".to_string());
            v.devolver = false;
        }
        if self.cm_boton(r(medio + 6.0, y, 180.0, 30.0), "Volver", true) {
            v.devolver = false;
        }
    }
}

/// `foto [vacia|foto|sin|dibujando|lista|dos|tres|devolver|elegida]` en las pruebas de pantalla (`bench.rs`).
pub fn demo(app: &mut App, arg: &str) {
    let m = |estado, quedan, dibujos| MiFoto { servicio: arg != "sin", estado, quedan, dibujos };
    app.foto = match arg {
        "dibujando" => m(estado::DIBUJANDO, 3, 0),
        "lista" => m(estado::COMPRADA, 2, 1),
        "dos" => m(estado::COMPRADA, 1, 2),
        "tres" | "devolver" => m(estado::COMPRADA, 0, 3),
        "elegida" => m(estado::ELEGIDA, 0, 3),
        "vacia" | "sin" => m(estado::NADA, 0, 0),
        _ => m(estado::COMPRADA, 3, 0),
    };
    for k in 1..=app.foto.dibujos as i32 {
        app.cara_de_ejemplo_como(App::id_de_dibujo(-k));
    }
    if arg == "elegida" {
        // Puesta: en la tienda van los botones para sacársela, el casco y borrarla.
        app.user.cara = crate::caras::MiCara { id: app.cara_de_ejemplo(), puesta: true, sin_casco: true };
    }
    app.v.foto = Some(VFoto { devolver: arg == "devolver", ..Default::default() });
    if arg == "foto" || arg == "dibujando" {
        if let Ok(p) = std::env::var("COVERAO_FOTO") {
            if let Some(v) = app.v.foto.as_mut() {
                v.abrir(De::Archivo(p.into()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encuadrar() {
        // Una foto parada: todo el ancho y más cerca de arriba.
        let mut e = Encuadre::de(600.0, 1000.0);
        assert_eq!(e, Encuadre { x: 0.0, y: 80.0, lado: 600.0 });
        // Acercar en el centro lo deja en el centro.
        e.acercar(2.0, 0.5, 0.5, 600.0, 1000.0);
        assert_eq!(e, Encuadre { x: 150.0, y: 230.0, lado: 300.0 });
        // No se sale de la foto ni se acerca de más, y vuelve a entrar entera.
        (e.x, e.y) = (-50.0, 5000.0);
        e.limitar(600.0, 1000.0);
        assert_eq!(e, Encuadre { x: 0.0, y: 700.0, lado: 300.0 });
        e.acercar(100.0, 0.5, 0.5, 600.0, 1000.0);
        assert_eq!(e.lado, MIN_LADO);
        e.acercar(0.001, 0.0, 0.0, 600.0, 1000.0);
        assert_eq!((e.lado, e.y), (600.0, 400.0));
    }

    fn jpeg(w: u32, h: u32) -> Vec<u8> {
        let i = RgbImage::from_fn(w, h, |x, _| image::Rgb(if x < w / 2 { [250, 10, 10] } else { [10, 10, 250] }));
        let mut b = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut b, 95).encode_image(&i).unwrap();
        b
    }

    /// Un Exif con sólo la orientación, después del comienzo del JPEG.
    fn con_orientacion(b: &[u8], o: u8) -> Vec<u8> {
        let mut e = b"Exif\0\0MM\0*\0\0\0\x08\0\x01\x01\x12\0\x03\0\0\0\x01\0".to_vec();
        e.extend([o, 0, 0, 0, 0, 0, 0]);
        let largo = (e.len() as u16 + 2).to_be_bytes();
        [&b[..2], &[0xFF, 0xE1], &largo, &e, &b[2..]].concat()
    }

    #[test]
    fn la_foto_del_telefono_queda_derecha() {
        let b = jpeg(400, 200);
        assert_eq!((orientacion(&b), leer(&b).unwrap().dimensions()), (1, (400, 200)));
        let g = con_orientacion(&b, 6);
        assert_eq!(orientacion(&g), 6);
        let i = leer(&g).unwrap();
        // Girada a la derecha: lo que estaba a la izquierda queda arriba.
        assert_eq!(i.dimensions(), (200, 400));
        assert!(i.get_pixel(100, 50)[0] > 200 && i.get_pixel(100, 350)[2] > 200);
        // Cortada en cualquier lado no rompe nada.
        for k in 0..60 {
            orientacion(&g[..k]);
        }
    }

    #[test]
    fn las_que_no_sirven() {
        assert!(leer(b"hola").unwrap_err().contains("JPG"));
        assert!(leer(b"\0\0\0\x18ftypheic").unwrap_err().contains("HEIC"));
        assert!(leer(&jpeg(60, 60)).unwrap_err().contains("chica"));
        let g = leer(&jpeg(2800, 1400)).unwrap();
        assert_eq!(g.dimensions(), (1400, 700));
    }

    #[test]
    fn recorte_y_pasos() {
        let i = leer(&jpeg(400, 200)).unwrap();
        // La mitad izquierda, roja: en el formato en que viaja, Cr alto.
        let b = recortar(&i, Encuadre { x: 0.0, y: 0.0, lado: 180.0 });
        assert_eq!(b.len(), ao_protocol::foto::LARGO);
        assert!(b[b.len() - 100] > 200);
        let m = |estado, quedan, dibujos| MiFoto { servicio: true, estado, quedan, dibujos };
        for (x, mandando, otra, p) in [
            (m(estado::NADA, 0, 0), false, false, Paso::Foto),
            (m(estado::COMPRADA, 2, 0), false, false, Paso::Foto),
            (m(estado::COMPRADA, 2, 0), true, false, Paso::Mandando),
            (m(estado::DIBUJANDO, 1, 1), false, true, Paso::Dibujando),
            (m(estado::COMPRADA, 1, 1), false, false, Paso::Elegir),
            (m(estado::COMPRADA, 1, 1), false, true, Paso::Foto),
            (m(estado::COMPRADA, 0, 2), false, true, Paso::Elegir),
        ] {
            assert_eq!(paso(x, mandando, otra), p, "{x:?}");
        }
        assert_eq!((App::id_de_dibujo(7), App::id_de_dibujo(-1), App::id_de_dibujo(-2)), (7, i32::MAX - 2, i32::MAX - 3));
    }
}
