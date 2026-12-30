//! Guardias defensores de las ciudades por facción (`[compat] guardias_defensores`, MIGRATION_LOG
//! D-120..D-122). No existe en el VB6.
//!
//! En el VB6 (`GuardiasAI` + `PersigueCriminal`/`PersigueCiudadano`, AI_NPC.bas) un guardia sólo
//! pega al que tiene al lado; los de `Movement` 2 y 5 además caminan hacia el enemigo que ven
//! (y tiran hechizos si tienen), pero los de la Milicia (138, `Movement` 12) y los del Caos (13,
//! 110, 111, `Movement` 11) no se mueven nunca, ningún guardia avisa a los demás y ninguno vuelve
//! a su lugar. Con la opción, un guardia (`NpcType` 2 u 8) en un mapa de una ciudad Real, Milicia
//! o Caos (D-075):
//! - descubre al intruso (un enemigo de la ciudad, o el que lo atacó) apenas entra en su área de
//!   visión (`RangoX`×`RangoY`), y le avisa una vez ("estás invadiendo");
//! - llama a los guardias de su facción a `RadioAlerta` baldosas o menos, hasta `MaxGuardias`
//!   por intruso (los demás siguen en su puesto);
//! - lo persigue y le pega cuerpo a cuerpo, y cada `IntervaloHechizo` ms le tira uno de sus
//!   hechizos (`LanzaSpells`/`SpN` de NPCs.dat): el de inmovilizar sólo un `ProbInmovilizar` %
//!   de las veces y por `DuracionInmovilizar` ms; hechizo y golpe comparten el turno del VB6
//!   (`CanAttack`, `IntervaloNpcPuedeAtacar`);
//! - no se aleja de su puesto más de `Correa` baldosas: si el intruso se va (o muere, se hace
//!   invisible, se desconecta), vuelve caminando a su puesto;
//! - no ataca a muertos, invisibles, ocultos, GMs (salvo con `/PERSEGUIBLE`, como el VB6) ni
//!   (salvo `AtacaNewbies=1`) newbies.
//!
//! Los valores salen de la sección `[DEFENSA]` de `Dat/CiudadesFaccion.dat`
//! ([`ao_data::ciudades::DefensaGuardias`]).

use crate::inv::distancia;
use crate::npc::tipo_ai;
use crate::send::font;
use crate::world::World;
use ao_data::ciudades::{DefensaGuardias, Faccion};
use ao_data::consts::{heading, npc_type, player_type};
use ao_protocol::ServerPacket;
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

/// Pasos máximos que un guardia intenta para volver a su puesto antes de quedarse donde está.
const MAX_PASOS_VUELTA: u16 = 150;

/// Milisegundos entre dos avisos de "estás invadiendo" al mismo usuario.
const INTERVALO_AVISO: i32 = 30_000;

/// Estado de un guardia defensor (D-120). Vacío en los demás NPC.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DefensaGuardia {
    /// Lugar del mapa donde apareció; adonde vuelve. `map = 0` hasta la primera IA.
    pub puesto: WorldPos,
    /// Usuario que persigue (0 = ninguno).
    pub objetivo: i16,
    /// Está volviendo a su puesto.
    pub volviendo: bool,
    /// Pasos dados en la vuelta actual.
    pub pasos_vuelta: u16,
    /// `tactual()` desde el que puede volver a tirar un hechizo.
    pub proximo_hechizo: i32,
}

/// Dirección del paso de `a` hacia la baldosa vecina `b` (0 si no son vecinas).
pub(crate) fn direccion(a: WorldPos, b: WorldPos) -> u8 {
    match (b.x - a.x, b.y - a.y) {
        (0, -1) => heading::NORTH,
        (1, 0) => heading::EAST,
        (0, 1) => heading::SOUTH,
        (-1, 0) => heading::WEST,
        _ => 0,
    }
}

impl World {
    /// ¿El NPC `ni` defiende su ciudad con la IA de este módulo? Guardias sin amo en un mapa con
    /// facción Real, Milicia o Caos, con `ciudades_faccion` y `guardias_defensores`.
    pub fn guardia_defensor(&self, ni: i16) -> bool {
        self.opts.guardias_defensores
            && self.npcs[ni as usize].maestro_user == 0
            && self.faccion_guardia(ni).is_some()
    }

    /// Valores de `[DEFENSA]`.
    fn defensa(&self) -> DefensaGuardias {
        self.data.defensa_guardias
    }

    fn fijar_puesto(&mut self, ni: i16) {
        let n = &mut self.npcs[ni as usize];
        if n.defensa.puesto.map == 0 {
            n.defensa.puesto = n.pos;
        }
    }

    /// Guardias activos del mapa del guardia `ni` que persiguen al usuario `ui`.
    pub fn guardias_tras(&self, ui: i16, map: i16) -> usize {
        (1..=self.last_npc as usize)
            .filter(|&i| {
                let n = &self.npcs[i];
                n.flags.npc_active && n.pos.map == map && n.defensa.objetivo == ui
            })
            .count()
    }

    /// ¿Puede el guardia `ni` perseguir y atacar al usuario `ui`? Sin mirar distancias.
    fn intruso_para(&self, ni: i16, ui: i16) -> bool {
        if ui <= 0 || ui > self.last_user {
            return false;
        }
        let n = &self.npcs[ni as usize];
        let u = &self.users[ui as usize];
        let f = &u.flags;
        if !f.user_logged
            || u.pos.map != n.pos.map
            || f.muerto != 0
            || f.invisible != 0
            || f.oculto != 0
            || f.admin_invisible != 0
            || !f.admin_perseguible
        {
            return false;
        }
        if !self.defensa().ataca_newbies && self.es_newbie(ui) {
            return false;
        }
        let del_caos = n.npc_type == npc_type::GUARDIAS_CAOS as i32;
        self.guardia_enemigo(ni, ui, del_caos) || n.flags.attacked_by == ui
    }

    /// ¿Está `p` dentro del área de visión del guardia?
    fn lo_ve(&self, ni: i16, p: WorldPos) -> bool {
        let d = self.defensa();
        let np = self.npcs[ni as usize].pos;
        (p.x - np.x).abs() <= d.rango_x && (p.y - np.y).abs() <= d.rango_y
    }

    /// ¿Está `p` dentro de la correa del guardia (cerca de su puesto)?
    fn en_correa(&self, ni: i16, p: WorldPos) -> bool {
        distancia(self.npcs[ni as usize].defensa.puesto, p) <= self.defensa().correa as i32
    }

    /// ¿Sigue persiguiendo a `ui`? Intruso, dentro de la correa y no demasiado lejos del guardia
    /// (los avisados pueden estar fuera de su área de visión).
    fn sigue_objetivo(&self, ni: i16, ui: i16) -> bool {
        if !self.intruso_para(ni, ui) {
            return false;
        }
        let d = self.defensa();
        let up = self.users[ui as usize].pos;
        let np = self.npcs[ni as usize].pos;
        self.en_correa(ni, up)
            && distancia(np, up) <= (d.rango_x + d.rango_y).max(d.radio_alerta) as i32 + 4
    }

    /// Intruso más cercano que el guardia ve y que todavía no tiene `MaxGuardias` detrás (el que
    /// atacó al guardia, aunque los tenga).
    fn buscar_intruso(&self, ni: i16) -> Option<i16> {
        let n = &self.npcs[ni as usize];
        let (map, np) = (n.pos.map, n.pos);
        let max = self.defensa().max_guardias.max(0) as usize;
        self.conn_groups
            .get(map as usize)?
            .iter()
            .copied()
            .filter(|&ui| {
                let up = self.users[ui as usize].pos;
                self.intruso_para(ni, ui)
                    && self.lo_ve(ni, up)
                    && self.en_correa(ni, up)
                    && (self.guardias_tras(ui, map) < max
                        || self.npcs[ni as usize].flags.attacked_by == ui)
            })
            .min_by_key(|&ui| distancia(np, self.users[ui as usize].pos))
    }

    /// El guardia `ni` empieza a perseguir a `ui`: avisa al usuario y llama a los guardias de
    /// su facción a `RadioAlerta` o menos hasta completar `MaxGuardias`.
    fn descubrir(&mut self, ni: i16, ui: i16) {
        let map = self.npcs[ni as usize].pos.map;
        let previos = self.guardias_tras(ui, map);
        {
            let n = &mut self.npcs[ni as usize];
            n.defensa.objetivo = ui;
            n.defensa.volviendo = false;
        }
        if previos == 0 {
            self.avisar_invasion(ui, map);
        }
        let d = self.defensa();
        let max = d.max_guardias.max(0) as usize;
        let faccion = self.faccion_guardia(ni);
        let np = self.npcs[ni as usize].pos;
        let mut cerca: Vec<(i32, i16)> = (1..=self.last_npc)
            .filter(|&j| j != ni)
            .filter(|&j| {
                let o = &self.npcs[j as usize];
                o.flags.npc_active
                    && o.pos.map == map
                    && o.defensa.objetivo == 0
                    && o.flags.paralizado == 0
                    && o.movement != tipo_ai::ESTATICO
                    && distancia(o.pos, np) <= d.radio_alerta as i32
                    && self.guardia_defensor(j)
                    && self.faccion_guardia(j) == faccion
            })
            .map(|j| (distancia(self.npcs[j as usize].pos, np), j))
            .collect();
        cerca.sort();
        for (_, j) in cerca {
            if self.guardias_tras(ui, map) >= max {
                break;
            }
            self.fijar_puesto(j);
            let up = self.users[ui as usize].pos;
            if self.intruso_para(j, ui) && self.en_correa(j, up) {
                let o = &mut self.npcs[j as usize];
                o.defensa.objetivo = ui;
                o.defensa.volviendo = false;
            }
        }
    }

    /// "Los guardias de X te descubrieron" (como mucho cada [`INTERVALO_AVISO`] ms).
    fn avisar_invasion(&mut self, ui: i16, map: i16) {
        let t = self.tactual();
        let ultimo = self.users[ui as usize].counters.aviso_guardias;
        if ultimo != 0 && t.wrapping_sub(ultimo) < INTERVALO_AVISO {
            return;
        }
        self.users[ui as usize].counters.aviso_guardias = if t == 0 { 1 } else { t };
        let ciudad = self
            .ciudad_faccion(map)
            .map(|c| c.ciudad.clone())
            .filter(|c| !c.is_empty())
            .unwrap_or_else(|| "la ciudad".to_string());
        let quien = match self.ciudad_faccion(map).map(|c| c.faccion) {
            Some(Faccion::Real) => "La guardia de la Sagrada Orden",
            Some(Faccion::Milicia) => "La guardia de la Milicia",
            Some(Faccion::Caos) => "La guardia del Caos",
            _ => "La guardia",
        };
        self.write_console_msg(
            1,
            ui,
            &format!("¡Estás invadiendo {ciudad}! {quien} te descubrió."),
            font::FIGHT,
        );
    }

    /// Paso hacia `target`: `FindDirection` del VB6 y, si no da una dirección (por ejemplo
    /// por `Rodeado`, R-041), el paso más directo que esté libre.
    /// Hasta un intruso va hasta quedar al lado (`cerca` 1); hasta su puesto, hasta pisarlo (0).
    fn paso_hacia(&mut self, ni: i16, target: WorldPos, cerca: i16) -> VbResult<()> {
        if self.opts.caminan_bien {
            return self.dar_paso(ni, target, cerca).map(|_| ());
        }
        let np = self.npcs[ni as usize].pos;
        let mut h = if distancia(np, target) > 1 {
            self.find_direction(ni, target)?
        } else {
            0
        };
        if h == 0 {
            let (dx, dy) = (target.x - np.x, target.y - np.y);
            let ex = if dx > 0 { heading::EAST } else { heading::WEST };
            let ey = if dy > 0 { heading::SOUTH } else { heading::NORTH };
            let mut opciones = Vec::new();
            if dx.abs() >= dy.abs() {
                if dx != 0 {
                    opciones.push((ex, np.x + dx.signum(), np.y));
                }
                if dy != 0 {
                    opciones.push((ey, np.x, np.y + dy.signum()));
                }
            } else {
                opciones.push((ey, np.x, np.y + dy.signum()));
                if dx != 0 {
                    opciones.push((ex, np.x + dx.signum(), np.y));
                }
            }
            for (dir, x, y) in opciones {
                if self.in_map_bounds(np.map, x, y) && self.puede_npc(np.map, x, y)? {
                    h = dir;
                    break;
                }
            }
        }
        if h != 0 {
            self.move_npc_char(ni, h);
        }
        Ok(())
    }

    /// Elige el hechizo para tirarle a `ui`: el de inmovilizar/paralizar con
    /// `ProbInmovilizar` % (si no está ya inmovilizado ni al lado del guardia: sirve para que no
    /// escape), si no uno de daño. `None` si no tiene.
    fn elegir_hechizo(&mut self, ni: i16, ui: i16, al_lado: bool) -> Option<i16> {
        let spells: Vec<i16> = {
            let n = &self.npcs[ni as usize];
            n.spells
                .iter()
                .take(n.flags.lanza_spells as usize)
                .copied()
                .collect()
        };
        let mut dano = Vec::new();
        let mut inmov = Vec::new();
        for s in spells {
            let Ok(h) = self.data.spells.get(s as i32) else {
                continue;
            };
            if h.paraliza == 1 || h.inmoviliza == 1 {
                inmov.push(s);
            } else if h.sube_h_p == 2 {
                dano.push(s);
            }
        }
        let prob = self.defensa().prob_inmovilizar as i32;
        if !inmov.is_empty()
            && !al_lado
            && self.users[ui as usize].flags.paralizado == 0
            && self.rng.random_number(1, 100) <= prob
        {
            let k = self.rng.random_number(1, inmov.len() as i32) as usize;
            return Some(inmov[k - 1]);
        }
        if dano.is_empty() {
            return None;
        }
        let k = self.rng.random_number(1, dano.len() as i32) as usize;
        Some(dano[k - 1])
    }

    /// `NpcLanzaSpellSobreUser` con el hechizo elegido; la inmovilización de un guardia dura
    /// `DuracionInmovilizar` (y no los 20 s de `IntervaloParalizado`).
    fn guardia_lanza_hechizo(&mut self, ni: i16, ui: i16, al_lado: bool) -> VbResult<bool> {
        let Some(spell) = self.elegir_hechizo(ni, ui, al_lado) else {
            return Ok(false);
        };
        if self.tiene_objetos(651, 1, ui) {
            // `NpcLanzaUnSpell`: el objeto 651 protege de los hechizos de los NPC.
            return Ok(false);
        }
        let antes = self.users[ui as usize].flags.paralizado;
        let hp_antes = self.users[ui as usize].stats.min_hp;
        self.npc_lanza_spell_sobre_user(ni, ui, spell)?;
        self.rematar_debil(ui, hp_antes);
        if self.users[ui as usize].flags.muerto == 1 {
            return Ok(true);
        }
        let u = &mut self.users[ui as usize];
        if antes == 0 && u.flags.paralizado == 1 {
            // GameTimer: un tick cada 40 ms.
            let ticks = (self.data.defensa_guardias.duracion_inmovilizar / 40).clamp(1, 32_000);
            u.counters.paralisis = u.counters.paralisis.min(ticks as i16);
        }
        Ok(true)
    }

    /// `NivelDesafio`/`DanoMinimo` (D-270): si el golpe o el hechizo le sacó vida a un intruso
    /// de nivel menor al desafío, completa el daño hasta `DanoMinimo` % de su vida máxima.
    /// Con el valor por defecto (55 %), un golpe y un hechizo lo matan.
    fn rematar_debil(&mut self, ui: i16, hp_antes: i16) {
        let d = self.defensa();
        if d.nivel_desafio == 0 || d.dano_minimo_pct <= 0 {
            return;
        }
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1
            || u.stats.elv >= d.nivel_desafio
            || u.flags.privilegios & player_type::USER == 0
        {
            return;
        }
        let hecho = hp_antes as i32 - u.stats.min_hp as i32;
        if hecho <= 0 {
            return;
        }
        let objetivo = (u.stats.max_hp as i32 * d.dano_minimo_pct as i32 + 99) / 100;
        let extra = objetivo - hecho;
        if extra <= 0 {
            return;
        }
        let st = &mut self.users[ui as usize].stats;
        st.min_hp = (st.min_hp as i32 - extra).max(i16::MIN as i32) as i16;
        self.write_update_hp(ui);
        if self.users[ui as usize].stats.min_hp <= 0 {
            self.write(ui, &ServerPacket::NPCKillUser);
            self.user_die(ui);
        }
    }

    /// D-282: ¿el guardia ve `p` y está dentro de su correa?
    pub(crate) fn guardia_ve_y_alcanza(&self, ni: i16, p: WorldPos) -> bool {
        self.lo_ve(ni, p) && self.en_correa(ni, p)
    }

    /// D-282: un paso del guardia hacia `p`.
    pub(crate) fn guardia_paso_hacia(&mut self, ni: i16, p: WorldPos) -> VbResult<()> {
        self.paso_hacia(ni, p, 1)
    }

    /// IA del guardia defensor (reemplaza a `GuardiasAI` y al movimiento del VB6).
    pub fn defensa_guardia_ai(&mut self, ni: i16) -> VbResult<()> {
        self.fijar_puesto(ni);
        let mut obj = self.npcs[ni as usize].defensa.objetivo;
        if obj > 0 && !self.sigue_objetivo(ni, obj) {
            let n = &mut self.npcs[ni as usize];
            n.defensa.objetivo = 0;
            n.defensa.volviendo = true;
            n.defensa.pasos_vuelta = 0;
            n.target = 0;
            obj = 0;
            // Si lo habían atacado (`NPCAtacado` lo pasa a `NPCDEFENSA`), vuelve a lo de antes.
            self.restore_old_movement(ni);
        }
        if obj == 0 {
            if let Some(ui) = self.buscar_intruso(ni) {
                self.descubrir(ni, ui);
                obj = ui;
            }
        }
        if obj > 0 {
            return self.atacar_intruso(ni, obj);
        }
        // D-282: sin intrusos, contra la horda de la invasión.
        if self.opts.invasiones && self.guardia_contra_la_horda(ni)? {
            return Ok(());
        }
        if self.npcs[ni as usize].defensa.volviendo {
            return self.volver_al_puesto(ni);
        }
        // Sin intrusos: el movimiento del VB6 (al azar los de `Movement` 2, sin alejarse del
        // puesto; quietos los demás).
        let (mov, inmov, pos, puesto) = {
            let n = &self.npcs[ni as usize];
            (n.movement, n.flags.inmovilizado, n.pos, n.defensa.puesto)
        };
        if mov == tipo_ai::MUEVE_AL_AZAR && inmov == 0 && self.rng.random_number(1, 12) == 3 {
            if distancia(pos, puesto) > 3 {
                self.paso_hacia(ni, puesto, 0)?;
            } else {
                let h = self
                    .rng
                    .random_number(heading::NORTH as i32, heading::WEST as i32);
                self.move_npc_char(ni, h as u8);
            }
        }
        Ok(())
    }

    fn atacar_intruso(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let up = self.users[ui as usize].pos;
        let (np, lanza, proximo) = {
            let n = &self.npcs[ni as usize];
            (n.pos, n.flags.lanza_spells, n.defensa.proximo_hechizo)
        };
        let t = self.tactual();
        let h = direccion(np, up);
        if lanza > 0
            && self.npcs[ni as usize].can_attack == 1
            && t.wrapping_sub(proximo) >= 0
            && self.lo_ve(ni, up)
            && self.guardia_lanza_hechizo(ni, ui, h != 0)?
        {
            let iv = self.defensa().intervalo_hechizo;
            self.npcs[ni as usize].defensa.proximo_hechizo = t.wrapping_add(iv);
        }
        if !self.sigue_objetivo(ni, ui) {
            // Lo mató el hechizo.
            return Ok(());
        }
        if h != 0 {
            // D-330: inmovilizado sólo pega hacia donde mira, como los NPC del VB6 (AI_NPC.bas:71:
            // `If .flags.Inmovilizado = 0 Or headingloop = .Char.heading`). Antes giraba y pegaba
            // al que estuviera al lado: inmovilizarlo no servía para pegarle por la espalda. D-593: con
            // `inmovilizada_se_defiende`, otra vez al que tenga al lado, como lo pidió el dueño.
            let n = &self.npcs[ni as usize];
            if n.flags.inmovilizado == 1 && n.ch.heading != h as i32 && !self.opts.inmovilizada_se_defiende {
                return Ok(());
            }
            if self.npcs[ni as usize].can_attack == 1 {
                let hp_antes = self.users[ui as usize].stats.min_hp;
                if self.npc_ataca_user(ni, ui)? {
                    self.mirar(ni, h);
                    self.rematar_debil(ui, hp_antes);
                }
            }
            return Ok(());
        }
        if self.npcs[ni as usize].flags.inmovilizado == 0 {
            self.paso_hacia(ni, up, 1)?;
        }
        Ok(())
    }

    fn volver_al_puesto(&mut self, ni: i16) -> VbResult<()> {
        let (pos, puesto, pasos, inmov) = {
            let n = &self.npcs[ni as usize];
            (
                n.pos,
                n.defensa.puesto,
                n.defensa.pasos_vuelta,
                n.flags.inmovilizado,
            )
        };
        if pos == puesto || pasos >= MAX_PASOS_VUELTA {
            let n = &mut self.npcs[ni as usize];
            n.defensa.volviendo = false;
            n.defensa.pasos_vuelta = 0;
            return Ok(());
        }
        self.npcs[ni as usize].defensa.pasos_vuelta = pasos + 1;
        if inmov == 1 {
            return Ok(());
        }
        let h = direccion(pos, puesto);
        if h != 0 {
            self.move_npc_char(ni, h);
        } else {
            self.paso_hacia(ni, puesto, 0)?;
        }
        if self.npcs[ni as usize].pos == puesto {
            let n = &mut self.npcs[ni as usize];
            n.defensa.volviendo = false;
            n.defensa.pasos_vuelta = 0;
            let (b, hd) = (n.ch.body, n.ch.head);
            self.change_npc_char(ni, b, hd, heading::SOUTH as i32);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direccion_entre_vecinos() {
        let a = WorldPos {
            map: 1,
            x: 50,
            y: 50,
        };
        let b = |x, y| WorldPos { map: 1, x, y };
        assert_eq!(direccion(a, b(50, 49)), heading::NORTH);
        assert_eq!(direccion(a, b(51, 50)), heading::EAST);
        assert_eq!(direccion(a, b(50, 51)), heading::SOUTH);
        assert_eq!(direccion(a, b(49, 50)), heading::WEST);
        assert_eq!(direccion(a, b(51, 51)), 0);
        assert_eq!(direccion(a, a), 0);
    }
}
