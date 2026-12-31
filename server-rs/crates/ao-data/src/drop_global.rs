//! `Dat/DropGlobal.dat` (D-528, D-529): objetos que puede soltar cualquier criatura, con una chance muy
//! baja. No existe en el VB6 de CoverAO: sin el archivo no hay. La idea es la de Imperium Clásico
//! (`GlobalDROPObject`, Modulo_InventANDobj.bas:114), pero su piso de 1 % por criatura era demasiado.
//!
//! ```text
//! [INIT]
//! NivelMinimo=10      ' las criaturas más débiles no sueltan nada
//! DiferenciaMaxima=15 ' ni las que tienen más de 15 niveles menos que quien las mata
//! [DROP1]
//! UnaCada=1300000     ' una de cada tantas criaturas suelta uno de estos objetos
//! Objetos=406,408     ' todos con la misma chance
//! [COFRE]             ' D-641: el Cofre de Pociones
//! Objeto=2089
//! PorHora=2           ' cuántos caen, en promedio, por hora de caza seguida
//! [RELIQUIAS]         ' D-644: el Cofre de Reliquias, igual
//! Objeto=2090
//! PorHora=0.04
//! ```

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Archivo del drop global.
pub const ARCHIVO_DROP_GLOBAL: &str = "Dat/DropGlobal.dat";
/// Hasta cuántos `[DROPn]` se leen.
const MAX_DROPS: usize = 50;
/// Nivel desde el que subir no da más fuerza (D-450): con el 60 se cuenta como 50.
const NIVEL_TOPE: u8 = 50;

/// Uno de los `[DROPn]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drop {
    /// Una de cada tantas criaturas.
    pub una_cada: u32,
    /// Cae uno, todos con la misma chance.
    pub objetos: Vec<i16>,
}

/// Qué puede soltar cualquier criatura.
#[derive(Debug, Clone, PartialEq)]
pub struct DropGlobal {
    pub nivel_minimo: f64,
    pub diferencia_maxima: f64,
    pub drops: Vec<Drop>,
    /// D-641 y D-644: los cofres (el de pociones y el de reliquias) y cuántos caen por hora de caza.
    pub cofres: Vec<(i16, f64)>,
}

impl DropGlobal {
    /// ¿Cuenta una criatura de nivel `criatura` matada por alguien de nivel `quien`?
    pub fn cuenta(&self, criatura: f64, quien: u8) -> bool {
        criatura >= self.nivel_minimo && quien.min(NIVEL_TOPE) as f64 - criatura <= self.diferencia_maxima
    }
}

impl Drop {
    /// Qué cae con un número al azar cualquiera.
    pub fn tirar(&self, azar: u64) -> Option<i16> {
        let cada = self.una_cada as u64;
        (azar % cada == 0).then(|| self.objetos[(azar / cada % self.objetos.len() as u64) as usize])
    }
}

/// Lee el archivo; `None` si no está o no tiene ningún objeto.
pub fn load_drop_global(paths: &DataPaths) -> Option<DropGlobal> {
    let p = paths.data(ARCHIVO_DROP_GLOBAL);
    p.exists().then(|| load_drop_global_from(&ProfileFile::load(&p)))?
}

/// Como [`load_drop_global`], de un archivo ya abierto.
pub fn load_drop_global_from(f: &ProfileFile) -> Option<DropGlobal> {
    let num = |clave: &str, defecto: f64| {
        let t = f.get("INIT", clave);
        if t.trim().is_empty() { defecto } else { val(&t) }
    };
    let drops: Vec<Drop> = (1..=MAX_DROPS)
        .filter_map(|i| {
            let sec = format!("DROP{i}");
            let una_cada = val(&f.get(&sec, "UnaCada"));
            let objetos: Vec<i16> =
                f.get(&sec, "Objetos").split(',').map(|x| val(x) as i16).filter(|&o| o > 0).collect();
            ((1.0..=u32::MAX as f64).contains(&una_cada) && !objetos.is_empty())
                .then_some(Drop { una_cada: una_cada as u32, objetos })
        })
        .collect();
    let cofres: Vec<(i16, f64)> = ["COFRE", "RELIQUIAS"]
        .iter()
        .map(|s| (val(&f.get(s, "Objeto")) as i16, val(&f.get(s, "PorHora"))))
        .filter(|c| c.0 > 0 && c.1 > 0.0)
        .collect();
    (!drops.is_empty() || !cofres.is_empty()).then(|| DropGlobal {
        nivel_minimo: num("NivelMinimo", 1.0),
        diferencia_maxima: num("DiferenciaMaxima", 60.0),
        drops,
        cofres,
    })
}

/// "Nivel" de una criatura: el de `tools/inventario_mundo.py` (`nivel_npc`), interpolando el
/// logaritmo de vida × golpe entre criaturas de referencia. Es el que dicen los carteles.
pub fn nivel_criatura(max_hp: i32, max_hit: i32) -> f64 {
    const ANCLAS: [(f64, f64); 8] = [
        (5.0, 1.0),
        (1320.0, 6.0),
        (3000.0, 10.0),
        (58500.0, 20.0),
        (319000.0, 28.0),
        (1350000.0, 38.0),
        (4000000.0, 45.0),
        (8400000.0, 50.0),
    ];
    let x = (max_hp.max(1) as f64 * max_hit.max(1) as f64).ln();
    if x <= ANCLAS[0].0.ln() {
        return 1.0;
    }
    let i = ANCLAS.iter().skip(1).position(|a| x <= a.0.ln()).unwrap_or(ANCLAS.len() - 2);
    let ((x0, y0), (x1, y1)) = (ANCLAS[i], ANCLAS[i + 1]);
    y0 + (y1 - y0) * (x - x0.ln()) / (x1.ln() - x0.ln())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leer(t: &str) -> Option<DropGlobal> {
        load_drop_global_from(&ProfileFile::parse(t))
    }

    #[test]
    fn lee_y_reparte() {
        let d = leer(
            "[INIT]\r\nNivelMinimo=10\r\nDiferenciaMaxima=15\r\n[DROP1]\r\nUnaCada=100\r\nObjetos=406, 408\r\n\
             [DROP2]\r\nUnaCada=2000\r\nObjetos=1081\r\n[DROP3]\r\nUnaCada=0\r\nObjetos=5\r\n",
        )
        .unwrap();
        assert_eq!(d.drops.len(), 2);
        assert_eq!(d.drops[1], Drop { una_cada: 2000, objetos: vec![1081] });
        assert!(d.cuenta(10.0, 25) && !d.cuenta(9.9, 10) && !d.cuenta(10.0, 26));
        assert!(d.cuenta(35.0, 60), "del 50 al 60 no se es más fuerte");
        let cae: Vec<Option<i16>> = (0..1000).map(|a| d.drops[0].tirar(a)).collect();
        assert_eq!(cae.iter().filter(|c| **c == Some(406)).count(), 5);
        assert_eq!(cae.iter().filter(|c| **c == Some(408)).count(), 5);
        assert_eq!(leer("[INIT]\r\nNivelMinimo=10\r\n"), None);
    }

    #[test]
    fn nivel_como_los_carteles() {
        assert_eq!(nivel_criatura(1, 1), 1.0);
        assert_eq!(nivel_criatura(3000, 1).round(), 10.0);
        assert_eq!(nivel_criatura(21_000, 400).round(), 50.0);
    }
}
