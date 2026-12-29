//! D-591: el efecto de fondo del arma. Sale de `Brillo=` de `obj.dat` y no del dibujo, así que se ve el del
//! arma de verdad aunque lleve un aspecto de la tienda encima. El `.exe` viejo sigue con el del dibujo.

use crate::send::{Datos, SendTarget};
use crate::world::World;
use ao_protocol::brillo::Brillo;
use ao_protocol::extra::VERSION_BRILLO;
use ao_protocol::PaqueteExtra;

/// `Anim` de no llevar nada en la mano (`NingunArma`).
const SIN_ARMA: i16 = 2;

impl World {
    /// El del arma o los nudillos de `ui`, mientras se los ve: ni muerto, ni en barca, ni montado, ni
    /// transformado.
    pub fn brillo_de(&self, ui: i16) -> Brillo {
        let u = &self.users[ui as usize];
        let f = &u.flags;
        if f.muerto != 0 || f.navegando != 0 || f.montando != 0 || f.metamorfosis != 0 {
            return Brillo::default();
        }
        [u.invent.weapon_eqp_obj_index, u.invent.nudi_eqp_index]
            .into_iter()
            .filter(|&oi| oi > 0)
            .filter_map(|oi| self.obj(oi).ok())
            // Los nudillos casi nunca tienen dibujo.
            .find(|o| o.weapon_anim <= SIN_ARMA || o.weapon_anim == u.ch.weapon_anim)
            .map_or(Brillo::default(), |o| o.brillo)
    }

    fn paquete_brillo(&self, ui: i16, brillo: Brillo) -> Vec<u8> {
        PaqueteExtra::Brillo { char_index: self.users[ui as usize].ch.char_index, brillo }.bytes()
    }

    /// Si cambió desde la última vez, avisa al área.
    pub(crate) fn brillo_revisar(&mut self, ui: i16) {
        let b = self.brillo_de(ui);
        let u = &mut self.users[ui as usize];
        if u.ch.char_index == 0 || std::mem::replace(&mut u.brillo_enviado, b) == b {
            return;
        }
        let p = self.paquete_brillo(ui, b);
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_BRILLO, nuevo: &p, viejo: &[] });
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`. También si no tiene: así el cliente no
    /// usa el del dibujo.
    pub(crate) fn write_brillo(&mut self, para: i16, ui: i16) {
        let v = &self.users[para as usize];
        if v.cliente_nuevo && v.cliente_nuevo_version >= VERSION_BRILLO {
            let p = self.paquete_brillo(ui, self.brillo_de(ui));
            self.write_raw(para, &p);
        }
    }
}
