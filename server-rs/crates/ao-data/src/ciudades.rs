//! Ciudades de hogar (`Dat/Ciudades.Dat`, todas las secciones) y facción de cada ciudad
//! (`Dat/CiudadesFaccion.dat`, archivo nuevo de `datos-editados/`). MIGRATION_LOG D-074 y D-075.
//!
//! El VB6 sólo lee la sección `[NIX]` de Ciudades.Dat (`LoadSini`) y no tiene facción por
//! ciudad.

use crate::paths::DataPaths;
use std::collections::BTreeMap;
use std::path::Path;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Facción dueña de una ciudad.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Faccion {
    /// Sagrada Orden: ciudadanos (`Faccion.Ciudadano`) y Armada Real.
    Real,
    /// Milicia Republicana: republicanos (`Faccion.Republicano`) y Milicia.
    Milicia,
    /// Caos: renegados (`Faccion.Renegado`) y Fuerzas del Caos.
    Caos,
    /// Ciudad neutral: segura para todos.
    Neutral,
}

impl Faccion {
    /// `Real`, `Milicia`, `Caos` o `Neutral` (sin mirar mayúsculas; acepta algunos sinónimos).
    pub fn parse(s: &str) -> Option<Faccion> {
        match normalizar(s).as_str() {
            "real" | "sagrada orden" | "armada" | "imperial" | "ciudadano" => Some(Faccion::Real),
            "milicia" | "republica" | "republicano" | "republicana" => Some(Faccion::Milicia),
            "caos" | "renegado" | "legion" => Some(Faccion::Caos),
            "neutral" | "neutro" => Some(Faccion::Neutral),
            _ => None,
        }
    }

    /// Nombre como va en el archivo y en `coverao-datos.json`.
    pub fn nombre(self) -> &'static str {
        match self {
            Faccion::Real => "Real",
            Faccion::Milicia => "Milicia",
            Faccion::Caos => "Caos",
            Faccion::Neutral => "Neutral",
        }
    }
}

/// Una sección de Ciudades.Dat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ciudad {
    /// Nombre de la sección (`NIX`, `Ullathorpe`...).
    pub nombre: String,
    pub map: i16,
    pub x: i16,
    pub y: i16,
}

/// Una entrada `[MAPAn]` de CiudadesFaccion.dat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CiudadMapa {
    pub faccion: Faccion,
    /// Nombre de la ciudad (para mostrar y para buscarla en Ciudades.Dat).
    pub ciudad: String,
    /// `Segura=0` marca una zona de la facción que no protege del PvP (sólo guardias).
    pub segura: bool,
}

/// Minúsculas y sin tildes, para comparar nombres de ciudades (`NIX` = `Nix`,
/// `Arghal` = `Arghâl`).
pub fn normalizar(s: &str) -> String {
    s.trim()
        .chars()
        .flat_map(|c| c.to_lowercase())
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            c => c,
        })
        .collect()
}

fn entero(s: &str) -> i16 {
    let v = val(s);
    if v.is_finite() && (i16::MIN as f64..=i16::MAX as f64).contains(&v) {
        v as i16
    } else {
        0
    }
}

/// Todas las secciones de Ciudades.Dat en orden (la primera es la ciudad 1, `cNix`). Se saltean
/// las que no tienen `MAPA`.
pub fn load_ciudades_from(path: &Path) -> Vec<Ciudad> {
    let f = ProfileFile::load(path);
    f.sections()
        .into_iter()
        .filter_map(|s| {
            let map = entero(&f.get(&s, "MAPA"));
            (map > 0).then(|| Ciudad {
                map,
                x: entero(&f.get(&s, "X")),
                y: entero(&f.get(&s, "Y")),
                nombre: s,
            })
        })
        .collect()
}

/// `load_ciudades_from(Dat/Ciudades.Dat)`.
pub fn load_ciudades(paths: &DataPaths) -> Vec<Ciudad> {
    load_ciudades_from(&paths.data("Dat/Ciudades.Dat"))
}

/// Las entradas `[MAPAn]` con una `Faccion` válida. Si el archivo no existe, vacío.
pub fn load_ciudades_faccion_from(path: &Path) -> BTreeMap<i16, CiudadMapa> {
    let f = ProfileFile::load(path);
    let mut out = BTreeMap::new();
    for s in f.sections() {
        let Some(n) = s
            .get(..4)
            .filter(|p| p.eq_ignore_ascii_case("mapa"))
            .and_then(|_| s[4..].trim().parse::<i16>().ok())
        else {
            continue;
        };
        let Some(faccion) = Faccion::parse(&f.get(&s, "Faccion")) else {
            continue;
        };
        let segura = f.get_opt(&s, "Segura").map_or(true, |v| val(&v) != 0.0);
        out.insert(
            n,
            CiudadMapa {
                faccion,
                ciudad: f.get(&s, "Ciudad").trim().to_string(),
                segura,
            },
        );
    }
    out
}

/// `load_ciudades_faccion_from(Dat/CiudadesFaccion.dat)`.
pub fn load_ciudades_faccion(paths: &DataPaths) -> BTreeMap<i16, CiudadMapa> {
    load_ciudades_faccion_from(&paths.data("Dat/CiudadesFaccion.dat"))
}

/// Índice (desde 1, el valor de `Hogar`) de la ciudad de hogar a la que pertenece `map`:
/// la de Ciudades.Dat con el mismo nombre que la `Ciudad=` del mapa en la tabla de facciones o,
/// si no, la que tiene ese `MAPA`. `None` si el mapa no es de ninguna ciudad de hogar.
pub fn ciudad_de_mapa(
    ciudades: &[Ciudad],
    faccion: &BTreeMap<i16, CiudadMapa>,
    map: i16,
) -> Option<usize> {
    if let Some(e) = faccion.get(&map) {
        let n = normalizar(&e.ciudad);
        if !n.is_empty() {
            if let Some(i) = ciudades.iter().position(|c| normalizar(&c.nombre) == n) {
                return Some(i + 1);
            }
        }
    }
    ciudades.iter().position(|c| c.map == map).map(|i| i + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsea_tabla() {
        let dir = std::env::temp_dir().join(format!("coverao-ciudades-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("f.dat");
        std::fs::write(
            &p,
            b"; comentario\r\n[MAPA1]\r\nFaccion=Real\r\nCiudad=Ullathorpe\r\n[Mapa815]\r\nFaccion=milicia\r\nCiudad=Avanzada\r\n[MAPA806]\r\nFaccion=Milicia\r\nSegura=0\r\n[MAPA2]\r\nFaccion=xx\r\n[MAPA151]\r\nFaccion=Real\r\nCiudad=Argh\xe2l\r\n",
        )
        .unwrap();
        let t = load_ciudades_faccion_from(&p);
        assert_eq!(t.len(), 4);
        assert_eq!(t[&1].faccion, Faccion::Real);
        assert!(t[&815].segura);
        assert!(!t[&806].segura);
        assert_eq!(t[&151].ciudad, "Arghâl");
        let c = vec![
            Ciudad {
                nombre: "NIX".into(),
                map: 34,
                x: 40,
                y: 87,
            },
            Ciudad {
                nombre: "Arghal".into(),
                map: 151,
                x: 52,
                y: 75,
            },
        ];
        assert_eq!(ciudad_de_mapa(&c, &t, 151), Some(2));
        assert_eq!(ciudad_de_mapa(&c, &t, 34), Some(1));
        assert_eq!(ciudad_de_mapa(&c, &t, 1), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
