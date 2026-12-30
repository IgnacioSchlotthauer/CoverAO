//! Armas arrojadizas (D-165, `[compat] arrojadizas`): las armas con `SubTipo=5` del `obj.dat` de
//! CoverAO (Daga Arrojadiza 576/671/751, Shuriken 720, Jabalina 741, Hacha Arrojadiza 980/1241)
//! se lanzan a distancia con la skill Armas Arrojadizas. Las lanzas son armas largas (D-647).
//!
//! Como V0.9 (`ref2/sf_coverao/x`, `Protocol.bas` `HandleWorkLeftClick`
//! `Case eSkill.ArmasArrojadizas`; `InvUsuario.bas` `UseInvItem` `Case 2 'Daga arrojadiza`;
//! `SistemaCombate.bas` `PoderAtaqueArpon`): doble clic sobre el montón equipado pide el objetivo
//! (como el arco), cada tiro gasta una del montón equipado (no hay munición aparte: el arma es la
//! munición), quita 1-10 de energía, usa los intervalos del arco, el poder de ataque sale de la
//! skill Armas Arrojadizas (con el modificador de proyectiles de la clase: `Balance.dat` no tiene
//! el `AtaqueArpon` de V0.9) y el daño es el del arma, como cualquier arma. Cuerpo a cuerpo no se
//! usan (V0.9 `HandleAttack`: "No podés usar así esta arma.").

use crate::consts::{RANGO_VISION_X, RANGO_VISION_Y};
use crate::send::font;
use crate::world::World;
use ao_data::consts::{gender, obj_type as ot, skill};
use ao_data::objs::ObjData;
use vb6compat::VbResult;

/// `SubTipo` de las armas arrojadizas en el `obj.dat` de CoverAO.
pub const SUBTIPO_ARROJADIZA: u8 = 5;

/// ¿`d` es un arma arrojadiza (sin contar la opción)?
pub fn es_arrojadiza(d: &ObjData) -> bool {
    d.obj_type == ot::OT_WEAPON && d.sub_tipo == SUBTIPO_ARROJADIZA && d.proyectil == 0
}

impl World {
    /// ¿El objeto `oi` es un arma arrojadiza y la opción está activa?
    pub fn arrojadiza(&self, oi: i16) -> bool {
        self.opts.arrojadizas && oi > 0 && self.obj(oi).map(es_arrojadiza).unwrap_or(false)
    }

    /// ¿Tiene equipada un arma arrojadiza?
    pub fn arrojadiza_equipada(&self, ui: i16) -> bool {
        self.arrojadiza(self.users[ui as usize].invent.weapon_eqp_obj_index)
    }

    /// Doble clic sobre un arma arrojadiza (V0.9 `UseInvItem`, `Case 2`): tiene que estar
    /// equipada y en modo combate; pide el objetivo con la skill Armas Arrojadizas.
    pub fn usar_arrojadiza(&mut self, ui: i16, slot_equipado: bool) {
        if !slot_equipado {
            self.write_console_msg(1, ui, "Antes de lanzarla tenés que equipártela.", font::INFO);
            return;
        }
        if !self.users[ui as usize].flags.modo_combate {
            self.write_console_msg(
                1,
                ui,
                "No estás en modo de combate, presiona la tecla \"C\" para pasar al modo combate.",
                font::INFO,
            );
            return;
        }
        self.write(ui, &ao_protocol::ServerPacket::WorkRequestTarget { skill: skill::ARROJADIZAS });
    }

    /// Clic de trabajo con la skill Armas Arrojadizas (V0.9 `HandleWorkLeftClick`).
    pub fn lanzar_arrojadiza(&mut self, ui: i16, x: i16, y: i16) -> VbResult<()> {
        if !self.intervalo_permite_atacar(ui, false)
            || !self.intervalo_permite_lanzar_spell(ui, false)
            || !self.intervalo_permite_usar_arcos(ui, true)
        {
            return Ok(());
        }
        let (w, w_slot) = {
            let inv = &self.users[ui as usize].invent;
            (inv.weapon_eqp_obj_index, inv.weapon_eqp_slot)
        };
        if w == 0 || !self.arrojadiza(w) {
            self.write_console_msg(1, ui, "No tenés equipada un arma arrojadiza.", font::INFO);
            return Ok(());
        }
        if !self.users[ui as usize].invent.valido(w_slot as i32) || self.users[ui as usize].invent.slot(w_slot as i32)?.amount < 1 {
            self.write_console_msg(1, ui, "No te quedan armas para lanzar.", font::INFO);
            return Ok(());
        }
        if self.users[ui as usize].stats.min_sta >= 10 {
            let r = self.rng.random_number(1, 10);
            self.quitar_sta(ui, r as i16)?;
        } else {
            let msg = if self.users[ui as usize].genero == gender::HOMBRE as i32 {
                "Estas muy cansado para luchar."
            } else {
                "Estas muy cansada para luchar."
            };
            self.write_console_msg(1, ui, msg, font::INFO);
            return Ok(());
        }
        let map = self.users[ui as usize].pos.map;
        self.look_at_tile_con(ui, map, x, y, crate::gamelogic::Mira::Ataque)?;
        let (tu, tn, my) = {
            let u = &self.users[ui as usize];
            (u.flags.target_user, u.flags.target_npc, u.pos)
        };
        if tu > 0 {
            if (self.user(tu as i32)?.pos.y - my.y).abs() > RANGO_VISION_Y {
                self.write_console_msg(1, ui, "Estás demasiado lejos para atacar.", font::WARNING);
                return Ok(());
            }
            if tu == ui {
                self.write_console_msg(1, ui, "¡No puedes atacarte a vos mismo!", font::INFO);
                return Ok(());
            }
            if !self.puede_atacar(ui, tu)? {
                return Ok(());
            }
            self.usuario_ataca_usuario(ui, tu)?;
        } else if tn > 0 {
            let np = self.npc(tn as i32)?.pos;
            if (np.y - my.y).abs() > RANGO_VISION_Y && (np.x - my.x).abs() > RANGO_VISION_X {
                self.write_console_msg(1, ui, "Estas demasiado lejos para atacar.", font::WARNING);
                return Ok(());
            }
            if self.npcs[tn as usize].attackable != 0 {
                self.usuario_ataca_npc(ui, tn)?;
            }
        }
        // Se gasta una del montón equipado después del golpe (V0.9). Al terminarse el montón,
        // `QuitarUserInvItem` desequipa.
        let slot = self.users[ui as usize].invent.weapon_eqp_slot;
        if slot >= 1 {
            self.quitar_user_inv_item(ui, slot, 1)?;
            self.update_user_inv(false, ui, slot)?;
        }
        Ok(())
    }
}
