//! D-649 (P-322, pedido del dueño): las flechas hacen lo que dice su nombre.
//!
//! En `obj.dat` la Envenenante, la Incendiaria y la Paralizante sólo se distinguían por `SubTipo`, que el VB6 no lee:
//! pegaban 1-3 y nada más. Con `[compat] flechas_con_efecto`, la que acierta hace además lo de su dato:
//!
//! - `Envenena=1..5`: envenena, con esa fuerza (la del hechizo Envenenar es 2). A una criatura el veneno le saca un
//!   porcentaje de la vida: el de la flecha tiene tope ([`crate::ai_npc::VENENO_DE_FLECHA_TOPE`]).
//! - `Quema=N`: saca N de vida por segundo durante `DuracionEfecto` milisegundos. Otra flecha empieza la cuenta de
//!   nuevo, no la suma. La muerte y la experiencia son del que tiró.
//! - `Paraliza=1`: a una criatura la paraliza y a un jugador lo inmoviliza (D-523), `DuracionEfecto` milisegundos. Sigue
//!   las reglas de las demás parálisis: la pausa entre dos, la diferencia de nivel, los inmunes, y a un jefe 3 segundos
//!   por minuto (D-593).
//!
//! `ProbEfecto` es de cada cuántas que aciertan lo hace, en %; sin el dato, todas.

use ao_data::consts::obj_type::OT_FLECHAS;
use ao_protocol::ServerPacket;
use vb6compat::{VbError, VbResult};

use crate::consts::trigger6;
use crate::hechizos::intensidad_veneno;
use crate::pelea_bajos::{Paralizador, TIC_MS};
use crate::send::{font, SendTarget};
use crate::world::World;

/// Los hechizos con los que se ve y se oye cada efecto.
const COMO_ENVENENAR: i16 = 4;
const COMO_PARALIZAR: i16 = 9;
const COMO_INMOVILIZAR: i16 = 24;
const COMO_INCINERAR: i16 = 56;
/// Lo que espera una criatura, después de soltarse, para que otra flecha la paralice (como los nudillos, D-411).
const PAUSA_CRIATURA_MS: u32 = 2_000;

/// A quién le pasa: el jugador y su nombre, o la criatura y cuál es ([`crate::npc::Npc::nacio`]). El lugar de la lista
/// lo puede ocupar otro.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Blanco {
    Jugador(i16, String),
    Criatura(i16, u32),
}

/// Alguien que se está quemando.
#[derive(Debug, Clone)]
pub struct Fuego {
    id: u32,
    blanco: Blanco,
    /// El que tiró, con su nombre.
    por: (i16, String),
    /// Dónde empezó: si uno de los dos se va del mapa, o entra o sale de una arena, se apaga.
    mapa: i16,
    arena: u8,
    dano: i16,
    segundos: i32,
}

/// Lo que hace una flecha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Efecto {
    Envenena(u8),
    Quema { dano: i16, segundos: i32 },
    Paraliza { ms: i32 },
}

impl World {
    /// ¿`oi` es una flecha con un efecto de estos?
    pub(crate) fn flecha_con_efecto(&self, oi: i16) -> bool {
        self.efecto_de_flecha(oi).is_some()
    }

    fn efecto_de_flecha(&self, oi: i16) -> Option<Efecto> {
        if !self.opts.flechas_con_efecto || oi <= 0 {
            return None;
        }
        let o = self.obj(oi).ok().filter(|o| o.obj_type == OT_FLECHAS)?;
        if o.quema > 0 {
            Some(Efecto::Quema { dano: o.quema, segundos: (o.duracion_efecto / 1000).max(1) })
        } else if o.paraliza > 0 {
            Some(Efecto::Paraliza { ms: o.duracion_efecto })
        } else if o.envenena > 0 {
            Some(Efecto::Envenena(intensidad_veneno(o.envenena)))
        } else {
            None
        }
    }

    /// El efecto de la flecha que acaba de acertar `ui`, si esta vez sale.
    fn efecto_del_flechazo(&mut self, ui: i16) -> Option<Efecto> {
        let inv = &self.users[ui as usize].invent;
        let (arma, flecha) = (inv.weapon_eqp_obj_index, inv.municion_eqp_obj_index);
        if arma <= 0 || self.obj(arma).ok()?.proyectil != 1 {
            return None;
        }
        let e = self.efecto_de_flecha(flecha)?;
        let prob = match self.obj(flecha).ok()?.prob_efecto {
            0 => 100,
            p => p as i32,
        };
        (prob >= 100 || self.rng.random_number(1, 100) <= prob).then_some(e)
    }

    /// `ui` le acertó a `vic`, que sigue con vida.
    pub(crate) fn flechazo_a_usuario(&mut self, ui: i16, vic: i16) -> VbResult<()> {
        let Some(e) = self.efecto_del_flechazo(ui) else { return Ok(()) };
        let (yo, el) = (self.users[ui as usize].name.clone(), self.users[vic as usize].name.clone());
        match e {
            Efecto::Envenena(fuerza) => {
                let f = &mut self.users[vic as usize].flags;
                let ya = f.envenenado;
                f.envenenado = ya.max(fuerza);
                if ya == 0 {
                    self.se_ve_como(COMO_ENVENENAR, vic, true, true);
                    self.write_console_msg(2, ui, &format!("¡Tu flecha envenenó a {el}!"), font::FIGHT);
                    self.write_console_msg(2, vic, &format!("¡La flecha de {yo} te envenenó!"), font::FIGHT);
                }
            }
            Efecto::Quema { dano, segundos } => {
                if self.prender(ui, Blanco::Jugador(vic, el.clone()), dano, segundos) {
                    self.se_ve_como(COMO_INCINERAR, vic, true, true);
                    self.write_console_msg(2, ui, &format!("¡Tu flecha prendió fuego a {el}!"), font::FIGHT);
                    self.write_console_msg(2, vic, &format!("¡La flecha de {yo} te prendió fuego!"), font::FIGHT);
                }
            }
            Efecto::Paraliza { ms } => {
                if self.no_se_deja_paralizar(vic) {
                    return Ok(());
                }
                let tics = self.tics_de_paralisis(Paralizador::Usuario(ui), vic, (ms / TIC_MS).clamp(1, i16::MAX as i32) as i16);
                let ahora = self.get_tick_count();
                let u = &mut self.users[vic as usize];
                (u.flags.paralizado, u.flags.inmovilizado) = (1, 1);
                u.counters.paralisis = tics;
                u.flags.golpe_paraliza_hasta = ahora.wrapping_add(tics.max(0) as u32 * TIC_MS as u32 + PAUSA_CRIATURA_MS);
                self.write(vic, &ServerPacket::ParalizeOK);
                self.se_ve_como(COMO_INMOVILIZAR, vic, true, true);
                self.write_console_msg(2, ui, &format!("¡Tu flecha inmovilizó a {el}!"), font::FIGHT);
                self.write_console_msg(2, vic, &format!("¡La flecha de {yo} te inmovilizó! Podés girar, pegar y lanzar hechizos."), font::FIGHT);
            }
        }
        Ok(())
    }

    /// `ui` le acertó a la criatura `ni`, la que nació con `nacio`.
    pub(crate) fn flechazo_a_criatura(&mut self, ui: i16, ni: i16, nacio: u32) {
        let n = &self.npcs[ni as usize];
        if !n.flags.npc_active || n.nacio != nacio || n.stats.min_hp <= 0 {
            return;
        }
        let Some(e) = self.efecto_del_flechazo(ui) else { return };
        match e {
            Efecto::Envenena(fuerza) => {
                if !self.npcs[ni as usize].envenenar(fuerza, true) {
                    self.se_ve_como(COMO_ENVENENAR, ni, false, true);
                    self.write_console_msg(2, ui, "¡Tu flecha envenenó a la criatura!", font::FIGHT);
                }
            }
            Efecto::Quema { dano, segundos } => {
                if self.prender(ui, Blanco::Criatura(ni, nacio), dano, segundos) {
                    self.se_ve_como(COMO_INCINERAR, ni, false, true);
                    self.write_console_msg(2, ui, "¡Tu flecha prendió fuego a la criatura!", font::FIGHT);
                }
            }
            Efecto::Paraliza { ms } => self.flecha_paraliza_criatura(ui, ni, ms),
        }
    }

    fn flecha_paraliza_criatura(&mut self, ui: i16, ni: i16, ms: i32) {
        let ahora = self.get_tick_count();
        let f = &self.npcs[ni as usize].flags;
        if f.paralizado != 0 || f.inmovilizado != 0 || ahora < f.golpe_paraliza_hasta {
            return;
        }
        let jefe = self.es_jefe(ni);
        let tics = match self.freno_a_criatura(ni, &Default::default()) {
            Ok(del_jefe) if jefe => del_jefe,
            Ok(_) => (ms / self.data.server_ini.intervalos.timer_ai.max(1) - 1).clamp(1, i16::MAX as i32) as i16,
            Err(m) => {
                if jefe {
                    self.write_console_msg(2, ui, &m, font::INFO);
                }
                return;
            }
        };
        let n = &mut self.npcs[ni as usize];
        (n.flags.paralizado, n.flags.inmovilizado) = (1, 0);
        n.contadores.paralisis = tics;
        n.flags.golpe_paraliza_hasta = ahora.wrapping_add(ms.max(0) as u32 + PAUSA_CRIATURA_MS);
        self.freno_puesto(ni);
        self.avisar_estado_npc(ni);
        self.se_ve_como(COMO_PARALIZAR, ni, false, true);
        self.write_console_msg(2, ui, "¡Tu flecha paralizó a la criatura!", font::FIGHT);
    }

    /// Lo mismo que se ve (y se oye) con el hechizo `h` sobre un jugador o una criatura.
    fn se_ve_como(&mut self, h: i16, idx: i16, es_usuario: bool, suena: bool) {
        let Ok(sp) = self.data.spells.get(h as i32).cloned() else { return };
        let (route, ci, pos) = if es_usuario {
            let u = &self.users[idx as usize];
            (SendTarget::ToPCArea, u.ch.char_index, u.pos)
        } else {
            let n = &self.npcs[idx as usize];
            (SendTarget::ToNPCArea, n.ch.char_index, n.pos)
        };
        if suena {
            self.play_wave(route, idx, sp.wav as i32, pos.x, pos.y);
        }
        self.conjuro_fx(route, idx, (0, ci), &sp);
        self.conjuro_particula(route, idx, ci, &sp);
    }

    // ------------------------------------------------------------------ el fuego

    /// `true` si no se estaba quemando.
    fn prender(&mut self, ui: i16, blanco: Blanco, dano: i16, segundos: i32) -> bool {
        let u = &self.users[ui as usize];
        let (por, mapa) = ((ui, u.name.clone()), u.pos.map);
        let arena = self.arena_entre(ui, &blanco);
        if let Some(f) = self.fuegos.iter_mut().find(|f| f.blanco == blanco) {
            (f.por, f.mapa, f.arena, f.dano, f.segundos) = (por, mapa, arena, dano, segundos);
            return false;
        }
        self.proximo_fuego = self.proximo_fuego.wrapping_add(1);
        self.fuegos.push(Fuego { id: self.proximo_fuego, blanco, por, mapa, arena, dano, segundos });
        true
    }

    /// `ui` murió: ni se sigue quemando ni quema lo que él prendió.
    pub(crate) fn fuego_al_morir(&mut self, ui: i16) {
        self.fuegos.retain(|f| f.por.0 != ui && !matches!(f.blanco, Blanco::Jugador(v, _) if v == ui));
    }

    /// Lo que dice [`World::trigger_zona_pelea`] de los dos (entre un jugador y una criatura no hay arena).
    fn arena_entre(&self, ui: i16, blanco: &Blanco) -> u8 {
        match blanco {
            Blanco::Jugador(v, _) => self.trigger_zona_pelea(ui, *v),
            Blanco::Criatura(..) => trigger6::AUSENTE,
        }
    }

    /// ¿Siguen los dos en ese mapa, y los dos adentro o los dos afuera de una arena? Si no, la muerte contaría
    /// como una de la calle: un paso afuera de la de Rinkel y suma ciudadanos matados, o el muerto tira todo.
    fn sigue_ardiendo(&self, f: &Fuego) -> bool {
        let jugador = |i: i16, nombre: &str| {
            let u = &self.users[i as usize];
            (u.flags.user_logged && u.flags.muerto == 0 && u.name == nombre).then_some(u.pos.map)
        };
        let en = match &f.blanco {
            Blanco::Jugador(v, nombre) => jugador(*v, nombre),
            Blanco::Criatura(ni, nacio) => {
                let n = &self.npcs[*ni as usize];
                (n.flags.npc_active && n.nacio == *nacio && n.stats.min_hp > 0).then_some(n.pos.map)
            }
        };
        en == Some(f.mapa) && jugador(f.por.0, &f.por.1) == Some(f.mapa) && self.arena_entre(f.por.0, &f.blanco) == f.arena
    }

    /// Los 2 s sin que otro golpe paralice corren desde que se suelta, aunque sea antes de tiempo (Remover Parálisis,
    /// una poción, el familiar...): si no, el que se sacaba una flecha de 15 s quedaba a salvo hasta 17 s.
    fn pausa_desde_que_se_suelta(&mut self) {
        let hasta = self.get_tick_count().wrapping_add(PAUSA_CRIATURA_MS);
        let ultimo = self.last_user.max(0) as usize;
        for f in self.users.iter_mut().skip(1).take(ultimo).map(|u| &mut u.flags) {
            if f.golpe_paraliza_hasta > hasta && f.paralizado == 0 && f.inmovilizado == 0 {
                f.golpe_paraliza_hasta = hasta;
            }
        }
        for f in self.npcs.iter_mut().map(|n| &mut n.flags) {
            if f.golpe_paraliza_hasta > hasta && f.paralizado == 0 && f.inmovilizado == 0 {
                f.golpe_paraliza_hasta = hasta;
            }
        }
    }

    /// Una vez por segundo.
    pub(crate) fn flechas_segundo(&mut self) {
        self.pausa_desde_que_se_suelta();
        // Una muerte apaga otros: se busca cada uno de nuevo.
        for id in self.fuegos.iter().map(|f| f.id).collect::<Vec<_>>() {
            let Some(k) = self.fuegos.iter().position(|f| f.id == id) else { continue };
            self.fuegos[k].segundos -= 1;
            let f = self.fuegos[k].clone();
            let sigue = self.sigue_ardiendo(&f);
            if !sigue || f.segundos <= 0 {
                self.fuegos.remove(k);
            }
            if !sigue {
                continue;
            }
            let r = match f.blanco {
                Blanco::Jugador(v, _) => self.fuego_a_usuario(f.por.0, v, f.dano),
                Blanco::Criatura(ni, _) => self.fuego_a_criatura(f.por.0, ni, f.dano as i32),
            };
            if let Err(e) = r {
                tracing::error!("flechas_segundo: {e}");
            }
        }
    }

    fn fuego_a_usuario(&mut self, ui: i16, vic: i16, dano: i16) -> VbResult<()> {
        let st = &mut self.users[vic as usize].stats;
        st.min_hp = st.min_hp.checked_sub(dano).ok_or(VbError::Overflow)?;
        self.battle_dano(ui, vic, dano as i32);
        let u = &self.users[vic as usize];
        let (ci, escondido) = (u.ch.char_index, u.flags.invisible == 1 || u.flags.oculto == 1);
        // Al que no se lo ve, el fuego no lo delata.
        if !escondido {
            self.se_ve_como(COMO_INCINERAR, vic, true, false);
            self.write_dano_over_head(ui, dano as i32, ci);
        }
        self.write_dano_over_head(vic, dano as i32, ci);
        let el = self.users[vic as usize].name.clone();
        self.write_console_msg(2, ui, &format!("El fuego le saca {dano} a {el}."), font::FIGHT);
        self.write_console_msg(2, vic, &format!("El fuego te saca {dano}."), font::FIGHT);
        self.usuario_sin_vida(ui, vic)?;
        self.check_user_level(ui);
        self.flush_buffer(vic);
        Ok(())
    }

    fn fuego_a_criatura(&mut self, ui: i16, ni: i16, dano: i32) -> VbResult<()> {
        if self.jefe_protegido(ni) {
            return Ok(());
        }
        self.se_ve_como(COMO_INCINERAR, ni, false, false);
        let ci = self.npcs[ni as usize].ch.char_index;
        self.write_dano_over_head(ui, dano, ci);
        self.write_console_msg(2, ui, &format!("El fuego le saca {dano} a la criatura."), font::FIGHT);
        self.criatura_pierde_vida(ui, ni, dano)?;
        self.criatura_sin_vida(ui, ni)
    }
}
