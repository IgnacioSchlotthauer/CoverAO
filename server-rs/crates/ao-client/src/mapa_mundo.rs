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

/// Estado del mapa del mundo en el cliente.
#[derive(Default)]
pub enum Estado {
    #[default]
    Nada,
    Armando(std::sync::mpsc::Receiver<Result<MapaMundo, String>>),
    Listo(Box<MapaMundo>, [macroquad::texture::Texture2D; 2]),
    Error(String),
}

impl Estado {
    /// Empieza a armarlo en otro hilo.
    pub fn armar(dir: PathBuf, minimapa: Vec<u32>, cache: Option<PathBuf>) -> Estado {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(obtener(&dir, &minimapa, cache.as_deref()));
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
            Ok(mm) => {
                let tex = |p: &Plano| {
                    let t = macroquad::texture::Texture2D::from_rgba8(p.ancho().max(1) as u16, p.alto().max(1) as u16, &p.rgba);
                    t.set_filter(macroquad::texture::FilterMode::Linear);
                    t
                };
                let t = [tex(&mm.superficie), tex(&mm.inframundo)];
                Estado::Listo(Box::new(mm), t)
            }
            Err(e) => Estado::Error(e),
        };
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
