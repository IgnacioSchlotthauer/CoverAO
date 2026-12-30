//! Port de `mdParty.bas` + `clsParty.cls` y de los handlers de party de
//! `Protocol.bas` (PartyLeave/Create/Join/Message/Online/Kick/SetLeader/
//! AcceptMember).
//!
//! `Parties(1 To MAX_PARTIES) As clsParty` se modela como
//! `World::parties: Vec<Option<Party>>` (índice 0 sin uso); `Nothing` = `None`.

use crate::ai_npc::distance;
use crate::inv::distancia;
use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::consts::{attr, player_type, skill};
use ao_data::server_ini::{es_gm, GmList};
use ao_protocol::ServerPacket;
use vb6compat::num::fix;
use vb6compat::{VbError, VbResult};

/// `MAX_PARTIES` (mdParty.bas:37).
pub const MAX_PARTIES: i16 = 300;
/// `MINPARTYLEVEL` (mdParty.bas:40). Sin uso en el original.
pub const MINPARTYLEVEL: u8 = 15;
/// `PARTY_MAXMEMBERS` (mdParty.bas:43).
pub const PARTY_MAXMEMBERS: usize = 5;
/// `PARTY_EXPERIENCIAPORGOLPE` (mdParty.bas:47).
pub const PARTY_EXPERIENCIAPORGOLPE: bool = false;
/// `MAXDISTANCIAINGRESOPARTY` (mdParty.bas:54).
pub const MAXDISTANCIAINGRESOPARTY: i32 = 2;
/// `PARTY_MAXDISTANCIA` (mdParty.bas:57).
pub const PARTY_MAXDISTANCIA: f64 = 18.0;
/// `CASTIGOS` (mdParty.bas:60).
pub const CASTIGOS: bool = false;

/// `tPartyMember` (mdParty.bas:66).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PartyMember {
    pub user_index: i16,
    pub experiencia: f64,
    /// Lo que además le sumó su manual (D-656).
    pub manual: f64,
}

/// Estado privado de `clsParty` (clsParty.cls:48-56).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Party {
    /// `p_members(1 To PARTY_MAXMEMBERS)`, guardado 0-based.
    pub members: [PartyMember; PARTY_MAXMEMBERS],
    pub exp_total: i32,
    pub fundador: i16,
    pub cant_miembros: i16,
    /// `Single` en el original.
    pub suma_niveles_elevados: f32,
}

impl Party {
    /// `p_members(i)` con `i` 1-based; fuera de 1..5 → error 9.
    fn m(&self, i: usize) -> VbResult<&PartyMember> {
        if (1..=PARTY_MAXMEMBERS).contains(&i) {
            Ok(&self.members[i - 1])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }

    /// `clsParty.UpdateSumaNivelesElevados` (clsParty.cls:89). Usa 1.75 fijo
    /// en vez de `ExponenteNivelParty` (R-062).
    pub fn update_suma_niveles_elevados(&mut self, lvl: i16) {
        let lvl = lvl as f64;
        self.suma_niveles_elevados =
            (self.suma_niveles_elevados as f64 - (lvl - 1.0).powf(1.75) + lvl.powf(1.75)) as f32;
    }

    /// `clsParty.EsPartyLeader` (clsParty.cls:174).
    pub fn es_party_leader(&self, ui: i16) -> bool {
        ui == self.fundador
    }

    /// `clsParty.CompactMemberList` (clsParty.cls:440).
    fn compact_member_list(&mut self) {
        let mut i = 1usize;
        let mut free = 0usize;
        while i <= PARTY_MAXMEMBERS {
            if self.members[i - 1].user_index == 0 && free == 0 {
                free = i;
            } else if self.members[i - 1].user_index > 0 && free > 0 {
                self.members[free - 1] = self.members[i - 1];
                self.members[i - 1] = PartyMember::default();
                i = free;
                free = 0;
            }
            i += 1;
        }
    }

    /// `clsParty.ObtenerMiembrosOnline` (clsParty.cls:340) sin los nombres
    /// (los pone el `World`).
    fn exp_fix(&self, i: usize) -> f64 {
        fix(self.members[i].experiencia)
    }
}

/// `ELV ^ ExponenteNivelParty` (Double).
fn pot(elv: u8, e: f32) -> f64 {
    (elv as f64).powf(e as f64)
}

/// De dónde sale la experiencia que se reparte.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Origen {
    /// Una criatura, con su nivel si cuenta (D-532, ver `nivel_que_cuenta`: el de los jefes no).
    Criatura(Option<f64>),
    /// El muñeco de entrenar, o lo que se pierde al morir.
    Otro,
}

impl Origen {
    fn nivel(self) -> Option<f64> {
        match self {
            Origen::Criatura(n) => n,
            Origen::Otro => None,
        }
    }
}

impl World {
    fn party(&self, pi: i16) -> VbResult<&Party> {
        self.parties
            .get(pi as usize)
            .filter(|_| pi >= 1)
            .ok_or(VbError::SubscriptOutOfRange)?
            .as_ref()
            .ok_or(VbError::ObjectNotSet)
    }

    fn party_mut(&mut self, pi: i16) -> VbResult<&mut Party> {
        if pi < 1 {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.parties
            .get_mut(pi as usize)
            .ok_or(VbError::SubscriptOutOfRange)?
            .as_mut()
            .ok_or(VbError::ObjectNotSet)
    }

    /// D-584: con el grupo simple la experiencia no espera a que uno salga.
    fn exp_por_golpe(&self) -> bool {
        PARTY_EXPERIENCIAPORGOLPE || self.opts.grupo_simple
    }

    /// Los usuarios de la party `pi`, el líder primero.
    pub(crate) fn miembros_de(&self, pi: i16) -> Vec<i16> {
        self.party(pi).map_or(Vec::new(), |p| p.members.iter().map(|m| m.user_index).filter(|&o| o > 0).collect())
    }

    pub(crate) fn es_lider(&self, ui: i16) -> bool {
        self.party(self.users[ui as usize].party_index).is_ok_and(|p| p.es_party_leader(ui))
    }

    /// D-584: suma a `nuevo` al grupo de `lider`, y lo arma si no había. Las condiciones ya se miraron.
    pub(crate) fn grupo_sumar(&mut self, lider: i16, nuevo: i16) -> VbResult<()> {
        let mut pi = self.users[lider as usize].party_index;
        if pi <= 0 {
            pi = self.next_party();
            if pi < 0 {
                self.info_grupo(lider, "Por el momento no se pueden armar más grupos.");
                return Ok(());
            }
            self.parties[pi as usize] = Some(Party::default());
            self.party_nuevo_miembro(pi, lider)?;
            self.party_mut(pi)?.fundador = lider;
            self.users[lider as usize].party_index = pi;
            self.users[lider as usize].party_solicitud = 0;
        }
        self.party_nuevo_miembro(pi, nuevo)?;
        self.users[nuevo as usize].party_index = pi;
        self.users[nuevo as usize].party_solicitud = 0;
        let t = format!("{} entró al grupo.", self.users[nuevo as usize].name);
        for o in self.miembros_de(pi) {
            self.info_grupo(o, &t);
        }
        Ok(())
    }

    /// D-584: `sale` deja el grupo. Si era el líder queda el que sigue, y con uno solo el grupo se termina.
    fn grupo_sacar(&mut self, sale: i16, echado: bool) -> VbResult<()> {
        let pi = self.users[sale as usize].party_index;
        let Some(i) = self.party(pi)?.members.iter().position(|m| m.user_index == sale) else {
            self.users[sale as usize].party_index = 0;
            return Ok(());
        };
        let nombre = self.users[sale as usize].name.clone();
        let m = self.party(pi)?.members[i];
        let gano = fix(m.experiencia) + m.manual;
        self.users[sale as usize].party_index = 0;
        let mut t = if echado { "Te sacaron del grupo.".to_string() } else { "Saliste del grupo.".to_string() };
        if gano > 0.0 {
            t += &format!(" En total ganaste {gano} puntos de experiencia.");
        }
        self.info_grupo(sale, &t);
        let p = self.party_mut(pi)?;
        p.members[i..].rotate_left(1);
        p.members[PARTY_MAXMEMBERS - 1] = PartyMember::default();
        p.cant_miembros -= 1;
        let quedan = self.miembros_de(pi);
        for &o in &quedan {
            self.info_grupo(o, &format!("{nombre} salió del grupo."));
        }
        if quedan.len() < 2 {
            for o in quedan {
                self.users[o as usize].party_index = 0;
                self.info_grupo(o, "El grupo se terminó.");
            }
            self.parties[pi as usize] = None;
            return Ok(());
        }
        self.party_mut(pi)?.fundador = quedan[0];
        self.recalcular_suma(pi, &quedan)?;
        if i == 0 {
            let t = format!("{} es el nuevo líder del grupo.", self.users[quedan[0] as usize].name);
            for &o in &quedan {
                self.info_grupo(o, &t);
            }
        }
        Ok(())
    }

    /// D-584: la suma de niveles de `quienes`. El VB6 la va corriendo y no siempre cierra (R-062).
    fn recalcular_suma(&mut self, pi: i16, quienes: &[i16]) -> VbResult<()> {
        let e = self.exponente_nivel_party();
        let s: f64 = quienes.iter().map(|&o| pot(self.users[o as usize].stats.elv, e)).sum();
        self.party_mut(pi)?.suma_niveles_elevados = s as f32;
        Ok(())
    }

    pub(crate) fn exponente_nivel_party(&self) -> f32 {
        self.data.balance.exponente_nivel_party
    }

    /// `UserList(i).Stats.Exp += Fix(exp)`, tope `MAXEXP`, `CheckUserLevel`.
    fn party_sumar_exp(&mut self, ui: i16, exp: f64) {
        let tope_exp = self.max_exp();
        let st = &mut self.users[ui as usize].stats;
        st.exp += fix(exp);
        if st.exp > tope_exp {
            st.exp = tope_exp;
        }
        self.check_user_level(ui);
    }

    // ---------------------------------------------------------------- clsParty

    /// `clsParty.ObtenerExito` (clsParty.cls:118).
    fn party_obtener_exito(
        &mut self,
        pi: i16,
        exp_ganada: i32,
        mapa: i16,
        x: i16,
        y: i16,
        de: Origen,
    ) -> VbResult<()> {
        let e = self.exponente_nivel_party();
        let criatura = de.nivel();
        // D-532: pelear acompañado es más fácil, no más rápido.
        let grupo = match criatura {
            Some(_) if self.data.niveles.is_some() => {
                let cerca = self.party(pi)?.members.iter().filter(|m| self.comparte_exp(m.user_index, mapa, x, y)).count();
                self.data.niveles.as_ref().map_or(1.0, |n| n.factor_grupo(cerca))
            }
            _ => 1.0,
        };
        if self.opts.grupo_simple {
            // En el VB6 la parte del que está lejos se pierde: con cuatro amigos en otra ciudad se cobraba un quinto.
            let cobran: Vec<i16> = self.miembros_de(pi).into_iter().filter(|&o| self.comparte_exp(o, mapa, x, y)).collect();
            if cobran.is_empty() {
                return Ok(());
            }
            self.recalcular_suma(pi, &cobran)?;
        }
        let p = self.party_mut(pi)?;
        p.exp_total = p
            .exp_total
            .checked_add(exp_ganada)
            .ok_or(VbError::Overflow)?;
        for i in 0..PARTY_MAXMEMBERS {
            let ui = self.party(pi)?.members[i].user_index;
            if ui > 0 {
                let suma = self.party(pi)?.suma_niveles_elevados;
                if suma == 0.0 {
                    return Err(VbError::DivisionByZero);
                }
                let elv = self.users[ui as usize].stats.elv;
                let exp_this = exp_ganada as f64 * pot(elv, e) / suma as f64
                    * grupo
                    * criatura.map_or(1.0, |c| self.factor_desnivel(c, elv));
                if self.comparte_exp(ui, mapa, x, y) {
                    let m = &mut self.party_mut(pi)?.members[i];
                    let antes = fix(m.experiencia);
                    m.experiencia += exp_this;
                    if m.experiencia < 0.0 {
                        m.experiencia = 0.0;
                    }
                    // Lo que no llega a un punto se junta para el golpe que sigue.
                    let gano = fix(m.experiencia) - antes;
                    if self.opts.grupo_simple {
                        if gano > 0.0 {
                            let (con, manual) = if matches!(de, Origen::Criatura(_)) { self.con_manual(ui, gano as i32) } else { (gano as i32, String::new()) };
                            self.party_mut(pi)?.members[i].manual += con as f64 - gano;
                            let gano = con as f64;
                            self.write_console_msg(2, ui, &format!("Has ganado {gano} puntos de experiencia{manual}."), font::FIGHT);
                            self.party_sumar_exp(ui, gano);
                            self.write_update_user_stats(ui)?;
                        }
                    } else if PARTY_EXPERIENCIAPORGOLPE {
                        self.party_sumar_exp(ui, exp_this);
                        self.write_update_user_stats(ui)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Si `ui` cobra su parte de lo que pasa en `mapa`,`x`,`y`: vivo, en el mapa y cerca.
    pub(crate) fn comparte_exp(&self, ui: i16, mapa: i16, x: i16, y: i16) -> bool {
        ui > 0 && {
            let u = &self.users[ui as usize];
            mapa == u.pos.map
                && u.flags.muerto == 0
                && distance(u.pos.x as f64, u.pos.y as f64, x as f64, y as f64) <= PARTY_MAXDISTANCIA
        }
    }

    /// `clsParty.MandarMensajeAConsola` (clsParty.cls:160).
    fn party_mandar_mensaje(&mut self, pi: i16, texto: &str, sender: &str) -> VbResult<()> {
        let miembros = self.party(pi)?.members;
        for m in miembros {
            if m.user_index > 0 {
                self.write_console_msg(
                    1,
                    m.user_index,
                    &format!(" [{sender}] {texto}"),
                    font::PARTY,
                );
            }
        }
        Ok(())
    }

    /// `clsParty.NuevoMiembro` (clsParty.cls:179). Con la party llena el
    /// `While` evalúa `p_members(6)` → error 9 (R-062).
    fn party_nuevo_miembro(&mut self, pi: i16, ui: i16) -> VbResult<bool> {
        let elv = self.users[ui as usize].stats.elv;
        let e = self.exponente_nivel_party();
        let p = self.party_mut(pi)?;
        let mut i = 1usize;
        // `While i <= PARTY_MAXMEMBERS And p_members(i).UserIndex > 0`: VB evalúa los dos
        // lados, así que con la party llena `p_members(6)` da error 9 (R-062).
        while {
            let en_rango = i <= PARTY_MAXMEMBERS;
            let ocupado = p.m(i)?.user_index > 0;
            en_rango && ocupado
        } {
            i += 1;
        }
        if i > PARTY_MAXMEMBERS {
            // Inalcanzable: el `While` de arriba ya falló con error 9.
            return Ok(false);
        }
        p.members[i - 1] = PartyMember {
            user_index: ui,
            experiencia: 0.0,
            manual: 0.0,
        };
        p.cant_miembros += 1;
        p.suma_niveles_elevados = (p.suma_niveles_elevados as f64 + pot(elv, e)) as f32;
        Ok(true)
    }

    /// `clsParty.SaleMiembro` (clsParty.cls:206). Devuelve `True` si se
    /// disolvió la party (salió el líder).
    fn party_sale_miembro(&mut self, pi: i16, ui: i16) -> VbResult<bool> {
        let e = self.exponente_nivel_party();
        let mut i = 1usize;
        {
            let p = self.party(pi)?;
            // Idem `NuevoMiembro`: si `ui` no está en la party, `p_members(6)` da error 9.
            while {
                let en_rango = i <= PARTY_MAXMEMBERS;
                let otro = p.m(i)?.user_index != ui;
                en_rango && otro
            } {
                i += 1;
            }
        }
        // ⚠ Se resta el nivel del que sale, no el de cada miembro (R-062).
        let resta = pot(self.users[ui as usize].stats.elv, e);
        if i == 1 {
            self.party_mandar_mensaje(pi, "El lider disuelve la party.", "Servidor")?;
            for j in (1..=PARTY_MAXMEMBERS).rev() {
                let m = self.party(pi)?.members[j - 1];
                if m.user_index > 0 {
                    let lider = self.party(pi)?.members[0].user_index;
                    let lname = self.users[lider as usize].name.clone();
                    let mi = m.user_index;
                    self.write_console_msg(
                        1,
                        mi,
                        &format!(" Abandonas la party liderada por {lname}"),
                        font::PARTY,
                    );
                    self.write_console_msg(
                        1,
                        mi,
                        &format!(
                            " Durante la misma has conseguido {} puntos de experiencia!",
                            fix(m.experiencia)
                        ),
                        font::PARTY,
                    );
                    if !self.exp_por_golpe() {
                        self.party_sumar_exp(mi, m.experiencia);
                        self.write_update_user_stats(mi)?;
                    }
                    let nombre = self.users[mi as usize].name.clone();
                    self.party_mandar_mensaje(
                        pi,
                        &format!("{nombre} abandona la party."),
                        "Servidor",
                    )?;
                    self.users[mi as usize].party_index = 0;
                    let p = self.party_mut(pi)?;
                    p.cant_miembros -= 1;
                    p.suma_niveles_elevados = (p.suma_niveles_elevados as f64 - resta) as f32;
                    p.members[j - 1] = PartyMember::default();
                }
            }
            Ok(true)
        } else {
            let m = self.party(pi)?.members[i - 1];
            let mi = m.user_index;
            if !self.exp_por_golpe() {
                self.party_sumar_exp(mi, m.experiencia);
                self.write_update_user_stats(mi)?;
            }
            let nombre = self.users[mi as usize].name.clone();
            self.party_mandar_mensaje(pi, &format!("{nombre} abandona la party."), "Servidor")?;
            self.write_console_msg(
                1,
                mi,
                &format!(
                    " Durante la misma has conseguido {} puntos de experiencia!",
                    fix(m.experiencia)
                ),
                font::PARTY,
            );
            let p = self.party_mut(pi)?;
            p.cant_miembros -= 1;
            p.suma_niveles_elevados = (p.suma_niveles_elevados as f64 - resta) as f32;
            p.members[i - 1] = PartyMember::default();
            p.compact_member_list();
            Ok(false)
        }
    }

    /// `clsParty.HacerLeader` (clsParty.cls:281).
    fn party_hacer_leader(&mut self, pi: i16, ui: i16) -> VbResult<bool> {
        let p = self.party(pi)?;
        let mut idx = 0usize;
        for (i, m) in p.members.iter().enumerate() {
            if m.user_index > 0 && m.user_index == ui {
                idx = i + 1;
            }
        }
        if idx == 0 {
            tracing::error!("INCONSISTENCIA DE PARTIES");
            self.send_data(
                SendTarget::ToAdmins,
                0,
                &ServerPacket::ConsoleMsg {
                    chat: " Inconsistencia de parties en HACERLEADER (UII = 0), AVISE A UN PROGRAMADOR ESTO ES UNA CATASTROFE!!!!".into(),
                    console: 1,
                    font_index: font::GUILD,
                },
            );
            return Ok(false);
        }
        let p = self.party_mut(pi)?;
        p.members.swap(0, idx - 1);
        p.fundador = p.members[0].user_index;
        Ok(true)
    }

    /// `clsParty.ObtenerMiembrosOnline` (clsParty.cls:340).
    fn party_miembros_online(&self, pi: i16) -> VbResult<String> {
        let p = self.party(pi)?;
        let mut s = String::from("Nombre(Exp): ");
        for (i, m) in p.members.iter().enumerate() {
            if m.user_index > 0 {
                s.push_str(&format!(
                    " - {} ({})",
                    self.users[m.user_index as usize].name,
                    p.exp_fix(i)
                ));
            }
        }
        s.push_str(&format!(". Experiencia total: {}", p.exp_total));
        Ok(s)
    }

    /// Chequeo de bandos de `clsParty.PuedeEntrar` (clsParty.cls:361): el motivo si `ui` no
    /// puede entrar a la party `pi` por su facción.
    fn razon_bando_party(&self, pi: i16, ui: i16) -> VbResult<Option<String>> {
        let otros = self.party(pi)?.members.map(|m| m.user_index);
        Ok(self.razon_bando_entre(&otros, ui))
    }

    /// Lo mismo contra una lista de usuarios (D-584: el grupo todavía puede no existir).
    pub(crate) fn razon_bando_entre(&self, otros: &[i16], ui: i16) -> Option<String> {
        let f = self.users[ui as usize].faccion;
        let es_imperio = f.armada_real == 1 || f.ciudadano == 1;
        let es_neutral = f.fuerzas_caos == 1 || f.renegado != 0;
        let es_republi = f.republicano == 1 || f.milicia == 1;
        for &o in otros {
            if o > 0 {
                let g = self.users[o as usize].faccion;
                let (armada, caos, mili) = (g.armada_real == 1, g.fuerzas_caos == 1, g.milicia == 1);
                let (rene, ciuda, repu) = (g.renegado != 0, g.ciudadano != 0, g.republicano != 0);
                let mut razon = None;
                if es_imperio && (rene || caos || mili || repu) {
                    razon = Some("Los miembros del imperio no entran a una party con bandos diferentes.");
                }
                if es_neutral && (armada || ciuda || mili || repu) {
                    razon = Some("Los miembros neutrales no entran a una party con bandos diferentes.");
                }
                if es_republi && (armada || ciuda || rene || caos) {
                    razon = Some("Los miembros republicanos no entran a una party con bandos diferentes.");
                }
                if let Some(r) = razon {
                    return Some(r.to_string());
                }
            }
        }
        None
    }

    /// `clsParty.PuedeEntrar` (clsParty.cls:361).
    fn party_puede_entrar(&self, pi: i16, ui: i16, razon: &mut String) -> VbResult<bool> {
        let p = self.party(pi)?;
        let lider = p.members[0].user_index;
        let mut rv = self.opts.grupo_simple
            || distancia(self.user(lider as i32)?.pos, self.users[ui as usize].pos) <= MAXDISTANCIAINGRESOPARTY;
        if rv {
            rv = p.members[PARTY_MAXMEMBERS - 1].user_index == 0;
            if rv {
                if let Some(r) = self.razon_bando_party(pi, ui)? {
                    *razon = r;
                    rv = false;
                }
            } else {
                *razon = format!("La mayor cantidad de miembros es {PARTY_MAXMEMBERS}");
            }
        } else {
            *razon = "Te encuentras muy lejos del fundador.".into();
        }
        Ok(rv)
    }

    /// `clsParty.FlushExperiencia` (clsParty.cls:409).
    fn party_flush_experiencia(&mut self, pi: i16) -> VbResult<()> {
        if self.exp_por_golpe() {
            return Ok(());
        }
        for i in 0..PARTY_MAXMEMBERS {
            let m = self.party(pi)?.members[i];
            if m.user_index > 0 {
                let ui = m.user_index;
                if m.experiencia > 0.0 {
                    self.party_sumar_exp(ui, m.experiencia);
                } else {
                    let st = &mut self.users[ui as usize].stats;
                    if st.exp.abs() > fix(m.experiencia).abs() {
                        st.exp += fix(m.experiencia);
                    } else {
                        st.exp = 0.0;
                    }
                }
                self.party_mut(pi)?.members[i].experiencia = 0.0;
                self.write_update_user_stats(ui)?;
            }
        }
        Ok(())
    }

    // ----------------------------------------------------------------- mdParty

    /// `NextParty` (mdParty.bas:83).
    pub fn next_party(&self) -> i16 {
        (1..=MAX_PARTIES)
            .find(|&i| self.parties[i as usize].is_none())
            .unwrap_or(-1)
    }

    /// `PuedeCrearParty` (mdParty.bas:101).
    pub fn puede_crear_party(&mut self, ui: i16) -> bool {
        if self.opts.grupo_simple {
            return true;
        }
        let u = &self.users[ui as usize];
        let car = u.stats.user_atributos[(attr::CARISMA - 1) as usize] as i32;
        let lid = u.stats.user_skills[(skill::LIDERAZGO - 1) as usize] as i32;
        if car * lid < 100 {
            self.write_console_msg(
                1,
                ui,
                // D-220: el VB6 no decía qué hace falta; un jugador nuevo no sabía qué subir.
                &format!(
                    "Tu carisma y liderazgo no son suficientes para liderar una party: carisma {car} × liderazgo {lid} = {}, hace falta 100 o más (subí la skill Liderazgo).",
                    car * lid
                ),
                font::PARTY,
            );
            false
        } else if u.flags.muerto == 1 {
            self.write_console_msg(1, ui, "Estás muerto!", font::PARTY);
            false
        } else {
            true
        }
    }

    /// `CrearParty` (mdParty.bas:118).
    pub fn crear_party(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if u.party_index != 0 {
            self.write_console_msg(1, ui, " Ya perteneces a una party.", font::PARTY);
            return Ok(());
        }
        if u.flags.muerto != 0 && !self.opts.grupo_simple {
            self.write_console_msg(1, ui, "Estás muerto!", font::PARTY);
            return Ok(());
        }
        if u.stats.user_skills[(skill::LIDERAZGO - 1) as usize] < 5 && !self.opts.grupo_simple {
            self.write_console_msg(
                1,
                ui,
                " No tienes suficientes puntos de liderazgo para liderar una party.",
                font::PARTY,
            );
            return Ok(());
        }
        let t = self.next_party();
        if t == -1 {
            self.write_console_msg(
                1,
                ui,
                "Por el momento no se pueden crear mas parties",
                font::PARTY,
            );
            return Ok(());
        }
        self.parties[t as usize] = Some(Party::default());
        if !self.party_nuevo_miembro(t, ui)? {
            self.write_console_msg(1, ui, "La party está llena, no puedes entrar", font::PARTY);
            self.parties[t as usize] = None;
            return Ok(());
        }
        self.users[ui as usize].party_index = t;
        self.users[ui as usize].party_solicitud = 0;
        if self.opts.grupo_simple {
            self.party_mut(t)?.fundador = ui;
            self.info_grupo(ui, "Armaste un grupo. Los demás entran haciéndote clic y escribiendo /PARTY.");
            return Ok(());
        }
        self.write_console_msg(1, ui, "¡Has formado una party!", font::PARTY);
        if !self.party_hacer_leader(t, ui)? {
            self.write_console_msg(1, ui, "No puedes hacerte líder.", font::PARTY);
        } else {
            self.write_console_msg(
                1,
                ui,
                "¡ Te has convertido en líder de la party !",
                font::PARTY,
            );
        }
        Ok(())
    }

    /// `SolicitarIngresoAParty` (mdParty.bas:158).
    pub fn solicitar_ingreso_a_party(&mut self, ui: i16) -> VbResult<()> {
        if self.opts.grupo_simple {
            let t = self.users[ui as usize].flags.target_user;
            return self.grupo_pedir(ui, t);
        }
        if self.users[ui as usize].party_index > 0 {
            self.write_console_msg(
                1,
                ui,
                " Ya perteneces a una party, escribe /SALIRPARTY para abandonarla",
                font::PARTY,
            );
            self.users[ui as usize].party_solicitud = 0;
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, " ¡Estás muerto!", font::INFO);
            self.users[ui as usize].party_solicitud = 0;
            return Ok(());
        }
        let t = self.users[ui as usize].flags.target_user;
        if t > 0 {
            let tu = self.user(t as i32)?;
            if tu.party_index > 0 {
                let pi = tu.party_index;
                // D-231: si el bando no es compatible no hace falta esperar al fundador.
                if self.opts.party_aviso_rechazo {
                    if let Some(r) = self.razon_bando_party(pi, ui)? {
                        let lider = self.party(pi)?.members[0].user_index;
                        let nl = self.users[lider as usize].name.clone();
                        self.write_console_msg(
                            1,
                            ui,
                            &format!("No podés entrar a la party de {nl}: {r}"),
                            font::PARTY,
                        );
                        self.users[ui as usize].party_solicitud = 0;
                        return Ok(());
                    }
                }
                self.users[ui as usize].party_solicitud = pi;
                self.write_console_msg(
                    1,
                    ui,
                    " El fundador decidirá si te acepta en la party",
                    font::PARTY,
                );
                if self.opts.party_aviso_rechazo {
                    let lider = self.party(pi)?.members[0].user_index;
                    let n = self.users[ui as usize].name.clone();
                    self.write_console_msg(
                        1,
                        lider,
                        &format!("{n} quiere entrar a tu party. Para aceptarlo escribí /ACCEPTPARTY {n}"),
                        font::PARTY,
                    );
                }
            } else {
                let n = tu.name.clone();
                self.write_console_msg(
                    1,
                    ui,
                    &format!("{n} no es fundador de ninguna party."),
                    font::INFO,
                );
                self.users[ui as usize].party_solicitud = 0;
            }
        } else {
            self.write_console_msg(
                1,
                ui,
                " Para ingresar a una party debes hacer clic sobre el fundador y luego escribir /PARTY",
                font::PARTY,
            );
            self.users[ui as usize].party_solicitud = 0;
        }
        Ok(())
    }

    /// `SalirDeParty` (mdParty.bas:198).
    pub fn salir_de_party(&mut self, ui: i16) -> VbResult<()> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 && self.opts.grupo_simple {
            return self.grupo_sacar(ui, false);
        }
        if pi > 0 {
            if self.party_sale_miembro(pi, ui)? {
                self.parties[pi as usize] = None;
            } else {
                self.users[ui as usize].party_index = 0;
            }
        } else {
            self.write_console_msg(1, ui, " No eres miembro de ninguna party.", font::INFO);
        }
        Ok(())
    }

    /// `ExpulsarDeParty` (mdParty.bas:218).
    pub fn expulsar_de_party(&mut self, leader: i16, old: i16) -> VbResult<()> {
        let pi = self.users[leader as usize].party_index;
        if pi == self.user(old as i32)?.party_index {
            if self.opts.grupo_simple {
                return self.grupo_sacar(old, old != leader);
            }
            if self.party_sale_miembro(pi, old)? {
                self.parties[pi as usize] = None;
            } else {
                self.users[old as usize].party_index = 0;
            }
        } else {
            let n = self.users[old as usize].name.to_lowercase();
            self.write_console_msg(
                1,
                leader,
                &format!("{n} no pertenece a tu party."),
                font::INFO,
            );
        }
        Ok(())
    }

    /// `UserPuedeEjecutarComandos` (mdParty.bas:241).
    pub fn user_puede_ejecutar_comandos(&mut self, ui: i16) -> VbResult<bool> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 {
            if self.party(pi)?.es_party_leader(ui) {
                return Ok(true);
            }
            self.write_console_msg(1, ui, "¡No eres el líder de tu Party!", font::PARTY);
        } else {
            self.write_console_msg(1, ui, "No eres miembro de ninguna party.", font::INFO);
        }
        Ok(false)
    }

    /// `AprobarIngresoAParty` (mdParty.bas:264).
    pub fn aprobar_ingreso_a_party(&mut self, leader: i16, nm: i16) -> VbResult<()> {
        let pi = self.users[leader as usize].party_index;
        if self.grupo_pidio(leader, nm) {
            return self.grupo_contestar_a(leader, nm, true);
        }
        let n = &self.users[nm as usize];
        if n.party_solicitud != pi {
            let nombre = n.name.to_lowercase();
            self.write_console_msg(
                1,
                leader,
                &format!("{nombre} no ha solicitado ingresar a tu party."),
                font::PARTY,
            );
            return Ok(());
        }
        if n.flags.muerto == 1 {
            self.write_console_msg(
                1,
                leader,
                "¡Está muerto, no puedes aceptar miembros en ese estado!",
                font::PARTY,
            );
            return Ok(());
        }
        if n.party_index != 0 {
            let nombre = n.name.clone();
            self.write_console_msg(
                1,
                leader,
                &format!("{nombre} ya es miembro de otra party."),
                font::PARTY,
            );
            return Ok(());
        }
        let mut razon = String::new();
        if self.party_puede_entrar(pi, nm, &mut razon)? {
            if self.party_nuevo_miembro(pi, nm)? {
                let msg = format!(
                    "{} ha aceptado a {} en la party.",
                    self.users[leader as usize].name, self.users[nm as usize].name
                );
                self.party_mandar_mensaje(pi, &msg, "Servidor")?;
                self.users[nm as usize].party_index = pi;
                self.users[nm as usize].party_solicitud = 0;
            } else {
                self.send_data(
                    SendTarget::ToAdmins,
                    leader,
                    &ServerPacket::ConsoleMsg {
                        chat: " Servidor> CATASTROFE EN PARTIES, NUEVOMIEMBRO DIO FALSE! :S "
                            .into(),
                        console: 1,
                        font_index: font::PARTY,
                    },
                );
            }
        } else {
            self.write_console_msg(1, leader, &razon, font::PARTY);
            // D-231: el que pidió entrar también se entera del motivo.
            if self.opts.party_aviso_rechazo {
                let nl = self.users[leader as usize].name.clone();
                self.write_console_msg(
                    1,
                    nm,
                    &format!("{nl} no pudo aceptarte en la party: {razon}"),
                    font::PARTY,
                );
                if self.razon_bando_party(pi, nm)?.is_some() {
                    self.users[nm as usize].party_solicitud = 0;
                }
            }
        }
        Ok(())
    }

    /// `BroadCastParty` (mdParty.bas:309).
    pub fn broadcast_party(&mut self, ui: i16, texto: &str) -> VbResult<()> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 {
            let n = self.users[ui as usize].name.clone();
            self.party_mandar_mensaje(pi, texto, &n)?;
        }
        Ok(())
    }

    /// `OnlineParty` (mdParty.bas:320).
    pub fn online_party(&mut self, ui: i16) -> VbResult<()> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 {
            let t = self.party_miembros_online(pi)?;
            self.write_console_msg(1, ui, &t, font::PARTY);
        }
        Ok(())
    }

    /// `TransformarEnLider` (mdParty.bas:334).
    pub fn transformar_en_lider(&mut self, old: i16, new: i16) -> VbResult<()> {
        if old == new {
            return Ok(());
        }
        let pi = self.users[old as usize].party_index;
        if pi == self.users[new as usize].party_index {
            if self.users[new as usize].flags.muerto == 0 {
                if self.party_hacer_leader(pi, new)? {
                    let msg = format!(
                        "El nuevo líder de la party es {}",
                        self.users[new as usize].name
                    );
                    let on = self.users[old as usize].name.clone();
                    self.party_mandar_mensaje(pi, &msg, &on)?;
                } else {
                    self.write_console_msg(
                        1,
                        old,
                        "¡No se ha hecho el cambio de mando!",
                        font::PARTY,
                    );
                }
            } else {
                self.write_console_msg(1, old, "¡Está muerto!", font::INFO);
            }
        } else {
            let n = self.users[new as usize].name.to_lowercase();
            self.write_console_msg(1, old, &format!("{n} no pertenece a tu party."), font::INFO);
        }
        Ok(())
    }

    /// `ActualizaExperiencias` (mdParty.bas:351).
    pub fn actualiza_experiencias(&mut self) -> VbResult<()> {
        if PARTY_EXPERIENCIAPORGOLPE {
            return Ok(());
        }
        self.haciendo_bk = true;
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                chat: "Servidor> Distribuyendo experiencia en parties.".into(),
                console: 1,
                font_index: font::SERVER,
            },
        );
        for i in 1..=MAX_PARTIES {
            if self.parties[i as usize].is_some() {
                self.party_flush_experiencia(i)?;
            }
        }
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                chat: "Servidor> Experiencia distribuida.".into(),
                console: 1,
                font_index: font::SERVER,
            },
        );
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.haciendo_bk = false;
        Ok(())
    }

    /// `mdParty.ObtenerExito` (mdParty.bas:362). Sin party → error 9/91.
    pub fn obtener_exito(
        &mut self,
        ui: i16,
        exp: i32,
        map: i16,
        x: i16,
        y: i16,
        de: Origen,
    ) -> VbResult<()> {
        if exp <= 0 && !CASTIGOS {
            return Ok(());
        }
        let pi = self.users[ui as usize].party_index;
        self.party_obtener_exito(pi, exp, map, x, y, de)
    }

    /// `CantMiembros` (mdParty.bas:367).
    pub fn cant_miembros(&self, ui: i16) -> VbResult<i16> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 {
            Ok(self.party(pi)?.cant_miembros)
        } else {
            Ok(0)
        }
    }

    /// `ActualizarSumaNivelesElevados` (mdParty.bas:376).
    pub fn actualizar_suma_niveles_elevados(&mut self, ui: i16) -> VbResult<()> {
        let pi = self.users[ui as usize].party_index;
        if pi > 0 {
            let elv = self.users[ui as usize].stats.elv as i16;
            self.party_mut(pi)?.update_suma_niveles_elevados(elv);
        }
        Ok(())
    }

    /// `UserDarPrivilegioLevel` (Admin.bas:384): según `Server.ini`.
    pub fn user_dar_privilegio_level(&self, name: &str) -> i32 {
        let ini = self.paths.staff_ini();
        if es_gm(&ini, GmList::Admin, name) {
            player_type::ADMIN
        } else if es_gm(&ini, GmList::Dios, name) {
            player_type::DIOS
        } else if es_gm(&ini, GmList::SemiDios, name) {
            player_type::SEMI_DIOS
        } else if es_gm(&ini, GmList::Consejero, name) {
            player_type::CONSEJERO
        } else {
            player_type::USER
        }
    }

    // ---------------------------------------------------------------- handlers

    /// `HandlePartyMessage` (Protocol.bas:5511).
    pub fn handle_party_message(&mut self, ui: i16, chat: &str) -> VbResult<()> {
        if !chat.is_empty() {
            let u = &self.users[ui as usize];
            if u.party_index == 0 && u.cliente_nuevo {
                // C-239: el VB6 no contesta nada y parece que se mandó.
                self.write_console_msg(1, ui, "No estás en ningún grupo: nadie leyó tu mensaje.", font::PARTY);
            }
            self.broadcast_party(ui, chat)?;
        }
        Ok(())
    }

    /// `HandlePartyKick` (Protocol.bas:6432).
    pub fn handle_party_kick(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if self.user_puede_ejecutar_comandos(ui)? {
            let t = self.name_index(user_name);
            if t > 0 {
                self.expulsar_de_party(ui, t)?;
            } else {
                let n = user_name.replace('+', " ").to_lowercase();
                self.write_console_msg(1, ui, &format!("{n} no pertenece a tu party."), font::INFO);
            }
        }
        Ok(())
    }

    /// `HandlePartySetLeader` (Protocol.bas:6493).
    pub fn handle_party_set_leader(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        let rank = player_type::ADMIN
            | player_type::DIOS
            | player_type::SEMI_DIOS
            | player_type::CONSEJERO;
        if self.user_puede_ejecutar_comandos(ui)? {
            let t = self.name_index(user_name);
            if t > 0 {
                let mio = self.users[ui as usize].flags.privilegios & rank;
                if self.user_dar_privilegio_level(user_name) & rank <= mio {
                    self.transformar_en_lider(ui, t)?;
                } else {
                    let n = self.users[t as usize].name.to_lowercase();
                    self.write_console_msg(
                        1,
                        ui,
                        &format!("{n} no pertenece a tu party."),
                        font::INFO,
                    );
                }
            } else {
                let n = user_name.replace('+', " ").to_lowercase();
                self.write_console_msg(1, ui, &format!("{n} no pertenece a tu party."), font::INFO);
            }
        }
        Ok(())
    }

    /// `HandlePartyAcceptMember` (Protocol.bas:6559).
    pub fn handle_party_accept_member(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        let rank = player_type::ADMIN
            | player_type::DIOS
            | player_type::SEMI_DIOS
            | player_type::CONSEJERO;
        let vivo = if self.users[ui as usize].flags.muerto != 0 {
            self.write_console_msg(1, ui, "¡Estás muerto!", font::PARTY);
            false
        } else {
            true
        };
        // VB evalúa ambos lados del `And`: el mensaje de "no eres líder" sale
        // aunque esté muerto.
        let puede = self.user_puede_ejecutar_comandos(ui)?;
        if puede && vivo {
            let t = self.name_index(user_name);
            let mio = self.users[ui as usize].flags.privilegios & rank;
            if t > 0 {
                if self.users[t as usize].flags.privilegios & rank <= mio {
                    self.aprobar_ingreso_a_party(ui, t)?;
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "No puedes incorporar a tu party a personajes de mayor jerarquía.",
                        font::INFO,
                    );
                }
            } else {
                let n = user_name.replace('+', " ");
                if self.user_dar_privilegio_level(&n) & rank <= mio {
                    self.write_console_msg(
                        1,
                        ui,
                        &format!("{} no ha solicitado ingresar a tu party.", n.to_lowercase()),
                        font::PARTY,
                    );
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "No puedes incorporar a tu party a personajes de mayor jerarquía.",
                        font::INFO,
                    );
                }
            }
        }
        Ok(())
    }
}

impl World {
    /// Los otros miembros de la party de `ui` (conectados) con su posición; vacío si no está en
    /// una party.
    pub fn miembros_party_de(&self, ui: i16) -> Vec<ao_protocol::MiembroParty> {
        let Ok(p) = self.party(self.users[ui as usize].party_index) else {
            return Vec::new();
        };
        let aca = self.users[ui as usize].pos.map;
        p.members
            .iter()
            .map(|m| m.user_index)
            .filter(|&o| o > 0 && o != ui && o <= self.last_user)
            .filter_map(|o| {
                let u = &self.users[o as usize];
                u.flags.user_logged.then(|| ao_protocol::MiembroParty {
                    nombre: u.name.clone(),
                    // D-530: el de la sede de un clan sólo lo ven los que están adentro.
                    mapa: if u.pos.map == aca || self.sede_de(u.pos.map).is_none() { self.mapa_para_cliente(u.pos.map) } else { 0 },
                    x: u.pos.x.clamp(0, 255) as u8,
                    y: u.pos.y.clamp(0, 255) as u8,
                })
            })
            .collect()
    }

    /// D-112 (`posiciones_party`): a cada cliente nuevo que entiende el paquete le manda dónde
    /// están sus compañeros de party, sólo cuando cambió algo desde la última vez (al salir de la
    /// party va una lista vacía, una vez). El cliente viejo nunca lo recibe.
    pub fn enviar_posiciones_party(&mut self) {
        if !self.opts.posiciones_party {
            return;
        }
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            let paquete = ao_protocol::PaqueteExtra::PosicionesParty {
                miembros: Vec::new(),
            };
            if !u.flags.user_logged
                || !u.cliente_nuevo
                || u.cliente_nuevo_version < paquete.version_minima()
            {
                continue;
            }
            let miembros = self.miembros_party_de(ui);
            let enviada = &self.users[ui as usize].posiciones_party_enviadas;
            if enviada.as_ref() == Some(&miembros) || (enviada.is_none() && miembros.is_empty()) {
                continue;
            }
            let bytes = ao_protocol::PaqueteExtra::PosicionesParty {
                miembros: miembros.clone(),
            }
            .bytes();
            self.write_raw(ui, &bytes);
            self.users[ui as usize].posiciones_party_enviadas = Some(miembros);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suma_niveles_exponente_fijo() {
        // clsParty.cls:89-96: resta (L-1)^1.75 y suma L^1.75.
        let mut p = Party {
            suma_niveles_elevados: 1.0,
            ..Default::default()
        };
        p.update_suma_niveles_elevados(2);
        // 1 - 1^1.75 + 2^1.75 = 3.3635857
        assert!((p.suma_niveles_elevados - 3.363_585_7).abs() < 1e-5);
    }

    #[test]
    fn compactar_miembros() {
        // clsParty.cls:440-459
        let mut p = Party::default();
        p.members[0].user_index = 1;
        p.members[2].user_index = 3;
        p.members[2].experiencia = 7.0;
        p.members[4].user_index = 5;
        p.compact_member_list();
        let idx: Vec<i16> = p.members.iter().map(|m| m.user_index).collect();
        assert_eq!(idx, vec![1, 3, 5, 0, 0]);
        assert_eq!(p.members[1].experiencia, 7.0);
    }

    #[test]
    fn indice_fuera_de_rango() {
        let p = Party::default();
        assert!(p.m(6).is_err());
        assert!(p.m(0).is_err());
        assert!(p.m(5).is_ok());
    }
}
