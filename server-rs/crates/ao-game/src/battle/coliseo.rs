//! El Coliseo (D-486) y el de novatos (D-494): entrar y salir, puntos de aparición, protección al
//! aparecer, muerte sin perder nada y vuelta a la base. También el control de cada segundo que no
//! deja a nadie fuera de los mapas del battle.

use crate::send::font;
use crate::world::World;
use ao_data::battle::Arena;
use ao_data::maps::WorldPos;
use ao_protocol::battle::centesimas;
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::VbResult;

impl World {
    /// `/BATALLA [NOVATOS]` o doble clic en el guía: de la base al Coliseo o al de novatos.
    pub(crate) fn battle_entrar_arena(&mut self, ui: i16, novatos: bool) -> VbResult<()> {
        let Some(b) = &self.battle else { return Ok(()) };
        let datos = b.datos.clone();
        let arena = if novatos { &datos.novatos } else { &datos.coliseo };
        let poder = (self.battle_poder(ui) * 100.0).round() as i32;
        let de_mas = arena.poder_maximo.filter(|m| poder > *m && !self.es_gm(ui)).map(|m| {
            format!(
                "Tenés {} de poder de equipo y al Coliseo de novatos se entra con {} o menos. Sacate algo o entrá al Coliseo.",
                centesimas(poder),
                centesimas(m)
            )
        });
        let u = &self.users[ui as usize];
        let rechazo = if datos.arena(u.pos.map).is_some() {
            Some("Ya estás en el Coliseo. Para volver a la base usá /BASE.")
        } else if u.flags.muerto == 1 {
            Some("¡¡Estas muerto!!")
        } else if u.counters.pena > 0 {
            Some("No podés entrar al Coliseo mientras cumplís una pena.")
        } else if u.flags.comerciando {
            Some("Primero terminá de comerciar.")
        } else if u.counters.saliendo {
            Some("Estás saliendo del juego.")
        } else if u.pos.map != datos.base_mapa {
            Some("Al Coliseo se entra desde la base.")
        } else {
            de_mas.as_deref()
        };
        if let Some(m) = rechazo {
            self.write_console_msg(1, ui, m, font::INFO);
            return Ok(());
        }
        let (x, y) = self.battle_punto_de_aparicion(ui, arena);
        self.battle_entero(ui)?;
        self.warp_user_char(ui, arena.mapa, x, y, true)?;
        let ahora = self.get_tick_count();
        if let Some(j) = self.battle_jugador(ui) {
            j.aparecio = Some(ahora);
            j.protegido = true;
            (j.se_movio, j.actuo) = (Some(ahora), Some(ahora));
        }
        let otros = self.battle_rivales(ui, arena.mapa).len();
        let quienes = match otros {
            0 => "No hay nadie más por ahora.".to_string(),
            1 => "Hay otro jugador peleando.".to_string(),
            n => format!("Hay otros {n} jugadores peleando."),
        };
        self.write_console_msg(
            1,
            ui,
            &format!(
                "Entraste al {}: todos contra todos. {quienes} Tenés {} segundos de protección, que se cortan si atacás. Para volver, /BASE con 10 segundos sin pelear.",
                arena.nombre,
                datos.proteccion_seg
            ),
            font::GUILD,
        );
        self.battle_mandar_arena(ui);
        Ok(())
    }

    /// D-567: le dice cuántos más hay en la arena, si cambió desde la última vez.
    fn battle_mandar_arena(&mut self, ui: i16) {
        let mapa = self.users[ui as usize].pos.map;
        let en_arena = self.battle.as_ref().is_some_and(|b| b.datos.arena(mapa).is_some()) && self.battle_partida_de(ui).is_none();
        let otros = if en_arena { self.battle_rivales(ui, mapa).len() as i16 } else { -1 };
        let Some(j) = self.battle_jugador(ui) else { return };
        if std::mem::replace(&mut j.otros, otros) != otros {
            self.battle_extra(ui, &PaqueteExtra::BattleArena { otros });
        }
    }

    /// Los jugadores vivos de esa arena, sin contar a `ui` ni al staff.
    fn battle_rivales(&self, ui: i16, mapa: i16) -> Vec<(i16, i16)> {
        (1..=self.last_user)
            .filter(|&i| i != ui && !self.es_gm(i))
            .map(|i| &self.users[i as usize])
            .filter(|u| u.flags.user_logged && u.flags.muerto == 0 && u.pos.map == mapa)
            .map(|u| (u.pos.x, u.pos.y))
            .collect()
    }

    /// El punto de aparición más lejos del rival más cercano; sin nadie, uno al azar.
    fn battle_punto_de_aparicion(&mut self, ui: i16, arena: &Arena) -> (i16, i16) {
        let puntos = &arena.puntos;
        let rivales = self.battle_rivales(ui, arena.mapa);
        if rivales.is_empty() {
            return puntos[self.rng.random_number(1, puntos.len() as i32) as usize - 1];
        }
        mas_lejano(puntos, &rivales)
    }

    /// Vida, maná y energía llenas y sin nada heredado: veneno, parálisis, ceguera, torpeza,
    /// invisibilidad, meditación ni descanso.
    pub(crate) fn battle_entero(&mut self, ui: i16) -> VbResult<()> {
        self.sanar_estados(ui);
        self.hacer_visible(ui);
        self.limpiar_habilidades(ui);
        if std::mem::take(&mut self.users[ui as usize].flags.meditando) {
            self.write(ui, &ServerPacket::MeditateToggle);
            let u = &mut self.users[ui as usize];
            (u.ch.fx, u.ch.loops) = (0, 0);
        }
        if std::mem::take(&mut self.users[ui as usize].flags.descansar) {
            self.write(ui, &ServerPacket::RestOK);
        }
        let s = &mut self.users[ui as usize].stats;
        (s.min_hp, s.min_man, s.min_sta) = (s.max_hp, s.max_man, s.max_sta);
        if let Some(j) = self.battle_jugador(ui) {
            j.danos.clear();
            j.hirio.clear();
            j.ayudas.clear();
            j.mato = None;
            j.vida = Default::default();
        }
        self.write_update_user_stats(ui)
    }

    /// `PuedeAtacar` del battle: al que recién aparece no se le puede pegar, y el que ataca
    /// pierde su propia protección.
    pub(crate) fn battle_puede_atacar(&mut self, att: i16, vic: i16) -> bool {
        if !self.en_battle() || att == vic {
            return true;
        }
        if let Err(porque) = self.battle_partida_deja(att, vic) {
            self.write_console_msg(1, att, porque, font::FIGHT);
            return false;
        }
        self.battle_cortar_proteccion(att);
        if let Some(j) = self.battle_jugador(att) {
            j.vida.peleo = true;
        }
        if !self.battle_protegido(vic) {
            return true;
        }
        let n = self.users[vic as usize].name.clone();
        self.write_console_msg(1, att, &format!("{n} acaba de aparecer: está con protección."), font::FIGHT);
        false
    }

    pub(super) fn battle_protegido(&mut self, ui: i16) -> bool {
        let ahora = self.get_tick_count();
        let Some(b) = &self.battle else { return false };
        let ms = b.datos.proteccion_seg.max(0) as u32 * 1000;
        self.battle_jugador(ui)
            .is_some_and(|j| j.protegido && j.aparecio.is_some_and(|t| ahora.wrapping_sub(t) < ms))
    }

    /// Atacar o lanzar un hechizo corta la protección.
    pub(crate) fn battle_cortar_proteccion(&mut self, ui: i16) {
        if let Some(j) = self.battle_jugador(ui) {
            j.protegido = false;
        }
    }

    /// Al principio de `UserDie`, con el equipo todavía puesto.
    pub(crate) fn battle_al_morir(&mut self, ui: i16) -> VbResult<()> {
        if !self.en_battle() || self.users[ui as usize].flags.muerto == 1 {
            return Ok(());
        }
        let ahora = self.get_tick_count();
        let puesto = super::base::equipo_elegido(&self.users[ui as usize].invent);
        let Some(j) = self.battle_jugador(ui) else { return Ok(()) };
        j.por_equipar = puesto;
        j.fantasma = Some(ahora);
        j.protegido = false;
        self.battle_cobrar(ui);
        let id = self.battle_partida_de(ui);
        let Some(b) = &self.battle else { return Ok(()) };
        let texto = match id.and_then(|id| b.partida(id)).map(|p| p.modo) {
            Some(m) if m.de_equipos() => {
                format!("En {} segundos reaparecés en la base de tu equipo.", b.datos.tabla(m).fantasma_seg)
            }
            Some(_) => "Caíste: esperá a que termine la ronda.".to_string(),
            None => format!("En {} segundos volvés a la base con todas tus cosas.", b.datos.fantasma_seg),
        };
        self.write_console_msg(1, ui, &texto, font::GUILD);
        Ok(())
    }

    /// `/BASE` (y la runa de hogar): del Coliseo a la base con 10 s sin combate (como D-425).
    pub(crate) fn battle_comando_base(&mut self, ui: i16) -> VbResult<()> {
        let Some(base) = self.battle_pos_base() else { return Ok(()) };
        let u = &self.users[ui as usize];
        let espera = self.espera_combate_runa(ui).div_ceil(1000);
        let rechazo = if self.battle_partida_de(ui).is_some() {
            Some("Estás en una partida. Para irte y darla por perdida, /ABANDONAR.".to_string())
        } else if u.flags.muerto == 1 {
            Some("En unos segundos volvés solo a la base.".to_string())
        } else if u.pos.map == base.map {
            Some("Ya estás en la base.".to_string())
        } else if u.counters.pena > 0 {
            Some("No podés irte mientras cumplís una pena.".to_string())
        } else if espera > 0 {
            Some(format!("Estás en combate: podés volver a la base en {espera} segundos."))
        } else if u.flags.paralizado == 1 {
            Some("No podés volver a la base mientras estás paralizado.".to_string())
        } else {
            None
        };
        if let Some(m) = rechazo {
            self.write_console_msg(1, ui, &m, font::INFO);
            return Ok(());
        }
        self.battle_volver_a_base(ui)
    }

    /// A la base, vivo y entero, con lo que llevaba puesto y las pociones completas.
    pub(crate) fn battle_volver_a_base(&mut self, ui: i16) -> VbResult<()> {
        match self.battle_pos_base() {
            Some(base) => self.battle_aparecer(ui, base),
            None => Ok(()),
        }
    }

    /// En `pos`, vivo y entero, con lo que llevaba puesto y las pociones completas.
    pub(super) fn battle_aparecer(&mut self, ui: i16, pos: WorldPos) -> VbResult<()> {
        if let Some(j) = self.battle_jugador(ui) {
            j.fantasma = None;
            j.protegido = false;
        }
        self.battle_sacar_criaturas(ui);
        self.warp_user_char(ui, pos.map, pos.x, pos.y, true)?;
        if self.users[ui as usize].flags.muerto == 1 {
            self.users[ui as usize].flags.resucitar_completo = true;
            self.dar_vida(ui)?;
        }
        self.battle_entero(ui)?;
        self.battle_equipar_guardado(ui);
        self.battle_reponer(ui);
        self.battle_mandar_arena(ui);
        self.write_update_user_stats(ui)
    }

    /// Una vez por segundo: los fantasmas que ya cumplieron vuelven a la base, y al que quedó en
    /// un mapa que no es del battle (salió de la cárcel, lo soltó un GM) también se lo lleva.
    pub fn battle_segundo(&mut self) {
        let Some(b) = &self.battle else { return };
        let datos = b.datos.clone();
        let ahora = self.get_tick_count();
        let espera = datos.fantasma_seg.max(0) as u32 * 1000;
        // Primero de todo: con los números de la semana que terminó.
        self.battle_semana_segundo();
        self.battle_evento_segundo();
        // Antes que las colas: las salas son primero para el torneo.
        if let Err(e) = self.battle_torneo_segundo() {
            tracing::error!("Torneo del battle: {e}");
        }
        // Lo mismo los desafíos de clanes, que juegan donde las batallas por equipos.
        if let Err(e) = self.battle_desafios_segundo() {
            tracing::error!("Desafíos del battle: {e}");
        }
        if let Err(e) = self.battle_colas_segundo() {
            tracing::error!("Colas del battle: {e}");
        }
        self.battle_partidas_segundo();
        self.battle_temporada_segundo();
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if !u.flags.user_logged {
                continue;
            }
            self.battle_mandar_arena(ui);
            let u = &self.users[ui as usize];
            if u.counters.pena > 0 {
                continue;
            }
            let (muerto, mapa, gm) = (u.flags.muerto == 1, u.pos.map, self.es_gm(ui));
            let en_arena = datos.arena(mapa).is_some();
            let en_partida = self.battle_partida_de(ui).is_some();
            self.battle_contar_tiempo(ui, !muerto && (en_arena || en_partida));
            if en_partida {
                continue; // de los que juegan se ocupa su partida
            }
            let volver = if muerto {
                // Sin hora anotada (no debería pasar) no se lo deja de fantasma para siempre.
                let murio = self.battle_jugador(ui).and_then(|j| j.fantasma);
                murio.map_or(true, |t| ahora.wrapping_sub(t) >= espera)
            } else {
                !gm && mapa != datos.base_mapa && !en_arena
            };
            let r = if volver {
                self.battle_volver_a_base(ui)
            } else if en_arena && !muerto && !gm {
                self.battle_ausente(ui)
            } else {
                Ok(())
            };
            if let Err(e) = r {
                tracing::error!("battle_segundo de {}: {e}", self.users[ui as usize].name);
            }
        }
    }
}

/// El punto con el rival más cercano lo más lejos posible (distancia en baldosas).
fn mas_lejano(puntos: &[(i16, i16)], rivales: &[(i16, i16)]) -> (i16, i16) {
    let lejos = |p: &(i16, i16)| {
        rivales.iter().map(|r| (p.0 - r.0).abs().max((p.1 - r.1).abs())).min().unwrap_or(i16::MAX)
    };
    puntos.iter().copied().max_by_key(lejos).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aparece_lejos_del_rival_mas_cercano() {
        let puntos = [(10, 10), (50, 50), (90, 90)];
        assert_eq!(mas_lejano(&puntos, &[(12, 12)]), (90, 90));
        assert_eq!(mas_lejano(&puntos, &[(12, 12), (88, 88)]), (50, 50));
        assert_eq!(mas_lejano(&puntos, &[(50, 50), (90, 85)]), (10, 10));
    }
}
