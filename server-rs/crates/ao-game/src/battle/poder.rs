//! Poder de equipo (PE, PLAN-BATTLEMAP 4.3): de 0 a 4, el promedio del escalón de lo puesto en
//! el cuerpo, el arma, la cabeza y el escudo.

use crate::send::font;
use crate::world::World;
use ao_data::battle::BattleDat;
use ao_data::consts::obj_type as ot;
use ao_protocol::battle::centesimas;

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
        self.poder_de(self.battle_piezas(ui))
    }

    /// Lo puesto en el cuerpo, el arma, la cabeza y el escudo.
    fn battle_piezas(&self, ui: i16) -> [i16; 4] {
        let inv = &self.users[ui as usize].invent;
        let arma = if inv.weapon_eqp_obj_index > 0 { inv.weapon_eqp_obj_index } else { inv.nudi_eqp_index };
        [inv.armour_eqp_obj_index, arma, inv.casco_eqp_obj_index, inv.escudo_eqp_obj_index]
    }

    fn poder_de(&self, [cuerpo, arma, cabeza, escudo]: [i16; 4]) -> f64 {
        let Some(b) = &self.battle else { return 0.0 };
        let de = |o: i16| match self.obj(o) {
            Ok(x) if o > 0 => escalon(&b.datos, o, x.min_elv),
            _ => 0,
        };
        promedio(de(cuerpo), de(arma), de(cabeza), (escudo > 0).then(|| de(escudo)))
    }

    /// En el Coliseo de novatos (D-494): ¿con el objeto de esa casilla puesto pasaría el poder de
    /// equipo que se permite? Si pasa, lo avisa y no se lo pone.
    pub(crate) fn battle_equipo_de_mas(&mut self, ui: i16, slot: u8) -> bool {
        let Some(b) = &self.battle else { return false };
        let u = &self.users[ui as usize];
        let Some(maximo) = b.datos.arena(u.pos.map).and_then(|a| a.poder_maximo) else { return false };
        let Ok(o) = u.invent.slot(slot as i32) else { return false };
        let (oi, puesto) = (o.obj_index, o.equipped != 0);
        let Ok(obj) = self.obj(oi) else { return false };
        if puesto || self.es_gm(ui) {
            return false;
        }
        let mut p = self.battle_piezas(ui);
        match (obj.obj_type, obj.sub_tipo) {
            (ot::OT_ARMADURA, 0) => p[0] = oi,
            (ot::OT_ARMADURA, 1) => p[2] = oi,
            (ot::OT_ARMADURA, 2) => p[3] = oi,
            (ot::OT_WEAPON | ot::OT_NUDILLOS, _) => {
                p[1] = oi;
                // Un arma de dos manos saca el escudo que no es para eso.
                if self.opts.armas_dos_manos && obj.dos_manos == 1 && self.obj(p[3]).is_ok_and(|e| e.dos_manos == 0) {
                    p[3] = 0;
                }
            }
            _ => return false,
        }
        if (self.poder_de(p) * 100.0).round() as i32 <= maximo {
            return false;
        }
        let m = format!("Con eso pasarías de {} de poder de equipo, el tope del Coliseo de novatos.", centesimas(maximo));
        self.write_console_msg(1, ui, &m, font::INFO);
        true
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
