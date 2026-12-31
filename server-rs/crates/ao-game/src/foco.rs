//! A quién ataca una criatura (P-302, D-621).
//!
//! El VB6 no lo recuerda: en cada turno le pega al primero que encuentra al lado, persigue al primero de la lista del mapa que
//! tenga a la vista y, si la atacan varios, se queda con el último. Con `foco_al_primero` va contra el primero que le pegó hasta
//! que muere, se hace invisible o sale de su vista; ahí pasa al que le siguió. La hostil a la que nadie le pegó elige al más
//! cercano y no lo cambia mientras lo vea. Los guardias de las ciudades y las mascotas tienen su propia IA.

use crate::consts::{RANGO_VISION_X, RANGO_VISION_Y};
use crate::npc::tipo_ai;
use crate::world::World;
use ao_data::consts::{heading, npc_type};
use ao_data::maps::WorldPos;
use vb6compat::VbResult;

/// Los que atacaron a una criatura, en orden, y a quién persigue si todavía no la atacó nadie.
#[derive(Debug, Clone, Default)]
pub struct Foco {
    /// Usuarios; las mascotas y familiares, con el número de NPC en negativo.
    agresores: Vec<i16>,
    visto: i16,
    /// D-655: contra quién va mientras rodea una pared y no lo ve, y hasta cuándo.
    pub(crate) vuelta: Option<(i16, i32)>,
}

impl World {
    /// `quien` (usuario, o el negativo de una mascota) atacó a la criatura `ni`.
    pub(crate) fn anotar_agresor(&mut self, ni: i16, quien: i16) {
        if !self.opts.foco_al_primero || self.npcs[ni as usize].maestro_user != 0 {
            return;
        }
        let lista = &mut self.npcs[ni as usize].foco.agresores;
        if !lista.contains(&quien) {
            lista.push(quien);
        }
    }

    /// `quien` pasa a ser el primero (Provocar del familiar, D-351).
    pub(crate) fn poner_primero(&mut self, ni: i16, quien: i16) {
        if !self.opts.foco_al_primero || self.npcs[ni as usize].maestro_user != 0 {
            return;
        }
        let lista = &mut self.npcs[ni as usize].foco.agresores;
        lista.retain(|&q| q != quien);
        lista.insert(0, quien);
    }

    /// El primero que le pegó a `ni` entre los que cumplen `sirve`; los demás se olvidan.
    pub(crate) fn primer_agresor(&mut self, ni: i16, sirve: impl Fn(&Self, i16) -> bool) -> Option<i16> {
        let mut lista = std::mem::take(&mut self.npcs[ni as usize].foco.agresores);
        lista.retain(|&q| sirve(self, q));
        let primero = lista.first().copied();
        self.npcs[ni as usize].foco.agresores = lista;
        primero
    }

    fn a_la_vista(&self, ni: i16, p: WorldPos) -> bool {
        let n = self.npcs[ni as usize].pos;
        n.map == p.map && (n.x - p.x).abs() <= RANGO_VISION_X && (n.y - p.y).abs() <= RANGO_VISION_Y
    }

    fn sigue_en_la_pelea(&self, ni: i16, quien: i16) -> bool {
        if quien > 0 {
            let u = &self.users[quien as usize];
            return u.flags.user_logged && self.visible_vivo(quien) && (self.a_la_vista(ni, u.pos) || self.da_la_vuelta_por(ni, quien));
        }
        let m = &self.npcs[-quien as usize];
        m.flags.npc_active && m.maestro_user > 0 && (self.a_la_vista(ni, m.pos) || self.da_la_vuelta_por(ni, quien))
    }

    /// La hostil a la que nadie le pegó: el que ya perseguía, o el más cercano. Si tiene a uno al lado y el otro está lejos,
    /// el de al lado. Las que no persiguen (`Movement` distinto de 3) sólo miran al lado.
    fn elegir_presa(&mut self, ni: i16) -> Option<i16> {
        let n = &self.npcs[ni as usize];
        if n.flags.old_hostil == 0 || n.stats.alineacion == 0 {
            return None;
        }
        let como = n.flags.old_movement;
        let persigue = como == tipo_ai::NPC_MALO_ATACA_USERS_BUENOS || self.opts.caminan_bien && como == tipo_ai::NPC_PATHFINDING;
        let (pos, visto) = (n.pos, n.foco.visto);
        let mut mejor: Option<(i16, i16)> = None;
        for ui in self.conn_groups.get(pos.map as usize).cloned().unwrap_or_default() {
            let u = &self.users[ui as usize];
            if !self.a_la_vista(ni, u.pos) && !(ui == visto && self.da_la_vuelta_por(ni, ui)) {
                continue;
            }
            if !self.visible_vivo(ui) || !u.flags.admin_perseguible {
                // Como `IrUsuarioCercano`: al GM lo persigue desde el turno siguiente.
                self.users[ui as usize].flags.admin_perseguible = true;
                continue;
            }
            let lejos = (u.pos.x - pos.x).abs() + (u.pos.y - pos.y).abs();
            // Primero el de al lado, después el que ya perseguía y al final el más cercano.
            let orden = match (lejos, ui == visto) {
                (1, true) => 0,
                (1, false) => 1,
                (_, true) => 2,
                (l, false) => l + 1,
            };
            if (persigue || lejos == 1) && mejor.map_or(true, |m| orden < m.0) {
                mejor = Some((orden, ui));
            }
        }
        mejor.map(|m| m.1)
    }

    /// Un turno de IA con foco. `None`: no le corresponde, sigue la IA de siempre. `Some(false)`: no tiene contra quién pelear
    /// (o es contra una mascota) y falta que se mueva. `Some(true)`: ya jugó.
    pub(crate) fn foco_ai(&mut self, ni: i16) -> VbResult<Option<bool>> {
        let n = &self.npcs[ni as usize];
        let guardia = [npc_type::GUARDIA_REAL as i32, npc_type::GUARDIAS_CAOS as i32].contains(&n.npc_type);
        if !self.opts.foco_al_primero || n.maestro_user != 0 || guardia {
            return Ok(None);
        }
        let agresor = self.primer_agresor(ni, |w, q| w.sigue_en_la_pelea(ni, q));
        let objetivo = agresor.or_else(|| self.elegir_presa(ni));
        self.npcs[ni as usize].foco.visto = if agresor.is_none() { objetivo.unwrap_or(0) } else { 0 };
        match objetivo {
            Some(ui) if ui > 0 => {
                self.npcs[ni as usize].target = ui as i32;
                self.pelear_con(ni, ui)?;
                Ok(Some(true))
            }
            Some(mascota) => {
                let n = &mut self.npcs[ni as usize];
                n.target = 0;
                n.target_npc = -mascota as i32;
                n.movement = tipo_ai::NPC_ATACA_NPC;
                Ok(Some(false))
            }
            None => {
                self.npcs[ni as usize].target = 0;
                if self.npcs[ni as usize].movement == tipo_ai::NPC_DEFENSA {
                    self.restore_old_movement(ni);
                }
                if self.npcs[ni as usize].hostile != 0 {
                    self.pega_a_mascota_al_lado(ni)?;
                }
                Ok(Some(false))
            }
        }
    }

    fn pelear_con(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        if self.npcs[ni as usize].movement == tipo_ai::NPC_ATACA_NPC {
            // Una mascota la distrajo, pero no fue la primera.
            self.npcs[ni as usize].movement = tipo_ai::NPC_DEFENSA;
        }
        let vivo = |w: &World| w.users[ui as usize].flags.muerto == 0;
        let quieta = self.npcs[ni as usize].flags.inmovilizado == 1;
        let (lanza, guarda_distancia) = {
            let n = &self.npcs[ni as usize];
            (n.flags.lanza_spells > 0, n.invoca.distancia > 0)
        };
        let al_lado = self.al_lado(ni, ui);
        if self.opts.caminan_bien {
            return self.pelear_caminando_bien(ni, ui, (al_lado, lanza, quieta, guarda_distancia));
        }
        if al_lado {
            self.pega_al_lado(ni, ui)?;
            // La que pelea de lejos se aleja; las demás se quedan pegándole.
            if !guarda_distancia || !lanza {
                return Ok(());
            }
        } else if lanza {
            self.npc_lanza_un_spell(ni, ui)?;
        }
        if !vivo(self) || !self.npcs[ni as usize].flags.npc_active {
            return Ok(());
        }
        let antes = self.npcs[ni as usize].pos;
        if !quieta && self.npcs[ni as usize].flags.old_movement == tipo_ai::NPC_PATHFINDING {
            self.jefe_avanza(ni, ui, self.users[ui as usize].pos)?;
        } else if !quieta {
            self.perseguir(ni, ui)?;
        }
        let p = self.npcs[ni as usize].pos;
        if al_lado || (p.x, p.y) != (antes.x, antes.y) {
            return Ok(());
        }
        self.pega_al_que_estorba(ni)
    }

    /// D-655: pega o camina, no las dos cosas en el mismo turno, y si se queda donde está mira a su objetivo.
    fn pelear_caminando_bien(&mut self, ni: i16, ui: i16, (al_lado, lanza, quieta, distancia): (bool, bool, bool, bool)) -> VbResult<()> {
        let antes = self.npcs[ni as usize].pos;
        let podia = self.npcs[ni as usize].can_attack == 1;
        if al_lado {
            self.pega_al_lado(ni, ui)?;
        } else if lanza && self.en_vision(ni, ui, None) {
            self.npc_lanza_un_spell(ni, ui)?;
        }
        if self.users[ui as usize].flags.muerto != 0 || !self.npcs[ni as usize].flags.npc_active {
            return Ok(());
        }
        // La que pelea de lejos se aleja cuando no tiene con qué pegar; las demás se quedan pegándole.
        if al_lado && (podia || !distancia || !lanza) {
            return Ok(());
        }
        if !quieta {
            self.perseguir(ni, ui)?;
        }
        let p = self.npcs[ni as usize].pos;
        if (p.x, p.y) != (antes.x, antes.y) {
            return Ok(());
        }
        self.mirar_a(ni, self.users[ui as usize].pos);
        if al_lado {
            return Ok(());
        }
        self.pega_al_que_estorba(ni)
    }

    fn pega_al_que_estorba(&mut self, ni: i16) -> VbResult<()> {
        let p = self.npcs[ni as usize].pos;
        // Quieta, o le cierran el paso: le pega al que tenga al lado, sin olvidarse del primero.
        let vecinos: Vec<i16> = self.conn_groups.get(p.map as usize).cloned().unwrap_or_default();
        let vecino = vecinos.into_iter().find(|&o| self.al_lado(ni, o) && self.visible_vivo(o));
        match vecino {
            Some(o) => self.pega_al_lado(ni, o),
            None => self.pega_a_mascota_al_lado(ni),
        }
    }

    /// El turno del VB6 contra el que tiene al lado (`HostilMalvadoAI`, AI_NPC.bas:119): hechizo, golpe, o uno de los dos si
    /// `AtacaDoble`.
    fn pega_al_lado(&mut self, ni: i16, ui: i16) -> VbResult<()> {
        let (a, b) = (self.npcs[ni as usize].pos, self.users[ui as usize].pos);
        let h = crate::guardias::direccion(a, b);
        if self.vecino(ni, h).is_none() {
            return Ok(()); // inmovilizada y mirando para otro lado
        }
        let (lanza, doble) = {
            let f = &self.npcs[ni as usize].flags;
            (f.lanza_spells != 0, f.ataca_doble != 0)
        };
        if self.opts.caminan_bien {
            self.mirar(ni, h);
        }
        if lanza && !(doble && self.rng.random_number(0, 1) != 0) {
            self.mirar(ni, h);
            self.npc_lanza_un_spell(ni, ui)?;
            if self.users[ui as usize].flags.muerto != 0 {
                return Ok(());
            }
        }
        if self.npc_ataca_user(ni, ui)? {
            self.mirar(ni, h);
        }
        Ok(())
    }

    fn pega_a_mascota_al_lado(&mut self, ni: i16) -> VbResult<()> {
        for h in heading::NORTH..=heading::WEST {
            let Some(p) = self.vecino(ni, h) else { continue };
            let m = self.tile(p.map, p.x, p.y)?.npc_index;
            if m > 0 && self.npcs[m as usize].maestro_user > 0 && self.npcs[m as usize].flags.paralizado == 0 {
                self.mirar(ni, h);
                return self.npc_ataca_npc(ni, m, false);
            }
        }
        Ok(())
    }
}
