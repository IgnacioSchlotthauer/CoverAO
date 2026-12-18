//! modNuevoTimer.bas: intervalos por acción del usuario, medidos con `GetTickCount`.

use crate::send::{font, SendTarget};
use crate::world::World;
use ao_protocol::ServerPacket;

/// D-280: intervalo de combo golpe→hechizo y hechizo→golpe de CoverAO V0.9 (`Server.ini`
/// `IntervaloMagiaGolpe=400`, `IntervaloGolpeMagia=400`). Se usa cuando el `Server.ini` trae 0.
pub const INTERVALO_COMBO_V09: i32 = 400;

fn intervalo_combo(v: i32) -> i32 {
    if v > 0 {
        v
    } else {
        INTERVALO_COMBO_V09
    }
}

impl World {
    /// D-280 (`combo_estricto`): ¿puede pegar? Hacen falta las dos cosas: el intervalo de golpe
    /// desde el último golpe y el de combo (`IntervaloMagiaGolpe`) desde el último hechizo. El
    /// VB6 (y V0.9) dejan pegar con sólo el combo (`IntervaloPermiteMagiaGolpe` pisa el
    /// intervalo de golpe), así que alternando golpe y hechizo ninguno de los dos esperaba su
    /// propio intervalo; con `IntervaloMagiaGolpe=0` (el `Server.ini` de CoverAO) era sin
    /// espera alguna.
    pub fn intervalo_permite_golpe_combo(&mut self, ui: i16) -> bool {
        let t = self.tactual();
        let iv = &self.data.server_ini.intervalos;
        let (atacar, combo) = (iv.intervalo_user_puede_atacar, intervalo_combo(iv.intervalo_magia_golpe));
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_puede_atacar) >= atacar
            && t.wrapping_sub(c.timer_lanzar_spell) >= combo
        {
            c.timer_puede_atacar = t;
            c.timer_golpe_usar = t;
            c.timer_magia_golpe = t;
            true
        } else {
            false
        }
    }

    /// D-280 (`combo_estricto`): ¿puede lanzar un hechizo? El intervalo de hechizos desde el
    /// último hechizo y el de combo (`IntervaloGolpeMagia`) desde el último golpe.
    pub fn intervalo_permite_hechizo_combo(&mut self, ui: i16) -> bool {
        let t = self.tactual();
        let iv = &self.data.server_ini.intervalos;
        let (castear, combo) = (iv.intervalo_user_puede_castear, intervalo_combo(iv.intervalo_golpe_magia));
        let c = &mut self.users[ui as usize].counters;
        if t.wrapping_sub(c.timer_lanzar_spell) >= castear
            && t.wrapping_sub(c.timer_puede_atacar) >= combo
        {
            c.timer_lanzar_spell = t;
            c.timer_golpe_magia = t;
            true
        } else {
            false
        }
    }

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
            c.failed_usage_attempts = c.failed_usage_attempts.saturating_add(1);
            // D-341: el cliente nuevo no se echa (auto-usar de pociones, lag que junta usos):
            // el uso adelantado sólo se ignora.
            let perdonar = self.opts.usar_sin_expulsar && self.users[ui as usize].cliente_nuevo;
            let c = &mut self.users[ui as usize].counters;
            if c.failed_usage_attempts == 20 && !perdonar {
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

    /// D-361: `IntervaloPociones` de `Server.ini` (una poción cada 500 ms en producción). La
    /// poción adelantada se ignora sin aviso y sin contar para la expulsión de
    /// `intervalo_permite_usar` (el cliente VB6 deja usar cada 125 ms con doble clic).
    pub fn intervalo_permite_pocion(&mut self, ui: i16) -> bool {
        let iv = self.data.server_ini.intervalos.intervalo_pociones;
        if iv <= 0 {
            return true;
        }
        let t = self.tactual();
        let c = &mut self.users[ui as usize].counters;
        if c.timer_pocion != 0 && t.wrapping_sub(c.timer_pocion) < iv {
            return false;
        }
        c.timer_pocion = t;
        true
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
