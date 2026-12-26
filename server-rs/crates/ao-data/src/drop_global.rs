//! `Dat/DropGlobal.dat` (D-528): objetos que puede soltar cualquier criatura, con una chance muy baja.
//! No existe en el VB6 de CoverAO: sin el archivo no hay. La idea es la de Imperium Clásico
//! (`GlobalDROPObject`, Modulo_InventANDobj.bas:114), pero su piso de 1 % por criatura era demasiado.
//!
//! ```text
//! [INIT]
//! UnaCada=1000        ' una criatura del nivel de referencia suelta algo una de cada tantas
//! NivelReferencia=50
//! NivelMinimo=10      ' las más débiles no sueltan nada
//! Obj1=406-1          ' número de objeto - peso
//! ```
//!
//! La chance baja con el cuadrado del nivel de la criatura: las débiles se matan mucho más rápido y
//! así una hora de caza rinde parecido en cualquier nivel.

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Archivo del drop global.
pub const ARCHIVO_DROP_GLOBAL: &str = "Dat/DropGlobal.dat";
/// Hasta cuántos `ObjN` se leen.
const MAX_OBJETOS: usize = 50;

/// Qué puede soltar cualquier criatura.
#[derive(Debug, Clone, PartialEq)]
pub struct DropGlobal {
    una_cada: f64,
    nivel_referencia: f64,
    nivel_minimo: f64,
    /// `(objeto, peso)`.
    pub objetos: Vec<(i16, i32)>,
}

impl DropGlobal {
    /// Probabilidad (0 a 1) de que una criatura de ese nivel suelte algo.
    pub fn chance(&self, nivel: f64) -> f64 {
        if nivel < self.nivel_minimo {
            return 0.0;
        }
        ((nivel / self.nivel_referencia).powi(2) / self.una_cada).min(1.0)
    }

    /// Qué objeto toca con `r` entre 0 y 1.
    pub fn elegir(&self, r: f64) -> i16 {
        let total: i32 = self.objetos.iter().map(|o| o.1).sum();
        let mut falta = r * total as f64;
        for &(obj, peso) in &self.objetos {
            falta -= peso as f64;
            if falta < 0.0 {
                return obj;
            }
        }
        self.objetos.last().map_or(0, |o| o.0)
    }
}

/// Lee el archivo; `None` si no está o no tiene objetos.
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
    let objetos: Vec<(i16, i32)> = (1..=MAX_OBJETOS)
        .filter_map(|i| {
            let t = f.get("INIT", &format!("Obj{i}"));
            let mut p = t.split('-');
            let obj = val(p.next()?) as i16;
            let peso = p.next().map_or(1, |x| val(x) as i32);
            (obj > 0 && peso > 0).then_some((obj, peso))
        })
        .collect();
    let una_cada = num("UnaCada", 0.0);
    (una_cada >= 1.0 && !objetos.is_empty()).then(|| DropGlobal {
        una_cada,
        nivel_referencia: num("NivelReferencia", 50.0).max(1.0),
        nivel_minimo: num("NivelMinimo", 1.0),
        objetos,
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
    fn chance_segun_el_nivel() {
        let d = leer("[INIT]\r\nUnaCada=1000\r\nNivelReferencia=50\r\nNivelMinimo=10\r\nObj1=406-1\r\nObj2=408-3\r\n").unwrap();
        assert_eq!(d.chance(50.0), 0.001);
        assert_eq!(d.chance(25.0), 0.00025);
        assert_eq!(d.chance(9.9), 0.0);
        assert_eq!([d.elegir(0.0), d.elegir(0.24), d.elegir(0.26), d.elegir(0.9999)], [406, 406, 408, 408]);
        assert_eq!(leer("[INIT]\r\nUnaCada=0\r\nObj1=406-1\r\n"), None);
        assert_eq!(leer("[INIT]\r\nUnaCada=1000\r\n"), None);
    }

    #[test]
    fn nivel_como_los_carteles() {
        assert_eq!(nivel_criatura(1, 1), 1.0);
        assert_eq!(nivel_criatura(3000, 1).round(), 10.0);
        assert_eq!(nivel_criatura(21_000, 400).round(), 50.0);
    }
}
