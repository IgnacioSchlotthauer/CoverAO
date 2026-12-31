//! Comandos de GM con ID de cliente 176 a 238 (fase 5.14b): `Handle*` de Protocol.bas
//! entre `HandleItemsInTheFloor` (Protocol.bas:10234) y `HandleResetAutoUpdate`
//! (Protocol.bas:11464), más `HandleCloseGuild` (Protocol.bas:16975) y las rutinas de
//! Admin.bas / General.bas / TCP.bas / FileIO.bas que llaman.
//!
//! Convenciones (MIGRATION_LOG D-050..D-059, R-090..R-109):
//! * Lo que el VB6 escribe en `App.Path` (charfiles, `Dat\BanIps.dat`, `Dat\Motd.ini`,
//!   `Maps\mapaN.dat`, `logs\`) va a la carpeta de guardado (`paths.save`, D-011/D-029).
//! * Un error de runtime del VB6 que sube a `HandleIncomingData` (`On Error Resume Next` +
//!   `LogError` + `CloseSocket`) se devuelve como `Err`: el dispatcher hace lo mismo.
//! * `/APAGAR` (y `/REINICIAR` si existiera `launcher.exe`) hacen `Unload frmMain`:
//!   se cierran todas las conexiones (guardando los personajes) y se pide al loop de red
//!   que termine con [`GmBState::apagar_pedido`] (D-052).

use crate::armaduras_faccion::Ejercito;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_data::consts::{obj_type as ot, player_type as pt};
use ao_data::maps::ObjSlot;
use ao_protocol::{ClientPacket, ServerPacket};
use std::collections::BTreeMap;
use std::path::PathBuf;
use vb6compat::ini::{get_var, write_var};
use vb6compat::num::cbyte;
use vb6compat::strings::{cint_str, lcase, str_to_num, ucase, val};
use vb6compat::{VbError, VbResult};

/// Estado global que usan estos comandos y que no existía antes en [`World`].
#[derive(Debug, Clone, Default)]
pub struct GmBState {
    /// `Unload frmMain` pedido por `/APAGAR` o `/REINICIAR`: el loop de red debe terminar.
    pub apagar_pedido: bool,
    /// `DeNoche` (Admin.bas:87).
    pub de_noche: bool,
    /// Intervalos de `server.toml` que pisan a `Server.ini` (se reaplican en `/RELOADSINI`).
    pub ini_overrides: BTreeMap<String, i64>,
}

/// `Admin Or Dios` sin `RoleMaster`: `(Not Privilegios And RoleMaster) <> 0 And
/// (Privilegios And (Admin Or Dios)) <> 0`.
fn admin_o_dios(p: i32) -> bool {
    p & pt::ROLE_MASTER == 0 && p & (pt::ADMIN | pt::DIOS) != 0
}

/// `If .flags.Privilegios And (User Or Consejero Or SemiDios) Then Exit Sub`.
const NO_SEMI: i32 = pt::USER | pt::CONSEJERO | pt::SEMI_DIOS;
/// Lo mismo, incluyendo `RoleMaster`.
const NO_SEMI_RM: i32 = NO_SEMI | pt::ROLE_MASTER;

fn cstr_bool(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

impl World {
    fn gmb_priv(&self, ui: i16) -> i32 {
        self.users[ui as usize].flags.privilegios
    }

    fn gmb_name(&self, ui: i16) -> String {
        self.users[ui as usize].name.clone()
    }

    fn gmb_info(&mut self, ui: i16, msg: &str) {
        self.write_console_msg(1, ui, msg, font::INFO);
    }

    fn gmb_to_all(&mut self, msg: &str, f: u8) {
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, msg, f));
    }

    /// `LogGM` (General.bas:680): `logs\<Nombre>.log`, `Date & " " & time & " " & texto`.
    /// `On Error GoTo Errhandler` vacío: los errores de E/S se ignoran.
    pub fn gmb_log_gm(&self, nombre: &str, texto: &str) {
        self.append_log(
            &format!("{nombre}.log"),
            &[format!("{} {}", self.fecha_hora(), texto)],
        );
    }

    /// `CharPath & nombre & ".chr"` si el archivo existe (`FileExist`). Un nombre con
    /// separadores de ruta o `..` se trata como inexistente (D-051, más estricto).
    fn gmb_charfile(&self, name: &str) -> Option<PathBuf> {
        if name.is_empty() || name.contains(['\\', '/']) || name.contains("..") {
            return None;
        }
        let p = self.paths.charfile(name);
        p.is_file().then_some(p)
    }

    /// Ruta del charfile para escribir (aunque no exista, como `WriteVar`).
    fn gmb_charfile_w(&self, name: &str) -> Option<PathBuf> {
        if name.contains(['\\', '/']) || name.contains("..") {
            return None;
        }
        Some(self.paths.charfile(name))
    }

    fn gmb_wv(path: &std::path::Path, sec: &str, key: &str, v: Option<&str>) {
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        if let Err(e) = write_var(path, sec, key, v) {
            tracing::error!("No se pudo escribir {}: {e}", path.display());
        }
    }

    fn gmb_wv_char(&self, name: &str, sec: &str, key: &str, v: Option<&str>) {
        if let Some(p) = self.gmb_charfile_w(name) {
            Self::gmb_wv(&p, sec, key, v);
        }
    }

    /// `val(GetVar(...))` asignado a un `Byte` (`Count`/`cantPenas`): error 6 si no entra.
    fn gmb_cant_penas(&self, name: &str) -> VbResult<u8> {
        let v = self
            .gmb_charfile_w(name)
            .map(|p| get_var(&p, "PENAS", "Cant"))
            .unwrap_or_default();
        cbyte(val(&v))
    }

    /// `Unload frmMain` ⇒ `Form_Unload` (frmMain.frm:487): cierra todas las conexiones
    /// (`CloseSocket` guarda a los logueados), loguea en `Main.log` y pide el apagado.
    pub fn gmb_unload_frm_main(&mut self) {
        // D-645: el reto en curso queda empatado; si no, el primero en salir perdía la apuesta.
        self.terminar_reto(None, "");
        self.torneo_al_apagar();
        for i in 1..=self.max_users {
            if self.users[i as usize].conn_id != -1 {
                self.close_socket(i, true);
            }
        }
        let l = format!("{} server cerrado.", self.fecha_hora());
        self.append_log("Main.log", &[l]);
        self.gmb.apagar_pedido = true;
    }

    // -------------------------------------------------------------- Admin.bas

    /// `BanIpBuscar` (Admin.bas:287): posición base 1 o 0.
    pub fn gmb_ban_ip_buscar(&self, ip: &str) -> usize {
        self.data
            .ban_ips
            .iter()
            .position(|b| b == ip)
            .map(|i| i + 1)
            .unwrap_or(0)
    }

    /// `BanIpGuardar` (Admin.bas:322): una IP por línea en `Dat\BanIps.dat`.
    pub fn gmb_ban_ip_guardar(&self) {
        let path = self.paths.save("Dat\\BanIps.dat");
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut buf = Vec::new();
        for ip in &self.data.ban_ips {
            buf.extend_from_slice(&vb6compat::encoding::encode_cp1252(ip));
            buf.extend_from_slice(b"\r\n");
        }
        if let Err(e) = std::fs::write(&path, buf) {
            tracing::error!("No se pudo escribir {}: {e}", path.display());
        }
    }

    /// `BanIpCargar` (Admin.bas:340). Archivo inexistente ⇒ error 53 (la lista ya quedó
    /// vacía).
    pub fn gmb_ban_ip_cargar(&mut self) -> VbResult<()> {
        self.data.ban_ips.clear();
        self.data.ban_ips = ao_data::misc::load_ban_ips(&self.paths)?;
        Ok(())
    }

    /// `BanIpAgrega` (Admin.bas:281).
    pub fn gmb_ban_ip_agrega(&mut self, ip: &str) {
        self.data.ban_ips.push(ip.to_string());
        self.gmb_ban_ip_guardar();
    }

    /// `BanIpQuita` (Admin.bas:305).
    pub fn gmb_ban_ip_quita(&mut self, ip: &str) -> bool {
        let n = self.gmb_ban_ip_buscar(ip);
        if n > 0 {
            self.data.ban_ips.remove(n - 1);
            self.gmb_ban_ip_guardar();
            true
        } else {
            false
        }
    }

    /// `LogBan` (FileIO.bas:2059): ⚠ escribe `BanDetail.log` (no `.dat`, R-094).
    fn gmb_log_ban(&self, banned: &str, by: &str, motivo: &str) {
        let path = self.paths.save("logs\\BanDetail.log");
        Self::gmb_wv(&path, banned, "BannedBy", Some(by));
        Self::gmb_wv(&path, banned, "Reason", Some(motivo));
        self.append_log("GenteBanned.log", &[banned.to_string()]);
    }

    /// `LogBanFromName` (FileIO.bas:2074): igual que `Ban`.
    fn gmb_log_ban_from_name(&self, banned: &str, by: &str, motivo: &str) {
        self.ban(banned, by, motivo);
    }

    /// `BanCharacter` (Admin.bas:403). Se replica que, online, "No podes banear..." no
    /// corta (R-093) y que tras `CloseSocket(bannerUserIndex)` el `With` sigue sobre el
    /// slot ya reseteado (nombre vacío).
    pub fn gmb_ban_character(
        &mut self,
        banner: i16,
        user_name: &str,
        reason: &str,
    ) -> VbResult<()> {
        let user_name = if user_name.contains('+') {
            user_name.replace('+', " ")
        } else {
            user_name.to_string()
        };
        let t_user = self.name_index(&user_name);
        let rank = pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO;
        if t_user <= 0 {
            self.write_console_msg(1, banner, "El usuario no esta online.", font::TALK);
            if self.gmb_charfile(&user_name).is_some() {
                // `userPriv As Byte`.
                let user_priv = self.user_dar_privilegio_level(&user_name);
                if (user_priv & rank) > (self.gmb_priv(banner) & rank) {
                    self.gmb_info(banner, "No podes banear a al alguien de mayor jerarquia.");
                } else {
                    let path = self.gmb_charfile_w(&user_name).unwrap_or_default();
                    if get_var(&path, "FLAGS", "Ban") != "0" {
                        self.gmb_info(banner, "El personaje ya se encuentra baneado.");
                    } else {
                        let bname = self.gmb_name(banner);
                        self.gmb_log_ban_from_name(&user_name, &bname, reason);
                        self.send_data(
                            SendTarget::ToAdmins,
                            0,
                            &console_msg(
                                1,
                                &format!("Servidor> {bname} ha baneado a {user_name}."),
                                font::SERVER,
                            ),
                        );
                        self.gmb_wv_char(&user_name, "FLAGS", "Ban", Some("1"));
                        let cant = self.gmb_cant_penas(&user_name)? as i32;
                        self.gmb_wv_char(
                            &user_name,
                            "PENAS",
                            "Cant",
                            Some(&(cant + 1).to_string()),
                        );
                        let pena = format!(
                            "{}: BAN POR {} {}",
                            lcase(&bname),
                            lcase(reason),
                            self.fecha_hora()
                        );
                        self.gmb_wv_char(
                            &user_name,
                            "PENAS",
                            &format!("P{}", cant + 1),
                            Some(&pena),
                        );
                        if (user_priv & rank) == (self.gmb_priv(banner) & rank) {
                            self.users[banner as usize].flags.ban = 1;
                            self.send_data(
                                SendTarget::ToAdmins,
                                0,
                                &console_msg(
                                    1,
                                    &format!(
                                        "{bname} banned by the server por bannear un Administrador."
                                    ),
                                    font::FIGHT,
                                ),
                            );
                            self.close_socket(banner, true);
                        }
                        let n = self.gmb_name(banner);
                        self.gmb_log_gm(&n, &format!("BAN a {user_name}"));
                    }
                }
            } else {
                self.gmb_info(banner, &format!("El pj {user_name} no existe."));
            }
        } else {
            let t_priv = self.gmb_priv(t_user);
            if (t_priv & rank) > (self.gmb_priv(banner) & rank) {
                self.gmb_info(banner, "No podes banear a al alguien de mayor jerarquia.");
            }
            let tname = self.gmb_name(t_user);
            let bname = self.gmb_name(banner);
            self.gmb_log_ban(&tname, &bname, reason);
            self.send_data(
                SendTarget::ToAdmins,
                0,
                &console_msg(
                    1,
                    &format!("Servidor> {bname} ha baneado a {tname}."),
                    font::SERVER,
                ),
            );
            self.users[t_user as usize].flags.ban = 1;
            if (t_priv & rank) == (self.gmb_priv(banner) & rank) {
                self.users[banner as usize].flags.ban = 1;
                self.send_data(
                    SendTarget::ToAdmins,
                    0,
                    &console_msg(
                        1,
                        &format!("{bname} banned by the server por bannear un Administrador."),
                        font::FIGHT,
                    ),
                );
                self.close_socket(banner, true);
            }
            let n = self.gmb_name(banner);
            self.gmb_log_gm(&n, &format!("BAN a {user_name}"));
            self.gmb_wv_char(&user_name, "FLAGS", "Ban", Some("1"));
            let cant = self.gmb_cant_penas(&user_name)? as i32;
            self.gmb_wv_char(&user_name, "PENAS", "Cant", Some(&(cant + 1).to_string()));
            let pena = format!(
                "{}: BAN POR {} {}",
                lcase(&n),
                lcase(reason),
                self.fecha_hora()
            );
            self.gmb_wv_char(&user_name, "PENAS", &format!("P{}", cant + 1), Some(&pena));
            self.close_socket(t_user, true);
        }
        Ok(())
    }

    /// `GuardarUsuarios` (General.bas:1317).
    pub fn gmb_guardar_usuarios(&mut self) {
        self.haciendo_bk = true;
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.gmb_to_all("Servidor> Grabando Personajes", font::SERVER);
        let mut i: i16 = 1;
        while i <= self.last_user {
            if self.users[i as usize].flags.user_logged {
                self.guardar_ahora(i);
            }
            i += 1;
        }
        self.gmb_to_all("Servidor> Personajes Grabados", font::SERVER);
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.haciendo_bk = false;
    }

    /// `EcharPjsNoPrivilegiados` (TCP.bas:1633).
    pub fn gmb_echar_pjs_no_privilegiados(&mut self) {
        let mut i: i16 = 1;
        while i <= self.last_user {
            let u = &self.users[i as usize];
            if u.flags.user_logged
                && u.conn_id >= 0
                && u.conn_id_valida
                && u.flags.privilegios & pt::USER != 0
            {
                self.close_socket(i, true);
            }
            i += 1;
        }
    }

    /// `EnviarNoche` (TCP.bas:1628): ⚠ manda `SendNight` dos veces (R-101).
    fn gmb_enviar_noche(&mut self, ui: i16) -> VbResult<()> {
        let map = self.users[ui as usize].pos.map;
        let zona = self.map_info(map)?.zona.clone();
        let dn = self.gmb.de_noche;
        self.write(
            ui,
            &ServerPacket::SendNight {
                night: dn && (zona == "CAMPO" || zona == "CIUDAD"),
            },
        );
        self.write(ui, &ServerPacket::SendNight { night: dn });
        Ok(())
    }

    /// Ruta de `App.Path & MapPath & "mapa" & map & ".dat"` en la carpeta de guardado.
    fn gmb_map_dat(&self, map: i16) -> Option<PathBuf> {
        let mp = self
            .data
            .map_path
            .trim_start_matches(['\\', '/'])
            .to_string();
        let rel = format!("{mp}mapa{map}.dat");
        self.paths.state_write(&rel).ok()
    }

    fn gmb_map_wv(&self, map: i16, key: &str, v: &str) {
        if let Some(p) = self.gmb_map_dat(map) {
            Self::gmb_wv(&p, &format!("Mapa{map}"), key, Some(v));
        }
    }

    /// `Shell(App.Path & rel)`: no se ejecutan programas externos (D-053). Si el archivo no
    /// existe, `Shell` da error 53 como en el VB6.
    fn gmb_shell(&self, rel: &str) -> VbResult<f64> {
        if !self.paths.data(rel).is_file() {
            return Err(VbError::FileNotFound);
        }
        tracing::warn!("Shell({rel}) no soportado: se ignora");
        Ok(0.0)
    }

    /// `HandleToggleCentinelActivated` (Protocol.bas:12176), ya pasado el chequeo de
    /// privilegios.
    pub fn toggle_centinela_activado(&mut self, _ui: i16) {
        self.centinela_activado = !self.centinela_activado;
        self.centinela.revisando_user_index = 0;
        self.centinela.clave = 0;
        self.centinela.tiempo_restante = 0;
        if self.centinela_npc_index != 0 {
            self.quitar_npc(self.centinela_npc_index);
            self.centinela_npc_index = 0;
        }
        let msg = if self.centinela_activado {
            "El centinela ha sido activado."
        } else {
            "El centinela ha sido desactivado."
        };
        self.send_data(
            crate::send::SendTarget::ToAdmins,
            0,
            &crate::send::console_msg(1, msg, crate::send::font::SERVER),
        );
    }

    // -------------------------------------------------------------- dispatcher

    /// Handlers de los paquetes 176-238. Devuelve `Some(p)` si no lo atiende.
    pub fn handle_gm_b_packet(
        &mut self,
        ui: i16,
        p: ClientPacket,
    ) -> VbResult<Option<ClientPacket>> {
        match p {
            ClientPacket::ItemsInTheFloor => self.gmb_items_in_the_floor(ui)?,
            ClientPacket::MakeDumb { user_name } => self.gmb_make_dumb(ui, &user_name, false),
            ClientPacket::MakeDumbNoMore { user_name } => self.gmb_make_dumb(ui, &user_name, true),
            ClientPacket::DumpIPTables => {
                // `SecurityIp.DumpTables`: las tablas de SecurityIp no están portadas (D-054).
            }
            ClientPacket::CouncilKick { user_name } => self.gmb_council_kick(ui, &user_name)?,
            ClientPacket::SetTrigger { t_trigger } => self.gmb_set_trigger(ui, t_trigger)?,
            ClientPacket::AskTrigger => self.gmb_ask_trigger(ui)?,
            ClientPacket::BannedIPList => self.gmb_banned_ip_list(ui),
            ClientPacket::BannedIPReload => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    self.gmb_ban_ip_guardar();
                    self.gmb_ban_ip_cargar()?;
                }
            }
            ClientPacket::GuildBan { guild_name } => self.gmb_guild_ban(ui, &guild_name)?,
            ClientPacket::BanIP {
                by_ip,
                ip,
                user_name,
                reason,
            } => self.gmb_ban_ip(ui, by_ip, ip, &user_name, &reason)?,
            ClientPacket::UnbanIP {
                banned_ip,
                banned_ip2,
                banned_ip3,
                banned_ip4,
            } => {
                let ip = format!("{banned_ip}.{banned_ip2}.{banned_ip3}.{banned_ip4}");
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let msg = if self.gmb_ban_ip_quita(&ip) {
                        format!("La IP \"{ip}\" se ha quitado de la lista de bans.")
                    } else {
                        format!("La IP \"{ip}\" NO se encuentra en la lista de bans.")
                    };
                    self.gmb_info(ui, &msg);
                }
            }
            ClientPacket::CreateItem { obj } => self.gmb_create_item(ui, obj),
            ClientPacket::DestroyItems => self.gmb_destroy_items(ui)?,
            ClientPacket::ChaosLegionKick { user_name } => {
                self.gmb_faccion_kick(ui, &user_name, true)?
            }
            ClientPacket::RoyalArmyKick { user_name } => {
                self.gmb_faccion_kick(ui, &user_name, false)?
            }
            ClientPacket::ForceMIDIAll { midi_id } => {
                if self.gmb_priv(ui) & NO_SEMI == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_to_all(&format!("{n} broadcast musica: {midi_id}"), font::SERVER);
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &ServerPacket::PlayMidi {
                            midi: midi_id,
                            loops: -1,
                        },
                    );
                }
            }
            ClientPacket::ForceWAVEAll { wave_id } => {
                if self.gmb_priv(ui) & NO_SEMI == 0 {
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &ServerPacket::PlayWave {
                            wave: wave_id,
                            x: 0,
                            y: 0,
                        },
                    );
                }
            }
            ClientPacket::RemovePunishment {
                user_name,
                punishment,
                new_text,
            } => self.gmb_remove_punishment(ui, &user_name, punishment, &new_text),
            ClientPacket::TileBlockedToggle => self.gmb_tile_blocked_toggle(ui)?,
            ClientPacket::KillNPCNoRespawn => self.gmb_kill_npc_no_respawn(ui),
            ClientPacket::KillAllNearbyNPCs => self.gmb_kill_all_nearby_npcs(ui)?,
            ClientPacket::LastIP { user_name } => self.gmb_last_ip(ui, &user_name),
            ClientPacket::ChangeMOTD => self.gmb_change_motd(ui)?,
            ClientPacket::SetMOTD { new_motd } => self.gmb_set_motd(ui, &new_motd)?,
            ClientPacket::SystemMessage { message } => {
                if admin_o_dios(self.gmb_priv(ui)) {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("Mensaje de sistema:{message}"));
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &ServerPacket::ShowMessageBox { message },
                    );
                }
            }
            ClientPacket::CreateNPC { npc_index } => self.gmb_create_npc(ui, npc_index, false)?,
            ClientPacket::CreateNPCWithRespawn { npc_index } => {
                self.gmb_create_npc(ui, npc_index, true)?
            }
            ClientPacket::NavigateToggle => {
                if self.gmb_priv(ui) & (pt::USER | pt::CONSEJERO) == 0 {
                    let f = &mut self.users[ui as usize].flags;
                    f.navegando = if f.navegando == 1 { 0 } else { 1 };
                    self.write(ui, &ServerPacket::NavigateToggle);
                }
            }
            ClientPacket::ServerOpenToUsersToggle => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    if self.data.server_ini.server_solo_gms > 0 {
                        self.gmb_info(ui, "Servidor habilitado para todos.");
                        self.data.server_ini.server_solo_gms = 0;
                    } else {
                        self.gmb_info(ui, "Servidor restringido a administradores.");
                        self.data.server_ini.server_solo_gms = 1;
                    }
                }
            }
            ClientPacket::TurnOffServer => self.gmb_turn_off_server(ui),
            ClientPacket::CloseGuild => self.gmb_close_guild(ui)?,
            ClientPacket::TurnCriminal { user_name } => {
                if admin_o_dios(self.gmb_priv(ui)) {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("/CONDEN {user_name}"));
                    let t = self.name_index(&user_name);
                    if t > 0 {
                        self.volver_criminal(t)?;
                    }
                }
            }
            ClientPacket::ResetFactions { user_name } => {
                if admin_o_dios(self.gmb_priv(ui)) {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("/RAJAR {user_name}"));
                    let t = self.name_index(&user_name);
                    if t > 0 {
                        self.reset_facciones(t);
                    }
                }
            }
            ClientPacket::RemoveCharFromGuild { user_name } => {
                self.gmb_remove_char_from_guild(ui, &user_name)?
            }
            ClientPacket::RequestCharMail { user_name } => {
                if admin_o_dios(self.gmb_priv(ui)) {
                    if let Some(p) = self.gmb_charfile(&user_name) {
                        let mail = get_var(&p, "CONTACTO", "email");
                        self.gmb_info(ui, &format!("Last email de {user_name}:{mail}"));
                    }
                }
            }
            ClientPacket::AlterPassword {
                user_name,
                copy_from,
            } => self.gmb_alter_password(ui, &user_name, &copy_from),
            ClientPacket::AlterMail {
                user_name,
                new_mail,
            } => self.gmb_alter_mail(ui, &user_name, &new_mail),
            ClientPacket::AlterName {
                user_name,
                new_name,
            } => self.gmb_alter_name(ui, &user_name, &new_name)?,
            ClientPacket::ToggleCentinelActivated => {
                if self.gmb_priv(ui) & NO_SEMI == 0 {
                    self.toggle_centinela_activado(ui);
                }
            }
            ClientPacket::DoBackUp => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha hecho un backup"));
                    self.do_backup();
                }
            }
            ClientPacket::ShowGuildMessages { guild } => {
                if admin_o_dios(self.gmb_priv(ui)) {
                    self.gm_escucha_clan(ui, &guild)?;
                }
            }
            ClientPacket::SaveMap => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    let map = self.users[ui as usize].pos.map;
                    self.gmb_log_gm(&n, &format!("{n} ha guardado el mapa {map}"));
                    self.grabar_mapa(map, &format!("WorldBackUp\\Mapa{map}"));
                    self.gmb_info(ui, "Mapa Guardado");
                }
            }
            ClientPacket::ChangeMapInfoPK { is_map_pk } => {
                self.gmb_change_map_info_pk(ui, is_map_pk)?
            }
            ClientPacket::ChangeMapInfoBackup { do_the_back_up } => {
                self.gmb_change_map_info_backup(ui, do_the_back_up)?
            }
            ClientPacket::ChangeMapInfoRestricted { t_str } => {
                self.gmb_change_map_info_restricted(ui, &t_str)?
            }
            ClientPacket::ChangeMapInfoNoMagic { nomagic } => {
                self.gmb_change_map_info_flag(ui, nomagic, 0)?
            }
            ClientPacket::ChangeMapInfoNoInvi { noinvi } => {
                self.gmb_change_map_info_flag(ui, noinvi, 1)?
            }
            ClientPacket::ChangeMapInfoNoResu { noresu } => {
                self.gmb_change_map_info_flag(ui, noresu, 2)?
            }
            ClientPacket::ChangeMapInfoLand { t_str } => {
                self.gmb_change_map_info_land_zone(ui, &t_str, false)?
            }
            ClientPacket::ChangeMapInfoZone { t_str } => {
                self.gmb_change_map_info_land_zone(ui, &t_str, true)?
            }
            ClientPacket::SaveChars => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha guardado todos los chars"));
                    self.actualiza_experiencias()?;
                    self.gmb_guardar_usuarios();
                }
            }
            ClientPacket::CleanSOS => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha borrado los SOS"));
                    self.ayuda.reset();
                }
            }
            ClientPacket::ShowServerForm => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(
                        &n,
                        &format!("{n} ha solicitado mostrar el formulario del servidor."),
                    );
                    // `frmMain.mnuMostrar_Click`: no hay formulario (D-054).
                }
            }
            ClientPacket::Night => self.gmb_night(ui)?,
            ClientPacket::KickAllChars => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha echado a todos los personajes."));
                    self.gmb_echar_pjs_no_privilegiados();
                }
            }
            ClientPacket::ReloadNPCs => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha recargado los NPCs."));
                    let r = vb6compat::ini::IniReader::load(&self.paths.data("Dat/NPCs.dat"))
                        .map_err(|_| VbError::FileNotFound)?;
                    self.data.npcs_dat = Some(r);
                    self.battle_reaplicar_datos();
                    self.gmb_info(ui, "Npcs.dat recargado.");
                }
            }
            ClientPacket::ReloadServerIni => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha recargado los INITs."));
                    self.gmb_load_sini()?;
                }
            }
            ClientPacket::ReloadSpells => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha recargado los hechizos."));
                    match ao_data::spells::load_spells(&self.paths) {
                        Ok(s) => self.data.spells = s,
                        Err(e) => tracing::error!("CargarHechizos: {e}"),
                    }
                }
            }
            ClientPacket::ReloadObjects => {
                if self.gmb_priv(ui) & NO_SEMI_RM == 0 {
                    let n = self.gmb_name(ui);
                    self.gmb_log_gm(&n, &format!("{n} ha recargado a los objetos."));
                    match ao_data::objs::load_objs(&self.paths) {
                        Ok(o) => self.data.objs = o,
                        Err(e) => tracing::error!("LoadOBJData: {e}"),
                    }
                    self.battle_reaplicar_datos();
                }
            }
            ClientPacket::Restart => self.gmb_restart(ui)?,
            ClientPacket::ResetAutoUpdate => {
                if self.gmb_priv(ui) & NO_SEMI == 0 && ucase(&self.gmb_name(ui)) == "MARAXUS" {
                    let tid = self.gmb_shell("autoupdater\\aoau.exe")?;
                    self.gmb_info(ui, &format!("TID: {}", vb6compat::strings::cstr_f64(tid)));
                }
            }
            other => return Ok(Some(other)),
        }
        Ok(None)
    }

    // -------------------------------------------------------------- handlers

    /// `HandleItemsInTheFloor` (Protocol.bas:10234).
    fn gmb_items_in_the_floor(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return Ok(());
        }
        let map = self.users[ui as usize].pos.map;
        for x in 5..=95i16 {
            for y in 5..=95i16 {
                let t = self.tile(map, x, y)?.obj_info.obj_index;
                if t > 0 {
                    let o = self.obj(t)?;
                    if o.obj_type != ot::OT_ARBOLES {
                        let msg = format!("({x},{y}) {}", o.name);
                        self.gmb_info(ui, &msg);
                    }
                }
            }
        }
        Ok(())
    }

    /// `HandleMakeDumb` / `HandleMakeDumbNoMore` (Protocol.bas:10269/10325).
    fn gmb_make_dumb(&mut self, ui: i16, user_name: &str, no_more: bool) {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return;
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gmb_info(ui, "Offline");
        } else if no_more {
            self.write(t, &ServerPacket::DumbNoMore);
            self.flush_buffer(t);
        } else {
            self.write(t, &ServerPacket::Dumb);
        }
    }

    /// `HandleCouncilKick` (Protocol.bas:10403).
    fn gmb_council_kick(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            if self.gmb_charfile(user_name).is_some() {
                self.gmb_info(ui, "Usuario offline, Echando de los consejos");
                self.gmb_wv_char(user_name, "CONSEJO", "PERTENECE", Some("0"));
                self.gmb_wv_char(user_name, "CONSEJO", "PERTENECECAOS", Some("0"));
            } else {
                // `CharPath` del VB6 = carpeta de charfiles (acá, la de guardado).
                let cp = self.paths.save("Charfile");
                self.gmb_info(
                    ui,
                    &format!(
                        "No se encuentra el charfile {}\\{user_name}.chr",
                        cp.display()
                    ),
                );
            }
            return Ok(());
        }
        for (bit, a_el, b_todos) in [
            (
                pt::ROYAL_COUNCIL,
                "Has sido echado del consejo de Banderbill",
                "fue expulsado del consejo de Banderbill",
            ),
            (
                pt::CHAOS_COUNCIL,
                "Has sido echado del Concilio de las Sombras",
                "fue expulsado del Concilio de las Sombras",
            ),
        ] {
            if self.gmb_priv(t) & bit != 0 {
                self.write_console_msg(1, t, a_el, font::TALK);
                self.users[t as usize].flags.privilegios -= bit;
                let p = self.users[t as usize].pos;
                self.warp_user_char(t, p.map, p.x, p.y, false)?;
                self.gmb_to_all(&format!("{user_name} {b_todos}"), font::CONSEJO);
            }
        }
        Ok(())
    }

    /// `HandleSetTrigger` (Protocol.bas:10480).
    fn gmb_set_trigger(&mut self, ui: i16, t: u8) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        self.tile_mut(p.map, p.x, p.y)?.trigger = t as i32;
        let log = format!("Trigger {t} en mapa {} {},{}", p.map, p.x, p.y);
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &log);
        self.gmb_info(ui, &log);
        Ok(())
    }

    /// `HandleAskTrigger` (Protocol.bas:10517).
    fn gmb_ask_trigger(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        // `tTrigger As Byte`: un trigger fuera de 0..255 daría error 6.
        let t = vb6compat::num::long_to_byte(self.tile(p.map, p.x, p.y)?.trigger)?;
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("Miro el trigger en {},{},{}. Era {t}", p.map, p.x, p.y),
        );
        self.gmb_info(
            ui,
            &format!("Trigger {t} en mapa {} {}, {}", p.map, p.x, p.y),
        );
        Ok(())
    }

    /// `HandleBannedIPList` (Protocol.bas:10546).
    fn gmb_banned_ip_list(&mut self, ui: i16) {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return;
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "/BANIPLIST");
        let lista = self.data.ban_ips.join(", ");
        self.gmb_info(ui, &lista);
    }

    /// `HandleGuildBan` (Protocol.bas:10600).
    fn gmb_guild_ban(&mut self, ui: i16, guild_name: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let t_file = if guild_name.contains(['\\', '/']) || guild_name.contains("..") {
            None
        } else {
            Some(
                self.paths
                    .state_read(&format!("guilds\\{guild_name}-members.mem")),
            )
            .filter(|p| p.is_file())
        };
        let Some(t_file) = t_file else {
            self.gmb_info(ui, &format!("No existe el clan: {guild_name}"));
            return Ok(());
        };
        let n = self.gmb_name(ui);
        self.gmb_to_all(
            &format!("{n} banned al clan {}", ucase(guild_name)),
            font::FIGHT,
        );
        self.gmb_log_gm(&n, &format!("BANCLAN a {}", ucase(guild_name)));
        // `cantMembers As Integer = val(...)`.
        let cant = vb6compat::num::cint(val(&get_var(&t_file, "INIT", "NroMembers")))?;
        for i in 1..=cant as i32 {
            let member = get_var(&t_file, "Members", &format!("Member{i}"));
            self.ban(&member, "Administracion del servidor", "Clan Banned");
            self.gmb_to_all(
                &format!("   {member}<{guild_name}> ha sido expulsado del servidor."),
                font::FIGHT,
            );
            let ti = self.name_index(&member);
            if ti > 0 {
                self.users[ti as usize].flags.ban = 1;
                self.close_socket(ti, true);
            }
            self.gmb_wv_char(&member, "FLAGS", "Ban", Some("1"));
            let count = self.gmb_cant_penas(&member)? as i32;
            self.gmb_wv_char(&member, "PENAS", "Cant", Some(&(count + 1).to_string()));
            let gm = lcase(&self.gmb_name(ui));
            let pena = format!("{gm}: BAN AL CLAN: {guild_name} {}", self.fecha_hora());
            self.gmb_wv_char(&member, "PENAS", &format!("P{}", count + 1), Some(&pena));
        }
        Ok(())
    }

    /// `HandleBanIP` (Protocol.bas:10688).
    fn gmb_ban_ip(
        &mut self,
        ui: i16,
        by_ip: bool,
        ip: [u8; 4],
        user_name: &str,
        reason: &str,
    ) -> VbResult<()> {
        let banned_ip = if by_ip {
            format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3])
        } else {
            let t = self.name_index(user_name);
            if t <= 0 {
                self.gmb_info(ui, "El personaje no está online.");
                String::new()
            } else {
                self.users[t as usize].ip.clone()
            }
        };
        if banned_ip.is_empty() || self.gmb_priv(ui) & (pt::ADMIN | pt::DIOS) == 0 {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("/BanIP {banned_ip} por {reason}"));
        if self.gmb_ban_ip_buscar(&banned_ip) > 0 {
            self.gmb_info(
                ui,
                &format!("La IP {banned_ip} ya se encuentra en la lista de bans."),
            );
            return Ok(());
        }
        self.gmb_ban_ip_agrega(&banned_ip);
        self.send_data(
            SendTarget::ToAdmins,
            0,
            &console_msg(
                1,
                &format!("{n} baneó la IP {banned_ip} por {reason}"),
                font::FIGHT,
            ),
        );
        let mut i: i16 = 1;
        while i <= self.last_user {
            let u = &self.users[i as usize];
            if u.conn_id_valida && u.ip == banned_ip {
                let name = u.name.clone();
                self.gmb_ban_character(ui, &name, &format!("IP POR {reason}"))?;
            }
            i += 1;
        }
        Ok(())
    }

    /// `HandleCreateItem` (Protocol.bas:10815). La cantidad se lee de la cola recién
    /// después de validar, como el VB6 (R-019).
    fn gmb_create_item(&mut self, ui: i16, t_obj: i16) {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return;
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("/CI: {t_obj}"));
        if t_obj < 1 || t_obj as usize > self.data.objs.objs.len() {
            return;
        }
        if self.obj(t_obj).map(|o| o.name.is_empty()).unwrap_or(true) {
            return;
        }
        // Sin datos suficientes el VB6 da NotEnoughData: `HandleIncomingData` sólo hace
        // FlushBuffer y los bytes quedan en la cola (R-091).
        let Ok(amount) = self.users[ui as usize].incoming_data.read_integer() else {
            return;
        };
        // D-648: el VB6 decía siempre 100.
        let aviso = format!("ATENCION: FUERON CREADOS ***{amount}*** ITEMS!, TIRE Y /DEST LOS QUE NO NECESITE!!");
        self.write_console_msg(1, ui, &aviso, font::GUILD);
        let pos = self.users[ui as usize].pos;
        self.tirar_item_al_piso(
            pos,
            ObjSlot {
                obj_index: t_obj,
                amount,
            },
            true,
        );
    }

    /// `HandleDestroyItems` (Protocol.bas:10863).
    fn gmb_destroy_items(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        let oi = self.tile(p.map, p.x, p.y)?.obj_info.obj_index;
        if oi == 0 {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "/DEST");
        if self.obj(oi)?.obj_type == ot::OT_TELEPORT {
            self.gmb_info(ui, "No puede destruir teleports así. Utilice /DT.");
            return Ok(());
        }
        self.erase_obj(10000, p.map, p.x, p.y)
    }

    /// `HandleChaosLegionKick` / `HandleRoyalArmyKick` (Protocol.bas:10893/10967).
    /// D-647: el conectado también queda vetado (el VB6 sólo lo decía), y los dos vuelven a renegado o ciudadano.
    fn gmb_faccion_kick(&mut self, ui: i16, user_name: &str, caos: bool) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let user_name = user_name.replace(['\\', '/'], "");
        let t = self.name_index(&user_name);
        let n = self.gmb_name(ui);
        let (log, fuerzas, clave) = if caos {
            ("ECHO DEL CAOS A: ", "fuerzas del caos", "EjercitoCaos")
        } else {
            ("ECHO DE LA REAL A: ", "fuerzas reales", "EjercitoReal")
        };
        self.gmb_log_gm(&n, &format!("{log}{user_name}"));
        let ok = format!("{user_name} expulsado de las {fuerzas} y prohibida la reenlistada");
        if t > 0 {
            let e = if caos { Ejercito::Caos } else { Ejercito::Armada };
            if self.ejercito_de(t) != Some(e) {
                self.gmb_info(ui, &format!("{user_name} no está en las {fuerzas}."));
                return Ok(());
            }
            let nombre = self.users[t as usize].name.clone();
            self.gmb_wv_char(&nombre, "FACCIONES", "Reenlistadas", Some("200"));
            self.gmb_wv_char(&nombre, "FACCIONES", "Extra", Some(&format!("Expulsado por {n}")));
            if caos {
                self.expulsar_faccion_caos(t, true)?;
            } else {
                self.expulsar_faccion_real(t, true)?;
            }
            self.gmb_info(ui, &ok);
            self.write_console_msg(
                1,
                t,
                &format!("{n} te ha expulsado en forma definitiva de las {fuerzas}."),
                font::FIGHT,
            );
            self.flush_buffer(t);
        } else if let Some(p) = self.gmb_charfile(&user_name) {
            if val(&get_var(&p, "FACCIONES", clave)) == 1.0 {
                self.gmb_wv_char(&user_name, "FACCIONES", if caos { "Renegado" } else { "Ciudadano" }, Some("1"));
                self.gmb_wv_char(&user_name, "FACCIONES", "Rango", Some("0"));
            }
            self.gmb_wv_char(&user_name, "FACCIONES", clave, Some("0"));
            self.gmb_wv_char(&user_name, "FACCIONES", "Reenlistadas", Some("200"));
            self.gmb_wv_char(
                &user_name,
                "FACCIONES",
                "Extra",
                Some(&format!("Expulsado por {n}")),
            );
            self.gmb_info(ui, &ok);
        } else {
            self.gmb_info(ui, &format!("{user_name}.chr inexistente."));
        }
        Ok(())
    }

    /// `HandleRemovePunishment` (Protocol.bas:11101).
    fn gmb_remove_punishment(&mut self, ui: i16, user_name: &str, pena: u8, new_text: &str) {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return;
        }
        if user_name.is_empty() {
            self.gmb_info(ui, "Utilice /borrarpena Nick@NumeroDePena@NuevaPena");
            return;
        }
        let user_name = user_name.replace(['\\', '/'], "");
        let Some(p) = self.gmb_charfile(&user_name) else {
            return;
        };
        let n = self.gmb_name(ui);
        let vieja = get_var(&p, "PENAS", &format!("P{pena}"));
        self.gmb_log_gm(
            &n,
            &format!(" borro la pena: {pena}-{vieja} de {user_name} y la cambió por: {new_text}"),
        );
        let txt = format!("{}: <{new_text}> {}", lcase(&n), self.fecha_hora());
        Self::gmb_wv(&p, "PENAS", &format!("P{pena}"), Some(&txt));
        self.gmb_info(ui, "Pena Modificada.");
    }

    /// `HandleTileBlockedToggle` (Protocol.bas:11173).
    fn gmb_tile_blocked_toggle(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "/BLOQ");
        let p = self.users[ui as usize].pos;
        let t = self.tile_mut(p.map, p.x, p.y)?;
        t.blocked = if t.blocked == 0 { 1 } else { 0 };
        let b = t.blocked != 0;
        self.bloquear(true, p.map, p.x, p.y, b);
        Ok(())
    }

    /// `HandleKillNPCNoRespawn` (Protocol.bas:11202). El log se arma después de
    /// `QuitarNPC`, con el nombre que haya quedado en el slot.
    fn gmb_kill_npc_no_respawn(&mut self, ui: i16) {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return;
        }
        let tn = self.users[ui as usize].flags.target_npc;
        if tn == 0 {
            return;
        }
        self.quitar_npc(tn);
        let name = self
            .npcs
            .get(tn as usize)
            .map(|n| n.name.clone())
            .unwrap_or_default();
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("/MATA {name}"));
    }

    /// `HandleKillAllNearbyNPCs` (Protocol.bas:11226).
    fn gmb_kill_all_nearby_npcs(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        let b = self.borders;
        for y in (p.y - b.min_y + 1)..=(p.y + b.min_y - 1) {
            for x in (p.x - b.min_x + 1)..=(p.x + b.min_x - 1) {
                if x > 0 && y > 0 && x < 101 && y < 101 {
                    let ni = self.tile(p.map, x, y)?.npc_index;
                    if ni > 0 {
                        self.quitar_npc(ni);
                    }
                }
            }
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "/MASSKILL");
        Ok(())
    }

    /// `HandleLastIP` (Protocol.bas:11257). ⚠ El segundo reemplazo busca `\` y reemplaza
    /// `/`, así que `/` nunca se quita (R-097).
    fn gmb_last_ip(&mut self, ui: i16, user_name: &str) {
        let me = self.gmb_priv(ui);
        if !(me & pt::ROLE_MASTER == 0 && me & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) != 0) {
            return;
        }
        let priv_ = pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO;
        let user_name = user_name.replace('\\', "").replace('+', " ");
        let t = self.name_index(&user_name);
        let su_priv = if t > 0 {
            self.gmb_priv(t)
        } else {
            self.user_dar_privilegio_level(&user_name)
        };
        let valid = (su_priv & priv_) == 0 || me & (pt::ADMIN | pt::DIOS) != 0;
        if !valid {
            self.gmb_info(ui, &format!("{user_name} es de mayor jerarquía que vos."));
            return;
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("/LASTIP {user_name}"));
        if let Some(p) = self.gmb_charfile(&user_name) {
            let mut lista = format!("Las ultimas IPs con las que {user_name} se conectó son:");
            for i in 1..=5 {
                lista.push_str(&format!(
                    "\r\n{i} - {}",
                    get_var(&p, "INIT", &format!("LastIP{i}"))
                ));
            }
            self.gmb_info(ui, &lista);
        } else {
            self.gmb_info(ui, &format!("Charfile \"{user_name}\" inexistente."));
        }
    }

    /// `HandleChangeMOTD` (Protocol.bas:12934). `MOTD` sin dimensionar ⇒ error 9.
    fn gmb_change_motd(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & (pt::ROLE_MASTER | NO_SEMI) != 0 {
            return Ok(());
        }
        if self.data.motd.is_empty() {
            return Err(VbError::SubscriptOutOfRange);
        }
        let mut s = String::new();
        for m in &self.data.motd {
            s.push_str(&m.texto);
            s.push_str("\r\n");
        }
        if s.ends_with("\r\n") {
            s.truncate(s.len() - 2);
        }
        self.write(ui, &ServerPacket::ShowMOTDEditionForm { current_motd: s });
        Ok(())
    }

    /// `HandleSetMOTD` (Protocol.bas:12865). `Split("")` da un array vacío y
    /// `ReDim MOTD(1 To 0)` da error 9 (R-098).
    fn gmb_set_motd(&mut self, ui: i16, new_motd: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "Ha fijado un nuevo MOTD");
        let lineas: Vec<String> = if new_motd.is_empty() {
            Vec::new()
        } else {
            new_motd.split("\r\n").map(str::to_string).collect()
        };
        if lineas.is_empty() {
            return Err(VbError::SubscriptOutOfRange);
        }
        let path = self
            .paths
            .state_write("Dat\\Motd.ini")
            .unwrap_or_else(|_| self.paths.save("Dat\\Motd.ini"));
        Self::gmb_wv(&path, "INIT", "NumLines", Some(&lineas.len().to_string()));
        self.data.motd = lineas
            .iter()
            .enumerate()
            .map(|(i, l)| {
                Self::gmb_wv(&path, "Motd", &format!("Line{}", i + 1), Some(l));
                ao_data::misc::MotdLine {
                    texto: l.clone(),
                    formato: String::new(),
                }
            })
            .collect();
        self.gmb_info(ui, "Se ha cambiado el MOTD con exito");
        Ok(())
    }

    /// `HandleCreateNPC` / `HandleCreateNPCWithRespawn` (Protocol.bas:12434/12469).
    fn gmb_create_npc(&mut self, ui: i16, npc: i16, respawn: bool) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 {
            return Ok(());
        }
        let pos = self.users[ui as usize].pos;
        let ni = self.spawn_npc(npc, pos, true, respawn)?;
        if ni != 0 {
            let nn = self.npc(ni as i32)?.name.clone();
            let n = self.gmb_name(ui);
            let pre = if respawn {
                "Sumoneo con respawn "
            } else {
                "Sumoneo a "
            };
            self.gmb_log_gm(&n, &format!("{pre}{nn} en mapa {}", pos.map));
        }
        Ok(())
    }

    /// `HandleTurnOffServer` (Protocol.bas:12559).
    fn gmb_turn_off_server(&mut self, ui: i16) {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return;
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, "/APAGAR");
        self.gmb_to_all(&format!("{n} VA A APAGAR EL SERVIDOR!!!"), font::FIGHT);
        let l = format!("{} server apagado por {n}. ", self.fecha_hora());
        self.append_log("Main.log", &[l]);
        self.gmb_unload_frm_main();
    }

    /// `HandleCloseGuild` (Protocol.bas:16975). No pide privilegios (/CERRARCLAN).
    /// ⚠ `m_DesconectarMiembroDelClan(.name, ...)` convierte el nombre a Integer: error 13
    /// con cualquier nombre no numérico, así que nunca llega a `LoadGuildsDB` ni a
    /// "Clan eliminado" (R-099).
    fn gmb_close_guild(&mut self, ui: i16) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        let nombre_clan = self.guild_name(gi);
        let lider = self.guild_leader(gi);
        if gi == 0 {
            self.gmb_info(ui, "No perteneces a ningún clan");
            return Ok(());
        }
        if self.opts.clanes_con_roles && gi > 0 && gi <= self.cantidad_de_clanes() {
            return self.clan_cerrar(ui, gi); // D-647
        }
        let name = self.gmb_name(ui);
        if lider != name {
            self.gmb_info(ui, "No eres el lider del clan");
            return Ok(());
        }
        let members = self
            .paths
            .state_read(&format!("guilds\\{nombre_clan}-members.mem"));
        // `GetVar(...) > 1`: String contra número ⇒ conversión a Double (error 13 si no es
        // numérico).
        if str_to_num(&get_var(&members, "INIT", "NroMembers"))? > 1.0 {
            self.gmb_info(
                ui,
                "Debes hechar a todos los miembros del clan para cerrarlo",
            );
            return Ok(());
        }
        self.send_data(
            SendTarget::ToAll,
            ui,
            &console_msg(
                1,
                &format!("Clanes> {name} ha cerrado el clan llamado: {nombre_clan}"),
                font::SERVER,
            ),
        );
        for f in ["members.mem", "solicitudes.sol"] {
            let p = self.paths.save(&format!("guilds\\{nombre_clan}-{f}"));
            std::fs::remove_file(&p).map_err(|_| VbError::FileNotFound)?;
        }
        let info = crate::clan::guild_file(&self.paths, "guildsinfo.inf");
        let sec = format!("GUILD{gi}");
        for k in [
            "Founder",
            "GuildName",
            "Date",
            "Antifaccion",
            "Alineacion",
            "Codex1",
            "Codex2",
            "Codex3",
            "Codex4",
            "Codex5",
            "Codex6",
            "Codex7",
            "Codex8",
            "Desc",
            "GuildNews",
            "Leader",
            "URL",
            "SubLider",
        ] {
            Self::gmb_wv(&info, &sec, k, None);
        }
        for k in ["GUILDINDEX", "AspiranteA", "Miembro"] {
            self.gmb_wv_char(&lider, "GUILD", k, None);
        }
        self.m_echar_miembro_de_clan(-1, &name)?;
        let idx = cint_str(&name)?;
        let gi_now = self.users[ui as usize].guild_index;
        self.user(idx as i32)?;
        self.m_desconectar_miembro_del_clan(idx, gi_now)?;
        self.data.guilds = ao_data::world::load_guilds_db(&self.paths)?;
        self.load_guilds_db();
        self.users[ui as usize].guild_index = 0;
        let p = self.users[ui as usize].pos;
        self.warp_user_char(ui, p.map, p.x, p.y, false)?;
        self.gmb_info(ui, "Clan eliminado");
        Ok(())
    }

    /// `HandleRemoveCharFromGuild` (Protocol.bas:12702).
    fn gmb_remove_char_from_guild(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("/RAJARCLAN {user_name}"));
        let gi = self.m_echar_miembro_de_clan(ui, user_name)?;
        if gi == 0 {
            self.gmb_info(ui, "No pertenece a ningún clan o es fundador.");
        } else {
            self.gmb_info(ui, "Expulsado.");
            self.send_data(
                SendTarget::ToGuildMembers,
                gi,
                &console_msg(
                    1,
                    &format!(
                        "{user_name} ha sido expulsado del clan por los administradores del servidor."
                    ),
                    font::GUILD,
                ),
            );
        }
        Ok(())
    }

    /// `HandleAlterPassword` (Protocol.bas:12369).
    fn gmb_alter_password(&mut self, ui: i16, user_name: &str, copy_from: &str) {
        let user_name = user_name.replace('+', " ");
        let copy_from = copy_from.replace('+', " ");
        if !admin_o_dios(self.gmb_priv(ui)) {
            return;
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("Quiso alterar la contraseña de {user_name}"));
        if user_name.is_empty() || copy_from.is_empty() {
            self.gmb_info(ui, "usar /APASS <pjsinpass>@<pjconpass>");
            return;
        }
        // D-648: el VB6 escribía la del personaje, que no se usa para entrar. La de la cuenta no se toca desde acá (D-561).
        self.gmb_info(
            ui,
            "La contraseña es de la cuenta, no del personaje, y no se cambia desde acá. El jugador la recupera en la pantalla de entrada, con \"¿Olvidaste la contraseña?\".",
        );
    }

    /// `HandleAlterMail` (Protocol.bas:12307).
    fn gmb_alter_mail(&mut self, ui: i16, user_name: &str, new_mail: &str) {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return;
        }
        if user_name.is_empty() || new_mail.is_empty() {
            self.gmb_info(ui, "usar /AEMAIL <pj>-<nuevomail>");
            return;
        }
        // D-648: como la contraseña, el mail que vale es el de la cuenta.
        self.gmb_info(
            ui,
            "El mail es de la cuenta: lo cambia el jugador en Opciones, Cuenta. Si perdió el mail, /SINCODIGO cuenta saca el código y se le ofrece confirmar otro.",
        );
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("Quiso cambiar el mail de {user_name}"));
    }

    /// `HandleAlterName` (Protocol.bas:12215).
    fn gmb_alter_name(&mut self, ui: i16, user_name: &str, new_name: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        if user_name.is_empty() || new_name.is_empty() {
            self.gmb_info(ui, "Usar: /ANAME origen@destino");
            return Ok(());
        }
        if self.en_battle() {
            self.gmb_info(ui, "En el Battle cada uno se cambia el nombre con /CAMBIARNOMBRE.");
            return Ok(());
        }
        if self.nombre_con_permisos(user_name) {
            self.gmb_info(ui, "Los permisos del staff van por nombre: a ese personaje no se le puede cambiar.");
            return Ok(());
        }
        if self.name_index(user_name) > 0 {
            self.write_console_msg(
                1,
                ui,
                "El Pj esta online, debe salir para el cambio",
                font::WARNING,
            );
            return Ok(());
        }
        let Some(src) = self.gmb_charfile(user_name) else {
            self.gmb_info(ui, &format!("El pj {user_name} es inexistente "));
            return Ok(());
        };
        if self.mercado_congelado(user_name).is_some() {
            self.gmb_info(ui, &format!("El pj {user_name} está en venta en el mercado de la web."));
            return Ok(());
        }
        let gi = val(&get_var(&src, "GUILD", "GUILDINDEX"));
        if gi > 0.0 {
            self.gmb_info(
                ui,
                &format!(
                    "El pj {user_name} pertenece a un clan, debe salir del mismo con /salirclan para ser transferido."
                ),
            );
            return Ok(());
        }
        // D-648: el VB6 copiaba el personaje, baneaba el viejo y no cambiaba la cuenta: el jugador lo perdía.
        // Ahora es el mismo cambio de nombre de la tienda, sin cobrarlo.
        if let Some(m) = crate::premium::nombre_invalido(new_name) {
            self.gmb_info(ui, &m);
            return Ok(());
        }
        let Some(cuenta) = self.cuenta_de_personaje(user_name) else {
            self.gmb_info(ui, "Ese personaje no está en ninguna cuenta.");
            return Ok(());
        };
        if let Some(m) = self.nombre_no_disponible(new_name, &cuenta) {
            self.gmb_info(ui, &m);
            return Ok(());
        }
        if let Err(e) = self.renombrar_personaje(&cuenta, user_name, new_name) {
            self.gmb_info(ui, &format!("No se pudo cambiar el nombre: {e}"));
            return Ok(());
        }
        self.gmb_info(ui, &format!("Listo: {user_name} ahora se llama {new_name}."));
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("Ha cambiado de nombre al usuario {user_name}. Ahora se llama {new_name}"),
        );
        Ok(())
    }

    fn gmb_map_actual(&self, ui: i16) -> i16 {
        self.users[ui as usize].pos.map
    }

    /// `HandleChangeMapInfoPK` (Protocol.bas:11771). ⚠ Al cargar, `Pk = (val(Pk) = 0)`:
    /// el valor escrito queda invertido en el próximo arranque (R-100).
    fn gmb_change_map_info_pk(&mut self, ui: i16, pk: bool) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("{n} ha cambiado la informacion sobre si es PK el mapa."),
        );
        let m = self.gmb_map_actual(ui);
        self.map_info_mut(m)?.pk = pk;
        self.gmb_map_wv(m, "Pk", if pk { "1" } else { "0" });
        self.gmb_info(ui, &format!("Mapa {m} PK: {}", cstr_bool(pk)));
        Ok(())
    }

    /// `HandleChangeMapInfoBackup` (Protocol.bas:11728).
    fn gmb_change_map_info_backup(&mut self, ui: i16, b: bool) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI_RM != 0 {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("{n} ha cambiado la información sobre el BackUp"),
        );
        let m = self.gmb_map_actual(ui);
        let v = u8::from(b);
        self.map_info_mut(m)?.backup = v;
        self.gmb_map_wv(m, "backup", &v.to_string());
        self.gmb_info(ui, &format!("Mapa {m} Backup: {v}"));
        Ok(())
    }

    /// `HandleChangeMapInfoRestricted` (Protocol.bas:11809).
    fn gmb_change_map_info_restricted(&mut self, ui: i16, t: &str) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        if !["NEWBIE", "NO", "ARMADA", "CAOS", "FACCION"].contains(&t) {
            self.gmb_info(
                ui,
                "Opciones para restringir: 'NEWBIE', 'NO', 'ARMADA', 'CAOS', 'FACCION'",
            );
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("{n} ha cambiado la informacion sobre si es Restringido el mapa."),
        );
        let m = self.gmb_map_actual(ui);
        self.map_info_mut(m)?.restringir = t.to_string();
        self.gmb_map_wv(m, "Restringir", t);
        self.gmb_info(ui, &format!("Mapa {m} Restringido: {t}"));
        Ok(())
    }

    /// `HandleChangeMapInfoNoMagic/NoInvi/NoResu` (Protocol.bas:11865/11898/11931).
    /// ⚠ Los campos de `MapInfo` son `Byte` y se les asigna un `Boolean`: `True` (-1) da
    /// error 6 después del `LogGM` (R-096); sólo `False` llega a grabarse (como "False").
    fn gmb_change_map_info_flag(&mut self, ui: i16, v: bool, cual: u8) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        let (log, key) = match cual {
            0 => ("la Magia", "MagiaSinEfecto"),
            1 => ("Invisibilidad", "InviSinEfecto"),
            _ => ("Resucitar", "ResuSinEfecto"),
        };
        let n = self.gmb_name(ui);
        self.gmb_log_gm(
            &n,
            &format!("{n} ha cambiado la informacion sobre si esta permitido usar {log} el mapa."),
        );
        let byte = cbyte(f64::from(vb6compat::num::bool_to_vb(v)))?;
        let m = self.gmb_map_actual(ui);
        let mi = self.map_info_mut(m)?;
        match cual {
            0 => mi.magia_sin_efecto = byte,
            1 => mi.invi_sin_efecto = byte,
            _ => mi.resu_sin_efecto = byte,
        }
        self.gmb_map_wv(m, key, cstr_bool(v));
        self.gmb_info(ui, &format!("Mapa {m} {key}: {byte}"));
        Ok(())
    }

    /// `HandleChangeMapInfoLand` / `HandleChangeMapInfoZone` (Protocol.bas:11964/12021).
    fn gmb_change_map_info_land_zone(&mut self, ui: i16, t: &str, zona: bool) -> VbResult<()> {
        if !admin_o_dios(self.gmb_priv(ui)) {
            return Ok(());
        }
        if !["BOSQUE", "NIEVE", "DESIERTO", "CIUDAD", "CAMPO", "DUNGEON"].contains(&t) {
            self.gmb_info(
                ui,
                "Opciones para terreno: 'BOSQUE', 'NIEVE', 'DESIERTO', 'CIUDAD', 'CAMPO', 'DUNGEON'",
            );
            let extra = if zona {
                "Igualmente, el único útil es 'DUNGEON' ya que al ingresarlo, NO se sentirá el efecto de la lluvia en este mapa."
            } else {
                "Igualmente, el único útil es 'NIEVE' ya que al ingresarlo, la gente muere de frio en el Mapa"
            };
            self.gmb_info(ui, extra);
            return Ok(());
        }
        let n = self.gmb_name(ui);
        let (log, key, label) = if zona {
            ("de la Zona", "Zona", "Zona")
        } else {
            ("del Terreno", "Terreno", "Terreno")
        };
        self.gmb_log_gm(
            &n,
            &format!("{n} ha cambiado la informacion {log} del mapa."),
        );
        let m = self.gmb_map_actual(ui);
        let mi = self.map_info_mut(m)?;
        if zona {
            mi.zona = t.to_string();
        } else {
            mi.terreno = t.to_string();
        }
        self.gmb_map_wv(m, key, t);
        self.gmb_info(ui, &format!("Mapa {m} {label}: {t}"));
        Ok(())
    }

    /// `HandleNight` (Protocol.bas:11628). ⚠ Recorre `1 To NumUsers`, no `LastUser`
    /// (R-101).
    fn gmb_night(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 || ucase(&self.gmb_name(ui)) != "MARAXUS" {
            return Ok(());
        }
        self.gmb.de_noche = !self.gmb.de_noche;
        let mut i: i32 = 1;
        while i <= self.num_users && i <= self.max_users as i32 {
            let u = &self.users[i as usize];
            if u.flags.user_logged && u.conn_id > -1 {
                self.gmb_enviar_noche(i as i16)?;
            }
            i += 1;
        }
        Ok(())
    }

    /// `HandleRestart` (Protocol.bas:11486) ⇒ `ReiniciarServidor(True)` (General.bas:1299).
    /// ⚠ Sin `launcher.exe` en `App.Path`, `Shell` da error 53 después de guardar todo y
    /// el servidor sigue corriendo (se cierra la conexión del GM, R-102).
    fn gmb_restart(&mut self, ui: i16) -> VbResult<()> {
        if self.gmb_priv(ui) & NO_SEMI != 0 || ucase(&self.gmb_name(ui)) != "MARAXUS" {
            return Ok(());
        }
        let n = self.gmb_name(ui);
        self.gmb_log_gm(&n, &format!("{n} reinicio el mundo"));
        self.do_backup();
        self.actualiza_experiencias()?;
        self.gmb_guardar_usuarios();
        self.gmb_shell("launcher.exe")?;
        self.gmb_unload_frm_main();
        Ok(())
    }

    /// `LoadSini` (FileIO.bas:1553) para `/RELOADSINI`. `MaxUsers` no cambia (sólo se
    /// usa si era 0). Se reaplican los intervalos de `server.toml` (D-055).
    pub fn gmb_load_sini(&mut self) -> VbResult<()> {
        let ov = self.gmb.ini_overrides.clone();
        let mut s =
            ao_data::server_ini::ServerIni::load(&self.paths, &|k: &str| ov.get(k).copied())?;
        s.max_users = self.data.server_ini.max_users;
        self.record_usuarios = s.record_usuarios;
        self.data.server_ini = s;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn privilegios() {
        assert!(admin_o_dios(pt::ADMIN));
        assert!(admin_o_dios(pt::DIOS | pt::ROYAL_COUNCIL));
        assert!(!admin_o_dios(pt::ADMIN | pt::ROLE_MASTER));
        assert!(!admin_o_dios(pt::SEMI_DIOS));
        assert_eq!(cstr_bool(true), "True");
    }
}
