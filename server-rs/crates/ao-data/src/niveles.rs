//! `Dat/Niveles.dat` (D-506): cuánta experiencia pide cada nivel. No existe en el VB6: sin el
//! archivo (o si le falta algún nivel) vale la curva del código original (`nuevo_elu`).
//!
//! ```text
//! [INIT]
//! ExperienciaMuneco=25   ' % de la experiencia del VB6 que dan los muñecos de entrenamiento
//! DesnivelLibre=8        ' niveles por encima del tuyo que una criatura rinde entera (D-532)
//! DesnivelPorNivel=5     ' % menos por cada nivel de más
//! DesnivelMinimo=25      ' % que rinde como mínimo
//! Grupo2=80              ' % de la experiencia de la criatura que se reparte un grupo de 2 (a 5)
//! [EXPERIENCIA]
//! Nivel1=6270            ' para pasar del 1 al 2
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
#[derive(Debug, Clone, PartialEq)]
pub struct Niveles {
    /// `elu[n - 1]`: experiencia para pasar del nivel `n` al siguiente.
    elu: Vec<i32>,
    /// Porcentaje de la experiencia del VB6 que dan los muñecos de entrenamiento.
    pub muneco_pct: i32,
    /// D-532: hasta cuántos niveles por encima del personaje una criatura rinde entera.
    pub desnivel_libre: f64,
    /// Cuánto baja (0 a 1) por cada nivel de más, y lo que rinde como mínimo.
    pub desnivel_por_nivel: f64,
    pub desnivel_minimo: f64,
    /// Parte (0 a 1) de la experiencia de una criatura que se reparten 2, 3, 4 y 5 miembros.
    pub grupo: [f64; 4],
}

impl Niveles {
    /// Experiencia que pide el nivel `n` (1 a 59).
    pub fn elu(&self, n: u8) -> Option<i32> {
        self.elu.get((n as usize).checked_sub(1)?).copied()
    }

    /// D-532: qué parte de su experiencia le da una criatura de nivel `criatura` a un personaje
    /// de nivel `elv`: entera hasta `DesnivelLibre` niveles por encima y después cada vez menos,
    /// para que con ayuda no convenga cazar cosas muy por encima de uno.
    pub fn factor_desnivel(&self, criatura: f64, elv: u8) -> f64 {
        let de_mas = (criatura - elv as f64 - self.desnivel_libre).max(0.0);
        (1.0 - de_mas * self.desnivel_por_nivel).clamp(self.desnivel_minimo, 1.0)
    }

    /// D-532: qué parte de la experiencia de una criatura se reparte un grupo con `cerca`
    /// miembros peleando juntos. Solo, entera.
    pub fn factor_grupo(&self, cerca: usize) -> f64 {
        cerca.checked_sub(2).map_or(1.0, |i| self.grupo[i.min(3)])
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
    let num = |clave: &str, defecto: f64, tope: f64| {
        let t = f.get("INIT", clave);
        if t.trim().is_empty() { defecto } else { val(&t).clamp(0.0, tope) }
    };
    Some(Niveles {
        elu,
        muneco_pct: num("ExperienciaMuneco", 100.0, 1000.0) as i32,
        desnivel_libre: num("DesnivelLibre", 0.0, 100.0),
        desnivel_por_nivel: num("DesnivelPorNivel", 0.0, 100.0) / 100.0,
        desnivel_minimo: num("DesnivelMinimo", 0.0, 100.0) / 100.0,
        grupo: [2, 3, 4, 5].map(|n| num(&format!("Grupo{n}"), 100.0, 1000.0) / 100.0),
    })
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
        let n = load_niveles_from(&archivo(59, "")).unwrap();
        assert_eq!(n.muneco_pct, 100);
        // Sin las claves nuevas nada cambia.
        assert_eq!((n.factor_desnivel(60.0, 1), n.factor_grupo(1), n.factor_grupo(5)), (1.0, 1.0, 1.0));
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

    #[test]
    fn desnivel_y_grupo() {
        let n = load_niveles_from(&archivo(
            59,
            "DesnivelLibre=8\r\nDesnivelPorNivel=5\r\nDesnivelMinimo=25\r\nGrupo2=80\r\nGrupo5=95",
        ))
        .unwrap();
        // Hasta 8 niveles por encima, entera; después 5 % menos por nivel; nunca menos de 25 %.
        assert_eq!((n.factor_desnivel(10.0, 30), n.factor_desnivel(38.0, 30)), (1.0, 1.0));
        assert!((n.factor_desnivel(48.0, 30) - 0.5).abs() < 1e-9);
        assert_eq!(n.factor_desnivel(60.0, 5), 0.25);
        assert_eq!([0, 1, 2, 3, 5, 9].map(|c| n.factor_grupo(c)), [1.0, 1.0, 0.8, 1.0, 0.95, 0.95]);
    }
}
