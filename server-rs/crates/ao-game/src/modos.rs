//! D-606 (P-278): el modo combate y el seguro quedan como los dejó cada personaje. En el VB6 se entra siempre sin modo combate
//! y con el seguro puesto (sin él si es criminal). Van en `[MODOS]` del charfile, que el VB6 no lee. Sólo para el cliente nuevo:
//! el `.exe` viejo no tiene cómo enterarse de que entró en modo combate.

use crate::send::font;
use crate::world::World;
use ao_protocol::ServerPacket;
use vb6compat::ini::ProfileFile;

const SEC: &str = "MODOS";
/// Desde esta versión el cliente sigue el modo combate por los avisos del servidor.
const VERSION_MODOS: u8 = 40;
/// Los de siempre (Protocol.bas:1787). El cliente nuevo los usa para saber cómo quedó.
pub const ENTRA_COMBATE: &str = "Has pasado al modo combate.";
pub const SALE_COMBATE: &str = "Has salido del modo combate.";

impl World {
    fn recuerda_modos(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= VERSION_MODOS
    }

    /// Después de poner el seguro como en el VB6.
    pub(crate) fn modos_al_entrar(&mut self, ui: i16) {
        if !self.recuerda_modos(ui) {
            return;
        }
        let f = ProfileFile::load(&self.paths.charfile(&self.users[ui as usize].name));
        let seguro = f.get(SEC, "Seguro");
        if !seguro.is_empty() && (seguro != "0") != self.users[ui as usize].flags.seguro {
            let puesto = seguro != "0";
            self.users[ui as usize].flags.seguro = puesto;
            self.write(ui, if puesto { &ServerPacket::SafeModeOn } else { &ServerPacket::SafeModeOff });
        }
        if f.get(SEC, "Combate") == "1" {
            self.users[ui as usize].flags.modo_combate = true;
            self.write_console_msg(1, ui, ENTRA_COMBATE, font::INFO);
        }
    }

    /// Después de `SaveUser`.
    pub(crate) fn guardar_modos(&self, ui: i16, path: &std::path::Path) {
        if !self.recuerda_modos(ui) {
            return;
        }
        let fl = &self.users[ui as usize].flags;
        let mut f = ProfileFile::load(path);
        let ahora = [("Combate", fl.modo_combate), ("Seguro", fl.seguro)].map(|(k, v)| (k, if v { "1" } else { "0" }));
        if ahora.iter().all(|&(k, v)| f.get(SEC, k) == v) {
            return;
        }
        ahora.iter().for_each(|&(k, v)| f.set(SEC, k, Some(v)));
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudieron guardar los modos de {}: {e}", self.users[ui as usize].name);
        }
    }
}
