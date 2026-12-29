//! D-523 (P-126, `[compat] pelea_niveles_bajos`): pelea entre jugadores y parálisis desde
//! niveles bajos, según `docs-migracion/PROPUESTA-PVP-BAJO.md` parte A con los cambios del dueño.
//! Nada de esto está en el VB6.
//!
//! - **Quién ataca a quién**: a alguien de menos de nivel [`NIVEL_LIBRE`] sólo lo ataca quien le
//!   lleva [`DIFERENCIA_MAXIMA`] niveles o menos. El que ataca primero, o ayuda a alguien que está
//!   peleando, pierde esa protección contra esa persona por [`PROVOCADO_MS`].
//! - **Duración**: la parálisis que tira un jugador dura [`MENOS_POR_NIVEL`] tics menos por cada
//!   nivel que le lleva a la víctima, con un mínimo de [`TICS_REDUCIDO`].
//! - **Pausa**: cuando la parálisis termina sola (o con la poción o Soltarse), [`PAUSA_MS`] sin
//!   que se la puedan volver a poner. Con Remover Parálisis no hay pausa, como siempre. A las
//!   criaturas se las puede volver a paralizar cuando se quiera.
//! - **Clases sin maná** (V0.9 `EfectoParalisisUser`, V09/General.bas:985): se les corta si el que
//!   la tiró murió o se fue, y baja a 1,5 s si lo pierden de vista.
//! - **Matar a un rival** da la experiencia de [`MINUTOS_POR_MUERTE`] minutos de caza.
//! - Boleadoras (`InmovilizaMs=` en `obj.dat`), y `NivelMaximo=` y `EsperaMs=` de los objetos.

use crate::consts::{trigger6, RANGO_VISION_X, RANGO_VISION_Y, SUPERANILLO};
use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::consts::{player_type, skill};
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// Desde este nivel te puede atacar cualquiera.
pub const NIVEL_LIBRE: u8 = 25;
/// Niveles que puede llevarle el atacante a una víctima de menos de [`NIVEL_LIBRE`].
pub const DIFERENCIA_MAXIMA: i32 = 5;
/// Cuánto dura la pérdida de la protección contra alguien.
pub const PROVOCADO_MS: u32 = 5 * 60_000;
/// Cuánto se recuerda que dos jugadores están peleando (para el que cura a uno).
const RIVAL_MS: u32 = 10_000;
/// Milisegundos de un tic de `GameTimer`.
pub const TIC_MS: i32 = 40;
/// 2 segundos.
pub const MENOS_POR_NIVEL: i32 = 50;
/// `IntervaloParalizadoReducido` de V0.9, Imperium y ao-libre: 1,5 segundos.
pub const TICS_REDUCIDO: i16 = 37;
pub const PAUSA_MS: u32 = 5_000;
/// Minutos de caza que vale matar a un rival.
pub const MINUTOS_POR_MUERTE: f64 = 5.0;
/// Cada cuánto vuelve a pagar la misma víctima al mismo matador.
const ESPERA_VICTIMA_S: i64 = 6 * 3600;
/// Muertes de un mismo personaje que pagan (a cualquiera) en [`ESPERA_VICTIMA_S`].
const PAGOS_POR_VICTIMA: usize = 3;
/// Espera entre una boleadora y otra.
pub const ESPERA_BOLEADORAS_MS: u32 = 10_000;

/// Lo que recuerda cada jugador para estas reglas (en `UserFlags`: se borra al salir).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pelea {
    /// Nombre de quien ya no respeta la protección y hasta qué tic.
    provocados: Vec<(String, u32)>,
    /// Con quién peleó hace poco y hasta qué tic se recuerda.
    rivales: Vec<(String, u32)>,
    /// Tic hasta el que no se lo puede paralizar.
    pub pausa_hasta: u32,
    /// Jugador (índice y nombre) o criatura (índice negativo) que lo paralizó.
    paralizado_por: (i16, String),
    /// Tic desde el que puede volver a tirar boleadoras y a usar objetos con `EsperaMs`.
    boleadoras_desde: u32,
    pub espera_objeto_hasta: u32,
    /// Casilla de las boleadoras elegidas mientras elige el blanco.
    pub boleadoras_slot: u8,
}

/// Quién paraliza a un jugador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paralizador {
    Usuario(i16),
    Npc(i16),
}

fn anotar(v: &mut Vec<(String, u32)>, nombre: &str, ahora: u32, dura: u32) {
    v.retain(|(n, h)| *h > ahora && n != nombre);
    if v.len() >= 20 {
        v.remove(0);
    }
    v.push((nombre.to_string(), ahora.saturating_add(dura)));
}

/// Tics que dura una parálisis de `tics` tirada por alguien de nivel `att` a uno de nivel `vic`.
pub fn tics_por_nivel(tics: i16, att: u8, vic: u8) -> i16 {
    let menos = (att as i32 - vic as i32).max(0) * MENOS_POR_NIVEL;
    (tics as i32 - menos).max(TICS_REDUCIDO.min(tics) as i32) as i16
}

/// Horas de caza seguida que lleva pasar de un nivel al siguiente (D-532, PLAN-PROGRESION-LENTA). La
/// misma tabla con la que `tools/economia.py` calcula `Niveles.dat`.
const HORAS: [(f64, f64); 10] = [
    (1.0, 0.15),
    (3.0, 0.4),
    (5.0, 0.8),
    (10.0, 2.4),
    (15.0, 3.8),
    (20.0, 5.0),
    (30.0, 6.5),
    (40.0, 7.5),
    (50.0, 8.4),
    (59.0, 10.0),
];

pub fn horas_de_nivel(n: u8) -> f64 {
    let n = f64::from(n.max(1));
    HORAS
        .windows(2)
        .find(|p| n <= p[1].0)
        .map_or(HORAS[9].1, |p| p[0].1 + (p[1].1 - p[0].1) * (n - p[0].0) / (p[1].0 - p[0].0))
}

/// Experiencia de [`MINUTOS_POR_MUERTE`] minutos de caza en un nivel que pide `elu`.
pub fn exp_por_rival(nivel: u8, elu: i32) -> i32 {
    (elu as f64 / (horas_de_nivel(nivel) * 60.0) * MINUTOS_POR_MUERTE).round().clamp(0.0, i32::MAX as f64) as i32
}

impl World {
    /// ¿El nivel de `vic` lo protege de `att`? (sin mirar si lo provocó).
    fn nivel_protege(&self, att: i16, vic: i16) -> bool {
        let (a, v) = (&self.users[att as usize], &self.users[vic as usize]);
        self.opts.pelea_niveles_bajos
            && att != vic
            && v.stats.elv < NIVEL_LIBRE
            && a.stats.elv as i32 > v.stats.elv as i32 + DIFERENCIA_MAXIMA
            && a.flags.privilegios & player_type::USER != 0
    }

    /// `true` si `att` no puede atacar (ni robar) a `vic` por la diferencia de nivel; se lo dice.
    pub fn protegido_por_nivel(&mut self, att: i16, vic: i16) -> bool {
        if !self.nivel_protege(att, vic) {
            return false;
        }
        let ahora = self.get_tick_count();
        let quien = &self.users[att as usize].name;
        let v = &self.users[vic as usize];
        if v.flags.pelea.provocados.iter().any(|(n, h)| n == quien && *h > ahora) {
            return false;
        }
        let msg = format!(
            "{} es nivel {}: hasta el {} sólo lo puede atacar alguien que le lleve {DIFERENCIA_MAXIMA} niveles o menos.",
            v.name,
            v.stats.elv,
            NIVEL_LIBRE - 1
        );
        self.write_console_msg(1, att, &msg, font::INFO);
        true
    }

    fn provocar(&mut self, bajo: i16, alto: i16) {
        if !self.nivel_protege(alto, bajo) {
            return;
        }
        let ahora = self.get_tick_count();
        let n = self.users[alto as usize].name.clone();
        let p = &mut self.users[bajo as usize].flags.pelea;
        let nuevo = !p.provocados.iter().any(|(x, h)| *x == n && *h > ahora);
        anotar(&mut p.provocados, &n, ahora, PROVOCADO_MS);
        if nuevo {
            let msg = format!("Te metiste con {n}: ahora te puede atacar por 5 minutos.");
            self.write_console_msg(1, bajo, &msg, font::WARNING);
        }
    }

    /// `att` atacó a `vic` (`UsuarioAtacadoPorUsuario`, fuera de las arenas).
    pub(crate) fn anotar_pelea(&mut self, att: i16, vic: i16) {
        if !self.opts.pelea_niveles_bajos || att == vic {
            return;
        }
        self.provocar(att, vic);
        let ahora = self.get_tick_count();
        for (a, b) in [(att, vic), (vic, att)] {
            let n = self.users[b as usize].name.clone();
            anotar(&mut self.users[a as usize].flags.pelea.rivales, &n, ahora, RIVAL_MS);
        }
    }

    /// `ui` le tiró un hechizo de ayuda a `tu`: si `tu` está peleando, `ui` se metió en la pelea.
    pub(crate) fn anotar_ayuda(&mut self, ui: i16, tu: i16) {
        if !self.opts.pelea_niveles_bajos || ui == tu || tu <= 0 {
            return;
        }
        let ahora = self.get_tick_count();
        let rivales: Vec<String> = self.users[tu as usize]
            .flags
            .pelea
            .rivales
            .iter()
            .filter(|(_, h)| *h > ahora)
            .map(|(n, _)| n.clone())
            .collect();
        for n in rivales {
            let r = (1..=self.last_user).find(|&r| {
                let u = &self.users[r as usize];
                u.flags.user_logged && u.name == n
            });
            if let Some(r) = r.filter(|&r| r != ui) {
                self.provocar(ui, r);
            }
        }
    }

    /// ¿Está en la pausa después de una parálisis?
    pub fn en_pausa_de_paralisis(&self, vic: i16) -> bool {
        self.opts.pelea_niveles_bajos && self.get_tick_count() < self.users[vic as usize].flags.pelea.pausa_hasta
    }

    /// Aviso al que tira una parálisis a alguien en pausa. `true` si no se le puede tirar.
    pub(crate) fn pausa_avisada(&mut self, ui: i16, vic: i16) -> bool {
        if !self.en_pausa_de_paralisis(vic) {
            return false;
        }
        let falta = self.users[vic as usize].flags.pelea.pausa_hasta.saturating_sub(self.get_tick_count());
        let msg = format!(
            "{} recién se soltó: no lo podés volver a paralizar por {} s.",
            self.users[vic as usize].name,
            falta.div_ceil(1000)
        );
        self.write_console_msg(1, ui, &msg, font::INFO);
        true
    }

    /// Anota quién paralizó a `vic` y devuelve los tics que dura (`tics` con la opción apagada).
    pub(crate) fn tics_de_paralisis(&mut self, quien: Paralizador, vic: i16, tics: i16) -> i16 {
        if !self.opts.pelea_niveles_bajos {
            return tics;
        }
        let (por, tics) = match quien {
            Paralizador::Usuario(ui) => {
                let u = &self.users[ui as usize];
                ((ui, u.name.clone()), tics_por_nivel(tics, u.stats.elv, self.users[vic as usize].stats.elv))
            }
            Paralizador::Npc(ni) => ((-ni, String::new()), tics),
        };
        self.users[vic as usize].flags.pelea.paralizado_por = por;
        tics
    }

    /// Empieza la pausa: la parálisis terminó sola, con la poción o con Soltarse.
    pub(crate) fn empezar_pausa(&mut self, ui: i16, ms: u32) {
        if self.opts.pelea_niveles_bajos {
            let t = self.get_tick_count();
            self.users[ui as usize].flags.pelea.pausa_hasta = t.saturating_add(ms);
        }
    }

    /// V0.9 `EfectoParalisisUser` para las clases sin maná, antes de descontar el tic.
    pub(crate) fn paralisis_sin_mana(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        if !self.opts.pelea_niveles_bajos || u.stats.max_man != 0 || u.counters.paralisis <= 0 {
            return;
        }
        let (por, nombre) = &u.flags.pelea.paralizado_por;
        let (p, por) = (u.pos, *por);
        let a_la_vista = |q: ao_data::maps::WorldPos| {
            q.map == p.map && (q.x - p.x).abs() <= RANGO_VISION_X && (q.y - p.y).abs() <= RANGO_VISION_Y
        };
        let (sigue, visto) = if por > 0 {
            let c = &self.users[por as usize];
            (c.flags.user_logged && c.name == *nombre && c.flags.muerto == 0, a_la_vista(c.pos))
        } else if por < 0 {
            // Como V0.9: de una criatura sólo importa si está a la vista.
            let n = &self.npcs[(-por) as usize];
            (true, n.flags.npc_active && a_la_vista(n.pos))
        } else {
            (true, true)
        };
        let c = &mut self.users[ui as usize].counters;
        if !sigue {
            c.paralisis = 0;
        } else if !visto {
            c.paralisis = c.paralisis.min(TICS_REDUCIDO);
        }
    }

    /// `true` si el objeto o hechizo de `NivelMaximo` ya no es para el nivel de `ui`; se lo dice.
    pub(crate) fn pasado_de_nivel(&mut self, ui: i16, maximo: u8, que: &str) -> bool {
        if maximo == 0 || self.users[ui as usize].stats.elv <= maximo {
            return false;
        }
        self.write_console_msg(1, ui, &format!("{que} sólo sirve hasta el nivel {maximo}."), font::INFO);
        true
    }

    /// Experiencia extra por matar a `vic` (además de la del VB6), o 0.
    pub(crate) fn exp_por_matar_rival(&mut self, vic: i16, att: i16) -> i32 {
        if !self.opts.pelea_niveles_bajos || att == vic || self.trigger_zona_pelea(att, vic) == trigger6::PERMITE {
            return 0;
        }
        let (a, v) = (&self.users[att as usize], &self.users[vic as usize]);
        if a.stats.elv as i32 > v.stats.elv as i32 + DIFERENCIA_MAXIMA || v.flags.desnudo == 1 || a.stats.elv >= self.nivel_maximo() {
            return 0;
        }
        if (!a.ip.is_empty() && a.ip == v.ip) || (!a.account.is_empty() && a.account.eq_ignore_ascii_case(&v.account)) {
            return 0;
        }
        let ahora = self.casa_ahora();
        let (an, vn) = (a.name.to_uppercase(), v.name.to_uppercase());
        let exp = exp_por_rival(a.stats.elv, a.stats.elu);
        let h = &mut self.muertes_pagas;
        h.retain(|(_, _, t)| ahora - t < ESPERA_VICTIMA_S);
        let suyas = h.iter().filter(|(_, v, _)| *v == vn).count();
        if suyas >= PAGOS_POR_VICTIMA || h.iter().any(|(a, v, _)| *a == an && *v == vn) {
            return 0;
        }
        h.push((an, vn, ahora));
        exp
    }

    /// Doble clic sobre unas boleadoras: no hace falta equiparlas; pide el blanco.
    pub(crate) fn usar_boleadoras(&mut self, ui: i16, slot: u8) {
        let ahora = self.get_tick_count();
        let u = &mut self.users[ui as usize];
        let falta = u.flags.pelea.boleadoras_desde.saturating_sub(ahora);
        if falta > 0 {
            let msg = format!("Podés volver a tirar boleadoras en {} s.", falta.div_ceil(1000));
            self.write_console_msg(1, ui, &msg, font::INFO);
            return;
        }
        u.flags.pelea.boleadoras_slot = slot;
        self.write(ui, &ServerPacket::WorkRequestTarget { skill: skill::ARROJADIZAS });
    }

    /// Clic de blanco con boleadoras elegidas. `false` si no había (sigue el arma arrojadiza).
    pub(crate) fn lanzar_boleadoras(&mut self, ui: i16, x: i16, y: i16) -> VbResult<bool> {
        let slot = std::mem::take(&mut self.users[ui as usize].flags.pelea.boleadoras_slot);
        if slot == 0 || !self.users[ui as usize].invent.valido(slot as i32) {
            return Ok(false);
        }
        let so = *self.users[ui as usize].invent.slot(slot as i32)?;
        let (ms, npc_ms) = match self.obj(so.obj_index) {
            Ok(o) if so.amount > 0 => (o.inmoviliza_ms, o.inmoviliza_npc_ms),
            _ => (0, 0),
        };
        if ms <= 0 {
            return Ok(false);
        }
        if !self.intervalo_permite_atacar(ui, false)
            || !self.intervalo_permite_lanzar_spell(ui, false)
            || !self.intervalo_permite_usar_arcos(ui, true)
        {
            return Ok(true);
        }
        let map = self.users[ui as usize].pos.map;
        self.look_at_tile_con(ui, map, x, y, crate::gamelogic::Mira::Ataque)?;
        let (tu, tn, my) = {
            let u = &self.users[ui as usize];
            (u.flags.target_user, u.flags.target_npc, u.pos)
        };
        let blanco = match (tu, tn) {
            (tu, _) if tu > 0 => self.user(tu as i32)?.pos,
            (_, tn) if tn > 0 => self.npc(tn as i32)?.pos,
            _ => {
                self.write_console_msg(1, ui, "Primero elegí a quién le tirás las boleadoras.", font::INFO);
                return Ok(true);
            }
        };
        if blanco.map != my.map || (blanco.y - my.y).abs() > RANGO_VISION_Y || (blanco.x - my.x).abs() > RANGO_VISION_X {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::WARNING);
            return Ok(true);
        }
        if tu == ui {
            self.write_console_msg(1, ui, "¡No puedes atacarte a vos mismo!", font::INFO);
            return Ok(true);
        }
        let inmune = if tu > 0 {
            if !self.puede_atacar(ui, tu)? || self.pausa_avisada(ui, tu) {
                return Ok(true);
            }
            if self.users[tu as usize].flags.paralizado == 1 {
                self.write_console_msg(1, ui, "Ya no se puede mover.", font::INFO);
                return Ok(true);
            }
            self.usuario_atacado_por_usuario(ui, tu)?;
            self.users[tu as usize].invent.anillo_eqp_obj_index == SUPERANILLO
        } else {
            if !self.puede_atacar_npc(ui, tn)? {
                return Ok(true);
            }
            if self.npc_ya_quieta(tn) {
                self.write_console_msg(1, ui, "Ya no se puede mover.", font::INFO);
                return Ok(true);
            }
            self.npc_atacado(tn, ui)?;
            self.npc_inmune_a_paralisis(tn)
        };
        let ahora = self.get_tick_count();
        self.users[ui as usize].flags.pelea.boleadoras_desde = ahora.saturating_add(ESPERA_BOLEADORAS_MS);
        self.quitar_user_inv_item(ui, slot, 1)?;
        self.update_user_inv(false, ui, slot)?;
        self.subir_skill(ui, skill::ARROJADIZAS)?;
        self.play_wave(SendTarget::ToPCArea, ui, crate::sonidos::BOLEADORAS, my.x, my.y);
        // 70 % con el skill en 0 y 90 % con 100.
        let acierta = 70 + self.skill_of(ui, skill::ARROJADIZAS) as i32 / 5;
        if inmune || self.rng.random_number(1, 100) > acierta {
            let msg = if inmune { "Las boleadoras no le hacen nada." } else { "¡Las boleadoras le pasaron de largo!" };
            self.write_console_msg(1, ui, msg, font::FIGHT);
            return Ok(true);
        }
        let tics = (ms / TIC_MS).clamp(1, i16::MAX as i32) as i16;
        if tu > 0 {
            let tics = self.tics_de_paralisis(Paralizador::Usuario(ui), tu, tics);
            let t = &mut self.users[tu as usize];
            t.flags.inmovilizado = 1;
            t.flags.paralizado = 1;
            t.counters.paralisis = tics;
            self.write(tu, &ServerPacket::ParalizeOK);
            let (a, v) = (self.users[ui as usize].name.clone(), self.users[tu as usize].name.clone());
            self.write_console_msg(1, ui, &format!("¡Enredaste a {v} con las boleadoras!"), font::FIGHT);
            self.write_console_msg(1, tu, &format!("¡{a} te enredó las piernas con unas boleadoras!"), font::FIGHT);
        } else {
            let tics = match self.opts.paralisis_criaturas_ms {
                0 => tics,
                _ => self.tics_en_criatura(if npc_ms > 0 { npc_ms } else { ms }), // D-578
            };
            let n = &mut self.npcs[tn as usize];
            // No acorta una parálisis más larga que ya tuviera.
            if n.flags.paralizado == 0 {
                n.flags.inmovilizado = 1;
                n.contadores.paralisis = n.contadores.paralisis.max(tics);
            }
            self.avisar_estado_npc(tn);
            self.write_console_msg(1, ui, "¡Enredaste a la criatura con las boleadoras!", font::FIGHT);
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_paralisis_dura_menos_por_cada_nivel_de_mas() {
        assert_eq!(tics_por_nivel(500, 20, 20), 500);
        assert_eq!(tics_por_nivel(500, 25, 20), 250); // 10 s
        assert_eq!(tics_por_nivel(500, 50, 30), 37); // 1,5 s
        assert_eq!(tics_por_nivel(500, 5, 40), 500); // al revés no se acorta
        assert_eq!(tics_por_nivel(75, 10, 5), 37);
        assert_eq!(tics_por_nivel(20, 50, 5), 20); // nunca la alarga
    }

    #[test]
    fn matar_a_un_rival_vale_cinco_minutos_de_caza() {
        // 465.000 en 48 minutos y 24.500.000 en 5 horas (`Niveles.dat`).
        assert_eq!(exp_por_rival(5, 465_000), 48_438);
        assert_eq!(exp_por_rival(20, 24_500_000), 408_333);
        assert_eq!((horas_de_nivel(0), horas_de_nivel(1), horas_de_nivel(60)), (0.15, 0.15, 10.0));
        assert!((horas_de_nivel(35) - 7.0).abs() < 1e-9);
    }
}
