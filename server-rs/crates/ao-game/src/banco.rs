//! Port de `modBanco.bas` y de los handlers de banco de `Protocol.bas`.

use crate::consts::MAX_INVENTORY_OBJS;
use crate::inv::distancia;
use crate::send::font;
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{npc_type, BOVEDA_SLOTS_TOTAL, MAX_BANCOINVENTORY_SLOTS};
use ao_data::objs::ObjData;
use ao_protocol::ServerPacket;
use vb6compat::num::long_to_byte;
use vb6compat::{VbError, VbResult};

/// Desde esta versión el cliente nuevo avisa qué pestaña de la bóveda está abierta (D-602).
const VERSION_PESTANIA: u8 = 40;

/// Chequeo de rango de `BancoInvent.Object(1 To MAX_BANCOINVENTORY_SLOTS)` (D-550: con las pestañas
/// compradas; lo que cada uno puede usar es `max_slots`).
fn banco_idx(slot: i32) -> VbResult<usize> {
    if (1..=BOVEDA_SLOTS_TOTAL as i32).contains(&slot) {
        Ok(slot as usize - 1)
    } else {
        Err(VbError::SubscriptOutOfRange)
    }
}

impl World {
    /// D-210: el oro depositado, para la ventana de la bóveda del cliente nuevo.
    pub fn enviar_oro_banco(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        let p = ao_protocol::PaqueteExtra::OroBanco { oro: u.stats.banco };
        if self.opts.oro_boveda && u.cliente_nuevo && u.cliente_nuevo_version >= p.version_minima() {
            self.write_raw(ui, &p.bytes());
        }
    }

    /// `IniciarDeposito` (modBanco.bas:34). El `On Error` no tiene `Exit Sub` pero tampoco
    /// hace nada: cualquier error simplemente corta.
    pub fn iniciar_deposito(&mut self, ui: i16) {
        let r = (|| -> VbResult<()> {
            self.update_ban_user_inv(true, ui, 0)?;
            self.write_update_user_stats(ui)?;
            self.write(ui, &ServerPacket::BankInit);
            let u = &mut self.users[ui as usize];
            u.flags.comerciando = true;
            u.boveda_pestania = (u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_PESTANIA).then_some(0);
            self.enviar_oro_banco(ui);
            Ok(())
        })();
        if let Err(e) = r {
            tracing::debug!("IniciarDeposito: {}", e);
        }
    }

    /// `WriteChangeBankSlot` (Protocol.bas:14604).
    pub fn write_change_bank_slot(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let o = self.users[ui as usize].banco_invent.object[banco_idx(slot as i32)?];
        let info = if o.obj_index > 0 {
            self.obj(o.obj_index)?.clone()
        } else {
            ObjData::default()
        };
        let p = ServerPacket::ChangeBankSlot {
            slot,
            obj_index: o.obj_index,
            name: info.name.clone(),
            amount: o.amount,
            grh_index: info.grh_index,
            obj_type: long_to_byte(info.obj_type)?,
            max_hit: info.max_hit,
            min_hit: info.min_hit,
            def: info.def,
            valor: info.valor,
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `UpdateBanUserInv` (modBanco.bas:56). `SendBanObj` se reduce a reenviar el slot: el
    /// objeto que recibe es el mismo que ya está (o uno nulo cuando `ObjIndex = 0`).
    pub fn update_ban_user_inv(&mut self, update_all: bool, ui: i16, slot: u8) -> VbResult<()> {
        let slots: Vec<u8> = if update_all {
            (1..=self.users[ui as usize].banco_invent.max_slots).collect()
        } else {
            vec![slot]
        };
        for s in slots {
            let i = banco_idx(s as i32)?;
            let b = &mut self.users[ui as usize].banco_invent.object[i];
            if b.obj_index <= 0 {
                *b = Default::default();
            }
            self.write_change_bank_slot(ui, s)?;
        }
        Ok(())
    }

    /// `UserRetiraItem` (modBanco.bas:90). Los errores se tragan (`On Error GoTo Errhandler`).
    pub fn user_retira_item(&mut self, ui: i16, i: i32, cantidad: i16) {
        if let Err(e) = self.user_retira_item_inner(ui, i, cantidad) {
            tracing::debug!("UserRetiraItem: {}", e);
        }
    }

    fn user_retira_item_inner(&mut self, ui: i16, i: i32, mut cantidad: i16) -> VbResult<()> {
        if cantidad < 1 {
            return Ok(());
        }
        self.write_update_user_stats(ui)?;
        if i > self.users[ui as usize].banco_invent.max_slots as i32 {
            return Ok(());
        }
        let b = self.users[ui as usize].banco_invent.object[banco_idx(i)?];
        if b.amount > 0 {
            if cantidad > b.amount {
                cantidad = b.amount;
            }
            self.user_recive_obj(ui, i, cantidad)?;
            self.update_user_inv(true, ui, 0)?;
            self.update_ban_user_inv(true, ui, 0)?;
        }
        self.write(ui, &ServerPacket::BankOK);
        Ok(())
    }

    /// `UserReciveObj` (modBanco.bas:122). `banco_slot` es el parámetro `ObjIndex` original.
    fn user_recive_obj(&mut self, ui: i16, banco_slot: i32, cantidad: i16) -> VbResult<()> {
        let bi = banco_idx(banco_slot)?;
        let b = self.users[ui as usize].banco_invent.object[bi];
        if b.amount <= 0 {
            return Ok(());
        }
        let obji = b.obj_index;
        let inv = &self.users[ui as usize].invent;
        // D-439: 25 o 36 casillas (nunca las ranuras de equipo).
        let max = inv.max_slots as usize;
        let mut slot = 1usize;
        loop {
            let o = inv.object[slot - 1];
            if o.obj_index == obji && o.amount as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32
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
            while inv.object[slot - 1].obj_index != 0 {
                slot += 1;
                if slot > max {
                    self.write_console_msg(1, ui, "No podés tener mas objetos.", font::INFO);
                    return Ok(());
                }
            }
            self.users[ui as usize].invent.nro_items += 1;
        }
        let o = &mut self.users[ui as usize].invent.object[slot - 1];
        if o.amount as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32 {
            o.obj_index = obji;
            o.amount += cantidad;
            self.quitar_banco_inv_item(ui, long_to_byte(banco_slot)?, cantidad)?;
        } else {
            self.write_console_msg(1, ui, "No podés tener mas objetos.", font::INFO);
        }
        Ok(())
    }

    /// `QuitarBancoInvItem` (modBanco.bas:172).
    pub(crate) fn quitar_banco_inv_item(&mut self, ui: i16, slot: u8, cantidad: i16) -> VbResult<()> {
        let bi = banco_idx(slot as i32)?;
        let bi_inv = &mut self.users[ui as usize].banco_invent;
        let o = &mut bi_inv.object[bi];
        o.amount = o.amount.checked_sub(cantidad).ok_or(VbError::Overflow)?;
        if o.amount <= 0 {
            o.obj_index = 0;
            o.amount = 0;
            bi_inv.nro_items -= 1;
        }
        Ok(())
    }

    /// `UserDepositaItem` (modBanco.bas:197). Errores tragados.
    pub fn user_deposita_item(&mut self, ui: i16, item: i32, cantidad: i16) {
        if let Err(e) = self.user_deposita_item_inner(ui, item, cantidad) {
            tracing::debug!("UserDepositaItem: {}", e);
        }
    }

    fn user_deposita_item_inner(&mut self, ui: i16, item: i32, mut cantidad: i16) -> VbResult<()> {
        let o = *self.users[ui as usize].invent.slot(item)?;
        if o.amount > 0 && cantidad > 0 {
            if cantidad > o.amount {
                cantidad = o.amount;
            }
            self.user_deja_obj(ui, item, cantidad)?;
            if self.users[ui as usize].invent.slot(item)?.amount < o.amount {
                self.tutorial_hizo(ui, crate::tutorial::Hizo::Boveda);
            }
            self.update_user_inv(true, ui, 0)?;
            self.update_ban_user_inv(true, ui, 0)?;
        }
        self.write(ui, &ServerPacket::BankOK);
        Ok(())
    }

    /// D-602: las casillas donde se deposita, las de la pestaña abierta si el cliente la dijo.
    fn casillas_para_depositar(&self, ui: i16) -> std::ops::RangeInclusive<usize> {
        let (max, una) = (self.users[ui as usize].banco_invent.max_slots as usize, MAX_BANCOINVENTORY_SLOTS as usize);
        match self.users[ui as usize].boveda_pestania.map(|p| p as usize * una) {
            Some(antes) if antes < max => antes + 1..=(antes + una).min(max),
            _ => 1..=max,
        }
    }

    /// `UserDejaObj` (modBanco.bas:219). `inv_slot` es el parámetro `ObjIndex` original.
    fn user_deja_obj(&mut self, ui: i16, inv_slot: i32, cantidad: i16) -> VbResult<()> {
        if cantidad < 1 {
            return Ok(());
        }
        let obji = self.users[ui as usize].invent.slot(inv_slot)?.obj_index;
        let casillas = self.casillas_para_depositar(ui);
        let (primera, max) = (*casillas.start(), *casillas.end());
        let banco = &self.users[ui as usize].banco_invent;
        let mut slot = primera;
        loop {
            let o = banco.object[slot - 1];
            if o.obj_index == obji && o.amount as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32
            {
                break;
            }
            slot += 1;
            if slot > max {
                break;
            }
        }
        if slot > max {
            slot = primera;
            while banco.object[slot - 1].obj_index != 0 {
                slot += 1;
                if slot > max {
                    let msg = if max - primera + 1 < banco.max_slots as usize {
                        format!("No queda lugar en la Bóveda {}. Probá en otra.", max.div_ceil(MAX_BANCOINVENTORY_SLOTS as usize))
                    } else {
                        "No tienes mas espacio en el banco!!".to_string()
                    };
                    self.write_console_msg(1, ui, &msg, font::INFO);
                    return Ok(());
                }
            }
            self.users[ui as usize].banco_invent.nro_items += 1;
        }
        let o = &mut self.users[ui as usize].banco_invent.object[slot - 1];
        if o.amount as i32 + cantidad as i32 <= MAX_INVENTORY_OBJS as i32 {
            o.obj_index = obji;
            o.amount += cantidad;
            self.quitar_user_inv_item(ui, long_to_byte(inv_slot)?, cantidad)?;
        } else {
            self.write_console_msg(
                1,
                ui,
                "El banco no puede cargar tantos objetos.",
                font::INFO,
            );
        }
        Ok(())
    }

    /// `SendUserBovedaTxt` (modBanco.bas:261), para el comando de GM `/BOV`.
    pub fn send_user_boveda_txt(&mut self, send_index: i16, ui: i16) {
        let u = &self.users[ui as usize];
        let mut lineas = vec![
            u.name.clone(),
            format!(" Tiene {} objetos.", u.banco_invent.nro_items),
        ];
        for (j, o) in u.banco_invent.object.iter().enumerate() {
            if o.obj_index > 0 {
                // On Error Resume Next: un ObjIndex inválido omite la línea.
                if let Ok(d) = self.obj(o.obj_index) {
                    lineas.push(format!(
                        " Objeto {} {} Cantidad:{}",
                        j + 1,
                        d.name,
                        o.amount
                    ));
                }
            }
        }
        for l in lineas {
            self.write_console_msg(1, send_index, &l, font::INFO);
        }
    }

    // ------------------------------------------------------------------
    // Handlers de Protocol.bas
    // ------------------------------------------------------------------

    /// `HandleBankEnd` (Protocol.bas:1945).
    pub fn handle_bank_end(&mut self, ui: i16) {
        self.users[ui as usize].flags.comerciando = false;
        self.write(ui, &ServerPacket::BankEnd);
    }

    /// Chequeos comunes de `HandleBankExtractItem`/`HandleBankDeposit`.
    fn banquero_target(&mut self, ui: i16) -> VbResult<bool> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(false);
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn < 1 {
            return Ok(false);
        }
        Ok(self.npc(tn as i32)?.npc_type == npc_type::BANQUERO as i32)
    }

    /// `HandleBankExtractItem` (Protocol.bas:3135).
    pub fn handle_bank_extract_item(&mut self, ui: i16, slot: u8, amount: i16) -> VbResult<()> {
        if self.banquero_target(ui)? {
            self.user_retira_item(ui, slot as i32, amount);
        }
        Ok(())
    }

    /// `HandleBankDeposit` (Protocol.bas:3226).
    pub fn handle_bank_deposit(&mut self, ui: i16, slot: u8, amount: i16) -> VbResult<()> {
        if self.banquero_target(ui)? {
            self.user_deposita_item(ui, slot as i32, amount);
        }
        Ok(())
    }

    /// `HandleBankStart` (Protocol.bas:5152).
    pub fn handle_bank_start(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        if self.users[ui as usize].flags.comerciando {
            self.write_console_msg(1, ui, "Ya estás comerciando", font::INFO);
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn > 0 {
            let n = self.npc(tn as i32)?;
            if distancia(n.pos, self.users[ui as usize].pos) > 3 {
                self.write_console_msg(1, ui, "Estás demasiado lejos del vendedor.", font::INFO);
                return Ok(());
            }
            if n.npc_type == npc_type::BANQUERO as i32 {
                self.iniciar_deposito(ui);
            }
        } else {
            self.write_console_msg(
                1,
                ui,
                "Primero haz clic izquierdo sobre el personaje.",
                font::INFO,
            );
        }
        Ok(())
    }

    fn banquero_dice(&mut self, ui: i16, msg: &str) {
        let tn = self.users[ui as usize].flags.target_npc;
        let ci = self.npcs[tn as usize].ch.char_index;
        self.write(ui, &chat_over_head(msg, ci, VB_WHITE));
    }

    fn sin_target_npc(&mut self, ui: i16) -> bool {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return true;
        }
        if self.users[ui as usize].flags.target_npc == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return true;
        }
        false
    }

    /// `HandleBankExtractGold` (Protocol.bas:6159).
    pub fn handle_bank_extract_gold(&mut self, ui: i16, amount: i32) -> VbResult<()> {
        if self.sin_target_npc(ui) {
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let n = self.npc(tn as i32)?;
        if n.npc_type != npc_type::BANQUERO as i32 {
            return Ok(());
        }
        if distancia(self.users[ui as usize].pos, n.pos) > 10 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
            return Ok(());
        }
        let s = &mut self.users[ui as usize].stats;
        if amount > 0 && amount <= s.banco {
            s.banco -= amount;
            s.gld = s.gld.checked_add(amount).ok_or(VbError::Overflow)?;
            let msg = format!("Tenés {} monedas de oro en tu cuenta.", s.banco);
            self.banquero_dice(ui, &msg);
        } else {
            self.banquero_dice(ui, "No tenés esa cantidad.");
        }
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        self.enviar_oro_banco(ui);
        Ok(())
    }

    /// `HandleBankDepositGold` (Protocol.bas:6272). Mira la distancia *antes* que el tipo
    /// de NPC, al revés que `HandleBankExtractGold`.
    pub fn handle_bank_deposit_gold(&mut self, ui: i16, amount: i32) -> VbResult<()> {
        if self.sin_target_npc(ui) {
            return Ok(());
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let n = self.npc(tn as i32)?;
        if distancia(n.pos, self.users[ui as usize].pos) > 10 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
            return Ok(());
        }
        if n.npc_type != npc_type::BANQUERO as i32 {
            return Ok(());
        }
        let s = &mut self.users[ui as usize].stats;
        if amount > 0 && amount <= s.gld {
            s.banco = s.banco.checked_add(amount).ok_or(VbError::Overflow)?;
            s.gld -= amount;
            let msg = format!("Tenés {} monedas de oro en tu cuenta.", s.banco);
            self.tutorial_hizo(ui, crate::tutorial::Hizo::Boveda);
            self.banquero_dice(ui, &msg);
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
            self.enviar_oro_banco(ui);
        } else {
            self.banquero_dice(ui, "No tenés esa cantidad.");
        }
        Ok(())
    }
}
