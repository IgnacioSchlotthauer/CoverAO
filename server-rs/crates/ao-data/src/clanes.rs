//! `Dat/Clanes.dat` (D-528): qué hace falta para fundar un clan. No existe en el VB6: sin el archivo
//! vale lo del código original (nivel 25, 90 de Liderazgo y una Gema Lunar).
//!
//! ```text
//! [FUNDAR]
//! Nivel=25
//! Liderazgo=90
//! Oro=5000000
//! Obj1=406-1          ' número de objeto - cantidad
//! ```

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Archivo de los clanes.
pub const ARCHIVO_CLANES: &str = "Dat/Clanes.dat";
/// Hasta cuántos `ObjN` se leen.
const MAX_OBJETOS: usize = 20;

/// Requisitos para fundar un clan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FundarClan {
    pub nivel: u8,
    pub liderazgo: u8,
    pub oro: i32,
    /// `(objeto, cantidad)`: se gastan al fundar.
    pub objetos: Vec<(i16, i16)>,
}

/// Lee los requisitos; `None` si no está el archivo.
pub fn load_fundar_clan(paths: &DataPaths) -> Option<FundarClan> {
    let p = paths.data(ARCHIVO_CLANES);
    p.exists().then(|| load_fundar_clan_from(&ProfileFile::load(&p)))
}

/// Como [`load_fundar_clan`], de un archivo ya abierto.
pub fn load_fundar_clan_from(f: &ProfileFile) -> FundarClan {
    let num = |clave: &str, defecto: f64, tope: f64| {
        let t = f.get("FUNDAR", clave);
        if t.trim().is_empty() { defecto } else { val(&t).clamp(0.0, tope) }
    };
    FundarClan {
        nivel: num("Nivel", 25.0, 60.0) as u8,
        liderazgo: num("Liderazgo", 90.0, 100.0) as u8,
        oro: num("Oro", 0.0, i32::MAX as f64) as i32,
        objetos: (1..=MAX_OBJETOS)
            .filter_map(|i| {
                let t = f.get("FUNDAR", &format!("Obj{i}"));
                let mut p = t.split('-');
                let obj = val(p.next()?) as i16;
                let cant = p.next().map_or(1, |x| val(x) as i16);
                (obj > 0 && cant > 0).then_some((obj, cant))
            })
            .collect(),
    }
}

/// D-530: las reglas de los clanes con roles, bóveda y sede (`[BOVEDA]`, `[CUPO]`, `[MIEMBROS]` y
/// `[SEDE]` del mismo archivo). Lo que falta toma el valor de [`ReglasClan::default`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReglasClan {
    /// Lugares de la bóveda y cuántos miembros entran: lo inicial y cada mejora, con su precio.
    pub boveda: Vec<(u8, i32)>,
    pub cupo: Vec<(u8, i32)>,
    /// Días sin poder sacar nada al entrar o subir de rol.
    pub espera_dias: i64,
    /// Días sin entrar con los que el líder pierde el mando.
    pub ausencia_dias: i64,
    /// El mapa que se copia para la sede de cada clan y dónde se aparece; 0: no hay sedes.
    pub sede_mapa: i16,
    pub sede_x: i16,
    pub sede_y: i16,
}

/// Lugares que puede tener una bóveda.
pub const MAX_BOVEDA_CLAN: u8 = 100;

impl Default for ReglasClan {
    fn default() -> Self {
        Self {
            boveda: vec![(20, 0), (40, 10_000_000), (60, 25_000_000), (80, 60_000_000)],
            cupo: vec![(20, 0), (30, 10_000_000), (40, 25_000_000), (50, 60_000_000)],
            espera_dias: 3,
            ausencia_dias: 30,
            sede_mapa: 0,
            sede_x: 50,
            sede_y: 50,
        }
    }
}

/// Lee las reglas; sin el archivo, las de [`ReglasClan::default`].
pub fn load_reglas_clan(paths: &DataPaths) -> ReglasClan {
    let p = paths.data(ARCHIVO_CLANES);
    if p.exists() { load_reglas_clan_from(&ProfileFile::load(&p)) } else { ReglasClan::default() }
}

/// Como [`load_reglas_clan`], de un archivo ya abierto.
pub fn load_reglas_clan_from(f: &ProfileFile) -> ReglasClan {
    let d = ReglasClan::default();
    let num = |sec: &str, clave: &str, defecto: f64, min: f64, tope: f64| {
        let t = f.get(sec, clave);
        if t.trim().is_empty() { defecto } else { val(&t).clamp(min, tope) }
    };
    let escalones = |sec: &str, d: &[(u8, i32)], tope: u8| {
        if f.get(sec, "Inicial").trim().is_empty() {
            return d.to_vec();
        }
        let mut v = vec![(num(sec, "Inicial", 1.0, 1.0, tope as f64) as u8, 0)];
        for i in 1..=10 {
            let t = f.get(sec, &format!("Mejora{i}"));
            let Some((n, oro)) = t.split_once('-') else { break };
            v.push((val(n).clamp(1.0, tope as f64) as u8, val(oro).clamp(0.0, i32::MAX as f64) as i32));
        }
        v
    };
    let t = f.get("SEDE", "Entrada");
    let (x, y) = t.split_once('-').map_or((d.sede_x, d.sede_y), |(x, y)| (val(x) as i16, val(y) as i16));
    ReglasClan {
        boveda: escalones("BOVEDA", &d.boveda, MAX_BOVEDA_CLAN),
        cupo: escalones("CUPO", &d.cupo, 250),
        espera_dias: num("MIEMBROS", "Espera", d.espera_dias as f64, 0.0, 365.0) as i64,
        ausencia_dias: num("MIEMBROS", "Ausencia", d.ausencia_dias as f64, 1.0, 3650.0) as i64,
        sede_mapa: num("SEDE", "Mapa", 0.0, 0.0, i16::MAX as f64) as i16,
        sede_x: x,
        sede_y: y,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_los_requisitos() {
        let f = load_fundar_clan_from(&ProfileFile::parse(
            "[FUNDAR]\r\nNivel=40\r\nOro=5000000\r\nObj1=406-1\r\nObj2=408-2\r\nObj3=\r\n",
        ));
        assert_eq!((f.nivel, f.liderazgo, f.oro), (40, 90, 5_000_000));
        assert_eq!(f.objetos, vec![(406, 1), (408, 2)]);
    }

    #[test]
    fn lee_las_reglas() {
        assert_eq!(load_reglas_clan_from(&ProfileFile::parse("[FUNDAR]\r\nNivel=40\r\n")), ReglasClan::default());
        let r = load_reglas_clan_from(&ProfileFile::parse(
            "[BOVEDA]\r\nInicial=10\r\nMejora1=200-500\r\nMejora2=\r\n[MIEMBROS]\r\nEspera=0\r\n[SEDE]\r\nMapa=859\r\nEntrada=50-70\r\n",
        ));
        assert_eq!(r.boveda, [(10, 0), (100, 500)], "con el tope de lugares");
        assert_eq!(r.cupo, ReglasClan::default().cupo);
        assert_eq!((r.espera_dias, r.ausencia_dias), (0, 30));
        assert_eq!((r.sede_mapa, r.sede_x, r.sede_y), (859, 50, 70));
    }
}
