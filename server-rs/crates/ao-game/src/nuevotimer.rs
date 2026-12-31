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

/// Lo que puede adelantarse una poción por la demora variable de la red (D-457).
const TOLERANCIA_POCION: i32 = 60;

/// D-570: lo que puede adelantarse un golpe, un hechizo o una flecha del cliente nuevo.
const TOLERANCIA_ATAQUE: i32 = 120;

/// D-570: ¿ya pasó `iv` desde `antes`? Devuelve la hora que hay que anotar. El cliente nuevo manda
/// cada golpe justo cuando le toca, y la red a veces acerca dos: el que llega un poco antes se
/// acepta, pero la cuenta sigue desde cuando le tocaba, así que el ritmo nunca pasa de uno cada `iv`.
/// Antes se descartaba en silencio y había que esperar y volver a apretar.
fn a_tiempo(antes: i32, t: i32, iv: i32, nuevo: bool) -> Option<i32> {
    let pasaron = t.wrapping_sub(antes);
    if pasaron >= iv {
        Some(t)
    } else if nuevo && pasaron >= iv - TOLERANCIA_ATAQUE.min(iv / 4) {
        Some(antes.wrapping_add(iv))
    } else {
        None
    }
}

/// Intervalo `base` para una clase con velocidad `vel` (D-457): `base / vel`; sin la clave (0)
/// queda igual. Se limita a la mitad y al doble por si el dato está mal.
fn con_velocidad(base: i32, vel: f64) -> i32 {
    if vel <= 0.0 || base <= 0 {
        return base;
    }
    (base as f64 / vel.clamp(0.5, 2.0)).round() as i32
}

impl World {
    fn velocidades(&self, ui: i16) -> (f64, f64, f64) {
        let clase = self.users[ui as usize].clase;
        if clase <= 0 || clase as usize > self.data.balance.mod_clase.len() {
            return (0.0, 0.0, 0.0);
        }
        let m = self.data.balance.mod_clase(clase as u8);
        let arma = self.velocidad_del_arma(ui); // D-644
        // Sin dato (0) la clase va a la velocidad común.
        let por = |clase: f64, arma: f64| if arma == 1.0 { clase } else { if clase > 0.0 { clase * arma } else { arma } };
        (por(m.vel_golpe, arma.0), por(m.vel_hechizo, arma.1), por(m.vel_flechas, arma.2))
    }

    /// Golpe, hechizo y flechas sin contar la clase: los de `Server.ini` o, en el battle, los de
    /// `[RITMO]` de `Battle.dat` (D-570).
    fn ritmo(&self) -> [i32; 3] {
        let iv = &self.data.server_ini.intervalos;
        match &self.battle {
            Some(b) => b.datos.ritmo,
            None => [iv.intervalo_user_puede_atacar, iv.intervalo_user_puede_castear, iv.intervalo_flechas_cazadores],
        }
    }

    /// `IntervaloUserPuedeAtacar` para la clase de `ui` (D-457).
    pub fn ms_golpe(&self, ui: i16) -> i32 {
        con_velocidad(self.ritmo()[0], self.velocidades(ui).0)
    }

    /// `IntervaloLanzaHechizo` para la clase de `ui` (D-457).
    pub fn ms_hechizo(&self, ui: i16) -> i32 {
        con_velocidad(self.ritmo()[1], self.velocidades(ui).1)
    }

    /// `IntervaloFlechasCazadores` para la clase de `ui` (D-457).
    pub fn ms_flechas(&self, ui: i16) -> i32 {
        con_velocidad(self.ritmo()[2], self.velocidades(ui).2)
    }

    /// D-457: le dice al cliente nuevo cada cuánto puede pegar, lanzar, tirar flechas y tomar
    /// pociones (al entrar y si cambia de clase).
    pub fn enviar_intervalos(&mut self, ui: i16) {
        self.users[ui as usize].velocidad_enviada = self.velocidad_del_arma(ui);
        let iv = &self.data.server_ini.intervalos;
        let combo = if self.opts.combo_estricto {
            intervalo_combo(iv.intervalo_golpe_magia).max(intervalo_combo(iv.intervalo_magia_golpe))
        } else {
            0
        };
        let pociones = iv.intervalo_pociones;
        let ms = |v: i32| v.clamp(0, i16::MAX as i32) as i16;
        let p = ao_protocol::PaqueteExtra::Intervalos {
            golpe: ms(self.ms_golpe(ui)),
            hechizo: ms(self.ms_hechizo(ui)),
            flechas: ms(self.ms_flechas(ui)),
            combo: ms(combo),
            pociones: ms(pociones),
        };
        let u = &self.users[ui as usize];
        if u.cliente_nuevo && u.cliente_nuevo_version >= p.version_minima() {
            self.write_raw(ui, &p.bytes());
        }
    }

    /// D-280 (`combo_estricto`): ¿puede pegar? Hacen falta las dos cosas: el intervalo de golpe
    /// desde el último golpe y el de combo (`IntervaloMagiaGolpe`) desde el último hechizo. El
    /// VB6 (y V0.9) dejan pegar con sólo el combo (`IntervaloPermiteMagiaGolpe` pisa el
    /// intervalo de golpe), así que alternando golpe y hechizo ninguno de los dos esperaba su
    /// propio intervalo; con `IntervaloMagiaGolpe=0` (el `Server.ini` de CoverAO) era sin
    /// espera alguna.
    pub fn intervalo_permite_golpe_combo(&mut self, ui: i16) -> bool {
        let t = self.tactual();
        let iv = &self.data.server_ini.intervalos;
        let (atacar, combo) = (self.ms_golpe(ui), intervalo_combo(iv.intervalo_magia_golpe));
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        match a_tiempo(c.timer_puede_atacar, t, atacar, nuevo) {
            Some(h) if a_tiempo(c.timer_lanzar_spell, t, combo, nuevo).is_some() => {
                c.timer_puede_atacar = h;
                c.timer_golpe_usar = t;
                c.timer_magia_golpe = t;
                true
            }
            _ => false,
        }
    }

    /// D-280 (`combo_estricto`): ¿puede lanzar un hechizo? El intervalo de hechizos desde el
    /// último hechizo y el de combo (`IntervaloGolpeMagia`) desde el último golpe.
    pub fn intervalo_permite_hechizo_combo(&mut self, ui: i16) -> bool {
        let t = self.tactual();
        let iv = &self.data.server_ini.intervalos;
        let (castear, combo) = (self.ms_hechizo(ui), intervalo_combo(iv.intervalo_golpe_magia));
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        match a_tiempo(c.timer_lanzar_spell, t, castear, nuevo) {
            Some(h) if a_tiempo(c.timer_puede_atacar, t, combo, nuevo).is_some() => {
                c.timer_lanzar_spell = h;
                c.timer_golpe_magia = t;
                true
            }
            _ => false,
        }
    }

    /// `IntervaloPermiteLanzarSpell` (modNuevoTimer.bas:39).
    pub fn intervalo_permite_lanzar_spell(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.ms_hechizo(ui);
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        let hora = a_tiempo(c.timer_lanzar_spell, t, iv, nuevo);
        if let Some(h) = hora.filter(|_| actualizar) {
            c.timer_lanzar_spell = h;
        }
        hora.is_some()
    }

    /// `IntervaloPermiteAtacar` (modNuevoTimer.bas:55).
    pub fn intervalo_permite_atacar(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.ms_golpe(ui);
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        let hora = a_tiempo(c.timer_puede_atacar, t, iv, nuevo);
        if let Some(h) = hora.filter(|_| actualizar) {
            c.timer_puede_atacar = h;
            c.timer_golpe_usar = t;
        }
        hora.is_some()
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

    /// D-361: `IntervaloPociones` de `Server.ini` (una poción cada 250 ms, D-457). La
    /// poción adelantada se ignora sin aviso y sin contar para la expulsión de
    /// `intervalo_permite_usar` (el cliente VB6 deja usar cada 125 ms con doble clic).
    pub fn intervalo_permite_pocion(&mut self, ui: i16) -> bool {
        let iv = self.data.server_ini.intervalos.intervalo_pociones;
        if iv <= 0 {
            return true;
        }
        let t = self.tactual();
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        let pasaron = t.wrapping_sub(c.timer_pocion);
        if c.timer_pocion != 0 && pasaron < iv {
            // D-457: el cliente nuevo ya las manda espaciadas; si la red junta dos, la que llega
            // un poco antes se acepta pero la cuenta sigue desde cuando le tocaba (el ritmo
            // nunca pasa de una cada `iv`).
            if !nuevo || pasaron < iv - TOLERANCIA_POCION.min(iv / 3) {
                return false;
            }
            c.timer_pocion = c.timer_pocion.wrapping_add(iv);
            return true;
        }
        c.timer_pocion = t;
        true
    }

    /// `IntervaloPermiteUsarArcos` (modNuevoTimer.bas:187).
    pub fn intervalo_permite_usar_arcos(&mut self, ui: i16, actualizar: bool) -> bool {
        let t = self.tactual();
        let iv = self.ms_flechas(ui);
        let nuevo = self.users[ui as usize].cliente_nuevo;
        let c = &mut self.users[ui as usize].counters;
        let hora = a_tiempo(c.timer_puede_usar_arco, t, iv, nuevo);
        if let Some(h) = hora.filter(|_| actualizar) {
            c.timer_puede_usar_arco = h;
        }
        hora.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::a_tiempo;

    #[test]
    fn el_adelantado_no_gana_ritmo() {
        // El `.exe` viejo, exacto como el VB6.
        assert_eq!(a_tiempo(1000, 2399, 1400, false), None);
        assert_eq!(a_tiempo(1000, 2400, 1400, false), Some(2400));
        // El nuevo se adelanta hasta 120 ms, y la cuenta sigue desde cuando le tocaba.
        assert_eq!(a_tiempo(1000, 2279, 1400, true), None);
        assert_eq!(a_tiempo(1000, 2280, 1400, true), Some(2400));
        assert_eq!(a_tiempo(1000, 5000, 1400, true), Some(5000));
        // Un combo corto, un cuarto como mucho.
        assert_eq!(a_tiempo(1000, 1299, 400, true), None);
        assert_eq!(a_tiempo(1000, 1300, 400, true), Some(1400));
        // Mandando siempre lo antes posible salen los mismos golpes que sin adelanto.
        let (mut hora, mut golpes) = (0, 0);
        for t in 0..140_000 {
            if let Some(h) = a_tiempo(hora, t, 1400, true) {
                (hora, golpes) = (h, golpes + 1);
            }
        }
        assert_eq!(golpes, 100);
    }
}
