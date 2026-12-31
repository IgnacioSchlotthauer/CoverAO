//! "Cabeza con precio" (D-494): el que llega a una racha larga queda marcado hasta que alguien lo
//! mate y cobre lo de cortarle la racha. La marca se ve sobre el personaje en el cliente nuevo.

use crate::send::{Datos, SendTarget};
use crate::world::World;
use ao_data::battle::TablaMonedas;
use ao_protocol::extra::VERSION_BATTLE_MARCA;
use ao_protocol::PaqueteExtra;

/// Monedas que cobra, además de la muerte, el que corta una racha de `racha`.
pub fn por_cortar(t: &TablaMonedas, racha: i32) -> i32 {
    if racha < t.cortar_racha_desde {
        return 0;
    }
    racha.saturating_mul(t.cortar_racha_por_muerte).min(t.cortar_racha_tope)
}

/// Lo mismo si la cabeza ya tiene precio; 0 si no está marcado.
pub fn precio(t: &TablaMonedas, racha: i32) -> i32 {
    if racha >= t.cabeza_desde {
        por_cortar(t, racha)
    } else {
        0
    }
}

impl World {
    /// El precio de la cabeza de `ui` (0 = sin marca, y siempre 0 en el mundo).
    pub fn battle_precio(&self, ui: i16) -> i32 {
        let Some(b) = &self.battle else { return 0 };
        let racha = b.jugadores.get(&self.users[ui as usize].name.to_uppercase()).map_or(0, |j| j.racha);
        if self.es_gm(ui) {
            return 0;
        }
        precio(&b.datos.monedas, racha)
    }

    fn battle_paquete_marca(&self, ui: i16) -> Vec<u8> {
        let monedas = self.battle_precio(ui).clamp(0, i16::MAX as i32) as i16;
        PaqueteExtra::BattleMarca { char_index: self.users[ui as usize].ch.char_index, monedas }.bytes()
    }

    /// La marca de `ui` cambió: a los que lo ven.
    pub(crate) fn battle_avisar_marca(&mut self, ui: i16) {
        if !self.en_battle() || self.users[ui as usize].ch.char_index == 0 {
            return;
        }
        let b = self.battle_paquete_marca(ui);
        let datos = Datos::PorVersion { version: VERSION_BATTLE_MARCA, nuevo: &b, viejo: &[] };
        self.send_datos(SendTarget::ToPCArea, ui, datos);
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`: su marca, si tiene.
    pub(crate) fn battle_write_marca(&mut self, para: i16, ui: i16) {
        let v = &self.users[para as usize];
        if v.cliente_nuevo_version < VERSION_BATTLE_MARCA || self.battle_precio(ui) == 0 {
            return;
        }
        let b = self.battle_paquete_marca(ui);
        self.write_raw(para, &b);
    }
}
