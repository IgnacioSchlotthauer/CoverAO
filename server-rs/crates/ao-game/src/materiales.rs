//! D-542 (`[compat] fabricar_con_boveda`, P-174, pedido del dueño): "A futuro me gustaría que para
//! estas cosas se contemple lo que hay en la bóveda".
//!
//! En una ciudad que atiende al personaje, herrería, carpintería, alquimia y sastrería usan primero
//! los materiales del inventario y completan con los de la bóveda. Afuera cuenta sólo lo que se lleva
//! encima (si no, un druida haría pociones con la bóveda en medio de un dungeon). Sólo con un cliente
//! que muestra cuánto sale de la bóveda ([`PaqueteExtra::MaterialesBoveda`]).

use ao_protocol::extra::{PaqueteExtra, VERSION_MATERIALES_BOVEDA};
use vb6compat::error::VbResult;

use crate::oficios::items;
use crate::oficios_v09::items as items_v09;
use crate::world::World;

/// Lo que gastan los oficios.
const MATERIALES: [i16; 8] = [
    items::LINGOTE_HIERRO,
    items::LINGOTE_PLATA,
    items::LINGOTE_ORO,
    items::LENA,
    items_v09::RAIZ,
    items_v09::PIEL_LOBO,
    items_v09::PIEL_OSO_PARDO,
    items_v09::PIEL_OSO_POLAR,
];

impl World {
    /// ¿Cuenta la bóveda para fabricar, donde está `ui`?
    fn boveda_a_mano(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        self.opts.fabricar_con_boveda
            && u.cliente_nuevo
            && u.cliente_nuevo_version >= VERSION_MATERIALES_BOVEDA
            && self.ciudad_faccion(u.pos.map).is_some_and(|c| c.segura)
            && self.enemigo_de_ciudad(ui, u.pos.map).is_none()
    }

    fn cuantos_en_inventario(&self, ui: i16, obj: i16) -> i32 {
        let inv = &self.users[ui as usize].invent;
        inv.slots_activos().into_iter().map(|s| inv.object[s as usize - 1]).filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
    }

    /// Cuántos de `obj` suma la bóveda (0 si acá no cuenta).
    fn cuantos_en_boveda(&self, ui: i16, obj: i16) -> i32 {
        if !self.boveda_a_mano(ui) {
            return 0;
        }
        let b = &self.users[ui as usize].banco_invent;
        b.object.iter().filter(|o| o.obj_index == obj && o.amount > 0).map(|o| o.amount as i32).sum()
    }

    /// `TieneObjetos` para fabricar: el inventario y, si cuenta, la bóveda.
    pub(crate) fn tiene_materiales(&self, obj: i16, cant: i16, ui: i16) -> bool {
        cant as i32 <= self.cuantos_en_inventario(ui, obj) + self.cuantos_en_boveda(ui, obj)
    }

    /// `QuitarObjetos` para fabricar: primero lo de encima y lo que falte, de la bóveda.
    pub(crate) fn gastar_materiales(&mut self, obj: i16, cant: i16, ui: i16) -> VbResult<()> {
        let encima = self.cuantos_en_inventario(ui, obj).min(cant as i32) as i16;
        if encima > 0 {
            self.quitar_objetos(obj, encima, ui)?;
        }
        let mut faltan = cant - encima;
        if faltan <= 0 || !self.boveda_a_mano(ui) {
            return Ok(());
        }
        for i in 0..self.users[ui as usize].banco_invent.object.len() {
            let o = self.users[ui as usize].banco_invent.object[i];
            if o.obj_index != obj || o.amount <= 0 {
                continue;
            }
            let saca = faltan.min(o.amount);
            self.quitar_banco_inv_item(ui, i as u8 + 1, saca)?;
            faltan -= saca;
            if faltan == 0 {
                break;
            }
        }
        self.enviar_materiales_boveda(ui);
        Ok(())
    }

    /// Le dice al cliente cuánto suma la bóveda: al abrir una ventana de fabricar y cada vez que se
    /// gasta algo de ahí. Fuera de una ciudad va vacío.
    pub(crate) fn enviar_materiales_boveda(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_MATERIALES_BOVEDA {
            return;
        }
        let objetos = MATERIALES.iter().map(|&o| (o, self.cuantos_en_boveda(ui, o))).filter(|x| x.1 > 0).collect();
        self.write_raw(ui, &PaqueteExtra::MaterialesBoveda { objetos }.bytes());
    }
}
