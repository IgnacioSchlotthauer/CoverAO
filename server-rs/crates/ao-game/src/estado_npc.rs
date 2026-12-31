//! D-454 (P-89): cuenta regresiva de la parálisis e inmovilización de las criaturas en el
//! cliente nuevo.
//!
//! La parálisis de un NPC se cuenta en tics de IA (`IntervaloNpcAI`): con el contador en `P`,
//! [`World::efecto_paralisis_npc`] la saca después de `P + 1` tics. Con `[compat]
//! timers_paralisis` el servidor le manda [`PaqueteExtra::EstadoNpc`] con lo que le queda en
//! milisegundos a los clientes nuevos (saludo [`VERSION_ESTADO_NPC`] o más) del área cuando la
//! criatura queda paralizada o inmovilizada (o se renueva), cuando se le termina antes
//! (remover parálisis; 0) y a quien la ve aparecer todavía paralizada. El cliente cuenta hacia
//! atrás solo y la saca al llegar a 0 o al borrarse el personaje. El VB6 no recibe nada.
//!
//! Para no tocar cada lugar que paraliza, [`World::avisar_estado_npc`] compara con lo último
//! que avisó (`NpcCounters::paralisis_avisada`): los hechizos de los jugadores avisan en el
//! momento y el resto (golpes, familiares, criaturas entre sí, GMs) en el siguiente tic de IA.

use crate::send::{Datos, SendTarget};
use crate::world::World;
use ao_protocol::extra::{PaqueteExtra, VERSION_ESTADO_NPC};

/// `(paralizado, inmovilizado, contador)` normalizado: sin parálisis el contador no cuenta.
fn clave(paralizado: u8, inmovilizado: u8, contador: i16) -> (u8, u8, i16) {
    if paralizado == 0 && inmovilizado == 0 {
        (0, 0, 0)
    } else {
        (paralizado.min(1), inmovilizado.min(1), contador.max(0))
    }
}

/// Milisegundos que le quedan con el contador en `contador` tics de `tic_ms`.
pub fn restante_ms(contador: i16, tic_ms: i32) -> u32 {
    (contador.max(0) as u32 + 1).saturating_mul(tic_ms.max(1) as u32)
}

impl World {
    /// D-578: tics de IA para que a una criatura le duren `ms`, sin pasar `paralisis_criaturas_ms`.
    pub(crate) fn tics_en_criatura(&self, ms: i32) -> i16 {
        let tic = self.data.server_ini.intervalos.timer_ai.max(1);
        (ms.min(self.opts.paralisis_criaturas_ms) / tic - 1).clamp(1, i16::MAX as i32) as i16
    }

    /// Tics que un hechizo deja paralizada o inmovilizada a una criatura. En el VB6 son los mismos que a un
    /// usuario, pero los de una criatura son de IA: 500 son 20 s para uno y 190 para la otra (D-578).
    pub(crate) fn tics_de_hechizo_npc(&self, sp: &ao_data::spells::Hechizo) -> i16 {
        if self.opts.paralisis_criaturas_ms <= 0 {
            return self.tics_de_hechizo(sp);
        }
        let i = &self.data.server_ini.intervalos;
        self.tics_en_criatura(match (sp.duracion_npc_ms, sp.duracion_ms) {
            (0, 0) => i.intervalo_paralizado as i32 * i.timer_ai,
            (0, ms) | (ms, _) => ms,
        })
    }

    /// D-578: la criatura ya está paralizada o inmovilizada y otra parálisis no se suma.
    pub(crate) fn npc_ya_quieta(&self, ni: i16) -> bool {
        let f = &self.npcs[ni as usize].flags;
        self.opts.paralisis_criaturas_ms > 0 && (f.paralizado != 0 || f.inmovilizado != 0)
    }

    /// `(paralizado_ms, inmovilizado_ms)` que le quedan a la criatura `ni`. Si tiene las dos
    /// marcas cuenta como paralizada.
    pub fn estado_npc_ms(&self, ni: i16) -> (u32, u32) {
        let n = &self.npcs[ni as usize];
        let ms = restante_ms(n.contadores.paralisis, self.data.server_ini.intervalos.timer_ai);
        if n.flags.paralizado != 0 {
            (ms, 0)
        } else if n.flags.inmovilizado != 0 {
            (0, ms)
        } else {
            (0, 0)
        }
    }

    fn paquete_estado_npc(&self, ni: i16) -> PaqueteExtra {
        let (paralizado_ms, inmovilizado_ms) = self.estado_npc_ms(ni);
        PaqueteExtra::EstadoNpc { char_index: self.npcs[ni as usize].ch.char_index, paralizado_ms, inmovilizado_ms }
    }

    /// Si la parálisis de `ni` cambió desde el último aviso de otra forma que bajando sola
    /// (empezó, se renovó, pasó de inmovilizar a paralizar o se terminó), se la manda al
    /// área de la criatura.
    pub fn avisar_estado_npc(&mut self, ni: i16) {
        if ni <= 0 || ni as usize >= self.npcs.len() {
            return;
        }
        self.acortar_paralisis(ni); // D-537
        if !self.opts.timers_paralisis {
            return;
        }
        let n = &self.npcs[ni as usize];
        let ahora = clave(n.flags.paralizado, n.flags.inmovilizado, n.contadores.paralisis);
        let antes = n.contadores.paralisis_avisada;
        if ahora == antes {
            return;
        }
        let baja_sola = ahora.0 == antes.0 && ahora.1 == antes.1 && ahora.2 < antes.2;
        let visible = n.flags.npc_active && n.ch.char_index != 0;
        self.npcs[ni as usize].contadores.paralisis_avisada = ahora;
        if baja_sola || !visible {
            return;
        }
        let b = self.paquete_estado_npc(ni).bytes();
        self.send_datos(SendTarget::ToNPCArea, ni, Datos::PorVersion { version: VERSION_ESTADO_NPC, nuevo: &b, viejo: &[] });
    }

    /// A `ui`, que acaba de recibir el `CharacterCreate` de `ni`: si sigue paralizada o
    /// inmovilizada, cuánto le queda.
    pub fn write_estado_npc(&mut self, ui: i16, ni: i16) {
        if !self.opts.timers_paralisis {
            return;
        }
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_ESTADO_NPC {
            return;
        }
        let f = &self.npcs[ni as usize].flags;
        if f.paralizado == 0 && f.inmovilizado == 0 {
            return;
        }
        let b = self.paquete_estado_npc(ni).bytes();
        self.write_raw(ui, &b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restante_en_ms() {
        assert_eq!(restante_ms(0, 380), 380);
        assert_eq!(restante_ms(500, 380), 190_380);
        assert_eq!(restante_ms(-3, 380), 380);
        assert_eq!(restante_ms(9, 0), 10);
    }

    #[test]
    fn clave_normalizada() {
        assert_eq!(clave(0, 0, 40), (0, 0, 0));
        assert_eq!(clave(1, 1, 40), (1, 1, 40));
        assert_eq!(clave(0, 1, -2), (0, 1, 0));
    }
}
