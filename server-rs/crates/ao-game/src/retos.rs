//! Reto 1 contra 1 (`/RETAR`, REFERENCIA-IMPERIUM #29, D-178), como `Retos.bas` de Imperium
//! Clásico (`SendFight` / `AcceptFight` / `UserDieFight`) reducido a dos jugadores y sobre la
//! sala de duelos de D-095.
//!
//! `/RETAR nick [oro]` desafía; el otro acepta con `/RETAR` al que lo desafió dentro de
//! [`RETO_ESPERA_S`] segundos. Los dos tienen que estar vivos en una zona segura (la regla de la
//! sala, D-095) y tener el oro de la apuesta encima; al aceptar se les descuenta y van a la sala.
//! El primero que muere pierde: el ganador cobra el pozo y los dos vuelven a donde estaban (el
//! derrotado, muerto y sin perder el inventario, como en `/DUELO`). Desconectarse es rendirse;
//! si pasan [`RETO_DURACION_S`] segundos es empate y se devuelve la apuesta.

use crate::consts::MAXORO;
use crate::send::{console_msg, font, SendTarget};
use crate::sociales::NO_HABILITADO;
use crate::world::World;
use ao_protocol::ServerPacket;
use vb6compat::VbResult;

/// Segundos para aceptar un desafío.
pub const RETO_ESPERA_S: i32 = 60;
/// Duración máxima de un reto.
pub const RETO_DURACION_S: i32 = 300;
/// Apuesta máxima.
pub const RETO_ORO_MAX: i32 = 10_000_000;

/// El reto en curso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetoActivo {
    pub a: String,
    pub b: String,
    pub oro: i32,
    pub segundos: i32,
}

impl World {
    /// Motivo por el que `ui` no puede entrar a un reto (o `None`).
    fn rechazo_reto(&self, ui: i16, oro: i32) -> VbResult<Option<String>> {
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            return Ok(Some("está muerto".into()));
        }
        if self.es_gm(ui) {
            return Ok(Some("es GM: los GMs no participan de retos".into()));
        }
        if u.stats.gld < oro {
            return Ok(Some(format!("no tiene {oro} monedas de oro encima")));
        }
        Ok(self.rechazo_sala(ui)?.map(|m| m.trim_end_matches('.').to_lowercase()))
    }

    /// `/RETAR nick [oro]`.
    pub fn retar(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.retos {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let uso = "Utilizá /RETAR NICK [ORO] (el otro acepta con /RETAR TUNICK).";
        let args = args.trim();
        let (nick, oro) = match args.rsplit_once(' ') {
            Some((n, o)) if o.trim().parse::<i64>().is_ok() => (n.trim(), o.trim().parse::<i64>().unwrap_or(0)),
            _ => (args, 0),
        };
        if nick.is_empty() {
            self.info(ui, uso);
            return Ok(());
        }
        if !(0..=RETO_ORO_MAX as i64).contains(&oro) {
            self.info(ui, &format!("La apuesta tiene que ser entre 0 y {RETO_ORO_MAX} monedas de oro."));
            return Ok(());
        }
        let oro = oro as i32;
        let sala = self.sala_duelo();
        if !self.mapa_valido(sala) {
            self.info(ui, "La sala de duelos no está disponible.");
            return Ok(());
        }
        let t = self.usuario_conectado(nick);
        if t == 0 {
            self.info(ui, "El usuario no está conectado.");
            return Ok(());
        }
        if t == ui {
            self.info(ui, "No podés retarte a vos mismo.");
            return Ok(());
        }
        if self.sociales.reto.is_some() {
            self.info(ui, "Ya hay un reto en curso. Esperá a que termine.");
            return Ok(());
        }
        if self.torneo_reserva_sala() {
            // D-195: la sala de duelos es del torneo mientras dura.
            self.info(ui, "La sala de duelos está reservada para el torneo en curso. Probá cuando termine.");
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        let otro = self.users[t as usize].name.clone();
        let ahora = self.tactual();
        // ¿El otro me desafió hace poco? Entonces esto es aceptar (con su apuesta).
        let s = &self.users[t as usize].social;
        let me_reto = s.reto_a == yo.to_uppercase()
            && (0..RETO_ESPERA_S * 1000).contains(&ahora.wrapping_sub(s.reto_t));
        if me_reto {
            let oro = s.reto_oro;
            if let Some(m) = self.rechazo_reto(ui, oro)? {
                self.info(ui, &format!("No podés aceptar el reto: {m}."));
                return Ok(());
            }
            if let Some(m) = self.rechazo_reto(t, oro)? {
                self.info(ui, &format!("{otro} ya no puede pelear: {m}."));
                self.users[t as usize].social.reto_a.clear();
                return Ok(());
            }
            if self.map_info(sala)?.num_users > 0 {
                self.info(ui, "La sala de duelos está ocupada. Probá en un rato.");
                return Ok(());
            }
            self.users[t as usize].social.reto_a.clear();
            self.users[ui as usize].social.reto_a.clear();
            return self.empezar_reto(t, ui, oro);
        }
        if let Some(m) = self.rechazo_reto(ui, oro)? {
            self.info(ui, &format!("No podés retar: {}.", m.replacen("está", "estás", 1).replacen("tiene", "tenés", 1).replacen("es GM", "sos GM", 1)));
            return Ok(());
        }
        let s = &mut self.users[ui as usize].social;
        s.reto_a = otro.to_uppercase();
        s.reto_oro = oro;
        s.reto_t = ahora;
        let apuesta = if oro > 0 { format!(" por {oro} monedas de oro") } else { String::new() };
        self.info(ui, &format!("Retaste a {otro}{apuesta}. Tiene {RETO_ESPERA_S} segundos para aceptar."));
        self.write_console_msg(
            1,
            t,
            &format!("Retos> {yo} te desafía a un duelo{apuesta}. Para aceptar escribí /RETAR {yo} (tenés {RETO_ESPERA_S} segundos)."),
            font::GUILD,
        );
        Ok(())
    }

    fn empezar_reto(&mut self, a: i16, b: i16, oro: i32) -> VbResult<()> {
        let sala = self.sala_duelo();
        for (ui, x) in [(a, 48), (b, 52)] {
            {
                let u = &mut self.users[ui as usize];
                u.stats.gld -= oro;
                u.aux_pos = u.pos;
                u.flags.en_duelo = 1;
            }
            self.limpiar_habilidades(ui);
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
            let mut p = ao_data::maps::WorldPos { map: sala, x, y: 50 };
            let orig = p;
            self.closest_legal_pos(orig, &mut p, false, true)?;
            if p.x == 0 {
                p = orig;
            }
            self.warp_user_char(ui, sala, p.x, p.y, true)?;
        }
        let na = self.users[a as usize].name.clone();
        let nb = self.users[b as usize].name.clone();
        self.sociales.reto = Some(RetoActivo { a: na.clone(), b: nb.clone(), oro, segundos: 0 });
        let apuesta = if oro > 0 { format!(" por {} monedas de oro", oro as i64 * 2) } else { String::new() };
        self.send_data(
            SendTarget::ToAll,
            0,
            &console_msg(1, &format!("Retos> {na} y {nb} se enfrentan en la sala de duelos{apuesta}."), font::GUILD),
        );
        self.append_log("Retos.log", &[format!("{} {na} vs {nb}: {oro} cada uno", self.fecha_hora())]);
        Ok(())
    }

    /// Termina el reto: `ganador` (índice) cobra; `None` es empate.
    pub(crate) fn terminar_reto(&mut self, ganador: Option<i16>, perdedor_nombre: &str) {
        let Some(r) = self.sociales.reto.take() else { return };
        match ganador {
            Some(g) => {
                let gn = self.users[g as usize].name.clone();
                let pozo = (r.oro as i64 * 2).min(MAXORO as i64) as i32;
                if pozo > 0 {
                    let gld = self.users[g as usize].stats.gld as i64 + pozo as i64;
                    if gld > MAXORO as i64 {
                        self.users[g as usize].stats.banco = self.users[g as usize].stats.banco.saturating_add(pozo);
                        self.info(g, &format!("Ganaste {pozo} monedas de oro: no te entraban encima y fueron a tu banco."));
                    } else {
                        self.users[g as usize].stats.gld += pozo;
                        self.info(g, &format!("Ganaste {pozo} monedas de oro."));
                    }
                    let gld = self.users[g as usize].stats.gld;
                    self.write(g, &ServerPacket::UpdateGold { gld });
                }
                let apuesta = if pozo > 0 { format!(" y se lleva {pozo} monedas de oro") } else { String::new() };
                self.send_data(
                    SendTarget::ToAll,
                    0,
                    &console_msg(1, &format!("Retos> {gn} venció a {perdedor_nombre}{apuesta}."), font::GUILD),
                );
                self.append_log("Retos.log", &[format!("{} ganó {gn} contra {perdedor_nombre}: {pozo}", self.fecha_hora())]);
                self.sacar_de_sala(g);
                // D-645: al que perdió lo guarda `user_die`, cuando terminó de morir, o su salida.
                self.guardar_lo_que_dio(g);
            }
            None => {
                for n in [&r.a, &r.b] {
                    let ui = self.usuario_conectado(n);
                    if ui > 0 {
                        self.users[ui as usize].stats.gld += r.oro;
                        let gld = self.users[ui as usize].stats.gld;
                        self.write(ui, &ServerPacket::UpdateGold { gld });
                        self.sacar_de_sala(ui);
                        self.guardar_lo_que_dio(ui);
                    }
                }
                self.send_data(
                    SendTarget::ToAll,
                    0,
                    &console_msg(1, &format!("Retos> El reto entre {} y {} terminó empatado.", r.a, r.b), font::GUILD),
                );
                self.append_log("Retos.log", &[format!("{} empate {} vs {}", self.fecha_hora(), r.a, r.b)]);
            }
        }
    }

    fn sacar_de_sala(&mut self, ui: i16) {
        if self.users[ui as usize].flags.en_duelo != 1 {
            return;
        }
        let p = self.users[ui as usize].aux_pos;
        self.users[ui as usize].flags.en_duelo = 0;
        if let Err(e) = self.warp_user_char(ui, p.map, p.x, p.y, true) {
            tracing::error!("reto: no se pudo sacar de la sala a {}: {e}", self.users[ui as usize].name);
        }
    }

    pub(crate) fn rival_en_reto(&self, ui: i16) -> Option<String> {
        let r = self.sociales.reto.as_ref()?;
        let n = &self.users[ui as usize].name;
        if r.a.eq_ignore_ascii_case(n) {
            Some(r.b.clone())
        } else if r.b.eq_ignore_ascii_case(n) {
            Some(r.a.clone())
        } else {
            None
        }
    }

    /// `UserDieFight`: el que muere en un reto pierde (lo llama `UserDie` antes de sacarlo de la
    /// sala de duelos).
    pub fn reto_al_morir(&mut self, ui: i16) {
        if !self.opts.retos {
            return;
        }
        let Some(rival) = self.rival_en_reto(ui) else { return };
        let g = self.usuario_conectado(&rival);
        let perdedor = self.users[ui as usize].name.clone();
        self.terminar_reto((g > 0).then_some(g), &perdedor);
    }

    /// Desconectarse en un reto (o con uno pendiente) es rendirse.
    pub fn reto_abandono(&mut self, ui: i16) {
        self.users[ui as usize].social.reto_a.clear();
        let Some(rival) = self.rival_en_reto(ui) else { return };
        let g = self.usuario_conectado(&rival);
        let perdedor = format!("{} (abandonó)", self.users[ui as usize].name);
        self.terminar_reto((g > 0).then_some(g), &perdedor);
    }

    /// Cada segundo: empate por tiempo.
    pub fn retos_segundo(&mut self) {
        let Some(r) = self.sociales.reto.as_mut() else { return };
        r.segundos += 1;
        if r.segundos == RETO_DURACION_S - 30 {
            let (a, b) = (r.a.clone(), r.b.clone());
            for n in [a, b] {
                let ui = self.usuario_conectado(&n);
                if ui > 0 {
                    self.info(ui, "Retos> Quedan 30 segundos: si nadie gana, es empate.");
                }
            }
        } else if r.segundos >= RETO_DURACION_S {
            self.terminar_reto(None, "");
        }
    }
}
