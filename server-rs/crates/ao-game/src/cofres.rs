//! D-641 (P-317): el Cofre de Pociones. No existe en el VB6.
//!
//! En vez de una o dos pociones sueltas, cada tanto una criatura deja un cofre con entre 100 y 500, repartidas según
//! la clase de quien lo abre (`Cofre*`, `ConMana` y `SinMana` del objeto). Cuántos caen lo dice `[COFRE]` de
//! `Dat/DropGlobal.dat`, en cofres **por hora de caza**: la chance de cada criatura es la parte de esa hora que vale su
//! experiencia (`Dat/Niveles.dat` sale de las mismas horas). Así caen parejo en todos los niveles, un jefe
//! grande lo deja casi seguro y matar bichos fáciles no conviene. Va al inventario; en grupo cada uno tiene su propia suerte y, entre todos,
//! salen los mismos cofres que cazando solo.

use crate::inv::Obj;
use crate::npc::Npc;
use crate::pelea_bajos::horas_de_nivel;
use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::consts::npc_type;
use vb6compat::VbResult;

/// El cofre que aparece y el que se abre (`docs-migracion/SONIDOS-NUEVOS.md`).
pub const SND_APARECE: i32 = 586;
pub const SND_ABRE: i32 = 587;

/// Un número al azar de 64 bits. No usa `Rnd`: con sus 24 bits no hay chances de una en millones que sean parejas.
pub(crate) fn azar() -> u64 {
    use std::hash::{BuildHasher, Hasher};
    std::collections::hash_map::RandomState::new().build_hasher().finish()
}

impl World {
    /// ¿Puede dejar algo de `Dat/DropGlobal.dat`? No cuentan los guardias, las de los entrenadores ni las mansas.
    pub(crate) fn suelta_de_todo(&self, npc: &Npc, ui: i16) -> bool {
        ui > 0
            && !self.en_battle()
            && npc.hostile == 1
            && npc.attackable == 1
            && npc.maestro_npc <= 0
            && ![npc_type::GUARDIA_REAL, npc_type::GUARDIAS_CAOS].contains(&(npc.npc_type as i16))
    }

    /// Chance (0 a 1) de que `npc` le deje un cofre a `ui` si la mató solo.
    pub fn chance_de_cofre(&self, npc: &Npc, ui: i16) -> VbResult<f64> {
        let Some((_, por_hora)) = self.data.drop_global.as_ref().and_then(|d| d.cofre) else {
            return Ok(0.0);
        };
        let nivel = self.users[ui as usize].stats.elv.clamp(1, self.nivel_maximo().max(2) - 1);
        let elu = self.elu_nivel(nivel);
        if elu <= 0 || npc.give_exp <= 0 {
            return Ok(0.0);
        }
        let exp = self.exp_por_desnivel(ui, self.nivel_que_cuenta(npc), npc.give_exp)?;
        let horas = horas_de_nivel(nivel) * exp as f64 / elu as f64;
        Ok((por_hora * horas * (100 + self.colgante_botin(ui)) as f64 / 100.0).clamp(0.0, 1.0))
    }

    /// Los que cobran por una criatura que mató `ui`: los de su grupo que comparten la experiencia, y `ui` al final.
    pub(crate) fn los_que_cobran(&self, npc: &Npc, ui: i16) -> Vec<i16> {
        let p = npc.pos;
        let mut cobran = match self.users[ui as usize].party_index {
            pi if pi > 0 => self.miembros_de(pi),
            _ => Vec::new(),
        };
        cobran.retain(|&o| o != ui && self.comparte_exp(o, p.map, p.x, p.y));
        cobran.push(ui);
        cobran
    }

    /// `MuereNpc`: el sorteo de cada uno.
    pub fn npc_cofre(&mut self, npc: &Npc, ui: i16) -> VbResult<()> {
        let Some((obj_index, _)) = self.data.drop_global.as_ref().and_then(|d| d.cofre) else {
            return Ok(());
        };
        if !self.suelta_de_todo(npc, ui) {
            return Ok(());
        }
        let cobran = self.los_que_cobran(npc, ui);
        for &u in &cobran {
            let chance = self.chance_de_cofre(npc, u)? / cobran.len() as f64;
            if azar() as f64 / u64::MAX as f64 >= chance {
                continue;
            }
            let nombre = self.obj(obj_index)?.name.clone();
            let cofre = Obj { amount: 1, obj_index };
            let pos = self.users[u as usize].pos;
            let texto = if self.meter_item_en_inventario(u, cofre) {
                format!("¡Encontraste un {nombre}! Abrilo con doble clic.")
            } else {
                self.tirar_item_al_piso(pos, cofre, true);
                format!("¡Encontraste un {nombre}! No te entra: quedó en el piso.")
            };
            self.aviso_dorado(1, u, &texto);
            self.write_wave(u, SND_APARECE, pos.x, pos.y);
        }
        Ok(())
    }

    /// `UseInvItem` sobre un cofre: lo gasta y deja las pociones en el inventario.
    pub(crate) fn abrir_cofre(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let so = *self.users[ui as usize].invent.slot(slot as i32)?;
        let Some(cofre) = self.obj(so.obj_index)?.cofre.clone() else {
            return Ok(());
        };
        let con_mana = self.users[ui as usize].stats.max_man > 0;
        // Se mira con el cofre más lleno, para que el lugar que pide no dependa de la suerte.
        let mira = slot as usize - 1;
        if so.amount == 1 {
            self.users[ui as usize].invent.object[mira].obj_index = 0;
        }
        let entra = self.entra_premio(ui, &cofre.repartir(cofre.maximo, con_mana));
        self.users[ui as usize].invent.object[mira] = so;
        if !entra {
            self.write_console_msg(1, ui, "No tenés lugar en el inventario para lo que trae el cofre.", font::INFO);
            return Ok(());
        }
        let total = self.rng.random_number(cofre.minimo as i32, cofre.maximo as i32) as i16;
        self.quitar_user_inv_item(ui, slot, 1)?;
        self.update_user_inv(false, ui, slot)?;
        let mut trae = Vec::new();
        for (obj_index, amount) in cofre.repartir(total, con_mana) {
            let o = Obj { amount, obj_index };
            if !self.meter_item_en_inventario(ui, o) {
                let pos = self.users[ui as usize].pos;
                self.tirar_item_al_piso(pos, o, true);
            }
            trae.push(format!("{amount} × {}", self.obj(obj_index)?.name));
        }
        self.aviso_dorado(1, ui, &format!("El cofre traía {}.", trae.join(", ")));
        let pos = self.users[ui as usize].pos;
        self.play_wave(SendTarget::ToPCArea, ui, SND_ABRE, pos.x, pos.y);
        Ok(())
    }
}
