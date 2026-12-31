//! D-641 (P-317): el Cofre de Pociones. No existe en el VB6.
//!
//! En vez de una o dos pociones sueltas, cada tanto una criatura deja un cofre con entre 100 y 500, repartidas según
//! la clase de quien lo abre (`Cofre*`, `ConMana` y `SinMana` del objeto). Cuántos caen lo dice `[COFRE]` de
//! `Dat/DropGlobal.dat`, en cofres **por hora de caza**: la chance de cada criatura es la parte de esa hora que vale su
//! experiencia (`Dat/Niveles.dat` sale de las mismas horas). Así caen parejo en todos los niveles, un jefe
//! grande lo deja casi seguro y matar bichos fáciles no conviene. Va al inventario; en grupo cada uno tiene su propia suerte y, entre todos,
//! salen los mismos cofres que cazando solo.
//!
//! D-644 (P-319): el Cofre de Reliquias cae igual, pero uno cada muchas horas, y trae un arma para la clase y el nivel del
//! que lo abre (`Reliquias=` del objeto). Esas armas no se venden, no se fabrican ni las tira nadie.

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
/// Los mismos dos del Cofre de Reliquias.
pub const SND_APARECE_RELIQUIAS: i32 = 588;
pub const SND_ABRE_RELIQUIAS: i32 = 589;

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

    /// Chance (0 a 1) de que `npc` le deje a `ui`, si la mató solo, un cofre de los que salen `por_hora` por hora de caza.
    pub fn chance_de_cofre(&self, npc: &Npc, ui: i16, por_hora: f64) -> VbResult<f64> {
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

    /// `MuereNpc`: el sorteo de cada uno, por cada clase de cofre.
    pub fn npc_cofre(&mut self, npc: &Npc, ui: i16) -> VbResult<()> {
        let cofres = self.data.drop_global.as_ref().map_or(Vec::new(), |d| d.cofres.clone());
        if cofres.is_empty() || !self.suelta_de_todo(npc, ui) {
            return Ok(());
        }
        let cobran = self.los_que_cobran(npc, ui);
        // Cada uno sortea con la parte de la experiencia que cobra (`party_obtener_exito`). Repartida en partes iguales, llevar al lado a
        // uno de nivel 1 multiplicaba los cofres.
        let e = self.exponente_nivel_party() as f64;
        let peso = |w: &World, u: i16| (w.users[u as usize].stats.elv as f64).powf(e);
        let suma: f64 = cobran.iter().map(|&u| peso(self, u)).sum();
        for (&u, &(obj_index, por_hora)) in cobran.iter().flat_map(|u| cofres.iter().map(move |c| (u, c))) {
            let chance = self.chance_de_cofre(npc, u, por_hora)? * peso(self, u) / suma;
            if azar() as f64 / u64::MAX as f64 >= chance {
                continue;
            }
            let (nombre, reliquias) = (self.obj(obj_index)?.name.clone(), !self.obj(obj_index)?.reliquias.is_empty());
            let cofre = Obj { amount: 1, obj_index };
            let pos = self.users[u as usize].pos;
            let texto = if self.meter_item_en_inventario(u, cofre) {
                format!("¡Encontraste un {nombre}! Abrilo con doble clic.")
            } else {
                self.tirar_item_al_piso(pos, cofre, true);
                format!("¡Encontraste un {nombre}! No te entra: quedó en el piso.")
            };
            self.aviso_dorado(1, u, &texto);
            self.write_wave(u, if reliquias { SND_APARECE_RELIQUIAS } else { SND_APARECE }, pos.x, pos.y);
            if reliquias {
                let quien = self.users[u as usize].name.clone();
                self.log_desarrollo(&format!("{quien} encontró un {nombre} en el mapa {} ({})", npc.pos.map, npc.name));
                self.cofre_fragmentos_de_reliquias(u, &nombre);
            }
        }
        Ok(())
    }

    /// Las armas del cofre que puede traerle a `ui`: las de su clase del escalón más alto que su nivel alcanza. `Err` con
    /// lo que hay que decirle si ninguna.
    pub fn reliquias_para(&self, ui: i16, lista: &[i16]) -> Result<Vec<i16>, String> {
        let pide = |oi: i16| self.obj(oi).map_or(u8::MAX, |o| o.min_elv);
        let mias: Vec<i16> = lista.iter().copied().filter(|&oi| self.clase_puede_usar_item(ui, oi)).collect();
        let Some(desde) = mias.iter().map(|&oi| pide(oi)).min() else {
            return Err("Ninguna de las armas del cofre es para tu clase. Vendéselo a otro jugador o subastalo.".into());
        };
        let nivel = self.users[ui as usize].stats.elv;
        match mias.iter().map(|&oi| pide(oi)).filter(|&n| n <= nivel).max() {
            Some(tope) => Ok(mias.into_iter().filter(|&oi| pide(oi) == tope).collect()),
            None => Err(format!("Todavía no: el cofre te daría un arma de nivel {desde}. Guardalo hasta entonces, o vendéselo a otro jugador.")),
        }
    }

    /// `UseInvItem` sobre el Cofre de Reliquias: lo cambia por el arma, y se enteran todos.
    fn abrir_reliquias(&mut self, ui: i16, slot: u8, lista: &[i16]) -> VbResult<()> {
        let hay = match self.reliquias_para(ui, lista) {
            Ok(h) => h,
            Err(por_que) => {
                self.write_console_msg(1, ui, &por_que, font::INFO);
                return Ok(());
            }
        };
        let i = slot as usize - 1;
        let so = self.users[ui as usize].invent.object[i];
        if so.amount == 1 {
            self.users[ui as usize].invent.object[i].obj_index = 0;
        }
        // Antes de sortear y para todas: si no, con el inventario lleno se podría insistir hasta que saliera la que ya se tiene.
        let entra = hay.iter().all(|&oi| self.entra_premio(ui, &[(oi, 1)]));
        self.users[ui as usize].invent.object[i] = so;
        if !entra {
            self.write_console_msg(1, ui, "No tenés lugar en el inventario para lo que trae el cofre.", font::INFO);
            return Ok(());
        }
        let oi = hay[(azar() % hay.len() as u64) as usize];
        let cofre = self.obj(so.obj_index)?.name.clone();
        self.quitar_user_inv_item(ui, slot, 1)?;
        self.update_user_inv(false, ui, slot)?;
        let pos = self.users[ui as usize].pos;
        let arma = Obj { amount: 1, obj_index: oi };
        if !self.meter_item_en_inventario(ui, arma) {
            self.tirar_item_al_piso(pos, arma, true);
        }
        let (quien, nombre) = (self.users[ui as usize].name.clone(), self.obj(oi)?.name.clone());
        self.aviso_dorado(1, ui, &format!("El cofre traía una reliquia: {nombre}."));
        self.play_wave(SendTarget::ToPCArea, ui, SND_ABRE_RELIQUIAS, pos.x, pos.y);
        self.log_desarrollo(&format!("{quien} abrió un {cofre} y sacó {nombre} ({oi})"));
        let aviso = crate::send::console_msg(1, &format!("{quien} abrió un {cofre} y encontró {nombre}."), font::GUILD);
        self.send_data(SendTarget::ToAll, 0, &aviso);
        Ok(())
    }

    /// `UseInvItem` sobre un cofre: lo gasta y deja lo que trae en el inventario.
    pub(crate) fn abrir_cofre(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        // Lo que trae cae en la casilla del cofre, y el trato se cierra con lo que haya ahí.
        if self.users[ui as usize].com_usu.objeto > 0 {
            self.write_console_msg(1, ui, "No podés abrir un cofre mientras comerciás.", font::INFO);
            return Ok(());
        }
        let so = *self.users[ui as usize].invent.slot(slot as i32)?;
        let reliquias = self.obj(so.obj_index)?.reliquias.clone();
        if !reliquias.is_empty() {
            return self.abrir_reliquias(ui, slot, &reliquias);
        }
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
