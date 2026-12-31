//! Comandos de usuario de `Protocol.bas` que no pertenecen a otro módulo: `/EST`, `/DESCANSAR`,
//! `/HOGAR`, `/RESUCITAR`, `/CURAR`, `/AYUDA`, `/MOTD`, `/UPTIME`, `/ENCUESTA`, `/BMSG`,
//! `/ROL`, `/GM`, `/BUG`, `/DESC`, `/PENAS`, `/CONTRASEÑA`, `/APOSTAR`, `/DENUNCIAR`, `/PING`,
//! duelos/deathmatch y algunos comandos de GM sueltos (IDs 239-247). Incluye `cCola` de
//! ayuda (ver [`crate::ayuda`]), `ConsultasPopulares.cls` y las apuestas (`Admin.bas`).

use crate::send::{console_msg, font, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{attr, class, npc_type, player_type, NUMSKILLS};
use ao_protocol::{ClientPacket, ServerPacket};
use vb6compat::ini::{get_var, write_var, ProfileFile};
use vb6compat::num::cint;
use vb6compat::strings::{lcase, str_int, ucase, val};
use vb6compat::{VbError, VbResult};

/// `NpcType` del Timbero en `NPCs.dat` (tabla de Imperium, Declares.bas:322-335: 12 apuestas).
/// `eNPCType.Timbero` vale 7, que en los datos son los piratas (D-096).
pub const NPC_APUESTAS: i16 = 12;
/// `MapaDuelo` (Declares.bas:32).
pub const MAPA_DUELO: i16 = 1;
/// `MapaDeath` (Declares.bas:33).
pub const MAPA_DEATH: i16 = 1;
/// `MinXBorder = XMinMapSize + (XWindow \ 2)` (General.bas:343).
const MIN_X_BORDER: i16 = 1 + crate::world::XWINDOW / 2;
/// `MinYBorder = YMinMapSize + (YWindow \ 2)` (General.bas:345).
const MIN_Y_BORDER: i16 = 1 + crate::world::YWINDOW / 2;

/// `tAPuestas` (Admin.bas:40): estadística global del timbero.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Apuestas {
    pub ganancias: i32,
    pub perdidas: i32,
    pub jugadas: i32,
}

/// `ConsultasPopulares` (ConsultasPopulares.cls): la encuesta en curso.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConsultaPopular {
    pub numero: i16,
    pub texto: String,
    pub nivel_requerido: i16,
    /// `pOpciones()`: `None` mientras no se haya hecho `ReDim` (sin encuesta actual).
    pub opciones: Option<Vec<i16>>,
}

/// `Tilde` (GameLogic.bas:1286).
pub fn tilde(data: &str) -> String {
    ucase(data)
        .replace('Á', "A")
        .replace('É', "E")
        .replace('Í', "I")
        .replace('Ó', "O")
        .replace('Ú', "U")
}

fn ini_write(path: &std::path::Path, sec: &str, key: &str, v: &str) {
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if let Err(e) = write_var(path, sec, key, Some(v)) {
        tracing::error!("No se pudo escribir {}: {}", path.display(), e);
    }
}

/// Espera entre una curación del sacerdote y la siguiente (D-623).
pub const SACERDOTE_CADA_MS: u32 = 10_000;
/// "Curar heridas graves" de Hechizos.dat: el efecto y el sonido de la curación.
const HECHIZO_DEL_SACERDOTE: i32 = 5;

impl World {
    // ------------------------------------------------------------------ carga

    /// `CargaApuestas` (FileIO.bas:2104).
    pub fn carga_apuestas(&mut self) {
        let p = self.paths.state_read("Dat/apuestas.dat");
        let g = |k: &str| vb6compat::num::clng(val(&get_var(&p, "Main", k))).unwrap_or(0);
        self.apuestas = Apuestas {
            ganancias: g("Ganancias"),
            perdidas: g("Perdidas"),
            jugadas: g("Jugadas"),
        };
    }

    /// `ConsultasPopulares.LoadData` (ConsultasPopulares.cls:76).
    pub fn cargar_consulta_popular(&mut self) {
        let p = self.paths.state_read("Dat/consultas.dat");
        let c = &mut self.consulta;
        c.numero = cint(val(&get_var(&p, "INIT", "ConsultaActual"))).unwrap_or(0);
        c.texto = get_var(&p, "INIT", "ConsultaActualTexto");
        // `pNivelRequerido = GetVar(...)`: conversión implícita String → Integer.
        c.nivel_requerido =
            vb6compat::strings::cint_str(&get_var(&p, "INIT", "NivelRequerido")).unwrap_or(0);
        if c.numero > 0 {
            let sec = format!("ENCUESTA{}", c.numero);
            let cant = cint(val(&get_var(&p, &sec, "CANTOPCIONES"))).unwrap_or(0);
            c.opciones = Some(
                (1..=cant.max(0))
                    .map(|i| cint(val(&get_var(&p, &sec, &format!("OPCION{i}")))).unwrap_or(0))
                    .collect(),
            );
        }
    }

    // ------------------------------------------------------------------ logs

    /// `LogHackAttemp` (General.bas:729): `logs\HackAttemps.log`.
    pub fn log_hack_attemp(&self, texto: &str) {
        let sep = "-".repeat(58);
        tracing::warn!(target: "hack", "{}", texto);
        self.append_log(
            "HackAttemps.log",
            &[sep.clone(), format!("{} {}", self.fecha_hora(), texto), sep],
        );
    }

    /// `LogGM` (General.bas:680): `logs\<Nombre>.log`.
    pub fn log_gm(&self, nombre: &str, texto: &str) {
        self.append_log(
            &format!("{nombre}.log"),
            &[format!("{} {}", self.fecha_hora(), texto)],
        );
    }

    // ------------------------------------------------------------------ dispatch

    /// Comandos de usuario de este módulo. Devuelve el paquete si no es de acá.
    pub fn handle_user_cmd_packet(
        &mut self,
        ui: i16,
        p: ClientPacket,
    ) -> VbResult<Option<ClientPacket>> {
        match p {
            ClientPacket::RequestEstadisticas => self.handle_request_estadisticas(ui),
            // `HandleUseSpellMacro` (Protocol.bas:2234): sólo lee el byte.
            ClientPacket::UseSpellMacro => {}
            ClientPacket::ModifySkills { points } => self.handle_modify_skills(ui, &points)?,
            ClientPacket::RequestAccountState => self.handle_request_account_state(ui)?,
            ClientPacket::Rest => self.handle_rest(ui)?,
            ClientPacket::Hogar => self.handle_hogar(ui)?,
            ClientPacket::Resucitate => self.handle_resucitate(ui)?,
            ClientPacket::Heal => self.handle_heal(ui)?,
            ClientPacket::Help => self.send_help(ui),
            ClientPacket::RequestStats => self.send_user_stats_txt(ui, ui)?,
            ClientPacket::RequestMOTD => self.send_motd(ui),
            ClientPacket::UpTime => self.handle_up_time(ui),
            ClientPacket::Inquiry => self.send_info_encuesta(ui)?,
            ClientPacket::CouncilMessage { chat } => self.handle_council_message(ui, &chat),
            ClientPacket::RoleMasterRequest { request } => {
                self.handle_role_master_request(ui, &request)
            }
            ClientPacket::GMRequest => self.handle_gm_request(ui),
            ClientPacket::BugReport { bug_report } => self.handle_bug_report(ui, &bug_report),
            ClientPacket::ChangeDescription { description } => {
                self.handle_change_description(ui, &description)
            }
            ClientPacket::Punishments { name } => self.handle_punishments(ui, &name)?,
            ClientPacket::ChangePassword { old_pass, new_pass } => {
                self.handle_change_password(ui, &old_pass, &new_pass)
            }
            ClientPacket::Gamble { amount } => self.handle_gamble(ui, amount)?,
            ClientPacket::InquiryVote { opt } => {
                let msg = self.do_votar(ui, opt as i16);
                self.write_console_msg(1, ui, &msg, font::GUILD);
            }
            ClientPacket::Denounce { text } => self.handle_denounce(ui, &text),
            ClientPacket::Ping => self.write(ui, &ServerPacket::Pong),
            ClientPacket::ChatColor { r, g, b } => self.handle_chat_color(ui, r, g, b),
            ClientPacket::Ignored => self.handle_ignored(ui),
            ClientPacket::CheckSlot { user_name, slot } => {
                self.handle_check_slot(ui, &user_name, slot)?
            }
            ClientPacket::SinDuelo => self.handle_sin_duelo(ui)?,
            ClientPacket::SinDeath => self.handle_sin_death(ui)?,
            ClientPacket::Duelo => self.handle_duelo(ui)?,
            ClientPacket::Death => self.handle_death(ui)?,
            ClientPacket::SearchObj { user_obj } => self.handle_search_obj(ui, &user_obj)?,
            ClientPacket::Beta { arg } => {
                // `beta_packet_enabled = false` lo ignora (D-007).
                if self.opts.beta_packet {
                    self.handle_beta(ui, arg)?
                }
            }
            other => return Ok(Some(other)),
        }
        Ok(None)
    }

    // ------------------------------------------------------------------ handlers

    /// `HandleRequestEstadisticas` (Protocol.bas:1878): skills, mini-stats y atributos.
    fn handle_request_estadisticas(&mut self, ui: i16) {
        let u = &self.users[ui as usize];
        let skills = u.stats.user_skills;
        let f = &u.faccion;
        let mini = ServerPacket::MiniStats {
            ciudadanos_matados: f.ciudadanos_matados as i32,
            renegados_matados: f.renegados_matados as i32,
            republicanos_matados: f.republicanos_matados as i32,
            armada_matados: f.armada_matados as i32,
            caos_matados: f.caos_matados as i32,
            milicianos_matados: f.milicianos_matados as i32,
            usuarios_matados: u.stats.usuarios_matados,
            np_cs_muertos: u.stats.npcs_muertos,
            clase: u.clase as u8,
            raza: u.raza as u8,
            genero: u.genero as u8,
            skill_pts: u.stats.skill_pts,
        };
        let a = |i: u8| u.stats.user_atributos[(i - 1) as usize];
        let atr = ServerPacket::Atributes {
            user_atributos: a(attr::FUERZA),
            user_atributos2: a(attr::AGILIDAD),
            user_atributos3: a(attr::INTELIGENCIA),
            user_atributos4: a(attr::CARISMA),
            user_atributos5: a(attr::CONSTITUCION),
        };
        self.write(ui, &ServerPacket::SendSkills { skills });
        self.write(ui, &mini);
        self.write(ui, &atr);
    }

    /// `HandleModifySkills` (Protocol.bas:2977). Un skill que pasa de 255 da Overflow
    /// (error 6) a mitad del recorrido, como el `Byte` del VB6 (R-067).
    fn handle_modify_skills(&mut self, ui: i16, points: &[u8; NUMSKILLS as usize]) -> VbResult<()> {
        // `points(i) < 0` nunca se cumple (Byte).
        let count: i16 = points.iter().map(|&p| p as i16).sum();
        if count > self.users[ui as usize].stats.skill_pts {
            let u = &self.users[ui as usize];
            let t = format!("{} IP:{} trató de hackear los skills.", u.name, u.ip);
            self.log_hack_attemp(&t);
            self.close_socket(ui, true);
            return Ok(());
        }
        let nivel = self.users[ui as usize].stats.elv;
        let por_nivel = self.opts.skills_tope_nivel;
        let mut devueltos: i16 = 0;
        let bonus: Vec<u8> = (1..=NUMSKILLS).map(|sk| self.bonus_skill_anillo(ui, sk)).collect();
        let st = &mut self.users[ui as usize].stats;
        for (i, &p) in points.iter().enumerate() {
            st.skill_pts = st
                .skill_pts
                .checked_sub(p as i16)
                .ok_or(VbError::Overflow)?;
            let tenia = st.user_skills[i] as i16;
            st.user_skills[i] = st.user_skills[i].checked_add(p).ok_or(VbError::Overflow)?;
            // D-251: el bonus del anillo no cuenta para el tope (no se devuelve como puntos).
            // D-552: el tope es el del nivel; el que ya lo pasaba se queda como está.
            let mut tope = 100 + bonus[i] as i16;
            if por_nivel {
                let del_nivel = ao_protocol::skills::tope_al_repartir(i as u8 + 1, nivel) as i16 + bonus[i] as i16;
                tope = del_nivel.max(tenia).min(tope);
            }
            if st.user_skills[i] as i16 > tope {
                st.skill_pts = st
                    .skill_pts
                    .checked_add(st.user_skills[i] as i16 - tope)
                    .ok_or(VbError::Overflow)?;
                if p > 0 {
                    devueltos += st.user_skills[i] as i16 - tope;
                }
                st.user_skills[i] = tope.min(255) as u8;
            }
        }
        if por_nivel && devueltos > 0 {
            let msg = format!("Volvieron {devueltos} puntos: en tu nivel cada skill llega hasta {}, salvo los de oficios.", ao_protocol::skills::tope_por_nivel(nivel));
            self.write_console_msg(1, ui, &msg, font::INFO);
            self.handle_request_estadisticas(ui);
        }
        Ok(())
    }

    /// `HandleRequestAccountState` (Protocol.bas:4653).
    fn handle_request_account_state(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if u.flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        let tn = u.flags.target_npc;
        if tn == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return Ok(());
        }
        let (npos, tipo, ci) = {
            let n = self.npc(tn as i32)?;
            (n.pos, n.npc_type as i16, n.ch.char_index)
        };
        if crate::inv::distancia(npos, self.users[ui as usize].pos) > 3 {
            self.write_console_msg(1, ui, "Estás demasiado lejos del vendedor.", font::INFO);
            return Ok(());
        }
        match tipo {
            npc_type::BANQUERO => {
                let msg = format!(
                    "Tenés {} monedas de oro en tu cuenta.",
                    self.users[ui as usize].stats.banco
                );
                self.write(ui, &chat_over_head(&msg, ci, VB_WHITE));
            }
            // `Not .flags.Privilegios And PlayerType.User`: el `Not` es bit a bit y se
            // aplica primero, así que sólo entra quien no tiene el bit de User.
            npc_type::TIMBERO
                if (!self.users[ui as usize].flags.privilegios & player_type::USER) != 0 =>
            {
                {
                    let a = self.apuestas;
                    // `earnings As Integer`: con los valores reales de apuestas.dat desborda
                    // (error 6), como en el original (R-067).
                    let earnings = vb6compat::num::long_to_int(
                        a.ganancias
                            .checked_sub(a.perdidas)
                            .ok_or(VbError::Overflow)?,
                    )?;
                    let mut percentage: i16 = 0;
                    let cien = earnings.checked_mul(100).ok_or(VbError::Overflow)? as f64;
                    if earnings >= 0 && a.ganancias != 0 {
                        percentage = cint((cien / a.ganancias as f64).floor())?;
                    }
                    if earnings < 0 && a.perdidas != 0 {
                        percentage = cint((cien / a.perdidas as f64).floor())?;
                    }
                    let msg = format!(
                        "Entradas: {} Salida: {} Ganancia Neta: {} ({}%) Jugadas: {}",
                        a.ganancias, a.perdidas, earnings, percentage, a.jugadas
                    );
                    self.write_console_msg(1, ui, &msg, font::INFO);
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// `HayOBJarea` (TCP.bas:786).
    fn hay_obj_area(&self, pos: ao_data::maps::WorldPos, oi: i16) -> VbResult<bool> {
        for y in (pos.y - MIN_Y_BORDER + 1)..=(pos.y + MIN_Y_BORDER - 1) {
            for x in (pos.x - MIN_X_BORDER + 1)..=(pos.x + MIN_X_BORDER - 1) {
                if self.tile(pos.map, x, y)?.obj_info.obj_index == oi {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `HandleRest` (Protocol.bas:4850).
    fn handle_rest(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estás muerto!! Solo podés usar items cuando estás vivo.",
                font::INFO,
            );
            return Ok(());
        }
        let pos = self.users[ui as usize].pos;
        if self.hay_obj_area(pos, crate::acciones::FOGATA)? {
            self.write(ui, &ServerPacket::RestOK);
            if !self.users[ui as usize].flags.descansar {
                self.write_console_msg(
                    1,
                    ui,
                    "Te acomodás junto a la fogata y comenzás a descansar.",
                    font::INFO,
                );
            } else {
                self.write_console_msg(1, ui, "Te levantas.", font::INFO);
            }
            let f = &mut self.users[ui as usize].flags;
            f.descansar = !f.descansar;
        } else {
            if self.users[ui as usize].flags.descansar {
                self.write(ui, &ServerPacket::RestOK);
                self.write_console_msg(1, ui, "Te levantas.", font::INFO);
                self.users[ui as usize].flags.descansar = false;
                return Ok(());
            }
            self.write_console_msg(
                1,
                ui,
                "No hay ninguna fogata junto a la cual descansar.",
                font::INFO,
            );
        }
        Ok(())
    }

    /// `HanDleHogar` (Protocol.bas:4836). El original llama
    /// `WarpUserChar(1, UserIndex, 34, 40, 87)`: mueve al **usuario 1** al **mapa
    /// UserIndex**, posición (34, 40), con FX. Se replica tal cual (R-067) salvo con
    /// `[compat] hogar_sacerdote` (D-074): elige como hogar la ciudad del sacerdote
    /// seleccionado.
    fn handle_hogar(&mut self, ui: i16) -> VbResult<()> {
        if self.opts.hogar_sacerdote {
            // D-099: muerto y sin un sacerdote cerca seleccionado, `/HOGAR` lleva al sacerdote
            // de la ciudad de hogar (`RegresarHogar`, V09/Protocol.bas:15592-15600).
            if self.opts.hogar_muerto_regresa
                && self.users[ui as usize].flags.muerto == 1
                && !self.sacerdote_seleccionado(ui)
            {
                let u = &self.users[ui as usize];
                if u.pos.map == crate::worldsave::PRISION.map || u.counters.pena > 0 {
                    self.write_console_msg(
                        1,
                        ui,
                        "No podés volver a tu hogar desde la cárcel.",
                        font::INFO,
                    );
                    return Ok(());
                }
                if u.flags.en_duelo == 1 || u.flags.en_death == 1 {
                    return Ok(());
                }
                self.llevar_al_sacerdote(ui)?;
                self.write_console_msg(
                    1,
                    ui,
                    "Has sido transportado junto al sacerdote de tu ciudad.",
                    font::INFO,
                );
                return Ok(());
            }
            return self.elegir_hogar(ui);
        }
        if self.users[ui as usize].flags.muerto != 1 {
            self.write_console_msg(
                1,
                ui,
                "¡Solo podes usar este comando estando muerto!",
                font::INFO,
            );
            return Ok(());
        }
        self.warp_user_char(1, ui, 34, 40, true)?;
        self.write_console_msg(1, ui, "Has sido transportado a la ciudad", font::INFO);
        Ok(())
    }

    fn sacerdote(&mut self, ui: i16) -> VbResult<Option<(i16, ao_data::maps::WorldPos)>> {
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return Ok(None);
        }
        let n = self.npc(tn as i32)?;
        // D-141: un NPC hostil (los demonios con `NpcType = 9` de CoverAO) no hace de sacerdote.
        if self.opts.sacerdotes_no_hostiles && n.hostile != 0 {
            return Ok(Some((0, n.pos)));
        }
        Ok(Some((n.npc_type as i16, n.pos)))
    }

    /// `HandleResucitate` (Protocol.bas:4949).
    fn handle_resucitate(&mut self, ui: i16) -> VbResult<()> {
        let Some((tipo, npos)) = self.sacerdote(ui)? else {
            return Ok(());
        };
        if (tipo != npc_type::REVIVIDOR
            && (tipo != npc_type::RESUCITADOR_NEWBIE || !self.es_newbie(ui)))
            || self.users[ui as usize].flags.muerto == 0
        {
            return Ok(());
        }
        if crate::inv::distancia(self.users[ui as usize].pos, npos) > 10 {
            self.write_console_msg(
                1,
                ui,
                "El sacerdote no puede resucitarte debido a que estás demasiado lejos.",
                font::INFO,
            );
            return Ok(());
        }
        if self.sacerdote_rechaza(ui, npos.map) {
            return Ok(());
        }
        self.revivir_usuario(ui);
        self.write_console_msg(1, ui, "¡¡Has sido resucitado!!", font::INFO);
        Ok(())
    }

    /// `HandleHeal` (Protocol.bas:4986).
    fn handle_heal(&mut self, ui: i16) -> VbResult<()> {
        let Some((tipo, npos)) = self.sacerdote(ui)? else {
            return Ok(());
        };
        if (tipo != npc_type::REVIVIDOR && tipo != npc_type::RESUCITADOR_NEWBIE)
            || self.users[ui as usize].flags.muerto != 0
        {
            return Ok(());
        }
        // D-141: el resucitador newbie cura sólo a newbies (como resucita sólo a newbies).
        if self.opts.sacerdotes_no_hostiles
            && tipo == npc_type::RESUCITADOR_NEWBIE
            && !self.es_newbie(ui)
        {
            return Ok(());
        }
        if crate::inv::distancia(self.users[ui as usize].pos, npos) > 10 {
            self.write_console_msg(
                1,
                ui,
                "El sacerdote no puede curarte debido a que estás demasiado lejos.",
                font::INFO,
            );
            return Ok(());
        }
        if self.sacerdote_rechaza(ui, npos.map) {
            return Ok(());
        }
        if self.opts.sacerdote_con_espera {
            self.sacerdote_cura(ui);
            return Ok(());
        }
        let st = &mut self.users[ui as usize].stats;
        st.min_hp = st.max_hp;
        self.write_update_hp(ui);
        self.write_console_msg(1, ui, "¡¡Has sido curado!!", font::INFO);
        Ok(())
    }

    /// D-623: cura con el efecto y el sonido de "Curar heridas graves", una vez cada [`SACERDOTE_CADA_MS`].
    pub(crate) fn sacerdote_cura(&mut self, ui: i16) {
        let ahora = self.get_tick_count();
        let u = &mut self.users[ui as usize];
        if u.stats.min_hp >= u.stats.max_hp {
            return self.info(ui, "No tenés ninguna herida.");
        }
        let falta = u.flags.sacerdote_desde.saturating_sub(ahora);
        if falta > 0 {
            return self.info(ui, &format!("El sacerdote puede volver a curarte en {} s.", falta.div_ceil(1000)));
        }
        u.flags.sacerdote_desde = ahora.saturating_add(SACERDOTE_CADA_MS);
        u.stats.min_hp = u.stats.max_hp;
        self.write_update_hp(ui);
        if let Some(sp) = self.data.spells.get(HECHIZO_DEL_SACERDOTE).ok().cloned() {
            self.fx_y_particula_pc(0, ui, &sp);
        }
        self.info(ui, "¡¡Has sido curado!!");
    }

    /// `SendHelp` (GameLogic.bas:613): lee `Dat\Help.dat` en cada llamada.
    pub fn send_help(&mut self, ui: i16) {
        let p = self.paths.data("Dat/Help.dat");
        let n = cint(val(&get_var(&p, "INIT", "NumLines"))).unwrap_or(0);
        for i in 1..=n {
            let l = get_var(&p, "Help", &format!("Line{i}"));
            self.write_console_msg(1, ui, &l, font::INFO);
        }
    }

    /// `SendUserStatsTxt` (Modulo_UsUaRiOs.bas:774).
    pub fn send_user_stats_txt(&mut self, send_index: i16, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let st = &u.stats;
        let inv = &u.invent;
        let mut lines = vec![
            format!("Estadisticas de: {}", u.name),
            format!(
                "Nivel: {}  EXP: {}/{}",
                st.elv,
                vb6compat::strings::cstr_f64(st.exp),
                st.elu
            ),
            format!(
                "Salud: {}/{}  Mana: {}/{}  Vitalidad: {}/{}",
                st.min_hp, st.max_hp, st.min_man, st.max_man, st.min_sta, st.max_sta
            ),
        ];
        if inv.weapon_eqp_obj_index > 0 {
            let o = self.obj(inv.weapon_eqp_obj_index)?;
            lines.push(format!(
                "Menor Golpe/Mayor Golpe: {}/{} ({}/{})",
                st.min_hit, st.max_hit, o.min_hit, o.max_hit
            ));
        } else {
            lines.push(format!(
                "Menor Golpe/Mayor Golpe: {}/{}",
                st.min_hit, st.max_hit
            ));
        }
        if inv.armour_eqp_obj_index > 0 {
            let a = self.obj(inv.armour_eqp_obj_index)?;
            if inv.escudo_eqp_obj_index > 0 {
                let e = self.obj(inv.escudo_eqp_obj_index)?;
                let min = a.min_def.checked_add(e.min_def).ok_or(VbError::Overflow)?;
                let max = a.max_def.checked_add(e.max_def).ok_or(VbError::Overflow)?;
                lines.push(format!("(CUERPO) Min Def/Max Def: {min}/{max}"));
            } else {
                lines.push(format!(
                    "(CUERPO) Min Def/Max Def: {}/{}",
                    a.min_def, a.max_def
                ));
            }
        } else {
            lines.push("(CUERPO) Min Def/Max Def: 0".into());
        }
        if inv.casco_eqp_obj_index > 0 {
            let c = self.obj(inv.casco_eqp_obj_index)?;
            lines.push(format!(
                "(CABEZA) Min Def/Max Def: {}/{}",
                c.min_def, c.max_def
            ));
        } else {
            lines.push("(CABEZA) Min Def/Max Def: 0".into());
        }
        let gi = u.guild_index;
        if gi > 0 {
            lines.push(format!("Clan: {}", self.guild_name(gi)));
            if ucase(&self.guild_leader(gi)) == ucase(&u.name) {
                lines.push("Status: Lider".into());
            }
        }
        lines.push(format!(
            "Oro: {}  Posicion: {},{} en mapa {}",
            st.gld, u.pos.x, u.pos.y, u.pos.map
        ));
        let a = |i: u8| st.user_atributos[(i - 1) as usize];
        lines.push(format!(
            "Dados: {}, {}, {}, {}, {}",
            a(attr::FUERZA),
            a(attr::AGILIDAD),
            a(attr::INTELIGENCIA),
            a(attr::CARISMA),
            a(attr::CONSTITUCION)
        ));
        for l in lines {
            self.write_console_msg(1, send_index, &l, font::INFO);
        }
        Ok(())
    }

    /// `HandleUpTime` (Protocol.bas:5347).
    fn handle_up_time(&mut self, ui: i16) {
        let mut time = (self.tactual() - self.t_inicio_server) / 1000;
        let mut s = format!("{} segundos.", time % 60);
        time /= 60;
        s = format!("{} minutos, {}", time % 60, s);
        time /= 60;
        s = format!("{} horas, {}", time % 24, s);
        time /= 24;
        s = if time == 1 {
            format!("{time} día, {s}")
        } else {
            format!("{time} días, {s}")
        };
        self.write_console_msg(1, ui, &format!("Server Online: {s}"), font::INFO);
    }

    /// `ConsultasPopulares.SendInfoEncuesta` (ConsultasPopulares.cls:135). Sin encuesta
    /// cargada, `UBound(pOpciones)` da error 9.
    pub fn send_info_encuesta(&mut self, ui: i16) -> VbResult<()> {
        let (num, texto) = (self.consulta.numero, self.consulta.texto.clone());
        self.write_console_msg(
            1,
            ui,
            &format!("CONSULTA POPULAR NUMERO {num}"),
            font::GUILD,
        );
        self.write_console_msg(1, ui, &texto, font::GUILD);
        self.write_console_msg(1, ui, " Opciones de voto: ", font::GUILDMSG);
        let n = self
            .consulta
            .opciones
            .as_ref()
            .ok_or(VbError::SubscriptOutOfRange)?
            .len();
        let p = self.paths.state_read("Dat/consultas.dat");
        for i in 1..=n {
            let o = get_var(&p, &format!("ENCUESTA{num}"), &format!("OPCION{i}"));
            self.write_console_msg(1, ui, &format!("(Opcion {i}): {o}"), font::GUILDMSG);
        }
        self.write_console_msg(
            1,
            ui,
            " Para votar una opcion, escribe /encuesta NUMERODEOPCION, por ejemplo para votar la opcion 1, escribe /encuesta 1. Tu voto no podra ser cambiado.",
            font::VENENO,
        );
        Ok(())
    }

    /// `ConsultasPopulares.doVotar` (ConsultasPopulares.cls:93). Un error (p.ej. no existe
    /// `logs\votaron.dat`) se loguea y devuelve "" (R-067).
    pub fn do_votar(&mut self, ui: i16, opcion: i16) -> String {
        match self.do_votar_inner(ui, opcion) {
            Ok(s) => s,
            Err(e) => {
                self.log_error(&format!("Error en ConsultasPopularse.doVotar: {e}"));
                String::new()
            }
        }
    }

    fn do_votar_inner(&mut self, ui: i16, opcion: i16) -> VbResult<String> {
        let c = self.consulta.clone();
        if c.numero == 0 {
            return Ok("No hay consultas populares abiertas".into());
        }
        let (name, elv, email) = {
            let u = &self.users[ui as usize];
            (
                u.name.clone(),
                u.stats.elv,
                u.email.clone().unwrap_or_default(),
            )
        };
        let charfile = self.paths.charfile(&name);
        if (elv as i16) < c.nivel_requerido {
            return Ok(format!(
                "Para votar en esta consulta debes ser nivel {} o superior",
                c.nivel_requerido
            ));
        }
        let ub = c
            .opciones
            .as_ref()
            .ok_or(VbError::SubscriptOutOfRange)?
            .len() as i16;
        if !(opcion > 0 && opcion <= ub) {
            return Ok("Esa no es una opcion para votar".into());
        }
        let ya_voto = val(&get_var(&charfile, "CONSULTAS", "Voto")) >= c.numero as f64;
        if ya_voto {
            return Ok(format!(
                "Este personaje ya voto en la consulta: {}",
                c.texto
            ));
        }
        let mails = self.paths.state_read("logs/votaron.dat");
        let contenido = std::fs::read(&mails).map_err(|_| VbError::FileNotFound)?;
        let contenido = vb6compat::encoding::decode_cp1252(&contenido);
        let mail_ya_voto = contenido.lines().any(|l| l == email);
        let marcar_pj = || ini_write(&charfile, "CONSULTAS", "Voto", &str_int(c.numero as i64));
        if !mail_ya_voto {
            let cfg = self.paths.state_read("Dat/consultas.dat");
            let sec = format!("RESULTADOS{}", c.numero);
            let key = format!("V{opcion}");
            let suf = vb6compat::num::long_to_int(vb6compat::num::clng(val(&get_var(
                &cfg, &sec, &key,
            )))?)?;
            let suf = suf.checked_add(1).ok_or(VbError::Overflow)?;
            ini_write(
                &self.paths.save("Dat/consultas.dat"),
                &sec,
                &key,
                &str_int(suf as i64),
            );
            marcar_pj();
            self.append_log("votaron.dat", &[email]);
            Ok(format!("Tu voto ha sido computado. Opcion: {opcion}"))
        } else {
            marcar_pj();
            Ok(format!("Este email ya voto en la consulta: {}", c.texto))
        }
    }

    /// `HandleCouncilMessage` (Protocol.bas:5633). `Statistics.ParseChat` no se porta.
    fn handle_council_message(&mut self, ui: i16, chat: &str) {
        if chat.is_empty() {
            return;
        }
        let (pr, name) = {
            let u = &self.users[ui as usize];
            (u.flags.privilegios, u.name.clone())
        };
        let msg = format!("(Consejero) {name}> {chat}");
        if pr & player_type::ROYAL_COUNCIL != 0 {
            self.send_data(
                SendTarget::ToConsejo,
                ui,
                &console_msg(1, &msg, font::CONSEJO),
            );
        } else if pr & player_type::CHAOS_COUNCIL != 0 {
            self.send_data(
                SendTarget::ToConsejoCaos,
                ui,
                &console_msg(1, &msg, font::CONSEJOCAOS),
            );
        }
    }

    /// `HandleRoleMasterRequest` (Protocol.bas:5689).
    fn handle_role_master_request(&mut self, ui: i16, request: &str) {
        if request.is_empty() {
            return;
        }
        self.write_console_msg(1, ui, "Su solicitud ha sido enviada", font::INFO);
        let msg = format!("{} PREGUNTA ROL: {}", self.users[ui as usize].name, request);
        self.send_data(
            SendTarget::ToRolesMasters,
            0,
            &console_msg(1, &msg, font::GUILDMSG),
        );
    }

    /// `HandleGMRequest` (Protocol.bas:5739): encola el pedido de ayuda.
    fn handle_gm_request(&mut self, ui: i16) {
        let name = self.users[ui as usize].name.clone();
        let t = (self.clock)().time_str();
        if !self.ayuda.existe(&name) {
            self.write_console_msg(
                1,
                ui,
                "El mensaje ha sido entregado, ahora sólo debes esperar que se desocupe algún GM.",
                font::INFO,
            );
            self.ayuda.push(&t, &name);
        } else {
            self.ayuda.quitar(&name);
            self.ayuda.push(&t, &name);
            self.write_console_msg(
                1,
                ui,
                "Ya habías mandado un mensaje, tu mensaje ha sido movido al final de la cola de mensajes.",
                font::INFO,
            );
        }
    }

    /// `HandleBugReport` (Protocol.bas:5765): `LOGS\BUGs.log`.
    fn handle_bug_report(&mut self, ui: i16, bug: &str) {
        let now = (self.clock)();
        let name = self.users[ui as usize].name.clone();
        self.append_log(
            "BUGs.log",
            &[
                format!(
                    "Usuario:{}  Fecha:{}    Hora:{}",
                    name,
                    now.date_str(),
                    now.time_str()
                ),
                "BUG:".into(),
                bug.to_string(),
                "#".repeat(72),
            ],
        );
    }

    /// `HandleChangeDescription` (Protocol.bas:5820).
    fn handle_change_description(&mut self, ui: i16, description: &str) {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "No puedés cambiar la descripción estando muerto.",
                font::INFO,
            );
        } else if !crate::tcp::ascii_validos(description) {
            self.write_console_msg(
                1,
                ui,
                "La descripción tiene caractéres inválidos.",
                font::INFO,
            );
        } else {
            self.users[ui as usize].desc = Some(description.trim_matches(' ').to_string());
            self.write_console_msg(1, ui, "La descripción ha cambiado.", font::INFO);
        }
    }

    /// `HandlePunishments` (Protocol.bas:5928): `/PENAS nombre`.
    fn handle_punishments(&mut self, ui: i16, name: &str) -> VbResult<()> {
        if name.is_empty() {
            return Ok(());
        }
        let name: String = name.chars().filter(|c| !"\\/:|".contains(*c)).collect();
        let path = self.paths.charfile(&name);
        if path.exists() {
            let mut count = cint(val(&get_var(&path, "PENAS", "Cant")))?;
            if count == 0 {
                self.write_console_msg(1, ui, "Sin prontuario..", font::INFO);
            } else {
                while count > 0 {
                    let p = get_var(&path, "PENAS", &format!("P{count}"));
                    self.write_console_msg(1, ui, &format!("{count} - {p}"), font::INFO);
                    count -= 1;
                }
            }
        } else {
            self.write_console_msg(
                1,
                ui,
                &format!("Personaje \"{name}\" inexistente."),
                font::INFO,
            );
        }
        Ok(())
    }

    /// `HandleChangePassword` (Protocol.bas:6003): compara y guarda en mayúsculas en el
    /// `.cnt` de la cuenta.
    fn handle_change_password(&mut self, ui: i16, old_pass: &str, new_pass: &str) {
        // D-091: con la opción se guarda como se escribió (el login la compara exacta).
        let new_pass = if self.opts.contrasena_respeta_mayusculas {
            new_pass.to_string()
        } else {
            ucase(new_pass)
        };
        if new_pass.is_empty() {
            self.write_console_msg(
                1,
                ui,
                "Debe especificar una contraseña nueva, inténtelo de nuevo",
                font::INFO,
            );
            return;
        }
        // D-544: sin caracteres de control (saltos de línea).
        if new_pass.chars().any(char::is_control) {
            self.write_console_msg(1, ui, "La contraseña nueva tiene caracteres que no se pueden usar.", font::INFO);
            return;
        }
        // D-648: la pantalla de entrada no deja escribir una más larga.
        if new_pass.chars().count() > crate::cuentas_cliente::MAX_CLAVE {
            self.write_console_msg(1, ui, "La contraseña nueva puede tener hasta 30 letras.", font::INFO);
            return;
        }
        let name = ucase(&self.users[ui as usize].account);
        // D-548: los mismos intentos que al entrar.
        let ip = self.users[ui as usize].ip.clone();
        if self.espera_para_entrar(&ip, &name).is_some() {
            self.write_console_msg(1, ui, "Demasiados intentos fallidos. Esperá unos minutos y probá de nuevo.", font::INFO);
            return;
        }
        if self.hash_muy_seguido(&name) {
            self.write_console_msg(1, ui, "Esperá unos segundos y probá de nuevo.", font::INFO);
            return;
        }
        let path = self.paths.account(&name);
        let guardada = get_var(&path, &name, "Password");
        // D-547: con hash se compara tal cual; el texto del VB6, sin distinguir mayúsculas.
        let coincide = if ao_data::claves::es_hash(&guardada) {
            ao_data::claves::verificar(&guardada, old_pass)
        } else {
            ucase(&guardada) == ucase(old_pass)
        };
        if !coincide {
            self.fallo_al_entrar(&ip, &name);
            self.write_console_msg(
                1,
                ui,
                "La contraseña actual proporcionada no es correcta. La contraseña no ha sido cambiada, inténtelo de nuevo.",
                font::INFO,
            );
        } else {
            let mut f = ProfileFile::load(&path);
            let r = self.clave_para_guardar(&new_pass).map_err(std::io::Error::other).and_then(|c| {
                f.set(&name, "Password", Some(&c));
                crate::codigos::clave_cambiada(&mut f);
                crate::claves::guardar_cuenta(&path, &f)
            });
            if let Err(e) = r {
                tracing::error!("No se pudo guardar la cuenta {}: {e}", path.display());
                self.write_console_msg(1, ui, "No se pudo cambiar la contraseña. Probá más tarde.", font::INFO);
                return;
            }
            self.web_cerrar_sesiones(&name);
            self.anotar_codigo(&ip, &name, "contraseña cambiada desde el juego");
            self.avisar_clave(&ip, &name, "desde el juego");
            self.write_console_msg(1, ui, "La contraseña fue cambiada con éxito", font::INFO);
        }
    }

    /// `HandleGamble` (Protocol.bas:6068): 47% de ganar.
    fn handle_gamble(&mut self, ui: i16, amount: i16) -> VbResult<()> {
        let tn = self.users[ui as usize].flags.target_npc;
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estás muerto!!", font::INFO);
            return Ok(());
        }
        if tn == 0 {
            self.write_console_msg(
                1,
                ui,
                "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre él.",
                font::INFO,
            );
            return Ok(());
        }
        let (npos, tipo, ci) = {
            let n = self.npc(tn as i32)?;
            (n.pos, n.npc_type as i16, n.ch.char_index)
        };
        let gld = self.users[ui as usize].stats.gld;
        let say = |w: &mut World, s: &str| w.write(ui, &chat_over_head(s, ci, VB_WHITE));
        if crate::inv::distancia(npos, self.users[ui as usize].pos) > 10 {
            self.write_console_msg(1, ui, "Estás demasiado lejos.", font::INFO);
        } else if tipo
            != if self.opts.timbero_apuestas {
                NPC_APUESTAS
            } else {
                npc_type::TIMBERO
            }
        {
            say(self, "No tengo ningún interés en apostar.");
        } else if amount < 1 {
            say(self, "El mínimo de apuesta es 1 moneda.");
        } else if amount > 5000 {
            say(self, "El máximo de apuesta es 5000 monedas.");
        } else if gld < amount as i32 {
            say(self, "No tienes esa cantidad.");
        } else {
            let p = self.paths.save("Dat/apuestas.dat");
            let a = amount as i32;
            if self.rng.random_number(1, 100) <= 47 {
                let st = &mut self.users[ui as usize].stats;
                st.gld = st.gld.checked_add(a).ok_or(VbError::Overflow)?;
                say(
                    self,
                    &format!("Felicidades! Has ganado {amount} monedas de oro!"),
                );
                self.apuestas.perdidas = self
                    .apuestas
                    .perdidas
                    .checked_add(a)
                    .ok_or(VbError::Overflow)?;
                ini_write(&p, "Main", "Perdidas", &self.apuestas.perdidas.to_string());
            } else {
                let st = &mut self.users[ui as usize].stats;
                st.gld = st.gld.checked_sub(a).ok_or(VbError::Overflow)?;
                say(
                    self,
                    &format!("Lo siento, has perdido {amount} monedas de oro."),
                );
                self.apuestas.ganancias = self
                    .apuestas
                    .ganancias
                    .checked_add(a)
                    .ok_or(VbError::Overflow)?;
                ini_write(
                    &p,
                    "Main",
                    "Ganancias",
                    &self.apuestas.ganancias.to_string(),
                );
            }
            self.apuestas.jugadas = self
                .apuestas
                .jugadas
                .checked_add(1)
                .ok_or(VbError::Overflow)?;
            ini_write(&p, "Main", "Jugadas", &self.apuestas.jugadas.to_string());
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
        }
        Ok(())
    }

    /// `HandleDenounce` (Protocol.bas:6327).
    fn handle_denounce(&mut self, ui: i16, text: &str) {
        let u = &self.users[ui as usize];
        if u.flags.silenciado == 0 {
            let msg = format!("{} DENUNCIA: {}", lcase(&u.name), text);
            self.send_data(
                SendTarget::ToAdmins,
                0,
                &console_msg(1, &msg, font::GUILDMSG),
            );
            self.write_console_msg(1, ui, "Denuncia enviada, espere..", font::INFO);
        }
    }

    /// `HandleChatColor` (Protocol.bas:11343): `/CHATCOLOR r g b`.
    fn handle_chat_color(&mut self, ui: i16, r: u8, g: u8, b: u8) {
        let color = r as i32 + g as i32 * 0x100 + b as i32 * 0x10000;
        let f = &mut self.users[ui as usize].flags;
        if f.privilegios & (player_type::ADMIN | player_type::DIOS | player_type::ROLE_MASTER) != 0
        {
            f.chat_color = color;
        }
    }

    /// `HandleIgnored` (Protocol.bas:11374): `/IGNORADO`.
    fn handle_ignored(&mut self, ui: i16) {
        let f = &mut self.users[ui as usize].flags;
        if f.privilegios
            & (player_type::ADMIN
                | player_type::DIOS
                | player_type::SEMI_DIOS
                | player_type::CONSEJERO)
            != 0
        {
            f.admin_perseguible = !f.admin_perseguible;
        }
    }

    /// `HandleCheckSlot` (Protocol.bas:11395): `/SLOT nombre slot`.
    fn handle_check_slot(&mut self, ui: i16, user_name: &str, slot: u8) -> VbResult<()> {
        let (pr, name) = {
            let u = &self.users[ui as usize];
            (u.flags.privilegios, u.name.clone())
        };
        if pr & (player_type::ADMIN | player_type::SEMI_DIOS | player_type::DIOS) == 0 {
            return Ok(());
        }
        let ti = self.name_index(user_name);
        self.log_gm(
            &name,
            &format!("{name} Checkeo el slot {slot} de {user_name}"),
        );
        if ti > 0 {
            if slot > 0 && self.users[ti as usize].invent.valido(slot as i32) {
                let o = self.users[ti as usize].invent.object[(slot - 1) as usize];
                if o.obj_index > 0 {
                    let oname = self.obj(o.obj_index)?.name.clone();
                    self.write_console_msg(
                        1,
                        ui,
                        &format!(" Objeto {slot}) {oname} Cantidad:{}", o.amount),
                        font::INFO,
                    );
                } else {
                    self.write_console_msg(1, ui, "No hay Objeto en slot seleccionado", font::INFO);
                }
            } else {
                self.write_console_msg(1, ui, "Slot Inválido.", font::TALK);
            }
        } else {
            self.write_console_msg(1, ui, "Usuario offline.", font::TALK);
        }
        Ok(())
    }

    /// Mapa de la sala de duelos: `MapaDuelo` (1, Ullathorpe) o, con `arenas_duelo` (D-095),
    /// `mapa_duelo`.
    pub fn sala_duelo(&self) -> i16 {
        if self.opts.arenas_duelo {
            self.opts.mapa_duelo
        } else {
            MAPA_DUELO
        }
    }

    /// Mapa de la sala de deathmatch: `MapaDeath` (1) o `mapa_death` (D-095).
    pub fn sala_death(&self) -> i16 {
        if self.opts.arenas_duelo {
            self.opts.mapa_death
        } else {
            MAPA_DEATH
        }
    }

    /// D-095: motivo por el que el usuario no puede ir a una sala (o `None`). Reemplaza al
    /// "sólo desde el mapa 1" y al chequeo de cárcel con el mapa 66 (`Prision.map` es 47,
    /// General.bas:204): se entra desde cualquier zona segura (la misma regla que la runa,
    /// D-075), nunca preso, navegando, montado, comerciando ni estando ya en la otra sala.
    pub(crate) fn rechazo_sala(&self, ui: i16) -> VbResult<Option<&'static str>> {
        let u = &self.users[ui as usize];
        Ok(if u.pos.map == crate::worldsave::PRISION.map || u.counters.pena > 0 {
            Some("No podés ir a la sala desde la cárcel.")
        } else if u.flags.en_duelo == 1 {
            Some("Ya estás en un duelo.")
        } else if u.flags.en_death == 1 {
            Some("Ya estás en un deathmatch.")
        } else if u.flags.navegando == 1 || u.flags.montando == 1 {
            Some("No podés ir a la sala navegando ni montado.")
        } else if u.flags.comerciando {
            Some("No podés ir a la sala mientras comerciás.")
        } else if !self.en_zona_segura_runa(ui)? {
            Some("Sólo podés ir a la sala desde una zona segura.")
        } else if self.espera_combate_runa(ui) > 0 {
            // D-648: como la runa (D-425), no sirve para escaparse de una pelea.
            Some("No podés ir a la sala en medio de una pelea: esperá unos segundos.")
        } else {
            None
        })
    }

    /// `HandleDuelo` (Protocol.bas:16671): `/DUELO`.
    fn handle_duelo(&mut self, ui: i16) -> VbResult<()> {
        if self.opts.arenas_duelo {
            return self.entrar_sala(ui, true);
        }
        let u = &self.users[ui as usize];
        let msg = if u.stats.elv < 20 {
            Some("Tienes que ser mayor al nivel 20!!")
        } else if u.flags.muerto == 1 {
            Some("Estas muerto, debes estar vivo para poder luchar!!!")
        } else if self.map_info(MAPA_DUELO)?.num_users == 2 {
            Some("La sala de duelos está llena.")
        } else if u.pos.map == 66 {
            Some("No podes ir a la arena de Duelos desde la carcel.")
        } else if u.pos.map != 1 {
            Some("Solo puedes ir a la sala desde el mapa 1")
        } else if u.flags.en_duelo == 1 {
            Some("Ya estás en un duelo.")
        } else {
            None
        };
        if let Some(m) = msg {
            self.write_console_msg(1, ui, m, font::INFO);
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.aux_pos = u.pos;
            u.flags.en_duelo = 1;
        }
        self.cortar_habilidad(ui);
        let x = self.rng.random_number(50, 54) as i16;
        let y = self.rng.random_number(50, 55) as i16;
        self.warp_user_char(ui, MAPA_DUELO, x, y, true)?;
        self.write_console_msg(
            1,
            ui,
            "Bienvenido a la sala de duelos, para salir teclea /Salirduelo.",
            font::INFO,
        );
        let name = self.users[ui as usize].name.clone();
        let txt = if self.map_info(MAPA_DUELO)?.num_users == 1 {
            format!("Duelos> {name} espera contricante en la sala de duelos.")
        } else {
            format!("Duelos> {name} ha aceptado el duelo.")
        };
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, &txt, font::INFO));
        Ok(())
    }

    /// D-095: `/DUELO` (`duelo = true`, 2 lugares, nivel 20) y `/DEATH` (15 lugares, nivel
    /// 25) con sala propia. Los mensajes y los cupos son los del VB6 (Protocol.bas:16671-16746);
    /// cambia el mapa, desde dónde se puede entrar y que la posición es alrededor de (50, 50).
    fn entrar_sala(&mut self, ui: i16, duelo: bool) -> VbResult<()> {
        let sala = if duelo {
            self.sala_duelo()
        } else {
            self.sala_death()
        };
        let u = &self.users[ui as usize];
        let (nivel, cupo) = if duelo { (20, 2) } else { (25, 15) };
        let msg = if u.stats.elv < nivel {
            Some(if duelo {
                "Tienes que ser mayor al nivel 20!!"
            } else {
                "Tienes que ser mayor al nivel 25!!"
            })
        } else if u.flags.muerto == 1 {
            Some("Estas muerto, debes estar vivo para poder luchar!!!")
        } else if !self.mapa_valido(sala) {
            Some("La sala no está disponible.")
        } else if duelo && self.torneo_reserva_sala() {
            // D-195: durante un torneo la sala de duelos es del torneo.
            Some("La sala de duelos está reservada para el torneo en curso.")
        } else if self.map_info(sala)?.num_users >= cupo {
            Some(if duelo {
                "La sala de duelos está llena."
            } else {
                "La sala de Deathmatch está llena."
            })
        } else {
            self.rechazo_sala(ui)?
        };
        if let Some(m) = msg {
            self.write_console_msg(1, ui, m, font::INFO);
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.aux_pos = u.pos;
            if duelo {
                u.flags.en_duelo = 1;
            } else {
                u.flags.en_death = 1;
            }
        }
        self.cortar_habilidad(ui);
        let x = self.rng.random_number(47, 53) as i16;
        let y = self.rng.random_number(47, 53) as i16;
        self.warp_user_char(ui, sala, x, y, true)?;
        let name = self.users[ui as usize].name.clone();
        let solo = self.map_info(sala)?.num_users == 1;
        if duelo && !solo {
            // Arrancan parejos. Entrar solo no borra las esperas: si no, /DUELO y /SALIRDUELO las dejarían en cero.
            for i in 1..=self.last_user {
                if self.users[i as usize].flags.en_duelo == 1 && self.users[i as usize].pos.map == sala {
                    self.limpiar_habilidades(i);
                }
            }
        }
        if duelo {
            self.write_console_msg(
                1,
                ui,
                "Bienvenido a la sala de duelos, para salir teclea /Salirduelo.",
                font::INFO,
            );
            let txt = if solo {
                format!("Duelos> {name} espera contricante en la sala de duelos.")
            } else {
                format!("Duelos> {name} ha aceptado el duelo.")
            };
            self.send_data(SendTarget::ToAll, 0, &console_msg(1, &txt, font::INFO));
        } else {
            self.write_console_msg(
                1,
                ui,
                "Bienvenido a la sala de DeathMatchs, para salir teclea /SalirDeath.",
                font::INFO,
            );
            if solo {
                let txt = format!("DeathMatch> {name} entró a la sala de DeathMatchs.");
                self.send_data(SendTarget::ToAll, 0, &console_msg(1, &txt, font::INFO));
            }
        }
        Ok(())
    }

    /// `HandleDeath` (Protocol.bas:16712): `/DEATH`.
    fn handle_death(&mut self, ui: i16) -> VbResult<()> {
        if self.opts.arenas_duelo {
            return self.entrar_sala(ui, false);
        }
        let u = &self.users[ui as usize];
        let msg = if u.stats.elv < 25 {
            Some("Tienes que ser mayor al nivel 25!!")
        } else if u.flags.muerto == 1 {
            Some("Estas muerto, debes estar vivo para poder luchar!!!")
        } else if self.map_info(MAPA_DEATH)?.num_users == 15 {
            Some("La sala de Deathmatch está llena.")
        } else if u.pos.map == 66 {
            Some("No podes ir a la arena de DeathMatchs desde la carcel.")
        } else if u.pos.map != 1 {
            Some("Solo puedes ir a la sala desde el mapa 1")
        } else if u.flags.en_death == 1 {
            Some("Ya estás en un deathmatch.")
        } else {
            None
        };
        if let Some(m) = msg {
            self.write_console_msg(1, ui, m, font::INFO);
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.aux_pos = u.pos;
            u.flags.en_death = 1;
        }
        self.cortar_habilidad(ui);
        let x = self.rng.random_number(49, 55) as i16;
        let y = self.rng.random_number(49, 55) as i16;
        self.warp_user_char(ui, MAPA_DEATH, x, y, false)?;
        self.write_console_msg(
            1,
            ui,
            "Bienvenido a la sala de DeathMatchs, para salir teclea /SalirDeath.",
            font::INFO,
        );
        if self.map_info(MAPA_DEATH)?.num_users == 1 {
            let name = self.users[ui as usize].name.clone();
            let txt = format!("DeathMatch> {name} entró a la sala de DeathMatchs.");
            self.send_data(SendTarget::ToAll, 0, &console_msg(1, &txt, font::INFO));
        }
        Ok(())
    }

    /// `HandleSinDeath` (Protocol.bas:16749): `/SALIRDEATH`.
    fn handle_sin_death(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.en_death == 0 {
            self.write_console_msg(1, ui, "No estas en Death.", font::INFO);
        } else {
            let p = self.users[ui as usize].aux_pos;
            self.warp_user_char(ui, p.map, p.x, p.y, true)?;
            self.write_console_msg(1, ui, "Has sido transportado a la ciudad", font::INFO);
            self.users[ui as usize].flags.en_death = 0;
        }
        Ok(())
    }

    /// `HandleSinDuelo` (Protocol.bas:16763): `/SALIRDUELO`.
    fn handle_sin_duelo(&mut self, ui: i16) -> VbResult<()> {
        if self.users[ui as usize].flags.en_duelo == 0 {
            self.write_console_msg(1, ui, "No estas en Duelo.", font::INFO);
        } else if self.map_info(self.sala_duelo())?.num_users == 2 {
            self.write_console_msg(
                1,
                ui,
                "Debes esperar a que el reto termine para ir a la ciudad.",
                font::INFO,
            );
        } else {
            let p = self.users[ui as usize].aux_pos;
            self.warp_user_char(ui, p.map, p.x, p.y, true)?;
            self.write_console_msg(1, ui, "Has sido transportado a la ciudad", font::INFO);
            self.users[ui as usize].flags.en_duelo = 0;
        }
        Ok(())
    }

    /// `HandleSearchObj` (Protocol.bas:9216): `/BUSCAR objeto`.
    fn handle_search_obj(&mut self, ui: i16, user_obj: &str) -> VbResult<()> {
        let pr = self.users[ui as usize].flags.privilegios;
        if pr & (player_type::ADMIN | player_type::DIOS | player_type::SEMI_DIOS) == 0 {
            return Ok(());
        }
        let buscado = tilde(user_obj);
        let mut n: i16 = 0;
        for i in 1..=self.data.objs.num() {
            let o = self.obj(i)?;
            // `InStr(1, a, "")` devuelve 1: con texto vacío coincide todo.
            if tilde(&o.name).contains(&buscado) {
                if !(o.caos > 0) || !(o.milicia > 0) || !(o.real > 0) {
                    let t = format!("{} {}.", i, o.name);
                    self.write_console_msg(1, ui, &t, font::CENTINELA);
                }
                n = n.checked_add(1).ok_or(VbError::Overflow)?;
            }
        }
        if n == 0 {
            self.write_console_msg(
                1,
                ui,
                &format!("No hubo resultados de la busqueda: {user_obj}"),
                font::INFO,
            );
        } else {
            self.write_console_msg(
                1,
                ui,
                &format!("Hubo {n} resultados de la busqueda: {user_obj}"),
                font::INFO,
            );
        }
        Ok(())
    }

    /// `HandleBeta` (Protocol.bas:16908): comando de prueba que cualquier usuario puede
    /// usar (1 = nivel 50 y skills en 100, 2 = reset a nivel 1).
    fn handle_beta(&mut self, ui: i16, arg: u8) -> VbResult<()> {
        match arg {
            1 => {
                // `For i = ELV To 50`: los límites se evalúan una vez.
                let desde = self.users[ui as usize].stats.elv;
                for _ in desde..=50u8 {
                    // D-450: con `nivel_maximo_60` el 50 ya no es el tope; Beta sigue dando 50.
                    if self.opts.nivel_maximo_60 && self.users[ui as usize].stats.elv >= 50 {
                        break;
                    }
                    let st = &mut self.users[ui as usize].stats;
                    st.exp = st.elu as f64;
                    self.check_user_level(ui);
                }
                let st = &mut self.users[ui as usize].stats;
                st.user_skills = [100; NUMSKILLS as usize];
                if st.elv == 0 {
                    return Err(VbError::DivisionByZero);
                }
                let prom = st.max_hp as f64 / st.elv as f64;
                self.write_console_msg(
                    1,
                    ui,
                    &format!("tu promedio es:{}", vb6compat::strings::cstr_f64(prom)),
                    font::CONSEJO,
                );
            }
            2 => {
                let clase = self.users[ui as usize].clase as u8;
                if clase == class::CAZADOR {
                    let st = &mut self.users[ui as usize].stats;
                    st.max_hp = 30000;
                    st.min_hp = 30000;
                }
                if clase == class::GUERRERO || clase == class::CAZADOR {
                    let hp = self.rng.random_number(16, 21) as i16;
                    let st = &mut self.users[ui as usize].stats;
                    st.max_hp = hp;
                    st.min_hp = hp;
                }
                if clase == class::MAGO {
                    let man = self.rng.random_number(2, 12) as i16;
                    let hp = self.rng.random_number(16, 20) as i16;
                    let st = &mut self.users[ui as usize].stats;
                    st.max_man = 100 + man;
                    st.min_man = 100;
                    st.max_hp = hp;
                    st.min_hp = hp;
                } else if clase == class::CLERIGO
                    || clase == class::DRUIDA
                    || clase == class::BARDO
                    || clase == class::ASESINO
                {
                    let hp = self.rng.random_number(16, 20) as i16;
                    let st = &mut self.users[ui as usize].stats;
                    st.max_man = 50;
                    st.min_man = 50;
                    st.max_hp = hp;
                    st.min_hp = hp;
                } else if clase == class::PALADIN {
                    let hp = self.rng.random_number(16, 21) as i16;
                    let st = &mut self.users[ui as usize].stats;
                    st.max_man = 0;
                    st.min_man = 0;
                    st.max_hp = hp;
                    st.min_hp = hp;
                }
                let elu = self.elu_nivel(1);
                let st = &mut self.users[ui as usize].stats;
                st.elv = 1;
                st.elu = elu;
                st.max_sta = 40;
                st.min_sta = 40;
                st.max_hit = 2;
                st.min_hit = 1;
                self.write_update_user_stats(ui)?;
                self.check_user_level(ui);
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tilde_como_vb() {
        // GameLogic.bas:1286
        assert_eq!(tilde("poción de maná"), "POCION DE MANA");
    }
}
