//! Índices de gráficos y listas para los buscadores: `Init/graficos.ind`, `personajes.ind`,
//! `cabezas.ind`, `particulas.ini` (cliente) y `Dat/NPCs.dat`, `Dat/obj.dat` (servidor).
//!
//! Formatos según `Cliente/Codigo/Modules/modLoadData.bas` (`LoadGrhData`, `CargarCuerpos`,
//! `CargarCabezas`).

use serde::Serialize;
use std::path::Path;

/// Un gráfico de `graficos.ind`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Grh {
    /// `[archivo, sX, sY, ancho, alto]`: recorte de `Graficos/<archivo>.bmp`.
    Simple([i16; 5]),
    /// Animación: lista de gráficos (cuadros).
    Animado { f: Vec<i16> },
}

fn i16_en(b: &[u8], p: usize) -> Option<i16> {
    Some(i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]))
}

/// `LoadGrhData`: 10 bytes de cabecera y luego registros hasta un número ≤ 0.
/// Devuelve un vector indexado por número de gráfico.
pub fn leer_graficos(b: &[u8]) -> Vec<Option<Grh>> {
    let mut v: Vec<Option<Grh>> = Vec::new();
    let mut p = 10;
    while let Some(g) = i16_en(b, p) {
        p += 2;
        if g <= 0 {
            break;
        }
        let Some(nf) = i16_en(b, p) else { break };
        p += 2;
        if nf <= 0 {
            break;
        }
        let grh = if nf > 1 {
            let mut f = Vec::with_capacity(nf as usize);
            for _ in 0..nf {
                let Some(x) = i16_en(b, p) else { break };
                f.push(x);
                p += 2;
            }
            p += 2; // velocidad (el cliente la ignora)
            Grh::Animado { f }
        } else {
            let mut d = [0i16; 5];
            for x in d.iter_mut() {
                *x = i16_en(b, p).unwrap_or(0);
                p += 2;
            }
            Grh::Simple(d)
        };
        let gi = g as usize;
        if v.len() <= gi {
            v.resize(gi + 1, None);
        }
        v[gi] = Some(grh);
    }
    v
}

/// `personajes.ind` / `cabezas.ind`: cabecera `tCabecera` (263 bytes), cantidad (Integer) y
/// registros de `ancho` Integers. Devuelve los registros 1..N (el índice 0 queda vacío).
pub fn leer_ind(b: &[u8], ancho: usize) -> Vec<Vec<i16>> {
    let mut out = vec![Vec::new()];
    let Some(n) = i16_en(b, 263) else {
        return out;
    };
    let mut p = 265;
    for _ in 0..n.max(0) {
        let mut r = Vec::with_capacity(ancho);
        for _ in 0..ancho {
            r.push(i16_en(b, p).unwrap_or(0));
            p += 2;
        }
        out.push(r);
    }
    out
}

/// Secciones de un `.ini`/`.dat` simple: `(nombre de sección, [(clave, valor)])`.
pub fn secciones_ini(texto: &str) -> Vec<(String, Vec<(String, String)>)> {
    let mut out: Vec<(String, Vec<(String, String)>)> = Vec::new();
    for linea in texto.lines() {
        let l = linea.trim();
        if l.starts_with('[') {
            if let Some(fin) = l.find(']') {
                out.push((l[1..fin].trim().to_string(), Vec::new()));
            }
            continue;
        }
        if l.starts_with('\'') || l.starts_with(';') {
            continue;
        }
        if let (Some((k, v)), Some(s)) = (l.split_once('='), out.last_mut()) {
            s.1.push((k.trim().to_string(), v.trim().to_string()));
        }
    }
    out
}

fn valor<'a>(claves: &'a [(String, String)], k: &str) -> &'a str {
    claves
        .iter()
        .find(|(kk, _)| kk.eq_ignore_ascii_case(k))
        .map(|(_, v)| v.as_str())
        .unwrap_or("")
}

fn numero(s: &str) -> i32 {
    let s = s.trim();
    let fin = s
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || (i == 0 && c == '-')))
        .map(|(i, _)| i)
        .unwrap_or(s.len());
    s[..fin].parse().unwrap_or(0)
}

/// Un NPC de `NPCs.dat` para el buscador.
#[derive(Debug, Clone, Serialize)]
pub struct Npc {
    pub n: i32,
    pub nombre: String,
    pub cuerpo: i32,
    pub cabeza: i32,
    /// Dirección (1 norte, 2 este, 3 sur, 4 oeste).
    pub dir: i32,
    pub hostil: bool,
}

/// Un objeto de `obj.dat` para el buscador.
#[derive(Debug, Clone, Serialize)]
pub struct Obj {
    pub n: i32,
    pub nombre: String,
    pub grh: i32,
    pub tipo: i32,
}

/// Una partícula de `particulas.ini`.
#[derive(Debug, Clone, Serialize)]
pub struct Particula {
    pub n: i32,
    pub nombre: String,
}

/// Número que sigue a un prefijo en el nombre de una sección (`NPC12` ⇒ 12).
fn num_seccion(s: &str, prefijo: &str) -> Option<i32> {
    if s.len() > prefijo.len() && s[..prefijo.len()].eq_ignore_ascii_case(prefijo) {
        s[prefijo.len()..].parse().ok()
    } else {
        None
    }
}

/// `NPCs.dat` (cualquier codificación que entienda `decode_text_file`).
pub fn leer_npcs(texto: &str) -> Vec<Npc> {
    let mut v: Vec<Npc> = secciones_ini(texto)
        .into_iter()
        .filter_map(|(s, k)| {
            Some(Npc {
                n: num_seccion(&s, "NPC")?,
                nombre: valor(&k, "Name").to_string(),
                cuerpo: numero(valor(&k, "Body")),
                cabeza: numero(valor(&k, "Head")),
                dir: numero(valor(&k, "Heading")),
                hostil: numero(valor(&k, "Hostile")) != 0,
            })
        })
        .collect();
    v.sort_by_key(|n| n.n);
    v.dedup_by_key(|n| n.n);
    v
}

/// `obj.dat`.
pub fn leer_objs(texto: &str) -> Vec<Obj> {
    let mut v: Vec<Obj> = secciones_ini(texto)
        .into_iter()
        .filter_map(|(s, k)| {
            Some(Obj {
                n: num_seccion(&s, "OBJ")?,
                nombre: valor(&k, "Name").to_string(),
                grh: numero(valor(&k, "GrhIndex")),
                tipo: numero(valor(&k, "ObjType")),
            })
        })
        .collect();
    v.sort_by_key(|o| o.n);
    v.dedup_by_key(|o| o.n);
    v
}

/// `particulas.ini`: secciones numéricas con `Name`.
pub fn leer_particulas(texto: &str) -> Vec<Particula> {
    let mut v: Vec<Particula> = secciones_ini(texto)
        .into_iter()
        .filter_map(|(s, k)| {
            Some(Particula {
                n: s.parse().ok()?,
                nombre: valor(&k, "Name").to_string(),
            })
        })
        .collect();
    v.sort_by_key(|p| p.n);
    v
}

/// Lee un archivo de texto en Windows-1252 o UTF-16 con BOM. `""` si no existe.
pub fn leer_texto(p: &Path) -> String {
    std::fs::read(p)
        .map(|b| vb6compat::encoding::decode_text_file(&b))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    /// `true` si está `Cliente/` (el pipeline no lo descarga: ahí el test se omite).
    fn hay_cliente() -> bool {
        let ok = repo().join("Cliente/Init").is_dir();
        if !ok {
            eprintln!("se omite: no está Cliente/");
        }
        ok
    }

    #[test]
    fn graficos_reales() {
        if !hay_cliente() {
            return;
        }
        let b = std::fs::read(repo().join("Cliente/Init/graficos.ind")).unwrap();
        let g = leer_graficos(&b);
        assert_eq!(g[1], Some(Grh::Simple([1, 64, 0, 32, 32])));
        let n = g.iter().filter(|x| x.is_some()).count();
        assert_eq!(n, 25538);
        let anim = g
            .iter()
            .filter(|x| matches!(x, Some(Grh::Animado { .. })))
            .count();
        assert_eq!(anim, 2081);
    }

    #[test]
    fn cuerpos_y_cabezas() {
        if !hay_cliente() {
            return;
        }
        let b = std::fs::read(repo().join("Cliente/Init/personajes.ind")).unwrap();
        let c = leer_ind(&b, 6);
        assert_eq!(c.len(), 483);
        let b = std::fs::read(repo().join("Cliente/Init/cabezas.ind")).unwrap();
        assert_eq!(leer_ind(&b, 4).len(), 623);
    }

    #[test]
    fn npcs_objs_particulas() {
        if !hay_cliente() {
            return;
        }
        let r = repo();
        let npcs = leer_npcs(&leer_texto(&r.join("Servidor/Dat/NPCs.dat")));
        assert!(npcs.len() > 200);
        assert!(npcs.iter().all(|n| n.n > 0));
        let objs = leer_objs(&leer_texto(&r.join("Servidor/Dat/obj.dat")));
        assert!(objs.len() > 1000);
        assert!(objs.iter().any(|o| !o.nombre.is_empty() && o.grh > 0));
        let p = leer_particulas(&leer_texto(&r.join("Cliente/Init/particulas.ini")));
        assert!(p.len() > 100);
        assert_eq!(p[0].nombre, "Fountain");
    }
}
