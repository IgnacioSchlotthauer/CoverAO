//! Torneos 1 contra 1 por eliminación (REFERENCIA-IMPERIUM #39, D-195..D-197).
//!
//! CoverAO V0.9 no tiene torneos y el `modTorneo.bas` de este repo es código muerto. La base es
//! `Torneos.bas` de InmortalAO (`torneo_iniciar` / `torneo_entrar` / `torneo_sale`: inscripción
//! con cupos y costo, anuncio a todos, peleas de a dos en una arena y el ganador sigue), sobre la
//! sala de duelos de D-095 y la mecánica de los retos (D-178):
//!
//! - Un GM abre la inscripción con `/TORNEO CREAR cupos [inscripción] [premio] [nivel mínimo]
//!   [nivel máximo]`, o se abre sola cada `torneo_cada_minutos` (`[compat]`).
//! - `/PARTICIPAR` anota (y cobra la inscripción); `/SALIRTORNEO` borra (devuelve la inscripción
//!   si no empezó). La inscripción dura [`INSCRIPCION_S`] o hasta llenar los cupos.
//! - Rondas por eliminación con sorteo; si queda uno sin rival pasa solo. Cada pelea se anuncia
//!   [`ESPERA_PELEA_S`] antes y se lleva a los dos a la sala de duelos (curados). El primero que
//!   muere pierde (no pierde el inventario, como en `/DUELO`); los dos vuelven a donde estaban.
//!   Si al llamarlo no está conectado, está muerto, preso, navegando o comerciando, pierde por
//!   no presentarse. A los [`DURACION_PELEA_S`] gana el que tiene más vida (en proporción).
//! - El campeón cobra el premio más todas las inscripciones. Todo se anuncia en el chat global
//!   (consola 3, la pestaña "Global" del cliente nuevo).
//! - Mientras dura, la sala de duelos queda reservada (`/DUELO` y `/RETAR` esperan).

use crate::consts::MAXORO;
use crate::send::{console_msg, font, SendTarget};
use crate::sociales::{CONSOLA_GLOBAL, NO_HABILITADO};
use crate::world::World;
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// Segundos de inscripción.
pub const INSCRIPCION_S: i32 = 180;
/// Segundos entre el anuncio de una pelea y la llamada a la sala.
pub const ESPERA_PELEA_S: i32 = 10;
/// Duración máxima de una pelea.
pub const DURACION_PELEA_S: i32 = 180;
/// Cupos posibles.
pub const MIN_CUPOS: usize = 2;
pub const MAX_CUPOS: usize = 32;
/// Torneo automático: cupos, inscripción, premio y nivel mínimo.
pub const AUTO_CUPOS: usize = 8;
pub const AUTO_INSCRIPCION: i32 = 1_000;
pub const AUTO_PREMIO: i32 = 25_000;
pub const AUTO_NIVEL_MIN: u8 = 15;

/// Una pelea del torneo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pelea {
    pub a: String,
    pub b: String,
    /// Cuenta regresiva: hasta la llamada (fuera de la sala) o hasta el fin por tiempo.
    pub segundos: i32,
    pub en_sala: bool,
    /// Ya se avisó que la sala estaba ocupada.
    pub aviso_ocupada: bool,
}

/// Un torneo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Torneo {
    /// `true` cuando cerró la inscripción.
    pub en_curso: bool,
    /// Segundos que quedan de inscripción.
    pub segundos: i32,
    pub cupos: usize,
    pub inscripcion: i32,
    pub premio: i32,
    pub nivel_min: u8,
    /// 0 = sin máximo.
    pub nivel_max: u8,
    /// Quién lo abrió (un GM o "automático").
    pub organizador: String,
    pub inscriptos: Vec<String>,
    /// Inscripciones cobradas.
    pub pozo: i64,
    pub ronda: u8,
    /// Los que todavía tienen que pelear en esta ronda.
    pub pendientes: Vec<String>,
    /// Los que pasaron a la siguiente.
    pub ganadores: Vec<String>,
    pub pelea: Option<Pelea>,
}

impl Torneo {
    /// Un personaje anotado cambió de nombre.
    fn renombrar(&mut self, viejo: &str, nuevo: &str) {
        let pelea = self.pelea.iter_mut().flat_map(|p| [&mut p.a, &mut p.b]);
        for n in self.inscriptos.iter_mut().chain(&mut self.pendientes).chain(&mut self.ganadores).chain(pelea) {
            if n.eq_ignore_ascii_case(viejo) {
                *n = nuevo.to_string();
            }
        }
    }

    fn sigue(&self, n: &str) -> bool {
        self.pendientes.iter().chain(self.ganadores.iter()).any(|x| x.eq_ignore_ascii_case(n))
            || self.pelea.as_ref().is_some_and(|p| p.a.eq_ignore_ascii_case(n) || p.b.eq_ignore_ascii_case(n))
    }

    fn inscripto(&self, n: &str) -> bool {
        self.inscriptos.iter().any(|x| x.eq_ignore_ascii_case(n))
    }

    /// Texto del nivel pedido.
    fn texto_nivel(&self) -> String {
        match (self.nivel_min, self.nivel_max) {
            (0 | 1, 0) => "cualquier nivel".into(),
            (a, 0) => format!("nivel {a} o más"),
            (0 | 1, b) => format!("hasta nivel {b}"),
            (a, b) => format!("nivel {a} a {b}"),
        }
    }
}

/// Estado de los torneos.
#[derive(Debug, Clone, Default)]
pub struct EstadoTorneos {
    pub actual: Option<Torneo>,
    /// Segundos desde que terminó el último (para el automático).
    pub segundos_sin_torneo: i32,
}

impl World {
    fn anunciar_torneo(&mut self, m: &str) {
        self.send_data(SendTarget::ToAll, 0, &console_msg(CONSOLA_GLOBAL, &format!("Torneo> {m}"), font::GUILD));
    }

    /// ¿La sala de duelos está reservada para un torneo?
    pub fn torneo_reserva_sala(&self) -> bool {
        self.opts.torneos && self.torneos.actual.as_ref().is_some_and(|t| t.en_curso)
    }

    /// `/TORNEO [CREAR ...|CANCELAR|EMPEZAR]`.
    pub fn comando_torneo(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.torneos {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let p: Vec<&str> = args.split_whitespace().collect();
        let sub = p.first().map(|x| x.to_uppercase()).unwrap_or_default();
        if sub.is_empty() || !self.es_gm(ui) {
            self.info_torneo(ui);
            return Ok(());
        }
        let gm = self.users[ui as usize].name.clone();
        match sub.as_str() {
            "CREAR" => {
                let n = |i: usize, d: i64| p.get(i).and_then(|x| x.parse::<i64>().ok()).unwrap_or(d);
                let cupos = n(1, AUTO_CUPOS as i64);
                if !(MIN_CUPOS as i64..=MAX_CUPOS as i64).contains(&cupos) {
                    self.info(ui, &format!("Utilizá /TORNEO CREAR CUPOS [INSCRIPCION] [PREMIO] [NIVELMIN] [NIVELMAX]; cupos entre {MIN_CUPOS} y {MAX_CUPOS}."));
                    return Ok(());
                }
                let (ins, premio, nmin, nmax) = (n(2, 0), n(3, 0), n(4, 0), n(5, 0));
                if !(0..=MAXORO as i64).contains(&ins) || !(0..=MAXORO as i64).contains(&premio) || !(0..=255).contains(&nmin) || !(0..=255).contains(&nmax) {
                    self.info(ui, "Valores fuera de rango.");
                    return Ok(());
                }
                if self.torneos.actual.is_some() {
                    self.info(ui, "Ya hay un torneo. /TORNEO CANCELAR lo termina.");
                    return Ok(());
                }
                self.abrir_torneo(cupos as usize, ins as i32, premio as i32, nmin as u8, nmax as u8, &gm);
                self.append_log("Torneos.log", &[format!("{} {gm} abrió un torneo: {cupos} cupos, {ins} de inscripción, {premio} de premio", self.fecha_hora())]);
            }
            "CANCELAR" => {
                if self.torneos.actual.is_none() {
                    self.info(ui, "No hay ningún torneo.");
                } else {
                    self.cancelar_torneo(&format!("{gm} canceló el torneo."));
                }
            }
            "EMPEZAR" => match &self.torneos.actual {
                Some(t) if !t.en_curso => {
                    self.torneos.actual.as_mut().expect("torneo").segundos = 0;
                }
                _ => self.info(ui, "No hay un torneo en inscripción."),
            },
            _ => self.info(ui, "Utilizá /TORNEO, /TORNEO CREAR CUPOS [INSCRIPCION] [PREMIO] [NIVELMIN] [NIVELMAX], /TORNEO EMPEZAR o /TORNEO CANCELAR."),
        }
        Ok(())
    }

    fn abrir_torneo(&mut self, cupos: usize, inscripcion: i32, premio: i32, nivel_min: u8, nivel_max: u8, organizador: &str) {
        let t = Torneo {
            segundos: INSCRIPCION_S,
            cupos,
            inscripcion,
            premio,
            nivel_min,
            nivel_max,
            organizador: organizador.into(),
            ..Default::default()
        };
        let costo = if inscripcion > 0 { format!("{inscripcion} monedas de oro de inscripción") } else { "inscripción gratis".into() };
        let msg = format!(
            "¡Se abrió la inscripción a un torneo 1 contra 1! {cupos} cupos, {costo}, {}. Premio: {premio} monedas de oro más las inscripciones. Escribí /PARTICIPAR (cierra en {} minutos).",
            t.texto_nivel(),
            INSCRIPCION_S / 60
        );
        self.torneos.actual = Some(t);
        self.anunciar_torneo(&msg);
    }

    /// `/TORNEO` sin argumentos (o de un jugador): estado.
    fn info_torneo(&mut self, ui: i16) {
        let Some(t) = self.torneos.actual.clone() else {
            let prox = if self.opts.torneo_cada_minutos > 0 {
                let faltan = (self.opts.torneo_cada_minutos * 60 - self.torneos.segundos_sin_torneo).max(0);
                format!(" El próximo torneo automático abre en unos {} minutos.", (faltan + 59) / 60)
            } else {
                String::new()
            };
            self.info(ui, &format!("No hay ningún torneo en este momento.{prox}"));
            return;
        };
        let yo = self.users[ui as usize].name.clone();
        if !t.en_curso {
            let estoy = if t.inscripto(&yo) { " Estás anotado." } else { " Para anotarte escribí /PARTICIPAR." };
            self.info(
                ui,
                &format!(
                    "Torneo en inscripción: {}/{} anotados, {} monedas de inscripción, {}, premio {} + {} del pozo. Cierra en {} segundos.{estoy}",
                    t.inscriptos.len(),
                    t.cupos,
                    t.inscripcion,
                    t.texto_nivel(),
                    t.premio,
                    t.pozo,
                    t.segundos
                ),
            );
        } else {
            let pelea = t.pelea.as_ref().map(|p| format!(" Pelea: {} contra {}.", p.a, p.b)).unwrap_or_default();
            let sigo = if t.sigue(&yo) { " Seguís en carrera." } else { "" };
            self.info(
                ui,
                &format!(
                    "Torneo en curso, ronda {}: quedan {} por pelear y {} ya pasaron.{pelea} Premio: {} monedas de oro.{sigo}",
                    t.ronda,
                    t.pendientes.len(),
                    t.ganadores.len(),
                    t.premio as i64 + t.pozo
                ),
            );
        }
    }

    /// `/PARTICIPAR`.
    pub fn participar_torneo(&mut self, ui: i16) -> VbResult<()> {
        if !self.opts.torneos {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let Some(t) = self.torneos.actual.clone() else {
            self.info(ui, "No hay ningún torneo abierto. /TORNEO dice cuándo es el próximo.");
            return Ok(());
        };
        let u = &self.users[ui as usize];
        let yo = u.name.clone();
        let rechazo = if t.en_curso {
            Some("El torneo ya cerró la inscripción.".to_string())
        } else if t.inscripto(&yo) {
            Some("Ya estás anotado.".into())
        } else if t.inscriptos.len() >= t.cupos {
            Some("El torneo no tiene más cupos.".into())
        } else if self.es_gm(ui) {
            Some("Los GMs no participan de los torneos.".into())
        } else if u.flags.muerto == 1 {
            Some("Estás muerto.".into())
        } else if u.stats.elv < t.nivel_min || (t.nivel_max > 0 && u.stats.elv > t.nivel_max) {
            Some(format!("Este torneo es para {}.", t.texto_nivel()))
        } else if u.stats.gld < t.inscripcion {
            Some(format!("Necesitás {} monedas de oro encima para la inscripción.", t.inscripcion))
        } else {
            None
        };
        if let Some(m) = rechazo {
            self.info(ui, &m);
            return Ok(());
        }
        self.users[ui as usize].stats.gld -= t.inscripcion;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
        let tt = self.torneos.actual.as_mut().expect("torneo");
        tt.inscriptos.push(yo.clone());
        tt.pozo += t.inscripcion as i64;
        let (n, cupos) = (tt.inscriptos.len(), tt.cupos);
        if n >= cupos {
            tt.segundos = 0;
        }
        self.info(
            ui,
            "Te anotaste en el torneo. Cuando te toque pelear se te llama a la sala de duelos: tenés que estar conectado, vivo, sin navegar ni comerciar. /SALIRTORNEO para borrarte.",
        );
        self.anunciar_torneo(&format!("{yo} se anotó ({n}/{cupos})."));
        Ok(())
    }

    /// `/SALIRTORNEO`.
    pub fn salir_torneo(&mut self, ui: i16) -> VbResult<()> {
        if !self.opts.torneos {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        let Some(t) = self.torneos.actual.clone() else {
            self.info(ui, "No hay ningún torneo.");
            return Ok(());
        };
        if !t.en_curso {
            if !t.inscripto(&yo) {
                self.info(ui, "No estás anotado.");
                return Ok(());
            }
            let tt = self.torneos.actual.as_mut().expect("torneo");
            tt.inscriptos.retain(|x| !x.eq_ignore_ascii_case(&yo));
            tt.pozo -= t.inscripcion as i64;
            self.devolver_oro(ui, t.inscripcion);
            self.info(ui, "Te borraste del torneo y se te devolvió la inscripción.");
            self.anunciar_torneo(&format!("{yo} se borró del torneo."));
            return Ok(());
        }
        if !t.sigue(&yo) {
            self.info(ui, "No seguís en el torneo.");
            return Ok(());
        }
        self.retirar_del_torneo(&yo, "se retiró");
        Ok(())
    }

    fn devolver_oro(&mut self, ui: i16, oro: i32) {
        if oro <= 0 {
            return;
        }
        let u = &mut self.users[ui as usize];
        if u.stats.gld as i64 + oro as i64 > MAXORO as i64 {
            u.stats.banco = u.stats.banco.saturating_add(oro);
        } else {
            u.stats.gld += oro;
        }
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ServerPacket::UpdateGold { gld });
    }

    /// Saca a un jugador del torneo en curso: si estaba peleando gana el otro.
    fn retirar_del_torneo(&mut self, nombre: &str, motivo: &str) {
        let Some(t) = self.torneos.actual.as_mut() else { return };
        t.pendientes.retain(|x| !x.eq_ignore_ascii_case(nombre));
        t.ganadores.retain(|x| !x.eq_ignore_ascii_case(nombre));
        let rival = t.pelea.as_ref().and_then(|p| {
            if p.a.eq_ignore_ascii_case(nombre) {
                Some(p.b.clone())
            } else if p.b.eq_ignore_ascii_case(nombre) {
                Some(p.a.clone())
            } else {
                None
            }
        });
        self.anunciar_torneo(&format!("{nombre} {motivo} y queda afuera."));
        if let Some(r) = rival {
            self.fin_pelea(Some(&r), nombre);
        }
    }

    /// Cancela el torneo: devuelve las inscripciones si no empezó y saca a los de la sala.
    pub(crate) fn torneo_renombrar(&mut self, viejo: &str, nuevo: &str) {
        if let Some(t) = self.torneos.actual.as_mut() {
            t.renombrar(viejo, nuevo);
        }
    }

    /// Le suma oro al banco de un personaje desconectado, si todavía existe.
    fn oro_al_banco(&self, nombre: &str, oro: i32) {
        let path = self.paths.charfile(nombre);
        if !crate::sociales::nombre_valido(nombre) || !path.is_file() {
            return;
        }
        let b: i64 = vb6compat::ini::get_var(&path, "STATS", "BANCO").trim().parse().unwrap_or(0);
        let _ = vb6compat::ini::write_var(&path, "STATS", "BANCO", Some(&(b + oro as i64).min(MAXORO as i64).to_string()));
    }

    /// D-648: el servidor se apaga y el torneo vive sólo en memoria: se devuelve todo, también si ya había empezado.
    pub(crate) fn torneo_al_apagar(&mut self) {
        if let Some(t) = self.torneos.actual.as_mut() {
            t.en_curso = false;
            self.cancelar_torneo("El torneo se canceló: el servidor se reinicia.");
        }
    }

    fn cancelar_torneo(&mut self, motivo: &str) {
        let Some(t) = self.torneos.actual.take() else { return };
        if let Some(p) = &t.pelea {
            if p.en_sala {
                for n in [&p.a, &p.b] {
                    let ui = self.usuario_conectado(n);
                    if ui > 0 {
                        self.sacar_de_sala_torneo(ui);
                    }
                }
            }
        }
        if !t.en_curso && t.inscripcion > 0 {
            for n in &t.inscriptos {
                let ui = self.usuario_conectado(n);
                if ui > 0 {
                    self.devolver_oro(ui, t.inscripcion);
                    self.guardar_ahora(ui);
                } else {
                    self.oro_al_banco(n, t.inscripcion);
                }
            }
        }
        self.torneos.segundos_sin_torneo = 0;
        let devuelve = if !t.en_curso && t.inscripcion > 0 && !t.inscriptos.is_empty() { " Se devolvieron las inscripciones." } else { "" };
        self.anunciar_torneo(&format!("{motivo}{devuelve}"));
        self.append_log("Torneos.log", &[format!("{} cancelado: {motivo}", self.fecha_hora())]);
    }

    fn empezar_torneo(&mut self) {
        let Some(t) = self.torneos.actual.as_mut() else { return };
        if t.inscriptos.len() < MIN_CUPOS {
            self.cancelar_torneo("El torneo se canceló: no se anotaron suficientes jugadores.");
            return;
        }
        let mut v = t.inscriptos.clone();
        // Sorteo (Fisher-Yates con el generador del servidor).
        for i in (1..v.len()).rev() {
            let j = self.rng.random_number(0, i as i32) as usize;
            v.swap(i, j);
        }
        let t = self.torneos.actual.as_mut().expect("torneo");
        t.en_curso = true;
        t.ronda = 1;
        t.pendientes = v.clone();
        let n = v.len();
        let pozo = t.premio as i64 + t.pozo;
        self.anunciar_torneo(&format!(
            "¡Empieza el torneo con {n} jugadores! Premio: {pozo} monedas de oro. Primera ronda: {}.",
            v.chunks(2).map(|c| c.join(" contra ")).collect::<Vec<_>>().join(", ")
        ));
    }

    /// ¿Se puede llamar a la sala? (motivo si no).
    fn no_puede_pelear(&self, ui: i16) -> Option<&'static str> {
        if ui <= 0 {
            return Some("no está conectado");
        }
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            Some("está muerto")
        } else if u.pos.map == crate::worldsave::PRISION.map || u.counters.pena > 0 {
            Some("está preso")
        } else if u.flags.navegando == 1 {
            Some("está navegando")
        } else if u.flags.comerciando {
            Some("está comerciando")
        } else if u.flags.en_duelo == 1 || u.flags.en_death == 1 {
            Some("está en otra sala")
        } else {
            None
        }
    }

    /// Lleva a los dos de la pelea a la sala.
    fn llamar_pelea(&mut self) -> VbResult<()> {
        let Some(p) = self.torneos.actual.as_ref().and_then(|t| t.pelea.clone()) else { return Ok(()) };
        let sala = self.sala_duelo();
        if !self.mapa_valido(sala) {
            self.cancelar_torneo("El torneo se canceló: la sala de duelos no está disponible.");
            return Ok(());
        }
        // D-648: un reto termina solo por tiempo; los que entraron con /DUELO, no: le dejan la sala al torneo.
        if self.map_info(sala)?.num_users > 0 && self.sociales.reto.is_none() {
            for i in 1..=self.last_user {
                let u = &self.users[i as usize];
                if u.flags.user_logged && u.flags.en_duelo == 1 && u.pos.map == sala {
                    self.info(i, "Torneo> La sala de duelos la usa el torneo: volviste a donde estabas. Probá /DUELO cuando termine.");
                    self.sacar_de_sala_torneo(i);
                }
            }
        }
        if self.map_info(sala)?.num_users > 0 {
            if !p.aviso_ocupada {
                self.anunciar_torneo("La sala de duelos está ocupada: la pelea empieza apenas se libere.");
                if let Some(pp) = self.torneos.actual.as_mut().and_then(|t| t.pelea.as_mut()) {
                    pp.aviso_ocupada = true;
                }
            }
            return Ok(());
        }
        let (ua, ub) = (self.usuario_conectado(&p.a), self.usuario_conectado(&p.b));
        match (self.no_puede_pelear(ua), self.no_puede_pelear(ub)) {
            (None, None) => {}
            (Some(m), None) => {
                self.anunciar_torneo(&format!("{} no se presentó ({m}): gana {}.", p.a, p.b));
                return self.cerrar_pelea(Some(&p.b));
            }
            (None, Some(m)) => {
                self.anunciar_torneo(&format!("{} no se presentó ({m}): gana {}.", p.b, p.a));
                return self.cerrar_pelea(Some(&p.a));
            }
            (Some(_), Some(_)) => {
                self.anunciar_torneo(&format!("Ni {} ni {} se presentaron: quedan los dos afuera.", p.a, p.b));
                return self.cerrar_pelea(None);
            }
        }
        for (ui, x) in [(ua, 48i16), (ub, 52)] {
            {
                let u = &mut self.users[ui as usize];
                u.aux_pos = u.pos;
                u.flags.en_duelo = 1;
                u.stats.min_hp = u.stats.max_hp;
                u.stats.min_man = u.stats.max_man;
                u.stats.min_sta = u.stats.max_sta;
                (u.counters.veneno, u.counters.veneno_fuerte) = (0, 0);
            }
            self.sanar_estados(ui); // D-195: van curados del todo
            self.limpiar_habilidades(ui);
            self.write_update_user_stats(ui)?;
            let orig = WorldPos { map: sala, x, y: 50 };
            let mut pos = orig;
            self.closest_legal_pos(orig, &mut pos, false, true)?;
            if pos.x == 0 {
                pos = orig;
            }
            self.warp_user_char(ui, sala, pos.x, pos.y, true)?;
            self.info(ui, "Torneo> ¡A pelear! El primero que muere pierde (no se pierde el inventario).");
        }
        if let Some(pp) = self.torneos.actual.as_mut().and_then(|t| t.pelea.as_mut()) {
            pp.en_sala = true;
            pp.segundos = DURACION_PELEA_S;
        }
        Ok(())
    }

    fn sacar_de_sala_torneo(&mut self, ui: i16) {
        if self.users[ui as usize].flags.en_duelo != 1 {
            return;
        }
        let p = self.users[ui as usize].aux_pos;
        self.users[ui as usize].flags.en_duelo = 0;
        if let Err(e) = self.warp_user_char(ui, p.map, p.x, p.y, true) {
            tracing::error!("torneo: no se pudo sacar de la sala a {}: {e}", self.users[ui as usize].name);
        }
    }

    /// Termina la pelea en curso: `ganador` pasa de ronda (`None`: ninguno). Saca de la sala al
    /// que esté adentro.
    fn cerrar_pelea(&mut self, ganador: Option<&str>) -> VbResult<()> {
        let Some(t) = self.torneos.actual.as_mut() else { return Ok(()) };
        let Some(p) = t.pelea.take() else { return Ok(()) };
        if let Some(g) = ganador {
            t.ganadores.push(g.to_string());
        }
        if p.en_sala {
            for n in [&p.a, &p.b] {
                let ui = self.usuario_conectado(n);
                if ui > 0 {
                    self.sacar_de_sala_torneo(ui);
                }
            }
        }
        Ok(())
    }

    /// Fin de una pelea con un ganador o por abandono: anuncia, cura y saca de la sala.
    fn fin_pelea(&mut self, ganador: Option<&str>, perdedor: &str) {
        if let Some(g) = ganador {
            self.anunciar_torneo(&format!("{g} venció a {perdedor} y pasa de ronda."));
            let ui = self.usuario_conectado(g);
            if ui > 0 {
                let st = &mut self.users[ui as usize].stats;
                st.min_hp = st.max_hp;
                let _ = self.write_update_user_stats(ui);
            }
        }
        if let Err(e) = self.cerrar_pelea(ganador) {
            tracing::error!("torneo: {e}");
        }
    }

    /// `UserDie` en la sala de duelos (antes de sacarlo): si era una pelea del torneo, gana el
    /// otro. El que murió vuelve con el código de siempre del duelo.
    pub fn torneo_al_morir(&mut self, ui: i16) {
        if !self.opts.torneos {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        let Some(p) = self.torneos.actual.as_ref().and_then(|t| t.pelea.clone()).filter(|p| p.en_sala) else { return };
        let rival = if p.a.eq_ignore_ascii_case(&n) {
            p.b.clone()
        } else if p.b.eq_ignore_ascii_case(&n) {
            p.a.clone()
        } else {
            return;
        };
        // El muerto deja de contar como "en la sala" para `cerrar_pelea` (lo saca `UserDie`).
        if let Some(pp) = self.torneos.actual.as_mut().and_then(|t| t.pelea.as_mut()) {
            if pp.a.eq_ignore_ascii_case(&n) {
                pp.a.clear();
            } else {
                pp.b.clear();
            }
        }
        self.fin_pelea(Some(&rival), &n);
    }

    /// Al salir del juego: el que se va peleando pierde; el que sale de la sala vuelve a donde
    /// estaba antes de guardarse.
    pub fn torneo_abandono(&mut self, ui: i16) {
        self.torneo_dejar(ui, "se desconectó en plena pelea");
    }

    /// Saca a `ui` de la pelea en la que está, si está en una: pasa el rival.
    pub(crate) fn torneo_dejar(&mut self, ui: i16, motivo: &str) {
        if !self.opts.torneos {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        let en_pelea = self
            .torneos
            .actual
            .as_ref()
            .and_then(|t| t.pelea.as_ref())
            .is_some_and(|p| p.en_sala && (p.a.eq_ignore_ascii_case(&n) || p.b.eq_ignore_ascii_case(&n)));
        if en_pelea {
            self.sacar_de_sala_torneo(ui);
            self.retirar_del_torneo(&n, motivo);
        }
    }

    /// Cada segundo.
    pub fn torneos_segundo(&mut self) {
        if !self.opts.torneos {
            return;
        }
        if let Err(e) = self.torneos_segundo_inner() {
            tracing::error!("torneo: {e}");
        }
    }

    fn torneos_segundo_inner(&mut self) -> VbResult<()> {
        let Some(t) = self.torneos.actual.as_mut() else {
            if self.opts.torneo_cada_minutos > 0 {
                self.torneos.segundos_sin_torneo += 1;
                if self.torneos.segundos_sin_torneo >= self.opts.torneo_cada_minutos.saturating_mul(60) {
                    self.torneos.segundos_sin_torneo = 0;
                    self.abrir_torneo(AUTO_CUPOS, AUTO_INSCRIPCION, AUTO_PREMIO, AUTO_NIVEL_MIN, 0, "automático");
                }
            }
            return Ok(());
        };
        if !t.en_curso {
            t.segundos -= 1;
            let (s, n, c) = (t.segundos, t.inscriptos.len(), t.cupos);
            if s <= 0 {
                self.empezar_torneo();
            } else if s == 60 || s == 10 {
                self.anunciar_torneo(&format!("Quedan {s} segundos de inscripción ({n}/{c} anotados). /PARTICIPAR para entrar."));
            }
            return Ok(());
        }
        match t.pelea.clone() {
            Some(p) if !p.en_sala => {
                if p.segundos > 0 {
                    t.pelea.as_mut().expect("pelea").segundos -= 1;
                    return Ok(());
                }
                self.llamar_pelea()
            }
            Some(p) => {
                let quedan = p.segundos - 1;
                t.pelea.as_mut().expect("pelea").segundos = quedan;
                if quedan == 30 {
                    for n in [&p.a, &p.b] {
                        let ui = self.usuario_conectado(n);
                        if ui > 0 {
                            self.info(ui, "Torneo> Quedan 30 segundos: si nadie gana, pasa el que tenga más vida.");
                        }
                    }
                }
                if quedan > 0 {
                    return Ok(());
                }
                let vida = |w: &World, n: &str| -> f64 {
                    let ui = w.usuario_conectado(n);
                    if ui <= 0 {
                        return -1.0;
                    }
                    let st = &w.users[ui as usize].stats;
                    st.min_hp as f64 / (st.max_hp.max(1)) as f64
                };
                let (va, vb) = (vida(self, &p.a), vida(self, &p.b));
                let a_gana = va > vb || (va == vb && self.rng.random_number(0, 1) == 0);
                let (g, l) = if a_gana { (&p.a, &p.b) } else { (&p.b, &p.a) };
                self.anunciar_torneo(&format!("Se terminó el tiempo: {g} tenía más vida que {l}."));
                self.fin_pelea(Some(g), l);
                Ok(())
            }
            None => {
                if t.pendientes.len() >= 2 {
                    let a = t.pendientes.remove(0);
                    let b = t.pendientes.remove(0);
                    t.pelea = Some(Pelea { a: a.clone(), b: b.clone(), segundos: ESPERA_PELEA_S, en_sala: false, aviso_ocupada: false });
                    let r = t.ronda;
                    self.anunciar_torneo(&format!("Ronda {r}: {a} contra {b}. Empieza en {ESPERA_PELEA_S} segundos."));
                    for n in [&a, &b] {
                        let ui = self.usuario_conectado(n);
                        if ui > 0 {
                            self.write_console_msg(1, ui, "Torneo> ¡Te toca pelear! Estate vivo y sin navegar ni comerciar.", font::WARNING);
                        }
                    }
                    return Ok(());
                }
                if let Some(solo) = t.pendientes.pop() {
                    t.ganadores.push(solo.clone());
                    self.anunciar_torneo(&format!("{solo} no tiene rival en esta ronda y pasa solo."));
                    return Ok(());
                }
                match t.ganadores.len() {
                    0 => self.cancelar_torneo("El torneo terminó sin ganador."),
                    1 => self.coronar(),
                    _ => {
                        let mut v = std::mem::take(&mut t.ganadores);
                        for i in (1..v.len()).rev() {
                            let j = self.rng.random_number(0, i as i32) as usize;
                            v.swap(i, j);
                        }
                        let t = self.torneos.actual.as_mut().expect("torneo");
                        t.ronda += 1;
                        t.pendientes = v.clone();
                        let r = t.ronda;
                        let nombre = if v.len() == 2 { "¡Final!".to_string() } else { format!("Ronda {r}:") };
                        self.anunciar_torneo(&format!(
                            "{nombre} {}.",
                            v.chunks(2).map(|c| c.join(" contra ")).collect::<Vec<_>>().join(", ")
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    fn coronar(&mut self) {
        let Some(t) = self.torneos.actual.take() else { return };
        self.torneos.segundos_sin_torneo = 0;
        let campeon = t.ganadores[0].clone();
        let premio = (t.premio as i64 + t.pozo).min(MAXORO as i64) as i32;
        let ui = self.usuario_conectado(&campeon);
        if ui > 0 {
            self.devolver_oro(ui, premio);
            self.write_console_msg(1, ui, &format!("¡Ganaste el torneo! Cobraste {premio} monedas de oro."), font::GUILD);
        } else {
            self.oro_al_banco(&campeon, premio);
        }
        self.anunciar_torneo(&format!("¡{campeon} es el campeón del torneo y se lleva {premio} monedas de oro!"));
        self.append_log("Torneos.log", &[format!("{} campeón {campeon}: {premio} ({} jugadores)", self.fecha_hora(), t.inscriptos.len())]);
    }
}
