//! Gráficos del cliente para el editor de datos: vista previa de íconos (`GrhIndex`) y de lo
//! que se ve equipado (`Anim`, `NumRopaje`), buscador de gráficos y alta de un ícono nuevo
//! desde un PNG (D-132, D-133).
//!
//! Lee `Cliente/` con `ao-recursos` (los mismos lectores que el cliente nuevo) y, encima, los
//! gráficos ya agregados en `cliente-editado/` ([`ao_recursos::nuevos`]). Nunca escribe en
//! `Cliente/`: un ícono nuevo va a `cliente-editado/Graficos/<archivo>.bmp` y a
//! `cliente-editado/graficos-nuevos.txt`; el parche del cliente los suma al publicar.

use anyhow::{bail, Context, Result};
use ao_recursos::imagen::{self, Rgba};
use ao_recursos::indices::{self, Cabeza, Cuerpo, GrhData};
use ao_recursos::nuevos::{self, GrhNuevo};
use serde::Serialize;
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Cuántos gráficos se pueden dar de alta por imagen como máximo de lado.
pub const LADO_MAXIMO: u32 = 256;

/// Qué existe en el cliente (para validar números de `obj.dat` sin abrir imágenes).
#[derive(Debug, Clone, Default)]
pub struct Existentes {
    /// `grh[n]` = el gráfico `n` existe y se puede dibujar.
    pub grh: Vec<bool>,
    /// Cantidad de registros (el máximo número válido) de cada índice.
    pub cuerpos: usize,
    pub cascos: usize,
    pub armas: usize,
    pub escudos: usize,
}

impl Existentes {
    pub fn grh(&self, n: i32) -> bool {
        n > 0 && self.grh.get(n as usize).copied().unwrap_or(false)
    }
}

/// Un gráfico para el buscador.
#[derive(Debug, Clone, Serialize)]
pub struct InfoGrh {
    pub n: i32,
    pub ancho: u16,
    pub alto: u16,
    pub cuadros: usize,
    /// `true` si se agregó con el editor (está en `cliente-editado/`).
    pub nuevo: bool,
    pub nombre: String,
}

pub struct Graficos {
    pub cliente: PathBuf,
    pub salida: PathBuf,
    g: indices::Graficos,
    cuerpos: Vec<Cuerpo>,
    cascos: Vec<Cabeza>,
    armas: Vec<[i32; 4]>,
    escudos: Vec<[i16; 4]>,
    /// Archivo de imagen por número (`cliente-editado/` gana sobre `Cliente/`).
    imagenes: HashMap<u32, PathBuf>,
    /// Los agregados con el editor.
    pub nuevos: Vec<GrhNuevo>,
    /// Mayor número de gráfico de `Cliente/Init/graficos.ind` (los nuevos van después).
    max_base: i32,
    cache: HashMap<u32, Arc<Rgba>>,
    orden_cache: VecDeque<u32>,
    pub existentes: Arc<Existentes>,
}

fn imagenes_en(dir: &Path, m: &mut HashMap<u32, PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        let nombre = e.file_name().to_string_lossy().to_lowercase();
        let Some((num, ext)) = nombre.split_once('.') else { continue };
        if ext != "bmp" {
            continue;
        }
        if let Ok(n) = num.parse::<u32>() {
            m.insert(n, e.path());
        }
    }
}

impl Graficos {
    /// Abre `cliente` (la carpeta `Cliente/` del repo) con lo agregado en `salida`
    /// (`cliente-editado/`).
    pub fn abrir(cliente: &Path, salida: &Path) -> Result<Graficos> {
        let leer = |rel: &str| std::fs::read(ao_recursos::buscar(cliente, rel));
        let ind = leer("Init/graficos.ind")
            .with_context(|| format!("no está {}", cliente.join("Init/graficos.ind").display()))?;
        let (nums, _) = nuevos::numeros_en_ind(&ind);
        let max_base = nums.iter().copied().max().unwrap_or(0);
        let mut g = indices::Graficos::leer(&ind);
        let texto = |rel: &str| {
            leer(rel)
                .map(|b| vb6compat::encoding::decode_text_file(&b))
                .unwrap_or_default()
        };
        let cuerpos = indices::leer_cuerpos(&leer("Init/personajes.ind").unwrap_or_default());
        let cascos = indices::leer_cabezas(&leer("Init/Cascos.ind").unwrap_or_default());
        let armas = indices::leer_anims_dat(&texto("Init/armas.dat"), "ARMA", "NumArmas");
        let escudos = indices::leer_anims_dat(&texto("Init/escudos.dat"), "ESC", "NumEscudos");
        let mut imagenes = HashMap::new();
        imagenes_en(&ao_recursos::buscar(cliente, "Graficos"), &mut imagenes);
        imagenes_en(&salida.join("Graficos"), &mut imagenes);
        let lista = salida.join(nuevos::LISTA);
        let nuevos = match std::fs::read(&lista) {
            Ok(b) => nuevos::leer_lista(&vb6compat::encoding::decode_text_file(&b))
                .map_err(anyhow::Error::msg)?,
            Err(_) => Vec::new(),
        };
        for n in &nuevos {
            if let Some(slot) = g.grh.get_mut(n.grh as usize) {
                *slot = Some(if n.es_animacion() {
                    GrhData {
                        frames: n.cuadros.iter().map(|&c| c as u16).collect(),
                        ..Default::default()
                    }
                } else {
                    GrhData {
                        frames: vec![n.grh as u16],
                        archivo: n.archivo as u32,
                        sx: n.x as u16,
                        sy: n.y as u16,
                        ancho: n.ancho as u16,
                        alto: n.alto as u16,
                    }
                });
            }
        }
        // Las animaciones nuevas toman el tamaño de su primer cuadro (como en `Graficos::leer`).
        for n in nuevos.iter().filter(|n| n.es_animacion()) {
            let (w, h) = g
                .get(n.cuadros[0])
                .map(|f| (f.ancho, f.alto))
                .unwrap_or((0, 0));
            if let Some(Some(x)) = g.grh.get_mut(n.grh as usize) {
                x.ancho = w;
                x.alto = h;
            }
        }
        // Cuerpos y cascos nuevos (D-415), para verlos en los buscadores de NumRopaje y Anim.
        let mut cuerpos = cuerpos;
        let mut cascos = cascos;
        for (lista, ancho) in [(nuevos::LISTA_CUERPOS, 6), (nuevos::LISTA_CASCOS, 4)] {
            let Ok(b) = std::fs::read(salida.join(lista)) else { continue };
            let regs = nuevos::leer_lista_ind(&vb6compat::encoding::decode_text_file(&b), lista, ancho)
                .map_err(anyhow::Error::msg)?;
            for r in regs {
                let v = &r.valores;
                if ancho == 6 {
                    let c = Cuerpo { caminar: [v[0], v[1], v[2], v[3]].map(i32::from), cabeza_x: v[4], cabeza_y: v[5] };
                    let n = r.num as usize;
                    if n < cuerpos.len() {
                        cuerpos[n] = c; // reemplaza el original (D-466)
                    } else if n == cuerpos.len() {
                        cuerpos.push(c);
                    }
                } else if r.num as usize == cascos.len() {
                    cascos.push([v[0], v[1], v[2], v[3]]);
                }
            }
        }
        // D-599 y D-608: la ropa y las armas en la mano como las ve el cliente nuevo.
        let mut en_la_mano = Vec::new();
        for (lista, _) in ao_recursos::aspectos::LISTAS {
            let Ok(b) = std::fs::read(salida.join(lista)) else { continue };
            let a = ao_recursos::aspectos::leer(lista, &vb6compat::encoding::decode_text_file(&b)).map_err(anyhow::Error::msg)?;
            a.sumar_cuerpos(&mut g, &mut cuerpos);
            en_la_mano.extend(a.armas.into_iter().filter(|&(n, _)| n < ao_recursos::aspectos::PRIMERA_ARMA));
        }
        // Armas y escudos en la mano nuevos (prueba de PixelLab, D-437), para el buscador de Anim.
        let mut armas: Vec<[i32; 4]> = armas.into_iter().map(|d| d.map(i32::from)).collect();
        let mut escudos = escudos;
        for (lista, ..) in nuevos::LISTAS_DAT {
            let Ok(b) = std::fs::read(salida.join(lista)) else { continue };
            let regs = nuevos::leer_lista_ind(&vb6compat::encoding::decode_text_file(&b), lista, 4)
                .map_err(anyhow::Error::msg)?;
            for r in regs {
                let (n, v) = (r.num as usize, [r.valores[0], r.valores[1], r.valores[2], r.valores[3]]);
                if lista == nuevos::LISTA_ARMAS && n == armas.len() {
                    armas.push(v.map(i32::from));
                } else if lista != nuevos::LISTA_ARMAS && n == escudos.len() {
                    escudos.push(v);
                }
            }
        }
        for (n, dirs) in en_la_mano {
            if let Some(a) = armas.get_mut(n as usize) {
                *a = dirs;
            }
        }
        let mut s = Graficos {
            cliente: cliente.to_path_buf(),
            salida: salida.to_path_buf(),
            g,
            cuerpos,
            cascos,
            armas,
            escudos,
            imagenes,
            nuevos,
            max_base,
            cache: HashMap::new(),
            orden_cache: VecDeque::new(),
            existentes: Arc::default(),
        };
        s.recalcular();
        Ok(s)
    }

    fn recalcular(&mut self) {
        let grh = self
            .g
            .grh
            .iter()
            .enumerate()
            .map(|(i, x)| x.is_some() && self.g.cuadro(i as i32, 0).is_some())
            .collect();
        self.existentes = Arc::new(Existentes {
            grh,
            cuerpos: self.cuerpos.len().saturating_sub(1),
            cascos: self.cascos.len().saturating_sub(1),
            armas: self.armas.len().saturating_sub(1),
            escudos: self.escudos.len().saturating_sub(1),
        });
    }

    fn imagen(&mut self, archivo: u32) -> Option<Arc<Rgba>> {
        if let Some(i) = self.cache.get(&archivo) {
            return Some(i.clone());
        }
        let p = self.imagenes.get(&archivo)?;
        let b = std::fs::read(p).ok()?;
        let img = Arc::new(imagen::decodificar_con_negro_transparente(&b).ok()?);
        self.cache.insert(archivo, img.clone());
        self.orden_cache.push_back(archivo);
        while self.orden_cache.len() > 48 {
            if let Some(v) = self.orden_cache.pop_front() {
                self.cache.remove(&v);
            }
        }
        Some(img)
    }

    /// Píxeles del cuadro `cuadro` del gráfico `n`.
    fn recorte(&mut self, n: i32, cuadro: usize) -> Option<Rgba> {
        let c = self.g.cuadro(n, cuadro)?.clone();
        let img = self.imagen(c.archivo)?;
        let (x0, y0) = (c.sx as u32, c.sy as u32);
        let (w, h) = (c.ancho as u32, c.alto as u32);
        if w == 0 || h == 0 || x0 + w > img.ancho || y0 + h > img.alto {
            return None;
        }
        let mut px = Vec::with_capacity((w * h * 4) as usize);
        for y in y0..y0 + h {
            let i = ((y * img.ancho + x0) * 4) as usize;
            px.extend_from_slice(&img.px[i..i + (w * 4) as usize]);
        }
        Some(Rgba { ancho: w, alto: h, px })
    }

    /// PNG del primer cuadro del gráfico `n`.
    pub fn png_grh(&mut self, n: i32) -> Option<Vec<u8>> {
        png(&self.recorte(n, 0)?)
    }

    /// Gráfico (mirando al sur) de lo que se ve equipado: `tipo` = `arma`, `casco`, `escudo`
    /// o `ropaje`.
    pub fn grh_equipado(&self, tipo: &str, n: i32) -> Option<i32> {
        if n <= 0 {
            return None;
        }
        let i = n as usize;
        // Direcciones: 1 norte, 2 este, 3 sur, 4 oeste ⇒ sur = índice 2.
        let g = match tipo {
            "arma" => self.armas.get(i)?[2],
            "escudo" => self.escudos.get(i)?[2].into(),
            "casco" => self.cascos.get(i)?[2].into(),
            "ropaje" => self.cuerpos.get(i)?.caminar[2],
            _ => return None,
        };
        (g > 0).then_some(g)
    }

    pub fn png_equipado(&mut self, tipo: &str, n: i32) -> Option<Vec<u8>> {
        let g = self.grh_equipado(tipo, n)?;
        self.png_grh(g)
    }

    /// Gráficos para el buscador: desde `desde`, como mucho `cant`, opcionalmente sólo los de
    /// tamaño de ícono (hasta 64×64, un cuadro) o sólo los agregados con el editor.
    pub fn listar(&self, desde: i32, cant: usize, solo_iconos: bool, solo_nuevos: bool) -> Vec<InfoGrh> {
        let mut out = Vec::new();
        for n in desde.max(1)..self.g.grh.len() as i32 {
            if out.len() >= cant {
                break;
            }
            let Some(d) = self.g.get(n) else { continue };
            if !self.existentes.grh(n) {
                continue;
            }
            let nuevo = self.nuevos.iter().find(|x| x.grh == n);
            if solo_nuevos && nuevo.is_none() {
                continue;
            }
            if solo_iconos && (d.es_animacion() || d.ancho > 64 || d.alto > 64) {
                continue;
            }
            out.push(InfoGrh {
                n,
                ancho: d.ancho,
                alto: d.alto,
                cuadros: d.frames.len(),
                nuevo: nuevo.is_some(),
                nombre: nuevo.map(|x| x.nombre.clone()).unwrap_or_default(),
            });
        }
        out
    }

    /// Da de alta un ícono nuevo desde una imagen (PNG, BMP o JPG). Devuelve el número de
    /// gráfico para poner en `GrhIndex`.
    pub fn alta_icono(&mut self, bytes: &[u8], nombre: &str) -> Result<GrhNuevo> {
        let img = imagen::decodificar(bytes)
            .map_err(|e| anyhow::anyhow!("no es una imagen PNG/BMP/JPG válida: {e}"))?;
        if img.ancho == 0 || img.alto == 0 || img.ancho > LADO_MAXIMO || img.alto > LADO_MAXIMO {
            bail!(
                "la imagen mide {}×{}; tiene que medir como mucho {LADO_MAXIMO}×{LADO_MAXIMO} \
                 (los íconos de inventario son de 32×32)",
                img.ancho,
                img.alto
            );
        }
        let (bmp, color) = nuevos::a_bmp(&img).map_err(anyhow::Error::msg)?;
        let max_grh = self
            .g
            .grh
            .iter()
            .rposition(|x| x.is_some())
            .unwrap_or(0) as i32;
        let grh = max_grh.max(self.max_base) + 1;
        let archivo = self
            .imagenes
            .keys()
            .copied()
            .filter(|&k| k <= nuevos::MAXIMO as u32)
            .max()
            .unwrap_or(0) as i32
            + 1;
        if grh > nuevos::MAXIMO || archivo > nuevos::MAXIMO || grh as usize >= self.g.grh.len() {
            bail!("no quedan números de gráfico libres (el máximo es {})", nuevos::MAXIMO);
        }
        let g = GrhNuevo {
            grh,
            archivo,
            x: 0,
            y: 0,
            ancho: img.ancho as i32,
            alto: img.alto as i32,
            color,
            nombre: nombre.trim().to_string(),
            ..Default::default()
        };
        let dir = self.salida.join("Graficos");
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("no se pudo crear {}", dir.display()))?;
        let p_bmp = dir.join(format!("{archivo}.bmp"));
        std::fs::write(&p_bmp, &bmp)
            .with_context(|| format!("no se pudo escribir {}", p_bmp.display()))?;
        let p_lista = self.salida.join(nuevos::LISTA);
        let mut texto = std::fs::read(&p_lista)
            .map(|b| vb6compat::encoding::decode_text_file(&b))
            .unwrap_or_else(|_| {
                "' Gráficos agregados con el editor de datos (ao-dateditor). No editar a mano.\n\
                 ' grh=archivo,x,y,ancho,alto,colorMinimapa ; nombre\n"
                    .to_string()
            });
        if !texto.is_empty() && !texto.ends_with('\n') {
            texto.push('\n');
        }
        texto.push_str(&g.linea());
        texto.push('\n');
        // Sólo ASCII/latin-1: se guarda en Windows-1252 como el resto de los datos.
        let (b, _, mal) = encoding_rs::WINDOWS_1252.encode(&texto);
        if mal {
            bail!("el nombre tiene caracteres que no entran en Windows-1252");
        }
        std::fs::write(&p_lista, &b)
            .with_context(|| format!("no se pudo escribir {}", p_lista.display()))?;
        self.imagenes.insert(archivo as u32, p_bmp);
        self.cache.remove(&(archivo as u32));
        self.g.grh[grh as usize] = Some(GrhData {
            frames: vec![grh as u16],
            archivo: archivo as u32,
            sx: 0,
            sy: 0,
            ancho: img.ancho as u16,
            alto: img.alto as u16,
        });
        self.nuevos.push(g.clone());
        self.recalcular();
        Ok(g)
    }
}

fn png(img: &Rgba) -> Option<Vec<u8>> {
    imagen::a_png(img).ok()
}

/// Decodifica base64 (con o sin el prefijo `data:...;base64,`).
pub fn base64(s: &str) -> Result<Vec<u8>> {
    let s = s.split_once("base64,").map(|x| x.1).unwrap_or(s);
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let mut acc = 0u32;
    let mut bits = 0;
    for c in s.bytes() {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            b'=' | b'\n' | b'\r' | b' ' => continue,
            _ => bail!("la imagen no vino bien codificada"),
        } as u32;
        acc = (acc << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
            acc &= (1 << bits) - 1;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_decodifica() {
        assert_eq!(base64("aG9sYQ==").unwrap(), b"hola");
        assert_eq!(base64("data:image/png;base64,aG9sYSE=").unwrap(), b"hola!");
        assert!(base64("a$b").is_err());
    }

    /// Cliente de mentira: un gráfico (el 5, archivo 3) y su imagen.
    fn cliente_falso(dir: &Path) {
        std::fs::create_dir_all(dir.join("Init")).unwrap();
        std::fs::create_dir_all(dir.join("Graficos")).unwrap();
        let mut ind = vec![0u8; 10];
        for x in [5i16, 1, 3, 0, 0, 32, 32] {
            ind.extend_from_slice(&x.to_le_bytes());
        }
        std::fs::write(dir.join("Init/graficos.ind"), ind).unwrap();
        std::fs::write(dir.join("Init/minimap.dat"), 7u32.to_le_bytes()).unwrap();
        let img = Rgba { ancho: 32, alto: 32, px: vec![200; 32 * 32 * 4] };
        std::fs::write(dir.join("Graficos/3.bmp"), nuevos::a_bmp(&img).unwrap().0).unwrap();
    }

    #[test]
    fn alta_de_iconos_y_publicacion() {
        let base = std::env::temp_dir().join(format!("coverao-graficos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let (cliente, editado) = (base.join("cliente"), base.join("editado"));
        cliente_falso(&cliente);
        let mut g = Graficos::abrir(&cliente, &editado).unwrap();
        assert!(g.existentes.grh(5) && !g.existentes.grh(6));
        assert!(g.png_grh(5).is_some());
        let png = |c: u8| imagen::a_png(&Rgba { ancho: 16, alto: 16, px: vec![c; 16 * 16 * 4] }).unwrap();
        let a = g.alta_icono(&png(90), "Uno").unwrap();
        let b = g.alta_icono(&png(120), "Dos").unwrap();
        assert_eq!((a.grh, a.archivo, b.grh, b.archivo), (6, 4, 7, 5));
        assert!(g.existentes.grh(7) && g.png_grh(7).is_some());
        // Muy grande o que no es imagen: no.
        let grande = imagen::a_png(&Rgba { ancho: 300, alto: 10, px: vec![1; 300 * 10 * 4] }).unwrap();
        assert!(g.alta_icono(&grande, "x").is_err());
        assert!(g.alta_icono(b"hola", "x").is_err());
        // Al volver a abrir el editor se acuerda de los nuevos.
        let g2 = Graficos::abrir(&cliente, &editado).unwrap();
        assert_eq!(g2.nuevos.len(), 2);
        assert!(g2.existentes.grh(7));
        // Publicar: el cliente queda con los dos y el editor (sin agregados) los ve.
        assert_eq!(nuevos::aplicar(&cliente, &editado).unwrap(), 2);
        let mut g3 = Graficos::abrir(&cliente, &base.join("nada")).unwrap();
        assert!(g3.png_grh(6).is_some() && g3.png_grh(7).is_some());
        assert_eq!(std::fs::metadata(cliente.join("Init/minimap.dat")).unwrap().len(), 12);
        let _ = std::fs::remove_dir_all(&base);
    }
}
