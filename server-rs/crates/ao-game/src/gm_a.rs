//! Comandos de GM de `Protocol.bas`, paquetes 114-175 (`HandleGMMessage` ..
//! `HandleAcceptChaosCouncilMember`), más las rutinas que usan de `Admin.bas`
//! (`BanCharacter`, `UnBan`), `GameLogic.bas` (`FindLegalPos`, `ItemNoEsDeMapa`),
//! `General.bas` (`LogGM`, `EnviarSpawnList`), `FileIO.bas` (`EsDios`, `EsAdmin`, `LogBan*`),
//! `Modulo_UsUaRiOs.bas` (`SendUser*Txt*`) y `MODULO_NPCs.bas` (`DoFollow`). La cola
//! `Ayuda` es [`crate::ayuda::Cola`].
//!
//! Las condiciones de privilegios se escriben siguiendo la precedencia del VB6 (`Not` antes
//! que `And`, comparaciones antes que `Not`/`And`/`Or`), que en varios handlers no es la que
//! sugiere la indentación (ver MIGRATION_LOG R-070..R-089).
//!
//! Los archivos que el VB6 escribe en `App.Path` (logs, charfiles) se escriben en la carpeta
//! de guardado (D-029). Un nombre de personaje con `\`, `/` o `..` nunca se usa para armar
//! una ruta (D-040).

use crate::npc::tipo_ai;
use crate::send::{font, to_u8, SendTarget};
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{
    attr, gender, obj_type as ot, player_type as pt, race, LISTA_CLASES, MAX_BANCOINVENTORY_SLOTS,
    MAX_INVENTORY_SLOTS, NUMCLASES, SKILLS_NAMES,
};
use ao_data::maps::WorldPos;
use ao_data::server_ini::{es_gm, GmList};
use ao_protocol::{ClientPacket, ServerPacket};
use std::path::PathBuf;
use vb6compat::ini::{get_var, write_var};
use vb6compat::num::{cbyte, cint, clng, long_to_byte};
use vb6compat::strings::{
    cbyte_str, cint_str, clng_str, cstr_f64, is_numeric, lcase, read_field, ucase, val,
};
use vb6compat::{VbError, VbResult};

/// `eEditOptions` (Protocol.bas:454).
pub mod edit_options {
    pub const GOLD: u8 = 1;
    pub const EXPERIENCE: u8 = 2;
    pub const BODY: u8 = 3;
    pub const HEAD: u8 = 4;
    pub const CITICENS_KILLED: u8 = 5;
    pub const CRIMINALS_KILLED: u8 = 6;
    pub const LEVEL: u8 = 7;
    pub const CLASS: u8 = 8;
    pub const SKILLS: u8 = 9;
    pub const SKILL_POINTS_LEFT: u8 = 10;
    pub const NOBLEZA: u8 = 11;
    pub const ASESINO: u8 = 12;
    pub const SEX: u8 = 13;
    pub const RAZA: u8 = 14;
    pub const PART: u8 = 15;
}

/// `MAXUSERMATADOS As Long` (Declares.bas:274).
pub const MAXUSERMATADOS: f64 = 65000.0;
/// Objeto del teleport que crea `/CT` (`ET.ObjIndex = 378`).
pub const OBJ_TELEPORT_GM: i16 = 378;
/// Objeto que `/DT` borra en el destino del teleport (`ObjIndex = 651`).
pub const OBJ_TELEPORT_DESTINO: i16 = 651;
/// `SEPARATOR` (Protocol.bas:39) = `vbNullChar`.
const SEPARATOR: char = '\0';

/// `Replace(Replace(nombre, "\", ""), "/", "")` de los handlers que lo hacen.
fn sin_barras(name: &str) -> String {
    name.replace(['\\', '/'], "")
}

/// `Left$(lista, Len(lista) - 2)`: quita el `", "` final.
fn sin_coma_final(s: &str) -> String {
    let n = s.chars().count();
    s.chars().take(n.saturating_sub(2)).collect()
}

/// `ReadField(n, Tmp, Asc("-"))` asignado a un `Long` bajo `On Error Resume Next`: si la
/// conversión falla la variable conserva su valor anterior (R-083).
fn read_field_long(prev: i32, n: i32, tmp: &str) -> i32 {
    clng_str(&read_field(n, tmp, b'-')).unwrap_or(prev)
}

impl World {
    // ------------------------------------------------------------------ auxiliares

    fn gma_priv(&self, ui: i16) -> i32 {
        self.users[ui as usize].flags.privilegios
    }

    /// `LogGM` (General.bas:680): `logs\<Nombre>.log`, `Date & " " & time & " " & texto`.
    pub fn gma_log_gm(&self, nombre: &str, texto: &str) {
        if nombre.contains(['\\', '/']) || nombre.contains("..") {
            tracing::warn!("LogGM con nombre inválido {nombre:?}: {texto}");
            return;
        }
        tracing::info!(target: "gm", "{nombre}: {texto}");
        self.append_log(
            &format!("{nombre}.log"),
            &[format!("{} {}", self.fecha_hora(), texto)],
        );
    }

    /// `CharPath & nombre & ".chr"`, o `None` si el nombre arma una ruta fuera de
    /// `Charfile/` (D-040).
    fn gma_charfile(&self, name: &str) -> Option<PathBuf> {
        if name.contains(['\\', '/', ':']) || name.contains("..") {
            None
        } else {
            Some(self.paths.charfile(name))
        }
    }

    /// `FileExist(CharPath & nombre & ".chr")`.
    fn gma_char_existe(&self, name: &str) -> bool {
        self.gma_charfile(name).is_some_and(|p| p.is_file())
    }

    /// `GetVar(CharPath & nombre & ".chr", sec, key)`.
    fn gma_char_get(&self, name: &str, sec: &str, key: &str) -> String {
        match self.gma_charfile(name) {
            Some(p) => get_var(&p, sec, key),
            None => String::new(),
        }
    }

    /// `WriteVar(CharPath & nombre & ".chr", sec, key, value)`. Como el VB6, crea el archivo
    /// si no existe.
    fn gma_char_write(&self, name: &str, sec: &str, key: &str, value: &str) {
        let Some(p) = self.gma_charfile(name) else {
            tracing::warn!("WriteVar a charfile con nombre inválido {name:?} ignorado (D-040)");
            return;
        };
        if let Some(dir) = p.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = write_var(&p, sec, key, Some(value)) {
            tracing::error!("No se pudo escribir {}: {}", p.display(), e);
        }
    }

    /// Agrega una pena `[PENAS] Cant`/`P<n>` al charfile. `Count As Byte = val(...)`: un
    /// valor > 255 da error 6 (la suma `Count + 1` es Integer y no desborda).
    fn gma_agregar_pena(&self, name: &str, texto: &str) -> VbResult<()> {
        let count = cbyte(val(&self.gma_char_get(name, "PENAS", "Cant")))? as i32;
        self.gma_char_write(name, "PENAS", "Cant", &(count + 1).to_string());
        self.gma_char_write(name, "PENAS", &format!("P{}", count + 1), texto);
        Ok(())
    }

    /// `EsDios(name)` (FileIO.bas:150).
    pub fn gma_es_dios(&self, name: &str) -> bool {
        es_gm(&self.paths.staff_ini(), GmList::Dios, name)
    }

    /// `EsAdmin(name)` (FileIO.bas:130).
    pub fn gma_es_admin(&self, name: &str) -> bool {
        es_gm(&self.paths.staff_ini(), GmList::Admin, name)
    }

    fn gma_info(&mut self, ui: i16, msg: &str) {
        self.write_console_msg(1, ui, msg, font::INFO);
    }

    /// `FindLegalPos` (GameLogic.bas:504).
    pub fn gma_find_legal_pos(
        &mut self,
        ui: i16,
        map: i16,
        x: &mut i16,
        y: &mut i16,
    ) -> VbResult<()> {
        let t = *self.tile(map, *x, *y)?;
        if t.user_index == 0 && t.npc_index == 0 {
            return Ok(());
        }
        if t.user_index == ui {
            return Ok(());
        }
        let mut found = false;
        let (mut tx, mut ty) = (0i16, 0i16);
        'rango: for rango in 1..=5i16 {
            ty = *y - rango;
            while ty <= *y + rango {
                tx = *x - rango;
                while tx <= *x + rango {
                    let c = self.tile(map, tx, ty)?;
                    if c.user_index == 0 && c.npc_index == 0 {
                        // Sale del For de tX aunque la posición esté fuera de los bordes.
                        if self.in_map_bounds(map, tx, ty) {
                            found = true;
                        }
                        break;
                    }
                    tx += 1;
                }
                if found {
                    break 'rango;
                }
                ty += 1;
            }
        }
        if found {
            *x = tx;
            *y = ty;
        } else {
            let other = t.user_index;
            if other != 0 {
                let dest = self.users[other as usize].com_usu.dest_usu;
                if dest > 0 {
                    if self.users[dest as usize].flags.user_logged {
                        self.fin_comerciar_usu(dest);
                        self.write_console_msg(
                            1,
                            dest,
                            "Comercio cancelado. El otro usuario se ha desconectado.",
                            font::TALK,
                        );
                        self.flush_buffer(dest);
                    }
                    if self.users[other as usize].flags.user_logged {
                        self.fin_comerciar_usu(other);
                        self.write_error_msg(
                            other,
                            "Alguien se ha conectado donde te encontrabas, por favor reconéctate...",
                        );
                        self.flush_buffer(other);
                    }
                }
                self.close_socket(other, true);
            }
        }
        Ok(())
    }

    /// `ItemNoEsDeMapa` (GameLogic.bas:1226).
    pub fn gma_item_no_es_de_mapa(&self, oi: i16) -> VbResult<bool> {
        let t = self.obj(oi)?.obj_type;
        Ok(t != ot::OT_PUERTAS
            && t != ot::OT_FOROS
            && t != ot::OT_CARTELES
            && t != ot::OT_ARBOLES
            && t != ot::OT_YACIMIENTO
            && t != ot::OT_TELEPORT)
    }

    /// `DoFollow` (MODULO_NPCs.bas:863).
    pub fn gma_do_follow(&mut self, ni: i16, user_name: &str) -> VbResult<()> {
        self.npc(ni as i32)?;
        let attacker = self.name_index(user_name);
        let n = &mut self.npcs[ni as usize];
        if n.flags.follow {
            n.flags.attacked_by = 0;
            n.flags.follow = false;
            n.movement = n.flags.old_movement;
            n.hostile = n.flags.old_hostil;
        } else {
            n.flags.attacked_by = attacker;
            n.flags.follow = true;
            n.movement = tipo_ai::NPC_DEFENSA;
            n.hostile = 0;
        }
        Ok(())
    }

    /// `ResetNpcInv` (Modulo_InventANDobj.bas:133). `On Error Resume Next`.
    pub fn gma_reset_npc_inv(&mut self, ni: i16) {
        if self.npc(ni as i32).is_err() {
            return;
        }
        let n = &mut self.npcs[ni as usize];
        n.invent.nro_items = 0;
        for o in n.invent.object.iter_mut() {
            o.obj_index = 0;
            o.amount = 0;
        }
        n.inv_respawn = 0;
    }

    /// `LogBan` (FileIO.bas:2059) / `LogBanFromName` (FileIO.bas:2074). `LogBan` escribe en
    /// `BanDetail.log` y `LogBanFromName` en `BanDetail.dat` (R-078).
    fn gma_log_ban(&self, archivo: &str, banned: &str, baneador: &str, motivo: &str) {
        let path = self.paths.save(&format!("logs\\{archivo}"));
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        for (k, v) in [("BannedBy", baneador), ("Reason", motivo)] {
            if let Err(e) = write_var(&path, banned, k, Some(v)) {
                tracing::error!("No se pudo escribir {}: {}", path.display(), e);
            }
        }
        self.append_log("GenteBanned.log", &[banned.to_string()]);
    }

    /// `BanCharacter` (Admin.bas:403).
    pub fn gma_ban_character(
        &mut self,
        banner: i16,
        user_name: &str,
        reason: &str,
    ) -> VbResult<()> {
        let user_name = user_name.replace('+', " ");
        let t = self.name_index(&user_name);
        let rank = pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO;
        let mio = self.gma_priv(banner) & rank;
        if t <= 0 {
            self.write_console_msg(1, banner, "El usuario no esta online.", font::TALK);
            if self.gma_char_existe(&user_name) {
                // `userPriv As Byte`.
                let user_priv = self.user_dar_privilegio_level(&user_name) & rank;
                if user_priv > mio {
                    self.gma_info(banner, "No podes banear a al alguien de mayor jerarquia.");
                } else if self.gma_char_get(&user_name, "FLAGS", "Ban") != "0" {
                    // Un charfile sin la clave `Ban` ("") también cuenta como baneado (R-079).
                    self.gma_info(banner, "El personaje ya se encuentra baneado.");
                } else {
                    let gm = self.users[banner as usize].name.clone();
                    self.gma_log_ban("BanDetail.dat", &user_name, &gm, reason);
                    self.send_data(
                        SendTarget::ToAdmins,
                        0,
                        &crate::send::console_msg(
                            1,
                            &format!("Servidor> {gm} ha baneado a {user_name}."),
                            font::SERVER,
                        ),
                    );
                    self.gma_char_write(&user_name, "FLAGS", "Ban", "1");
                    let pena = format!(
                        "{}: BAN POR {} {}",
                        lcase(&gm),
                        lcase(reason),
                        self.fecha_hora()
                    );
                    self.gma_agregar_pena(&user_name, &pena)?;
                    if user_priv == mio {
                        self.users[banner as usize].flags.ban = 1;
                        self.send_data(
                            SendTarget::ToAdmins,
                            0,
                            &crate::send::console_msg(
                                1,
                                &format!("{gm} banned by the server por bannear un Administrador."),
                                font::FIGHT,
                            ),
                        );
                        self.close_socket(banner, true);
                    }
                    // `.name` se lee después del CloseSocket, como en el VB6.
                    let gm = self.users[banner as usize].name.clone();
                    self.gma_log_gm(&gm, &format!("BAN a {user_name}"));
                }
            } else {
                self.gma_info(banner, &format!("El pj {user_name} no existe."));
            }
        } else {
            let su = self.gma_priv(t) & rank;
            if su > mio {
                // Avisa pero banea igual (R-077).
                self.gma_info(banner, "No podes banear a al alguien de mayor jerarquia.");
            }
            let gm = self.users[banner as usize].name.clone();
            let tname = self.users[t as usize].name.clone();
            self.gma_log_ban("BanDetail.log", &tname, &gm, reason);
            self.send_data(
                SendTarget::ToAdmins,
                0,
                &crate::send::console_msg(
                    1,
                    &format!("Servidor> {gm} ha baneado a {tname}."),
                    font::SERVER,
                ),
            );
            self.users[t as usize].flags.ban = 1;
            if su == mio {
                self.users[banner as usize].flags.ban = 1;
                self.send_data(
                    SendTarget::ToAdmins,
                    0,
                    &crate::send::console_msg(
                        1,
                        &format!("{gm} banned by the server por bannear un Administrador."),
                        font::FIGHT,
                    ),
                );
                self.close_socket(banner, true);
            }
            let gm = self.users[banner as usize].name.clone();
            self.gma_log_gm(&gm, &format!("BAN a {user_name}"));
            self.gma_char_write(&user_name, "FLAGS", "Ban", "1");
            let pena = format!(
                "{}: BAN POR {} {}",
                lcase(&gm),
                lcase(reason),
                self.fecha_hora()
            );
            self.gma_agregar_pena(&user_name, &pena)?;
            self.close_socket(t, true);
        }
        Ok(())
    }

    /// `UnBan` (Admin.bas:240).
    pub fn gma_unban(&self, name: &str) {
        self.gma_char_write(name, "FLAGS", "Ban", "0");
        let path = self.paths.save("logs\\BanDetail.dat");
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        for (k, v) in [("BannedBy", "NOBODY"), ("Reason", "NO REASON")] {
            if let Err(e) = write_var(&path, name, k, Some(v)) {
                tracing::error!("No se pudo escribir {}: {}", path.display(), e);
            }
        }
    }

    // ------------------------------------------------------- SendUser*Txt (consultas)

    /// `SendUserStatsTxt` (Modulo_UsUaRiOs.bas:774).
    pub fn gma_send_user_stats_txt(&mut self, send: i16, ui: i16) -> VbResult<()> {
        let mut l = Vec::new();
        {
            let u = &self.users[ui as usize];
            let s = &u.stats;
            l.push(format!("Estadisticas de: {}", u.name));
            l.push(format!(
                "Nivel: {}  EXP: {}/{}",
                s.elv,
                cstr_f64(s.exp),
                s.elu
            ));
            l.push(format!(
                "Salud: {}/{}  Mana: {}/{}  Vitalidad: {}/{}",
                s.min_hp, s.max_hp, s.min_man, s.max_man, s.min_sta, s.max_sta
            ));
            let inv = &u.invent;
            if inv.weapon_eqp_obj_index > 0 {
                let o = self.obj(inv.weapon_eqp_obj_index)?;
                l.push(format!(
                    "Menor Golpe/Mayor Golpe: {}/{} ({}/{})",
                    s.min_hit, s.max_hit, o.min_hit, o.max_hit
                ));
            } else {
                l.push(format!(
                    "Menor Golpe/Mayor Golpe: {}/{}",
                    s.min_hit, s.max_hit
                ));
            }
            if inv.armour_eqp_obj_index > 0 {
                let a = self.obj(inv.armour_eqp_obj_index)?;
                if inv.escudo_eqp_obj_index > 0 {
                    let e = self.obj(inv.escudo_eqp_obj_index)?;
                    let min = a.min_def.checked_add(e.min_def).ok_or(VbError::Overflow)?;
                    let max = a.max_def.checked_add(e.max_def).ok_or(VbError::Overflow)?;
                    l.push(format!("(CUERPO) Min Def/Max Def: {min}/{max}"));
                } else {
                    l.push(format!(
                        "(CUERPO) Min Def/Max Def: {}/{}",
                        a.min_def, a.max_def
                    ));
                }
            } else {
                l.push("(CUERPO) Min Def/Max Def: 0".into());
            }
            if inv.casco_eqp_obj_index > 0 {
                let c = self.obj(inv.casco_eqp_obj_index)?;
                l.push(format!(
                    "(CABEZA) Min Def/Max Def: {}/{}",
                    c.min_def, c.max_def
                ));
            } else {
                l.push("(CABEZA) Min Def/Max Def: 0".into());
            }
            let gi = u.guild_index;
            if gi > 0 {
                l.push(format!("Clan: {}", self.guild_name(gi)));
                if ucase(&self.guild_leader(gi)) == ucase(&u.name) {
                    l.push("Status: Lider".into());
                }
            }
            l.push(format!(
                "Oro: {}  Posicion: {},{} en mapa {}",
                s.gld, u.pos.x, u.pos.y, u.pos.map
            ));
            let a = &s.user_atributos;
            l.push(format!(
                "Dados: {}, {}, {}, {}, {}",
                a[(attr::FUERZA - 1) as usize],
                a[(attr::AGILIDAD - 1) as usize],
                a[(attr::INTELIGENCIA - 1) as usize],
                a[(attr::CARISMA - 1) as usize],
                a[(attr::CONSTITUCION - 1) as usize]
            ));
        }
        for m in l {
            self.gma_info(send, &m);
        }
        Ok(())
    }

    /// `SendUserStatsTxtOFF` (Modulo_UsUaRiOs.bas:1574), compilado con `ConUpTime = 1`.
    pub fn gma_send_user_stats_txt_off(&mut self, send: i16, nombre: &str) -> VbResult<()> {
        if !self.gma_char_existe(nombre) {
            self.gma_info(send, "Pj Inexistente");
            return Ok(());
        }
        let g = |s: &str, k: &str| self.gma_char_get(nombre, s, k);
        let mut l = vec![
            format!("Estadisticas de: {nombre}"),
            format!(
                "Nivel: {}  EXP: {}/{}",
                g("stats", "elv"),
                g("stats", "Exp"),
                g("stats", "elu")
            ),
            format!(
                "Vitalidad: {}/{}",
                g("stats", "minsta"),
                g("stats", "maxSta")
            ),
            format!(
                "Salud: {}/{}  Mana: {}/{}",
                g("stats", "MinHP"),
                g("Stats", "MaxHP"),
                g("Stats", "MinMAN"),
                g("Stats", "MaxMAN")
            ),
            format!("Menor Golpe/Mayor Golpe: {}", g("stats", "MaxHIT")),
            format!("Oro: {}", g("stats", "GLD")),
        ];
        // `TempSecs As Long = GetVar(...)`: un valor vacío o no numérico da error 13 (sin
        // On Error: corta el handler, R-084).
        let secs = clng_str(&g("INIT", "UpTime"))?;
        let m = secs % 86400;
        l.push(format!(
            "Tiempo Logeado: {} Dias, {} Horas, {} Minutos, {} Segundos.",
            secs / 86400,
            m / 3600,
            (m % 3600) / 60,
            (m % 3600) % 60
        ));
        for m in l {
            self.gma_info(send, &m);
        }
        Ok(())
    }

    /// `SendUserMiniStatsTxt` (Modulo_UsUaRiOs.bas:818).
    pub fn gma_send_user_mini_stats_txt(&mut self, send: i16, ui: i16) -> VbResult<()> {
        let (name, npcs, clase, pena, gi) = {
            let u = &self.users[ui as usize];
            (
                u.name.clone(),
                u.stats.npcs_muertos,
                u.clase,
                u.counters.pena,
                u.guild_index,
            )
        };
        let clase = lista_clases(clase as f64)?;
        self.gma_info(send, &format!("Pj: {name}"));
        self.gma_info(send, &format!("NPCsMuertos: {npcs}"));
        self.gma_info(send, &format!("Clase: {clase}"));
        self.gma_info(send, &format!("Pena: {pena}"));
        if gi > 0 {
            let g = self.guild_name(gi);
            self.gma_info(send, &format!("Clan: {g}"));
        }
        Ok(())
    }

    /// `SendUserMiniStatsTxtFromChar` (Modulo_UsUaRiOs.bas:837). Sin `On Error`: las
    /// conversiones `CByte`/`CInt`/`CLng` de claves vacías cortan el handler (R-084).
    pub fn gma_send_user_mini_stats_txt_from_char(
        &mut self,
        send: i16,
        char_name: &str,
    ) -> VbResult<()> {
        if !self.gma_char_existe(char_name) {
            self.gma_info(send, &format!("El pj no existe: {char_name}"));
            return Ok(());
        }
        let g = |s: &str, k: &str| self.gma_char_get(char_name, s, k);
        let mut l: Vec<String> = Vec::new();
        // Cada mensaje sale en cuanto se arma (un error a mitad deja enviados los anteriores).
        macro_rules! out {
            ($e:expr) => {{
                let m: String = $e;
                l.push(m);
            }};
        }
        let res: VbResult<()> = (|| {
            out!(format!("Pj: {char_name}"));
            out!(format!(
                "CiudadanosMatados: {} CriminalesMatados: {} UsuariosMatados: {}",
                g("FACCIONES", "CiudMatados"),
                g("FACCIONES", "CrimMatados"),
                g("MUERTES", "UserMuertes")
            ));
            out!(format!("NPCsMuertos: {}", g("MUERTES", "NpcsMuertes")));
            out!(format!(
                "Clase: {}",
                lista_clases(vb6compat::strings::cdbl_str(&g("INIT", "Clase"))?)?
            ));
            out!(format!("Pena: {}", g("COUNTERS", "PENA")));
            if cbyte_str(&g("FACCIONES", "EjercitoReal"))? == 1 {
                out!(format!(
                    "Armada Real Desde: {}",
                    g("FACCIONES", "FechaIngreso")
                ));
                let niv = cint_str(&g("FACCIONES", "NivelIngreso"))?;
                let mat = cint_str(&g("FACCIONES", "MatadosIngreso"))?;
                out!(format!(
                    "Ingresó en Nivel: {niv} con {mat} Ciudadanos matados."
                ));
                out!(format!(
                    "Veces que Ingresó: {}",
                    cbyte_str(&g("FACCIONES", "Reenlistadas"))?
                ));
            } else if cbyte_str(&g("FACCIONES", "EjercitoCaos"))? == 1 {
                out!(format!(
                    "Legion Oscura Desde: {}",
                    g("FACCIONES", "FechaIngreso")
                ));
                out!(format!(
                    "Ingresó en Nivel: {}",
                    cint_str(&g("FACCIONES", "NivelIngreso"))?
                ));
                out!(format!(
                    "Veces que Ingresó: {}",
                    cbyte_str(&g("FACCIONES", "Reenlistadas"))?
                ));
            } else if cbyte_str(&g("FACCIONES", "rExReal"))? == 1 {
                out!("Fue Armada Real".into());
                out!(format!(
                    "Veces que Ingresó: {}",
                    cbyte_str(&g("FACCIONES", "Reenlistadas"))?
                ));
            } else if cbyte_str(&g("FACCIONES", "rExCaos"))? == 1 {
                out!("Fue Legionario".into());
                out!(format!(
                    "Veces que Ingresó: {}",
                    cbyte_str(&g("FACCIONES", "Reenlistadas"))?
                ));
            }
            out!(format!("Asesino: {}", clng_str(&g("REP", "Asesino"))?));
            out!(format!("Noble: {}", clng_str(&g("REP", "Nobles"))?));
            let gi = g("Guild", "GUILDINDEX");
            if is_numeric(&gi) {
                out!(format!("Clan: {}", self.guild_name(cint_str(&gi)?)));
            }
            let ban = g("FLAGS", "Ban");
            out!(format!("Ban: {ban}"));
            if ban == "1" {
                // `BannedBy` se lee del charfile en la sección `[<charName>]` (R-085).
                let reason = get_var(&self.paths.save("logs\\BanDetail.dat"), char_name, "Reason");
                out!(format!(
                    "Ban por: {} Motivo: {}",
                    g(char_name, "BannedBy"),
                    reason
                ));
            }
            Ok(())
        })();
        for m in l {
            self.gma_info(send, &m);
        }
        res
    }

    /// `SendUserInvTxt` (Modulo_UsUaRiOs.bas:896). `On Error Resume Next`.
    pub fn gma_send_user_inv_txt(&mut self, send: i16, ui: i16) {
        let mut l = Vec::new();
        {
            let u = &self.users[ui as usize];
            l.push(u.name.clone());
            l.push(format!("Tiene {} objetos.", u.invent.nro_items));
            for j in u.invent.slots_activos() {
                let (j, o) = (j as usize - 1, &u.invent.object[j as usize - 1]);
                if o.obj_index > 0 {
                    if let Ok(d) = self.obj(o.obj_index) {
                        l.push(format!(
                            " Objeto {} {} Cantidad:{}",
                            j + 1,
                            d.name,
                            o.amount
                        ));
                    }
                }
            }
        }
        for m in l {
            self.gma_info(send, &m);
        }
    }

    /// `SendUserInvTxtFromChar` (Modulo_UsUaRiOs.bas:913) y `SendUserBovedaTxtFromChar`
    /// (modBanco.bas:272): misma estructura, distinta sección. `On Error Resume Next`.
    fn gma_send_inv_from_char(&mut self, send: i16, char_name: &str, sec: &str, slots: u8) {
        if !self.gma_char_existe(char_name) {
            self.gma_info(send, &format!("Usuario inexistente: {char_name}"));
            return;
        }
        let mut l = vec![
            char_name.to_string(),
            format!(
                " Tiene {} objetos.",
                self.gma_char_get(char_name, sec, "CantidadItems")
            ),
        ];
        let (mut obj_ind, mut obj_cant) = (0i32, 0i32);
        for j in 1..=slots as i32 {
            let tmp = self.gma_char_get(char_name, sec, &format!("Obj{j}"));
            obj_ind = read_field_long(obj_ind, 1, &tmp);
            obj_cant = read_field_long(obj_cant, 2, &tmp);
            if obj_ind > 0 {
                let oi = i16::try_from(obj_ind).ok();
                if let Some(d) = oi.and_then(|oi| self.obj(oi).ok()) {
                    l.push(format!(" Objeto {} {} Cantidad:{}", j, d.name, obj_cant));
                }
            }
        }
        for m in l {
            self.gma_info(send, &m);
        }
    }

    /// `SendUserSkillsTxt` (Modulo_UsUaRiOs.bas:939).
    pub fn gma_send_user_skills_txt(&mut self, send: i16, ui: i16) {
        let mut l = Vec::new();
        {
            let u = &self.users[ui as usize];
            l.push(u.name.clone());
            for (j, n) in SKILLS_NAMES.iter().enumerate() {
                l.push(format!("{} = {}", n, u.stats.user_skills[j]));
            }
            l.push(format!(" SkillLibres:{}", u.stats.skill_pts));
        }
        for m in l {
            self.gma_info(send, &m);
        }
    }

    /// `SendUserOROTxtFromChar` (Modulo_UsUaRiOs.bas:1598).
    fn gma_send_user_oro_txt_from_char(&mut self, send: i16, char_name: &str) {
        if self.gma_char_existe(char_name) {
            let b = self.gma_char_get(char_name, "STATS", "BANCO");
            self.gma_info(send, char_name);
            self.gma_info(send, &format!(" Tiene {b} en el banco."));
        } else {
            self.gma_info(send, &format!("Usuario inexistente: {char_name}"));
        }
    }

    /// `WriteShowSOSForm` (Protocol.bas:15930).
    fn gma_write_show_sos_form(&mut self, ui: i16) {
        let tmp: Vec<String> = (1..=self.ayuda.longitud())
            .map(|i| self.ayuda.ver_elemento(i))
            .collect();
        let tmp = tmp.join(&SEPARATOR.to_string());
        self.write(ui, &ServerPacket::ShowSOSForm { tmp });
    }

    /// `EnviarSpawnList` (General.bas:161) + `WriteSpawnList`.
    fn gma_enviar_spawn_list(&mut self, ui: i16) -> VbResult<()> {
        // `ReDim npcNames(1 To UBound(SpawnList))`: con la lista vacía da error 9.
        if self.data.spawn_list.len() < 2 {
            return Err(VbError::SubscriptOutOfRange);
        }
        let tmp: Vec<String> = self.data.spawn_list[1..]
            .iter()
            .map(|c| c.npc_name.clone())
            .collect();
        let tmp = tmp.join(&SEPARATOR.to_string());
        self.write(ui, &ServerPacket::SpawnList { tmp });
        Ok(())
    }

    /// Lista `"a, b, c"` de los usuarios conectados de un IP (`HandleNickToIP`/`IPToNick`).
    fn gma_lista_ip(&self, ip: &str, priv_: i32) -> String {
        let mut lista = String::new();
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            if u.ip == ip
                && !u.name.is_empty()
                && u.flags.user_logged
                && u.flags.privilegios & priv_ != 0
            {
                lista.push_str(&u.name);
                lista.push_str(", ");
            }
        }
        if !lista.is_empty() {
            lista = sin_coma_final(&lista);
        }
        lista
    }

    // ------------------------------------------------------------------ dispatch

    /// Handlers de GM 114-175. Devuelve `Some(p)` si el paquete no es de este grupo.
    pub fn handle_gm_a_packet(
        &mut self,
        ui: i16,
        p: ClientPacket,
    ) -> VbResult<Option<ClientPacket>> {
        use ClientPacket as C;
        match p {
            C::GMMessage { message } => self.gma_gm_message(ui, &message),
            C::ShowName => self.gma_show_name(ui)?,
            C::OnlineRoyalArmy => self.gma_online_faccion(ui, true),
            C::OnlineChaosLegion => self.gma_online_faccion(ui, false),
            C::GoNearby { user_name } => self.gma_go_nearby(ui, &user_name)?,
            C::Comment { comment } => self.gma_comment(ui, &comment),
            C::ServerTime => self.gma_server_time(ui),
            C::Where { user_name } => self.gma_where(ui, &user_name),
            C::CreaturesInMap { map } => self.gma_creatures_in_map(ui, map),
            C::WarpMeToTarget => self.gma_warp_me_to_target(ui)?,
            C::WarpChar {
                user_name,
                map,
                x,
                y,
            } => self.gma_warp_char(ui, &user_name, map, x, y)?,
            C::Silence { user_name } => self.gma_silence(ui, &user_name),
            C::SOSShowList => {
                if self.gma_priv(ui) & pt::USER == 0 {
                    self.gma_write_show_sos_form(ui);
                }
            }
            C::SOSRemove { user_name } => {
                if self.gma_priv(ui) & pt::USER == 0 {
                    self.ayuda.quitar(&user_name);
                }
            }
            C::GoToChar { user_name } => self.gma_go_to_char(ui, &user_name)?,
            C::Invisible => {
                if self.gma_priv(ui) & pt::USER == 0 {
                    self.do_admin_invisible(ui);
                    let n = self.users[ui as usize].name.clone();
                    self.gma_log_gm(&n, "/INVISIBLE");
                }
            }
            C::GMPanel => {
                if self.gma_priv(ui) & pt::USER == 0 {
                    self.write(ui, &ServerPacket::ShowGMPanelForm);
                }
            }
            C::RequestUserList => self.gma_request_user_list(ui),
            C::Working => self.gma_working(ui),
            C::Hiding => self.gma_hiding(ui),
            C::Jail {
                user_name,
                reason,
                jail_time,
            } => self.gma_jail(ui, &user_name, &reason, jail_time)?,
            C::KillNPC => self.gma_kill_npc(ui)?,
            C::WarnUser { user_name, reason } => self.gma_warn_user(ui, &user_name, &reason)?,
            C::EditChar {
                user_name,
                opcion,
                arg1,
                arg2,
            } => self.gma_edit_char(ui, &user_name, opcion, arg1, &arg2)?,
            C::RequestCharInfo { target_name } => self.gma_request_char_info(ui, &target_name)?,
            C::RequestCharStats { user_name } => self.gma_request_char_stats(ui, &user_name)?,
            C::RequestCharGold { user_name } => self.gma_request_char_gold(ui, &user_name),
            C::RequestCharInventory { user_name } => {
                self.gma_request_char_inventory(ui, &user_name)
            }
            C::RequestCharBank { user_name } => self.gma_request_char_bank(ui, &user_name),
            C::RequestCharSkills { user_name } => self.gma_request_char_skills(ui, &user_name),
            C::ReviveChar { user_name } => self.gma_revive_char(ui, &user_name),
            C::OnlineGM => self.gma_online_gm(ui),
            C::OnlineMap { map } => self.gma_online_map(ui, map),
            C::Forgive { user_name } => self.gma_forgive(ui, &user_name)?,
            C::Kick { user_name } => self.gma_kick(ui, &user_name),
            C::Execute { user_name } => self.gma_execute(ui, &user_name),
            C::BanChar { user_name, reason } => {
                if self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
                    self.gma_ban_character(ui, &user_name, &reason)?;
                }
            }
            C::UnbanChar { user_name } => self.gma_unban_char(ui, &user_name)?,
            C::NPCFollow => self.gma_npc_follow(ui)?,
            C::SummonChar { user_name } => self.gma_summon_char(ui, &user_name)?,
            C::SpawnListRequest => {
                if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO) == 0 {
                    self.gma_enviar_spawn_list(ui)?;
                }
            }
            C::SpawnCreature { npc } => self.gma_spawn_creature(ui, npc)?,
            C::ResetNPCInventory => {
                let t = self.users[ui as usize].flags.target_npc;
                if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO | pt::ROLE_MASTER) == 0 && t != 0 {
                    self.gma_reset_npc_inv(t);
                    let nn = self.npc(t as i32)?.name.clone();
                    let n = self.users[ui as usize].name.clone();
                    self.gma_log_gm(&n, &format!("/RESETINV {nn}"));
                }
            }
            C::CleanWorld => {
                if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO | pt::ROLE_MASTER) == 0 {
                    self.limpiar_mundo();
                }
            }
            C::ServerMessage { message } => {
                if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) != 0
                    && !message.is_empty()
                {
                    let n = self.users[ui as usize].name.clone();
                    self.gma_log_gm(&n, &format!("Mensaje Broadcast:{message}"));
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &crate::send::console_msg(1, &message, font::TALK),
                    );
                }
            }
            C::NickToIP { user_name } => self.gma_nick_to_ip(ui, &user_name),
            C::IPToNick { ip, ip2, ip3, ip4 } => self.gma_ip_to_nick(ui, [ip, ip2, ip3, ip4]),
            C::GuildOnlineMembers { guild_name } => self.gma_guild_online_members(ui, guild_name),
            C::TeleportCreate { mapa, x, y } => self.gma_teleport_create(ui, mapa, x, y)?,
            C::TeleportDestroy => self.gma_teleport_destroy(ui)?,
            C::RainToggle { trueno } => self.gma_rain_toggle(ui, trueno),
            C::SetCharDescription { desc } => {
                let p = self.gma_priv(ui);
                if p & (pt::DIOS | pt::ADMIN) != 0 || p & pt::ROLE_MASTER != 0 {
                    let t = self.users[ui as usize].flags.target_user;
                    if t > 0 {
                        self.user_mut(t as i32)?.desc_rm = desc;
                    } else {
                        self.gma_info(ui, "¡Haz clic sobre un personaje antes!");
                    }
                }
            }
            C::ForceMIDIToMap { midi_id, mapa } => self.gma_force_midi(ui, midi_id, mapa)?,
            C::ForceWAVEToMap {
                wave_id,
                mapa,
                x,
                y,
            } => self.gma_force_wave(ui, wave_id, mapa, x, y),
            C::RoyalArmyMessage { message } => {
                self.gma_faccion_msg(ui, SendTarget::ToRealYRMs, "ARMADA REAL> ", &message)
            }
            C::ChaosLegionMessage { message } => {
                self.gma_faccion_msg(ui, SendTarget::ToCaosYRMs, "FUERZAS DEL CAOS> ", &message)
            }
            C::CitizenMessage { message } => {
                self.gma_faccion_msg(ui, SendTarget::ToCiudadanosYRMs, "CIUDADANOS> ", &message)
            }
            C::CriminalMessage { message } => {
                self.gma_faccion_msg(ui, SendTarget::ToCriminalesYRMs, "CRIMINALES> ", &message)
            }
            C::TalkAsNPC { message } => self.gma_talk_as_npc(ui, &message)?,
            C::DestroyAllItemsInArea => self.gma_destroy_all_items_in_area(ui)?,
            C::AcceptRoyalCouncilMember { user_name } => {
                self.gma_accept_council(ui, &user_name, true)?
            }
            C::AcceptChaosCouncilMember { user_name } => {
                self.gma_accept_council(ui, &user_name, false)?
            }
            other => return Ok(Some(other)),
        }
        Ok(None)
    }

    /// `(Not .flags.Privilegios And PlayerType.RoleMaster) <> 0 And
    /// (.flags.Privilegios And (rangos)) <> 0`.
    fn gma_no_rm_y(&self, ui: i16, rangos: i32) -> bool {
        let p = self.gma_priv(ui);
        p & pt::ROLE_MASTER == 0 && p & rangos != 0
    }

    // ------------------------------------------------------------------ handlers

    /// `HandleGMMessage` (Protocol.bas:6707). `Statistics.ParseChat` no está portado.
    fn gma_gm_message(&mut self, ui: i16, message: &str) {
        if self.gma_priv(ui) & pt::USER == 0 {
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("Mensaje a Gms:{message}"));
            if !message.is_empty() {
                self.send_data(
                    SendTarget::ToAdmins,
                    0,
                    &crate::send::console_msg(1, &format!("{n}> {message}"), font::GMMSG),
                );
            }
        }
    }

    /// `HandleShowName` (Protocol.bas:6763).
    fn gma_show_name(&mut self, ui: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) != 0 {
            let u = &mut self.users[ui as usize];
            u.show_name = !u.show_name;
            self.refresh_char_status(ui)?;
        }
        Ok(())
    }

    /// `HandleOnlineRoyalArmy` (Protocol.bas:6786) / `HandleOnlineChaosLegion` (6825).
    fn gma_online_faccion(&mut self, ui: i16, armada: bool) {
        let me = self.gma_priv(ui);
        if me & pt::USER != 0 {
            return;
        }
        let mut list = String::new();
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            let fac = if armada {
                u.faccion.armada_real
            } else {
                u.faccion.fuerzas_caos
            };
            if u.conn_id != -1
                && fac == 1
                && (u.flags.privilegios & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0
                    || me & (pt::DIOS | pt::ADMIN) != 0)
            {
                list.push_str(&u.name);
                list.push_str(", ");
            }
        }
        let (si, no) = if armada {
            ("Armadas conectados: ", "No hay Armadas conectados")
        } else {
            ("Caos conectados: ", "No hay Caos conectados")
        };
        if !list.is_empty() {
            let m = format!("{si}{}", sin_coma_final(&list));
            self.gma_info(ui, &m);
        } else {
            self.gma_info(ui, no);
        }
    }

    /// `HandleGoNearby` (Protocol.bas:6864).
    fn gma_go_nearby(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        let t = self.name_index(user_name);
        let me = self.gma_priv(ui);
        if me & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO) == 0 {
            return Ok(());
        }
        if (self.gma_es_dios(user_name) || self.gma_es_admin(user_name))
            && me & (pt::DIOS | pt::ADMIN) == 0
        {
            return Ok(());
        }
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
            return Ok(());
        }
        let tp = self.users[t as usize].pos;
        for i in 2..=5i16 {
            for x in tp.x - i..=tp.x + i {
                for y in tp.y - i..=tp.y + i {
                    if self.tile(tp.map, x, y)?.user_index == 0
                        && self.legal_pos(tp.map, x, y, true, true)?
                    {
                        self.warp_user_char(ui, tp.map, x, y, true)?;
                        let n = self.users[ui as usize].name.clone();
                        // `UserList(tIndex).Pos` no cambió: se loguea la posición del destino.
                        self.gma_log_gm(
                            &n,
                            &format!("/IRCERCA {user_name} Mapa:{} X:{} Y:{}", tp.map, tp.x, tp.y),
                        );
                        return Ok(());
                    }
                }
            }
        }
        self.gma_info(ui, "Todos los lugares están ocupados.");
        Ok(())
    }

    /// `HandleComment` (Protocol.bas:6951).
    fn gma_comment(&mut self, ui: i16, comment: &str) {
        if self.gma_priv(ui) & pt::USER == 0 {
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("Comentario: {comment}"));
            self.gma_info(ui, "Comentario salvado...");
        }
    }

    /// `HandleServerTime` (Protocol.bas:7000): `"Hora: " & time & " " & Date` a todos.
    fn gma_server_time(&mut self, ui: i16) {
        if self.gma_priv(ui) & pt::USER != 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, "Hora.");
        let now = (self.clock)();
        let m = format!("Hora: {} {}", now.time_str(), now.date_str());
        self.send_data(
            SendTarget::ToAll,
            0,
            &crate::send::console_msg(1, &m, font::INFO),
        );
    }

    /// `HandleWhere` (Protocol.bas:7023). Por precedencia, un Dios/Admin ve a cualquiera
    /// (R-070).
    fn gma_where(&mut self, ui: i16, user_name: &str) {
        let me = self.gma_priv(ui);
        if me & pt::USER != 0 {
            return;
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
            return;
        }
        let tp = self.gma_priv(t);
        // `(T And (D Or A) <> 0)` = `T And True` = `T`.
        if tp & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0
            || (tp != 0 && me & (pt::DIOS | pt::ADMIN) != 0)
        {
            let p = self.users[t as usize].pos;
            let m = format!("Ubicación  {user_name}: {}, {}, {}.", p.map, p.x, p.y);
            self.gma_info(ui, &m);
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("/Donde {user_name}"));
        }
    }

    /// `HandleCreaturesInMap` (Protocol.bas:7081). El agrupado compara por prefijo
    /// (`Left$(List(j), Len(nombre)) = nombre`, R-071).
    fn gma_creatures_in_map(&mut self, ui: i16, map: i16) {
        if self.gma_priv(ui) & pt::USER != 0 || !self.mapa_valido(map) {
            return;
        }
        let mut l1: Vec<(i32, String)> = Vec::new();
        let mut l2: Vec<(i32, String)> = Vec::new();
        for i in 1..=self.last_npc {
            let n = &self.npcs[i as usize];
            if n.pos.map != map {
                continue;
            }
            let lista = if n.flags.npc_active && n.hostile == 1 && n.stats.alineacion == 2 {
                &mut l1
            } else {
                &mut l2
            };
            let pos = format!("({},{})", n.pos.x, n.pos.y);
            let nl = n.name.chars().count();
            match lista
                .iter_mut()
                .find(|(_, s)| s.chars().take(nl).collect::<String>() == n.name)
            {
                Some((c, s)) => {
                    s.push_str(", ");
                    s.push_str(&pos);
                    *c += 1;
                }
                None => lista.push((1, format!("{}: {}", n.name, pos))),
            }
        }
        self.write_console_msg(1, ui, "Npcs Hostiles en mapa: ", font::WARNING);
        if l1.is_empty() {
            self.gma_info(ui, "No hay NPCS Hostiles");
        } else {
            for (c, s) in l1 {
                self.gma_info(ui, &format!("{c} {s}"));
            }
        }
        self.write_console_msg(1, ui, "Otros Npcs en mapa: ", font::WARNING);
        if l2.is_empty() {
            self.gma_info(ui, "No hay más NPCS");
        } else {
            for (c, s) in l2 {
                self.gma_info(ui, &format!("{c} {s}"));
            }
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("Numero enemigos en mapa {map}"));
    }

    /// `HandleWarpMeToTarget` (Protocol.bas:7189).
    fn gma_warp_me_to_target(&mut self, ui: i16) -> VbResult<()> {
        if self.gma_priv(ui) & pt::USER != 0 {
            return Ok(());
        }
        let f = &self.users[ui as usize].flags;
        let (map, tx, ty) = (f.target_map, f.target_x, f.target_y);
        let (mut x, mut y) = (tx, ty);
        self.gma_find_legal_pos(ui, map, &mut x, &mut y)?;
        self.warp_user_char(ui, map, x, y, true)?;
        let u = &self.users[ui as usize];
        let m = format!("/TELEPLOC a x:{tx} Y:{ty} Map:{}", u.pos.map);
        let n = u.name.clone();
        self.gma_log_gm(&n, &m);
        Ok(())
    }

    /// `HandleWarpChar` (Protocol.bas:7218). Un consejero sólo puede moverse a sí mismo
    /// (`tUser` queda en 0 ⇒ "Usuario offline.", R-072).
    fn gma_warp_char(&mut self, ui: i16, user_name: &str, map: i16, x: u8, y: u8) -> VbResult<()> {
        let me = self.gma_priv(ui);
        if me & pt::USER != 0 || !(self.mapa_valido(map) && !user_name.is_empty()) {
            return Ok(());
        }
        let t = if ucase(user_name) != "YO" {
            if me & pt::CONSEJERO == 0 {
                self.name_index(user_name)
            } else {
                0
            }
        } else {
            ui
        };
        let (mut x, mut y) = (x as i16, y as i16);
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
        } else if self.in_map_bounds(map, x, y) {
            self.gma_find_legal_pos(t, map, &mut x, &mut y)?;
            self.warp_user_char(t, map, x, y, true)?;
            let tn = self.users[t as usize].name.clone();
            self.gma_info(ui, &format!("{tn} transportado."));
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(
                &n,
                &format!("Transportó a {tn} hacia Mapa{map} X:{x} Y:{y}"),
            );
        }
        Ok(())
    }

    /// `HandleSilence` (Protocol.bas:7291).
    fn gma_silence(&mut self, ui: i16, user_name: &str) {
        if self.gma_priv(ui) & pt::USER != 0 {
            return;
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
            return;
        }
        let n = self.users[ui as usize].name.clone();
        let tn = self.users[t as usize].name.clone();
        if self.users[t as usize].flags.silenciado == 0 {
            self.users[t as usize].flags.silenciado = 1;
            self.gma_info(ui, "Usuario silenciado.");
            self.write_show_message_box(
                t,
                "ESTIMADO USUARIO, ud ha sido silenciado por los administradores. Sus denuncias serán ignoradas por el servidor de aquí en más. Utilice /GM para contactar un administrador.",
            );
            self.gma_log_gm(&n, &format!("/silenciar {tn}"));
            self.flush_buffer(t);
        } else {
            self.users[t as usize].flags.silenciado = 0;
            self.gma_info(ui, "Usuario des silenciado.");
            self.gma_log_gm(&n, &format!("/DESsilenciar {tn}"));
        }
    }

    /// `HandleGoToChar` (Protocol.bas:7426).
    fn gma_go_to_char(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        let t = self.name_index(user_name);
        let me = self.gma_priv(ui);
        if me & (pt::DIOS | pt::ADMIN | pt::SEMI_DIOS | pt::CONSEJERO) == 0 {
            return Ok(());
        }
        if (self.gma_es_dios(user_name) || self.gma_es_admin(user_name))
            && me & (pt::DIOS | pt::ADMIN) == 0
        {
            return Ok(());
        }
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
            return Ok(());
        }
        let tp = self.users[t as usize].pos;
        let (mut x, mut y) = (tp.x, tp.y + 1);
        self.gma_find_legal_pos(ui, tp.map, &mut x, &mut y)?;
        self.warp_user_char(ui, tp.map, x, y, true)?;
        let n = self.users[ui as usize].name.clone();
        if self.users[ui as usize].flags.admin_invisible == 0 {
            self.gma_info(
                t,
                &format!("{n} se ha trasportado hacia donde te encuentras."),
            );
            self.flush_buffer(t);
        }
        let tp = self.users[t as usize].pos;
        self.gma_log_gm(
            &n,
            &format!("/IRA {user_name} Mapa:{} X:{} Y:{}", tp.map, tp.x, tp.y),
        );
        Ok(())
    }

    /// `HandleRequestUserList` (Protocol.bas:7540).
    fn gma_request_user_list(&mut self, ui: i16) {
        if self.gma_priv(ui) & (pt::USER | pt::ROLE_MASTER) != 0 {
            return;
        }
        let names: Vec<String> = (1..=self.last_user)
            .map(|i| &self.users[i as usize])
            .filter(|u| !u.name.is_empty() && u.flags.privilegios & pt::USER != 0)
            .map(|u| u.name.clone())
            .collect();
        if !names.is_empty() {
            let tmp = names.join(&SEPARATOR.to_string());
            self.write(ui, &ServerPacket::UserNameList { tmp });
        }
    }

    /// `HandleWorking` (Protocol.bas:7578): marca con `(*)` al revisado por el centinela.
    fn gma_working(&mut self, ui: i16) {
        if self.gma_priv(ui) & (pt::USER | pt::ROLE_MASTER) != 0 {
            return;
        }
        let rev = self.centinela.revisando_user_index;
        let users: Vec<String> = (1..=self.last_user)
            .filter(|&i| {
                let u = &self.users[i as usize];
                u.flags.user_logged && u.counters.trabajando > 0
            })
            .map(|i| {
                let n = self.users[i as usize].name.clone();
                if i == rev {
                    format!("{n} (*)")
                } else {
                    n
                }
            })
            .collect();
        if !users.is_empty() {
            let m = format!("Usuarios trabajando: {}", users.join(", "));
            self.gma_info(ui, &m);
        } else {
            self.gma_info(ui, "No hay usuarios trabajando");
        }
    }

    /// `HandleHiding` (Protocol.bas:7617).
    fn gma_hiding(&mut self, ui: i16) {
        if self.gma_priv(ui) & (pt::USER | pt::ROLE_MASTER) != 0 {
            return;
        }
        let users: Vec<String> = (1..=self.last_user)
            .map(|i| &self.users[i as usize])
            .filter(|u| !u.name.is_empty() && u.counters.ocultando > 0)
            .map(|u| u.name.clone())
            .collect();
        if !users.is_empty() {
            let m = format!("Usuarios ocultandose: {}", users.join(", "));
            self.gma_info(ui, &m);
        } else {
            self.gma_info(ui, "No hay usuarios ocultandose");
        }
    }

    /// `HandleJail` (Protocol.bas:7652).
    fn gma_jail(&mut self, ui: i16, user_name: &str, reason: &str, jail_time: u8) -> VbResult<()> {
        let mut user_name = user_name.replace('+', " ");
        let me = self.gma_priv(ui);
        if me & pt::ROLE_MASTER != 0 || me & pt::USER != 0 {
            return Ok(());
        }
        if user_name.is_empty() || reason.is_empty() {
            self.gma_info(ui, "Utilice /carcel nick@motivo@tiempo");
            return Ok(());
        }
        let t = self.name_index(&user_name);
        if t <= 0 {
            self.gma_info(ui, "El usuario no está online.");
        } else if self.gma_priv(t) & pt::USER == 0 {
            self.gma_info(ui, "No podés encarcelar a administradores.");
        } else if jail_time > 60 {
            self.gma_info(ui, "No podés encarcelar por más de 60 minutos.");
        } else {
            user_name = sin_barras(&user_name);
            let n = self.users[ui as usize].name.clone();
            if self.gma_char_existe(&user_name) {
                let pena = format!(
                    "{}: CARCEL {}m, MOTIVO: {} {}",
                    lcase(&n),
                    jail_time,
                    lcase(reason),
                    self.fecha_hora()
                );
                self.gma_agregar_pena(&user_name, &pena)?;
            }
            self.encarcelar(t, jail_time as i32, &n)?;
            self.gma_log_gm(&n, &format!(" encarcelo a {user_name}"));
        }
        Ok(())
    }

    /// `HandleKillNPC` (Protocol.bas:7742).
    fn gma_kill_npc(&mut self, ui: i16) -> VbResult<()> {
        let me = self.gma_priv(ui);
        if me & pt::USER != 0 {
            return Ok(());
        }
        if me & pt::CONSEJERO != 0
            && self.users[ui as usize].pos.map == self.data.server_ini.mapa_pretoriano
        {
            self.gma_info(
                ui,
                "Los consejeros no pueden usar este comando en el mapa pretoriano.",
            );
            return Ok(());
        }
        let t = self.users[ui as usize].flags.target_npc;
        if t > 0 {
            let aux = self.npc(t as i32)?.clone();
            self.gma_info(ui, &format!("RMatas (con posible respawn) a: {}", aux.name));
            self.quitar_npc(t);
            self.respawn_npc(&aux)?;
            self.users[ui as usize].flags.target_npc = 0;
        } else {
            self.gma_info(ui, "Debes hacer clic sobre el NPC antes.");
        }
        Ok(())
    }

    /// `HandleWarnUser` (Protocol.bas:7786).
    fn gma_warn_user(&mut self, ui: i16, user_name: &str, reason: &str) -> VbResult<()> {
        let me = self.gma_priv(ui);
        if me & pt::ROLE_MASTER != 0 || me & pt::USER != 0 {
            return Ok(());
        }
        if user_name.is_empty() || reason.is_empty() {
            self.gma_info(ui, "Utilice /advertencia nick@motivo");
            return Ok(());
        }
        if self.user_dar_privilegio_level(user_name) & pt::USER == 0 {
            self.gma_info(ui, "No podés advertir a administradores.");
            return Ok(());
        }
        let user_name = sin_barras(user_name);
        if self.gma_char_existe(&user_name) {
            let n = self.users[ui as usize].name.clone();
            let pena = format!(
                "{}: ADVERTENCIA por: {} {}",
                lcase(&n),
                lcase(reason),
                self.fecha_hora()
            );
            self.gma_agregar_pena(&user_name, &pena)?;
            self.gma_info(ui, &format!("Has advertido a {}", ucase(&user_name)));
            self.gma_log_gm(&n, &format!(" advirtio a {user_name}"));
        }
        Ok(())
    }

    /// `HandleEditChar` (Protocol.bas:7863) — `/MOD`.
    fn gma_edit_char(
        &mut self,
        ui: i16,
        user_name: &str,
        opcion: u8,
        mut arg1: String,
        arg2: &str,
    ) -> VbResult<()> {
        use edit_options as eo;
        let user_name = user_name.replace('+', " ");
        let t = if ucase(&user_name) == "YO" {
            ui
        } else {
            self.name_index(&user_name)
        };
        let me = self.gma_priv(ui);
        let mut valido = false;
        if me & pt::ROLE_MASTER != 0 {
            // Un RM sólo puede lo que permita su otro rango (R-073).
            match me & (pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO) {
                pt::CONSEJERO => {
                    valido = t == ui && matches!(opcion, eo::BODY | eo::HEAD | eo::LEVEL);
                }
                pt::SEMI_DIOS => {
                    valido = (opcion == eo::LEVEL && t == ui)
                        || matches!(opcion, eo::BODY | eo::HEAD | eo::PART);
                }
                pt::DIOS => {
                    valido = (opcion == eo::LEVEL && t == ui)
                        || matches!(
                            opcion,
                            eo::BODY
                                | eo::HEAD
                                | eo::CITICENS_KILLED
                                | eo::CRIMINALS_KILLED
                                | eo::CLASS
                                | eo::SKILLS
                                | eo::PART
                        );
                }
                _ => {}
            }
        } else if me & (pt::ADMIN | pt::DIOS) != 0 {
            valido = true;
        }
        if valido {
            let offline = |w: &mut Self| {
                w.gma_info(ui, &format!("Usuario offline: {user_name}"));
            };
            match opcion {
                eo::GOLD => {
                    if t <= 0 {
                        offline(self);
                    } else if val(&arg1) < 5_000_000.0
                        || (self.opts.mod_oro_hasta_maxoro
                            && val(&arg1) >= 0.0
                            && val(&arg1) <= crate::consts::MAXORO as f64)
                    {
                        let g = clng(val(&arg1))?;
                        self.users[t as usize].stats.gld = g;
                        self.write(t, &ServerPacket::UpdateGold { gld: g });
                    } else {
                        self.gma_info(
                            ui,
                            "No esta permitido utilizar valores mayores. Su comando ha quedado en los logs del juego.",
                        );
                    }
                }
                eo::EXPERIENCE => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        if val(&arg1) > 20_000_000.0 {
                            arg1 = "20000000".into();
                        }
                        self.users[t as usize].stats.exp += val(&arg1);
                        self.check_user_level(t);
                        self.write_update_exp(t)?;
                    }
                }
                eo::BODY | eo::HEAD => {
                    let (key, es_body) = if opcion == eo::BODY {
                        ("Body", true)
                    } else {
                        ("Head", false)
                    };
                    if t <= 0 {
                        self.gma_char_write(&user_name, "INIT", key, &arg1);
                        self.gma_info(ui, &format!("Charfile Alterado: {user_name}"));
                    } else {
                        let v = cint(val(&arg1))?;
                        let c = self.users[t as usize].ch;
                        let (b, h) = if es_body { (v, c.head) } else { (c.body, v) };
                        self.change_user_char(
                            t,
                            b,
                            h,
                            long_to_byte(c.heading)?,
                            c.weapon_anim,
                            c.shield_anim,
                            c.casco_anim,
                        );
                    }
                }
                eo::CRIMINALS_KILLED | eo::CITICENS_KILLED => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        // `CiudadanosMatados As Integer = MAXUSERMATADOS (65000)` ⇒ error 6
                        // (R-074).
                        let v = cint(val(&arg1).min(MAXUSERMATADOS))?;
                        let f = &mut self.users[t as usize].faccion;
                        if opcion == eo::CRIMINALS_KILLED {
                            f.renegados_matados = v;
                        } else {
                            f.ciudadanos_matados = v;
                        }
                    }
                }
                eo::LEVEL => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        // D-450: el tope es 60 con `nivel_maximo_60`.
                        let nivel_max = self.nivel_maximo();
                        if val(&arg1) > nivel_max as f64 {
                            arg1 = nivel_max.to_string();
                            self.gma_info(
                                ui,
                                &format!("No puedes tener un nivel superior a {nivel_max}."),
                            );
                        }
                        self.users[t as usize].stats.elv = cbyte(val(&arg1))?;
                        if self.opts.nivel_maximo_60 {
                            // El VB6 no recalcula el ELU; con la opción queda el del nivel nuevo.
                            let elu = self.elu_nivel(self.users[t as usize].stats.elv);
                            let st = &mut self.users[t as usize].stats;
                            st.elu = elu;
                            if st.exp > st.elu as f64 && st.elu > 0 {
                                st.exp = 0.0;
                            }
                        }
                        if self.users[t as usize].stats.elv >= 25 {
                            let gi = self.users[t as usize].guild_index;
                            if gi > 0 && !self.opts.clanes_de_faccion {
                                let al = self.guild_alignment(gi);
                                if al == "Legión oscura" || al == "Armada Real" {
                                    let tn = self.users[t as usize].name.clone();
                                    self.m_echar_miembro_de_clan(-1, &tn)?;
                                    self.send_data(
                                        SendTarget::ToGuildMembers,
                                        gi,
                                        &crate::send::console_msg(
                                            1,
                                            &format!("{tn} deja el clan."),
                                            font::GUILD,
                                        ),
                                    );
                                    self.write_console_msg(
                                        1,
                                        t,
                                        "¡Ya tienes la madurez suficiente como para decidir bajo que estandarte pelearás! Por esta razón, hasta tanto no te enlistes en la Facción bajo la cual tu clan está alineado, estarás excluído del mismo.",
                                        font::GUILD,
                                    );
                                }
                            }
                        }
                    }
                    // Se manda al GM, no al editado, y aunque esté offline (R-075).
                    self.write_update_user_stats(ui)?;
                }
                eo::CLASS => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        let u = ucase(&arg1);
                        match LISTA_CLASES.iter().position(|c| ucase(c) == u) {
                            Some(i) => {
                                self.users[t as usize].clase = (i + 1) as i32;
                                self.enviar_intervalos(t);
                            }
                            None => self.gma_info(ui, "Clase desconocida. Intente nuevamente."),
                        }
                    }
                }
                eo::SKILLS => {
                    let u = ucase(&arg1);
                    match SKILLS_NAMES
                        .iter()
                        .position(|s| ucase(&s.replace(' ', "+")) == u)
                    {
                        None => self.gma_info(ui, "Skill Inexistente!"),
                        Some(i) => {
                            if t <= 0 {
                                self.gma_char_write(
                                    &user_name,
                                    "Skills",
                                    &format!("SK{}", i + 1),
                                    arg2,
                                );
                                self.gma_info(ui, &format!("Charfile Alterado: {user_name}"));
                            } else {
                                // Sin tope de 100 (sólo el de Byte).
                                self.users[t as usize].stats.user_skills[i] = cbyte(val(arg2))?;
                            }
                        }
                    }
                }
                eo::SKILL_POINTS_LEFT => {
                    if t <= 0 {
                        self.gma_char_write(&user_name, "STATS", "SkillPtsLibres", &arg1);
                        self.gma_info(ui, &format!("Charfile Alterado: {user_name}"));
                    } else {
                        self.users[t as usize].stats.skill_pts = cint(val(&arg1))?;
                    }
                }
                eo::SEX => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        arg1 = ucase(&arg1);
                        if arg1 == "MUJER" {
                            self.users[t as usize].genero = gender::MUJER as i32;
                        } else if arg1 == "HOMBRE" {
                            self.users[t as usize].genero = gender::HOMBRE as i32;
                        }
                    }
                }
                eo::RAZA => {
                    if t <= 0 {
                        offline(self);
                    } else {
                        arg1 = ucase(&arg1);
                        // `"Orco"` se compara con el argumento en mayúsculas: nunca coincide
                        // (R-076).
                        let r = match arg1.as_str() {
                            "HUMANO" => Some(race::HUMANO),
                            "ELFO" => Some(race::ELFO),
                            "DROW" => Some(race::DROW),
                            "ENANO" => Some(race::ENANO),
                            "GNOMO" => Some(race::GNOMO),
                            _ => None,
                        };
                        if let Some(r) = r {
                            self.users[t as usize].raza = r as i32;
                        }
                    }
                }
                _ => self.gma_info(ui, "Comando no permitido."),
            }
        }
        let cmd = match opcion {
            eo::GOLD => "ORO ",
            eo::EXPERIENCE => "EXP ",
            eo::BODY => "BODY ",
            eo::HEAD => "HEAD ",
            eo::CRIMINALS_KILLED => "CRI ",
            eo::CITICENS_KILLED => "CIU ",
            eo::LEVEL => "LEVEL ",
            eo::CLASS => "CLASE ",
            eo::SKILLS => "SKILLS ",
            eo::SKILL_POINTS_LEFT => "SKILLSLIBRES ",
            eo::NOBLEZA => "NOB ",
            eo::ASESINO => "ASE ",
            eo::SEX => "SEX ",
            eo::RAZA => "RAZA ",
            _ => "UNKOWN ",
        };
        if valido {
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("/MOD {cmd}{arg1} {arg2} {user_name}"));
        }
        Ok(())
    }

    /// `HandleRequestCharInfo` (Protocol.bas:8185).
    fn gma_request_char_info(&mut self, ui: i16, target_name: &str) -> VbResult<()> {
        let target_name = target_name.replace('+', " ");
        let t = self.name_index(&target_name);
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return Ok(());
        }
        if t <= 0 {
            if !(self.gma_es_dios(&target_name) || self.gma_es_admin(&target_name)) {
                self.gma_info(ui, "Usuario offline, Buscando en Charfile.");
                self.gma_send_user_stats_txt_off(ui, &target_name)?;
            }
        } else if self.gma_priv(t) & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 {
            self.gma_send_user_stats_txt(ui, t)?;
        }
        Ok(())
    }

    /// `HandleRequestCharStats` (Protocol.bas:8249) — `/STAT`.
    fn gma_request_char_stats(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return Ok(());
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/STAT {user_name}"));
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "Usuario offline. Leyendo Charfile... ");
            self.gma_send_user_mini_stats_txt_from_char(ui, user_name)
        } else {
            self.gma_send_user_mini_stats_txt(ui, t)
        }
    }

    /// `HandleRequestCharGold` (Protocol.bas:8308) — `/BAL`.
    fn gma_request_char_gold(&mut self, ui: i16, user_name: &str) {
        let t = self.name_index(user_name);
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/BAL {user_name}"));
        if t <= 0 {
            self.write_console_msg(1, ui, "Usuario offline. Leyendo charfile... ", font::TALK);
            self.gma_send_user_oro_txt_from_char(ui, user_name);
        } else {
            let b = self.users[t as usize].stats.banco;
            self.write_console_msg(
                1,
                ui,
                &format!("El usuario {user_name} tiene {b} en el banco"),
                font::TALK,
            );
        }
    }

    /// `HandleRequestCharInventory` (Protocol.bas:8367) — `/INV`.
    fn gma_request_char_inventory(&mut self, ui: i16, user_name: &str) {
        let t = self.name_index(user_name);
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/INV {user_name}"));
        if t <= 0 {
            self.write_console_msg(
                1,
                ui,
                "Usuario offline. Leyendo del charfile...",
                font::TALK,
            );
            self.gma_send_inv_from_char(ui, user_name, "Inventory", MAX_INVENTORY_SLOTS);
        } else {
            self.gma_send_user_inv_txt(ui, t);
        }
    }

    /// `HandleRequestCharBank` (Protocol.bas:8427) — `/BOV`.
    fn gma_request_char_bank(&mut self, ui: i16, user_name: &str) {
        let t = self.name_index(user_name);
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/BOV {user_name}"));
        if t <= 0 {
            self.write_console_msg(1, ui, "Usuario offline. Leyendo charfile... ", font::TALK);
            self.gma_send_inv_from_char(ui, user_name, "BancoInventory", MAX_BANCOINVENTORY_SLOTS);
        } else {
            self.send_user_boveda_txt(ui, t);
        }
    }

    /// `HandleRequestCharSkills` (Protocol.bas:8487) — `/STATS`.
    fn gma_request_char_skills(&mut self, ui: i16, user_name: &str) {
        let t = self.name_index(user_name);
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/STATS {user_name}"));
        if t <= 0 {
            let user_name = sin_barras(user_name);
            let mut message = String::new();
            for (i, s) in SKILLS_NAMES.iter().enumerate() {
                let v = self.gma_char_get(&user_name, "SKILLS", &format!("SK{}", i + 1));
                message.push_str(&format!("CHAR>{s} = {v}\r\n"));
            }
            let libres = self.gma_char_get(&user_name, "STATS", "SKILLPTSLIBRES");
            self.gma_info(ui, &format!("{message}CHAR> Libres:{libres}"));
        } else {
            self.gma_send_user_skills_txt(ui, t);
        }
    }

    /// `HandleReviveChar` (Protocol.bas:8558).
    fn gma_revive_char(&mut self, ui: i16, user_name: &str) {
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let t = if ucase(user_name) != "YO" {
            self.name_index(user_name)
        } else {
            ui
        };
        if t <= 0 {
            self.gma_info(ui, "Usuario offline.");
            return;
        }
        let n = self.users[ui as usize].name.clone();
        if self.users[t as usize].flags.muerto == 1 {
            self.users[t as usize].flags.muerto = 0;
            self.dar_cuerpo_desnudo(t);
            let u = &self.users[t as usize];
            let (c, oh) = (u.ch, u.orig_char.head);
            self.change_user_char(
                t,
                c.body,
                oh,
                c.heading as u8,
                c.weapon_anim,
                c.shield_anim,
                c.casco_anim,
            );
            if let Err(e) = self.vestir_ranuras(t) {
                tracing::error!("al resucitar: {e}");
            }
            self.gma_info(t, &format!("{n} te ha resucitado."));
        } else {
            self.gma_info(t, &format!("{n} te ha curado."));
        }
        let u = &mut self.users[t as usize];
        u.stats.min_hp = u.stats.max_hp;
        self.write_update_hp(t);
        self.flush_buffer(t);
        self.gma_log_gm(&n, &format!("Resucito a {user_name}"));
    }

    /// `HandleOnlineGM` (Protocol.bas:8641).
    fn gma_online_gm(&mut self, ui: i16) {
        let me = self.gma_priv(ui);
        if me & (pt::USER | pt::CONSEJERO) != 0 {
            return;
        }
        let mut priv_ = pt::CONSEJERO | pt::SEMI_DIOS;
        if me & (pt::DIOS | pt::ADMIN) != 0 {
            priv_ |= pt::DIOS | pt::ADMIN;
        }
        let list: Vec<String> = (1..=self.last_user)
            .map(|i| &self.users[i as usize])
            .filter(|u| u.flags.user_logged && u.flags.privilegios & priv_ != 0)
            .map(|u| u.name.clone())
            .collect();
        if !list.is_empty() {
            let m = format!("{}.", list.join(", "));
            self.gma_info(ui, &m);
        } else {
            self.gma_info(ui, "No hay GMs Online.");
        }
    }

    /// `HandleOnlineMap` (Protocol.bas:8681).
    fn gma_online_map(&mut self, ui: i16, map: i16) {
        let me = self.gma_priv(ui);
        if me & (pt::USER | pt::CONSEJERO) != 0 {
            return;
        }
        let mut priv_ = pt::USER | pt::CONSEJERO | pt::SEMI_DIOS;
        if me & (pt::DIOS | pt::ADMIN) != 0 {
            priv_ += pt::DIOS | pt::ADMIN;
        }
        let list: Vec<String> = (1..=self.last_user)
            .map(|i| &self.users[i as usize])
            .filter(|u| !u.name.is_empty() && u.pos.map == map && u.flags.privilegios & priv_ != 0)
            .map(|u| u.name.clone())
            .collect();
        let m = format!("Usuarios en el mapa: {}", list.join(", "));
        self.gma_info(ui, &m);
    }

    /// `HandleForgive` (Protocol.bas:8721).
    fn gma_forgive(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return Ok(());
        }
        let t = self.name_index(user_name);
        if t > 0 {
            if self.es_newbie(t) {
                self.volver_ciudadano(t)?;
            } else {
                let n = self.users[ui as usize].name.clone();
                self.gma_log_gm(&n, "Intento perdonar un personaje de nivel avanzado.");
                self.gma_info(ui, "Solo se permite perdonar newbies.");
            }
        }
        Ok(())
    }

    /// `HandleKick` (Protocol.bas:8780) — `/ECHAR`.
    fn gma_kick(&mut self, ui: i16, user_name: &str) {
        let rank = pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO;
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return;
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "El usuario no esta online.");
        } else if self.gma_priv(t) & rank > self.gma_priv(ui) & rank {
            self.gma_info(
                ui,
                "No podes echar a alguien con jerarquia mayor a la tuya.",
            );
        } else {
            let n = self.users[ui as usize].name.clone();
            self.send_data(
                SendTarget::ToAll,
                0,
                &crate::send::console_msg(1, &format!("{n} echo a {user_name}."), font::INFO),
            );
            self.close_socket(t, true);
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("Echo a {user_name}"));
        }
    }

    /// `HandleExecute` (Protocol.bas:8845). Un GM puede ejecutarse a sí mismo (R-080).
    fn gma_execute(&mut self, ui: i16, user_name: &str) {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return;
        }
        let t = self.name_index(user_name);
        if t > 0 {
            if self.gma_priv(t) & pt::USER == 0 && t != ui {
                self.gma_info(ui, "Estás loco?? como vas a piñatear un gm!!!! :@");
            } else {
                self.user_die(t);
                let n = self.users[ui as usize].name.clone();
                self.send_data(
                    SendTarget::ToAll,
                    0,
                    &crate::send::console_msg(
                        1,
                        &format!("{n} ha ejecutado a {user_name}"),
                        font::EJECUCION,
                    ),
                );
                self.gma_log_gm(&n, &format!(" ejecuto a {user_name}"));
            }
        } else {
            self.gma_info(ui, "No está online");
        }
    }

    /// `HandleUnbanChar` (Protocol.bas:8958).
    fn gma_unban_char(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return Ok(());
        }
        let user_name = sin_barras(user_name);
        if !self.gma_char_existe(&user_name) {
            self.gma_info(ui, "Charfile inexistente (no use +)");
        } else if val(&self.gma_char_get(&user_name, "FLAGS", "Ban")) == 1.0 {
            self.gma_unban(&user_name);
            let n = self.users[ui as usize].name.clone();
            let pena = format!("{}: UNBAN. {}", lcase(&n), self.fecha_hora());
            self.gma_agregar_pena(&user_name, &pena)?;
            self.gma_log_gm(&n, &format!("/UNBAN a {user_name}"));
            self.gma_info(ui, &format!("{user_name} unbanned."));
        } else {
            self.gma_info(
                ui,
                &format!("{user_name} no esta baneado. Imposible unbanear"),
            );
        }
        Ok(())
    }

    /// `HandleNPCFollow` (Protocol.bas:9031).
    fn gma_npc_follow(&mut self, ui: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO) != 0 {
            return Ok(());
        }
        let t = self.users[ui as usize].flags.target_npc;
        if t > 0 {
            let n = self.users[ui as usize].name.clone();
            self.gma_do_follow(t, &n)?;
            let npc = &mut self.npcs[t as usize];
            npc.flags.inmovilizado = 0;
            npc.flags.paralizado = 0;
            npc.contadores.paralisis = 0;
        }
        Ok(())
    }

    /// `HandleSummonChar` (Protocol.bas:9057) — `/SUM`.
    fn gma_summon_char(&mut self, ui: i16, user_name: &str) -> VbResult<()> {
        let me = self.gma_priv(ui);
        if me & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return Ok(());
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "El jugador no esta online.");
        } else if me & (pt::DIOS | pt::ADMIN) != 0
            || self.gma_priv(t) & (pt::CONSEJERO | pt::USER) != 0
        {
            let n = self.users[ui as usize].name.clone();
            self.gma_info(t, &format!("{n} te ha trasportado."));
            let p = self.users[ui as usize].pos;
            let (mut x, mut y) = (p.x, p.y + 1);
            self.gma_find_legal_pos(t, p.map, &mut x, &mut y)?;
            self.warp_user_char(t, p.map, x, y, true)?;
            let p = self.users[ui as usize].pos;
            self.gma_log_gm(
                &n,
                &format!("/SUM {user_name} Map:{} X:{} Y:{}", p.map, p.x, p.y),
            );
        } else {
            self.gma_info(ui, "No puedes invocar a dioses y admins.");
        }
        Ok(())
    }

    /// `HandleSpawnCreature` (Protocol.bas:9146). El `LogGM` lee `SpawnList(npc)` aunque
    /// el índice sea inválido (error 9 fuera de `0 To N`, R-081).
    fn gma_spawn_creature(&mut self, ui: i16, npc: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            return Ok(());
        }
        let ub = self.data.spawn_list.len() as i32 - 1;
        if npc > 0 && (npc as i32) <= ub {
            let ni = self.data.spawn_list[npc as usize].npc_index;
            let pos: WorldPos = self.users[ui as usize].pos;
            self.spawn_npc(ni, pos, true, false)?;
        }
        if npc < 0 || npc as i32 > ub {
            return Err(VbError::SubscriptOutOfRange);
        }
        let nn = self.data.spawn_list[npc as usize].npc_name.clone();
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("Sumoneo {nn}"));
        Ok(())
    }

    /// `HandleNickToIP` (Protocol.bas:9328).
    fn gma_nick_to_ip(&mut self, ui: i16, user_name: &str) {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return;
        }
        let t = self.name_index(user_name);
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("NICK2IP Solicito la IP de {user_name}"));
        let priv_ = if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN) != 0 {
            pt::USER | pt::CONSEJERO | pt::SEMI_DIOS | pt::DIOS | pt::ADMIN
        } else {
            pt::USER
        };
        if t > 0 {
            if self.gma_priv(t) & priv_ != 0 {
                let ip = self.users[t as usize].ip.clone();
                self.gma_info(ui, &format!("El ip de {user_name} es {ip}"));
                let lista = self.gma_lista_ip(&ip, priv_);
                self.gma_info(ui, &format!("Los personajes con ip {ip} son: {lista}"));
            }
        } else {
            self.gma_info(ui, "No hay ningun personaje con ese nick");
        }
    }

    /// `HandleIPToNick` (Protocol.bas:9409).
    fn gma_ip_to_nick(&mut self, ui: i16, ip: [u8; 4]) {
        let ip = format!("{}.{}.{}.{}", ip[0], ip[1], ip[2], ip[3]);
        let me = self.gma_priv(ui);
        if me & (pt::USER | pt::CONSEJERO | pt::ROLE_MASTER) != 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("IP2NICK Solicito los Nicks de IP {ip}"));
        let priv_ = if me & (pt::DIOS | pt::ADMIN) != 0 {
            pt::USER | pt::CONSEJERO | pt::SEMI_DIOS | pt::DIOS | pt::ADMIN
        } else {
            pt::USER
        };
        let lista = self.gma_lista_ip(&ip, priv_);
        self.gma_info(ui, &format!("Los personajes con ip {ip} son: {lista}"));
    }

    /// `HandleGuildOnlineMembers` (Protocol.bas:9464).
    fn gma_guild_online_members(&mut self, ui: i16, guild_name: String) {
        let mut guild_name = guild_name.replace('+', " ");
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) {
            return;
        }
        let gi = self.guild_index(&mut guild_name);
        if gi > 0 {
            let l = self.m_lista_de_miembros_online(ui, gi);
            self.write_console_msg(
                1,
                ui,
                &format!("Clan {}: {l}", ucase(&guild_name)),
                font::GUILDMSG,
            );
        }
    }

    /// `HandleTeleportCreate` (Protocol.bas:9523) — `/CT`.
    fn gma_teleport_create(&mut self, ui: i16, mapa: i16, x: u8, y: u8) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 {
            return Ok(());
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, &format!("/CT {mapa},{x},{y}"));
        let (x, y) = (x as i16, y as i16);
        if !self.mapa_valido(mapa) || !self.in_map_bounds(mapa, x, y) {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        let origen = *self.tile(p.map, p.x, p.y - 1)?;
        if origen.obj_info.obj_index > 0 || origen.tile_exit.map > 0 {
            return Ok(());
        }
        let destino = *self.tile(mapa, x, y)?;
        if destino.obj_info.obj_index > 0 {
            self.gma_info(ui, "Hay un objeto en el piso en ese lugar");
            return Ok(());
        }
        if destino.tile_exit.map > 0 {
            self.gma_info(
                ui,
                "No puedes crear un teleport que apunte a la entrada de otro.",
            );
            return Ok(());
        }
        let et = crate::inv::Obj {
            obj_index: OBJ_TELEPORT_GM,
            amount: 1,
        };
        self.make_obj(et, p.map, p.x, p.y - 1)?;
        let t = self.tile_mut(p.map, p.x, p.y - 1)?;
        t.tile_exit.map = mapa;
        t.tile_exit.x = x;
        t.tile_exit.y = y;
        Ok(())
    }

    /// `HandleTeleportDestroy` (Protocol.bas:9588) — `/DT`.
    fn gma_teleport_destroy(&mut self, ui: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 {
            return Ok(());
        }
        let f = &self.users[ui as usize].flags;
        let mapa = f.target_map;
        // `X As Byte = .flags.TargetX`.
        let x = long_to_byte(f.target_x as i32)? as i16;
        let y = long_to_byte(f.target_y as i32)? as i16;
        if !self.in_map_bounds(mapa, x, y) {
            return Ok(());
        }
        let t = *self.tile(mapa, x, y)?;
        if t.obj_info.obj_index == 0 {
            return Ok(());
        }
        if self.obj(t.obj_info.obj_index)?.obj_type == ot::OT_TELEPORT && t.tile_exit.map > 0 {
            let n = self.users[ui as usize].name.clone();
            self.gma_log_gm(&n, &format!("/DT: {mapa},{x},{y}"));
            self.erase_obj(t.obj_info.amount, mapa, x, y)?;
            let e = t.tile_exit;
            if self.tile(e.map, e.x, e.y)?.obj_info.obj_index == OBJ_TELEPORT_DESTINO {
                self.erase_obj(1, e.map, e.x, e.y)?;
            }
            let t = self.tile_mut(mapa, x, y)?;
            t.tile_exit.map = 0;
            t.tile_exit.x = 0;
            t.tile_exit.y = 0;
        }
        Ok(())
    }

    /// `HandleRainToggle` (Protocol.bas:9636) — `/TRUENO`, `/LLUVIA2`, `/LLUVIA`.
    fn gma_rain_toggle(&mut self, ui: i16, trueno: u8) {
        if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO) != 0 {
            return;
        }
        let n = self.users[ui as usize].name.clone();
        let trueno_wave = |w: &mut Self| {
            let x = w.rng.random_number(1, 100);
            let y = w.rng.random_number(1, 100);
            w.send_data(
                SendTarget::ToAll,
                0,
                &ServerPacket::PlayWave {
                    wave: 105,
                    x: to_u8(x),
                    y: to_u8(y),
                },
            );
        };
        match trueno {
            1 => {
                self.gma_log_gm(&n, "/TRUENO");
                trueno_wave(self);
            }
            2 => {
                self.gma_log_gm(&n, "/LLUVIA2");
                self.lloviendo = !self.lloviendo;
                self.send_data(SendTarget::ToAll, 0, &ServerPacket::RainToggle);
                if self.lloviendo {
                    trueno_wave(self);
                }
            }
            _ => {
                self.gma_log_gm(&n, "/LLUVIA");
                self.lloviendo = !self.lloviendo;
                self.send_data(SendTarget::ToAll, 0, &ServerPacket::RainToggle);
            }
        }
    }

    /// `HanldeForceMIDIToMap` (Protocol.bas:9734). Con `midiID = 0` usa la música del mapa
    /// del GM, no la del mapa destino (R-082).
    fn gma_force_midi(&mut self, ui: i16, midi_id: u8, mapa: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) == 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        let mapa = if self.in_map_bounds(mapa, 50, 50) {
            mapa
        } else {
            p.map
        };
        let midi = if midi_id == 0 {
            // `PrepareMessagePlayMidi(ByVal midi As Byte)` con un String: `CByte(Music)`.
            cbyte_str(&self.map_info(p.map)?.music)?
        } else {
            midi_id
        };
        self.send_data(
            SendTarget::ToMap,
            mapa,
            &ServerPacket::PlayMidi { midi, loops: -1 },
        );
        Ok(())
    }

    /// `HandleForceWAVEToMap` (Protocol.bas:9778).
    fn gma_force_wave(&mut self, ui: i16, wave: u8, mapa: i16, x: u8, y: u8) {
        if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) == 0 {
            return;
        }
        let (mut mapa, mut x, mut y) = (mapa, x, y);
        if !self.in_map_bounds(mapa, x as i16, y as i16) {
            let p = self.users[ui as usize].pos;
            mapa = p.map;
            x = to_u8(p.x as i32);
            y = to_u8(p.y as i32);
        }
        self.send_data(
            SendTarget::ToMap,
            mapa,
            &ServerPacket::PlayWave { wave, x, y },
        );
    }

    /// `HandleRoyalArmyMessage`/`ChaosLegionMessage`/`CitizenMessage`/`CriminalMessage`
    /// (Protocol.bas:9823-10018).
    fn gma_faccion_msg(&mut self, ui: i16, target: SendTarget, prefijo: &str, message: &str) {
        if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) != 0 {
            self.send_data(
                target,
                0,
                &crate::send::console_msg(1, &format!("{prefijo}{message}"), font::TALK),
            );
        }
    }

    /// `HandleTalkAsNPC` (Protocol.bas:10019).
    fn gma_talk_as_npc(&mut self, ui: i16, message: &str) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) == 0 {
            return Ok(());
        }
        let t = self.users[ui as usize].flags.target_npc;
        if t > 0 {
            let ci = self.npc(t as i32)?.ch.char_index;
            self.send_data(
                SendTarget::ToNPCArea,
                t,
                &chat_over_head(message, ci, VB_WHITE),
            );
        } else {
            self.gma_info(
                ui,
                "Debes seleccionar el NPC por el que quieres hablar antes de usar este comando",
            );
        }
        Ok(())
    }

    /// `HandleDestroyAllItemsInArea` (Protocol.bas:10073) — `/MASSDEST`.
    fn gma_destroy_all_items_in_area(&mut self, ui: i16) -> VbResult<()> {
        if self.gma_priv(ui) & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 {
            return Ok(());
        }
        let p = self.users[ui as usize].pos;
        let (bx, by) = (self.borders.min_x, self.borders.min_y);
        for y in p.y - by + 1..=p.y + by - 1 {
            for x in p.x - bx + 1..=p.x + bx - 1 {
                if x > 0 && y > 0 && x < 101 && y < 101 {
                    let oi = self.tile(p.map, x, y)?.obj_info.obj_index;
                    if oi > 0 && self.gma_item_no_es_de_mapa(oi)? {
                        self.erase_obj(crate::consts::MAX_INVENTORY_OBJS, p.map, x, y)?;
                    }
                }
            }
        }
        let n = self.users[ui as usize].name.clone();
        self.gma_log_gm(&n, "/MASSDEST");
        Ok(())
    }

    /// `HandleAcceptRoyalCouncilMember` (Protocol.bas:10109) /
    /// `HandleAcceptChaosCouncilMember` (Protocol.bas:10171).
    fn gma_accept_council(&mut self, ui: i16, user_name: &str, real: bool) -> VbResult<()> {
        if !self.gma_no_rm_y(ui, pt::ADMIN | pt::DIOS) {
            return Ok(());
        }
        let t = self.name_index(user_name);
        if t <= 0 {
            self.gma_info(ui, "Usuario offline");
            return Ok(());
        }
        let (m, quitar, poner) = if real {
            (
                format!("{user_name} fue aceptado en el honorable Consejo Real de Banderbill."),
                pt::CHAOS_COUNCIL,
                pt::ROYAL_COUNCIL,
            )
        } else {
            (
                format!("{user_name} fue aceptado en el Concilio de las Sombras."),
                pt::ROYAL_COUNCIL,
                pt::CHAOS_COUNCIL,
            )
        };
        self.send_data(
            SendTarget::ToAll,
            0,
            &crate::send::console_msg(1, &m, font::CONSEJO),
        );
        let f = &mut self.users[t as usize].flags;
        if f.privilegios & quitar != 0 {
            f.privilegios -= quitar;
        }
        if f.privilegios & poner == 0 {
            f.privilegios += poner;
        }
        let p = self.users[t as usize].pos;
        self.warp_user_char(t, p.map, p.x, p.y, false)
    }
}

/// `ListaClases(i)` con el índice convertido a `Long` (error 9 fuera de `1 To NUMCLASES`).
fn lista_clases(i: f64) -> VbResult<&'static str> {
    let i = clng(i)?;
    if i >= 1 && i <= NUMCLASES as i32 {
        Ok(LISTA_CLASES[(i - 1) as usize])
    } else {
        Err(VbError::SubscriptOutOfRange)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn read_field_long_conserva_valor_anterior() {
        // Modulo_UsUaRiOs.bas:913 con On Error Resume Next.
        assert_eq!(read_field_long(7, 1, "12-3"), 12);
        assert_eq!(read_field_long(7, 1, ""), 7);
    }

    #[test]
    fn lista_clases_fuera_de_rango() {
        assert!(lista_clases(0.0).is_err());
        assert_eq!(lista_clases(1.0).unwrap(), LISTA_CLASES[0]);
    }
}
