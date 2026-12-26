//! La tienda de equipo por monedas (D-488): cada pieza sale lo que dice `[PRECIOS]` y se le
//! revende al intendente por una parte. El precio que ve el cliente es el `Valor` del objeto,
//! que en el battle es su precio en monedas.

use super::stats::Dato;
use crate::comercio::ModoComercio;
use crate::inv::Obj;
use crate::send::font;
use crate::world::World;
use ao_data::consts::obj_type as ot;
use ao_protocol::ServerPacket;
use vb6compat::num::long_to_byte;
use vb6compat::VbResult;

impl World {
    /// `Comercio` del battle. La tienda no se vacía ni se llena con lo que le venden.
    pub(crate) fn battle_comercio(
        &mut self,
        modo: ModoComercio,
        ui: i16,
        ni: i16,
        slot: i32,
        cantidad: i16,
    ) -> VbResult<()> {
        let rechazo = match modo {
            ModoComercio::Compra => self.battle_comprar(ui, ni, slot)?,
            ModoComercio::Venta => self.battle_vender(ui, slot, cantidad)?,
        };
        match rechazo {
            Some(m) => self.write_console_msg(1, ui, m, font::INFO),
            None => {
                self.update_user_inv(true, ui, 0)?;
                self.battle_mandar_barra(ui);
            }
        }
        self.enviar_npc_inv(ui, ni)?;
        self.write(ui, &ServerPacket::TradeOK);
        Ok(())
    }

    /// Una pieza por vez: no hay para qué llevar dos iguales. Devuelve por qué no se pudo.
    fn battle_comprar(&mut self, ui: i16, ni: i16, slot: i32) -> VbResult<Option<&'static str>> {
        let n = self.npc(ni as i32)?;
        if slot > n.invent.capacidad as i32 {
            return Ok(Some("Eso ya no está a la venta."));
        }
        let obj = n.invent.object[slot as usize - 1].obj_index;
        let Some(precio) = self.battle.as_ref().and_then(|b| b.datos.precio(obj)) else {
            return Ok(Some("Eso ya no está a la venta."));
        };
        if !self.battle_le_sirve(ui, obj)? {
            return Ok(Some("Tu personaje no puede usar eso."));
        }
        if self.users[ui as usize].stats.gld < precio {
            return Ok(Some("No te alcanzan las monedas."));
        }
        if !self.meter_item_en_inventario(ui, Obj { obj_index: obj, amount: 1 }) {
            // Ya avisó que no hay lugar.
            return Ok(None);
        }
        let nombre = self.obj(obj)?.name.clone();
        self.battle_mover_monedas(ui, -precio, &format!("compró {nombre} ({obj})"));
        self.battle_contar(ui, Dato::Gastadas, precio as i64);
        self.write_console_msg(1, ui, &format!("Compraste {nombre} por {precio} monedas."), font::INFO);
        Ok(None)
    }

    fn battle_vender(&mut self, ui: i16, slot: i32, cantidad: i16) -> VbResult<Option<&'static str>> {
        let o = *self.users[ui as usize].invent.slot(slot)?;
        if o.obj_index <= 0 || o.amount <= 0 {
            return Ok(None);
        }
        let Some(paga) = self.battle.as_ref().and_then(|b| b.datos.recompra(o.obj_index)) else {
            return Ok(Some("El intendente no compra eso."));
        };
        if o.equipped == 1 {
            return Ok(Some("Primero sacátelo: lo tenés puesto."));
        }
        let n = cantidad.min(o.amount);
        self.quitar_user_inv_item(ui, long_to_byte(slot)?, n)?;
        let nombre = self.obj(o.obj_index)?.name.clone();
        let total = paga.saturating_mul(n as i32);
        self.battle_mover_monedas(ui, total, &format!("vendió {n} {nombre} ({})", o.obj_index));
        self.write_console_msg(1, ui, &format!("El intendente te dio {total} monedas por {nombre}."), font::INFO);
        Ok(None)
    }

    /// ¿Se lo podría poner? Las monedas y el equipo no pasan de un personaje a otro, así que
    /// comprar algo que no sirve sería perderlas.
    fn battle_le_sirve(&self, ui: i16, obj: i16) -> VbResult<bool> {
        let d = self.obj(obj)?;
        let cuerpo = d.obj_type == ot::OT_ARMADURA && d.sub_tipo == 0;
        Ok(self.clase_puede_usar_item(ui, obj)
            && self.sexo_puede_usar_item(ui, obj)
            && self.faccion_puede_usar_item(ui, obj)?
            && (!cuerpo || self.check_raza_usa_ropa(ui, obj)))
    }

    /// Después de que un GM recarga objetos o NPCs: de nuevo los precios en monedas y los NPCs
    /// de la base.
    pub(crate) fn battle_reaplicar_datos(&mut self) {
        let Some(b) = &self.battle else { return };
        b.datos.poner_precios(&mut self.data.objs);
        match b.datos.npcs(&self.paths) {
            Ok(n) => self.data.npcs_dat = Some(n),
            Err(e) => tracing::error!("NPCs del battle: {e}"),
        }
    }

    /// Lo que el cliente muestra como precio de venta de un objeto del inventario.
    pub(crate) fn precio_de_venta(&self, obj: i16, valor: i32) -> f32 {
        match &self.battle {
            Some(b) => b.datos.recompra(obj).unwrap_or(0) as f32,
            None => crate::tcp::sale_price(valor),
        }
    }
}
