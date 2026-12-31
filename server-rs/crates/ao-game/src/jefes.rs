//! D-524 (`[compat] jefes_para_grupos`): los jefes (criaturas con `ReapareceMin`) se pelean en grupo.
//!
//! En el VB6 un jefe era una criatura más y un solo personaje lo anulaba:
//! - cada golpe cuerpo a cuerpo dejaba inmóvil a la criatura con probabilidad `Artes / 4` %
//!   durante `IntervaloParalizado` tics de IA, sin mirar `AfectaParalisis` (SistemaCombate.bas:717);
//! - llevar la Orbe de Inhibición le impedía tirar hechizos (AI_NPC.bas:859);
//! - perseguía al primero de la lista del mapa y no al que le pegaba (`IrUsuarioCercano`), así que
//!   nadie podía ponerse al frente;
//! - si tenía hechizos, tirarlos le gastaba el turno y casi nunca pegaba (`HostilMalvadoAI`).
//!
//! Con la opción un jefe no queda quieto por los golpes (ni por boleadoras o familiares) y los hechizos lo frenan
//! 3 segundos por minuto (D-593, [`PARALISIS_JEFE_MS`]), ve a los invisibles, no lo frenan la Orbe
//! de Inhibición ni la de la Ponzoña, va contra quien más daño le hizo ([`AMENAZA_CUERPO_A_CUERPO`]
//! veces más si pega de al lado: así el guerrero lo retiene) y alterna golpes y hechizos. El oro, que
//! iba entero al del último golpe, se reparte entre los que lo pelearon y sus parties.

use ao_data::consts::heading;
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

use crate::npc::Npc;
use crate::party::PARTY_MAXDISTANCIA;
use crate::world::World;

/// Cuánto más pesa el daño hecho pegado al jefe para elegir a quién atacar.
pub const AMENAZA_CUERPO_A_CUERPO: i64 = 3;
/// Lo que suma cada golpe cuerpo a cuerpo, acierte o no: los dragones esquivan mucho y si no el
/// guerrero no los retendría.
pub const AMENAZA_POR_GOLPE: i64 = 400;
/// Con el objetivo al lado, de cada 100 turnos cuántos son hechizos.
pub const HECHIZOS_AL_LADO: i32 = 25;
/// Qué parte de la amenaza total hay que haber hecho para cobrar sin estar en la party de otro que
/// cobra: uno de cada tantos.
pub const PARTE_PARA_COBRAR: i64 = 20;

/// D-593: cuánto queda quieto un jefe con Paralizar o Inmovilizar, y cada cuánto se puede.
pub const PARALISIS_JEFE_MS: i32 = 3_000;
pub const PARALISIS_JEFE_CADA_MS: i32 = 60_000;

impl World {
    /// Los tics que Paralizar o Inmovilizar frenan a `ni`, o por qué no se puede.
    pub(crate) fn freno_a_criatura(&self, ni: i16, sp: &ao_data::spells::Hechizo) -> Result<i16, String> {
        if self.opts.jefes_se_paralizan && self.es_jefe(ni) {
            let falta = self.npcs[ni as usize].contadores.resiste_hasta.map_or(0, |t| t.wrapping_sub(self.tactual()));
            return if falta > 0 {
                Err(format!("Resiste: recién en {} segundos se lo puede frenar otra vez.", (falta + 999) / 1000))
            } else {
                Ok((PARALISIS_JEFE_MS / self.data.server_ini.intervalos.timer_ai.max(1)).clamp(1, i16::MAX as i32) as i16)
            };
        }
        if self.npc_inmune_a_paralisis(ni) {
            return Err("La criatura es inmune a este hechizo.".into());
        }
        Ok(self.tics_de_hechizo_npc(sp))
    }

    /// `ni` quedó quieta por un hechizo: si es un jefe, desde ahora corre el minuto.
    pub(crate) fn freno_puesto(&mut self, ni: i16) {
        if self.es_jefe(ni) {
            self.npcs[ni as usize].contadores.resiste_hasta = Some(self.tactual().wrapping_add(PARALISIS_JEFE_CADA_MS));
        }
    }

    /// ¿Es un jefe y rigen las reglas de esta opción?
    pub fn es_jefe(&self, ni: i16) -> bool {
        self.opts.jefes_para_grupos && {
            let n = &self.npcs[ni as usize];
            n.flags.reaparece_min > 0 && n.maestro_user == 0
        }
    }

    /// ¿No la dejan quieta los golpes, las boleadoras ni los familiares? (`AfectaParalisis` o jefe). Los hechizos de los
    /// jugadores: [`Self::freno_a_criatura`].
    pub fn npc_inmune_a_paralisis(&self, ni: i16) -> bool {
        self.npcs[ni as usize].flags.afecta_paralisis != 0 || self.es_jefe(ni)
    }

    /// Anota el daño que `ui` le hizo a un jefe.
    pub fn sumar_amenaza(&mut self, ni: i16, ui: i16, dano: i32) {
        if dano <= 0 {
            return;
        }
        if !self.es_jefe(ni) {
            // D-535: pegarle a una que llamó el jefe es pelear con el jefe.
            let jefe = self.npcs[ni as usize].maestro_npc;
            if jefe > 0 && self.es_jefe(jefe) {
                self.anotar_amenaza(jefe, ui, dano as i64);
            }
            return;
        }
        let peso = if self.al_lado(ni, ui) { AMENAZA_CUERPO_A_CUERPO } else { 1 };
        self.anotar_amenaza(ni, ui, dano as i64 * peso);
    }

    /// Un golpe cuerpo a cuerpo a un jefe, haya acertado o no.
    pub fn amenaza_por_golpe(&mut self, ni: i16, ui: i16) {
        if self.es_jefe(ni) && self.al_lado(ni, ui) {
            self.anotar_amenaza(ni, ui, AMENAZA_POR_GOLPE);
        }
    }

    fn anotar_amenaza(&mut self, ni: i16, ui: i16, cuanta: i64) {
        let lista = &mut self.npcs[ni as usize].amenaza;
        match lista.iter_mut().find(|a| a.0 == ui) {
            Some(a) => a.1 = a.1.saturating_add(cuanta),
            None => lista.push((ui, cuanta)),
        }
    }

    pub(crate) fn al_lado(&self, ni: i16, ui: i16) -> bool {
        let (a, b) = (self.npcs[ni as usize].pos, self.users[ui as usize].pos);
        a.map == b.map && (a.x - b.x).abs() + (a.y - b.y).abs() == 1
    }

    /// ¿El jefe puede ir contra `ui`? A los invisibles los ve.
    fn jefe_puede_con(&self, ni: i16, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.pos.map == self.npcs[ni as usize].pos.map
            && u.flags.user_logged
            && u.flags.muerto == 0
            && u.flags.admin_perseguible
            && (self.en_vision(ni, ui, None) || self.da_la_vuelta_por(ni, ui))
    }

    /// A quién ataca: el primero que le pegó (D-621), después el de más amenaza a la vista; si nadie le pegó todavía, el más
    /// cercano.
    pub fn objetivo_de_jefe(&mut self, ni: i16) -> Option<i16> {
        if let Some(primero) = self.primer_agresor(ni, |w, q| q > 0 && w.jefe_puede_con(ni, q)) {
            return Some(primero);
        }
        let mut lista = std::mem::take(&mut self.npcs[ni as usize].amenaza);
        lista.retain(|a| self.jefe_puede_con(ni, a.0));
        let mayor = lista.iter().max_by_key(|a| a.1).map(|a| a.0);
        self.npcs[ni as usize].amenaza = lista;
        mayor.or_else(|| {
            let p = self.npcs[ni as usize].pos;
            let lejos = |ui: i16| {
                let u = self.users[ui as usize].pos;
                (u.x - p.x).abs() + (u.y - p.y).abs()
            };
            let mapa = self.conn_groups.get(p.map as usize)?;
            mapa.iter().copied().filter(|&ui| self.jefe_puede_con(ni, ui)).min_by_key(|&ui| lejos(ui))
        })
    }

    /// Un turno de IA de un jefe. `false`: no hay a quién atacar y sigue la IA de siempre.
    pub(crate) fn jefe_ai(&mut self, ni: i16) -> VbResult<bool> {
        let Some(ui) = self.objetivo_de_jefe(ni) else {
            self.npcs[ni as usize].zona.ultimo = None; // la próxima pelea empieza de cero
            return Ok(false);
        };
        let lo_ve = self.en_vision(ni, ui, None);
        if self.invocador_turno(ni)? || lo_ve && self.zona_turno(ni, ui)? {
            return Ok(true); // D-535, D-536
        }
        let up = self.users[ui as usize].pos;
        if self.al_lado(ni, ui) {
            self.jefe_pega(ni, ui)?;
            return Ok(true);
        }
        if lo_ve && self.npcs[ni as usize].flags.lanza_spells > 0 {
            self.npc_lanza_un_spell(ni, ui)?;
        }
        // D-535: el que pelea de lejos no se arrima.
        let (p, lejos) = (self.npcs[ni as usize].pos, self.npcs[ni as usize].invoca.distancia);
        if self.opts.jefes_que_invocan && (up.x - p.x).abs().max((up.y - p.y).abs()) <= lejos {
            if self.opts.caminan_bien {
                self.mirar_a(ni, up);
            }
            return Ok(true);
        }
        let quieto = self.npcs[ni as usize].flags.inmovilizado == 1;
        if self.users[ui as usize].flags.muerto == 0 && (quieto || !self.jefe_avanza(ni, ui, up)?) {
            if self.opts.caminan_bien {
                self.mirar_a(ni, up);
            }
            // Le cierran el paso, o está inmovilizado: le pega al que tiene al lado.
            let vecino = self.npcs[ni as usize].amenaza.iter().filter(|a| self.al_lado(ni, a.0)).max_by_key(|a| a.1);
            if let Some(v) = vecino.map(|a| a.0) {
                self.jefe_pega(ni, v)?;
            }
        }
        Ok(true)
    }

    fn jefe_pega(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        if self.npcs[ni as usize].can_attack != 1 {
            return Ok(());
        }
        let (a, b) = (self.npcs[ni as usize].pos, self.users[ui as usize].pos);
        let h = match (b.x - a.x, b.y - a.y) {
            (_, -1) => heading::NORTH,
            (1, _) => heading::EAST,
            (_, 1) => heading::SOUTH,
            _ => heading::WEST,
        };
        self.mirar(ni, h);
        if self.npcs[ni as usize].flags.lanza_spells > 0 && self.rng.random_number(1, 100) <= HECHIZOS_AL_LADO {
            self.npc_lanza_un_spell(ni, ui)?;
        }
        // Si no tenía nada útil para tirar, el turno sigue disponible (`hechizos_npc`).
        self.npc_ataca_user(ni, ui)?;
        Ok(())
    }

    /// Quiénes cobran el oro de un jefe que mató `ui`: los que pelearon de verdad y sus compañeros de
    /// party que estén cerca, aunque hayan muerto en la pelea (el clérigo no hace daño).
    fn cobran_del_jefe(&self, jefe: &Npc, ui: i16) -> Vec<i16> {
        self.pelearon_con_el_jefe(jefe, ui).into_iter().map(|p| p.0).collect()
    }

    /// Los mismos, y si hicieron su parte de la pelea (`true`) o son compañeros de uno que la hizo, o el que dio el último golpe.
    pub(crate) fn pelearon_con_el_jefe(&self, jefe: &Npc, ui: i16) -> Vec<(i16, bool)> {
        let cerca = |u: i16| {
            let (a, b) = (self.users[u as usize].pos, jefe.pos);
            self.users[u as usize].flags.user_logged
                && a.map == b.map
                && (((a.x - b.x).pow(2) + (a.y - b.y).pow(2)) as f64).sqrt() <= PARTY_MAXDISTANCIA
        };
        let total: i64 = jefe.amenaza.iter().map(|a| a.1).sum();
        let alcanza = |cuanta: i64| cuanta.saturating_mul(PARTE_PARA_COBRAR) >= total;
        let mut cobran = vec![(ui, alcanza(jefe.amenaza.iter().find(|a| a.0 == ui).map_or(0, |a| a.1)))];
        for &(u, cuanta) in &jefe.amenaza {
            if alcanza(cuanta) && cerca(u) && !cobran.iter().any(|c| c.0 == u) {
                cobran.push((u, true));
            }
        }
        for k in 0..cobran.len() {
            let pi = self.users[cobran[k].0 as usize].party_index;
            let Some(Some(p)) = self.parties.get(pi.max(0) as usize).filter(|_| pi > 0) else {
                continue;
            };
            for m in p.members {
                if m.user_index > 0 && cerca(m.user_index) && !cobran.iter().any(|c| c.0 == m.user_index) {
                    cobran.push((m.user_index, false));
                }
            }
        }
        cobran
    }

    /// Reparte el oro de un jefe en partes iguales. `false`: no es un jefe o no hay a quién pagarle.
    pub fn repartir_oro_de_jefe(&mut self, jefe: &Npc, ui: i16) -> VbResult<bool> {
        if !self.opts.jefes_para_grupos || ui <= 0 || jefe.give_gld <= 0 || jefe.flags.reaparece_min == 0 {
            return Ok(false);
        }
        let cobran = self.cobran_del_jefe(jefe, ui);
        self.repartir_oro(&cobran, jefe.give_gld, &format!(" de {}", jefe.name))?;
        Ok(true)
    }

    /// Un paso hacia el objetivo; si algo lo tapa, busca un camino. Devuelve si se movió.
    pub(crate) fn jefe_avanza(&mut self, ni: i16, ui: i16, donde: WorldPos) -> VbResult<bool> {
        if self.opts.caminan_bien {
            return self.paso_contra(ni, ui);
        }
        let antes = self.npcs[ni as usize].pos;
        let movio = |w: &World| (w.npcs[ni as usize].pos.x, w.npcs[ni as usize].pos.y) != (antes.x, antes.y);
        self.moverse_hacia(ni, donde)?;
        if movio(self) {
            return Ok(true);
        }
        let pf = &mut self.npcs[ni as usize].pfinfo;
        pf.target = (donde.y, donde.x);
        pf.target_user = ui;
        self.seek_path(ni)?;
        let pf = &self.npcs[ni as usize].pfinfo;
        if !pf.no_path && pf.path_lenght > 0 {
            self.follow_path(ni)?;
        }
        Ok(movio(self))
    }
}
