//! ModAreas.bas: sistema de áreas de 9×9 tiles.
//!
//! Se replican las tablas tal como las arma `InitAreas`, incluida la rareza de que
//! `AreasInfo(x, y) = (x \ 9 + 1) * (y \ 9 + 1)` **no** es un ID único (p.ej. las áreas (0,1) y
//! (1,0) comparten ID 2): pasar entre dos áreas con el mismo producto no dispara
//! `CheckUpdateNeededUser`. Ver MIGRATION_LOG R-021.
//!
//! `ConnGroups(map).UserEntrys` se modela como `Vec<i16>` conservando el orden (agregar al
//! final, quitar corriendo el resto), que es el orden de envío de `SendData`. El
//! auto-dimensionado por `AreasStats.dat` (`OptValue`) sólo afectaba la capacidad del array.

use crate::world::World;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// `USER_NUEVO` (ModAreas.bas:48).
pub const USER_NUEVO: u8 = 255;

/// `AreaInfo` (ModAreas.bas:30).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AreaInfo {
    pub area_pertenece_x: i16,
    pub area_pertenece_y: i16,
    pub area_recive_x: i16,
    pub area_recive_y: i16,
    pub min_x: i16,
    pub min_y: i16,
    pub area_id: i32,
}

/// Tablas precalculadas de `InitAreas`.
#[derive(Debug, Clone)]
pub struct AreaTables {
    /// `AreasRecive(0 To 12)`.
    pub areas_recive: [i16; 13],
}

impl Default for AreaTables {
    fn default() -> Self {
        let mut areas_recive = [0i16; 13];
        for (i, a) in areas_recive.iter_mut().enumerate().take(12) {
            let i = i as i32;
            let mut v = 1i32 << i;
            if i != 0 {
                v |= 1 << (i - 1);
            }
            if i != 11 {
                v |= 1 << (i + 1);
            }
            *a = v as i16;
        }
        Self { areas_recive }
    }
}

/// `AreasInfo(x, y)` (1..=100): `(x \ 9 + 1) * (y \ 9 + 1)`.
pub fn area_id(x: i16, y: i16) -> i32 {
    (x as i32 / 9 + 1) * (y as i32 / 9 + 1)
}

/// Comprueba `AreasInfo(x, y)` con los límites del array (1..=100): fuera ⇒ error 9.
fn area_id_checked(x: i16, y: i16) -> VbResult<i32> {
    if !(1..=100).contains(&x) || !(1..=100).contains(&y) {
        return Err(vb6compat::VbError::SubscriptOutOfRange);
    }
    Ok(area_id(x, y))
}

/// Rango a recorrer y nuevos `MinX/MinY` según el heading (común a users y NPCs).
fn compute_range(info: &mut AreaInfo, head: u8, pos_x: i16, pos_y: i16) -> (i32, i32, i32, i32) {
    let mut min_x = info.min_x as i32;
    let mut min_y = info.min_y as i32;
    let (mut max_x, mut max_y) = (0i32, 0i32);
    match head {
        1 => {
            // NORTH
            max_y = min_y - 1;
            min_y -= 9;
            max_x = min_x + 26;
            info.min_x = min_x as i16;
            info.min_y = min_y as i16;
        }
        3 => {
            // SOUTH
            max_y = min_y + 35;
            min_y += 27;
            max_x = min_x + 26;
            info.min_x = min_x as i16;
            info.min_y = (min_y - 18) as i16;
        }
        4 => {
            // WEST
            max_x = min_x - 1;
            min_x -= 9;
            max_y = min_y + 26;
            info.min_x = min_x as i16;
            info.min_y = min_y as i16;
        }
        2 => {
            // EAST
            max_x = min_x + 35;
            min_x += 27;
            max_y = min_y + 26;
            info.min_x = (min_x - 18) as i16;
            info.min_y = min_y as i16;
        }
        USER_NUEVO => {
            min_y = ((pos_y as i32 / 9) - 1) * 9;
            max_y = min_y + 26;
            min_x = ((pos_x as i32 / 9) - 1) * 9;
            max_x = min_x + 26;
            info.min_x = min_x as i16;
            info.min_y = min_y as i16;
        }
        _ => {
            // Heading inválido: el VB6 no entra en ninguna rama y usa MaxX = MaxY = 0.
        }
    }
    if min_y < 1 {
        min_y = 1;
    }
    if min_x < 1 {
        min_x = 1;
    }
    if max_y > 100 {
        max_y = 100;
    }
    if max_x > 100 {
        max_x = 100;
    }
    (min_x, max_x, min_y, max_y)
}

impl World {
    /// Precalculados al final de `CheckUpdateNeeded*`.
    fn precalc(&self, info: &mut AreaInfo, x: i16, y: i16) -> VbResult<()> {
        let tx = (x / 9) as usize;
        let ty = (y / 9) as usize;
        info.area_recive_x = *self
            .area_tables
            .areas_recive
            .get(tx)
            .ok_or(vb6compat::VbError::SubscriptOutOfRange)?;
        info.area_pertenece_x = (1i32 << tx) as i16;
        info.area_recive_y = *self
            .area_tables
            .areas_recive
            .get(ty)
            .ok_or(vb6compat::VbError::SubscriptOutOfRange)?;
        info.area_pertenece_y = (1i32 << ty) as i16;
        info.area_id = area_id_checked(x, y)?;
        Ok(())
    }

    /// `CheckUpdateNeededUser` (ModAreas.bas:132). Sin `On Error`: los errores suben.
    pub fn check_update_needed_user(&mut self, user_index: i16, head: u8) -> VbResult<()> {
        let pos = self.user(user_index as i32)?.pos;
        if self.users[user_index as usize].areas_info.area_id == area_id_checked(pos.x, pos.y)? {
            return Ok(());
        }
        let mut info = self.users[user_index as usize].areas_info;
        let (min_x, max_x, min_y, max_y) = compute_range(&mut info, head, pos.x, pos.y);
        self.users[user_index as usize].areas_info = info;
        let map = pos.map;
        // "Esto es para ke el cliente elimine lo fuera de area..."
        self.write(
            user_index,
            &ServerPacket::AreaChanged {
                x: crate::send::to_u8(pos.x as i32),
                y: crate::send::to_u8(pos.y as i32),
            },
        );
        for x in min_x..=max_x {
            for y in min_y..=max_y {
                let (x, y) = (x as i16, y as i16);
                let t = *self.tile(map, x, y)?;
                if t.user_index != 0 {
                    let temp = t.user_index;
                    if user_index != temp {
                        self.make_user_char(false, user_index, temp, map, x, y)?;
                        let upos = self.users[user_index as usize].pos;
                        self.make_user_char(false, temp, user_index, upos.map, upos.x, upos.y)?;
                        for lc in 0..15 {
                            let p1 = self.users[user_index as usize].ch.particles[lc];
                            if p1 != 0 {
                                let ci = self.users[user_index as usize].ch.char_index;
                                self.write_create_char_particle(temp, ci, p1, -1);
                            }
                            let p2 = self.users[temp as usize].ch.particles[lc];
                            if p2 != 0 {
                                let ci = self.users[temp as usize].ch.char_index;
                                self.write_create_char_particle(user_index, ci, p2, -1);
                            }
                        }
                        {
                            let tu = &self.users[temp as usize];
                            if tu.flags.invisible != 0 || tu.flags.oculto != 0 {
                                let ci = tu.ch.char_index;
                                self.write(
                                    user_index,
                                    &ServerPacket::SetInvisible {
                                        char_index: ci,
                                        invisible: true,
                                    },
                                );
                            }
                        }
                        {
                            let uu = &self.users[user_index as usize];
                            if uu.flags.invisible != 0 || uu.flags.oculto != 0 {
                                let ci = uu.ch.char_index;
                                self.write(
                                    temp,
                                    &ServerPacket::SetInvisible {
                                        char_index: ci,
                                        invisible: true,
                                    },
                                );
                            }
                        }
                        self.flush_buffer(temp);
                    } else if head == USER_NUEVO {
                        self.make_user_char(false, user_index, user_index, map, x, y)?;
                    }
                }
                if t.npc_index != 0 {
                    self.make_npc_char(false, user_index, t.npc_index, map, x, y)?;
                }
                if t.obj_info.obj_index != 0 {
                    let oi = t.obj_info.obj_index;
                    let (otype, grh) = {
                        let o = self.data.objs.get(oi as i32)?;
                        (o.obj_type, o.grh_index)
                    };
                    // D-455: los carteles se mandan igual. En el VB6 eran casi todos muebles
                    // (ObjType 20, se mandan); D-451 los pasó a 8 para poder leerlos y el
                    // cliente no los trae en su mapa: sin esto quedaban invisibles.
                    if !crate::gamelogic::es_objeto_fijo(otype) || otype == ao_data::consts::obj_type::OT_CARTELES {
                        self.write_object_create(user_index, grh, x, y, oi);
                        if otype == ao_data::consts::obj_type::OT_PUERTAS {
                            let b = self.tile(map, x, y)?.blocked;
                            self.bloquear(false, user_index, x, y, b != 0);
                            let b2 = self.tile(map, x - 1, y)?.blocked;
                            self.bloquear(false, user_index, x - 1, y, b2 != 0);
                        }
                    }
                }
            }
        }
        let pos = self.users[user_index as usize].pos;
        let mut info = self.users[user_index as usize].areas_info;
        self.precalc(&mut info, pos.x, pos.y)?;
        self.users[user_index as usize].areas_info = info;
        Ok(())
    }

    /// `CheckUpdateNeededNpc` (ModAreas.bas:272).
    pub fn check_update_needed_npc(&mut self, npc_index: i16, head: u8) -> VbResult<()> {
        let pos = self.npc(npc_index as i32)?.pos;
        if self.npcs[npc_index as usize].areas_info.area_id == area_id_checked(pos.x, pos.y)? {
            return Ok(());
        }
        let mut info = self.npcs[npc_index as usize].areas_info;
        let (min_x, max_x, min_y, max_y) = compute_range(&mut info, head, pos.x, pos.y);
        self.npcs[npc_index as usize].areas_info = info;
        if self.map_info(pos.map)?.num_users != 0 {
            for x in min_x..=max_x {
                for y in min_y..=max_y {
                    let ui = self.tile(pos.map, x as i16, y as i16)?.user_index;
                    if ui != 0 {
                        let p = self.npcs[npc_index as usize].pos;
                        self.make_npc_char(false, ui, npc_index, p.map, p.x, p.y)?;
                    }
                }
            }
        }
        let mut info = self.npcs[npc_index as usize].areas_info;
        self.precalc(&mut info, pos.x, pos.y)?;
        self.npcs[npc_index as usize].areas_info = info;
        Ok(())
    }

    /// `QuitarUser` (ModAreas.bas:358).
    pub fn quitar_user(&mut self, user_index: i16, map: i16) -> VbResult<()> {
        let g = self.conn_group_mut(map)?;
        if let Some(i) = g.iter().position(|&u| u == user_index) {
            g.remove(i);
        }
        Ok(())
    }

    /// `AgregarUser` (ModAreas.bas:389).
    pub fn agregar_user(&mut self, user_index: i16, map: i16) -> VbResult<()> {
        if !self.mapa_valido(map) {
            return Ok(());
        }
        let g = self.conn_group_mut(map)?;
        if !g.contains(&user_index) {
            g.push(user_index);
        }
        let ai = &mut self.users[user_index as usize].areas_info;
        ai.area_id = 0;
        ai.area_pertenece_x = 0;
        ai.area_pertenece_y = 0;
        ai.area_recive_x = 0;
        ai.area_recive_y = 0;
        self.check_update_needed_user(user_index, USER_NUEVO)
    }

    /// `AgregarNpc` (ModAreas.bas:436).
    pub fn agregar_npc(&mut self, npc_index: i16) -> VbResult<()> {
        let ai = &mut self.npcs[npc_index as usize].areas_info;
        ai.area_id = 0;
        ai.area_pertenece_x = 0;
        ai.area_pertenece_y = 0;
        ai.area_recive_x = 0;
        ai.area_recive_y = 0;
        self.check_update_needed_npc(npc_index, USER_NUEVO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_recive_como_init_areas() {
        // ModAreas.bas:71: (2^i) Or 2^(i-1) Or 2^(i+1), con bordes en 0 y 11.
        let t = AreaTables::default();
        assert_eq!(t.areas_recive[0], 0b11);
        assert_eq!(t.areas_recive[1], 0b111);
        assert_eq!(t.areas_recive[11], 0b1100_0000_0000);
        assert_eq!(t.areas_recive[12], 0);
    }

    #[test]
    fn area_id_no_es_unico() {
        // ModAreas.bas:82: (x\9+1)*(y\9+1) ⇒ (9,1) y (1,9) dan el mismo ID.
        assert_eq!(area_id(9, 1), 2);
        assert_eq!(area_id(1, 9), 2);
        assert_eq!(area_id(100, 100), 144);
    }

    #[test]
    fn rango_user_nuevo() {
        let mut i = AreaInfo::default();
        let r = compute_range(&mut i, USER_NUEVO, 50, 50);
        // MinX = ((50\9)-1)*9 = 36, MaxX = 62.
        assert_eq!(r, (36, 62, 36, 62));
        assert_eq!((i.min_x, i.min_y), (36, 36));
        let mut i = AreaInfo::default();
        let r = compute_range(&mut i, USER_NUEVO, 5, 5);
        assert_eq!(r, (1, 17, 1, 17));
        assert_eq!((i.min_x, i.min_y), (-9, -9));
    }
}
