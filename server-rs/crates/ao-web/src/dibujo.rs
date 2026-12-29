//! El personaje parado de frente, armado con los gráficos del cliente que se publican para los jugadores
//! (`/opt/coverao/actualizaciones`). El orden y los lugares son los de `partes` en `ao-client/src/mundo.rs`.

use ao_protocol::cara::{Dibujo, CABEZA, LADO_CABEZA};
use ao_recursos::aspectos::{de_16_bits, Puesto};
use ao_recursos::imagen::{a_png, decodificar_con_negro_transparente, Rgba};
use ao_recursos::indices::{leer_anims_dat, leer_cabezas, leer_cuerpos, Cabeza, Cuerpo, Graficos};
use ao_recursos::tinte;
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Mirando al sur, el lugar en las tablas de cuatro direcciones.
const SUR: usize = 2;
const LADO: i32 = 512;
/// Dónde va la baldosa del personaje en el lienzo.
const EN: (i32, i32) = (240, 380);
/// Cada cuánto se fija si hay gráficos nuevos.
const MIRAR_CADA: Duration = Duration::from_secs(30);
const MAX_HECHOS: usize = 2_000;
const MAX_IMAGENES: usize = 200;
/// El fantasma.
const CABEZA_FANTASMA: i16 = 500;

/// Los números de los gráficos, como los manda el juego.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Deserialize)]
#[serde(default)]
pub struct Vista {
    pub cuerpo: i16,
    pub cabeza: i16,
    pub casco: i16,
    pub arma: i16,
    pub escudo: i16,
    /// La cabeza de su cara propia ([`Dibujo::bytes`], en hexadecimal). Vacío: ninguna.
    pub cara: String,
}

/// Lo que dice el juego de un objeto (`Init/coverao-datos.json`, el mismo archivo que lee el cliente).
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Objeto {
    grh: i32,
    tipo_nombre: String,
    nivel: i32,
    efecto: String,
    descripcion: String,
    clases_prohibidas: Vec<String>,
    /// "altas", "bajas" o nada.
    razas: String,
    sexo: String,
}

/// Por archivo y color (D-609).
type Imagenes = HashMap<(u32, u8), Option<Arc<Rgba>>>;

/// Lo que se lee del cliente publicado.
struct Recursos {
    objetos: PathBuf,
    /// `Graficos/<n>.bmp` -> su archivo en `objetos/`.
    archivos: HashMap<u32, String>,
    graficos: Graficos,
    cuerpos: Vec<Cuerpo>,
    cabezas: Vec<Cabeza>,
    cascos: Vec<[i32; 4]>,
    armas: Vec<[i32; 4]>,
    escudos: Vec<[i32; 4]>,
    tintes: tinte::Zonas,
    datos: HashMap<String, Objeto>,
    /// Los gráficos de los objetos: los únicos que se dan sueltos.
    de_objetos: HashSet<i32>,
    iconos: Mutex<HashMap<i32, Option<Arc<[u8]>>>>,
    imagenes: Mutex<Imagenes>,
    hechos: Mutex<HashMap<Vista, Option<String>>>,
}

#[derive(Default)]
struct Leido {
    miro: Option<Instant>,
    de: Option<SystemTime>,
    r: Option<Arc<Recursos>>,
}

pub struct Figuras {
    carpeta: PathBuf,
    leido: Mutex<Leido>,
}

impl Figuras {
    pub fn new(carpeta: PathBuf) -> Self {
        Figuras { carpeta, leido: Default::default() }
    }

    /// La imagen lista para el `src`. `None`: no hay con qué dibujarlo.
    pub fn de(&self, v: &Vista) -> Option<String> {
        let r = self.recursos()?;
        if let Some(x) = r.hechos.lock().ok()?.get(v) {
            return x.clone();
        }
        let x = r.figura(v).and_then(|i| a_png(&i).ok()).map(|b| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(b)));
        let mut h = r.hechos.lock().ok()?;
        if h.len() >= MAX_HECHOS {
            h.clear();
        }
        h.insert(v.clone(), x.clone());
        x
    }

    /// El ícono de un objeto, en PNG.
    pub fn icono(&self, grh: i32) -> Option<Arc<[u8]>> {
        let r = self.recursos()?;
        if !r.de_objetos.contains(&grh) {
            return None;
        }
        if let Some(x) = r.iconos.lock().ok()?.get(&grh) {
            return x.clone();
        }
        let x = r.icono(grh).and_then(|i| a_png(&i).ok()).map(Arc::from);
        r.iconos.lock().ok()?.insert(grh, x.clone());
        x
    }

    pub fn objeto(&self, n: i64) -> Option<Objeto> {
        self.recursos()?.datos.get(&n.to_string()).cloned()
    }

    fn recursos(&self) -> Option<Arc<Recursos>> {
        let mut l = self.leido.lock().unwrap_or_else(|e| e.into_inner());
        if l.miro.map_or(true, |t| t.elapsed() >= MIRAR_CADA) {
            l.miro = Some(Instant::now());
            let de = std::fs::metadata(self.carpeta.join("manifiesto.json")).and_then(|m| m.modified()).ok();
            if de.is_some() && de != l.de {
                match Recursos::leer(&self.carpeta) {
                    Ok(r) => (l.de, l.r) = (de, Some(Arc::new(r))),
                    Err(e) => tracing::warn!("No se pueden leer los gráficos del cliente: {e}"),
                }
            }
        }
        l.r.clone()
    }
}

impl Recursos {
    fn leer(carpeta: &Path) -> Result<Self, String> {
        #[derive(Deserialize)]
        struct Sobre {
            contenido: ao_update::manifiesto::Contenido,
        }
        let b = std::fs::read(carpeta.join("manifiesto.json")).map_err(|e| e.to_string())?;
        let m: Sobre = serde_json::from_slice(&b).map_err(|e| e.to_string())?;
        // Los nombres de los objetos se usan para abrir archivos.
        ao_update::manifiesto::validar(&m.contenido).map_err(|e| e.to_string())?;
        let objetos = carpeta.join("objetos");
        let (mut archivos, mut ini) = (HashMap::new(), HashMap::new());
        for a in m.contenido.archivos {
            let ruta = a.ruta.to_ascii_lowercase();
            if let Some(n) = ruta.strip_prefix("graficos/").and_then(|f| f.strip_suffix(".bmp")).and_then(|n| n.parse().ok()) {
                archivos.insert(n, a.sha256);
            } else if let Some(f) = ruta.strip_prefix("init/") {
                ini.insert(f.to_string(), a.sha256);
            }
        }
        let abrir = |f: &str| {
            let sha = ini.get(f).ok_or_else(|| format!("falta Init/{f}"))?;
            std::fs::read(objetos.join(sha)).map_err(|e| format!("Init/{f}: {e}"))
        };
        let anims = |f: &str, pref: &str, total: &str| Ok::<_, String>(de_16_bits(leer_anims_dat(&encoding_rs::WINDOWS_1252.decode(&abrir(f)?).0, pref, total)));
        #[derive(Deserialize, Default)]
        struct Datos {
            objetos: HashMap<String, Objeto>,
        }
        let mut graficos = Graficos::leer(&abrir("graficos.ind")?);
        let mut puesto = Puesto {
            armas: anims("armas.dat", "ARMA", "NumArmas")?,
            escudos: anims("escudos.dat", "ESC", "NumEscudos")?,
            cascos: de_16_bits(leer_cabezas(&abrir("cascos.ind")?)),
        };
        let mut cuerpos = leer_cuerpos(&abrir("personajes.ind")?);
        // D-596 y D-599: los aspectos y la ropa. Sin esto se ven los personajes igual, con lo de siempre.
        for (lista, en_el_cliente) in ao_recursos::aspectos::LISTAS {
            let f = en_el_cliente.trim_start_matches("Init/");
            match abrir(f).and_then(|b| ao_recursos::aspectos::leer(lista, &encoding_rs::WINDOWS_1252.decode(&b).0)) {
                Ok(a) => a.sumar(&mut graficos, &mut cuerpos, &mut puesto),
                Err(e) => tracing::warn!("Los gráficos de {f} no se van a ver: {e}"),
            }
        }
        // Sin esto, las skins se ven del color en que se dibujaron.
        let tintes = abrir(tinte::LISTA.1.trim_start_matches("Init/")).and_then(|b| tinte::Zonas::leer(&encoding_rs::WINDOWS_1252.decode(&b).0));
        let tintes = tintes.unwrap_or_else(|e| {
            tracing::warn!("Las skins se van a ver sin su color: {e}");
            Default::default()
        });
        // Sin esto se ven los personajes igual.
        let datos = abrir("coverao-datos.json").and_then(|b| serde_json::from_slice::<Datos>(&b).map_err(|e| format!("coverao-datos.json: {e}")));
        let datos = datos.unwrap_or_else(|e| {
            tracing::warn!("Los objetos del mercado van a salir sin sus datos: {e}");
            Datos::default()
        });
        Ok(Recursos {
            de_objetos: datos.objetos.values().map(|o| o.grh).collect(),
            datos: datos.objetos,
            iconos: Default::default(),
            graficos,
            cuerpos,
            tintes,
            cabezas: leer_cabezas(&abrir("cabezas.ind")?),
            cascos: puesto.cascos,
            armas: puesto.armas,
            escudos: puesto.escudos,
            archivos,
            objetos,
            imagenes: Default::default(),
            hechos: Default::default(),
        })
    }

    /// El `archivo` del gráfico `grh`, del color que diga el número.
    fn imagen(&self, grh: i32, archivo: u32) -> Option<Arc<Rgba>> {
        let clave = (archivo, tinte::partir(grh).1);
        let mut m = self.imagenes.lock().ok()?;
        if let Some(i) = m.get(&clave) {
            return i.clone();
        }
        let i = self
            .archivos
            .get(&archivo)
            .and_then(|sha| std::fs::read(self.objetos.join(sha)).ok())
            .and_then(|b| decodificar_con_negro_transparente(&b).ok())
            .map(|mut i| {
                self.tintes.tenir(archivo, i.ancho, &mut i.px, clave.1);
                Arc::new(i)
            });
        if m.len() >= MAX_IMAGENES {
            m.clear();
        }
        m.insert(clave, i.clone());
        i
    }

    fn icono(&self, grh: i32) -> Option<Rgba> {
        let g = self.graficos.cuadro(grh, 0)?;
        let i = self.imagen(grh, g.archivo)?;
        let (x, y, w, h) = (g.sx as usize, g.sy as usize, g.ancho as usize, g.alto as usize);
        if w == 0 || h == 0 || w > 256 || h > 256 || x + w > i.ancho as usize || y + h > i.alto as usize {
            return None;
        }
        let px = (y..y + h).flat_map(|f| &i.px[(f * i.ancho as usize + x) * 4..(f * i.ancho as usize + x + w) * 4]).copied().collect();
        Some(Rgba { ancho: w as u32, alto: h as u32, px })
    }

    fn figura(&self, v: &Vista) -> Option<Rgba> {
        // D-609: los números de un aspecto pueden traer su color.
        let ([cuerpo, n_arma, escudo, casco], [t_cuerpo, t_arma, t_escudo, t_casco]) = {
            let p = [v.cuerpo, v.arma, v.escudo, v.casco].map(ao_protocol::tienda::tinte::partir);
            (p.map(|x| x.0), p.map(|x| x.1))
        };
        let c = self.cuerpos.get(usize::try_from(cuerpo).ok()?).filter(|c| c.caminar[SUR] != 0)?;
        let mut l = Lienzo::new();
        let de = |t: &[[i32; 4]], i: i16| t.get(i.max(0) as usize).map_or(0, |g| g[SUR]);
        let (hx, hy) = (c.cabeza_x as i32, c.cabeza_y as i32);
        self.pegar(&mut l, tinte::con(c.caminar[SUR], t_cuerpo), 0, 0);
        let con_cabeza = v.cabeza > 0 && v.cabeza != CABEZA_FANTASMA;
        let cara = de_hexa(&v.cara).filter(|_| con_cabeza).and_then(|b| Dibujo::de_bytes(CABEZA, &b));
        match cara {
            Some(d) => {
                let i = Rgba { ancho: 4 * LADO_CABEZA as u32, alto: LADO_CABEZA as u32, px: d.rgba() };
                let s = LADO_CABEZA as i32;
                l.pegar(&i, (SUR as i32 * s, 0, s, s), hx + 8, hy + 16);
            }
            None => self.pegar(&mut l, self.cabezas.get(v.cabeza as usize).map_or(0, |g| g[SUR] as u16 as i32), hx, hy),
        }
        self.pegar(&mut l, tinte::con(de(&self.armas, n_arma), t_arma), hx, hy + 36);
        self.pegar(&mut l, tinte::con(de(&self.escudos, escudo), t_escudo), 0, 3);
        self.pegar(&mut l, tinte::con(de(&self.cascos, casco), t_casco), hx, hy);
        l.recortado()
    }

    /// Un gráfico centrado en su baldosa, como `dibujar_grh`.
    fn pegar(&self, l: &mut Lienzo, grh: i32, x: i32, y: i32) {
        let (Some(anim), Some(g)) = (self.graficos.get(grh), self.graficos.cuadro(grh, 0)) else { return };
        let (w, h) = (anim.ancho as i32, anim.alto as i32);
        if let Some(i) = self.imagen(grh, g.archivo) {
            l.pegar(&i, (g.sx as i32, g.sy as i32, g.ancho as i32, g.alto as i32), x - w / 2 + 16, y - h + 32);
        }
    }
}

fn de_hexa(t: &str) -> Option<Vec<u8>> {
    let b = t.as_bytes();
    if b.is_empty() || b.len() % 2 != 0 || !t.is_ascii() {
        return None;
    }
    (0..b.len() / 2).map(|i| u8::from_str_radix(&t[2 * i..2 * i + 2], 16).ok()).collect()
}

struct Lienzo(Vec<u8>);

impl Lienzo {
    fn new() -> Self {
        Lienzo(vec![0; (LADO * LADO * 4) as usize])
    }

    /// Copia el pedazo `(x, y, ancho, alto)` de `i` con la esquina en `(x, y)` de la baldosa. Los gráficos no
    /// tienen medias tintas: cada punto tapa o no.
    fn pegar(&mut self, i: &Rgba, (sx, sy, w, h): (i32, i32, i32, i32), x: i32, y: i32) {
        for dy in 0..h {
            for dx in 0..w {
                let (ox, oy) = (sx + dx, sy + dy);
                let (px, py) = (EN.0 + x + dx, EN.1 + y + dy);
                if ox < 0 || oy < 0 || ox >= i.ancho as i32 || oy >= i.alto as i32 || !(0..LADO).contains(&px) || !(0..LADO).contains(&py) {
                    continue;
                }
                let o = ((oy * i.ancho as i32 + ox) * 4) as usize;
                if i.px[o + 3] > 0 {
                    let d = ((py * LADO + px) * 4) as usize;
                    self.0[d..d + 4].copy_from_slice(&i.px[o..o + 4]);
                }
            }
        }
    }

    /// Sólo lo pintado. `None`: nada.
    fn recortado(&self) -> Option<Rgba> {
        let hay = |x: i32, y: i32| self.0[((y * LADO + x) * 4 + 3) as usize] > 0;
        let (mut x0, mut y0, mut x1, mut y1) = (LADO, LADO, -1, -1);
        for y in 0..LADO {
            for x in 0..LADO {
                if hay(x, y) {
                    (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
                }
            }
        }
        if x1 < 0 {
            return None;
        }
        let px = (y0..=y1).flat_map(|y| &self.0[((y * LADO + x0) * 4) as usize..((y * LADO + x1 + 1) * 4) as usize]).copied().collect();
        Some(Rgba { ancho: (x1 - x0 + 1) as u32, alto: (y1 - y0 + 1) as u32, px })
    }
}
