//! InvUsuario.bas y Modulo_InventANDobj.bas: inventario de usuarios y NPCs, objetos en el
//! piso, equipamiento y uso de ítems.

use crate::consts::*;
use crate::send::{font, to_u8, SendTarget};
use crate::tcp::{I_CABEZA_MUERTO, I_CUERPO_MUERTO, NINGUN_ARMA, NINGUN_CASCO, NINGUN_ESCUDO};
use crate::world::World;
use ao_data::consts::{class, gender, npc_type, obj_type as ot, race, skill, NUMCLASES};
use ao_data::maps::{ObjSlot, WorldPos};
use ao_data::objs::{efecto_magico, ObjData};
use ao_protocol::ServerPacket;
use vb6compat::num::{cint, long_to_byte, long_to_int};
use vb6compat::{VbError, VbResult};

/// `Obj` (Declares.bas): índice + cantidad.
pub type Obj = ObjSlot;

/// `NpcType` de los piratas en `NPCs.dat` (tabla de Imperium, Declares.bas:322-335: 7
/// transportadores). `eNPCType.Pirata` vale 10, que en los datos es el Cazarecompensas (D-104).
pub const NPC_TRANSPORTADOR: i32 = 7;

/// Cuerpo desnudo por género y raza (`DarCuerpoDesnudo`, General.bas:34).
pub fn cuerpo_desnudo(g: i32, r: i32) -> i16 {
    if g == gender::HOMBRE as i32 {
        match r {
            x if x == race::HUMANO as i32 => 21,
            x if x == race::DROW as i32 => 32,
            x if x == race::ELFO as i32 => 21,
            x if x == race::GNOMO as i32 => 53,
            x if x == race::ENANO as i32 => 53,
            x if x == race::ORCO as i32 => 248,
            _ => 0,
        }
    } else if g == gender::MUJER as i32 {
        match r {
            x if x == race::HUMANO as i32 => 39,
            x if x == race::DROW as i32 => 40,
            // El VB6 dice 259, que en este cliente es una armadura; V0.9 usa el de la humana (D-556).
            x if x == race::ELFO as i32 => 39,
            x if x == race::GNOMO as i32 => 60,
            x if x == race::ENANO as i32 => 60,
            x if x == race::ORCO as i32 => 249,
            _ => 0,
        }
    } else {
        0
    }
}

impl World {
    /// `ObjData(i)` con chequeo de rango (error 9).
    pub fn obj(&self, oi: i16) -> VbResult<&ObjData> {
        self.data.objs.get(oi as i32)
    }

    /// `Call ChangeUserChar(UserIndex, .Char.body, .Char.Head, .Char.heading, .Char.WeaponAnim,
    /// .Char.ShieldAnim, .Char.CascoAnim)`: el patrón más común.
    pub fn refresh_user_char(&mut self, ui: i16) {
        let c = self.users[ui as usize].ch;
        self.change_user_char(
            ui,
            c.body,
            c.head,
            to_u8(c.heading),
            c.weapon_anim,
            c.shield_anim,
            c.casco_anim,
        );
    }

    /// `TieneObjetosRobables` (InvUsuario.bas:32). `On Error Resume Next`.
    pub fn tiene_objetos_robables(&self, ui: i16) -> bool {
        let inv = &self.users[ui as usize].invent;
        for o in inv.slots_activos().into_iter().map(|s| inv.object[s as usize - 1]) {
            if o.obj_index > 0 {
                let Ok(d) = self.obj(o.obj_index) else {
                    continue;
                };
                if d.obj_type != ot::OT_LLAVES
                    && d.obj_type != ot::OT_MONTURAS
                    && d.obj_type != ot::OT_BARCOS
                {
                    return true;
                }
            }
        }
        false
    }

    /// `ClasePuedeUsarItem` (InvUsuario.bas:58). Devuelve `False` sólo si `ObjIndex = 0`, si
    /// la clase figura en `ClaseProhibida` (con `ClaseTipo = 0`) o ante un error; el resto de
    /// la lógica de `ClaseTipo` se pisa con `ClasePuedeUsarItem = True`.
    pub fn clase_puede_usar_item(&self, ui: i16, oi: i16) -> bool {
        if oi == 0 {
            return false;
        }
        self.clase_usa(self.users[ui as usize].clase, oi)
    }

    /// Lo mismo para una clase cualquiera.
    pub(crate) fn clase_usa(&self, clase: i32, oi: i16) -> bool {
        let Ok(d) = self.obj(oi) else {
            tracing::error!("Error en ClasePuedeUsarItem");
            return false;
        };
        // D-143: con `clases_prohibidas_v09` la lista leída como CoverAO V0.9.
        let prohibidas = if self.opts.clases_prohibidas_v09 {
            &d.clase_prohibida_v09
        } else {
            &d.clase_prohibida
        };
        !(d.clase_tipo == 0 && prohibidas[0] > 0 && prohibidas[..NUMCLASES as usize].iter().any(|&c| c as i32 == clase))
    }

    /// `QuitarNewbieObj` (InvUsuario.bas:100).
    pub fn quitar_newbie_obj(&mut self, ui: i16) -> VbResult<()> {
        for j in self.users[ui as usize].invent.slots_activos() {
            let oi = self.users[ui as usize].invent.object[(j - 1) as usize].obj_index;
            if oi > 0 {
                if self.obj(oi)?.newbie == 1 {
                    self.quitar_user_inv_item(ui, j, MAX_INVENTORY_OBJS)?;
                }
                // El `If ... Then _` de una línea sólo cubre QuitarUserInvItem.
                self.update_user_inv(false, ui, j)?;
            }
        }
        let map = self.users[ui as usize].pos.map;
        if vb6compat::strings::ucase(&self.map_info(map)?.restringir) == "NEWBIE" {
            // D-098: a su ciudad de hogar (la de su facción si el hogar no le sirve, D-089),
            // como V0.9 (V09/Modulo_UsUaRiOs.bas:587-597). El VB6: siempre a Nix
            // (`DeDonde = Nix`, InvUsuario.bas:117), que es de la Sagrada Orden.
            let d = if self.opts.newbie_a_su_ciudad {
                self.ciudad_hogar(ui)
            } else {
                let (map, x, y) = self.data.server_ini.nix;
                WorldPos { map, x, y }
            };
            self.warp_user_char(ui, d.map, d.x, d.y, true)?;
        }
        Ok(())
    }

    /// `LimpiarInventario` (InvUsuario.bas:126).
    pub fn limpiar_inventario(&mut self, ui: i16) {
        let inv = &mut self.users[ui as usize].invent;
        for o in inv.object.iter_mut() {
            o.obj_index = 0;
            o.amount = 0;
            o.equipped = 0;
        }
        inv.nro_items = 0;
        inv.armour_eqp_obj_index = 0;
        inv.armour_eqp_slot = 0;
        inv.weapon_eqp_obj_index = 0;
        inv.weapon_eqp_slot = 0;
        inv.casco_eqp_obj_index = 0;
        inv.casco_eqp_slot = 0;
        inv.escudo_eqp_obj_index = 0;
        inv.escudo_eqp_slot = 0;
        inv.anillo_eqp_obj_index = 0;
        inv.anillo_eqp_slot = 0;
        inv.municion_eqp_obj_index = 0;
        inv.municion_eqp_slot = 0;
        inv.barco_obj_index = 0;
        inv.barco_slot = 0;
        inv.montura_obj_index = 0;
        inv.montura_slot = 0;
    }

    /// `TirarOro` (InvUsuario.bas:164). `On Error GoTo Errhandler` vacío ⇒ los errores cortan
    /// la rutina en silencio.
    pub fn tirar_oro(&mut self, cantidad: i32, ui: i16) {
        let _ = self.tirar_oro_inner(cantidad, ui);
    }

    fn tirar_oro_inner(&mut self, mut cantidad: i32, ui: i16) -> VbResult<()> {
        if !(cantidad > 0 && cantidad <= self.users[ui as usize].stats.gld) {
            return Ok(());
        }
        if cantidad > 50000 {
            let p = self.users[ui as usize].pos;
            let mut cercanos = String::new();
            for j in (p.x - 10)..=(p.x + 10) {
                for k in (p.y - 10)..=(p.y + 10) {
                    if self.in_map_bounds(p.map, j, k) {
                        let t = self.tile(p.map, j, k)?.user_index;
                        if t > 0 {
                            cercanos.push_str(&self.users[t as usize].name);
                            cercanos.push(',');
                        }
                    }
                }
            }
            let name = self.users[ui as usize].name.clone();
            self.log_desarrollo(&format!("{name} tira oro. Cercanos: {cercanos}"));
        }
        let tenia_oro = self.users[ui as usize].stats.gld;
        let mut extra: i32 = 0;
        if cantidad > 500000 {
            extra = cantidad - 500000;
            cantidad = 500000;
        }
        let mut loops: i16 = 0;
        while cantidad > 0 {
            let mut mi_obj = Obj::default();
            if cantidad > MAX_INVENTORY_OBJS as i32
                && self.users[ui as usize].stats.gld > MAX_INVENTORY_OBJS as i32
            {
                mi_obj.amount = MAX_INVENTORY_OBJS;
                cantidad -= mi_obj.amount as i32;
            } else {
                mi_obj.amount = long_to_int(cantidad)?;
                cantidad -= mi_obj.amount as i32;
            }
            mi_obj.obj_index = I_ORO;
            if self.es_gm(ui) {
                let name = self.users[ui as usize].name.clone();
                let on = self.obj(mi_obj.obj_index)?.name.clone();
                tracing::info!(target: "gm", "{name}: Tiro cantidad:{} Objeto:{on}", mi_obj.amount);
            }
            let (pos, pirata) = {
                let u = &self.users[ui as usize];
                (
                    u.pos,
                    u.clase == class::MERCENARIO as i32 && u.invent.barco_obj_index == 476,
                )
            };
            let aux = self.tirar_item_al_piso(pos, mi_obj, !pirata);
            if aux.x != 0 && aux.y != 0 {
                self.users[ui as usize].stats.gld -= mi_obj.amount as i32;
            }
            loops += 1;
            if loops > 100 {
                tracing::error!("Error en tiraroro");
                return Ok(());
            }
        }
        if tenia_oro == self.users[ui as usize].stats.gld {
            extra = 0;
        }
        if extra > 0 {
            self.users[ui as usize].stats.gld -= extra;
        }
        Ok(())
    }

    /// `QuitarUserInvItem` (InvUsuario.bas:256).
    pub fn quitar_user_inv_item(&mut self, ui: i16, slot: u8, cantidad: i16) -> VbResult<()> {
        if !self.users[ui as usize].invent.valido(slot as i32) {
            return Ok(());
        }
        let o = *self.users[ui as usize].invent.slot(slot as i32)?;
        if o.amount <= cantidad {
            if o.equipped == 1 {
                self.desequipar(ui, slot)?;
            } else if self.users[ui as usize].flags.montando == 1
                && slot == self.users[ui as usize].invent.montura_slot
            {
                self.do_equita(ui, o.obj_index, slot as i16)?;
            }
        }
        let u = &mut self.users[ui as usize];
        let o = u.invent.slot_mut(slot as i32)?;
        o.amount = o.amount.checked_sub(cantidad).ok_or(VbError::Overflow)?;
        if o.amount <= 0 {
            o.obj_index = 0;
            o.amount = 0;
            u.invent.nro_items -= 1;
        }
        Ok(())
    }

    /// `DropObj` (InvUsuario.bas:311).
    pub fn drop_obj(
        &mut self,
        ui: i16,
        slot: u8,
        mut num: i16,
        map: i16,
        x: i16,
        y: i16,
    ) -> VbResult<()> {
        if num <= 0 {
            return Ok(());
        }
        let so = *self.users[ui as usize].invent.slot(slot as i32)?;
        if num > so.amount {
            num = so.amount;
        }
        let umap = self.users[ui as usize].pos.map;
        let tile_obj = self.tile(umap, x, y)?.obj_info;
        if tile_obj.obj_index == 0 || tile_obj.obj_index == so.obj_index {
            let mut obj = Obj {
                obj_index: so.obj_index,
                amount: 0,
            };
            if num as i32 + tile_obj.amount as i32 > MAX_INVENTORY_OBJS as i32 {
                num = MAX_INVENTORY_OBJS - tile_obj.amount;
            }
            obj.amount = num;
            self.make_obj(obj, map, x, y)?;
            self.quitar_user_inv_item(ui, slot, num)?;
            self.update_user_inv(false, ui, slot)?;
            let d = self.obj(obj.obj_index)?.clone();
            if d.obj_type == ot::OT_BARCOS {
                self.write_console_msg(1, ui, "", font::TALK);
            }
            let name = self.users[ui as usize].name.clone();
            if self.users[ui as usize].flags.privilegios & ao_data::consts::player_type::USER == 0 {
                tracing::info!(target: "gm", "{name}: Tiro cantidad:{num} Objeto:{}", d.name);
            }
            if d.log == 1 || (obj.amount > 5000 && d.no_log != 1) {
                self.log_desarrollo(&format!(
                    "{name} tiró al piso {} {} Mapa: {map} X: {x} Y: {y}",
                    obj.amount, d.name
                ));
            }
        } else {
            self.write_console_msg(1, ui, "No hay espacio en el piso.", font::INFO);
        }
        Ok(())
    }

    /// `EraseObj` (InvUsuario.bas:357).
    pub fn erase_obj(&mut self, num: i16, map: i16, x: i16, y: i16) -> VbResult<()> {
        let t = self.tile_mut(map, x, y)?;
        t.obj_info.amount = t
            .obj_info
            .amount
            .checked_sub(num)
            .ok_or(VbError::Overflow)?;
        if t.obj_info.amount <= 0 {
            t.obj_info.obj_index = 0;
            t.obj_info.amount = 0;
            self.send_to_area_by_pos(
                map,
                x,
                y,
                &ServerPacket::ObjectDelete {
                    x: to_u8(x as i32),
                    y: to_u8(y as i32),
                },
            );
        }
        Ok(())
    }

    /// `PrepareMessageObjectCreate` (Protocol.bas:16388).
    pub fn object_create_packet(
        &self,
        grh: i16,
        x: i16,
        y: i16,
        oi: i16,
    ) -> VbResult<ServerPacket> {
        Ok(ServerPacket::ObjectCreate {
            x: to_u8(x as i32),
            y: to_u8(y as i32),
            grh_index: grh,
            name: self.obj(oi)?.name.clone(),
        })
    }

    /// `MakeObj` (InvUsuario.bas:370).
    pub fn make_obj(&mut self, obj: Obj, map: i16, x: i16, y: i16) -> VbResult<()> {
        if obj.obj_index > 0 && obj.obj_index <= self.data.objs.num() {
            let cur = self.tile(map, x, y)?.obj_info;
            if cur.obj_index == obj.obj_index {
                let t = self.tile_mut(map, x, y)?;
                t.obj_info.amount = t
                    .obj_info
                    .amount
                    .checked_add(obj.amount)
                    .ok_or(VbError::Overflow)?;
            } else {
                self.tile_mut(map, x, y)?.obj_info = obj;
                let grh = self.obj(obj.obj_index)?.grh_index;
                let p = self.object_create_packet(grh, x, y, obj.obj_index)?;
                self.send_to_area_by_pos(map, x, y, &p);
            }
        }
        Ok(())
    }

    /// `MeterItemEnInventario` (InvUsuario.bas:385). Errores ⇒ `False`.
    pub fn meter_item_en_inventario(&mut self, ui: i16, mi_obj: Obj) -> bool {
        self.meter_item_inner(ui, mi_obj).unwrap_or(false)
    }

    fn meter_item_inner(&mut self, ui: i16, mi_obj: Obj) -> VbResult<bool> {
        // D-439: sólo en las casillas del inventario (25 o 36), nunca en las ranuras de equipo.
        let max = self.users[ui as usize].invent.max_slots as usize;
        let mut slot: usize = 1;
        loop {
            let o = self.users[ui as usize].invent.object[slot - 1];
            if o.obj_index == mi_obj.obj_index
                && o.amount as i32 + mi_obj.amount as i32 <= MAX_INVENTORY_OBJS as i32
            {
                break;
            }
            slot += 1;
            if slot > max {
                break;
            }
        }
        if slot > max {
            slot = 1;
            while self.users[ui as usize].invent.object[slot - 1].obj_index != 0 {
                slot += 1;
                if slot > max {
                    self.write_console_msg(1, ui, "No podes cargar mas objetos.", font::FIGHT);
                    return Ok(false);
                }
            }
            self.users[ui as usize].invent.nro_items += 1;
        }
        {
            let o = &mut self.users[ui as usize].invent.object[slot - 1];
            if o.amount as i32 + mi_obj.amount as i32 <= MAX_INVENTORY_OBJS as i32 {
                o.obj_index = mi_obj.obj_index;
                o.amount += mi_obj.amount;
            } else {
                o.amount = MAX_INVENTORY_OBJS;
            }
        }
        self.update_user_inv(false, ui, slot as u8)?;
        Ok(true)
    }

    /// D-619: una línea dorada y en negrita (`texto~r~g~b~negrita~itálica`, que también entiende el `.exe` viejo).
    pub(crate) fn aviso_dorado(&mut self, canal: u8, ui: i16, texto: &str) {
        self.write_console_msg(canal, ui, &format!("{texto}~255~215~0~1~0"), font::INFO);
    }

    /// `GetObj` (InvUsuario.bas:438).
    pub fn get_obj(&mut self, ui: i16) -> VbResult<()> {
        let pos = self.users[ui as usize].pos;
        let t = self.tile(pos.map, pos.x, pos.y)?.obj_info;
        if t.obj_index > 0 {
            if self.obj(t.obj_index)?.agarrable != 1 {
                let mi_obj = t;
                if mi_obj.obj_index == 12 {
                    let u = &mut self.users[ui as usize];
                    u.stats.gld = u
                        .stats
                        .gld
                        .checked_add(mi_obj.amount as i32)
                        .ok_or(VbError::Overflow)?;
                    self.erase_obj(t.amount, pos.map, pos.x, pos.y)?;
                    let gld = self.users[ui as usize].stats.gld;
                    self.write(ui, &ServerPacket::UpdateGold { gld });
                    if self.opts.aviso_oro {
                        let cuanto = crate::mercado_web::miles(mi_obj.amount as i64);
                        self.aviso_dorado(1, ui, &format!("¡Agarraste {cuanto} monedas de oro!"));
                    }
                    return Ok(());
                }
                if self.meter_item_en_inventario(ui, mi_obj) {
                    let amount = self.tile(pos.map, pos.x, pos.y)?.obj_info.amount;
                    self.erase_obj(amount, pos.map, pos.x, pos.y)?;
                    let d = self.obj(mi_obj.obj_index)?.clone();
                    let name = self.users[ui as usize].name.clone();
                    if self.users[ui as usize].flags.privilegios
                        & ao_data::consts::player_type::USER
                        == 0
                    {
                        tracing::info!(target: "gm", "{name}: Agarro:{} Objeto:{}", mi_obj.amount, d.name);
                    }
                    if d.log == 1 || (mi_obj.amount > MAX_INVENTORY_OBJS - 1000 && d.no_log != 1) {
                        self.log_desarrollo(&format!(
                            "{name} juntó del piso {} {} Mapa: {} X: {} Y: {}",
                            mi_obj.amount, d.name, pos.map, pos.x, pos.y
                        ));
                    }
                }
            }
        } else {
            self.write_console_msg(1, ui, "No hay nada aquí.", font::INFO);
        }
        Ok(())
    }

    /// `Desequipar` (InvUsuario.bas:491). Sin `On Error`.
    pub fn desequipar(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        if !self.users[ui as usize].invent.valido(slot as i32) {
            return Ok(());
        }
        let oi = self.users[ui as usize].invent.object[(slot - 1) as usize].obj_index;
        if oi == 0 {
            return Ok(());
        }
        let d = self.obj(oi)?.clone();
        let s = (slot - 1) as usize;
        match d.obj_type {
            ot::OT_WEAPON => {
                let u = &mut self.users[ui as usize];
                u.invent.object[s].equipped = 0;
                u.invent.weapon_eqp_obj_index = 0;
                u.invent.weapon_eqp_slot = 0;
                u.ch.weapon_anim = NINGUN_ARMA;
                self.refresh_user_char(ui);
            }
            ot::OT_NUDILLOS => {
                let u = &mut self.users[ui as usize];
                u.invent.nudi_eqp_index = 0;
                u.invent.nudi_eqp_slot = 0;
                u.invent.object[s].equipped = 0;
                u.ch.weapon_anim = NINGUN_ARMA;
                self.refresh_user_char(ui);
            }
            ot::OT_FLECHAS => {
                let u = &mut self.users[ui as usize];
                u.invent.object[s].equipped = 0;
                u.invent.municion_eqp_obj_index = 0;
                u.invent.municion_eqp_slot = 0;
            }
            ot::OT_ANILLO => {
                let u = &mut self.users[ui as usize];
                u.invent.object[s].equipped = 0;
                u.invent.anillo_eqp_obj_index = 0;
                u.invent.anillo_eqp_slot = 0;
                self.aplicar_efecto_magico(ui, oi, false)?; // D-251
            }
            ot::OT_INSTRUMENTOS if self.users[ui as usize].invent.anillo_eqp_slot == slot => {
                // D-342: laúd o flauta equipados en el lugar del anillo.
                let u = &mut self.users[ui as usize];
                u.invent.object[s].equipped = 0;
                u.invent.anillo_eqp_obj_index = 0;
                u.invent.anillo_eqp_slot = 0;
            }
            ot::OT_ARMADURA => {
                self.users[ui as usize].invent.object[s].equipped = 0;
                match d.sub_tipo {
                    0 => {
                        let u = &mut self.users[ui as usize];
                        u.invent.armour_eqp_obj_index = 0;
                        u.invent.armour_eqp_slot = 0;
                        self.dar_cuerpo_desnudo(ui);
                        if self.users[ui as usize].flags.montando != 1 {
                            self.refresh_user_char(ui);
                        } else {
                            self.ropa_montado(ui);
                        }
                    }
                    1 => {
                        let u = &mut self.users[ui as usize];
                        u.invent.object[s].equipped = 0;
                        u.invent.casco_eqp_obj_index = 0;
                        u.invent.casco_eqp_slot = 0;
                        u.ch.casco_anim = NINGUN_CASCO;
                        self.refresh_user_char(ui);
                    }
                    2 => {
                        let u = &mut self.users[ui as usize];
                        u.invent.object[s].equipped = 0;
                        u.invent.escudo_eqp_obj_index = 0;
                        u.invent.escudo_eqp_slot = 0;
                        u.ch.shield_anim = NINGUN_ESCUDO;
                        self.refresh_user_char(ui);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        self.write_update_user_stats(ui)?;
        self.update_user_inv(false, ui, slot)?;
        Ok(())
    }

    /// D-642: el que se cambia la ropa montado sigue montado (el VB6 le dejaba el cuerpo de la ropa, y al próximo aviso se lo
    /// veía a pie), y los demás ven la ropa nueva arriba de la montura.
    fn ropa_montado(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if u.flags.muerto == 0 && u.invent.montura_obj_index > 0 {
            if let Ok(cuerpo) = self.obj(u.invent.montura_obj_index).map(|o| o.ropaje) {
                self.users[ui as usize].ch.body = cuerpo;
            }
        }
        self.jinete_revisar(ui);
    }

    /// `DarCuerpoDesnudo` (General.bas:34).
    pub fn dar_cuerpo_desnudo(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        u.ch.body = cuerpo_desnudo(u.genero, u.raza);
        u.flags.desnudo = 1;
    }

    /// `CheckRazaUsaRopa` (InvUsuario.bas:871). Error ⇒ False.
    pub fn check_raza_usa_ropa(&self, ui: i16, item: i16) -> bool {
        let Ok(d) = self.obj(item) else {
            tracing::error!("Error CheckRazaUsaRopa ItemIndex:{item}");
            return false;
        };
        let r = self.users[ui as usize].raza;
        let grandes = [race::HUMANO, race::ELFO, race::ORCO, race::DROW]
            .iter()
            .any(|&x| x as i32 == r);
        if d.raza_tipo > 0 {
            if grandes {
                // El VB6 pregunta por el Orco después de las razas altas, que ya lo incluyen: nadie podía usar lo de `RazaTipo=3`.
                // Hasta D-658 (los huargos) ningún objeto lo tenía. El Orco también usa lo de las altas.
                d.raza_tipo == 1 || (d.raza_tipo == 3 && r == race::ORCO as i32)
            } else {
                d.raza_tipo == 2
            }
        } else if grandes {
            d.raza_enana == 0
        } else {
            d.raza_enana == 1
        }
    }

    /// `EquiparInvItem` (InvUsuario.bas:599). `On Error GoTo Errhandler` ⇒ log.
    pub fn equipar_inv_item(&mut self, ui: i16, slot: u8) {
        if let Err(e) = self.equipar_inv_item_inner(ui, slot) {
            tracing::error!(
                "EquiparInvItem Slot:{slot} - Error: {} - Error Description : {e}",
                e.number()
            );
        }
    }

    fn equipar_inv_item_inner(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        // D-145: transformado no se cambia el equipo.
        if self.bloquea_por_metamorfosis(ui) || self.battle_equipo_de_mas(ui, slot) {
            return Ok(());
        }
        let oi = self.users[ui as usize].invent.slot(slot as i32)?.obj_index;
        let obj = self.obj(oi)?.clone();
        let s = (slot - 1) as usize;
        if obj.min_elv != 0 && obj.min_elv > self.users[ui as usize].stats.elv {
            self.write_console_msg(
                1,
                ui,
                &format!(
                    "Debes ser nivel {} para poder utilizar este objeto.",
                    obj.min_elv
                ),
                font::INFO,
            );
            return Ok(());
        }
        if obj.newbie == 1 && !self.es_newbie(ui) {
            self.write_console_msg(
                1,
                ui,
                "Solo los newbies pueden usar este objeto.",
                font::INFO,
            );
            return Ok(());
        }
        match obj.obj_type {
            ot::OT_FLECHAS => {
                if self.clase_puede_usar_item(ui, oi) && self.faccion_puede_usar_item(ui, oi)? {
                    if self.users[ui as usize].invent.object[s].equipped != 0 {
                        self.desequipar(ui, slot)?;
                        return Ok(());
                    }
                    if self.users[ui as usize].invent.municion_eqp_obj_index > 0 {
                        let ms = self.users[ui as usize].invent.municion_eqp_slot;
                        self.desequipar(ui, ms)?;
                    }
                    let u = &mut self.users[ui as usize];
                    u.invent.object[s].equipped = 1;
                    u.invent.municion_eqp_obj_index = u.invent.object[s].obj_index;
                    u.invent.municion_eqp_slot = slot;
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "Tu clase no puede usar este objeto.",
                        font::INFO,
                    );
                }
            }
            ot::OT_ARMADURA => {
                let sub = obj.sub_tipo;
                if sub == 0 {
                    if self.users[ui as usize].flags.navegando == 1 {
                        return Ok(());
                    }
                    if self.clase_puede_usar_item(ui, oi)
                        && self.sexo_puede_usar_item(ui, oi)
                        && self.check_raza_usa_ropa(ui, oi)
                        && self.faccion_puede_usar_item(ui, oi)?
                    {
                        if self.users[ui as usize].invent.object[s].equipped != 0 {
                            self.desequipar(ui, slot)?;
                            self.dar_cuerpo_desnudo(ui);
                            if self.users[ui as usize].flags.montando != 1 {
                                self.refresh_user_char(ui);
                            } else {
                                self.ropa_montado(ui);
                            }
                            return Ok(());
                        }
                        if self.users[ui as usize].invent.armour_eqp_obj_index > 0 {
                            let a = self.users[ui as usize].invent.armour_eqp_slot;
                            self.desequipar(ui, a)?;
                        }
                        {
                            let u = &mut self.users[ui as usize];
                            u.invent.object[s].equipped = 1;
                            u.invent.armour_eqp_obj_index = u.invent.object[s].obj_index;
                            u.invent.armour_eqp_slot = slot;
                            u.ch.body = obj.ropaje;
                        }
                        if self.users[ui as usize].flags.montando != 1 {
                            self.refresh_user_char(ui);
                        } else {
                            self.ropa_montado(ui);
                        }
                        self.users[ui as usize].flags.desnudo = 0;
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Tu clase,genero o raza no puede usar este objeto.",
                            font::INFO,
                        );
                    }
                } else if sub == 1 {
                    if self.users[ui as usize].flags.navegando == 1 {
                        return Ok(());
                    }
                    if self.clase_puede_usar_item(ui, oi) {
                        if self.users[ui as usize].invent.object[s].equipped != 0 {
                            self.desequipar(ui, slot)?;
                            self.users[ui as usize].ch.casco_anim = NINGUN_CASCO;
                            self.refresh_user_char(ui);
                            return Ok(());
                        }
                        if self.users[ui as usize].invent.casco_eqp_obj_index > 0 {
                            let c = self.users[ui as usize].invent.casco_eqp_slot;
                            self.desequipar(ui, c)?;
                        }
                        {
                            let u = &mut self.users[ui as usize];
                            u.invent.object[s].equipped = 1;
                            u.invent.casco_eqp_obj_index = u.invent.object[s].obj_index;
                            u.invent.casco_eqp_slot = slot;
                            u.ch.casco_anim = obj.casco_anim;
                        }
                        self.refresh_user_char(ui);
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Tu clase no puede usar este objeto.",
                            font::INFO,
                        );
                    }
                } else if sub == 2 {
                    if self.users[ui as usize].flags.navegando == 1 {
                        return Ok(());
                    }
                    if self.clase_puede_usar_item(ui, oi) && self.faccion_puede_usar_item(ui, oi)? {
                        if self.users[ui as usize].invent.object[s].equipped != 0 {
                            self.desequipar(ui, slot)?;
                            self.users[ui as usize].ch.shield_anim = NINGUN_ESCUDO;
                            self.refresh_user_char(ui);
                            return Ok(());
                        }
                        // D-464: con un arma de dos manos, sólo un escudo para dos manos
                        // (V0.9 InvUsuario.bas:1240).
                        let arma = self.users[ui as usize].invent.weapon_eqp_obj_index;
                        if self.opts.armas_dos_manos
                            && obj.dos_manos == 0
                            && arma > 0
                            && self.obj(arma)?.dos_manos == 1
                        {
                            self.write_console_msg(
                                1,
                                ui,
                                "Tu arma es de dos manos: sólo puedes usarla con un escudo para dos manos.",
                                font::INFO,
                            );
                            return Ok(());
                        }
                        if self.users[ui as usize].invent.escudo_eqp_obj_index > 0 {
                            let e = self.users[ui as usize].invent.escudo_eqp_slot;
                            self.desequipar(ui, e)?;
                        }
                        {
                            let u = &mut self.users[ui as usize];
                            u.invent.object[s].equipped = 1;
                            u.invent.escudo_eqp_obj_index = u.invent.object[s].obj_index;
                            u.invent.escudo_eqp_slot = slot;
                            u.ch.shield_anim = obj.shield_anim;
                        }
                        self.refresh_user_char(ui);
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Tu clase no puede usar este objeto.",
                            font::INFO,
                        );
                    }
                }
            }
            ot::OT_WEAPON => {
                if self.clase_puede_usar_item(ui, oi) && self.faccion_puede_usar_item(ui, oi)? {
                    if self.users[ui as usize].invent.object[s].equipped != 0 {
                        self.desequipar(ui, slot)?;
                        return Ok(());
                    }
                    if self.users[ui as usize].invent.weapon_eqp_obj_index > 0 {
                        let w = self.users[ui as usize].invent.weapon_eqp_slot;
                        self.desequipar(ui, w)?;
                    }
                    if self.users[ui as usize].invent.nudi_eqp_index > 0 {
                        let n = self.users[ui as usize].invent.nudi_eqp_slot;
                        self.desequipar(ui, n)?;
                    }
                    if obj.dos_manos == 1 {
                        self.guardar_escudo_de_una_mano(ui)?;
                    }
                    let pos = {
                        let u = &mut self.users[ui as usize];
                        u.invent.object[s].equipped = 1;
                        u.invent.weapon_eqp_obj_index = u.invent.object[s].obj_index;
                        u.invent.weapon_eqp_slot = slot;
                        u.pos
                    };
                    self.play_wave_pc_area(ui, snd::SACARARMA, pos.x, pos.y);
                    if self.users[ui as usize].invent.weapon_eqp_obj_index == 1147 {
                        self.play_wave_pc_area(ui, snd::DM20, pos.x, pos.y);
                    }
                    self.users[ui as usize].ch.weapon_anim = obj.weapon_anim;
                    self.refresh_user_char(ui);
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "Tu clase no puede usar este objeto.",
                        font::INFO,
                    );
                }
            }
            ot::OT_ANILLO => {
                if self.clase_puede_usar_item(ui, oi) && self.faccion_puede_usar_item(ui, oi)? {
                    if self.users[ui as usize].invent.object[s].equipped != 0 {
                        self.desequipar(ui, slot)?;
                        return Ok(());
                    }
                    if self.users[ui as usize].invent.anillo_eqp_obj_index > 0 {
                        let a = self.users[ui as usize].invent.anillo_eqp_slot;
                        self.desequipar(ui, a)?;
                    }
                    let u = &mut self.users[ui as usize];
                    u.invent.object[s].equipped = 1;
                    u.invent.anillo_eqp_obj_index = oi;
                    u.invent.anillo_eqp_slot = slot;
                    self.aplicar_efecto_magico(ui, oi, true)?; // D-251
                }
            }
            ot::OT_RUNA if self.opts.runa_muerto => {
                // D-071: la misma runa que con `UseItem`. Toma el intervalo de usar para que el
                // doble clic (EquipItem + UseItem) no la active dos veces.
                if self.intervalo_permite_usar(ui, true) {
                    self.usar_runa(ui)?;
                }
                return Ok(());
            }
            ot::OT_RUNA => {
                let map = self.users[ui as usize].pos.map;
                if self.map_info(map)?.pk {
                    self.write_console_msg(
                        1,
                        ui,
                        "Para poder utilizar este objeto debes estar en Zona Segura...!",
                        font::INFO,
                    );
                    return Ok(());
                }
                // Select Case (0): Case 0 ⇒ Nix (34, 40, 87).
                self.warp_user_char(ui, 34, 40, 87, true)?;
                // `If muerto = 1` con `muerto As String` vacío ⇒ error 13 (Type mismatch).
                return Err(VbError::TypeMismatch);
            }
            ot::OT_NUDILLOS => {
                if self.clase_puede_usar_item(ui, oi) {
                    if self.users[ui as usize].invent.object[s].equipped != 0 {
                        self.desequipar(ui, slot)?;
                        self.users[ui as usize].ch.weapon_anim = NINGUN_ARMA;
                        self.refresh_user_char(ui);
                        return Ok(());
                    }
                    if self.users[ui as usize].invent.weapon_eqp_obj_index > 0 {
                        let w = self.users[ui as usize].invent.weapon_eqp_slot;
                        self.desequipar(ui, w)?;
                    }
                    if self.users[ui as usize].invent.nudi_eqp_index > 0 {
                        let n = self.users[ui as usize].invent.nudi_eqp_slot;
                        self.desequipar(ui, n)?;
                    }
                    {
                        let u = &mut self.users[ui as usize];
                        u.invent.object[s].equipped = 1;
                        u.invent.nudi_eqp_index = u.invent.object[s].obj_index;
                        u.invent.nudi_eqp_slot = slot;
                        u.ch.weapon_anim = obj.weapon_anim;
                    }
                    self.refresh_user_char(ui);
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "Tu clase no puede usar este objeto.",
                        font::INFO,
                    );
                }
            }
            // D-342: el laúd y la flauta de V0.9 se equipan en el lugar del anillo, como el
            // laúd y la flauta mágicos del VB6 (objetos anillo 696 y 208); así dan su bonus.
            ot::OT_INSTRUMENTOS
                if self.es_instrumento_magico(oi)
                    && self.clase_puede_usar_item(ui, oi)
                    && self.faccion_puede_usar_item(ui, oi)? =>
            {
                if self.users[ui as usize].invent.object[s].equipped != 0 {
                    self.desequipar(ui, slot)?;
                    return Ok(());
                }
                if self.users[ui as usize].invent.anillo_eqp_obj_index > 0 {
                    let a = self.users[ui as usize].invent.anillo_eqp_slot;
                    self.desequipar(ui, a)?;
                }
                let u = &mut self.users[ui as usize];
                u.invent.object[s].equipped = 1;
                u.invent.anillo_eqp_obj_index = oi;
                u.invent.anillo_eqp_slot = slot;
            }
            _ => {}
        }
        self.update_user_inv(false, ui, slot)?;
        Ok(())
    }

    /// D-342: con `instrumentos_v09`, el "Laúd" 469 y la "Flauta" 540 se equipan como anillo.
    pub fn es_instrumento_magico(&self, oi: i16) -> bool {
        self.opts.instrumentos_v09 && (oi == LAUD_V09 || oi == FLAUTA_V09)
    }

    /// Ciudad de hogar del usuario (`UserList.Hogar`, `eCiudad`). En el VB6 `eCiudad` sólo tiene
    /// `cNix = 1` (Declares.bas:116), el cliente siempre manda `homeland = 1` y el único uso es
    /// `Select Case .Hogar: Case cNix: .Pos = Nix` (TCP.bas:961): siempre Nix (`[NIX]` de
    /// Ciudades.dat). Con `[compat] hogar_sacerdote` (D-074) `Hogar` es el número de sección de
    /// Ciudades.Dat (1 = `[NIX]`) que eligió con `/HOGAR`; un valor fuera de rango es Nix.
    pub fn ciudad_hogar(&self, ui: i16) -> WorldPos {
        if self.opts.hogar_sacerdote {
            // D-089: con `hogar_por_faccion`, si el hogar es de una ciudad enemiga (o no existe)
            // se usa la ciudad por defecto de la facción.
            if let Some(h) = self.hogar_valido(ui) {
                if let Some(c) = self.data.ciudades.get(h - 1) {
                    return WorldPos {
                        map: c.map,
                        x: c.x,
                        y: c.y,
                    };
                }
            }
        }
        let (map, x, y) = self.data.server_ini.nix;
        WorldPos { map, x, y }
    }

    /// Sacerdote (`NPCtype = Revividor`) activo de la ciudad de `ciudad`, el más cercano al punto
    /// de la ciudad. Primero los del mapa del punto; si no hay, los de los otros mapas de la
    /// misma ciudad según la tabla de facciones (p. ej. Lindos 62 tiene el sacerdote en 63).
    pub fn sacerdote_de(&self, ciudad: WorldPos) -> Option<WorldPos> {
        self.npcs
            .iter()
            .skip(1)
            .filter(|n| {
                n.flags.npc_active
                    && n.npc_type == npc_type::REVIVIDOR as i32
                    && self.mapa_de_la_ciudad(ciudad, n.pos.map)
            })
            .map(|n| n.pos)
            .min_by_key(|p| (p.map != ciudad.map, distancia(*p, ciudad)))
    }

    /// Runa con `[compat] runa_muerto` (D-071). Como en el AO clásico, es la forma de volver a
    /// la ciudad estando muerto:
    /// - vivo, igual que el VB6: sólo desde zona segura (con ciudades por facción, D-075, también
    ///   las ciudades donde está protegido); lleva al punto de su ciudad de hogar (el VB6 siempre
    ///   a Nix 34, 40, 87; con `hogar_sacerdote`, D-074, la elegida con `/HOGAR`);
    /// - muerto: desde cualquier mapa, y lleva al lado del sacerdote de su ciudad de hogar (la
    ///   posición legal libre más cercana) para que lo resucite (pedido del dueño del juego);
    /// - nunca navegando (el VB6 dejaba al usuario "navegando" en tierra) ni preso (el VB6
    ///   dejaba salir de la cárcel, que es zona segura).
    ///
    /// No se gasta, como en el VB6.
    pub fn usar_runa(&mut self, ui: i16) -> VbResult<()> {
        let (muerto, navegando, pena) = {
            let u = &self.users[ui as usize];
            (u.flags.muerto == 1, u.flags.navegando == 1, u.counters.pena)
        };
        if pena > 0 {
            self.write_console_msg(1, ui, "No puedes usar la runa estando preso.", font::INFO);
            return Ok(());
        }
        if navegando {
            self.write_console_msg(
                1,
                ui,
                "No puedes usar la runa mientras navegas.",
                font::INFO,
            );
            return Ok(());
        }
        if !muerto {
            // D-075: también en las ciudades donde está protegido y en baldosas de zona segura.
            if !self.en_zona_segura_runa(ui)? {
                let msg = self.mensaje_runa_sin_zona_segura(ui);
                self.write_console_msg(1, ui, &msg, font::INFO);
                return Ok(());
            }
            // D-425: no se puede escapar de una pelea con la runa.
            let espera = if self.opts.runa_cualquier_ciudad { self.espera_combate_runa(ui) } else { 0 };
            if espera > 0 {
                let seg = espera.div_ceil(1000);
                self.write_console_msg(
                    1,
                    ui,
                    &format!("No puedes usar la runa en combate. Espera {seg} segundo{}.", if seg == 1 { "" } else { "s" }),
                    font::INFO,
                );
                return Ok(());
            }
            // VB6: siempre Nix (34, 40, 87); ahora el punto de su ciudad de hogar (D-074), o el
            // medio de la ciudad con `runa_centro_ciudad` (D-380).
            let mut d = self.ciudad_hogar(ui);
            if self.opts.runa_centro_ciudad {
                d = self.centro_de_ciudad(d)?;
            }
            self.warp_user_char(ui, d.map, d.x, d.y, true)?;
            return Ok(());
        }
        self.llevar_al_sacerdote(ui)?;
        self.write_console_msg(
            1,
            ui,
            "La runa te llevó junto al sacerdote de tu ciudad.",
            font::INFO,
        );
        Ok(())
    }

    /// Lleva al usuario al lado del sacerdote de su ciudad de hogar (la posición legal libre
    /// más cercana); si la ciudad no tiene sacerdote, al punto de la ciudad. Lo usa la runa
    /// muerto (D-071).
    pub fn llevar_al_sacerdote(&mut self, ui: i16) -> VbResult<()> {
        let ciudad = self.ciudad_hogar(ui);
        let mut destino = ciudad;
        if let Some(sac) = self.sacerdote_de(ciudad) {
            let mut n = sac;
            self.closest_legal_pos(sac, &mut n, false, true)?;
            if n.x != 0 {
                destino = n;
            }
        }
        self.warp_user_char(ui, destino.map, destino.x, destino.y, true)
    }

    /// `SendData(ToPCArea, ui, PrepareMessagePlayWave(wave, x, y))`.
    pub fn play_wave_pc_area(&mut self, ui: i16, wave: u8, x: i16, y: i16) {
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::PlayWave {
                wave,
                x: to_u8(x as i32),
                y: to_u8(y as i32),
            },
        );
    }

    /// `SonidosMapas.ReproducirSonido(Destino, index, SoundIndex)`.
    pub fn reproducir_sonido(&mut self, dest: SendTarget, ui: i16, sound: u8) {
        let p = self.users[ui as usize].pos;
        self.send_data(
            dest,
            ui,
            &ServerPacket::PlayWave {
                wave: sound,
                x: to_u8(p.x as i32),
                y: to_u8(p.y as i32),
            },
        );
    }

    /// `UseInvItem` (InvUsuario.bas:904). Sin `On Error`.
    pub fn use_inv_item(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let so = *self.users[ui as usize].invent.slot(slot as i32)?;
        if so.amount == 0 {
            return Ok(());
        }
        let obj = self.obj(so.obj_index)?.clone();
        let s = (slot - 1) as usize;
        if obj.min_elv != 0 && obj.min_elv > self.users[ui as usize].stats.elv {
            self.write_console_msg(
                1,
                ui,
                &format!(
                    "Debes ser nivel {} para poder utilizar este objeto.",
                    obj.min_elv
                ),
                font::INFO,
            );
            return Ok(());
        }
        if obj.newbie == 1 && !self.es_newbie(ui) {
            self.write_console_msg(
                1,
                ui,
                "Solo los newbies pueden usar estos objetos.",
                font::INFO,
            );
            return Ok(());
        }
        if self.pasado_de_nivel(ui, obj.nivel_maximo, &obj.name) {
            return Ok(());
        }
        let usar_antes = self.users[ui as usize].counters.timer_usar;
        // D-523: las boleadoras se tiran sin equiparlas.
        if obj.inmoviliza_ms > 0 && self.opts.pelea_niveles_bajos {
            if self.users[ui as usize].flags.muerto == 1 {
                self.write_console_msg(1, ui, MUERTO, font::INFO);
            } else if !self.users[ui as usize].flags.modo_combate {
                self.info(ui, "No estás en modo de combate, presiona la tecla \"C\" para pasar al modo combate.");
            } else if !self.clase_puede_usar_item(ui, so.obj_index) {
                self.info(ui, "Tu clase no puede usar este objeto.");
            } else if self.intervalo_permite_usar(ui, false) {
                self.usar_boleadoras(ui, slot);
            }
            return Ok(());
        }
        if obj.obj_type == ot::OT_WEAPON {
            // D-165: las arrojadizas usan los mismos intervalos y el modo combate que el arco.
            if obj.proyectil == 1 || (self.opts.arrojadizas && crate::arrojadizas::es_arrojadiza(&obj)) {
                if !self.users[ui as usize].flags.modo_combate {
                    self.write_console_msg(
                        1,
                        ui,
                        "No estás en modo de combate, presiona la tecla \"C\" para pasar al modo combate.",
                        font::INFO,
                    );
                    return Ok(());
                }
                if !self.intervalo_permite_usar(ui, false) {
                    return Ok(());
                }
            } else if !self.intervalo_permite_usar(ui, true) {
                return Ok(());
            }
        } else if !self.intervalo_permite_usar(ui, true) {
            return Ok(());
        }
        let oi = self.users[ui as usize].invent.object[s].obj_index;
        {
            let f = &mut self.users[ui as usize].flags;
            f.target_obj_inv_index = oi;
            f.target_obj_inv_slot = slot as i16;
        }
        const MUERTO: &str = "¡¡Estas muerto!! Solo podes usar items cuando estas vivo. ";
        let muerto = self.users[ui as usize].flags.muerto == 1;
        match obj.obj_type {
            ot::OT_USE_ONCE => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                {
                    let st = &mut self.users[ui as usize].stats;
                    st.min_ham = st
                        .min_ham
                        .checked_add(obj.min_ham)
                        .ok_or(VbError::Overflow)?;
                    if st.min_ham > st.max_ham {
                        st.min_ham = st.max_ham;
                    }
                    self.users[ui as usize].flags.hambre = 0;
                }
                self.write_update_hunger_and_thirst(ui)?;
                if oi == obj_critico::MANZANA
                    || oi == obj_critico::MANZANA2
                    || oi == obj_critico::MANZANA_NEWBIE
                {
                    self.reproducir_sonido(SendTarget::ToPCArea, ui, sound_index::MORFAR_MANZANA);
                } else {
                    self.reproducir_sonido(SendTarget::ToPCArea, ui, sound_index::SOUND_COMIDA);
                }
                self.quitar_user_inv_item(ui, slot, 1)?;
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_POTS_INVI => {
                if muerto {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡..Solo puedes usarla si te encuentras vivo..!",
                        font::GUILD,
                    );
                    return Ok(());
                }
                if self.users[ui as usize].flags.invisible == 1 {
                    self.write_console_msg(1, ui, "¡¡Ya estas Invisible!!", font::GUILD);
                    return Ok(());
                }
                if self.battle_a_la_vista(ui, ui) {
                    return Ok(());
                }
                // D-647: con las reglas del hechizo, y avisa a los que ya lo ven (el VB6 no: había que cambiar de mapa).
                if self.map_info(self.users[ui as usize].pos.map)?.invi_sin_efecto > 0 {
                    self.info(ui, "¡La invisibilidad no funciona aquí!");
                    return Ok(());
                }
                if self.users[ui as usize].counters.saliendo {
                    self.info(ui, "¡No puedes ponerte invisible mientras te encuentres saliendo!");
                    return Ok(());
                }
                let u = &mut self.users[ui as usize];
                u.counters.invisibilidad = 0;
                (u.flags.invisible, u.flags.invisible_arcana) = (1, false);
                let char_index = u.ch.char_index;
                self.send_data(SendTarget::ToPCArea, ui, &ServerPacket::SetInvisible { char_index, invisible: true });
                self.write_console_msg(1, ui, "Te hiciste invisible.", font::GUILD);
                self.quitar_user_inv_item(ui, slot, 1)?;
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_COFRES => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                self.abrir_cofre(ui, slot)?;
            }
            ot::OT_GUITA => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                {
                    let u = &mut self.users[ui as usize];
                    u.stats.gld = u
                        .stats
                        .gld
                        .checked_add(u.invent.object[s].amount as i32)
                        .ok_or(VbError::Overflow)?;
                    u.invent.object[s].amount = 0;
                    u.invent.object[s].obj_index = 0;
                    u.invent.nro_items -= 1;
                }
                self.update_user_inv(false, ui, slot)?;
                let gld = self.users[ui as usize].stats.gld;
                self.write(ui, &ServerPacket::UpdateGold { gld });
            }
            ot::OT_WEAPON => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                // D-540: el que descansa para seguir trabajando no se corta.
                if self.users[ui as usize].stats.min_sta <= 0 && !self.users[ui as usize].counters.trabajo_descansa {
                    let msg = if self.users[ui as usize].genero == gender::HOMBRE as i32 {
                        "Estas muy cansado"
                    } else {
                        "Estas muy cansada"
                    };
                    self.write_console_msg(1, ui, msg, font::INFO);
                    return Ok(());
                }
                if self.arrojadiza(oi) {
                    let eq = self.users[ui as usize].invent.object[s].equipped != 0;
                    self.usar_arrojadiza(ui, eq);
                    return Ok(());
                }
                if self.obj(oi)?.proyectil == 1 {
                    if self.users[ui as usize].invent.object[s].equipped == 0 {
                        self.write_console_msg(
                            1,
                            ui,
                            "Antes de usar la herramienta deberias equipartela.",
                            font::INFO,
                        );
                        return Ok(());
                    }
                    if !self.users[ui as usize].flags.modo_combate {
                        self.write_console_msg(
                            1,
                            ui,
                            "No estás en modo de combate, presiona la tecla \"C\" para pasar al modo combate.",
                            font::INFO,
                        );
                        return Ok(());
                    }
                    self.write(
                        ui,
                        &ServerPacket::WorkRequestTarget {
                            skill: skill::PROYECTILES,
                        },
                    );
                } else {
                    let (target_obj, cur_oi, eq, tmap, tx, ty) = {
                        let u = &self.users[ui as usize];
                        (
                            u.flags.target_obj,
                            u.invent.object[s].obj_index,
                            u.invent.object[s].equipped,
                            u.flags.target_obj_map,
                            u.flags.target_obj_x,
                            u.flags.target_obj_y,
                        )
                    };
                    if target_obj == herramienta::LENA && cur_oi == herramienta::DAGA {
                        if eq == 0 {
                            self.write_console_msg(
                                1,
                                ui,
                                "Antes de usar la herramienta deberias equipartela.",
                                font::INFO,
                            );
                            return Ok(());
                        }
                        self.tratar_de_hacer_fogata(tmap, tx, ty, ui)?;
                    }
                }
                // D-110: con la herramienta sin equipar el VB6 igual pide el objetivo y después
                // el clic no hace nada.
                if self.opts.avisos_trabajo
                    && self.es_herramienta_trabajo(oi)
                    && self.users[ui as usize].invent.object[s].equipped == 0
                {
                    self.write_console_msg(
                        1,
                        ui,
                        "Antes de usar la herramienta deberías equipártela.",
                        font::INFO,
                    );
                    return Ok(());
                }
                // D-161: la herramienta por su clave `Herramienta=` o por su número del VB6.
                use ao_data::objs::herramienta as herr;
                let equipada = self.users[ui as usize].invent.object[s].equipped != 0;
                match self.herramienta_de(oi) {
                    herr::CANA | herr::RED => {
                        self.write(
                            ui,
                            &ServerPacket::WorkRequestTarget {
                                skill: skill::PESCA,
                            },
                        );
                    }
                    h @ (herr::TIJERAS | herr::OLLA | herr::COSTURERO) => {
                        self.usar_herramienta_v09(ui, h, equipada);
                    }
                    herr::HACHA => {
                        self.write(
                            ui,
                            &ServerPacket::WorkRequestTarget {
                                skill: skill::TALAR,
                            },
                        );
                    }
                    herr::PIQUETE => {
                        self.write(
                            ui,
                            &ServerPacket::WorkRequestTarget {
                                skill: skill::MINERIA,
                            },
                        );
                    }
                    herr::MARTILLO => {
                        self.write(
                            ui,
                            &ServerPacket::WorkRequestTarget {
                                skill: skill::HERRERIA,
                            },
                        );
                    }
                    herr::SERRUCHO => {
                        if self.write_carpenter_objects(ui) == 0 && self.opts.recetas_validas {
                            self.write_console_msg(
                                1,
                                ui,
                                "Todavía no sabés fabricar nada: necesitás más skill de Carpintería.",
                                font::INFO,
                            );
                        }
                        self.enviar_materiales_boveda(ui);
                        self.write(ui, &ServerPacket::ShowCarpenterForm);
                    }
                    _ => {}
                }
            }
            ot::OT_POCIONES => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                if !self.intervalo_permite_golpe_usar(ui, false) {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡¡Debes esperar unos momentos para tomar otra poción!!",
                        font::INFO,
                    );
                    return Ok(());
                }
                // D-361: una poción cada `IntervaloPociones`; la adelantada se ignora. Tampoco
                // gasta el intervalo de usar (125 ms): si no, atrasaba a la que venía a tiempo.
                if !self.intervalo_permite_pocion(ui) {
                    self.users[ui as usize].counters.timer_usar = usar_antes;
                    return Ok(());
                }
                // D-072: la "Poción de Remover Parálisis" (obj 893) tiene `TipoPocion=5` en
                // Obj.dat, como la violeta; por su nombre es la del `Case 7`.
                let tipo = if self.opts.pocion_violeta_cura_veneno
                    && obj.tipo_pocion == 5
                    && obj.name.to_lowercase().contains("remover par")
                {
                    7
                } else {
                    obj.tipo_pocion
                };
                {
                    let f = &mut self.users[ui as usize].flags;
                    f.tomo_pocion = true;
                    f.tipo_pocion = tipo;
                }
                let pos = self.users[ui as usize].pos;
                // D-523: la poción de remover parálisis es de las clases sin maná.
                if tipo == 7 && self.opts.pelea_niveles_bajos && !self.clase_puede_usar_item(ui, so.obj_index) {
                    self.info(ui, "Tu clase no puede usar esta poción: usá el hechizo Soltarse o Remover Parálisis.");
                    return Ok(());
                }
                match tipo {
                    1 | 2 => {
                        let at = if obj.tipo_pocion == 1 {
                            ao_data::consts::attr::AGILIDAD
                        } else {
                            ao_data::consts::attr::FUERZA
                        } as usize
                            - 1;
                        self.users[ui as usize].flags.duracion_efecto = obj.duracion_efecto;
                        let r = self
                            .rng
                            .random_number(obj.min_modificador as i32, obj.max_modificador as i32);
                        let tope = self.tope_atributo(ui, at, self.users[ui as usize].stats.user_atributos[at]);
                        {
                            let st = &mut self.users[ui as usize].stats;
                            st.user_atributos[at] = long_to_byte(st.user_atributos[at] as i32 + r)?;
                            if st.user_atributos[at] > MAXATRIBUTOS {
                                st.user_atributos[at] = MAXATRIBUTOS;
                            }
                            // D-084: tope en el doble del atributo original, como AO 0.13
                            // (ao-server InvUsuario.bas:1824 y :1847). Sin backup no se topea.
                            let orig = st.user_atributos_backup[at] as i32;
                            if self.opts.tope_pociones_atributo
                                && orig > 0
                                && st.user_atributos[at] as i32 > tope
                            {
                                st.user_atributos[at] = tope.min(255) as u8;
                            }
                        }
                        self.quitar_user_inv_item(ui, slot, 1)?;
                        let s = if obj.tipo_pocion == 1 { crate::sonidos::pocion::AGILIDAD } else { crate::sonidos::pocion::FUERZA };
                        self.play_wave(SendTarget::ToPCArea, ui, s, pos.x, pos.y);
                        let v = self.users[ui as usize].stats.user_atributos[at];
                        if obj.tipo_pocion == 1 {
                            self.write(ui, &ServerPacket::Agilidad { user_atributos: v });
                        } else {
                            self.write(ui, &ServerPacket::Fuerza { user_atributos: v });
                        }
                    }
                    3 => {
                        let r = self
                            .rng
                            .random_number(obj.min_modificador as i32, obj.max_modificador as i32);
                        {
                            let st = &mut self.users[ui as usize].stats;
                            st.min_hp = long_to_int(st.min_hp as i32 + r)?;
                            if st.min_hp > st.max_hp {
                                st.min_hp = st.max_hp;
                            }
                        }
                        self.quitar_user_inv_item(ui, slot, 1)?;
                        self.play_wave(SendTarget::ToPCArea, ui, crate::sonidos::pocion::VIDA, pos.x, pos.y);
                        self.tutorial_hizo(ui, crate::tutorial::Hizo::Pocion);
                    }
                    4 => {
                        {
                            // D-450: del 51 al 60 cuenta como 50.
                            let elv = self.nivel_formulas(ui) as i32;
                            let st = &mut self.users[ui as usize].stats;
                            // MinMAN + Porcentaje(MaxMAN, 4) + ELV \ 2 + 40 / ELV  (Double ⇒ CInt)
                            let porc = porcentaje(st.max_man as i32, 4)?;
                            if elv == 0 {
                                return Err(VbError::DivisionByZero);
                            }
                            let v = (st.min_man as i32 + porc + elv / 2) as f64 + 40.0 / elv as f64;
                            st.min_man = cint(v)?;
                            if st.min_man > st.max_man {
                                st.min_man = st.max_man;
                            }
                        }
                        self.quitar_user_inv_item(ui, slot, 1)?;
                        self.play_wave(SendTarget::ToPCArea, ui, crate::sonidos::pocion::MANA, pos.x, pos.y);
                    }
                    5 if self.opts.pocion_violeta_cura_veneno => {
                        // D-072: como en AO (ao-libre InvUsuario.bas:1897-1902, `otCuraVeneno`)
                        // cura el veneno, no exige parálisis y se gasta siempre.
                        if self.users[ui as usize].flags.envenenado != 0 {
                            self.users[ui as usize].flags.envenenado = 0;
                            self.write_console_msg(
                                1,
                                ui,
                                "Te has curado del envenenamiento.",
                                font::INFO,
                            );
                        }
                        self.quitar_user_inv_item(ui, slot, 1)?;
                        // D-420: el mismo efecto y sonido que el hechizo "Curar veneno" (1).
                        match self.data.spells.get(HECHIZO_CURAR_VENENO).ok().cloned() {
                            Some(sp) => self.fx_y_particula_pc(0, ui, &sp),
                            None => self.play_wave_pc_area(ui, snd::BEBER, pos.x, pos.y),
                        }
                    }
                    7 if self.opts.pocion_violeta_cura_veneno => {
                        // D-072: el `Case 7` del VB6 (InvUsuario.bas:1152-1165) nunca saca la
                        // parálisis por un `Exit Sub` previo; se ejecuta el código que quedó
                        // inalcanzable.
                        if self.users[ui as usize].flags.paralizado == 1 {
                            // D-523: una cada `EsperaMs`.
                            let ahora = self.get_tick_count();
                            let falta = self.users[ui as usize].flags.pelea.espera_objeto_hasta.saturating_sub(ahora);
                            if self.opts.pelea_niveles_bajos && obj.espera_ms > 0 {
                                if falta > 0 {
                                    self.info(ui, &format!("Podés tomar otra en {} s.", falta.div_ceil(1000)));
                                    return Ok(());
                                }
                                self.users[ui as usize].flags.pelea.espera_objeto_hasta =
                                    ahora.saturating_add(obj.espera_ms as u32);
                                self.empezar_pausa(ui, crate::pelea_bajos::PAUSA_MS);
                            }
                            self.users[ui as usize].flags.paralizado = 0;
                            if self.opts.combate_sincronizado {
                                // D-330: también la inmovilización (el VB6 la dejaba).
                                self.users[ui as usize].flags.inmovilizado = 0;
                            }
                            self.write(ui, &ServerPacket::ParalizeOK);
                            self.write_console_msg(
                                1,
                                ui,
                                "Pierdes el estado de paralisis",
                                font::INFO,
                            );
                            self.quitar_user_inv_item(ui, slot, 1)?;
                            self.play_wave(SendTarget::ToPCArea, ui, crate::sonidos::pocion::PARALISIS, pos.x, pos.y);
                        } else {
                            self.write_console_msg(
                                1,
                                ui,
                                "Solo puedes utilizarla si estas paralizado",
                                font::INFO,
                            );
                        }
                    }
                    5 => {
                        if self.users[ui as usize].flags.paralizado == 1 {
                            self.users[ui as usize].flags.paralizado = 0;
                            if self.opts.combate_sincronizado {
                                // D-330: también la inmovilización (el VB6 la dejaba).
                                self.users[ui as usize].flags.inmovilizado = 0;
                            }
                            self.write(ui, &ServerPacket::ParalizeOK);
                            self.write_console_msg(
                                1,
                                ui,
                                "Pierdes el estado de paralisis",
                                font::INFO,
                            );
                            self.quitar_user_inv_item(ui, slot, 1)?;
                            self.update_user_inv(false, ui, slot)?;
                        } else {
                            self.write_console_msg(
                                1,
                                ui,
                                "Solo puedes utilizarla si estas paralizado",
                                font::INFO,
                            );
                        }
                    }
                    9 if self.opts.pocion_anti_estupidez => {
                        // D-083: Poción Anti-Estupidez (obj 896). El VB6 no tiene `Case 9`; en
                        // AO20 `TipoPocion=9` es la anti-estupidez. Hace lo mismo que el hechizo
                        // `RemoverEstupidez` (modHechizos.bas, `HechizoPropUsuario`) y se gasta
                        // siempre, como la violeta de D-072.
                        if self.users[ui as usize].flags.estupidez == 1 {
                            self.users[ui as usize].flags.estupidez = 0;
                            self.write(ui, &ServerPacket::DumbNoMore);
                            self.write_console_msg(
                                1,
                                ui,
                                "Te has curado de la estupidez.",
                                font::INFO,
                            );
                        }
                        self.quitar_user_inv_item(ui, slot, 1)?;
                        self.play_wave(SendTarget::ToPCArea, ui, crate::sonidos::pocion::ESTUPIDEZ, pos.x, pos.y);
                    }
                    6 => {
                        self.users[ui as usize].stats.user_skills
                            [(skill::LIDERAZGO - 1) as usize] = 100;
                        self.quitar_user_inv_item(ui, slot, 1)?;
                    }
                    7 => {
                        self.write_console_msg(
                            1,
                            ui,
                            "Solo puedes usarla si te encuentras vivo",
                            font::GUILD,
                        );
                        return Ok(());
                    }
                    _ => {}
                }
                self.write_update_user_stats(ui)?;
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_BEBIDAS => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                {
                    let st = &mut self.users[ui as usize].stats;
                    st.min_agu = st
                        .min_agu
                        .checked_add(obj.min_sed)
                        .ok_or(VbError::Overflow)?;
                    if st.min_agu > st.max_agu {
                        st.min_agu = st.max_agu;
                    }
                }
                self.users[ui as usize].flags.sed = 0;
                self.write_update_hunger_and_thirst(ui)?;
                self.quitar_user_inv_item(ui, slot, 1)?;
                let pos = self.users[ui as usize].pos;
                self.play_wave_pc_area(ui, snd::BEBER, pos.x, pos.y);
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_LLAVES => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                let (tobj, tmap, tx, ty) = {
                    let f = &self.users[ui as usize].flags;
                    (
                        f.target_obj,
                        f.target_obj_map,
                        f.target_obj_x,
                        f.target_obj_y,
                    )
                };
                if tobj == 0 {
                    return Ok(());
                }
                let targ = self.obj(tobj)?.clone();
                if targ.obj_type == ot::OT_PUERTAS {
                    if targ.cerrada == 1 {
                        if targ.clave == obj.clave {
                            let cur = self.tile(tmap, tx, ty)?.obj_info.obj_index;
                            let nuevo = if targ.llave > 0 {
                                self.obj(cur)?.index_cerrada
                            } else {
                                self.obj(cur)?.index_cerrada_llave
                            };
                            self.tile_mut(tmap, tx, ty)?.obj_info.obj_index = nuevo;
                            let msg = if targ.llave > 0 {
                                "Has abierto la puerta."
                            } else {
                                "Has cerrado con llave la puerta."
                            };
                            if targ.llave > 0 {
                                self.users[ui as usize].flags.target_obj = nuevo;
                                self.write_console_msg(1, ui, msg, font::INFO);
                            } else {
                                self.write_console_msg(1, ui, msg, font::INFO);
                                self.users[ui as usize].flags.target_obj = nuevo;
                            }
                        } else {
                            self.write_console_msg(1, ui, "La llave no sirve.", font::INFO);
                        }
                        return Ok(());
                    } else {
                        self.write_console_msg(1, ui, "No esta cerrada.", font::INFO);
                        return Ok(());
                    }
                }
            }
            ot::OT_BOTELLA_VACIA => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                let (map, tx, ty) = {
                    let u = &self.users[ui as usize];
                    (u.pos.map, u.flags.target_x, u.flags.target_y)
                };
                if !self.hay_agua(map, tx, ty) {
                    self.write_console_msg(1, ui, "No hay agua allí.", font::INFO);
                    return Ok(());
                }
                let mi_obj = Obj {
                    obj_index: self.obj(oi)?.index_abierta,
                    amount: 1,
                };
                self.quitar_user_inv_item(ui, slot, 1)?;
                if !self.meter_item_en_inventario(ui, mi_obj) {
                    let pos = self.users[ui as usize].pos;
                    self.tirar_item_al_piso(pos, mi_obj, true);
                }
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_BOTELLA_LLENA => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                {
                    let st = &mut self.users[ui as usize].stats;
                    st.min_agu = st
                        .min_agu
                        .checked_add(obj.min_sed)
                        .ok_or(VbError::Overflow)?;
                    if st.min_agu > st.max_agu {
                        st.min_agu = st.max_agu;
                    }
                }
                self.users[ui as usize].flags.sed = 0;
                self.write_update_hunger_and_thirst(ui)?;
                let mi_obj = Obj {
                    obj_index: self.obj(oi)?.index_cerrada,
                    amount: 1,
                };
                self.quitar_user_inv_item(ui, slot, 1)?;
                if !self.meter_item_en_inventario(ui, mi_obj) {
                    let pos = self.users[ui as usize].pos;
                    self.tirar_item_al_piso(pos, mi_obj, true);
                }
                self.update_user_inv(false, ui, slot)?;
            }
            ot::OT_PERGAMINOS => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                // D-143: los pergaminos de clase ("Sanar (Clérigos)", `CP=CLERIGO`) sólo para
                // esa clase.
                if self.opts.clases_prohibidas_v09 && !self.clase_puede_usar_item(ui, oi) {
                    self.write_console_msg(
                        1,
                        ui,
                        "Tu clase no puede aprender este hechizo.",
                        font::INFO,
                    );
                    return Ok(());
                }
                let habilidad = self.es_habilidad(self.obj(oi)?.hechizo_index);
                if self.users[ui as usize].stats.max_man > 0 || habilidad {
                    let f = &self.users[ui as usize].flags;
                    if f.hambre == 0 && f.sed == 0 {
                        self.agregar_hechizo(ui, slot as i16)?;
                        self.update_user_inv(false, ui, slot)?;
                    } else {
                        self.write_console_msg(
                            1,
                            ui,
                            "Estas demasiado hambriento y sediento.",
                            font::INFO,
                        );
                    }
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "No tienes conocimientos de las Artes Arcanas.",
                        font::INFO,
                    );
                }
            }
            ot::OT_LIBROS => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                self.usar_manual(ui, slot, oi)?;
            }
            ot::OT_MINERALES => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                self.write(
                    ui,
                    &ServerPacket::WorkRequestTarget {
                        skill: FUNDIR_METAL,
                    },
                );
            }
            ot::OT_INSTRUMENTOS => {
                if muerto {
                    self.write_console_msg(1, ui, MUERTO, font::INFO);
                    return Ok(());
                }
                let pos = self.users[ui as usize].pos;
                if obj.real != 0 || obj.caos != 0 {
                    let msg_no = if obj.real != 0 {
                        "Solo Miembros de la Armada Real pueden usar este cuerno."
                    } else {
                        "Solo Miembros de la Legión Oscura pueden usar este cuerno."
                    };
                    if self.faccion_puede_usar_item(ui, oi)? {
                        if !self.map_info(pos.map)?.pk {
                            self.write_console_msg(
                                1,
                                ui,
                                "No hay Peligro aquí. Es Zona Segura ",
                                font::INFO,
                            );
                            return Ok(());
                        }
                        self.play_wave(SendTarget::ToMap, pos.map, obj.snd1 as i32, pos.x, pos.y);
                    } else {
                        self.write_console_msg(1, ui, msg_no, font::INFO);
                    }
                    return Ok(());
                }
                self.play_wave(SendTarget::ToPCArea, ui, obj.snd1 as i32, pos.x, pos.y);
            }
            ot::OT_MONTURAS => {
                if self.bloquea_por_metamorfosis(ui) {
                    return Ok(());
                }
                if muerto {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡¡Estas muerto!! Los muertos no dominan los animales. ",
                        font::INFO,
                    );
                    return Ok(());
                }
                let oi = self.montura_de_su_raza(ui, slot)?;
                let montando = self.users[ui as usize].flags.montando;
                if self.opts.montar_en_tierra {
                    if montando == 0 && self.users[ui as usize].flags.navegando == 1 {
                        self.write_console_msg(
                            1,
                            ui,
                            "No puedes montar mientras navegas.",
                            font::INFO,
                        );
                    } else {
                        self.do_equita(ui, oi, slot as i16)?;
                    }
                    return Ok(());
                }
                if (self.agua_adyacente(ui)? && montando == 0) || montando == 1 {
                    self.do_equita(ui, oi, slot as i16)?;
                } else {
                    self.write_console_msg(1, ui, "No puedes montar en el mar.", font::INFO);
                    return Ok(());
                }
            }
            ot::OT_BARCOS => {
                if self.bloquea_por_metamorfosis(ui) {
                    return Ok(());
                }
                let navegando = self.users[ui as usize].flags.navegando;
                // D-092: para bajarse hay que estar al lado de tierra.
                if navegando == 1 && self.opts.desembarcar_en_costa && !self.tierra_adyacente(ui)? {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡Debes acercarte a la costa para bajar del barco!",
                        font::INFO,
                    );
                    return Ok(());
                }
                if (self.agua_adyacente(ui)? && navegando == 0) || navegando == 1 {
                    self.do_navega(ui, &obj, slot as i16)?;
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "¡Debes aproximarte al agua para usar el barco!",
                        font::INFO,
                    );
                }
            }
            // El VB6 no tiene `Case otRuna` en UseInvItem (sólo en EquiparInvItem).
            ot::OT_RUNA if self.opts.runa_muerto => {
                self.usar_runa(ui)?;
            }
            ot::OT_PASAJES => {
                // D-438: los chequeos y el viaje están en `pasaje_permite_viajar`/`viajar_con_pasaje`,
                // que comparte el "Viajar ya" de la ventana del pirata.
                if !self.pasaje_permite_viajar(ui, so.obj_index, &obj)? {
                    return Ok(());
                }
                self.viajar_con_pasaje(ui, &obj)?;
                self.quitar_user_inv_item(ui, slot, 1)?;
                self.update_user_inv(false, ui, slot)?;
            }
            _ => {}
        }
        Ok(())
    }

    /// `LegalPos` en las 4 direcciones con agua y sin tierra (usar barco/montura).
    fn agua_adyacente(&self, ui: i16) -> VbResult<bool> {
        let p = self.users[ui as usize].pos;
        Ok(self.legal_pos(p.map, p.x - 1, p.y, true, false)?
            | self.legal_pos(p.map, p.x, p.y - 1, true, false)?
            | self.legal_pos(p.map, p.x + 1, p.y, true, false)?
            | self.legal_pos(p.map, p.x, p.y + 1, true, false)?)
    }

    /// D-092: alguna baldosa vecina es tierra libre (`LegalPos(..., PuedeAgua=False, PuedeTierra=True)`).
    fn tierra_adyacente(&self, ui: i16) -> VbResult<bool> {
        let p = self.users[ui as usize].pos;
        Ok(self.legal_pos(p.map, p.x - 1, p.y, false, true)?
            | self.legal_pos(p.map, p.x, p.y - 1, false, true)?
            | self.legal_pos(p.map, p.x + 1, p.y, false, true)?
            | self.legal_pos(p.map, p.x, p.y + 1, false, true)?)
    }

    /// Chequeos de `Case otPasajes` de `UseInvItem` (V09/InvUsuario.bas:1378-1400, D-104):
    /// vivo, el pirata elegido (y que venda ese pasaje), cerca, mapa de destino válido y skill.
    /// Avisa por consola y devuelve `false` si no se puede viajar. Lo comparten usar el pasaje
    /// del inventario y el "Viajar ya" de la ventana del pirata (D-438).
    pub(crate) fn pasaje_permite_viajar(&mut self, ui: i16, oi: i16, obj: &ObjData) -> VbResult<bool> {
        const MUERTO: &str = "¡¡Estas muerto!! Solo podes usar items cuando estas vivo. ";
        const CLICK: &str = "Primero debes hacer clic sobre el pirata.";
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, MUERTO, font::INFO);
            return Ok(false);
        }
        let tnpc = self.users[ui as usize].flags.target_npc;
        if tnpc == 0 {
            self.write_console_msg(1, ui, CLICK, font::INFO);
            return Ok(false);
        }
        let n = self.npc(tnpc as i32)?;
        if self.opts.pasajes_validar_puerto {
            // D-104: el pirata es el `NpcType = 7` (transportadores) y el pasaje tiene que ser
            // de los que vende (los de su puerto). `Desde` del objeto es el mapa de la ciudad,
            // no el del muelle, así que no sirve compararlo con el mapa del jugador.
            if n.npc_type != NPC_TRANSPORTADOR {
                self.write_console_msg(1, ui, CLICK, font::INFO);
                return Ok(false);
            }
            if !n.invent.object.iter().any(|o| o.obj_index == oi) {
                self.write_console_msg(1, ui, "Ese pasaje no sale de este puerto.", font::INFO);
                return Ok(false);
            }
        } else if vb6compat::strings::left(&n.name, 6)? != "Pirata" {
            self.write_console_msg(1, ui, CLICK, font::INFO);
            return Ok(false);
        }
        let npos = n.pos;
        let upos = self.users[ui as usize].pos;
        if distancia(npos, upos) > 3 {
            self.write_console_msg(1, ui, "Estás demasiado lejos del vendedor.", font::INFO);
            return Ok(false);
        }
        if !self.mapa_valido(long_to_int(obj.hasta_map)?) {
            self.write_console_msg(
                1,
                ui,
                "El pasaje lleva hacia un mapa que ya no esta disponible! Disculpa las molestias.",
                font::INFO,
            );
            return Ok(false);
        }
        if self.pasaje_a_ciudad_enemiga(ui, obj.hasta_map) {
            return Ok(false);
        }
        // `Obj.CantidadSkill` nunca se carga en LoadOBJData: siempre 0.
        let cantidad_skill = 0u8;
        if self.users[ui as usize].stats.user_skills[4] < cantidad_skill {
            self.write_console_msg(
                1,
                ui,
                "Debido a la peligrosidad del viaje, no puedo llevarte, ya que al menos necesitas saber manejar una barca.",
                font::INFO,
            );
            return Ok(false);
        }
        Ok(true)
    }

    /// El viaje de `Case otPasajes`: lleva al destino del pasaje y deja al personaje con hambre
    /// y sed. No saca el pasaje (el que lo usa del inventario lo quita después).
    pub(crate) fn viajar_con_pasaje(&mut self, ui: i16, obj: &ObjData) -> VbResult<()> {
        self.warp_user_char(ui, long_to_int(obj.hasta_map)?, obj.hasta_x as i16, obj.hasta_y as i16, true)?;
        self.write_console_msg(1, ui, "Has viajado por varios días, te sientes exhausto!", font::CENTINELA);
        {
            let u = &mut self.users[ui as usize];
            u.stats.min_agu = 0;
            u.stats.min_ham = 0;
            u.flags.sed = 1;
            u.flags.hambre = 1;
        }
        self.write_update_hunger_and_thirst(ui)
    }

    /// `TirarTodo` (InvUsuario.bas:1422). `On Error Resume Next`.
    pub fn tirar_todo(&mut self, ui: i16) {
        let p = self.users[ui as usize].pos;
        if self.tile(p.map, p.x, p.y).map(|t| t.trigger).unwrap_or(0) == 6 {
            return;
        }
        if self.map_info(p.map).map(|m| m.seguro).unwrap_or(0) == 1 {
            return;
        }
        if let Err(e) = self.tirar_todos_los_items(ui) {
            tracing::debug!("TirarTodo: {e}");
        }
        let gld = self.users[ui as usize].stats.gld;
        if gld < 100001 {
            self.tirar_oro(gld, ui);
        }
    }

    /// `ItemSeCae` (InvUsuario.bas:1437).
    pub fn item_se_cae(&self, index: i16) -> VbResult<bool> {
        let d = self.obj(index)?;
        Ok((d.real != 1 || d.no_se_cae == 0)
            && (d.caos != 1 || d.no_se_cae == 0)
            && d.obj_type != ot::OT_LLAVES
            && d.obj_type != ot::OT_BARCOS
            && d.no_se_cae == 0)
    }

    /// Lo mismo al morir: las armas del Cofre de la Legión se comercian pero no se caen (D-663).
    pub(crate) fn se_cae_al_morir(&self, index: i16) -> VbResult<bool> {
        Ok(self.item_se_cae(index)? && !self.obj(index)?.queda_al_morir)
    }

    /// D-647: el Pendiente del Sacrificio cuida los objetos de cualquiera que lo lleve puesto, y se rompe. En el VB6 no servía
    /// hasta el nivel 12 ni después de navegar en un Galeón, y quedaba en el piso.
    fn se_rompe_el_pendiente(&mut self, ui: i16) -> VbResult<bool> {
        let inv = &self.users[ui as usize].invent;
        if inv.anillo_eqp_obj_index != SACRI {
            return Ok(false);
        }
        let slot = inv.anillo_eqp_slot;
        self.quitar_user_inv_item(ui, slot, 1)?;
        self.update_user_inv(false, ui, slot)?;
        self.info(ui, "Se rompió tu Pendiente del Sacrificio: no se te cayó ningún objeto.");
        Ok(true)
    }

    /// D-647: cuántos de `o` se caen al morir. El Carro de Minería guarda el porcentaje de minerales que dice su dato, para eso
    /// está; el VB6 nunca lo programó.
    pub(crate) fn cuantos_se_caen(&self, o: ObjSlot, carro: i32) -> VbResult<i16> {
        if carro > 0 && self.obj(o.obj_index)?.obj_type == ot::OT_MINERALES {
            return Ok(o.amount - (o.amount as i32 * carro.min(100) / 100) as i16);
        }
        Ok(MAX_INVENTORY_OBJS)
    }

    /// `TirarTodosLosItems` (InvUsuario.bas:1454).
    pub fn tirar_todos_los_items(&mut self, ui: i16) -> VbResult<()> {
        if self.se_rompe_el_pendiente(ui)? {
            return Ok(());
        }
        let carro = self.suma_del_anillo(ui, efecto_magico::CARRO_MINERALES);
        // D-439: también lo de las ranuras de equipo (con las mismas reglas que el VB6).
        for i in self.users[ui as usize].invent.slots_activos() {
            let it = self.users[ui as usize].invent.object[(i - 1) as usize];
            let item_index = it.obj_index;
            if item_index > 0 && self.se_cae_al_morir(item_index)? {
                let mut nueva_pos = WorldPos::default();
                let mi_obj = Obj {
                    amount: it.amount,
                    obj_index: item_index,
                };
                let (pos, pirata) = {
                    let u = &self.users[ui as usize];
                    (
                        u.pos,
                        u.clase == class::MERCENARIO as i32 && u.invent.barco_obj_index == 476,
                    )
                };
                if pirata {
                    self.tile_libre(pos, &mut nueva_pos, mi_obj, false, true)?;
                } else {
                    self.tile_libre(pos, &mut nueva_pos, mi_obj, true, true)?;
                }
                if nueva_pos.x != 0 && nueva_pos.y != 0 {
                    let n = self.cuantos_se_caen(ObjSlot { obj_index: item_index, amount: it.amount }, carro)?;
                    self.drop_obj(
                        ui,
                        i,
                        n,
                        nueva_pos.map,
                        nueva_pos.x,
                        nueva_pos.y,
                    )?;
                }
            }
        }
        // D-439: lo guardado en casillas que esta conexión no ve también se cae.
        self.tirar_ocultas(ui, false, carro)
    }

    /// `TirarTodosLosItemsNoNewbies` (InvUsuario.bas:1504). ⚠ El original carga
    /// `MiObj.amount = ObjIndex` (se replica: sólo afecta la búsqueda de `Tilelibre`).
    pub fn tirar_todos_los_items_no_newbies(&mut self, ui: i16) -> VbResult<()> {
        let p = self.users[ui as usize].pos;
        if self.tile(p.map, p.x, p.y)?.trigger == 6 || self.se_rompe_el_pendiente(ui)? {
            return Ok(());
        }
        let carro = self.suma_del_anillo(ui, efecto_magico::CARRO_MINERALES);
        for i in self.users[ui as usize].invent.slots_activos() {
            let it = self.users[ui as usize].invent.object[(i - 1) as usize];
            let item_index = it.obj_index;
            if item_index > 0 && self.se_cae_al_morir(item_index)? && self.obj(item_index)?.newbie != 1
            {
                let mut nueva_pos = WorldPos::default();
                let mi_obj = Obj {
                    amount: item_index,
                    obj_index: item_index,
                };
                let pos = self.users[ui as usize].pos;
                self.tile_libre(pos, &mut nueva_pos, mi_obj, true, true)?;
                if nueva_pos.x != 0
                    && nueva_pos.y != 0
                    && self
                        .tile(nueva_pos.map, nueva_pos.x, nueva_pos.y)?
                        .obj_info
                        .obj_index
                        == 0
                {
                    let n = self.cuantos_se_caen(ObjSlot { obj_index: item_index, amount: it.amount }, carro)?;
                    self.drop_obj(
                        ui,
                        i,
                        n,
                        nueva_pos.map,
                        nueva_pos.x,
                        nueva_pos.y,
                    )?;
                }
            }
        }
        self.tirar_ocultas(ui, true, carro)
    }

    /// `Tilelibre` (Modulo_UsUaRiOs.bas:1303).
    pub fn tile_libre(
        &self,
        pos: WorldPos,
        npos: &mut WorldPos,
        obj: Obj,
        agua: bool,
        tierra: bool,
    ) -> VbResult<()> {
        let mut loop_c: i16 = 0;
        let mut hayobj = false;
        npos.map = pos.map;
        npos.x = 0;
        npos.y = 0;
        while !self.legal_pos(pos.map, npos.x, npos.y, agua, tierra)? || hayobj {
            if loop_c > 15 {
                break;
            }
            'fors: for ty in (pos.y as i32 - loop_c as i32)..=(pos.y as i32 + loop_c as i32) {
                for tx in (pos.x as i32 - loop_c as i32)..=(pos.x as i32 + loop_c as i32) {
                    let (tx, ty) = (tx as i16, ty as i16);
                    if self.legal_pos(npos.map, tx, ty, agua, tierra)? {
                        let t = self.tile(npos.map, tx, ty)?;
                        hayobj = t.obj_info.obj_index > 0 && t.obj_info.obj_index != obj.obj_index;
                        if !hayobj {
                            hayobj = t.obj_info.amount as i32 + obj.amount as i32
                                > MAX_INVENTORY_OBJS as i32;
                        }
                        if !hayobj && t.tile_exit.map == 0 {
                            npos.x = tx;
                            npos.y = ty;
                            break 'fors;
                        }
                    }
                }
            }
            loop_c += 1;
        }
        Ok(())
    }

    /// `TirarItemAlPiso` (Modulo_InventANDobj.bas:43). Errores ⇒ posición (0,0).
    pub fn tirar_item_al_piso(&mut self, pos: WorldPos, obj: Obj, not_pirata: bool) -> WorldPos {
        let r = (|| -> VbResult<WorldPos> {
            let mut nueva = WorldPos::default();
            self.tile_libre(pos, &mut nueva, obj, not_pirata, true)?;
            if nueva.x != 0 && nueva.y != 0 {
                self.make_obj(obj, pos.map, nueva.x, nueva.y)?;
            }
            Ok(nueva)
        })();
        r.unwrap_or_default()
    }

    /// `NPC_TIRAR_ITEMS` (Modulo_InventANDobj.bas:62) sobre una copia del NPC que mató `ui`.
    pub fn npc_tirar_items(&mut self, npc: &crate::npc::Npc, ui: i16) {
        if npc.invent.nro_items > 0 {
            for o in npc.invent.object.iter() {
                if o.obj_index > 0 && self.cae_objeto(o.prob_tirar as i32, ui) {
                    let mi_obj = Obj {
                        amount: o.amount,
                        obj_index: o.obj_index,
                    };
                    self.tirar_item_al_piso(npc.pos, mi_obj, true);
                }
            }
        }
    }

    /// El sorteo de un objeto que cae `prob` de cada 100 veces. Con el Colgante del Buscador (D-551), un
    /// tanto más seguido.
    pub fn cae_objeto(&mut self, prob: i32, ui: i16) -> bool {
        match self.colgante_botin(ui) {
            0 => self.rng.random_number(1, 100) <= prob,
            mas => self.rng.random_number(1, 10_000) <= prob * (100 + mas),
        }
    }

    /// D-528, D-529: lo que puede soltar cualquier criatura (`Dat/DropGlobal.dat`). Al que la mató se
    /// le avisa, porque queda en el piso.
    pub fn npc_drop_global(&mut self, npc: &crate::npc::Npc, ui: i16) {
        use crate::cofres::azar;
        let Some(d) = self.data.drop_global.clone() else {
            return;
        };
        if !self.suelta_de_todo(npc, ui) {
            return;
        }
        let nivel = ao_data::drop_global::nivel_criatura(npc.stats.max_hp, npc.stats.max_hit as i32);
        if !d.cuenta(nivel, self.users[ui as usize].stats.elv) {
            return;
        }
        let mas = self.colgante_botin(ui) as u64;
        for g in &d.drops {
            // D-551: con el colgante, `mas` % de las veces se sortea de nuevo.
            let otra = azar() % 100 < mas;
            let Some(obj_index) = g.tirar(azar()).or_else(|| otra.then(|| g.tirar(azar())).flatten()) else {
                continue;
            };
            let Ok(nombre) = self.obj(obj_index).map(|o| o.name.clone()) else {
                continue;
            };
            self.tirar_item_al_piso(npc.pos, Obj { amount: 1, obj_index }, true);
            self.write_console_msg(1, ui, &format!("¡Qué suerte! La criatura soltó algo muy raro: {nombre}."), font::GUILD);
            let quien = self.users[ui as usize].name.clone();
            self.log_desarrollo(&format!("{quien} mató {} en el mapa {} y cayó {nombre}", npc.name, npc.pos.map));
        }
    }

    /// `TieneObjetos` (Trabajo.bas:240).
    pub fn tiene_objetos(&self, item: i16, cant: i16, ui: i16) -> bool {
        let inv = &self.users[ui as usize].invent;
        let total: i32 = inv
            .slots_activos()
            .into_iter()
            .map(|s| inv.object[s as usize - 1])
            .filter(|o| o.obj_index == item)
            .map(|o| o.amount as i32)
            .sum();
        cant as i32 <= total
    }

    /// `QuitarObjetos` (Trabajo.bas:258).
    pub fn quitar_objetos(&mut self, item: i16, mut cant: i16, ui: i16) -> VbResult<bool> {
        for i in self.users[ui as usize].invent.slots_activos() {
            if self.users[ui as usize].invent.object[(i - 1) as usize].obj_index == item {
                self.desequipar(ui, i)?;
                let u = &self.users[ui as usize];
                if u.flags.montando == 1 && u.invent.montura_slot == i && u.invent.object[(i - 1) as usize].amount <= cant {
                    // Dio en un comercio la montura en la que iba: sin bajarse quedaba montado en nada.
                    self.desmontar(ui)?;
                }
                {
                    let o = &mut self.users[ui as usize].invent.object[(i - 1) as usize];
                    o.amount = o.amount.checked_sub(cant).ok_or(VbError::Overflow)?;
                    if o.amount <= 0 {
                        cant = o.amount.checked_abs().ok_or(VbError::Overflow)?;
                        o.amount = 0;
                        o.obj_index = 0;
                    } else {
                        cant = 0;
                    }
                }
                self.update_user_inv(false, ui, i)?;
                if cant == 0 {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `AgregarHechizo` (modHechizos.bas:201).
    ///
    /// D-446 (P-70): un pergamino que se gasta siempre deja su hechizo en el libro y no borra
    /// ningún otro. Con `Reemplaza=` (D-432) sólo cambia que (1) si ya se sabe uno que lo
    /// reemplaza no se aprende ni se gasta el pergamino, y (2) con los 35 lugares llenos ocupa el
    /// lugar de un escalón viejo de su escalera en vez de decir que no hay espacio.
    pub fn agregar_hechizo(&mut self, ui: i16, slot: i16) -> VbResult<()> {
        let oi = self.users[ui as usize].invent.slot(slot as i32)?.obj_index;
        let h_index = self.obj(oi)?.hechizo_index;
        if !self.tiene_hechizo(h_index, ui) {
            if let Some(m) = self.pergamino_inalcanzable(ui, oi) {
                self.write_console_msg(1, ui, &m, font::INFO);
                return Ok(());
            }
        }
        if !self.tiene_hechizo(h_index, ui) && self.ya_sabe_uno_mejor(ui, h_index) {
            self.write_console_msg(1, ui, "Ya conocés un hechizo mejor que reemplaza a éste.", font::INFO);
            return Ok(());
        }
        if !self.tiene_hechizo(h_index, ui) {
            let mut j: i32 = 1;
            while j <= ao_data::consts::MAXUSERHECHIZOS as i32 {
                if self.users[ui as usize].stats.hechizo(j)? == 0 {
                    break;
                }
                j += 1;
            }
            // D-446: libro lleno ⇒ el escalón nuevo ocupa el lugar de uno viejo de su escalera.
            if j > ao_data::consts::MAXUSERHECHIZOS as i32 && self.aprender_en_lugar_de_uno_viejo(ui, slot, h_index)? {
                return Ok(());
            }
            // D-340: con los 35 lugares llenos el VB6 sale del For con j = 36 y
            // `UserHechizos(36)` es error 9 (modHechizos.bas:208-212): echaba al jugador.
            if j > ao_data::consts::MAXUSERHECHIZOS as i32 && self.opts.errores_combate {
                self.write_console_msg(1, ui, "No tenés espacio para más hechizos. En Conjuros, con clic derecho sobre uno, podés olvidarlo.", font::INFO);
                return Ok(());
            }
            if self.users[ui as usize].stats.hechizo(j)? != 0 {
                self.write_console_msg(1, ui, "No tenes espacio para mas hechizos.", font::INFO);
            } else {
                self.users[ui as usize].stats.user_hechizos[(j - 1) as usize] = h_index;
                self.update_user_hechizos(false, ui, j as u8)?;
                self.quitar_user_inv_item(ui, long_to_byte(slot as i32)?, 1)?;
            }
        } else {
            self.write_console_msg(1, ui, "Ya tenes ese hechizo.", font::INFO);
        }
        Ok(())
    }

    /// D-502: el maná que el personaje va a tener al llegar al nivel 50 (desde ahí no crece),
    /// según su clase y su inteligencia.
    pub fn mana_maximo_futuro(&self, ui: i16) -> i32 {
        let u = &self.users[ui as usize];
        let int = u.stats.user_atributos_backup[(ao_data::consts::attr::INTELIGENCIA - 1) as usize];
        let faltan = (crate::consts::STAT_MAXELV as i32 - u.stats.elv as i32).max(0);
        let por_nivel = crate::niveles::aumentos_clase(u.clase, u.stats.elv, int).map_or(0, |a| a.1 as i32);
        u.stats.max_man as i32 + faltan * por_nivel
    }

    /// D-502: si `oi` es un pergamino cuyo hechizo pide más maná del que el personaje va a tener
    /// nunca, el aviso. El VB6 lo vendía y lo dejaba aprender igual (un mago enano pagaba
    /// 4 millones por el Lamento de la Banshee sin poder lanzarlo jamás).
    pub fn pergamino_inalcanzable(&self, ui: i16, oi: i16) -> Option<String> {
        if !self.opts.avisar_hechizo_sin_mana || self.users[ui as usize].stats.max_man <= 0 {
            return None;
        }
        let o = self.obj(oi).ok().filter(|o| o.obj_type == ot::OT_PERGAMINOS)?;
        let sp = self.data.spells.get(o.hechizo_index as i32).ok()?;
        let tope = self.mana_maximo_futuro(ui);
        let pide = sp.mana_de(self.users[ui as usize].clase);
        (pide as i32 > tope).then(|| {
            format!(
                "{} pide {} de maná y tu personaje, por su inteligencia, nunca va a tener más de {tope}.",
                sp.nombre, pide
            )
        })
    }

    /// D-432: los hechizos que `h` reemplaza (`Reemplaza` de Hechizos.dat), directa o
    /// indirectamente (el escalón de nivel 38 reemplaza al de 34, que reemplaza a Ráfaga ígnea...).
    pub fn reemplazados_por(&self, h: i16) -> Vec<i16> {
        let mut out: Vec<i16> = Vec::new();
        let mut pendientes = vec![h];
        while let Some(x) = pendientes.pop() {
            let Ok(sp) = self.data.spells.get(x as i32) else { continue };
            for &r in &sp.reemplaza {
                if r != h && !out.contains(&r) {
                    out.push(r);
                    pendientes.push(r);
                }
            }
        }
        out
    }

    /// D-432: ¿el usuario ya sabe un hechizo que reemplaza (en cadena) a `h`?
    pub fn ya_sabe_uno_mejor(&self, ui: i16, h: i16) -> bool {
        self.users[ui as usize]
            .stats
            .user_hechizos
            .iter()
            .any(|&k| k > 0 && k != h && self.reemplazados_por(k).contains(&h))
    }

    /// D-446 (antes D-432): con el libro lleno, aprender `h` en el lugar del primer hechizo que
    /// sabe y que `h` reemplaza (sólo ése: los demás quedan). Devuelve `true` si lo aprendió.
    /// Antes (D-432) el escalón nuevo ocupaba siempre el lugar del viejo y borraba los demás de
    /// la cadena: se gastaba el pergamino y el jugador veía desaparecer hechizos (P-70).
    fn aprender_en_lugar_de_uno_viejo(&mut self, ui: i16, slot: i16, h: i16) -> VbResult<bool> {
        let viejos = self.reemplazados_por(h);
        let Some(j) = (0..ao_data::consts::MAXUSERHECHIZOS as usize)
            .find(|&j| viejos.contains(&self.users[ui as usize].stats.user_hechizos[j]))
        else {
            return Ok(false);
        };
        let viejo = self.users[ui as usize].stats.user_hechizos[j];
        self.users[ui as usize].stats.user_hechizos[j] = h;
        self.update_user_hechizos(false, ui, (j + 1) as u8)?;
        self.quitar_user_inv_item(ui, long_to_byte(slot as i32)?, 1)?;
        let nuevo = self.data.spells.get(h as i32).map(|s| s.nombre.clone()).unwrap_or_default();
        let antes = self.data.spells.get(viejo as i32).map(|s| s.nombre.clone()).unwrap_or_default();
        self.write_console_msg(
            1,
            ui,
            &format!("Tu libro de hechizos está lleno: aprendiste {nuevo} en el lugar de {antes}."),
            font::INFO,
        );
        Ok(true)
    }

    /// D-460: `/OLVIDARHECHIZO lugar hechizo` (el cliente nuevo pregunta antes): saca el hechizo
    /// de ese lugar del libro. El libro tiene 35 lugares y cualquier clase mágica puede comprar
    /// más; el VB6 no tiene forma de sacar uno. `hechizo` (su número) tiene que ser el que está en
    /// ese lugar, por si la lista cambió mientras se confirmaba. No se puede olvidar uno que no
    /// enseña ningún pergamino ("Llamado al familiar"): no habría cómo volver a aprenderlo.
    pub fn olvidar_hechizo(&mut self, ui: i16, args: &str) -> VbResult<()> {
        let mut n = args.split_whitespace().map(|x| x.parse::<i16>().unwrap_or(0));
        let (lugar, h) = (n.next().unwrap_or(0), n.next().unwrap_or(0));
        if !(1..=ao_data::consts::MAXUSERHECHIZOS as i16).contains(&lugar)
            || h <= 0
            || self.users[ui as usize].stats.user_hechizos[(lugar - 1) as usize] != h
        {
            self.info(ui, "Ese hechizo no está en tu libro.");
            return Ok(());
        }
        let hay_pergamino = (1..=self.data.objs.num()).any(|i| {
            self.data.objs.get(i as i32).is_ok_and(|o| {
                o.obj_type == ot::OT_PERGAMINOS && o.hechizo_index == h
            })
        });
        if !hay_pergamino {
            self.info(ui, "Ese hechizo no se puede olvidar: ningún pergamino lo enseña.");
            return Ok(());
        }
        let u = &mut self.users[ui as usize];
        u.stats.user_hechizos[(lugar - 1) as usize] = 0;
        if u.flags.hechizo == lugar {
            u.flags.hechizo = 0;
        }
        self.update_user_hechizos(false, ui, lugar as u8)?;
        let nombre = self.data.spells.get(h as i32).map(|s| s.nombre.clone()).unwrap_or_default();
        self.info(ui, &format!("Olvidaste {nombre}. Para volver a usarlo necesitás otro pergamino."));
        Ok(())
    }

    /// `TieneHechizo` (modHechizos.bas). `On Error GoTo errhandler` ⇒ False.
    pub fn tiene_hechizo(&self, i: i16, ui: i16) -> bool {
        self.users[ui as usize].stats.user_hechizos.contains(&i)
    }

    /// `QuitarNpcInvItem` (Modulo_InventANDobj.bas:155).
    pub fn quitar_npc_inv_item(&mut self, ni: i16, slot: u8, cantidad: i16) -> VbResult<()> {
        let s = slot as usize;
        // D-441: 25 como el VB6, o 50 en una tienda grande (`tiendas_de_50`).
        if !(1..=self.npcs[ni as usize].invent.capacidad as usize).contains(&s) {
            return Err(VbError::SubscriptOutOfRange);
        }
        let oi = self.npcs[ni as usize].invent.object[s - 1].obj_index;
        let crucial = self.obj(oi)?.crucial;
        let repone = self.opts.mercaderes_reponen && self.encontrar_cant(ni, oi) > 1;
        {
            let n = &mut self.npcs[ni as usize];
            let o = &mut n.invent.object[s - 1];
            o.amount = o.amount.checked_sub(cantidad).ok_or(VbError::Overflow)?;
            if o.amount > 0 {
                return Ok(());
            }
            // D-625: lo que vendía de a más de uno vuelve a estar.
            if repone {
                o.amount = STOCK_REPUESTO;
                return Ok(());
            }
            n.invent.nro_items -= 1;
            n.invent.object[s - 1].obj_index = 0;
            n.invent.object[s - 1].amount = 0;
        }
        if crucial != 0 && !self.quedan_items(ni, oi) {
            let i_cant = self.encontrar_cant(ni, oi);
            if i_cant != 0 {
                let n = &mut self.npcs[ni as usize];
                n.invent.object[s - 1].obj_index = oi;
                n.invent.object[s - 1].amount = i_cant;
                n.invent.nro_items += 1;
            }
        }
        let n = &self.npcs[ni as usize];
        if n.invent.nro_items == 0 && n.inv_respawn != 1 {
            self.cargar_invent(ni)?;
        }
        Ok(())
    }

    /// `QuedanItems` (Modulo_InventANDobj.bas:83).
    pub fn quedan_items(&self, ni: i16, oi: i16) -> bool {
        let n = &self.npcs[ni as usize];
        n.invent.nro_items > 0 && n.invent.object.iter().any(|o| o.obj_index == oi)
    }

    /// `EncontrarCant` (Modulo_InventANDobj.bas:106): relee `NPCs.dat`.
    pub fn encontrar_cant(&self, ni: i16, oi: i16) -> i16 {
        let Some(leer) = self.data.npcs_dat.as_ref() else {
            return 0;
        };
        let sec = format!("NPC{}", self.npcs[ni as usize].numero);
        for i in 1..=self.npcs[ni as usize].invent.capacidad {
            let ln = leer.get_value(&sec, &format!("Obj{i}"));
            let f1 = vb6compat::strings::val(&vb6compat::strings::read_field(1, &ln, 45));
            if oi as f64 == f1 {
                let v = vb6compat::strings::val(&vb6compat::strings::read_field(2, &ln, 45));
                // `On Error Resume Next`: si no entra en Integer queda 0.
                return cint(v).unwrap_or(0);
            }
        }
        0
    }

    /// `CargarInvent` (Modulo_InventANDobj.bas:206).
    pub fn cargar_invent(&mut self, ni: i16) -> VbResult<()> {
        let Some(leer) = self.data.npcs_dat.as_ref() else {
            return Err(VbError::ObjectNotSet);
        };
        let sec = format!("NPC{}", self.npcs[ni as usize].numero);
        let nro = ao_data::conv::vi(&leer.get_value(&sec, "NROITEMS"))?;
        let cap = crate::npc::capacidad_npc_inv(self.opts.tiendas_de_50, nro);
        let mut objs = Vec::new();
        for i in 1..=nro.max(0) as i32 {
            if i > cap as i32 {
                return Err(VbError::SubscriptOutOfRange);
            }
            let ln = leer.get_value(&sec, &format!("Obj{i}"));
            let oi = ao_data::conv::vi(&vb6compat::strings::read_field(1, &ln, 45))?;
            let am = ao_data::conv::vi(&vb6compat::strings::read_field(2, &ln, 45))?;
            objs.push((oi, am));
        }
        let n = &mut self.npcs[ni as usize];
        n.invent.nro_items = nro;
        n.invent.capacidad = cap;
        for (i, (oi, am)) in objs.into_iter().enumerate() {
            n.invent.object[i].obj_index = oi;
            n.invent.object[i].amount = am;
        }
        Ok(())
    }
}

/// `Porcentaje` (Matematicas.bas:32): `(Total * Porc) / 100` asignado a Long (CLng).
pub fn porcentaje(total: i32, porc: i32) -> VbResult<i32> {
    let p = total.checked_mul(porc).ok_or(VbError::Overflow)?;
    vb6compat::num::clng(p as f64 / 100.0)
}

/// `Distancia` (Matematicas.bas:36).
/// Con cuánto vuelve lo que se le acabó a un mercader (D-625).
pub const STOCK_REPUESTO: i16 = 9999;
/// Hechizo "Curar veneno" de Hechizos.dat (D-420: efecto de la poción violeta).
const HECHIZO_CURAR_VENENO: i32 = 1;

pub fn distancia(a: WorldPos, b: WorldPos) -> i32 {
    (a.x as i32 - b.x as i32).abs()
        + (a.y as i32 - b.y as i32).abs()
        + (a.map as i32 - b.map as i32).abs() * 100
}

#[allow(dead_code)]
const _USO: (i16, i16) = (I_CUERPO_MUERTO, I_CABEZA_MUERTO);
