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
            valores.insert(
                (seccion.clone(), k.trim().to_uppercase()),
                v.trim().to_string(),
            );
        }
    }
    let num = |s: &str, k: &str| {
        valores
            .get(&(s.to_string(), k.to_string()))
            .and_then(|v| v.parse::<usize>().ok())
    };
    let (sx, sy) = (num("INIT", "WORLDXMAPS")?, num("INIT", "WORLDYMAPS")?);
    let (ux, uy) = (
        num("INIT", "UWORLDXMAPS").unwrap_or(0),
        num("INIT", "UWORLDYMAPS").unwrap_or(0),
    );
    if sx == 0 || sy == 0 || sx * sy > 10_000 || ux * uy > 10_000 {
        return None;
    }
    let mapa = |i: usize| {
        num("WORLDMAP", &i.to_string())
            .unwrap_or(0)
            .min(i16::MAX as usize) as i16
    };
    let sup: Vec<i16> = (1..=sx * sy).map(mapa).collect();
    let inf: Vec<i16> = (sx * sy + 1..=sx * sy + ux * uy).map(mapa).collect();
    Some([(sx, sy, sup), (ux, uy, inf)])
}

/// Color de cada gráfico en el minimapa (`minimap.dat`, `0x00BBGGRR`).
fn color(minimapa: &[u32], g: i32) -> Option<[u8; 4]> {
    let c = *minimapa.get(usize::try_from(g).ok()?)?;
    Some([
        (c & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        ((c >> 16) & 0xFF) as u8,
        255,
    ])
}

/// Dibuja un mapa en `LADO`×`LADO` píxeles, como el minimapa: el piso y, encima, las capas 2
/// y 4 donde tienen color.
pub fn pintar_mapa(m: &ao_recursos::csm::Mapa, minimapa: &[u32]) -> Vec<[u8; 4]> {
    let baldosas = pintar_baldosas(m, minimapa);
    let mut out = Vec::with_capacity(LADO * LADO);
    for py in 0..LADO {
        for px in 0..LADO {
            out.push(baldosas[py * BALDOSAS_POR_PIXEL * 100 + px * BALDOSAS_POR_PIXEL]);
        }
    }
    out
}

/// El mapa entero, una baldosa por píxel (100×100), con los colores del minimapa.
pub fn pintar_baldosas(m: &ao_recursos::csm::Mapa, minimapa: &[u32]) -> Vec<[u8; 4]> {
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
                poner(
                    &mut baldosas,
                    x0 + (i % ancho) as i32,
                    y0 + (i / ancho) as i32,
                    c,
                );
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
    baldosas
}

/// Lado del contorno entre los mapas de un conjunto (en baldosas).
const SEP: usize = 4;

/// Plano de un dungeon o lugar entero (C-173): sus pisos pegados en una grilla.
pub struct Conjunto {
    pub tex: macroquad::texture::Texture2D,
    /// `(mapa, columna, fila)` de cada piso.
    pub pos: Vec<(i16, usize, usize)>,
}

/// Un mapa y sus salidas `(x, y, mapa destino)`.
pub type SalidasDe = (i16, Vec<(i16, i16, i16)>);

/// Ubica los mapas de un grupo en una grilla según sus salidas. Una salida en el borde norte
/// lleva al mapa de arriba, en el sur al de abajo, y lo mismo al oeste y al este; una salida
/// del medio del mapa (escalera, portal) pone el destino a la derecha. Si la casilla está
/// ocupada se corre a la derecha. Los que no se alcanzan van al final de la primera fila.
pub fn ubicar(mapas: &[SalidasDe]) -> Vec<(i16, usize, usize)> {
    use std::collections::HashMap;
    let en_grupo = |m: i16| mapas.iter().any(|(n, _)| *n == m);
    let mut pos: HashMap<i16, (i32, i32)> = HashMap::new();
    let mut ocupado: HashMap<(i32, i32), i16> = HashMap::new();
    let libre_desde = |oc: &HashMap<(i32, i32), i16>, mut c: (i32, i32)| {
        while oc.contains_key(&c) {
            c.0 += 1;
        }
        c
    };
    for &(inicio, _) in mapas {
        if pos.contains_key(&inicio) {
            continue;
        }
        let max_x = ocupado.keys().map(|k| k.0).max().map_or(0, |m| m + 1);
        let c = libre_desde(&ocupado, (max_x, 0));
        pos.insert(inicio, c);
        ocupado.insert(c, inicio);
        let mut cola = std::collections::VecDeque::from([inicio]);
        while let Some(a) = cola.pop_front() {
            let pa = pos[&a];
            let Some((_, salidas)) = mapas.iter().find(|(n, _)| *n == a) else {
                continue;
            };
            for &(x, y, b) in salidas {
                if b == a || !en_grupo(b) || pos.contains_key(&b) {
                    continue;
                }
                let d = if y <= 10 {
                    (0, -1)
                } else if y >= 91 {
                    (0, 1)
                } else if x <= 11 {
                    (-1, 0)
                } else {
                    // Borde este, o escalera/portal del medio: a la derecha.
                    (1, 0)
                };
                let c = libre_desde(&ocupado, (pa.0 + d.0, pa.1 + d.1));
                pos.insert(b, c);
                ocupado.insert(c, b);
                cola.push_back(b);
            }
        }
    }
    let (min_x, min_y) = (
        pos.values().map(|p| p.0).min().unwrap_or(0),
        pos.values().map(|p| p.1).min().unwrap_or(0),
    );
    let mut out: Vec<(i16, usize, usize)> = mapas
        .iter()
        .filter_map(|(n, _)| {
            pos.get(n)
                .map(|p| (*n, (p.0 - min_x) as usize, (p.1 - min_y) as usize))
        })
        .collect();
    out.sort_by_key(|p| (p.2, p.1));
    out
}

/// Plano del grupo de mapas `grupo` (100×100 baldosas por mapa, con un contorno oscuro entre
/// ellos); `None` si no se puede leer ninguno.
fn conjunto_de(dir: &Path, minimapa: &[u32], grupo: &[i16]) -> Option<Conjunto> {
    let mut leidos: Vec<(i16, ao_recursos::csm::Mapa)> = Vec::new();
    for &n in grupo {
        if let Some(m) = std::fs::read(ruta_mapa(dir, n))
            .ok()
            .and_then(|b| ao_recursos::csm::Mapa::leer(&b).ok())
        {
            leidos.push((n, m));
        }
    }
    if leidos.is_empty() {
        return None;
    }
    let salidas: Vec<SalidasDe> = leidos
        .iter()
        .map(|(n, m)| (*n, m.salidas.iter().map(|s| (s.0, s.1, s.2)).collect()))
        .collect();
    let pos = ubicar(&salidas);
    let cols = pos.iter().map(|p| p.1).max().unwrap_or(0) + 1;
    let filas = pos.iter().map(|p| p.2).max().unwrap_or(0) + 1;
    let paso = 100 + SEP;
    let (w, h) = (cols * paso - SEP, filas * paso - SEP);
    // Fondo oscuro: los huecos de la grilla y el contorno entre pisos.
    let mut px: Vec<u8> = [18u8, 14, 10, 255].repeat(w * h);
    for &(n, c, f) in &pos {
        let Some((_, m)) = leidos.iter().find(|(k, _)| *k == n) else {
            continue;
        };
        let b = pintar_baldosas(m, minimapa);
        for (i, col) in b.iter().enumerate() {
            let (x, y) = (c * paso + i % 100, f * paso + i / 100);
            px[(y * w + x) * 4..(y * w + x) * 4 + 4].copy_from_slice(col);
        }
    }
    let tex = crate::recursos::textura_rgba(w as u16, h as u16, &px);
    tex.set_filter(macroquad::texture::FilterMode::Nearest);
    Some(Conjunto { tex, pos })
}

/// Mapas fuera de la grilla del mundo con el mismo nombre base que `n` (los pisos de su
/// dungeon), incluido `n`.
fn hermanos(d: Option<&DatosJuego>, mm: &MapaMundo, n: i16) -> Vec<i16> {
    let Some(d) = d else { return vec![n] };
    let Some(base) = d
        .mapa(n as i32)
        .map(|m| nombre_base(&m.nombre).0.to_lowercase())
        .filter(|b| !b.is_empty())
    else {
        return vec![n];
    };
    let mut v: Vec<i16> = d
        .mapas
        .iter()
        .filter(|(k, m)| {
            nombre_base(&m.nombre).0.to_lowercase() == base
                && i16::try_from(**k).is_ok_and(|k| !en_grilla(mm, k))
        })
        .map(|(k, _)| *k as i16)
        .collect();
    v.sort();
    if !v.contains(&n) {
        v = vec![n];
    }
    v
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
            md.and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_secs())
                .hash(&mut h);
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
        let Ok(b) = std::fs::read(ruta_mapa(dir, n)) else {
            continue;
        };
        let Ok(m) = ao_recursos::csm::Mapa::leer(&b) else {
            continue;
        };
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
    Plano {
        cols,
        filas,
        mapas: mapas.to_vec(),
        nombres,
        rgba,
    }
}

/// Arma el mapa del mundo (o lo lee de `cache` si los mapas no cambiaron) y guarda el
/// resultado en `cache`.
pub fn obtener(dir: &Path, minimapa: &[u32], cache: Option<&Path>) -> Result<MapaMundo, String> {
    let ruta_ini = ao_recursos::buscar(dir, "Init/mapsworlddata.ini");
    let bytes = std::fs::read(&ruta_ini)
        .map_err(|e| format!("No se encontró Init/mapsworlddata.ini ({e})."))?;
    let ini: String = bytes.iter().map(|&b| b as char).collect();
    let grilla = leer_grilla(&ini).ok_or("Init/mapsworlddata.ini no tiene la grilla del mundo.")?;
    let k = clave(dir, &ini, minimapa, &grilla);
    if let Some(m) = cache
        .and_then(|c| std::fs::read(c).ok())
        .and_then(|b| desde_bytes(&b, k))
    {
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
    /// Criatura abierta en el panel: se ve su ficha (imagen, datos y drops) en vez de la lista.
    pub npc_abierto: Option<i32>,
    /// Desplazamiento de la ficha de la criatura, en píxeles.
    pub scroll_ficha: f32,
    /// Desplazamiento de la lista del panel, en píxeles.
    pub scroll: f32,
    /// Desplazamiento de la lista de dungeons / otros lugares, en píxeles.
    pub lista_scroll: f32,
    /// Planos de los mapas de dungeons y otros lugares ya dibujados (C-172).
    /// Planos de los dungeons y otros lugares, por el primer mapa de cada grupo.
    pub planos: std::collections::HashMap<i16, Option<Conjunto>>,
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
            let r = obtener(&dir, &minimapa, cache.as_deref())
                .map(|mm| (mm, crate::datos_juego::DatosJuego::cargar(&dir)));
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
                    let t = crate::recursos::textura_rgba(
                        p.ancho().max(1) as u16,
                        p.alto().max(1) as u16,
                        &p.rgba,
                    );
                    t.set_filter(macroquad::texture::FilterMode::Linear);
                    t
                };
                let tex = [tex(&mm.superficie), tex(&mm.inframundo)];
                Estado::Listo(Box::new(Vista {
                    mm,
                    tex,
                    datos,
                    elegido: None,
                    npc_abierto: None,
                    scroll_ficha: 0.0,
                    scroll: 0.0,
                    lista_scroll: 0.0,
                    planos: Default::default(),
                }))
            }
            Err(e) => Estado::Error(e),
        };
    }
}

// ---------------------------------------------------------------------- Ventana

use crate::app::App;
use crate::datos_juego::{miles, porcentaje, DatosJuego, MapaInfo, NpcInfo};
use crate::ui::{r, C_BORDE, C_BORDE_OSCURO, C_GRIS, C_TEXTO, C_TITULO, R};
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
    Habitante(u32, &'a NpcInfo),
    Texto(String, Color),
}

impl Fila<'_> {
    fn alto(&self) -> f32 {
        match self {
            Fila::Titulo(_) => 22.0,
            Fila::Criatura(..) => 19.0,
            Fila::Habitante(..) | Fila::Texto(..) => 16.0,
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
            c.next()
                .map(|p| p.to_uppercase().collect::<String>() + c.as_str())
                .unwrap_or_default()
        }
    }
}

/// Pestañas del mapa del mundo (valor de `VentanasEstado::mapa_capa`; 2 = elegir sola).
pub const PESTANA_SUPERFICIE: u8 = 0;
pub const PESTANA_INFRAMUNDO: u8 = 1;
pub const PESTANA_DUNGEONS: u8 = 3;
pub const PESTANA_OTROS: u8 = 4;

/// Palabras que delatan un dungeon en el nombre de un mapa que no está en la grilla.
const PALABRAS_DUNGEON: [&str; 13] = [
    "dungeon",
    "cueva",
    "caverna",
    "mina",
    "catacumba",
    "templo",
    "fortaleza",
    "fuerte",
    "infierno",
    "mazmorra",
    "cripta",
    "panteón",
    "ruinas",
];

fn en_grilla(mm: &MapaMundo, n: i16) -> bool {
    mm.superficie.casilla_de(n).is_some() || mm.inframundo.casilla_de(n).is_some()
}

/// ¿Va en la pestaña de dungeons? Los marcados como dungeon por el servidor y, fuera de la
/// grilla, los que lo dicen en el nombre.
pub fn es_dungeon(m: &MapaInfo, en_grilla: bool) -> bool {
    if m.zona == "dungeon" {
        return true;
    }
    let n = m.nombre.to_lowercase();
    !en_grilla && PALABRAS_DUNGEON.iter().any(|p| n.contains(p))
}

/// Pestaña donde está el mapa `n`.
pub fn pestana_de(mm: &MapaMundo, datos: Option<&DatosJuego>, n: i16) -> u8 {
    if mm.superficie.casilla_de(n).is_some() {
        PESTANA_SUPERFICIE
    } else if mm.inframundo.casilla_de(n).is_some() {
        PESTANA_INFRAMUNDO
    } else if datos
        .and_then(|d| d.mapa(n as i32))
        .is_some_and(|m| es_dungeon(m, false))
    {
        PESTANA_DUNGEONS
    } else if datos.is_some() {
        PESTANA_OTROS
    } else {
        PESTANA_SUPERFICIE
    }
}

/// Nivel aproximado para cazar donde hay estas criaturas (vida, cantidad): se estima con la
/// vida de la criatura que queda en el 75 % (contando cuántas hay de cada una), para que unas
/// pocas criaturas débiles no hagan parecer fácil un lugar peligroso. `None` si no hay.
pub fn nivel_aprox(criaturas: &[(i64, u32)]) -> Option<&'static str> {
    let mut v: Vec<(i64, u32)> = criaturas.iter().copied().filter(|c| c.1 > 0).collect();
    let total: u32 = v.iter().map(|c| c.1).sum();
    if total == 0 {
        return None;
    }
    v.sort();
    let mut acum = 0;
    let mut mediana = 0;
    for (vida, k) in v {
        acum += k;
        if acum * 4 >= total * 3 {
            mediana = vida;
            break;
        }
    }
    Some(match mediana {
        ..=60 => "1-12",
        61..=400 => "12-20",
        401..=1500 => "20-30",
        1501..=5000 => "30-38",
        5001..=30000 => "38-44",
        _ => "44+",
    })
}

/// Criaturas para cazar de un mapa: (vida, cantidad).
fn cazables(d: &DatosJuego, m: &MapaInfo) -> Vec<(i64, u32)> {
    m.npcs
        .iter()
        .filter_map(|e| {
            d.npc(e.npc)
                .filter(|c| c.atacable)
                .map(|c| (c.vida, e.cantidad))
        })
        .collect()
}

pub fn nivel_de_mapa(d: &DatosJuego, m: &MapaInfo) -> Option<&'static str> {
    nivel_aprox(&cazables(d, m))
}

/// "Dungeon Fârzhé (1er Piso)" → ("Dungeon Fârzhé", "1er Piso").
pub fn nombre_base(s: &str) -> (String, String) {
    let s = s.trim();
    if let (true, Some(i)) = (s.ends_with(')'), s.rfind(" (")) {
        return (
            s[..i].trim().to_string(),
            s[i + 2..s.len() - 1].trim().to_string(),
        );
    }
    (s.to_string(), String::new())
}

/// Un mapa de la lista de lugares.
#[derive(Debug, Clone, PartialEq)]
pub struct Lugar {
    pub mapa: i16,
    pub detalle: String,
    pub criaturas: u32,
    /// Las criaturas que más experiencia dan, primero.
    pub nombres: Vec<String>,
}

/// Lugares con el mismo nombre (los pisos de un dungeon).
#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub nombre: String,
    pub nivel: Option<&'static str>,
    pub criaturas: u32,
    pub mapas: Vec<Lugar>,
}

/// Arma la lista de la pestaña Dungeons (`dungeons`) u Otros lugares (los mapas que no están
/// en la grilla del mundo ni son dungeons). Primero los que tienen criaturas, del más fácil
/// al más difícil; después los que no tienen.
pub fn agrupar(d: &DatosJuego, mm: &MapaMundo, dungeons: bool) -> Vec<Grupo> {
    let mut numeros: Vec<i32> = d.mapas.keys().copied().collect();
    numeros.sort();
    let mut grupos: Vec<Grupo> = Vec::new();
    for n in numeros {
        let Ok(n16) = i16::try_from(n) else { continue };
        let m = &d.mapas[&n];
        let grilla = en_grilla(mm, n16);
        let incluir = if dungeons {
            es_dungeon(m, grilla)
        } else {
            !grilla && !es_dungeon(m, false) && !m.nombre.trim().is_empty()
        };
        if !incluir {
            continue;
        }
        let (base, detalle) = nombre_base(&m.nombre);
        let base = if base.is_empty() {
            format!("Mapa {n}")
        } else {
            base
        };
        let mut cs: Vec<&NpcInfo> = m
            .npcs
            .iter()
            .filter_map(|e| d.npc(e.npc))
            .filter(|c| c.atacable)
            .collect();
        cs.sort_by_key(|c| std::cmp::Reverse(c.exp));
        let mut nombres: Vec<String> = Vec::new();
        for c in cs {
            if !nombres.contains(&c.nombre) {
                nombres.push(c.nombre.clone());
            }
        }
        let lugar = Lugar {
            mapa: n16,
            detalle,
            criaturas: cazables(d, m).iter().map(|c| c.1).sum(),
            nombres,
        };
        match grupos
            .iter_mut()
            .find(|g| g.nombre.to_lowercase() == base.to_lowercase())
        {
            Some(g) => g.mapas.push(lugar),
            None => grupos.push(Grupo {
                nombre: base,
                nivel: None,
                criaturas: 0,
                mapas: vec![lugar],
            }),
        }
    }
    for g in &mut grupos {
        let todas: Vec<(i64, u32)> = g
            .mapas
            .iter()
            .flat_map(|l| cazables(d, &d.mapas[&(l.mapa as i32)]))
            .collect();
        g.nivel = nivel_aprox(&todas);
        g.criaturas = g.mapas.iter().map(|l| l.criaturas).sum();
    }
    let orden = |g: &Grupo| match g.nivel {
        None => 99,
        Some(t) => ["1-12", "12-20", "20-30", "30-38", "38-44", "44+"]
            .iter()
            .position(|x| *x == t)
            .unwrap_or(98),
    };
    grupos.sort_by(|a, b| {
        orden(a)
            .cmp(&orden(b))
            .then(a.nombre.to_lowercase().cmp(&b.nombre.to_lowercase()))
    });
    grupos
}

/// Color de la marca de una ciudad según su facción (el mismo que el nombre de sus
/// ciudadanos, ver [`crate::mundo::COLORES_NOMBRE`]).
pub fn color_faccion_ciudad(f: &str) -> Color {
    let p = match f {
        "Real" => 2,
        "Milicia" => 4,
        "Caos" => 3,
        _ => 0,
    };
    crate::mundo::color_faccion(p).unwrap_or(Color::new(0.92, 0.88, 0.76, 1.0))
}

/// Ciudades de un plano (las que tienen ciudad en `Ciudades.dat`) con su facción y el
/// centro de sus casillas (en casillas): una vez por nombre.
fn ciudades(plano: &Plano, d: &DatosJuego) -> Vec<(String, String, (f32, f32))> {
    let mut v: Vec<(String, String, f32, f32, f32)> = Vec::new();
    for (i, &n) in plano.mapas.iter().enumerate() {
        let Some(m) = d
            .mapa(n as i32)
            .filter(|m| n > 0 && !m.ciudad.trim().is_empty())
        else {
            continue;
        };
        let nombre = m.ciudad.trim().to_string();
        let (cx, cy) = ((i % plano.cols) as f32 + 0.5, (i / plano.cols) as f32 + 0.5);
        match v.iter_mut().find(|e| e.0.eq_ignore_ascii_case(&nombre)) {
            Some(e) => {
                e.2 += cx;
                e.3 += cy;
                e.4 += 1.0;
            }
            None => v.push((nombre, m.faccion.clone(), cx, cy, 1.0)),
        }
    }
    v.into_iter()
        .map(|(n, f, x, y, k)| (n, f, (x / k, y / k)))
        .collect()
}

/// El pie de la ventana recortado a `ancho`.
pub fn cortar_pie(ui: &crate::ui::Ui, s: &str, ancho: f32) -> String {
    cortar(ui, s, ancho, 12.0)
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
            let cache = self
                .ruta_cfg
                .parent()
                .map(|d| d.join("mapa-del-mundo.cache"));
            self.mapa_mundo =
                Estado::armar(self.r.dir.clone(), self.r.graficos.minimapa.clone(), cache);
        }
        self.mapa_mundo.atender();
        let mut pie = format!(
            "Estás en {} (mapa {}, {}, {})",
            self.mundo.nombre_mapa, self.mundo.mapa, self.mundo.user_x, self.mundo.user_y
        );
        let mut est = std::mem::take(&mut self.mapa_mundo);
        match &mut est {
            Estado::Listo(v) => self.dibujar_vista(v, caja, &mut pie),
            Estado::Error(e) => self.ui.texto_centrado(
                e,
                caja.x + caja.w / 2.0,
                caja.y + caja.h / 2.0,
                13.0,
                C_TEXTO,
            ),
            _ => self.ui.texto_centrado(
                "Armando el mapa del mundo con los mapas del juego…",
                caja.x + caja.w / 2.0,
                caja.y + caja.h / 2.0,
                13.0,
                C_TEXTO,
            ),
        }
        self.mapa_mundo = est;
        pie
    }

    fn dibujar_vista(&mut self, v: &mut Vista, caja: R, pie: &mut String) {
        let aca = self.mundo.mapa;
        let hay_inframundo = v.mm.inframundo.mapas.iter().any(|&n| n > 0);
        // Pestaña: la que eligió el jugador o, al abrir, la del lugar donde está.
        let mut capa = match self.v.mapa_capa {
            PESTANA_SUPERFICIE | PESTANA_DUNGEONS | PESTANA_OTROS => self.v.mapa_capa,
            PESTANA_INFRAMUNDO if hay_inframundo => PESTANA_INFRAMUNDO,
            _ => pestana_de(&v.mm, v.datos.as_ref(), aca),
        };
        let mut pestanas = vec![(PESTANA_SUPERFICIE, "Superficie")];
        if hay_inframundo {
            pestanas.push((PESTANA_INFRAMUNDO, "Inframundo"));
        }
        pestanas.push((PESTANA_DUNGEONS, "Dungeons"));
        pestanas.push((PESTANA_OTROS, "Otros lugares"));
        let ancho_pestana = 124.0;
        for (k, (id, t)) in pestanas.iter().enumerate() {
            let b = r(
                caja.x + k as f32 * (ancho_pestana + 4.0),
                caja.y + 2.0,
                ancho_pestana,
                24.0,
            );
            if self.ui.pestana(b, t, capa == *id) && capa != *id {
                capa = *id;
                self.son.wav_nombre("click", 0);
                v.elegido = None;
                v.npc_abierto = None;
                v.scroll = 0.0;
                v.lista_scroll = 0.0;
            }
            if *id == pestana_de(&v.mm, v.datos.as_ref(), aca) {
                self.ui.ayuda_si(b, "Estás en un mapa de esta pestaña");
                // Marca de "estás acá" en la pestaña.
                self.ui.rect(r(b.x + 5.0, b.y + 9.0, 6.0, 6.0), AMARILLO);
            }
        }
        self.v.mapa_capa = capa;
        // Dónde está el jugador, a la derecha de las pestañas.
        let nombre_aca = if self.mundo.nombre_mapa.trim().is_empty() {
            v.datos
                .as_ref()
                .and_then(|d| d.mapa(aca as i32))
                .map(|m| m.nombre.clone())
                .unwrap_or_default()
        } else {
            self.mundo.nombre_mapa.clone()
        };
        let t = format!("Estás en {} (mapa {aca})", nombre_aca.trim());
        let x0 = caja.x + pestanas.len() as f32 * (ancho_pestana + 4.0) + 8.0;
        let t = cortar(&self.ui, &t, caja.x + caja.w - x0 - 4.0, 13.0);
        let tw = self.ui.ancho_texto_ex(&t, 13.0, true);
        self.ui.texto_ex(
            &t,
            caja.x + caja.w - tw - 4.0,
            caja.y + 7.0,
            13.0,
            AMARILLO,
            true,
        );
        self.ui
            .rect(r(caja.x, caja.y + 27.0, caja.w, 1.0), C_BORDE_OSCURO);
        let caja = r(caja.x, caja.y + 32.0, caja.w, caja.h - 32.0);
        match capa {
            PESTANA_DUNGEONS | PESTANA_OTROS => {
                self.vista_lugares(v, caja, capa == PESTANA_DUNGEONS, pie)
            }
            _ => self.vista_plano(v, caja, capa as usize, pie),
        }
    }

    /// Superficie o inframundo: los mapas dibujados como el minimapa, con los nombres de las
    /// ciudades encima.
    fn vista_plano(&mut self, v: &mut Vista, caja: R, capa: usize, pie: &mut String) {
        let aca = self.mundo.mapa;
        let plano = if capa == 1 {
            &v.mm.inframundo
        } else {
            &v.mm.superficie
        };
        // El mapa, achicado si está el panel.
        let con_panel = v.elegido.is_some();
        let zona = r(
            caja.x,
            caja.y,
            caja.w - if con_panel { ANCHO_PANEL + 6.0 } else { 0.0 },
            caja.h,
        );
        let (w, h) = (plano.ancho() as f32, plano.alto() as f32);
        let esc = (zona.w / w).min(zona.h / h);
        let dest = r(
            zona.x + (zona.w - w * esc) / 2.0,
            zona.y + (zona.h - h * esc) / 2.0,
            w * esc,
            h * esc,
        );
        self.ui.rect(dest, BLACK);
        self.ui.imagen(&v.tex[capa], dest, WHITE);
        let lado = LADO as f32 * esc;
        let celda = |cx: usize, cy: usize| {
            r(
                dest.x + cx as f32 * lado,
                dest.y + cy as f32 * lado,
                lado,
                lado,
            )
        };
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
            self.ui
                .borde(r(c.x - 4.0, c.y - 4.0, c.w + 8.0, c.h + 8.0), BLACK);
            grueso(&self.ui, c, 3.0, AMARILLO);
            if (get_time() * 2.0) as i64 % 2 == 0 {
                let px = c.x + (self.mundo.user_x as f32 - 1.0) / 100.0 * lado;
                let py = c.y + (self.mundo.user_y as f32 - 1.0) / 100.0 * lado;
                self.ui.rect(
                    r(px - 2.0, py - 2.0, 5.0, 5.0),
                    Color::new(1.0, 0.0, 0.0, 1.0),
                );
            }
            etiqueta = Some(c);
        } else {
            pie.push_str(match pestana_de(&v.mm, v.datos.as_ref(), aca) {
                PESTANA_SUPERFICIE => " — en la superficie (pestaña Superficie)",
                PESTANA_INFRAMUNDO => " — en el inframundo (pestaña Inframundo)",
                PESTANA_DUNGEONS => " — en un dungeon (pestaña Dungeons)",
                _ => " — fuera del mapa del mundo (pestaña Otros lugares)",
            });
        }

        // Nombres de las ciudades (una vez por nombre, en el centro de sus mapas).
        if let Some(d) = v.datos.as_ref() {
            let mut puestos: Vec<R> = Vec::new();
            if let Some(c) = etiqueta {
                puestos.push(r(c.x - 10.0, c.y - 22.0, c.w + 20.0, 18.0));
            }
            for (nombre, faccion, (cx, cy)) in ciudades(plano, d) {
                let tw = self.ui.ancho_texto_ex(&nombre, 11.0, true) + 10.0;
                let x =
                    (dest.x + cx * lado - tw / 2.0).clamp(dest.x + 2.0, dest.x + dest.w - tw - 2.0);
                let y = (dest.y + cy * lado - 7.0).clamp(dest.y + 2.0, dest.y + dest.h - 16.0);
                let caja_t = r(x - 3.0, y - 1.0, tw + 6.0, 15.0);
                if puestos.iter().any(|p| {
                    p.x < caja_t.x + caja_t.w
                        && caja_t.x < p.x + p.w
                        && p.y < caja_t.y + caja_t.h
                        && caja_t.y < p.y + p.h
                }) {
                    continue;
                }
                puestos.push(caja_t);
                self.ui.rect(caja_t, Color::new(0.0, 0.0, 0.0, 0.6));
                self.ui
                    .rect(r(x, y + 3.0, 7.0, 7.0), color_faccion_ciudad(&faccion));
                self.ui.borde(r(x, y + 3.0, 7.0, 7.0), BLACK);
                self.ui.texto_contorno(
                    &nombre,
                    x + 10.0,
                    y,
                    11.0,
                    Color::new(1.0, 0.95, 0.80, 1.0),
                    true,
                );
            }
            // Referencia de los colores de las ciudades.
            let ref_ = [
                ("Sagrada Orden", "Real"),
                ("Milicia", "Milicia"),
                ("Caos", "Caos"),
                ("Neutral", "Neutral"),
            ];
            let anchos: Vec<f32> = ref_
                .iter()
                .map(|(t, _)| self.ui.ancho_texto(t, 11.0) + 22.0)
                .collect();
            let total: f32 = anchos.iter().sum::<f32>() + 6.0;
            let caja_r = r(dest.x + 4.0, dest.y + dest.h - 22.0, total, 18.0);
            self.ui.rect(caja_r, Color::new(0.0, 0.0, 0.0, 0.65));
            self.ui.borde(caja_r, C_BORDE_OSCURO);
            let mut rx = caja_r.x + 6.0;
            for ((t, f), w) in ref_.iter().zip(&anchos) {
                self.ui
                    .rect(r(rx, caja_r.y + 5.0, 8.0, 8.0), color_faccion_ciudad(f));
                self.ui.texto(t, rx + 12.0, caja_r.y + 2.0, 11.0, C_TEXTO);
                rx += w;
            }
        }

        // Los compañeros de party: punto verde y nombre en su mapa; los que están en otra
        // pestaña, en una lista arriba a la izquierda.
        let mut fuera = Vec::new();
        for m in &self.mundo.party {
            match plano.casilla_de(m.mapa) {
                Some((cx, cy)) => {
                    let c = celda(cx, cy);
                    let px = c.x + (m.x as f32 - 1.0) / 100.0 * lado;
                    let py = c.y + (m.y as f32 - 1.0) / 100.0 * lado;
                    self.ui.rect(r(px - 3.0, py - 3.0, 7.0, 7.0), BLACK);
                    self.ui
                        .rect(r(px - 2.0, py - 2.0, 5.0, 5.0), crate::hud::COLOR_PARTY);
                    let tw = self.ui.ancho_texto_ex(&m.nombre, 11.0, true);
                    let x = (px + 6.0).min(dest.x + dest.w - tw - 2.0);
                    let y = (py - 7.0).clamp(dest.y + 2.0, dest.y + dest.h - 14.0);
                    self.ui.rect(
                        r(x - 2.0, y, tw + 4.0, 14.0),
                        Color::new(0.0, 0.0, 0.0, 0.6),
                    );
                    self.ui
                        .texto_contorno(&m.nombre, x, y, 11.0, crate::hud::COLOR_PARTY, true);
                }
                None => fuera.push(format!("{} (mapa {})", m.nombre, m.mapa)),
            }
        }
        if !fuera.is_empty() {
            let t = format!("Grupo en otro lado: {}", fuera.join(", "));
            let t = cortar(&self.ui, &t, dest.w - 12.0, 11.0);
            let tw = self.ui.ancho_texto(&t, 11.0);
            let caja_g = r(dest.x + 4.0, dest.y + 4.0, tw + 12.0, 17.0);
            self.ui.rect(caja_g, Color::new(0.0, 0.0, 0.0, 0.65));
            self.ui.borde(caja_g, C_BORDE_OSCURO);
            self.ui.texto(
                &t,
                caja_g.x + 6.0,
                caja_g.y + 2.0,
                11.0,
                crate::hud::COLOR_PARTY,
            );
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
                            let k: u32 = m
                                .npcs
                                .iter()
                                .filter(|e| {
                                    v.datos
                                        .as_ref()
                                        .and_then(|d| d.npc(e.npc))
                                        .is_some_and(|x| x.atacable)
                                })
                                .map(|e| e.cantidad)
                                .sum();
                            let nivel = v
                                .datos
                                .as_ref()
                                .and_then(|d| nivel_de_mapa(d, m))
                                .map(|t| format!(" · nivel aprox. {t}"))
                                .unwrap_or_default();
                            if k > 0 {
                                format!(" · {k} criaturas{nivel}")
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
            let y = if c.y - 20.0 >= dest.y {
                c.y - 20.0
            } else {
                c.y + c.h + 6.0
            };
            self.ui.rect(
                r(x - 3.0, y - 1.0, tw + 6.0, 15.0),
                Color::new(0.0, 0.0, 0.0, 0.75),
            );
            self.ui.texto_ex(t, x, y, 12.0, AMARILLO, true);
        }

        if let Some(n) = v.elegido {
            let a = r(caja.x + caja.w - ANCHO_PANEL, caja.y, ANCHO_PANEL, caja.h);
            let nombre = [&v.mm.superficie, &v.mm.inframundo]
                .iter()
                .find_map(|p| {
                    p.casilla_de(n)
                        .map(|(x, y)| p.nombres[y * p.cols + x].clone())
                })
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
        self.ui.borde(
            r(a.x + 3.0, a.y + 3.0, a.w - 6.0, a.h - 6.0),
            C_BORDE_OSCURO,
        );
        let dentro = r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 12.0);
        self.ui.rect(dentro, PERGAMINO);
        if let Some(id) = v.npc_abierto {
            let c = v.datos.as_ref().and_then(|d| d.npc(id)).cloned();
            match c {
                Some(c) => {
                    if self.ficha_npc(v, a, dentro, n, id, &c) {
                        v.npc_abierto = None;
                    }
                    return false;
                }
                None => v.npc_abierto = None,
            }
        }
        let x = dentro.x + 8.0;
        let ancho = dentro.w - 16.0;
        let datos: Option<&DatosJuego> = v.datos.as_ref();
        let info = datos.and_then(|d| d.mapa(n as i32));
        let nombre = info
            .map(|m| m.nombre.clone())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| nombre.to_string());
        let mut y = dentro.y + 6.0;
        let t = cortar(
            &self.ui,
            if nombre.is_empty() {
                "Mapa sin nombre"
            } else {
                &nombre
            },
            ancho,
            15.0,
        );
        self.ui.texto_ex(&t, x, y, 15.0, C_TITULO, true);
        y += 19.0;
        let mut sub = format!("Mapa {n}");
        if es_aca {
            sub.push_str(" — Estás acá");
        }
        self.ui.texto_ex(
            &sub,
            x,
            y,
            12.0,
            if es_aca { AMARILLO } else { C_GRIS },
            es_aca,
        );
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
                    "Real" => (
                        "Sagrada Orden: sus guardias atacan a renegados y republicanos",
                        C_TEXTO,
                    ),
                    "Milicia" => (
                        "Milicia: sus guardias atacan a renegados y ciudadanos",
                        C_TEXTO,
                    ),
                    "Caos" => (
                        "Caos: sus guardias atacan a ciudadanos y republicanos",
                        ROJIZO,
                    ),
                    _ => ("Ciudad neutral", VERDE),
                };
                self.ui
                    .texto(&cortar(&self.ui, txt, ancho, 12.0), x, y, 12.0, col);
                y += 16.0;
            }
            let (seg, col) = if m.ciudad_segura && m.faccion == "Neutral" {
                (
                    "Segura para todos: no se puede atacar a otros jugadores",
                    VERDE,
                )
            } else if m.ciudad_segura {
                (
                    "Segura para los de su facción; insegura para sus enemigos",
                    VERDE,
                )
            } else if !m.pk {
                ("Segura: no se puede atacar a otros jugadores", VERDE)
            } else if m.zona_segura {
                ("Insegura (con partes seguras)", ROJIZO)
            } else {
                ("Insegura: se puede atacar a otros jugadores", ROJIZO)
            };
            self.ui
                .texto(&cortar(&self.ui, seg, ancho, 12.0), x, y, 12.0, col);
            y += 18.0;
        }
        self.ui.rect(r(x, y, ancho, 1.0), C_BORDE_OSCURO);
        y += 5.0;

        // C-172/C-173: los dungeons y otros lugares no están en el plano del mundo: su plano
        // va acá, con todos los pisos del dungeon pegados y el elegido resaltado.
        if !en_grilla(&v.mm, n) {
            let grupo = hermanos(v.datos.as_ref(), &v.mm, n);
            let clave = grupo[0];
            if let std::collections::hash_map::Entry::Vacant(e) = v.planos.entry(clave) {
                e.insert(conjunto_de(&self.r.dir, &self.r.graficos.minimapa, &grupo));
            }
            let mut ir_a: Option<i16> = None;
            if let Some(Some(cj)) = v.planos.get(&clave) {
                let (tw, th) = (cj.tex.width(), cj.tex.height());
                let k = (ancho / tw).min(dentro.h * 0.48 / th).min(2.5);
                let (iw, ih) = (tw * k, th * k);
                let img = r(x + (ancho - iw) / 2.0, y + 2.0, iw, ih);
                self.ui.rect(
                    r(img.x - 2.0, img.y - 2.0, img.w + 4.0, img.h + 4.0),
                    C_BORDE_OSCURO,
                );
                self.ui.imagen(&cj.tex, img, WHITE);
                let paso = (100 + SEP) as f32 * k;
                for &(m, c, f) in &cj.pos {
                    let celda = r(
                        img.x + c as f32 * paso,
                        img.y + f as f32 * paso,
                        100.0 * k,
                        100.0 * k,
                    );
                    if cj.pos.len() > 1 {
                        if m == n {
                            self.ui.borde(celda, AMARILLO);
                        } else if celda.contiene(self.ui.mouse) {
                            self.ui.borde(celda, C_BORDE);
                            if self.ui.click && !self.ui.click_usado {
                                self.ui.click_usado = true;
                                ir_a = Some(m);
                            }
                        }
                    }
                    if m == n && es_aca {
                        let (px, py) = (self.mundo.user_x as f32, self.mundo.user_y as f32);
                        let (mx, my) = (celda.x + (px - 0.5) * k, celda.y + (py - 0.5) * k);
                        self.ui.rect(r(mx - 2.0, my - 2.0, 5.0, 5.0), AMARILLO);
                    }
                }
                y += ih + 6.0;
                if cj.pos.len() > 1 {
                    let t = format!("{} pisos · clic en uno para verlo", cj.pos.len());
                    self.ui.texto(&t, x, y, 11.0, C_GRIS);
                    y += 14.0;
                }
            }
            if let Some(m) = ir_a {
                v.elegido = Some(m);
                v.scroll = 0.0;
            }
        }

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
                }
                if !habitantes.is_empty() {
                    filas.push(Fila::Titulo("Habitantes".into()));
                    for (k, c) in habitantes {
                        filas.push(Fila::Habitante(k, c));
                    }
                }
            }
        }
        let volver = r(
            dentro.x + dentro.w / 2.0 - 50.0,
            dentro.y + dentro.h - 28.0,
            100.0,
            22.0,
        );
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
                        if encima {
                            self.ui.rect(fila, Color::new(1.0, 1.0, 1.0, 0.07));
                            self.ui.borde(fila, C_BORDE_OSCURO);
                        }
                        let col = if c.hostil { ROJIZO } else { C_TEXTO };
                        let cant = format!("×{k}");
                        let cw = self.ui.ancho_texto_ex(&cant, 12.0, true);
                        self.ui.texto_ex(
                            &cortar(&self.ui, &c.nombre, ancho - cw - 10.0, 13.0),
                            x + 2.0,
                            fy + 2.0,
                            13.0,
                            col,
                            true,
                        );
                        self.ui.texto_ex(
                            &cant,
                            x + ancho - cw - 4.0,
                            fy + 3.0,
                            12.0,
                            AMARILLO,
                            true,
                        );
                        if encima {
                            ayuda = Some(format!("{}: click para ver su ficha (vida, golpe, defensa y lo que suelta)", c.nombre));
                            if self.ui.click && !self.ui.click_usado {
                                self.ui.click_usado = true;
                                abrir = Some(*id);
                            }
                        }
                    }
                    Fila::Habitante(k, c) => {
                        let t = if *k > 1 {
                            format!("{} ×{k}", c.nombre)
                        } else {
                            c.nombre.clone()
                        };
                        self.ui.texto(
                            &cortar(&self.ui, &t, ancho, 12.0),
                            x,
                            fy + 1.0,
                            12.0,
                            C_TEXTO,
                        );
                    }
                    Fila::Texto(t, c) => self.ui.texto(t, x, fy + 1.0, 12.0, *c),
                }
            }
            fy += al;
        }
        self.ui.recortar(None);
        if let Some(id) = abrir {
            self.son.wav_nombre("click", 0);
            v.npc_abierto = Some(id);
            v.scroll_ficha = 0.0;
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

/// Columnas de la grilla de drops en la ficha de una criatura.
fn columnas_drops(ancho: f32) -> usize {
    ((ancho / crate::grilla::LADO).floor() as usize).max(1)
}

/// Filas de la tabla de una criatura: (dato, valor, color del valor).
pub fn tabla_npc(c: &NpcInfo) -> Vec<(&'static str, String, Color)> {
    let mut t = vec![
        ("Vida", miles(c.vida), C_TEXTO),
        ("Experiencia", miles(c.exp), C_TEXTO),
        ("Oro", miles(c.oro), AMARILLO),
        (
            "Golpe",
            if c.min_hit == c.max_hit {
                c.max_hit.to_string()
            } else {
                format!("{}-{}", c.min_hit, c.max_hit)
            },
            C_TEXTO,
        ),
        ("Defensa", c.defensa.to_string(), C_TEXTO),
    ];
    if c.poder_ataque > 0 {
        t.push(("Poder de ataque", c.poder_ataque.to_string(), C_TEXTO));
    }
    if c.poder_evasion > 0 {
        t.push(("Evasión", c.poder_evasion.to_string(), C_TEXTO));
    }
    t.push(if c.hostil {
        ("Hostil", "Sí".to_string(), ROJIZO)
    } else {
        ("Hostil", "No".to_string(), VERDE)
    });
    t
}

impl App {
    /// Si está abierta la ficha de una criatura en el mapa del mundo, la cierra (vuelve a la
    /// lista) y devuelve `true`: así Escape vuelve atrás en vez de cerrar el mapa.
    pub fn cerrar_ficha_mapa(&mut self) -> bool {
        if let Estado::Listo(v) = &mut self.mapa_mundo {
            if v.npc_abierto.take().is_some() {
                return true;
            }
        }
        false
    }

    /// Ficha de la criatura `id` en el panel del mapa `n` (C-170): su imagen, la tabla con lo
    /// que da y cómo pega, y los objetos que suelta en casilleros como los del inventario con
    /// la probabilidad en la esquina. Devuelve `true` con *Volver*.
    fn ficha_npc(&mut self, v: &mut Vista, a: R, dentro: R, n: i16, id: i32, c: &NpcInfo) -> bool {
        use crate::grilla::{self, LADO};
        let x = dentro.x + 8.0;
        let ancho = dentro.w - 16.0;
        let datos = v.datos.as_ref();
        let mut y = dentro.y + 6.0;
        let t = cortar(&self.ui, &c.nombre, ancho, 15.0);
        self.ui.texto_ex(
            &t,
            x,
            y,
            15.0,
            if c.hostil { ROJIZO } else { C_TITULO },
            true,
        );
        y += 19.0;
        let cuantas: u32 = datos
            .and_then(|d| d.mapa(n as i32))
            .map(|m| {
                m.npcs
                    .iter()
                    .filter(|e| e.npc == id)
                    .map(|e| e.cantidad)
                    .sum()
            })
            .unwrap_or(0);
        let mut sub = format!("Mapa {n}");
        if cuantas > 0 {
            sub.push_str(&format!(" · {cuantas} en este mapa"));
        }
        self.ui.texto(&sub, x, y, 12.0, C_GRIS);
        y += 17.0;
        self.ui.rect(r(x, y, ancho, 1.0), C_BORDE_OSCURO);
        y += 6.0;

        let volver = r(
            dentro.x + dentro.w / 2.0 - 50.0,
            dentro.y + dentro.h - 28.0,
            100.0,
            22.0,
        );
        let zona = r(dentro.x + 2.0, y, dentro.w - 4.0, volver.y - 6.0 - y);
        // Alto de todo para el desplazamiento.
        let filas_tabla = tabla_npc(c);
        let alto_tabla = (filas_tabla.len() as f32 * 16.0).max(112.0);
        let cols = columnas_drops(ancho);
        let filas_drops = c.drops.len().div_ceil(cols);
        let nota = "El porcentaje es la probabilidad de que caiga cada vez que muere la criatura (cada objeto se tira por separado, con la cantidad entera).";
        let lineas_nota = if c.drops.is_empty() {
            Vec::new()
        } else {
            self.ui.envolver(nota, ancho, 11.0)
        };
        let total = alto_tabla
            + 12.0
            + 22.0
            + (filas_drops.max(1) as f32) * LADO
            + 8.0
            + lineas_nota.len() as f32 * 14.0
            + 4.0;
        let max = (total - zona.h).max(0.0);
        if zona.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.scroll_ficha -= self.ui.rueda.signum() * 34.0;
        }
        v.scroll_ficha = v.scroll_ficha.clamp(0.0, max);
        self.ui.recortar(Some(zona));
        let mut cy = zona.y - v.scroll_ficha;

        // Imagen: cuerpo y cabeza mirando al sur, como se ve en el juego.
        let marco = r(x, cy, 112.0, alto_tabla);
        self.ui.rect(marco, Color::new(0.0, 0.0, 0.0, 0.75));
        self.ui.borde(marco, C_BORDE_OSCURO);
        let visible = r(
            marco.x + 1.0,
            marco.y.max(zona.y),
            marco.w - 2.0,
            (marco.y + marco.h - 1.0).min(zona.y + zona.h) - marco.y.max(zona.y),
        );
        let hay = visible.h > 0.0 && {
            let caja = r(marco.x + 1.0, marco.y + 1.0, marco.w - 2.0, marco.h - 2.0);
            self.dibujar_criatura_en(c.cuerpo, c.cabeza, caja, visible)
        };
        if !hay {
            self.ui.texto_centrado(
                "Sin imagen",
                marco.x + marco.w / 2.0,
                marco.y + marco.h / 2.0 - 6.0,
                11.0,
                C_GRIS,
            );
        }
        self.ui.recortar(Some(zona));

        // Tabla.
        let tx = marco.x + marco.w + 8.0;
        let tw = x + ancho - tx;
        let tabla = r(tx, cy, tw, filas_tabla.len() as f32 * 16.0);
        self.ui.rect(tabla, Color::new(0.0, 0.0, 0.0, 0.30));
        for (k, (dato, valor, col)) in filas_tabla.iter().enumerate() {
            let fy = cy + k as f32 * 16.0;
            if k % 2 == 1 {
                self.ui
                    .rect(r(tx, fy, tw, 16.0), Color::new(1.0, 1.0, 1.0, 0.05));
            }
            if k > 0 {
                self.ui
                    .rect(r(tx, fy, tw, 1.0), Color::new(0.30, 0.24, 0.14, 0.6));
            }
            self.ui.texto(dato, tx + 4.0, fy + 2.0, 11.0, C_GRIS);
            let vw = self.ui.ancho_texto_ex(valor, 11.0, true);
            self.ui
                .texto_ex(valor, tx + tw - vw - 4.0, fy + 2.0, 11.0, *col, true);
        }
        self.ui.borde(tabla, C_BORDE_OSCURO);
        cy += alto_tabla + 12.0;

        // Drops.
        self.ui.texto_ex(
            &format!("Objetos que suelta ({})", c.drops.len()),
            x,
            cy + 3.0,
            13.0,
            C_TITULO,
            true,
        );
        self.ui.rect(r(x, cy + 19.0, ancho, 1.0), C_BORDE_OSCURO);
        cy += 22.0;
        let mut ayuda = None;
        if c.drops.is_empty() {
            self.ui
                .texto("No suelta objetos.", x + 2.0, cy + 8.0, 12.0, C_GRIS);
        }
        let gx = x + (ancho - cols as f32 * LADO) / 2.0;
        for (i, dr) in c.drops.iter().enumerate() {
            let cel = r(
                gx + (i % cols) as f32 * LADO,
                cy + (i / cols) as f32 * LADO,
                LADO,
                LADO,
            );
            if cel.y + cel.h < zona.y || cel.y > zona.y + zona.h {
                continue;
            }
            self.fondo_casillero(cel);
            let grh = datos
                .and_then(|d| d.objeto(dr.obj))
                .map(|o| o.grh)
                .unwrap_or(0);
            let pt = porcentaje(dr.probabilidad);
            let cant = miles(dr.cantidad as i64);
            self.casillero(
                cel,
                grh,
                &dr.nombre,
                Some((&cant, grilla::BLANCO)),
                Some(&pt),
                false,
            );
            if cel.contiene(self.ui.mouse) && zona.contiene(self.ui.mouse) {
                self.ui.borde(cel, C_BORDE);
                let t = if dr.cantidad > 1 {
                    format!("{} ×{cant}", dr.nombre)
                } else {
                    dr.nombre.clone()
                };
                ayuda = Some(format!("{t}: {pt} de probabilidad cada vez que muere"));
            }
        }
        cy += filas_drops.max(1) as f32 * LADO + 8.0;
        for l in &lineas_nota {
            self.ui.texto(l, x, cy, 11.0, C_GRIS);
            cy += 14.0;
        }
        self.ui.recortar(None);
        if let Some(t) = ayuda {
            self.ui.ayuda = Some(t);
        }
        if max > 0.0 {
            let barra = r(zona.x + zona.w - 4.0, zona.y, 3.0, zona.h);
            self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.5));
            let hh = (zona.h * zona.h / total).max(12.0);
            let by = zona.y + (zona.h - hh) * (v.scroll_ficha / max);
            self.ui.rect(r(barra.x, by, 3.0, hh), C_BORDE);
        }
        let volver_click = self.ui.boton(volver, "Volver");
        if a.contiene(self.ui.mouse) && self.ui.click {
            self.ui.click_usado = true;
        }
        volver_click
    }
}

impl App {
    /// Pestañas Dungeons y Otros lugares: la lista de lugares (agrupados por nombre) a la
    /// izquierda y el panel del mapa elegido a la derecha.
    fn vista_lugares(&mut self, v: &mut Vista, caja: R, dungeons: bool, pie: &mut String) {
        let aca = self.mundo.mapa;
        let Some(d) = v.datos.as_ref() else {
            self.ui.texto_centrado(
                "Falta Init/coverao-datos.json: llega con la próxima actualización del cliente.",
                caja.x + caja.w / 2.0,
                caja.y + caja.h / 2.0,
                13.0,
                C_TEXTO,
            );
            return;
        };
        let grupos = agrupar(d, &v.mm, dungeons);
        let izq = r(caja.x, caja.y, caja.w - ANCHO_PANEL - 6.0, caja.h);
        self.ui.rect(izq, PIEDRA);
        self.ui.borde(izq, C_BORDE);
        let lista = r(izq.x + 4.0, izq.y + 4.0, izq.w - 8.0, izq.h - 8.0);
        self.ui.rect(lista, PERGAMINO);
        // Filas: (es título, grupo, lugar).
        let mut filas: Vec<(usize, Option<usize>)> = Vec::new();
        let mut separador = None;
        for (gi, g) in grupos.iter().enumerate() {
            if separador.is_none() && g.nivel.is_none() {
                separador = Some(filas.len());
            }
            filas.push((gi, None));
            for li in 0..g.mapas.len() {
                filas.push((gi, Some(li)));
            }
        }
        let alto_fila = |f: &(usize, Option<usize>)| if f.1.is_none() { 26.0 } else { 18.0 };
        let extra_sep = if separador.is_some() { 24.0 } else { 0.0 };
        let total: f32 = filas.iter().map(alto_fila).sum::<f32>() + extra_sep;
        let max = (total - lista.h + 6.0).max(0.0);
        if lista.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.lista_scroll -= self.ui.rueda.signum() * 36.0;
        }
        v.lista_scroll = v.lista_scroll.clamp(0.0, max);
        self.ui.recortar(Some(lista));
        let x = lista.x + 8.0;
        let ancho = lista.w - 22.0;
        let mut y = lista.y + 3.0 - v.lista_scroll;
        let mut elegir = None;
        for (k, f) in filas.iter().enumerate() {
            if separador == Some(k) {
                self.ui.texto_ex(
                    if dungeons {
                        "Sin criaturas para cazar (arenas, fuertes y otros)"
                    } else {
                        "Sin criaturas para cazar"
                    },
                    x,
                    y + 6.0,
                    12.0,
                    C_GRIS,
                    true,
                );
                y += 24.0;
            }
            let al = alto_fila(f);
            let g = &grupos[f.0];
            let visible = y + al > lista.y && y < lista.y + lista.h;
            if visible {
                match f.1 {
                    None => {
                        self.ui.rect(
                            r(lista.x + 2.0, y + 2.0, lista.w - 10.0, al - 3.0),
                            Color::new(0.35, 0.26, 0.12, 0.35),
                        );
                        self.ui.texto_ex(
                            &cortar(&self.ui, &g.nombre, ancho * 0.55, 14.0),
                            x,
                            y + 6.0,
                            14.0,
                            C_TITULO,
                            true,
                        );
                        let mut info = Vec::new();
                        if let Some(n) = g.nivel {
                            info.push(format!("Nivel aprox. {n}"));
                        }
                        if g.criaturas > 0 {
                            info.push(format!("{} criaturas", g.criaturas));
                        }
                        if g.mapas.len() > 1 {
                            info.push(format!("{} mapas", g.mapas.len()));
                        }
                        let t = info.join(" · ");
                        let tw = self.ui.ancho_texto(&t, 12.0);
                        self.ui.texto(&t, x + ancho - tw, y + 7.0, 12.0, AMARILLO);
                        // Click en el título: el primer mapa del grupo.
                        let fila = r(lista.x + 2.0, y + 2.0, lista.w - 10.0, al - 3.0);
                        if fila.contiene(self.ui.mouse) && lista.contiene(self.ui.mouse) {
                            self.ui.borde(fila, C_BORDE);
                            if self.ui.click && !self.ui.click_usado {
                                self.ui.click_usado = true;
                                elegir = g.mapas.first().map(|l| l.mapa);
                            }
                        }
                    }
                    Some(li) => {
                        let l = &g.mapas[li];
                        let fila = r(lista.x + 2.0, y, lista.w - 10.0, al);
                        let encima = fila.contiene(self.ui.mouse) && lista.contiene(self.ui.mouse);
                        if v.elegido == Some(l.mapa) {
                            self.ui.rect(fila, Color::new(0.45, 0.70, 0.95, 0.25));
                            self.ui.borde(fila, CELESTE);
                        } else if encima {
                            self.ui.rect(fila, Color::new(1.0, 1.0, 1.0, 0.08));
                        }
                        let mut t = format!("Mapa {}", l.mapa);
                        if !l.detalle.is_empty() {
                            t.push_str(&format!(" — {}", l.detalle));
                        }
                        let col = if l.mapa == aca { AMARILLO } else { C_TEXTO };
                        self.ui
                            .texto_ex(&t, x + 12.0, y + 2.0, 12.0, col, l.mapa == aca);
                        let tw = self.ui.ancho_texto_ex(&t, 12.0, l.mapa == aca) + 12.0;
                        let mut resto = if l.mapa == aca {
                            "  « Estás acá »".to_string()
                        } else {
                            String::new()
                        };
                        if l.criaturas > 0 {
                            resto.push_str(&format!(
                                "  {} criaturas: {}",
                                l.criaturas,
                                l.nombres.join(", ")
                            ));
                        } else if resto.is_empty() {
                            resto.push_str("  sin criaturas");
                        }
                        let rc = cortar(&self.ui, &resto, ancho - tw - 4.0, 11.0);
                        self.ui.texto(
                            &rc,
                            x + tw,
                            y + 3.0,
                            11.0,
                            if l.mapa == aca { AMARILLO } else { C_GRIS },
                        );
                        if encima {
                            *pie = format!(
                                "Mapa {}: {} — click para ver sus criaturas y drops",
                                l.mapa, g.nombre
                            );
                            if self.ui.click && !self.ui.click_usado {
                                self.ui.click_usado = true;
                                elegir = Some(l.mapa);
                            }
                        }
                    }
                }
            }
            y += al;
        }
        self.ui.recortar(None);
        if grupos.is_empty() {
            self.ui.texto_centrado(
                "No hay lugares para mostrar.",
                lista.x + lista.w / 2.0,
                lista.y + 40.0,
                13.0,
                C_GRIS,
            );
        }
        if max > 0.0 {
            let barra = r(lista.x + lista.w - 6.0, lista.y + 2.0, 4.0, lista.h - 4.0);
            self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.5));
            let hh = (barra.h * barra.h / total).max(16.0);
            let by = barra.y + (barra.h - hh) * (v.lista_scroll / max);
            self.ui.rect(r(barra.x, by, 4.0, hh), C_BORDE);
        }
        if let Some(n) = elegir {
            self.son.wav_nombre("click", 0);
            if v.elegido != Some(n) {
                v.elegido = Some(n);
                v.npc_abierto = None;
                v.scroll = 0.0;
            }
        }
        let a = r(caja.x + caja.w - ANCHO_PANEL, caja.y, ANCHO_PANEL, caja.h);
        match v.elegido {
            Some(n) => {
                if self.panel_mapa(v, a, n, "", n == aca) {
                    v.elegido = None;
                    v.npc_abierto = None;
                }
            }
            None => {
                self.ui.rect(a, PIEDRA);
                self.ui.borde(a, C_BORDE);
                let dentro = r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 12.0);
                self.ui.rect(dentro, PERGAMINO);
                let t = if dungeons {
                    "Elegí un dungeon de la lista para ver sus criaturas, cuánta experiencia y oro dan y qué objetos sueltan. El nivel es aproximado: se calcula con la vida de las criaturas."
                } else {
                    "Lugares que no están en el mapa del mundo (pisos de ciudades, zonas especiales, mapas de eventos). Elegí uno para ver qué hay."
                };
                let mut ty = dentro.y + 12.0;
                for l in self.ui.envolver(t, dentro.w - 20.0, 12.0) {
                    self.ui.texto(&l, dentro.x + 10.0, ty, 12.0, C_TEXTO);
                    ty += 16.0;
                }
            }
        }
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
        let px: Vec<[u8; 4]> = p
            .rgba
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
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
        let paleta: Vec<[u8; 4]> = tomar(colores * 4)?
            .chunks_exact(4)
            .map(|c| [c[0], c[1], c[2], c[3]])
            .collect();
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
        planos.push(Plano {
            cols,
            filas,
            mapas,
            nombres,
            rgba,
        });
    }
    let inframundo = planos.pop()?;
    let superficie = planos.pop()?;
    Some(MapaMundo {
        superficie,
        inframundo,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ubicar_pisos_por_salidas() {
        // Catacumbas (C-173): salidas al sur apilan los pisos; al oeste, a la izquierda; una escalera, a la derecha.
        let m = vec![
            (40, vec![(50, 5, 1), (50, 95, 41)]),
            (41, vec![(50, 5, 40), (50, 95, 42)]),
            (42, vec![(50, 5, 41), (5, 50, 43)]),
            (43, vec![(95, 50, 42), (50, 50, 44)]),
            (44, vec![]),
            (99, vec![]),
        ];
        let p = ubicar(&m);
        let de = |n: i16| p.iter().find(|q| q.0 == n).map(|q| (q.1, q.2)).unwrap();
        assert_eq!(de(41).1, de(40).1 + 1);
        assert_eq!(de(42).1, de(41).1 + 1);
        assert_eq!(de(43), (de(42).0 - 1, de(42).1));
        assert!(de(44).1 == de(43).1 && de(44).0 > de(43).0);
        // Sin superposiciones.
        for a in &p {
            assert_eq!(p.iter().filter(|b| (b.1, b.2) == (a.1, a.2)).count(), 1);
        }
        assert_eq!(p.len(), 6);
    }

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
            rgba: (0..cols * filas * LADO * LADO * 4)
                .map(|i| (i / 40 % 251) as u8)
                .collect(),
        };
        let mm = MapaMundo {
            superficie: plano(3, 2),
            inframundo: plano(1, 1),
        };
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
        let Ok(b) = std::fs::read(dir.join("Init/mapsworlddata.ini")) else {
            return;
        };
        let ini: String = b.iter().map(|&b| b as char).collect();
        let g = leer_grilla(&ini).unwrap();
        assert_eq!((g[0].0, g[0].1), (30, 23));
        assert!(g[0].2.contains(&1));
        assert_eq!((g[1].0, g[1].1), (8, 8));
    }
}

#[cfg(test)]
mod tests_lugares {
    use super::*;
    use crate::datos_juego::NpcEnMapa;

    #[test]
    fn niveles() {
        assert_eq!(nivel_aprox(&[]), None);
        assert_eq!(nivel_aprox(&[(100, 0)]), None);
        assert_eq!(nivel_aprox(&[(20, 10), (30, 5)]), Some("1-12"));
        assert_eq!(nivel_aprox(&[(950, 3)]), Some("20-30"));
        // Pocas criaturas débiles no lo hacen fácil.
        assert_eq!(nivel_aprox(&[(40, 1), (9550, 1)]), Some("38-44"));
        assert_eq!(nivel_aprox(&[(200_000, 1)]), Some("44+"));
    }

    #[test]
    fn nombres_base() {
        assert_eq!(
            nombre_base("Dungeon Fârzhé (1er Piso)"),
            ("Dungeon Fârzhé".into(), "1er Piso".into())
        );
        assert_eq!(
            nombre_base(" Catacumbas "),
            ("Catacumbas".into(), String::new())
        );
    }

    fn datos() -> (DatosJuego, MapaMundo) {
        let mut d = DatosJuego::default();
        d.npcs.insert(
            1,
            NpcInfo {
                nombre: "Rata".into(),
                vida: 15,
                exp: 10,
                atacable: true,
                ..Default::default()
            },
        );
        d.npcs.insert(
            2,
            NpcInfo {
                nombre: "Dragón".into(),
                vida: 50000,
                exp: 9000,
                atacable: true,
                ..Default::default()
            },
        );
        d.npcs.insert(
            3,
            NpcInfo {
                nombre: "Guardia".into(),
                vida: 50000,
                atacable: false,
                ..Default::default()
            },
        );
        let mapa = |nombre: &str, zona: &str, npcs: Vec<(i32, u32)>| MapaInfo {
            nombre: nombre.into(),
            zona: zona.into(),
            npcs: npcs
                .into_iter()
                .map(|(npc, cantidad)| NpcEnMapa { npc, cantidad })
                .collect(),
            ..Default::default()
        };
        d.mapas
            .insert(1, mapa("Ullathorpe", "ciudad", vec![(3, 2)]));
        d.mapas.insert(
            40,
            mapa("Dungeon Dragón (Piso 1)", "dungeon", vec![(2, 1), (1, 1)]),
        );
        d.mapas
            .insert(41, mapa("Dungeon Dragón (Piso 2)", "dungeon", vec![(2, 2)]));
        d.mapas
            .insert(50, mapa("Minas Ratas", "campo", vec![(1, 5)]));
        d.mapas.insert(60, mapa("Arena", "dungeon", vec![]));
        d.mapas.insert(70, mapa("Segundo Piso", "ciudad", vec![]));
        let plano = |mapas: Vec<i16>| Plano {
            cols: mapas.len(),
            filas: 1,
            nombres: vec![String::new(); mapas.len()],
            rgba: Vec::new(),
            mapas,
        };
        let mm = MapaMundo {
            superficie: plano(vec![1]),
            inframundo: plano(vec![]),
        };
        (d, mm)
    }

    #[test]
    fn dungeons_y_otros() {
        let (d, mm) = datos();
        let g = agrupar(&d, &mm, true);
        let nombres: Vec<&str> = g.iter().map(|g| g.nombre.as_str()).collect();
        // Primero el más fácil, al final los que no tienen criaturas.
        assert_eq!(nombres, ["Minas Ratas", "Dungeon Dragón", "Arena"]);
        assert_eq!(g[1].mapas.len(), 2);
        assert_eq!(g[1].criaturas, 4);
        assert_eq!(g[1].mapas[0].nombres, ["Dragón", "Rata"]);
        assert_eq!(g[1].nivel, Some("44+"));
        assert_eq!(g[2].nivel, None);
        let o = agrupar(&d, &mm, false);
        assert_eq!(
            o.iter().map(|g| g.nombre.as_str()).collect::<Vec<_>>(),
            ["Segundo Piso"]
        );
        assert_eq!(pestana_de(&mm, Some(&d), 1), PESTANA_SUPERFICIE);
        assert_eq!(pestana_de(&mm, Some(&d), 41), PESTANA_DUNGEONS);
        assert_eq!(pestana_de(&mm, Some(&d), 70), PESTANA_OTROS);
        assert_eq!(pestana_de(&mm, None, 70), PESTANA_SUPERFICIE);
    }
}
