//! D-597 (P-257): cómo se le avisa a cada cliente que un hechizo se ve.
//!
//! El VB6 manda `CreateFX` y `CharParticleCreate` sobre el que lo recibe, y muchos hechizos comparten el mismo efecto o
//! no tienen. Al cliente nuevo (saludo [`VERSION_CONJURO`] o más) se le manda en su lugar un `PaqueteExtra::Conjuro` con
//! el número del hechizo, quién lo lanza y quién lo recibe, y él decide cómo se ve (`ao-client/src/conjuros.rs`). Es
//! sólo el dibujo: ni el daño ni los tiempos cambian. El `.exe` viejo recibe los mismos bytes que antes, y con
//! `[compat] conjuros = false`, todos.

use crate::send::{encode, Datos, SendTarget};
use crate::world::World;
use ao_data::spells::Hechizo;
use ao_protocol::extra::VERSION_CONJURO;
use ao_protocol::{PaqueteExtra, ServerPacket};

impl World {
    /// El CharIndex del que lanza un hechizo, para que se vea de dónde sale. 0 si está escondido: no lo tiene que
    /// delatar.
    pub(crate) fn char_que_lanza(&self, ui: i16) -> i16 {
        let u = &self.users[ui as usize];
        let f = &u.flags;
        if f.invisible == 1 || f.oculto == 1 || f.admin_invisible == 1 {
            0
        } else {
            u.ch.char_index
        }
    }

    /// El FX del hechizo sobre `hacia` (o el hechizo entero, al cliente nuevo).
    pub(crate) fn conjuro_fx(&mut self, route: SendTarget, idx: i16, (desde, hacia): (i16, i16), sp: &Hechizo) {
        let viejo = if sp.fx_grh != 0 {
            encode(&ServerPacket::CreateFX { char_index: hacia, fx: sp.fx_grh, fx_loops: sp.loops as i16 })
        } else {
            Vec::new()
        };
        if !self.opts.conjuros {
            self.send_datos(route, idx, Datos::Todos(&viejo));
            return;
        }
        let nuevo = PaqueteExtra::Conjuro {
            hechizo: sp.numero,
            desde,
            hacia,
            fx: sp.fx_grh,
            vueltas: sp.loops as i16,
            particula: sp.particle,
        }
        .bytes();
        self.send_datos(route, idx, Datos::PorVersion { version: VERSION_CONJURO, nuevo: &nuevo, viejo: &viejo });
    }

    /// La partícula del hechizo sobre `hacia`: al cliente nuevo ya le llegó con [`Self::conjuro_fx`].
    pub(crate) fn conjuro_particula(&mut self, route: SendTarget, idx: i16, hacia: i16, sp: &Hechizo) {
        if sp.particle == 0 {
            return;
        }
        let viejo = encode(&ServerPacket::CharParticleCreate { particle: sp.particle, char_index: hacia });
        let datos = if self.opts.conjuros {
            Datos::PorVersion { version: VERSION_CONJURO, nuevo: &[], viejo: &viejo }
        } else {
            Datos::Todos(&viejo)
        };
        self.send_datos(route, idx, datos);
    }

    /// Un hechizo que no le cae a nadie (invocar, detectar): el VB6 no muestra nada; el cliente nuevo, el efecto
    /// alrededor del que lo lanza, si tiene uno propio.
    pub(crate) fn conjuro_en_el_lugar(&mut self, ui: i16, sp: &Hechizo) {
        let hacia = self.char_que_lanza(ui);
        if !self.opts.conjuros || hacia == 0 {
            return;
        }
        let nuevo = PaqueteExtra::Conjuro { hechizo: sp.numero, desde: 0, hacia, fx: 0, vueltas: 0, particula: 0 }.bytes();
        self.send_datos(SendTarget::ToPCArea, ui, Datos::PorVersion { version: VERSION_CONJURO, nuevo: &nuevo, viejo: &[] });
    }
}
