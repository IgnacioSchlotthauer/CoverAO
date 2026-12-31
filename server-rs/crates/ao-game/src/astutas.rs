//! D-537 (`[compat] criaturas_astutas`): criaturas comunes que pelean mejor.
//!
//! En el VB6 todas hacen lo mismo: van derecho al primero que ven, se quedan quietas si otra les
//! tapa el paso y paralizadas se dejan matar los tres minutos que dura. Con la opción, cada una
//! hace lo que diga `NPCs.dat`:
//!
//! | Clave | Qué hace |
//! |---|---|
//! | `GuardaDistancia` | la que tira hechizos retrocede si se le acercan a menos de esas casillas (también la usan los jefes, D-535) |
//! | `Manada` | si le pegan avisa a [`AVISADAS`] de su especie, y entre varias rodean en vez de hacer fila |
//! | `Huye` | con ese % de vida o menos escapa [`HUYE_MS`], una sola vez |
//! | `SeSuelta` | segundos, más o menos, que aguanta paralizada antes de soltarse sola |
//! | `CuraAliados` | % de la vida que le devuelve a la más herida que tenga cerca, cada [`CURA_CADA_MS`] |
//!
//! `SeSuelta` acorta la parálisis en vez de cortarla de golpe: así la cuenta regresiva que se ve
//! sobre la criatura (D-454) dice la verdad.

use ao_data::consts::heading;
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

use crate::gamelogic::head_to_pos;
use crate::npc::tipo_ai;
use crate::send::SendTarget;
use crate::usuarios::chat_over_head;
use crate::world::World;

/// A cuántas avisa la que recibe el golpe, y hasta qué distancia.
pub const AVISADAS: usize = 2;
const ALCANCE_AVISO: i16 = 12;
/// Cada cuánto puede avisar y por cuánto tiempo van las avisadas.
const AVISA_CADA_MS: i32 = 10_000;
const VIENE_MS: i32 = 8_000;
pub const HUYE_MS: i32 = 2_500;
pub const CURA_CADA_MS: i32 = 8_000;
/// Cura a las que tienen menos de este % de vida.
const CURA_DESDE: i64 = 60;
/// Curar heridas graves y Remover parálisis (`Hechizos.dat`).
const HECHIZO_CURA: i32 = 5;
const HECHIZO_REMOVER: i32 = 10;
const COLOR_HECHIZO: i32 = 0x00FF_FF00;
const COLOR_ALERTA: i32 = 0x0000_60FF;

/// Lo que dice `NPCs.dat` y cómo viene.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Astucia {
    pub manada: bool,
    pub huye: i16,
    pub se_suelta: i16,
    pub cura: i16,
    /// Hasta cuándo escapa (`tactual`); `Some` desde que lo hizo.
    pub huye_hasta: Option<i32>,
    pub(crate) aviso: Option<i32>,
    /// La llamó otra de su especie: va aunque no lo vea.
    pub(crate) viene_hasta: Option<i32>,
    pub(crate) curo: Option<i32>,
    /// Se le acortó la parálisis: al terminar dice las palabras.
    pub(crate) suelta: bool,
}

impl World {
    fn astuta(&self, ni: i16) -> bool {
        self.opts.criaturas_astutas && self.npcs[ni as usize].maestro_user == 0
    }

    /// Lo que hace antes de pegar: escapar, ir adonde la llamaron o curar. `true`: gastó el turno.
    pub(crate) fn astuta_ai(&mut self, ni: i16) -> VbResult<bool> {
        if !self.astuta(ni) || self.npcs[ni as usize].flags.inmovilizado == 1 {
            return Ok(false);
        }
        Ok(self.escapa(ni)? || self.viene_por_aviso(ni)? || self.cura_a_otra(ni))
    }

    fn escapa(&mut self, ni: i16) -> VbResult<bool> {
        let ahora = self.tactual();
        let n = &self.npcs[ni as usize];
        if n.astucia.huye <= 0 {
            return Ok(false);
        }
        let de = n.flags.attacked_by;
        match n.astucia.huye_hasta {
            Some(hasta) if hasta.wrapping_sub(ahora) <= 0 => return Ok(false),
            Some(_) => {}
            None if n.stats.min_hp as i64 * 100 > n.stats.max_hp as i64 * n.astucia.huye as i64 || de <= 0 => return Ok(false),
            None => self.npcs[ni as usize].astucia.huye_hasta = Some(ahora.wrapping_add(HUYE_MS)),
        }
        if de <= 0 || self.users[de as usize].pos.map != self.npcs[ni as usize].pos.map {
            return Ok(false);
        }
        // Acorralada pelea.
        self.se_aleja(ni, self.users[de as usize].pos, false)
    }

    /// Un paso que la deje más lejos de `de`. `false`: no tiene por dónde.
    fn se_aleja(&mut self, ni: i16, de: WorldPos, sigue_peleando: bool) -> VbResult<bool> {
        if self.opts.caminan_bien {
            return self.paso_atras(ni, de, sigue_peleando);
        }
        let pos = self.npcs[ni as usize].pos;
        let lejos = |p: WorldPos| (p.x - de.x).pow(2) + (p.y - de.y).pow(2);
        let mut mejor: Option<(i16, u8)> = None;
        for h in heading::NORTH..=heading::WEST {
            let mut p = pos;
            head_to_pos(h as i32, &mut p);
            if lejos(p) > lejos(pos) && self.in_map_bounds(p.map, p.x, p.y) && self.puede_npc(p.map, p.x, p.y)? && mejor.map_or(true, |m| lejos(p) > m.0) {
                mejor = Some((lejos(p), h));
            }
        }
        let Some((_, h)) = mejor else { return Ok(false) };
        self.move_npc_char(ni, h);
        let p = self.npcs[ni as usize].pos;
        Ok((p.x, p.y) != (pos.x, pos.y))
    }

    fn viene_por_aviso(&mut self, ni: i16) -> VbResult<bool> {
        let n = &self.npcs[ni as usize];
        let Some(hasta) = n.astucia.viene_hasta else { return Ok(false) };
        let ui = n.flags.attacked_by;
        let sigue = hasta.wrapping_sub(self.tactual()) > 0
            && ui > 0
            && self.users[ui as usize].pos.map == n.pos.map
            && self.visible_vivo(ui);
        if !sigue || self.en_vision(ni, ui, None) {
            self.npcs[ni as usize].astucia.viene_hasta = None;
            return Ok(false);
        }
        self.paso_familiar(ni, self.users[ui as usize].pos)?;
        Ok(true)
    }

    /// `ui` le pegó a `ni`: si es de manada, llama a las que tenga cerca y no estén ocupadas.
    pub(crate) fn avisar_manada(&mut self, ni: i16, ui: i16) {
        if !self.astuta(ni) || !self.npcs[ni as usize].astucia.manada {
            return;
        }
        let ahora = self.tactual();
        let n = &self.npcs[ni as usize];
        if n.astucia.aviso.is_some_and(|t| ahora.wrapping_sub(t) < AVISA_CADA_MS) {
            return;
        }
        let (pos, numero) = (n.pos, n.numero);
        self.npcs[ni as usize].astucia.aviso = Some(ahora);
        let lejos = |p: WorldPos| (p.x - pos.x).abs().max((p.y - pos.y).abs());
        let mut cerca: Vec<(i16, i16)> = (1..=self.last_npc)
            .filter(|&k| {
                let o = &self.npcs[k as usize];
                k != ni
                    && o.flags.npc_active
                    && o.numero == numero
                    && o.pos.map == pos.map
                    && o.maestro_user == 0
                    && o.flags.attacked_by == 0
                    && o.flags.paralizado == 0
                    && lejos(o.pos) <= ALCANCE_AVISO
            })
            .map(|k| (lejos(self.npcs[k as usize].pos), k))
            .collect();
        cerca.sort_unstable();
        for (_, k) in cerca.into_iter().take(AVISADAS) {
            let o = &mut self.npcs[k as usize];
            o.flags.attacked_by = ui;
            o.movement = tipo_ai::NPC_DEFENSA;
            o.hostile = 1;
            o.astucia.viene_hasta = Some(ahora.wrapping_add(VIENE_MS));
            // Las que vienen no llaman a otras: si no, se junta el mapa entero.
            o.astucia.aviso = Some(ahora);
            let ci = o.ch.char_index;
            self.anotar_agresor(k, ui);
            self.send_data(SendTarget::ToNPCArea, k, &chat_over_head("¡!", ci, COLOR_ALERTA));
        }
    }

    fn cura_a_otra(&mut self, ni: i16) -> bool {
        let ahora = self.tactual();
        let n = &self.npcs[ni as usize];
        let a = &n.astucia;
        if a.cura <= 0 || n.can_attack != 1 || a.curo.is_some_and(|t| ahora.wrapping_sub(t) < CURA_CADA_MS) {
            return false;
        }
        let (pos, pct) = (n.pos, a.cura as i64);
        let vida = |k: i16| {
            let s = &self.npcs[k as usize].stats;
            s.min_hp as i64 * 100 / s.max_hp.max(1) as i64
        };
        let herida = (1..=self.last_npc)
            .filter(|&k| {
                let o = &self.npcs[k as usize];
                o.flags.npc_active
                    && o.pos.map == pos.map
                    && o.maestro_user == 0
                    && o.hostile == 1
                    && o.flags.reaparece_min == 0
                    && (o.pos.x - pos.x).abs() <= 8
                    && (o.pos.y - pos.y).abs() <= 6
                    && vida(k) < CURA_DESDE
            })
            .min_by_key(|&k| vida(k));
        let Some(k) = herida else { return false };
        let o = &mut self.npcs[k as usize];
        o.stats.min_hp = (o.stats.min_hp as i64 + o.stats.max_hp as i64 * pct / 100).min(o.stats.max_hp as i64) as i32;
        let n = &mut self.npcs[ni as usize];
        n.can_attack = 0;
        n.astucia.curo = Some(ahora);
        self.criatura_dice_hechizo(ni, k, HECHIZO_CURA);
        true
    }

    /// Las palabras de un hechizo que `ni` le tira a `otra`, con su sonido y su efecto.
    fn criatura_dice_hechizo(&mut self, ni: i16, otra: i16, hechizo: i32) {
        let Ok(sp) = self.data.spells.get(hechizo).cloned() else { return };
        let ci = self.npcs[ni as usize].ch.char_index;
        self.send_data(SendTarget::ToNPCArea, ni, &chat_over_head(&sp.palabras_magicas, ci, COLOR_HECHIZO));
        self.npc_wave(otra, sp.wav as i32);
        let hacia = self.npcs[otra as usize].ch.char_index;
        self.conjuro_fx(SendTarget::ToNPCArea, otra, (ci, hacia), &sp);
    }

    /// Un paso contra `ui`, según cómo pelee la criatura.
    pub(crate) fn perseguir(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let up = self.users[ui as usize].pos;
        if !self.astuta(ni) {
            return self.moverse_contra(ni, ui);
        }
        let n = &self.npcs[ni as usize];
        let (pos, distancia, manada) = (n.pos, n.invoca.distancia, n.astucia.manada);
        // A quien lleva la Orbe de Inhibición no le puede tirar nada: de lejos no hace nada, así que se acerca.
        let puede_de_lejos = !self.opts.caminan_bien || !self.tiene_objetos(651, 1, ui);
        if distancia > 0 && n.flags.lanza_spells > 0 && puede_de_lejos {
            let d = (up.x - pos.x).abs().max((up.y - pos.y).abs());
            if d <= distancia {
                // De cada tres turnos uno se queda: si no, no la alcanza nadie sin arco ni magia.
                if d < distancia && self.rng.random_number(1, 3) > 1 {
                    self.se_aleja(ni, up, true)?;
                }
                return Ok(());
            }
        }
        self.moverse_contra(ni, ui)?;
        let p = self.npcs[ni as usize].pos;
        if manada && !self.opts.caminan_bien && (p.x, p.y) == (pos.x, pos.y) && (up.x - pos.x).abs() + (up.y - pos.y).abs() > 1 {
            self.paso_familiar(ni, up)?;
        }
        Ok(())
    }

    /// Acorta la parálisis de la que se suelta sola. La primera vez la deja entre el 80 y el 120 %
    /// de `SeSuelta`; después sólo baja, así que no la vuelve a tocar.
    pub(crate) fn acortar_paralisis(&mut self, ni: i16) {
        let n = &self.npcs[ni as usize];
        if n.astucia.se_suelta <= 0 || !self.astuta(ni) || (n.flags.paralizado == 0 && n.flags.inmovilizado == 0) {
            return;
        }
        let tic = self.data.server_ini.intervalos.timer_ai.max(1);
        let tics = |pct: i32| (n.astucia.se_suelta as i32 * 10 * pct / tic).clamp(1, i16::MAX as i32);
        let (menos, mas) = (tics(80), tics(120));
        if n.contadores.paralisis as i32 > mas {
            let cuanto = self.rng.random_number(menos, mas) as i16;
            let n = &mut self.npcs[ni as usize];
            (n.contadores.paralisis, n.astucia.suelta) = (cuanto, true);
        }
    }

    /// Se le terminó la parálisis acortada: se la sacó ella.
    pub(crate) fn se_solto(&mut self, ni: i16) {
        if std::mem::take(&mut self.npcs[ni as usize].astucia.suelta) {
            self.criatura_dice_hechizo(ni, ni, HECHIZO_REMOVER);
        }
    }
}
