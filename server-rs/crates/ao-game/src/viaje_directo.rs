//! D-438: "Viajar ya" en la ventana del pirata del puerto
//! ([`ao_protocol::PaqueteExtraCliente::ViajarDirecto`], sólo el cliente nuevo).
//!
//! Es comprar el pasaje y usarlo en el mismo paso, sin que pase por el inventario (anda con el
//! inventario lleno): se cobra lo mismo que en la ventana (`Valor / Descuento`, con el skill
//! Comercio), el pirata pierde uno de su stock y se hacen los mismos chequeos que al usar el
//! pasaje (`Case otPasajes` de `UseInvItem`, compartidos en
//! [`World::pasaje_permite_viajar`]). El cliente VB6 sigue comprando el pasaje y usándolo.

use crate::comercio::precio_compra;
use crate::inv::NPC_TRANSPORTADOR;
use crate::send::font;
use crate::world::World;
use ao_data::consts::{obj_type as ot, skill};
use ao_protocol::PaqueteExtraCliente;
use vb6compat::VbResult;

/// El mismo aviso que al usar un pasaje sin el pirata elegido.
const CLICK: &str = "Primero debes hacer clic sobre el pirata.";

impl World {
    /// Atiende [`PaqueteExtraCliente::ViajarDirecto`]: `slot` es la casilla (1..) del vendedor.
    pub fn viajar_directo(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if !self.opts.pasaje_viaje_directo
            || u.cliente_nuevo_version < PaqueteExtraCliente::VERSION_VIAJAR_DIRECTO
            || !u.flags.user_logged
            || slot == 0
        {
            return Ok(());
        }
        if u.flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        // Como `HandleCommerceBuy`: con la ventana del vendedor abierta.
        if !u.flags.comerciando || u.com_usu.dest_usu > 0 {
            self.write_console_msg(1, ui, "No estás comerciando", font::INFO);
            return Ok(());
        }
        let tn = u.flags.target_npc;
        if tn < 1 {
            return Ok(());
        }
        let n = self.npc(tn as i32)?;
        if n.npc_type != NPC_TRANSPORTADOR {
            self.write_console_msg(1, ui, CLICK, font::INFO);
            return Ok(());
        }
        let Some(&o) = n.invent.object.get(slot as usize - 1) else {
            return Ok(());
        };
        if o.obj_index <= 0 || o.amount <= 0 {
            return Ok(());
        }
        let obj = self.obj(o.obj_index)?.clone();
        if obj.obj_type != ot::OT_PASAJES {
            self.write_console_msg(1, ui, "Eso no es un pasaje.", font::INFO);
            return Ok(());
        }
        // Lo que `UseInvItem` pide antes de cualquier objeto.
        if obj.min_elv != 0 && obj.min_elv > self.users[ui as usize].stats.elv {
            let msg = format!("Debes ser nivel {} para poder utilizar este objeto.", obj.min_elv);
            self.write_console_msg(1, ui, &msg, font::INFO);
            return Ok(());
        }
        if obj.newbie == 1 && !self.es_newbie(ui) {
            self.write_console_msg(1, ui, "Solo los newbies pueden usar estos objetos.", font::INFO);
            return Ok(());
        }
        if !self.pasaje_permite_viajar(ui, o.obj_index, &obj)? {
            return Ok(());
        }
        // El precio de la compra (`Comercio`, Comercio.bas:80) de un pasaje.
        let precio = precio_compra(obj.valor, self.descuento_user(ui), 1)?;
        if self.users[ui as usize].stats.gld < precio {
            self.write_console_msg(1, ui, "No tienes suficiente dinero.", font::INFO);
            return Ok(());
        }
        self.users[ui as usize].stats.gld -= precio;
        self.quitar_npc_inv_item(tn, slot, 1)?;
        let nombre = self.users[ui as usize].name.clone();
        self.log_obj_comercio(o.obj_index, 1, &format!("{nombre} compró del NPC"))?;
        self.subir_skill(ui, skill::COMERCIAR)?;
        // Se cierra la ventana: el pirata queda en el otro puerto.
        self.handle_commerce_end(ui);
        self.viajar_con_pasaje(ui, &obj)?;
        self.write_update_user_stats(ui)
    }
}
