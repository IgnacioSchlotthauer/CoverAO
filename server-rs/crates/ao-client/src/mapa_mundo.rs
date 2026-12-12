//! Mapa del mundo armado con los mapas del juego.
//!
//! La grilla es la de `Init/mapsworlddata.ini` del cliente viejo: `[INIT]` dice cuántos mapas
//! hay de ancho y de alto en la superficie (`WorldXMaps`, `WorldYMaps`) y en el inframundo
//! (`UWorldXMaps`, `UWorldYMaps`), y `[WORLDMAP]` da el número de mapa de cada casilla, primero
//! la superficie fila por fila y después el inframundo. Cada mapa se dibuja como el minimapa
//! (el color de `minimap.dat` de cada gráfico de las capas 1, 2 y 4), reducido a
//! [`LADO`]×[`LADO`] píxeles. Se arma en otro hilo la primera vez que se abre la ventana y
//! se guarda en un archivo al lado de la configuración; mientras los mapas no cambien se usa
//! ese archivo.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// Píxeles por mapa en la imagen (cada píxel es un cuadrado de 2×2 baldosas).
pub const LADO: usize = 50;
const BALDOSAS_POR_PIXEL: usize = 100 / LADO;

/// La superficie o el inframundo.
#[derive(Debug, Clone, PartialEq)]
pub struct Plano {
    pub cols: usize,
    pub filas: usize,
    /// Número de mapa de cada casilla (fila por fila); 0 = vacía.
    pub mapas: Vec<i16>,
    /// Nombre de cada casilla (el del `.csm`).
    pub nombres: Vec<String>,
    /// Imagen RGBA de `cols*LADO` × `filas*LADO`.
    pub rgba: Vec<u8>,
}

impl Plano {
    pub fn ancho(&self) -> usize {
        self.cols * LADO
    }
    pub fn alto(&self) -> usize {
        self.filas * LADO
    }
    /// Casilla (columna, fila) del mapa `n`, si está en este plano.
    pub fn casilla_de(&self, n: i16) -> Option<(usize, usize)> {
        let i = self.mapas.iter().position(|&m| m == n && n > 0)?;
        Some((i % self.cols, i / self.cols))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct MapaMundo {
    pub superficie: Plano,
    pub inframundo: Plano,
}

/// Grilla leída de `mapsworlddata.ini`: (columnas, filas, mapas) de la superficie y del
/// inframundo.
pub type Grilla = [(usize, usize, Vec<i16>); 2];

pub fn leer_grilla(ini: &str) -> Option<Grilla> {
    let mut seccion = String::new();
    let mut valores: std::collections::HashMap<(String, String), String> = Default::default();
    for linea in ini.lines() {
        let l = linea.trim();
        if l.starts_with('[') && l.ends_with(']') {
            seccion = l[1..l.len() - 1].trim().to_uppercase();
        } else if let Some((k, v)) = l.split_once('=') {
            valores.insert((seccion.clone(), k.trim().to_uppercase()), v.trim().to_string());
        }
    }
    let num = |s: &str, k: &str| valores.get(&(s.to_string(), k.to_string())).and_then(|v| v.parse::<usize>().ok());
    let (sx, sy) = (num("INIT", "WORLDXMAPS")?, num("INIT", "WORLDYMAPS")?);
    let (ux, uy) = (num("INIT", "UWORLDXMAPS").unwrap_or(0), num("INIT", "UWORLDYMAPS").unwrap_or(0));
    if sx == 0 || sy == 0 || sx * sy > 10_000 || ux * uy > 10_000 {
        return None;
    }
    let mapa = |i: usize| num("WORLDMAP", &i.to_string()).unwrap_or(0).min(i16::MAX as usize) as i16;
    let sup: Vec<i16> = (1..=sx * sy).map(mapa).collect();
    let inf: Vec<i16> = (sx * sy + 1..=sx * sy + ux * uy).map(mapa).collect();
    Some([(sx, sy, sup), (ux, uy, inf)])
}

/// Color de cada gráfico en el minimapa (`minimap.dat`, `0x00BBGGRR`).
fn color(minimapa: &[u32], g: i32) -> Option<[u8; 4]> {
    let c = *minimapa.get(usize::try_from(g).ok()?)?;
    Some([(c & 0xFF) as u8, ((c >> 8) & 0xFF) as u8, ((c >> 16) & 0xFF) as u8, 255])
}

/// Dibuja un mapa en `LADO`×`LADO` píxeles, como el minimapa: el piso y, encima, las capas 2
/// y 4 donde tienen color.
pub fn pintar_mapa(m: &ao_recursos::csm::Mapa, minimapa: &[u32]) -> Vec<[u8; 4]> {
    let mut baldosas = vec![[0u8, 0, 0, 255]; 100 * 100];
    let poner = |b: &mut Vec<[u8; 4]>, x: i32, y: i32, c: [u8; 4]| {
        if (1..=100).contains(&x) && (1..=100).contains(&y) {
            b[((y - 1) * 100 + (x - 1)) as usize] = c;
        }
    };
    let (ancho, x0, y0) = (m.ancho().max(1), m.tam[1] as i32, m.tam[3] as i32);
    for (i, &g) in m.l1.iter().enumerate() {
        if g > 0 {
            if let Some(c) = color(minimapa, g) {
                poner(&mut baldosas, x0 + (i % ancho) as i32, y0 + (i / ancho) as i32, c);
            }
        }
    }
    for k in [0usize, 2] {
        for &(x, y, g) in &m.capas[k] {
            if let Some(c) = color(minimapa, g).filter(|c| c[..3] != [0, 0, 0]) {
                poner(&mut baldosas, x as i32, y as i32, c);
            }
        }
    }
    let mut out = Vec::with_capacity(LADO * LADO);
    for py in 0..LADO {
        for px in 0..LADO {
            out.push(baldosas[py * BALDOSAS_POR_PIXEL * 100 + px * BALDOSAS_POR_PIXEL]);
        }
    }
    out
}

/// Clave del archivo guardado: cambia si cambia la grilla, los colores o algún mapa.
fn clave(dir: &Path, ini: &str, minimapa: &[u32], grilla: &Grilla) -> u64 {
    let mut h = DefaultHasher::new();
    "mapa-mundo-1".hash(&mut h);
    LADO.hash(&mut h);
    ini.hash(&mut h);
    minimapa.hash(&mut h);
    for (_, _, mapas) in grilla {
        for &n in mapas {
            let md = std::fs::metadata(ruta_mapa(dir, n)).ok();
            n.hash(&mut h);
            md.as_ref().map(|m| m.len()).hash(&mut h);
            md.and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs()).hash(&mut h);
        }
    }
    h.finish()
}

fn ruta_mapa(dir: &Path, n: i16) -> PathBuf {
    ao_recursos::buscar(dir, &format!("Recursos/mapa{n}.csm"))
}

fn armar_plano(dir: &Path, minimapa: &[u32], cols: usize, filas: usize, mapas: &[i16]) -> Plano {
    let (w, h) = (cols * LADO, filas * LADO);
    let mut rgba = vec![0u8; w * h * 4];
    let mut nombres = vec![String::new(); mapas.len()];
    for (i, &n) in mapas.iter().enumerate() {
        if n <= 0 {
            continue;
        }
        let Ok(b) = std::fs::read(ruta_mapa(dir, n)) else { continue };
        let Ok(m) = ao_recursos::csm::Mapa::leer(&b) else { continue };
        nombres[i] = m.info.nombre.trim().to_string();
        let px = pintar_mapa(&m, minimapa);
        let (cx, cy) = ((i % cols) * LADO, (i / cols) * LADO);
        for y in 0..LADO {
            for x in 0..LADO {
                let o = ((cy + y) * w + cx + x) * 4;
                rgba[o..o + 4].copy_from_slice(&px[y * LADO + x]);
            }
        }
    }
    Plano { cols, filas, mapas: mapas.to_vec(), nombres, rgba }
}

/// Arma el mapa del mundo (o lo lee de `cache` si los mapas no cambiaron) y guarda el
/// resultado en `cache`.
pub fn obtener(dir: &Path, minimapa: &[u32], cache: Option<&Path>) -> Result<MapaMundo, String> {
    let ruta_ini = ao_recursos::buscar(dir, "Init/mapsworlddata.ini");
    let bytes = std::fs::read(&ruta_ini).map_err(|e| format!("No se encontró Init/mapsworlddata.ini ({e})."))?;
    let ini: String = bytes.iter().map(|&b| b as char).collect();
    let grilla = leer_grilla(&ini).ok_or("Init/mapsworlddata.ini no tiene la grilla del mundo.")?;
    let k = clave(dir, &ini, minimapa, &grilla);
    if let Some(m) = cache.and_then(|c| std::fs::read(c).ok()).and_then(|b| desde_bytes(&b, k)) {
        return Ok(m);
    }
    let [(sx, sy, sup), (ux, uy, inf)] = &grilla;
    let mm = MapaMundo {
        superficie: armar_plano(dir, minimapa, *sx, *sy, sup),
        inframundo: armar_plano(dir, minimapa, *ux, *uy, inf),
    };
    if let Some(c) = cache {
        // Si no se puede guardar, se vuelve a armar la próxima vez.
        let b = a_bytes(&mm, k);
        if !b.is_empty() {
            let _ = std::fs::write(c, b);
        }
    }
    Ok(mm)
}

/// El mapa del mundo listo para mostrar, con lo que eligió el jugador.
pub struct Vista {
    pub mm: MapaMundo,
    pub tex: [macroquad::texture::Texture2D; 2],
    /// `Init/coverao-datos.json` (criaturas, oro, experiencia, drops); `None` si no está.
    pub datos: Option<crate::datos_juego::DatosJuego>,
    /// Mapa elegido con un click (se muestra su panel).
    pub elegido: Option<i16>,
    /// Criatura abierta en el panel (se ven sus drops).
    pub npc_abierto: Option<i32>,
    /// Desplazamiento de la lista del panel, en píxeles.
    pub scroll: f32,
}

type Armado = Result<(MapaMundo, Option<crate::datos_juego::DatosJuego>), String>;

/// Estado del mapa del mundo en el cliente.
#[derive(Default)]
pub enum Estado {
    #[default]
    Nada,
    Armando(std::sync::mpsc::Receiver<Armado>),
    Listo(Box<Vista>),
    Error(String),
}

impl Estado {
    /// Empieza a armarlo en otro hilo (y a leer los datos del juego).
    pub fn armar(dir: PathBuf, minimapa: Vec<u32>, cache: Option<PathBuf>) -> Estado {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let r = obtener(&dir, &minimapa, cache.as_deref()).map(|mm| (mm, crate::datos_juego::DatosJuego::cargar(&dir)));
            let _ = tx.send(r);
        });
        Estado::Armando(rx)
    }

    /// Si terminó de armarse, crea las texturas.
    pub fn atender(&mut self) {
        let Estado::Armando(rx) = self else { return };
        let r = match rx.try_recv() {
            Ok(r) => r,
            Err(std::sync::mpsc::TryRecvError::Empty) => return,
            Err(_) => Err("No se pudo armar el mapa del mundo.".to_string()),
        };
        *self = match r {
            Ok((mm, datos)) => {
                let tex = |p: &Plano| {
                    let t = macroquad::texture::Texture2D::from_rgba8(p.ancho().max(1) as u16, p.alto().max(1) as u16, &p.rgba);
                    t.set_filter(macroquad::texture::FilterMode::Linear);
                    t
                };
                let tex = [tex(&mm.superficie), tex(&mm.inframundo)];
                Estado::Listo(Box::new(Vista { mm, tex, datos, elegido: None, npc_abierto: None, scroll: 0.0 }))
            }
            Err(e) => Estado::Error(e),
        };
    }
}

// ---------------------------------------------------------------------- Ventana

use crate::app::App;
use crate::datos_juego::{miles, porcentaje, DatosJuego, NpcInfo};
use crate::ui::{r, R, C_BORDE, C_BORDE_OSCURO, C_GRIS, C_TEXTO, C_TITULO};
use macroquad::prelude::{get_time, Color, BLACK, WHITE};

const AMARILLO: Color = Color::new(1.0, 0.86, 0.1, 1.0);
const CELESTE: Color = Color::new(0.45, 0.85, 1.0, 1.0);
const PIEDRA: Color = Color::new(0.20, 0.17, 0.13, 0.98);
const PERGAMINO: Color = Color::new(0.10, 0.08, 0.06, 0.97);
const ROJIZO: Color = Color::new(0.93, 0.50, 0.40, 1.0);
const VERDE: Color = Color::new(0.50, 0.85, 0.45, 1.0);
const ANCHO_PANEL: f32 = 300.0;

/// Fila de la lista del panel.
enum Fila<'a> {
    Titulo(String),
    Criatura(i32, u32, &'a NpcInfo),
    Drop(i32, String, i32, f64),
    SinDrops,
    Habitante(u32, &'a NpcInfo),
    Texto(String, Color),
}

impl Fila<'_> {
    fn alto(&self) -> f32 {
        match self {
            Fila::Titulo(_) => 22.0,
            Fila::Criatura(..) => 34.0,
            Fila::Drop(..) => 20.0,
            Fila::SinDrops | Fila::Habitante(..) | Fila::Texto(..) => 16.0,
        }
    }
}

fn zona_texto(z: &str) -> String {
    match z {
        "ciudad" => "Ciudad".into(),
        "campo" => "Campo".into(),
        "dungeon" => "Dungeon".into(),
        "" => "Zona desconocida".into(),
        otra => {
            let mut c = otra.chars();
            c.next().map(|p| p.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    }
}

/// Recorta `s` con "…" para que entre en `ancho`.
fn cortar(ui: &crate::ui::Ui, s: &str, ancho: f32, tam: f32) -> String {
    if ui.ancho_texto(s, tam) <= ancho {
        return s.to_string();
    }
    let mut t: String = s.to_string();
    while !t.is_empty() && ui.ancho_texto(&format!("{t}…"), tam) > ancho {
        t.pop();
    }
    format!("{t}…")
}

impl App {
    /// Dibuja el mapa del mundo dentro de `caja` (con el panel del mapa elegido, si hay) y
    /// devuelve el texto del pie (dónde está el jugador o qué mapa tiene el mouse encima).
    pub fn dibujar_mapa_mundo(&mut self, caja: R) -> String {
        if matches!(self.mapa_mundo, Estado::Nada) {
            let cache = self.ruta_cfg.parent().map(|d| d.join("mapa-del-mundo.cache"));
            self.mapa_mundo = Estado::armar(self.r.dir.clone(), self.r.graficos.minimapa.clone(), cache);
        }
        self.mapa_mundo.atender();
        let mut pie = format!("Estás en {} (mapa {}, {}, {})", self.mundo.nombre_mapa, self.mundo.mapa, self.mundo.user_x, self.mundo.user_y);
        let mut est = std::mem::take(&mut self.mapa_mundo);
        match &mut est {
            Estado::Listo(v) => self.dibujar_vista(v, caja, &mut pie),
            Estado::Error(e) => self.ui.texto_centrado(e, 420.0, 290.0, 13.0, BLACK),
            _ => self.ui.texto_centrado("Armando el mapa del mundo con los mapas del juego…", 420.0, 290.0, 13.0, BLACK),
        }
        self.mapa_mundo = est;
        pie
    }

    fn dibujar_vista(&mut self, v: &mut Vista, caja: R, pie: &mut String) {
        let aca = self.mundo.mapa;
        // Si el jugador está en el inframundo y no eligió, se muestra ese.
        let capa = match self.v.mapa_capa {
            0 | 1 => self.v.mapa_capa as usize,
            _ => usize::from(v.mm.superficie.casilla_de(aca).is_none() && v.mm.inframundo.casilla_de(aca).is_some()),
        };
        self.v.mapa_capa = capa as u8;
        let plano = if capa == 1 { &v.mm.inframundo } else { &v.mm.superficie };

        // Encabezado: dónde está el jugador.
        let cab = r(caja.x, caja.y, caja.w, 22.0);
        self.ui.rect(cab, PIEDRA);
        self.ui.borde(cab, C_BORDE_OSCURO);
        let nombre_aca = if self.mundo.nombre_mapa.trim().is_empty() {
            plano.casilla_de(aca).map(|(x, y)| plano.nombres[y * plano.cols + x].clone()).unwrap_or_default()
        } else {
            self.mundo.nombre_mapa.clone()
        };
        let t = format!("Estás en {} — mapa {}", nombre_aca, aca);
        self.ui.texto_ex(&t, cab.x + 8.0, cab.y + 4.0, 13.0, AMARILLO, true);
        let ayuda = if v.datos.is_some() { "Click en un mapa: criaturas, oro, experiencia y drops" } else { "Click en un mapa para ver su información" };
        let w = self.ui.ancho_texto(ayuda, 11.0);
        if w + self.ui.ancho_texto_ex(&t, 13.0, true) + 30.0 < cab.w {
            self.ui.texto(ayuda, cab.x + cab.w - w - 8.0, cab.y + 5.0, 11.0, C_GRIS);
        }

        // El mapa, achicado si está el panel.
        let con_panel = v.elegido.is_some();
        let zona = r(caja.x, caja.y + 26.0, caja.w - if con_panel { ANCHO_PANEL + 6.0 } else { 0.0 }, caja.h - 26.0);
        let (w, h) = (plano.ancho() as f32, plano.alto() as f32);
        let esc = (zona.w / w).min(zona.h / h);
        let dest = r(zona.x + (zona.w - w * esc) / 2.0, zona.y + (zona.h - h * esc) / 2.0, w * esc, h * esc);
        self.ui.rect(dest, BLACK);
        self.ui.imagen(&v.tex[capa], dest, WHITE);
        let lado = LADO as f32 * esc;
        let celda = |cx: usize, cy: usize| r(dest.x + cx as f32 * lado, dest.y + cy as f32 * lado, lado, lado);
        let grueso = |ui: &crate::ui::Ui, a: R, g: f32, c: Color| {
            for i in 0..g as i32 {
                let d = i as f32;
                ui.borde(r(a.x - d, a.y - d, a.w + 2.0 * d, a.h + 2.0 * d), c);
            }
        };
        if let Some((cx, cy)) = v.elegido.and_then(|n| plano.casilla_de(n)) {
            grueso(&self.ui, celda(cx, cy), 2.0, CELESTE);
        }
        let mut etiqueta = None;
        if let Some((cx, cy)) = plano.casilla_de(aca) {
            let c = celda(cx, cy);
            self.ui.borde(r(c.x - 4.0, c.y - 4.0, c.w + 8.0, c.h + 8.0), BLACK);
            grueso(&self.ui, c, 3.0, AMARILLO);
            if (get_time() * 2.0) as i64 % 2 == 0 {
                let px = c.x + (self.mundo.user_x as f32 - 1.0) / 100.0 * lado;
                let py = c.y + (self.mundo.user_y as f32 - 1.0) / 100.0 * lado;
                self.ui.rect(r(px - 2.0, py - 2.0, 5.0, 5.0), Color::new(1.0, 0.0, 0.0, 1.0));
            }
            etiqueta = Some(c);
        } else if v.mm.superficie.casilla_de(aca).is_some() {
            pie.push_str(" — en la superficie (ícono de arriba)");
        } else if v.mm.inframundo.casilla_de(aca).is_some() {
            pie.push_str(" — en el inframundo (ícono de abajo)");
        } else {
            pie.push_str(" — este mapa no figura en el mapa del mundo");
        }

        // Mouse encima: nombre del mapa; click: panel.
        let mut globo = None;
        if dest.contiene(self.ui.mouse) {
            let cx = ((self.ui.mouse.x - dest.x) / lado) as usize;
            let cy = ((self.ui.mouse.y - dest.y) / lado) as usize;
            let i = cy * plano.cols + cx;
            if let (true, Some(&n)) = (cx < plano.cols, plano.mapas.get(i)) {
                if n > 0 {
                    let nombre = plano.nombres.get(i).cloned().unwrap_or_default();
                    self.ui.borde(celda(cx, cy), WHITE);
                    *pie = format!("Mapa {n}: {nombre} — click para ver sus criaturas");
                    let extra = match v.datos.as_ref().and_then(|d| d.mapa(n as i32)) {
                        Some(m) => {
                            let k: u32 = m.npcs.iter().filter(|e| v.datos.as_ref().and_then(|d| d.npc(e.npc)).is_some_and(|x| x.atacable)).map(|e| e.cantidad).sum();
                            if k > 0 {
                                format!(" · {k} criaturas")
                            } else {
                                String::new()
                            }
                        }
                        None => String::new(),
                    };
                    globo = Some(format!("{nombre} (mapa {n}){extra}"));
                    if self.ui.click && !self.ui.click_usado {
                        self.ui.click_usado = true;
                        self.son.wav_nombre("click", 0);
                        if v.elegido != Some(n) {
                            v.elegido = Some(n);
                            v.npc_abierto = None;
                            v.scroll = 0.0;
                        }
                    }
                }
            }
        }
        if let Some(c) = etiqueta {
            let t = "Estás acá";
            let tw = self.ui.ancho_texto_ex(t, 12.0, true);
            let x = (c.x + c.w / 2.0 - tw / 2.0).clamp(dest.x, dest.x + dest.w - tw);
            let y = if c.y - 20.0 >= dest.y { c.y - 20.0 } else { c.y + c.h + 6.0 };
            self.ui.rect(r(x - 3.0, y - 1.0, tw + 6.0, 15.0), Color::new(0.0, 0.0, 0.0, 0.75));
            self.ui.texto_ex(t, x, y, 12.0, AMARILLO, true);
        }

        if let Some(n) = v.elegido {
            let a = r(caja.x + caja.w - ANCHO_PANEL, caja.y + 26.0, ANCHO_PANEL, caja.h - 26.0);
            let nombre = [&v.mm.superficie, &v.mm.inframundo]
                .iter()
                .find_map(|p| p.casilla_de(n).map(|(x, y)| p.nombres[y * p.cols + x].clone()))
                .unwrap_or_default();
            if self.panel_mapa(v, a, n, &nombre, n == aca) {
                v.elegido = None;
                v.npc_abierto = None;
            }
        }

        if let Some(t) = globo {
            let tw = self.ui.ancho_texto(&t, 12.0);
            let x = (self.ui.mouse.x + 14.0).min(caja.x + caja.w - tw - 8.0);
            let y = (self.ui.mouse.y + 16.0).min(caja.y + caja.h - 18.0);
            self.ui.rect(r(x - 4.0, y - 2.0, tw + 8.0, 17.0), PERGAMINO);
            self.ui.borde(r(x - 4.0, y - 2.0, tw + 8.0, 17.0), C_BORDE);
            self.ui.texto(&t, x, y, 12.0, C_TEXTO);
        }
    }

    /// Panel del mapa elegido. Devuelve `true` si hay que cerrarlo.
    fn panel_mapa(&mut self, v: &mut Vista, a: R, n: i16, nombre: &str, es_aca: bool) -> bool {
        // Marco de piedra con el interior oscuro.
        self.ui.rect(a, PIEDRA);
        self.ui.borde(a, C_BORDE);
        self.ui.borde(r(a.x + 3.0, a.y + 3.0, a.w - 6.0, a.h - 6.0), C_BORDE_OSCURO);
        let dentro = r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 12.0);
        self.ui.rect(dentro, PERGAMINO);
        let x = dentro.x + 8.0;
        let ancho = dentro.w - 16.0;
        let datos: Option<&DatosJuego> = v.datos.as_ref();
        let info = datos.and_then(|d| d.mapa(n as i32));
        let nombre = info.map(|m| m.nombre.clone()).filter(|s| !s.is_empty()).unwrap_or_else(|| nombre.to_string());
        let mut y = dentro.y + 6.0;
        let t = cortar(&self.ui, if nombre.is_empty() { "Mapa sin nombre" } else { &nombre }, ancho, 15.0);
        self.ui.texto_ex(&t, x, y, 15.0, C_TITULO, true);
        y += 19.0;
        let mut sub = format!("Mapa {n}");
        if es_aca {
            sub.push_str(" — Estás acá");
        }
        self.ui.texto_ex(&sub, x, y, 12.0, if es_aca { AMARILLO } else { C_GRIS }, es_aca);
        y += 17.0;
        if let Some(m) = info {
            let mut z = zona_texto(&m.zona);
            if !m.terreno.is_empty() {
                z.push_str(&format!(" · {}", m.terreno));
            }
            self.ui.texto(&z, x, y, 12.0, C_TEXTO);
            y += 16.0;
            if !m.faccion.is_empty() {
                let (txt, col) = match m.faccion.as_str() {
                    "Real" => ("Sagrada Orden: sus guardias atacan a renegados y republicanos", C_TEXTO),
                    "Milicia" => ("Milicia: sus guardias atacan a renegados y ciudadanos", C_TEXTO),
                    "Caos" => ("Caos: sus guardias atacan a ciudadanos y republicanos", ROJIZO),
                    _ => ("Ciudad neutral", VERDE),
                };
                self.ui.texto(&cortar(&self.ui, txt, ancho, 12.0), x, y, 12.0, col);
                y += 16.0;
            }
            let (seg, col) = if m.ciudad_segura && m.faccion == "Neutral" {
                ("Segura para todos: no se puede atacar a otros jugadores", VERDE)
            } else if m.ciudad_segura {
                ("Segura para los de su facción; insegura para sus enemigos", VERDE)
            } else if !m.pk {
                ("Segura: no se puede atacar a otros jugadores", VERDE)
            } else if m.zona_segura {
                ("Insegura (con partes seguras)", ROJIZO)
            } else {
                ("Insegura: se puede atacar a otros jugadores", ROJIZO)
            };
            self.ui.texto(&cortar(&self.ui, seg, ancho, 12.0), x, y, 12.0, col);
            y += 18.0;
        }
        self.ui.rect(r(x, y, ancho, 1.0), C_BORDE_OSCURO);
        y += 5.0;

        // Lista de criaturas (con los drops de la abierta).
        let mut filas: Vec<Fila> = Vec::new();
        match (datos, info) {
            (None, _) => {
                for l in self.ui.envolver("No están los datos del juego (Init/coverao-datos.json). Llegan con la próxima actualización del cliente.", ancho, 12.0) {
                    filas.push(Fila::Texto(l, C_GRIS));
                }
            }
            (Some(_), None) => filas.push(Fila::Texto("No hay datos de este mapa.".into(), C_GRIS)),
            (Some(d), Some(m)) => {
                let mut criaturas: Vec<(i32, u32, &NpcInfo)> = Vec::new();
                let mut habitantes: Vec<(u32, &NpcInfo)> = Vec::new();
                for e in &m.npcs {
                    if let Some(c) = d.npc(e.npc) {
                        if c.atacable {
                            criaturas.push((e.npc, e.cantidad, c));
                        } else {
                            habitantes.push((e.cantidad, c));
                        }
                    }
                }
                criaturas.sort_by(|a, b| b.2.exp.cmp(&a.2.exp).then(a.2.nombre.cmp(&b.2.nombre)));
                habitantes.sort_by(|a, b| a.1.nombre.cmp(&b.1.nombre));
                filas.push(Fila::Titulo(format!("Criaturas ({})", criaturas.iter().map(|c| c.1).sum::<u32>())));
                if criaturas.is_empty() {
                    filas.push(Fila::Texto("No hay criaturas para cazar.".into(), C_GRIS));
                }
                for (id, k, c) in criaturas {
                    filas.push(Fila::Criatura(id, k, c));
                    if v.npc_abierto == Some(id) {
                        if c.drops.is_empty() {
                            filas.push(Fila::SinDrops);
                        }
                        for dr in &c.drops {
                            let grh = d.objeto(dr.obj).map(|o| o.grh).unwrap_or(0);
                            filas.push(Fila::Drop(grh, dr.nombre.clone(), dr.cantidad, dr.probabilidad));
                        }
                    }
                }
                let prob = v.npc_abierto.and_then(|id| d.npc(id)).and_then(|c| c.drops.first()).map(|dr| porcentaje(dr.probabilidad));
                if let Some(p) = prob {
                    filas.push(Fila::Texto(String::new(), C_GRIS));
                    let nota = format!("Cada objeto tiene {p} de probabilidad de caer cada vez que muere la criatura (se tira cada uno por separado, con la cantidad entera).");
                    for l in self.ui.envolver(&nota, ancho, 12.0) {
                        filas.push(Fila::Texto(l, C_GRIS));
                    }
                }
                if !habitantes.is_empty() {
                    filas.push(Fila::Titulo("Habitantes".into()));
                    for (k, c) in habitantes {
                        filas.push(Fila::Habitante(k, c));
                    }
                }
            }
        }
        let volver = r(dentro.x + dentro.w / 2.0 - 50.0, dentro.y + dentro.h - 28.0, 100.0, 22.0);
        let lista = r(dentro.x + 2.0, y, dentro.w - 4.0, volver.y - 6.0 - y);
        let total: f32 = filas.iter().map(Fila::alto).sum();
        let max = (total - lista.h).max(0.0);
        if lista.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.scroll -= self.ui.rueda.signum() * 34.0;
        }
        v.scroll = v.scroll.clamp(0.0, max);
        self.ui.recortar(Some(lista));
        let mut fy = lista.y - v.scroll;
        let mut abrir = None;
        let mut ayuda = None;
        for f in &filas {
            let al = f.alto();
            let fila = r(lista.x, fy, lista.w - 6.0, al);
            let visible = fy + al > lista.y && fy < lista.y + lista.h;
            let encima = visible && fila.contiene(self.ui.mouse) && lista.contiene(self.ui.mouse);
            if visible {
                match f {
                    Fila::Titulo(t) => {
                        self.ui.texto_ex(t, x, fy + 4.0, 13.0, C_TITULO, true);
                        self.ui.rect(r(x, fy + 19.0, ancho, 1.0), C_BORDE_OSCURO);
                    }
                    Fila::Criatura(id, k, c) => {
                        let abierta = v.npc_abierto == Some(*id);
                        if abierta {
                            self.ui.rect(fila, Color::new(0.55, 0.40, 0.15, 0.35));
                        } else if encima {
                            self.ui.rect(fila, Color::new(1.0, 1.0, 1.0, 0.07));
                        }
                        let flecha = if abierta { "-" } else { "+" };
                        self.ui.texto_ex(flecha, x + 1.0, fy + 1.0, 13.0, C_BORDE, true);
                        let col = if c.hostil { ROJIZO } else { C_TEXTO };
                        let t = if *k > 1 { format!("{} ×{k}", c.nombre) } else { c.nombre.clone() };
                        self.ui.texto_ex(&cortar(&self.ui, &t, ancho - 14.0, 13.0), x + 14.0, fy + 1.0, 13.0, col, true);
                        let st = format!("Vida {} · Exp {} · Oro {}", miles(c.vida), miles(c.exp), miles(c.oro));
                        self.ui.texto(&cortar(&self.ui, &st, ancho - 14.0, 11.0), x + 14.0, fy + 17.0, 11.0, C_GRIS);
                        if encima {
                            let suelta = if c.drops.is_empty() { "no suelta objetos" } else { "click para ver qué suelta" };
                            ayuda = Some(format!("{}: golpe {}-{}, defensa {} — {suelta}", c.nombre, c.min_hit, c.max_hit, c.defensa));
                            if self.ui.click && !self.ui.click_usado {
                                self.ui.click_usado = true;
                                abrir = Some(if abierta { None } else { Some(*id) });
                            }
                        }
                    }
                    Fila::Drop(grh, nombre, cant, p) => {
                        if *grh > 0 {
                            self.grh_ui(*grh, x + 14.0, fy + 2.0, 16.0, 16.0, WHITE);
                        }
                        let pt = porcentaje(*p);
                        let pw = self.ui.ancho_texto_ex(&pt, 12.0, true);
                        let t = if *cant > 1 { format!("{nombre} ×{}", miles(*cant as i64)) } else { nombre.clone() };
                        self.ui.texto(&cortar(&self.ui, &t, ancho - 40.0 - pw, 12.0), x + 34.0, fy + 3.0, 12.0, C_TEXTO);
                        self.ui.texto_ex(&pt, x + ancho - pw, fy + 3.0, 12.0, AMARILLO, true);
                        if encima {
                            ayuda = Some(format!("{nombre}: {pt} de probabilidad cada vez que muere (cada objeto por separado)"));
                        }
                    }
                    Fila::SinDrops => self.ui.texto("No suelta objetos.", x + 14.0, fy + 1.0, 12.0, C_GRIS),
                    Fila::Habitante(k, c) => {
                        let t = if *k > 1 { format!("{} ×{k}", c.nombre) } else { c.nombre.clone() };
                        self.ui.texto(&cortar(&self.ui, &t, ancho, 12.0), x, fy + 1.0, 12.0, C_TEXTO);
                    }
                    Fila::Texto(t, c) => self.ui.texto(t, x, fy + 1.0, 12.0, *c),
                }
            }
            fy += al;
        }
        self.ui.recortar(None);
        if let Some(a) = abrir {
            v.npc_abierto = a;
        }
        if let Some(t) = ayuda {
            self.ui.ayuda = Some(t);
        }
        if max > 0.0 {
            let barra = r(lista.x + lista.w - 4.0, lista.y, 3.0, lista.h);
            self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.5));
            let hh = (lista.h * lista.h / total).max(12.0);
            let by = lista.y + (lista.h - hh) * (v.scroll / max);
            self.ui.rect(r(barra.x, by, 3.0, hh), C_BORDE);
        }
        let mut cerrar = self.ui.boton(volver, "Volver");
        if self.ui.escape {
            self.ui.escape = false;
            cerrar = true;
        }
        // El click dentro del panel no pasa al mapa de abajo.
        if a.contiene(self.ui.mouse) && self.ui.click {
            self.ui.click_usado = true;
        }
        cerrar
    }
}

// ---------------------------------------------------------------------- Archivo guardado

const MAGIA: &[u8; 8] = b"COVERMM2";

fn a_bytes(mm: &MapaMundo, clave: u64) -> Vec<u8> {
    let mut o = Vec::new();
    o.extend_from_slice(MAGIA);
    o.extend_from_slice(&clave.to_le_bytes());
    for p in [&mm.superficie, &mm.inframundo] {
        o.extend_from_slice(&(p.cols as u32).to_le_bytes());
        o.extend_from_slice(&(p.filas as u32).to_le_bytes());
        for (n, nombre) in p.mapas.iter().zip(&p.nombres) {
            o.extend_from_slice(&n.to_le_bytes());
            let b = nombre.as_bytes();
            let l = b.len().min(255);
            o.push(l as u8);
            o.extend_from_slice(&b[..l]);
        }
        // Paleta de colores y después tramos (repeticiones u8, color u16).
        let px: Vec<[u8; 4]> = p.rgba.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let mut paleta: Vec<[u8; 4]> = Vec::new();
        let mut indice: std::collections::HashMap<[u8; 4], u16> = Default::default();
        let mut tramos = Vec::new();
        let mut i = 0;
        while i < px.len() {
            let mut j = i + 1;
            while j < px.len() && px[j] == px[i] && j - i < u8::MAX as usize {
                j += 1;
            }
            let k = *indice.entry(px[i]).or_insert_with(|| {
                paleta.push(px[i]);
                (paleta.len() - 1).min(u16::MAX as usize) as u16
            });
            tramos.push((j - i) as u8);
            tramos.extend_from_slice(&k.to_le_bytes());
            i = j;
        }
        if paleta.len() > u16::MAX as usize + 1 {
            // No entra en el formato: no se guarda.
            return Vec::new();
        }
        o.extend_from_slice(&(paleta.len() as u32).to_le_bytes());
        for c in &paleta {
            o.extend_from_slice(c);
        }
        o.extend_from_slice(&(tramos.len() as u32).to_le_bytes());
        o.extend_from_slice(&tramos);
    }
    o
}

fn desde_bytes(b: &[u8], clave: u64) -> Option<MapaMundo> {
    let mut p = 0usize;
    let mut tomar = |n: usize| -> Option<&[u8]> {
        let s = b.get(p..p + n)?;
        p += n;
        Some(s)
    };
    if tomar(8)? != MAGIA || u64::from_le_bytes(tomar(8)?.try_into().ok()?) != clave {
        return None;
    }
    let mut planos = Vec::new();
    for _ in 0..2 {
        let cols = u32::from_le_bytes(tomar(4)?.try_into().ok()?) as usize;
        let filas = u32::from_le_bytes(tomar(4)?.try_into().ok()?) as usize;
        if cols * filas > 10_000 {
            return None;
        }
        let mut mapas = Vec::new();
        let mut nombres = Vec::new();
        for _ in 0..cols * filas {
            mapas.push(i16::from_le_bytes(tomar(2)?.try_into().ok()?));
            let l = tomar(1)?[0] as usize;
            nombres.push(String::from_utf8_lossy(tomar(l)?).into_owned());
        }
        let colores = u32::from_le_bytes(tomar(4)?.try_into().ok()?) as usize;
        if colores > u16::MAX as usize + 1 {
            return None;
        }
        let paleta: Vec<[u8; 4]> = tomar(colores * 4)?.chunks_exact(4).map(|c| [c[0], c[1], c[2], c[3]]).collect();
        let largo = u32::from_le_bytes(tomar(4)?.try_into().ok()?) as usize;
        let tramos = tomar(largo)?;
        let total = cols * filas * LADO * LADO * 4;
        let mut rgba = Vec::with_capacity(total);
        for t in tramos.chunks_exact(3) {
            let c = paleta.get(u16::from_le_bytes([t[1], t[2]]) as usize)?;
            for _ in 0..t[0] {
                rgba.extend_from_slice(c);
            }
            if rgba.len() > total {
                return None;
            }
        }
        if rgba.len() != total {
            return None;
        }
        planos.push(Plano { cols, filas, mapas, nombres, rgba });
    }
    let inframundo = planos.pop()?;
    let superficie = planos.pop()?;
    Some(MapaMundo { superficie, inframundo })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grilla_de_ejemplo() {
        let ini = "[INIT]\nWorldXMaps=2\nWorldYMaps=2\nUWorldXMaps=1\nUWorldYMaps=1\n\n[WORLDMAP]\n1=10\n2=11\n3=12\n4=13\n5=99\n";
        let g = leer_grilla(ini).unwrap();
        assert_eq!(g[0], (2, 2, vec![10, 11, 12, 13]));
        assert_eq!(g[1], (1, 1, vec![99]));
    }

    #[test]
    fn guardar_y_leer() {
        let plano = |cols: usize, filas: usize| Plano {
            cols,
            filas,
            mapas: (1..=(cols * filas) as i16).collect(),
            nombres: (0..cols * filas).map(|i| format!("Mapa {i}")).collect(),
            rgba: (0..cols * filas * LADO * LADO * 4).map(|i| (i / 40 % 251) as u8).collect(),
        };
        let mm = MapaMundo { superficie: plano(3, 2), inframundo: plano(1, 1) };
        let b = a_bytes(&mm, 42);
        assert_eq!(desde_bytes(&b, 42), Some(mm));
        assert_eq!(desde_bytes(&b, 43), None);
        assert_eq!(desde_bytes(&b[..b.len() - 1], 42), None);
    }

    /// Con los recursos del cliente viejo (si están): la grilla tiene la superficie de 30×23 y
    /// Ullathorpe (mapa 1) está en ella.
    #[test]
    fn grilla_del_cliente() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cliente");
        let Ok(b) = std::fs::read(dir.join("Init/mapsworlddata.ini")) else { return };
        let ini: String = b.iter().map(|&b| b as char).collect();
        let g = leer_grilla(&ini).unwrap();
        assert_eq!((g[0].0, g[0].1), (30, 23));
        assert!(g[0].2.contains(&1));
        assert_eq!((g[1].0, g[1].1), (8, 8));
    }
}
