//! D-644 (P-319): los potenciadores de las reliquias, las armas que sólo salen del Cofre de Reliquias
//! (`crate::cofres`). No existen en el VB6. Cada arma tiene uno (`Potenciador=Velocidad,8` en obj.dat):
//!
//! - `Velocidad`: el golpe, la flecha o, con un báculo, el hechizo salen más seguido.
//! - `RoboVida`: cura una parte del daño del golpe, contra jugadores y criaturas.
//! - `Perfora`: una parte de la armadura del otro no cuenta.
//! - `Cazadora`: más daño a las criaturas.
//! - `AhorraMana`: los hechizos cuestan menos.
//!
//! Ni el robo de vida ni el daño a criaturas sirven contra los jefes, como los anillos y los colgantes.

use crate::world::World;
use ao_data::objs::{efecto_magico, Potenciador};
use ao_data::spells::Hechizo;

impl World {
    /// Cuánto le da a `ui`, en %, el arma o los nudillos que lleva (0: no tiene ese potenciador).
    pub(crate) fn potenciador(&self, ui: i16, cual: Potenciador) -> i32 {
        let Some(u) = self.users.get(ui as usize) else { return 0 };
        let oi = if u.invent.weapon_eqp_obj_index > 0 { u.invent.weapon_eqp_obj_index } else { u.invent.nudi_eqp_index };
        if oi <= 0 {
            return 0;
        }
        self.obj(oi).ok().and_then(|o| o.potenciador).filter(|p| p.0 == cual).map_or(0, |p| p.1)
    }

    /// Por cuánto se multiplica la velocidad del golpe, la de los hechizos y la de las flechas.
    pub(crate) fn velocidad_del_arma(&self, ui: i16) -> (f64, f64, f64) {
        let v = 1.0 + self.potenciador(ui, Potenciador::Velocidad) as f64 / 100.0;
        if v == 1.0 {
            return (1.0, 1.0, 1.0);
        }
        match self.obj(self.users[ui as usize].invent.weapon_eqp_obj_index) {
            Ok(o) if o.proyectil == 1 => (1.0, 1.0, v),
            Ok(o) if o.efecto_magico == efecto_magico::DANO_MAGICO => (1.0, v, 1.0),
            _ => (v, 1.0, 1.0),
        }
    }

    /// Al cambiar de arma: si con la nueva se pega a otro ritmo, el cliente se entera.
    pub(crate) fn velocidad_revisar(&mut self, ui: i16) {
        if self.velocidad_del_arma(ui) != self.users[ui as usize].velocidad_enviada {
            self.enviar_intervalos(ui);
        }
    }

    /// El maná que le cuesta `sp` a `ui`.
    pub fn mana_que_gasta(&self, ui: i16, sp: &Hechizo) -> i16 {
        let m = sp.mana_de(self.users[ui as usize].clase);
        (m as i32 * (100 - self.potenciador(ui, Potenciador::AhorraMana)) / 100) as i16
    }

    /// Lo que queda de una defensa `def` después de lo que perfora el arma de `ui`.
    pub(crate) fn def_perforada(&self, ui: i16, def: i32) -> i32 {
        if def <= 0 { def } else { def * (100 - self.potenciador(ui, Potenciador::Perfora)) / 100 }
    }

    /// Cuánto más daño a la criatura `ni`, como factor.
    pub(crate) fn factor_cazadora(&self, ui: i16, ni: i16) -> f64 {
        let p = self.potenciador(ui, Potenciador::Cazadora);
        let sirve = p > 0 && self.npcs.get(ni as usize).is_some_and(|n| n.maestro_user == 0 && n.flags.reaparece_min == 0);
        if sirve { (100 + p) as f64 / 100.0 } else { 1.0 }
    }

    /// `ui` le sacó `dano` de vida con el arma a un jugador (`ni` 0) o a la criatura `ni`.
    pub(crate) fn robar_vida_con_el_arma(&mut self, ui: i16, ni: i16, dano: i32) {
        let p = self.potenciador(ui, Potenciador::RoboVida);
        if p == 0 || dano <= 0 || ni > 0 && self.npcs[ni as usize].flags.reaparece_min != 0 {
            return;
        }
        self.vida_de_habilidad(ui, (dano * p + 99) / 100);
    }
}
