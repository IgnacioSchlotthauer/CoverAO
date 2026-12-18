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
    /// D-380: centro de la ciudad para la runa (`CentroX`/`CentroY`, opcionales; no existen en
    /// el VB6). Sin ellos la runa busca el lugar libre más cercano a (50, 50).
    pub centro: Option<(i16, i16)>,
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
            let (cx, cy) = (entero(&f.get(&s, "CentroX")), entero(&f.get(&s, "CentroY")));
            (map > 0).then(|| Ciudad {
                map,
                x: entero(&f.get(&s, "X")),
                y: entero(&f.get(&s, "Y")),
                centro: ((1..=100).contains(&cx) && (1..=100).contains(&cy)).then_some((cx, cy)),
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

/// Sección `[DEFENSA]` de CiudadesFaccion.dat: cómo defienden su ciudad los guardias de una
/// ciudad por facción con `[compat] guardias_defensores` (MIGRATION_LOG D-120). Las claves que
/// faltan toman el valor de [`DefensaGuardias::default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DefensaGuardias {
    /// `RangoX`/`RangoY`: baldosas a las que el guardia ve al intruso (por defecto el área de
    /// visión de los NPC, `RANGO_VISION_X = 8`, `RANGO_VISION_Y = 6`, AI_NPC.bas:48).
    pub rango_x: i16,
    pub rango_y: i16,
    /// `Correa`: el guardia no persigue a nadie que esté a más de estas baldosas (caminando)
    /// de su puesto; si el intruso se aleja más, vuelve al puesto.
    pub correa: i16,
    /// `RadioAlerta`: el guardia que descubre a un intruso llama a los guardias de su facción
    /// que estén a estas baldosas o menos.
    pub radio_alerta: i16,
    /// `MaxGuardias`: guardias que pueden perseguir al mismo intruso a la vez.
    pub max_guardias: i16,
    /// `IntervaloHechizo`: milisegundos mínimos entre dos hechizos del mismo guardia.
    pub intervalo_hechizo: i32,
    /// `ProbInmovilizar`: % de los hechizos que son el de inmovilizar/paralizar (si el guardia
    /// lo tiene y el intruso no está ya inmovilizado).
    pub prob_inmovilizar: i16,
    /// `DuracionInmovilizar`: milisegundos que dura la inmovilización de un guardia (la del
    /// VB6 es `IntervaloParalizado` × 40 ms = 20 s con el Server.ini actual).
    pub duracion_inmovilizar: i32,
    /// `AtacaNewbies`: `1` = también ataca a los newbies (el VB6 no los protege).
    pub ataca_newbies: bool,
    /// `NivelDesafio`: contra intrusos de nivel menor, cada golpe o hechizo de daño que
    /// acierta saca al menos `DanoMinimo` % de su vida máxima (D-270). `0` = desactivado.
    pub nivel_desafio: u8,
    /// `DanoMinimo`: % de la vida máxima (ver `NivelDesafio`).
    pub dano_minimo_pct: i16,
}

impl Default for DefensaGuardias {
    fn default() -> Self {
        Self {
            rango_x: 8,
            rango_y: 6,
            correa: 14,
            radio_alerta: 10,
            max_guardias: 3,
            intervalo_hechizo: 5000,
            prob_inmovilizar: 20,
            duracion_inmovilizar: 1500,
            ataca_newbies: false,
            nivel_desafio: 0,
            dano_minimo_pct: 0,
        }
    }
}

/// Lee `[DEFENSA]`; sin el archivo o sin la sección, los valores por defecto. Los valores
/// negativos se toman como 0.
pub fn load_defensa_guardias_from(path: &Path) -> DefensaGuardias {
    let f = ProfileFile::load(path);
    let mut d = DefensaGuardias::default();
    let leer = |k: &str| f.get_opt("DEFENSA", k).map(|v| val(&v).max(0.0));
    let corto = |v: f64| v.min(i16::MAX as f64) as i16;
    let largo = |v: f64| v.min(i32::MAX as f64) as i32;
    if let Some(v) = leer("RangoX") {
        d.rango_x = corto(v);
    }
    if let Some(v) = leer("RangoY") {
        d.rango_y = corto(v);
    }
    if let Some(v) = leer("Correa") {
        d.correa = corto(v);
    }
    if let Some(v) = leer("RadioAlerta") {
        d.radio_alerta = corto(v);
    }
    if let Some(v) = leer("MaxGuardias") {
        d.max_guardias = corto(v);
    }
    if let Some(v) = leer("IntervaloHechizo") {
        d.intervalo_hechizo = largo(v);
    }
    if let Some(v) = leer("ProbInmovilizar") {
        d.prob_inmovilizar = corto(v.min(100.0));
    }
    if let Some(v) = leer("DuracionInmovilizar") {
        d.duracion_inmovilizar = largo(v);
    }
    if let Some(v) = leer("AtacaNewbies") {
        d.ataca_newbies = v != 0.0;
    }
    if let Some(v) = leer("NivelDesafio") {
        d.nivel_desafio = v.min(255.0) as u8;
    }
    if let Some(v) = leer("DanoMinimo") {
        d.dano_minimo_pct = corto(v.min(100.0));
    }
    d
}

/// `load_defensa_guardias_from(Dat/CiudadesFaccion.dat)`.
pub fn load_defensa_guardias(paths: &DataPaths) -> DefensaGuardias {
    load_defensa_guardias_from(&paths.data("Dat/CiudadesFaccion.dat"))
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
                centro: None,
            },
            Ciudad {
                nombre: "Arghal".into(),
                map: 151,
                x: 52,
                y: 75,
                centro: None,
            },
        ];
        assert_eq!(ciudad_de_mapa(&c, &t, 151), Some(2));
        assert_eq!(ciudad_de_mapa(&c, &t, 34), Some(1));
        assert_eq!(ciudad_de_mapa(&c, &t, 1), None);
        // Sin [DEFENSA]: los valores por defecto.
        assert_eq!(load_defensa_guardias_from(&p), DefensaGuardias::default());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parsea_defensa() {
        let dir = std::env::temp_dir().join(format!("coverao-defensa-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("f.dat");
        std::fs::write(
            &p,
            b"[MAPA1]\nFaccion=Real\n[Defensa]\nCorrea=20\nMaxGuardias=2\nIntervaloHechizo=3000\nProbInmovilizar=250\nRangoY=-4\nAtacaNewbies=1\n",
        )
        .unwrap();
        let d = load_defensa_guardias_from(&p);
        assert_eq!(d.correa, 20);
        assert_eq!(d.max_guardias, 2);
        assert_eq!(d.intervalo_hechizo, 3000);
        assert_eq!(d.prob_inmovilizar, 100);
        assert_eq!(d.rango_y, 0);
        assert_eq!(d.rango_x, 8);
        assert!(d.ataca_newbies);
        // La sección no es un mapa.
        assert_eq!(load_ciudades_faccion_from(&p).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
