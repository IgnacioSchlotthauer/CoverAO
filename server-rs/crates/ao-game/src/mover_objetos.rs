//! D-427: acomodar el inventario y la bóveda arrastrando objetos en el cliente nuevo
//! ([`ao_protocol::PaqueteExtraCliente::MoverObjeto`]).
//!
//! El VB6 de CoverAO no lo tiene (las versiones de AO posteriores lo llaman `MoverItem` /
//! `DragInventory`). Se intercambian las dos casillas: si la de destino está vacía es mover. Lo
//! equipado sigue equipado (los `*EqpSlot` del inventario apuntan a la casilla nueva) y se
//! mandan las dos casillas al cliente. Como el orden vive en `Invent.Object` / `BancoInvent`,
//! se guarda en el charfile como siempre.
//!
//! No se acomoda el inventario comerciando con otro usuario ni con un comerciante (las casillas
//! ofrecidas o elegidas cambiarían de lugar); con la bóveda abierta sí. La bóveda sólo se
//! acomoda con la bóveda abierta (frente al banquero).

use ao_data::consts::{npc_type, INVENTARIO_SLOTS_TOTAL};
use ao_protocol::extra::lugar_objeto;
use ao_protocol::PaqueteExtraCliente;
use vb6compat::VbResult;

use crate::send::font;
use crate::user::Inventario;
use crate::world::World;

/// Cambia las referencias a la casilla `a` por `b` y las de `b` por `a` (1..).
fn cambiar(slot: &mut u8, a: u8, b: u8) {
    if *slot == a {
        *slot = b;
    } else if *slot == b {
        *slot = a;
    }
}

/// Intercambia las casillas físicas `a` y `b` (1..=`INVENTARIO_SLOTS_TOTAL`, D-439) del
/// inventario, con lo equipado.
pub fn intercambiar_inventario(inv: &mut Inventario, a: u8, b: u8) {
    if a == b || !(1..=INVENTARIO_SLOTS_TOTAL).contains(&a) || !(1..=INVENTARIO_SLOTS_TOTAL).contains(&b) {
        return;
    }
    inv.object.swap(a as usize - 1, b as usize - 1);
    for s in [
        &mut inv.weapon_eqp_slot,
        &mut inv.nudi_eqp_slot,
        &mut inv.armour_eqp_slot,
        &mut inv.escudo_eqp_slot,
        &mut inv.casco_eqp_slot,
        &mut inv.municion_eqp_slot,
        &mut inv.montura_slot,
        &mut inv.anillo_eqp_slot,
        &mut inv.barco_slot,
    ] {
        cambiar(s, a, b);
    }
}

impl World {
    /// ¿Tiene la bóveda abierta (comerciando con un banquero, no con un usuario)?
    fn boveda_abierta(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        if !u.flags.comerciando || u.com_usu.dest_usu > 0 {
            return false;
        }
        let tn = u.flags.target_npc;
        tn > 0 && self.npc(tn as i32).is_ok_and(|n| n.npc_type == npc_type::BANQUERO as i32)
    }

    /// Atiende [`PaqueteExtraCliente::MoverObjeto`]. Pedidos fuera de rango se ignoran.
    pub fn mover_objeto(&mut self, ui: i16, lugar: u8, desde: u8, hasta: u8) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if !self.opts.mover_objetos
            || u.cliente_nuevo_version < PaqueteExtraCliente::VERSION_MOVER_OBJETO
            || !u.flags.user_logged
            || (desde == hasta && lugar != lugar_objeto::PESTANIA_BOVEDA)
        {
            return Ok(());
        }
        match lugar {
            lugar_objeto::INVENTARIO => {
                if !u.invent.valido(desde as i32) || !u.invent.valido(hasta as i32) {
                    return Ok(());
                }
                if u.flags.comerciando && !self.boveda_abierta(ui) {
                    self.write_console_msg(1, ui, "No podés acomodar el inventario mientras comerciás.", font::INFO);
                    // El cliente ya las movió: se las devuelve como estaban.
                    self.write_change_inventory_slot(ui, desde);
                    self.write_change_inventory_slot(ui, hasta);
                    return Ok(());
                }
                // D-439: entre el inventario y una ranura de equipo es equipar o desequipar.
                if self.mover_con_ranuras(ui, desde, hasta)? {
                    return Ok(());
                }
                let u = &mut self.users[ui as usize];
                intercambiar_inventario(&mut u.invent, desde, hasta);
                let f = &mut u.flags;
                if f.target_obj_inv_slot == desde as i16 {
                    f.target_obj_inv_slot = hasta as i16;
                } else if f.target_obj_inv_slot == hasta as i16 {
                    f.target_obj_inv_slot = desde as i16;
                }
                self.write_change_inventory_slot(ui, desde);
                self.write_change_inventory_slot(ui, hasta);
            }
            lugar_objeto::BOVEDA => {
                let lugares = 1..=self.users[ui as usize].banco_invent.max_slots;
                if !lugares.contains(&desde) || !lugares.contains(&hasta) {
                    return Ok(());
                }
                if !self.boveda_abierta(ui) {
                    return Ok(());
                }
                self.users[ui as usize].banco_invent.object.swap(desde as usize - 1, hasta as usize - 1);
                self.write_change_bank_slot(ui, desde)?;
                self.write_change_bank_slot(ui, hasta)?;
            }
            lugar_objeto::PESTANIA_BOVEDA if self.boveda_abierta(ui) => {
                self.users[ui as usize].boveda_pestania = Some(desde);
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::user::UserObj;

    #[test]
    fn intercambia_con_lo_equipado() {
        let mut inv = Inventario::default();
        inv.object[0] = UserObj { obj_index: 10, amount: 1, equipped: 1, prob_tirar: 0 };
        inv.object[4] = UserObj { obj_index: 20, amount: 5, equipped: 0, prob_tirar: 0 };
        inv.weapon_eqp_slot = 1;
        inv.armour_eqp_slot = 5;
        inv.casco_eqp_slot = 7;
        intercambiar_inventario(&mut inv, 1, 5);
        assert_eq!(inv.object[4].obj_index, 10);
        assert_eq!(inv.object[4].equipped, 1);
        assert_eq!(inv.object[0].obj_index, 20);
        assert_eq!(inv.weapon_eqp_slot, 5);
        assert_eq!(inv.armour_eqp_slot, 1);
        assert_eq!(inv.casco_eqp_slot, 7);
        // A una casilla vacía: mover.
        let ult = ao_data::consts::MAX_INVENTORY_SLOTS;
        intercambiar_inventario(&mut inv, 5, ult);
        assert_eq!(inv.object[ult as usize - 1].obj_index, 10);
        assert_eq!(inv.object[4].obj_index, 0);
        assert_eq!(inv.weapon_eqp_slot, ult);
        // Fuera de rango: nada.
        let antes = inv.clone();
        intercambiar_inventario(&mut inv, 0, 3);
        intercambiar_inventario(&mut inv, 3, INVENTARIO_SLOTS_TOTAL + 1);
        assert_eq!(inv, antes);
    }
}
