//! D-584 (P-236): el grupo, simple. "El sistema de grupo es muy malo, mejorarlo."
//!
//! En el VB6 el líder necesita `carisma × liderazgo ≥ 100`, el que quiere entrar tiene que pararse al lado, hacerle clic y
//! escribir `/PARTY`, y el líder contestar `/ACCEPTPARTY nombre`. La experiencia se cobra recién al salir. Con
//! `[compat] grupo_simple`:
//!
//! - cualquiera invita con `/GRUPO INVITAR nombre`, esté donde esté, y el otro acepta con un botón. El grupo se arma ahí;
//! - `/PARTY` sobre alguien que está en un grupo le pide entrar al líder, que contesta igual;
//! - la experiencia llega con cada golpe, como a uno solo;
//! - si el líder sale queda otro en su lugar, y el grupo se termina cuando queda uno;
//! - el cliente nuevo recibe la vida, el maná, el nivel y dónde está cada uno ([`PaqueteExtra::Grupo`]).
//!
//! Siguen las reglas de facciones, el máximo de cinco y el reparto por nivel y distancia.

use crate::party::PARTY_MAXMEMBERS;
use crate::send::font;
use crate::world::World;
use ao_data::consts::player_type;
use ao_protocol::{AvisoGrupo, MiembroGrupo, PaqueteExtra};
use vb6compat::VbResult;

/// Lo que dura una invitación o un pedido sin contestar.
const ESPERA_MS: u32 = 60_000;
/// Cada cuánto se puede volver a invitar a la misma persona.
const REPETIR_MS: u32 = 10_000;
/// Avisos sin contestar que se guardan.
const MAX_AVISOS: usize = 5;

/// Alguien que espera que este usuario conteste.
#[derive(Debug, Clone, PartialEq)]
struct Aviso {
    /// Quién invita o pide, y su conexión: si entró otro en ese lugar, ya no vale.
    de: i16,
    conn: i32,
    /// `true`: pide entrar al grupo del usuario. `false`: lo invita al suyo.
    pide: bool,
    desde: u32,
}

/// Lo del grupo de cada usuario.
#[derive(Debug, Clone, Default)]
pub struct GrupoUsuario {
    avisos: Vec<Aviso>,
    /// Lo último que se le mandó.
    enviado: Option<(Vec<MiembroGrupo>, Vec<AvisoGrupo>)>,
}

impl World {
    pub(crate) fn info_grupo(&mut self, ui: i16, m: &str) {
        self.write_console_msg(1, ui, m, font::PARTY);
    }

    fn vigente(&self, a: &Aviso) -> bool {
        let u = &self.users[a.de as usize];
        u.flags.user_logged && u.conn_id == a.conn && self.get_tick_count().wrapping_sub(a.desde) < ESPERA_MS
    }

    /// `/GRUPO ...` del cliente nuevo.
    pub(crate) fn comando_grupo(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.grupo_simple {
            self.info_grupo(ui, "Usá /CREARPARTY y /PARTY.");
            return Ok(());
        }
        let (que, nombre) = args.split_once(' ').unwrap_or((args, ""));
        let nombre = nombre.trim();
        match que.to_uppercase().as_str() {
            "INVITAR" => {
                let t = if nombre.is_empty() { self.users[ui as usize].flags.target_user } else { self.usuario_conectado(nombre) };
                self.grupo_invitar(ui, t)?;
            }
            "SI" => self.grupo_contestar(ui, nombre, true)?,
            "NO" => self.grupo_contestar(ui, nombre, false)?,
            "SALIR" => self.salir_de_party(ui)?,
            "ECHAR" => self.handle_party_kick(ui, nombre)?,
            "LIDER" => self.handle_party_set_leader(ui, nombre)?,
            _ => self.info_grupo(ui, "/GRUPO INVITAR nombre, /GRUPO SALIR, /GRUPO ECHAR nombre o /GRUPO LIDER nombre."),
        }
        Ok(())
    }

    /// Por qué `nuevo` no puede estar en el grupo de `lider` (o armar uno con él).
    fn grupo_impedimento(&self, lider: i16, nuevo: i16) -> VbResult<Option<String>> {
        let n = &self.users[nuevo as usize];
        let rango = player_type::ADMIN | player_type::DIOS | player_type::SEMI_DIOS | player_type::CONSEJERO;
        if n.party_index != 0 {
            return Ok(Some(format!("{} ya está en un grupo.", n.name)));
        }
        if n.flags.privilegios & rango > self.users[lider as usize].flags.privilegios & rango {
            return Ok(Some("No podés sumar a tu grupo a alguien del staff.".into()));
        }
        let pi = self.users[lider as usize].party_index;
        let otros: Vec<i16> = if pi > 0 { self.miembros_de(pi) } else { vec![lider] };
        if otros.len() >= PARTY_MAXMEMBERS {
            return Ok(Some(format!("El grupo está lleno: entran {PARTY_MAXMEMBERS}.")));
        }
        Ok(self.razon_bando_entre(&otros, nuevo))
    }

    fn grupo_invitar(&mut self, ui: i16, t: i16) -> VbResult<()> {
        let pi = self.users[ui as usize].party_index;
        if t <= 0 || !self.users[t as usize].flags.user_logged {
            self.info_grupo(ui, "No está jugando. Escribí el nombre o hacele clic antes de invitar.");
            return Ok(());
        }
        if t == ui {
            self.info_grupo(ui, "No podés invitarte a vos.");
            return Ok(());
        }
        if pi > 0 && !self.es_lider(ui) {
            self.info_grupo(ui, "Sólo el líder invita.");
            return Ok(());
        }
        // Si ya había pedido entrar, invitarlo es aceptarlo.
        if self.grupo_pidio(ui, t) {
            return self.grupo_contestar_a(ui, t, true);
        }
        if let Some(r) = self.grupo_impedimento(ui, t)? {
            self.info_grupo(ui, &r);
            return Ok(());
        }
        let nombre = self.users[t as usize].name.clone();
        if !self.grupo_avisar(t, ui, false) {
            self.info_grupo(ui, &format!("Ya invitaste a {nombre}: esperá que conteste."));
            return Ok(());
        }
        self.info_grupo(ui, &format!("Invitaste a {nombre} a tu grupo."));
        let de = self.users[ui as usize].name.clone();
        let como = if self.entiende_grupo(t) { "" } else { " Para entrar, hacele clic y escribí /PARTY." };
        self.info_grupo(t, &format!("{de} te invita a su grupo.{como}"));
        Ok(())
    }

    /// `/PARTY` con el grupo simple. `t`: a quién se le hizo clic.
    pub(crate) fn grupo_pedir(&mut self, ui: i16, t: i16) -> VbResult<()> {
        if self.users[ui as usize].party_index > 0 {
            self.info_grupo(ui, "Ya estás en un grupo.");
            return Ok(());
        }
        // Si lo habían invitado, es la respuesta.
        let invito = self.users[ui as usize].grupo.avisos.iter().any(|a| a.de == t && !a.pide && self.vigente(a));
        if t > 0 && invito {
            return self.grupo_contestar_a(ui, t, true);
        }
        let pi = if t > 0 { self.users[t as usize].party_index } else { 0 };
        if pi <= 0 {
            self.info_grupo(ui, "Hacele clic a alguien que esté en un grupo para pedirle entrar, o invitalo al tuyo.");
            return Ok(());
        }
        let lider = self.miembros_de(pi)[0];
        if let Some(r) = self.grupo_impedimento(lider, ui)? {
            self.info_grupo(ui, &r);
            return Ok(());
        }
        let nl = self.users[lider as usize].name.clone();
        if self.grupo_avisar(lider, ui, true) {
            let n = self.users[ui as usize].name.clone();
            self.info_grupo(ui, &format!("Le pediste a {nl} entrar a su grupo."));
            // El .exe viejo contesta con el comando de siempre.
            self.users[ui as usize].party_solicitud = pi;
            let como = if self.entiende_grupo(lider) { String::new() } else { format!(" Para aceptarlo escribí /ACCEPTPARTY {n}") };
            self.info_grupo(lider, &format!("{n} quiere entrar a tu grupo.{como}"));
        } else {
            self.info_grupo(ui, &format!("Ya le pediste a {nl}: esperá que conteste."));
        }
        Ok(())
    }

    /// Le deja a `a` el aviso de `de`. `false`: ya se lo dejó hace un momento.
    fn grupo_avisar(&mut self, a: i16, de: i16, pide: bool) -> bool {
        let ahora = self.get_tick_count();
        let mut l = std::mem::take(&mut self.users[a as usize].grupo.avisos);
        l.retain(|x| self.vigente(x));
        let repetido = l.iter().any(|x| x.de == de && x.pide == pide && ahora.wrapping_sub(x.desde) < REPETIR_MS);
        if !repetido {
            l.retain(|x| x.de != de);
            if l.len() >= MAX_AVISOS {
                l.remove(0);
            }
            l.push(Aviso { de, conn: self.users[de as usize].conn_id, pide, desde: ahora });
        }
        self.users[a as usize].grupo.avisos = l;
        !repetido
    }

    fn grupo_contestar(&mut self, ui: i16, nombre: &str, si: bool) -> VbResult<()> {
        let de = self.users[ui as usize].grupo.avisos.iter().rev().find(|a| {
            self.vigente(a) && (nombre.is_empty() || self.users[a.de as usize].name.eq_ignore_ascii_case(nombre))
        });
        match de.map(|a| a.de) {
            Some(d) => self.grupo_contestar_a(ui, d, si),
            None => {
                self.info_grupo(ui, "Esa invitación ya no vale.");
                Ok(())
            }
        }
    }

    /// `t` le pidió entrar a `ui` y todavía espera.
    pub(crate) fn grupo_pidio(&self, ui: i16, t: i16) -> bool {
        self.users[ui as usize].grupo.avisos.iter().any(|a| a.de == t && a.pide && self.vigente(a))
    }

    /// Al dejar el personaje: ni sus avisos ni los que dejó le quedan al que entre después en esa conexión.
    pub(crate) fn grupo_al_salir(&mut self, ui: i16) {
        self.users[ui as usize].grupo = GrupoUsuario::default();
        for i in 1..=self.last_user {
            self.users[i as usize].grupo.avisos.retain(|a| a.de != ui);
        }
    }

    pub(crate) fn grupo_contestar_a(&mut self, ui: i16, de: i16, si: bool) -> VbResult<()> {
        let avisos = &mut self.users[ui as usize].grupo.avisos;
        let Some(i) = avisos.iter().position(|a| a.de == de) else {
            return Ok(());
        };
        let pide = avisos.remove(i).pide;
        let (yo, el) = (self.users[ui as usize].name.clone(), self.users[de as usize].name.clone());
        if !si {
            self.info_grupo(de, &if pide { format!("{yo} no te aceptó en el grupo.") } else { format!("{yo} no quiso entrar al grupo.") });
            return Ok(());
        }
        let (lider, nuevo) = if pide { (ui, de) } else { (de, ui) };
        let r = if self.users[lider as usize].party_index > 0 && !self.es_lider(lider) {
            Some(format!("{} ya no es el líder de ese grupo.", self.users[lider as usize].name))
        } else {
            self.grupo_impedimento(lider, nuevo)?
        };
        if let Some(r) = r {
            self.info_grupo(ui, &r);
            self.info_grupo(de, &format!("{el}, no se pudo: {r}"));
            return Ok(());
        }
        self.grupo_sumar(lider, nuevo)?;
        self.users[nuevo as usize].grupo.avisos.clear();
        Ok(())
    }

    /// Cada segundo: a los del cliente nuevo que están en un grupo o tienen avisos, si cambió algo.
    pub(crate) fn grupo_segundo(&mut self) {
        if !self.opts.grupo_simple {
            return;
        }
        for ui in 1..=self.last_user {
            if !self.users[ui as usize].flags.user_logged || !self.entiende_grupo(ui) {
                continue;
            }
            let ahora = self.get_tick_count();
            let avisos: Vec<AvisoGrupo> = self.users[ui as usize]
                .grupo
                .avisos
                .iter()
                .filter(|a| self.vigente(a))
                .map(|a| {
                    let u = &self.users[a.de as usize];
                    let cuantos = if a.pide { 0 } else { self.cant_miembros(a.de).unwrap_or(0).max(1) as u8 };
                    // De a diez segundos: alcanza para la barra y no manda un paquete por segundo.
                    let quedan = (ESPERA_MS - ahora.wrapping_sub(a.desde)).div_ceil(10_000) as u8 * 10;
                    AvisoGrupo { nombre: u.name.clone(), pide: a.pide, nivel: u.stats.elv, clase: u.clase as u8, cuantos, quedan }
                })
                .collect();
            let estado = (self.estado_del_grupo(ui), avisos);
            let antes = &self.users[ui as usize].grupo.enviado;
            if antes.as_ref() == Some(&estado) || (antes.is_none() && estado.0.is_empty() && estado.1.is_empty()) {
                continue;
            }
            let b = PaqueteExtra::Grupo { miembros: estado.0.clone(), avisos: estado.1.clone() }.bytes();
            self.write_raw(ui, &b);
            self.users[ui as usize].grupo.enviado = Some(estado);
        }
    }

    fn entiende_grupo(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= ao_protocol::VERSION_GRUPO
    }

    /// Los del grupo de `ui`, con él, el líder primero.
    fn estado_del_grupo(&self, ui: i16) -> Vec<MiembroGrupo> {
        let yo = &self.users[ui as usize];
        if yo.party_index <= 0 {
            return Vec::new();
        }
        let parte = |a: i32, b: i32| if b > 0 { (a.clamp(0, b) * 100 + b - 1) / b } else { 0 } as u8;
        self.miembros_de(yo.party_index)
            .into_iter()
            .enumerate()
            .map(|(i, o)| {
                let u = &self.users[o as usize];
                let oculto = u.pos.map != yo.pos.map && self.sede_de(u.pos.map).is_some(); // D-530
                MiembroGrupo {
                    nombre: u.name.clone(),
                    clase: u.clase as u8,
                    nivel: u.stats.elv,
                    vida: parte(u.stats.min_hp as i32, u.stats.max_hp as i32),
                    mana: if u.stats.max_man > 0 { parte(u.stats.min_man as i32, u.stats.max_man as i32) } else { 255 },
                    lider: i == 0,
                    muerto: u.flags.muerto != 0,
                    cobra: self.comparte_exp(o, yo.pos.map, yo.pos.x, yo.pos.y),
                    mapa: if oculto { 0 } else { self.mapa_para_cliente(u.pos.map) },
                    x: u.pos.x.clamp(0, 255) as u8,
                    y: u.pos.y.clamp(0, 255) as u8,
                }
            })
            .collect()
    }
}
