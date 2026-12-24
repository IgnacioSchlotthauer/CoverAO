//! Poder de equipo (PE, PLAN-BATTLEMAP 4.3): de 0 a 4, el promedio del escalón de lo puesto en
//! el cuerpo, el arma, la cabeza y el escudo.

use crate::world::World;
use ao_data::battle::BattleDat;

/// Escalón de un objeto: 0 si es de tienda; si es de los que vende el intendente (fabricados),
/// según el nivel mínimo que pide y `[ESCALONES]`.
pub fn escalon(d: &BattleDat, obj: i16, nivel_minimo: u8) -> i32 {
    if d.precio(obj).is_none() {
        return 0;
    }
    d.escalones.iter().filter(|e| nivel_minimo as i32 >= **e).count() as i32
}

/// Promedio de los escalones. Sin escudo (báculos, armas de dos manos) se cuenta sobre 3 piezas;
/// lo que falta en el cuerpo, el arma o la cabeza vale 0.
pub fn promedio(cuerpo: i32, arma: i32, cabeza: i32, escudo: Option<i32>) -> f64 {
    let suma = (cuerpo + arma + cabeza + escudo.unwrap_or(0)) as f64;
    suma / if escudo.is_some() { 4.0 } else { 3.0 }
}

impl World {
    /// PE de `ui` con lo que tiene puesto ahora.
    pub fn battle_poder(&self, ui: i16) -> f64 {
        let Some(b) = &self.battle else { return 0.0 };
        let inv = &self.users[ui as usize].invent;
        let de = |o: i16| match self.obj(o) {
            Ok(x) if o > 0 => escalon(&b.datos, o, x.min_elv),
            _ => 0,
        };
        let arma = if inv.weapon_eqp_obj_index > 0 { inv.weapon_eqp_obj_index } else { inv.nudi_eqp_index };
        let escudo = (inv.escudo_eqp_obj_index > 0).then(|| de(inv.escudo_eqp_obj_index));
        promedio(de(inv.armour_eqp_obj_index), de(arma), de(inv.casco_eqp_obj_index), escudo)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_data::paths::DataPaths;

    #[test]
    fn promedio_con_y_sin_escudo() {
        assert_eq!(promedio(0, 0, 0, Some(0)), 0.0);
        assert_eq!(promedio(4, 4, 4, Some(4)), 4.0);
        assert_eq!(promedio(4, 4, 4, None), 4.0);
        assert_eq!(promedio(2, 1, 0, None), 1.0);
        assert_eq!(promedio(2, 1, 0, Some(1)), 1.0);
    }

    /// Cada pieza del kit es escalón 0 y las de la tienda caen por su nivel.
    #[test]
    fn escalones_por_nivel() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        let mut d = BattleDat::load(&DataPaths::new(&raiz, &raiz)).unwrap();
        for (clase, _) in ao_data::battle::CLASES {
            for raza in 1..=6 {
                for o in d.kit(clase as i32, raza) {
                    assert_eq!(escalon(&d, *o, 40), 0, "el kit {o} es de tienda");
                }
            }
        }
        // Uno fabricado nuevo entra solo en su escalón, sin tocar la tabla.
        d.precios.insert(31_000, 2_000);
        for (nivel, e) in [(29, 0), (30, 1), (36, 1), (37, 2), (42, 2), (43, 3), (47, 3), (49, 3), (50, 4), (60, 4)] {
            assert_eq!(escalon(&d, 31_000, nivel), e, "nivel {nivel}");
        }
    }
}
