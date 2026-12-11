//! modNuevoTimer.bas: intervalos por acción del usuario, medidos con `GetTickCount`.

use crate::send::{font, SendTarget};
use crate::world::World;
use ao_protocol::ServerPacket;

impl World {
    /// `IntervaloPermiteLanzarSpell` (modNuevoTimer.bas:39).
    pub fn intervalo_permite_lanzar_spell(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.data.server_ini.intervalos.intervalo_user_puede_castear;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_lanzar_spell) >= iv {
            if actualizar {
                c.timer_lanzar_spell = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteAtacar` (modNuevoTimer.bas:55).
    pub fn intervalo_permite_atacar(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.data.server_ini.intervalos.intervalo_user_puede_atacar;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_puede_atacar) >= iv {
            if actualizar {
                c.timer_puede_atacar = t;
                c.timer_golpe_usar = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteGolpeUsar` (modNuevoTimer.bas:71).
    pub fn intervalo_permite_golpe_usar(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.data.server_ini.intervalos.intervalo_golpe_usar;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_golpe_usar) >= iv {
            if actualizar {
                c.timer_golpe_usar = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteMagiaGolpe` (modNuevoTimer.bas:92).
    pub fn intervalo_permite_magia_golpe(&mut self, ui: i16, actualizar: bool) -> bool {
        let iv = self.data.server_ini.intervalos.intervalo_magia_golpe;
        {
            let c = &self.users[ui as usize].counters;
            if c.timer_magia_golpe > c.timer_lanzar_spell {
                return false;
            }
        }
        let t = self.tactual();
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_lanzar_spell) >= iv {
            if actualizar {
                c.timer_magia_golpe = t;
                c.timer_puede_atacar = t;
                c.timer_golpe_usar = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteGolpeMagia` (modNuevoTimer.bas:113).
    pub fn intervalo_permite_golpe_magia(&mut self, ui: i16, actualizar: bool) -> bool {
        let iv = self.data.server_ini.intervalos.intervalo_golpe_magia;
        {
            let c = &self.users[ui as usize].counters;
            if c.timer_golpe_magia > c.timer_puede_atacar {
                return false;
            }
        }
        let t = self.tactual();
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_puede_atacar) >= iv {
            if actualizar {
                c.timer_golpe_magia = t;
                c.timer_lanzar_spell = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteTrabajar` (modNuevoTimer.bas:148).
    pub fn intervalo_permite_trabajar(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self
            .data
            .server_ini
            .intervalos
            .intervalo_user_puede_trabajar;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_puede_trabajar) >= iv {
            if actualizar {
                c.timer_puede_trabajar = t;
            }
            true
        } else {
            false
        }
    }

    /// `IntervaloPermiteUsar` (modNuevoTimer.bas:162). Al 20.º intento fallido seguido
    /// cierra la conexión (y el handler que lo llamó sigue sobre el slot ya reseteado, como en
    /// el VB6).
    pub fn intervalo_permite_usar(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.data.server_ini.intervalos.intervalo_user_puede_usar;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_usar) >= iv {
            if actualizar {
                c.timer_usar = t;
                c.failed_usage_attempts = 0;
            }
            true
        } else {
            c.failed_usage_attempts += 1;
            if c.failed_usage_attempts == 20 {
                let name = self.users[ui as usize].name.clone();
                self.send_data(
                    SendTarget::ToAdmins,
                    0,
                    &ServerPacket::ConsoleMsg {
                        chat: format!(
                            "{name} kicked by the server por posible modificación de intervalos."
                        ),
                        console: 1,
                        font_index: font::FIGHT,
                    },
                );
                self.close_socket(ui, true);
            }
            false
        }
    }

    /// `IntervaloPermiteUsarArcos` (modNuevoTimer.bas:187).
    pub fn intervalo_permite_usar_arcos(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.data.server_ini.intervalos.intervalo_flechas_cazadores;
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_puede_usar_arco) >= iv {
            if actualizar {
                c.timer_puede_usar_arco = t;
            }
            true
        } else {
            false
        }
    }
}
