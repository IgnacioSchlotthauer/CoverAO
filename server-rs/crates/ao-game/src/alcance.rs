//! D-646: a qué casillas del mundo se puede llegar caminando o navegando.
//!
//! Una criatura sin `PosOrig` vuelve en una casilla al azar, y el VB6 no miraba si alguien podía ir hasta ahí: en algunos
//! mapas hay recintos sin puerta, y el que peleaba cuerpo a cuerpo se iba quedando sin criaturas.
//!
//! Se sale de las ciudades y de donde dejan los pasajes, y se cruza de un mapa a otro sólo por las salidas que se pueden pisar: hay
//! recintos partidos por el borde de dos mapas que sólo se comunican entre ellos. Se calcula una vez.

use crate::world::World;
use ao_data::consts::obj_type::{OT_PASAJES, OT_PUERTAS};
use ao_data::maps::WorldPos;
use std::collections::HashMap;

const LADO: i16 = 100;

/// Por mapa, las casillas a las que se llega. Los que no están son los que no se alcanzan (los del staff, las salas): ahí no se sabe.
#[derive(Default)]
pub struct Alcance(Option<HashMap<i16, Vec<bool>>>);

fn casilla(x: i16, y: i16) -> Option<usize> {
    ((1..=LADO).contains(&x) && (1..=LADO).contains(&y)).then(|| ((y - 1) * LADO + x - 1) as usize)
}

impl World {
    /// ¿Se puede ir hasta `p`? En un mapa al que no se llega desde ninguna ciudad, siempre sí.
    pub fn se_puede_llegar(&mut self, p: WorldPos) -> bool {
        if self.alcance.0.is_none() {
            self.alcance.0 = Some(self.casillas_alcanzables());
        }
        let mapa = self.alcance.0.as_ref().and_then(|a| a.get(&p.map));
        mapa.map_or(true, |v| casilla(p.x, p.y).is_some_and(|i| v[i]))
    }

    /// Relleno en cuatro direcciones. Las puertas sin llave cuentan como paso (ocupan su casilla y la de la izquierda).
    fn casillas_alcanzables(&self) -> HashMap<i16, Vec<bool>> {
        let puerta = |map: i16, x: i16, y: i16| {
            let Ok(t) = self.tile(map, x, y) else { return false };
            t.obj_info.obj_index > 0 && self.obj(t.obj_info.obj_index).is_ok_and(|o| o.obj_type == OT_PUERTAS && o.llave == 0)
        };
        let mut v: HashMap<i16, Vec<bool>> = HashMap::new();
        // `true`: se aparece ahí, aunque la casilla esté bloqueada (el servidor pone al lado).
        let mut pila: Vec<(WorldPos, bool)> = self.data.ciudades.iter().map(|c| (WorldPos { map: c.map, x: c.x, y: c.y }, true)).collect();
        for i in 1..=i16::MAX {
            let Ok(o) = self.obj(i) else { break };
            if o.obj_type == OT_PASAJES {
                pila.push((WorldPos { map: o.hasta_map as i16, x: o.hasta_x as i16, y: o.hasta_y as i16 }, true));
            }
        }
        while let Some((p, aparece)) = pila.pop() {
            let (Some(i), Ok(t)) = (casilla(p.x, p.y), self.tile(p.map, p.x, p.y)) else { continue };
            let m = v.entry(p.map).or_insert_with(|| vec![false; (LADO as usize) * (LADO as usize)]);
            if m[i] || t.blocked == 1 && !aparece && !puerta(p.map, p.x, p.y) && !puerta(p.map, p.x + 1, p.y) {
                continue;
            }
            m[i] = true;
            if t.tile_exit.map > 0 {
                pila.push((t.tile_exit, true));
            }
            pila.extend([(1, 0), (-1, 0), (0, 1), (0, -1)].map(|(dx, dy)| (WorldPos { x: p.x + dx, y: p.y + dy, ..p }, false)));
        }
        v
    }
}
