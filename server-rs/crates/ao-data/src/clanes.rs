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
}
