//! `Dat/Niveles.dat` (D-506): cuánta experiencia pide cada nivel. No existe en el VB6: sin el
//! archivo (o si le falta algún nivel) vale la curva del código original (`nuevo_elu`).
//!
//! ```text
//! [INIT]
//! ExperienciaMuneco=25   ' % de la experiencia del VB6 que dan los muñecos de entrenamiento
//! [EXPERIENCIA]
//! Nivel1=1110            ' para pasar del 1 al 2
//! ...
//! Nivel59=58600000
//! ```

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Archivo de la curva.
pub const ARCHIVO_NIVELES: &str = "Dat/Niveles.dat";
/// Último nivel que pide experiencia (el máximo es 60).
pub const NIVELES_CON_EXPERIENCIA: u8 = 59;

/// Curva de experiencia propia.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Niveles {
    /// `elu[n - 1]`: experiencia para pasar del nivel `n` al siguiente.
    elu: Vec<i32>,
    /// Porcentaje de la experiencia del VB6 que dan los muñecos de entrenamiento.
    pub muneco_pct: i32,
}

impl Niveles {
    /// Experiencia que pide el nivel `n` (1 a 59).
    pub fn elu(&self, n: u8) -> Option<i32> {
        self.elu.get((n as usize).checked_sub(1)?).copied()
    }
}

/// Lee la curva; `None` si no está el archivo o si algún nivel falta, no es positivo o no entra
/// en un `Long`.
pub fn load_niveles(paths: &DataPaths) -> Option<Niveles> {
    let p = paths.data(ARCHIVO_NIVELES);
    if !p.exists() {
        return None;
    }
    load_niveles_from(&ProfileFile::load(&p))
}

/// Como [`load_niveles`], de un archivo ya abierto.
pub fn load_niveles_from(f: &ProfileFile) -> Option<Niveles> {
    let elu = (1..=NIVELES_CON_EXPERIENCIA)
        .map(|n| {
            let v = val(&f.get("EXPERIENCIA", &format!("Nivel{n}"))).round();
            (1.0..=i32::MAX as f64).contains(&v).then_some(v as i32)
        })
        .collect::<Option<Vec<i32>>>()?;
    let muneco = f.get("INIT", "ExperienciaMuneco");
    let muneco_pct = if muneco.trim().is_empty() { 100 } else { val(&muneco).clamp(0.0, 1000.0) as i32 };
    Some(Niveles { elu, muneco_pct })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archivo(hasta: u8, extra: &str) -> ProfileFile {
        let mut t = format!("[INIT]\r\n{extra}\r\n[EXPERIENCIA]\r\n");
        for n in 1..=hasta {
            t += &format!("Nivel{n}={}\r\n", n as i32 * 100);
        }
        ProfileFile::parse(&t)
    }

    #[test]
    fn curva_completa_o_nada() {
        let n = load_niveles_from(&archivo(59, "ExperienciaMuneco=25")).unwrap();
        assert_eq!((n.elu(1), n.elu(59), n.elu(60), n.elu(0)), (Some(100), Some(5900), None, None));
        assert_eq!(n.muneco_pct, 25);
        assert_eq!(load_niveles_from(&archivo(59, "")).unwrap().muneco_pct, 100);
        // Falta el 59: vale la del VB6 entera, no una mezcla.
        assert_eq!(load_niveles_from(&archivo(58, "")), None);
        assert_eq!(load_niveles_from(&ProfileFile::parse("")), None);
    }

    /// La del repo: completa, siempre creciente y con los niveles altos dentro del `Long`.
    #[test]
    fn la_del_repo() {
        let base = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../datos-editados");
        let n = load_niveles(&DataPaths::new(base, "/nonexistent")).unwrap();
        let v: Vec<i32> = (1..=59).map(|k| n.elu(k).unwrap()).collect();
        assert!(v.windows(2).all(|w| w[0] < w[1]), "{v:?}");
    }
}
