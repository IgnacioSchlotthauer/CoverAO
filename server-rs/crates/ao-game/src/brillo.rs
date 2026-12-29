//! D-591: el efecto de fondo del arma y (D-604) el del colgante. Salen de `Brillo=` de `obj.dat` y no del dibujo, así que
//! se ve el del arma de verdad aunque lleve un aspecto de la tienda encima. Se ven los dos a la vez y también montado y en
//! barca. El `.exe` viejo sigue con el del dibujo del arma.

use crate::send::{Datos, SendTarget};
use crate::world::World;
use ao_data::tienda::Efecto;
use ao_protocol::brillo::Brillo;
use ao_protocol::extra::{VERSION_BRILLO, VERSION_BRILLO_COLGANTE};
use ao_protocol::PaqueteExtra;

/// `Anim` de no llevar nada en la mano (`NingunArma`).
const SIN_ARMA: i16 = 2;
/// El de los colgantes de la tienda, según lo que hacen: son del color de lo que dan.
const DE_LA_TIENDA: [(Efecto, [u8; 3]); 4] = [
    (Efecto::Vida, [0xFF, 0x46, 0x46]),
    (Efecto::Mana, [0x4C, 0x8C, 0xFF]),
    (Efecto::Oro, [0xFF, 0xC2, 0x2E]),
    (Efecto::Botin, [0x5C, 0xD6, 0x5C]),
];
/// Nivel y dibujo de los de la tienda (el resplandor).
const NIVEL_TIENDA: u8 = 3;
const RESPLANDOR: i16 = 20152;

impl World {
    /// Muerto o transformado no se ve lo que lleva.
    fn se_ve_lo_puesto(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].flags;
        f.muerto == 0 && f.metamorfosis == 0
    }

    /// El del arma o los nudillos de `ui`.
    pub fn brillo_de(&self, ui: i16) -> Brillo {
        let u = &self.users[ui as usize];
        if !self.se_ve_lo_puesto(ui) {
            return Brillo::default();
        }
        // Montado y en barca el arma no se dibuja, pero la lleva (P-272).
        let sin_dibujo = u.flags.navegando != 0 || u.flags.montando != 0;
        [u.invent.weapon_eqp_obj_index, u.invent.nudi_eqp_index]
            .into_iter()
            .filter(|&oi| oi > 0)
            .filter_map(|oi| self.obj(oi).ok())
            // Los nudillos casi nunca tienen dibujo.
            .find(|o| sin_dibujo || o.weapon_anim <= SIN_ARMA || o.weapon_anim == u.ch.weapon_anim)
            .map_or(Brillo::default(), |o| o.brillo)
    }

    /// El del colgante, anillo, amuleto u orbe que lleva `ui`, o el de su colgante de la tienda si es mejor.
    pub fn brillo_colgante_de(&self, ui: i16) -> Brillo {
        if !self.se_ve_lo_puesto(ui) {
            return Brillo::default();
        }
        let puesto = self.users[ui as usize].invent.anillo_eqp_obj_index;
        let objeto = if puesto > 0 { self.obj(puesto).map_or(Brillo::default(), |o| o.brillo) } else { Brillo::default() };
        let comprado = DE_LA_TIENDA.into_iter().find(|&(e, _)| self.lleva_colgante(ui, e));
        match comprado {
            Some((_, rgb)) if objeto.nivel <= NIVEL_TIENDA => Brillo { nivel: NIVEL_TIENDA, figura: RESPLANDOR, rgb },
            _ => objeto,
        }
    }

    fn paquetes_de_brillo(&self, ui: i16, [arma, colgante]: [Brillo; 2]) -> [(u8, Vec<u8>); 2] {
        let char_index = self.users[ui as usize].ch.char_index;
        [
            (VERSION_BRILLO, PaqueteExtra::Brillo { char_index, brillo: arma }.bytes()),
            (VERSION_BRILLO_COLGANTE, PaqueteExtra::BrilloColgante { char_index, brillo: colgante }.bytes()),
        ]
    }

    /// Avisa al área los que cambiaron desde la última vez.
    pub(crate) fn brillo_revisar(&mut self, ui: i16) {
        if self.users[ui as usize].ch.char_index == 0 {
            return;
        }
        let ahora = [self.brillo_de(ui), self.brillo_colgante_de(ui)];
        let antes = std::mem::replace(&mut self.users[ui as usize].brillo_enviado, ahora);
        let paquetes = self.paquetes_de_brillo(ui, ahora);
        for (k, (version, p)) in paquetes.into_iter().enumerate() {
            if antes[k] != ahora[k] {
                self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version, nuevo: &p, viejo: &[] });
            }
        }
    }

    /// A `para`, que acaba de recibir el `CharacterCreate` de `ui`. El del arma va también si no tiene: así el cliente
    /// no usa el del dibujo.
    pub(crate) fn write_brillo(&mut self, para: i16, ui: i16) {
        let v = &self.users[para as usize];
        let version = if v.cliente_nuevo { v.cliente_nuevo_version } else { 0 };
        let brillos = [self.brillo_de(ui), self.brillo_colgante_de(ui)];
        for (k, (desde, p)) in self.paquetes_de_brillo(ui, brillos).into_iter().enumerate() {
            if version >= desde && (k == 0 || brillos[k].nivel > 0) {
                self.write_raw(para, &p);
            }
        }
    }
}
