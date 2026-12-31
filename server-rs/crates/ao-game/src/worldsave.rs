//! Rutinas periódicas de `frmMain` que no son el GameTimer:
//! `AutoSave_Timer` (cada minuto), `tPiqueteC_Timer` (6 s), `FX_Timer` (4 s),
//! `KillLog_Timer` (cada minuto) y lo que llaman: `DoBackUp`/`WorldSave`/
//! `GrabarMapa`/`BackUPnPc` (FileIO.bas, Admin.bas), `ReSpawnOrigPosNpcs`,
//! `PurgarPenas`, `Encarcelar`, `CheckIdleUser` y
//! `SoundMapInfo.ReproducirSonidosDeMapas` (clsMapSoundManager.cls:98).
//!
//! Todo lo que el VB6 escribe en `App.Path`/`DatPath` va al directorio de
//! guardado (`paths.save`), nunca a `Servidor/` (D-029).

use crate::send::{font, SendTarget};
use crate::world::World;
use ao_data::consts::obj_type;
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;
use vb6compat::ini::write_var;
use vb6compat::{VbError, VbResult};

/// `Prision` (General.bas:204-208).
pub const PRISION: WorldPos = WorldPos {
    map: 47,
    x: 50,
    y: 30,
};
/// `Libertad` (General.bas:205-210).
pub const LIBERTAD: WorldPos = WorldPos {
    map: 34,
    x: 41,
    y: 87,
};
/// `TIEMPO_CARCEL_PIQUETE` (Declares.bas:180), en minutos.
pub const TIEMPO_CARCEL_PIQUETE: i32 = 10;
/// `Guardias` (Declares.bas:268): número de NPC del guardia.
pub const GUARDIAS: i16 = 6;
/// `trigger ANTIPIQUETE`.
const ANTIPIQUETE: i32 = ao_data::consts::trigger::ANTIPIQUETE as i32;

/// Variables `Static` de `AutoSave_Timer` (frmMain.frm:366).
#[derive(Debug, Clone, Copy, Default)]
pub struct AutoSaveState {
    pub minutos: i32,
    pub minutos_last_clean: i32,
}

impl World {
    fn console_all(&mut self, msg: &str, font_index: u8) {
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                chat: msg.into(),
                console: 1,
                font_index,
            },
        );
    }

    /// `ReSpawnOrigPosNpcs` (Admin.bas:107). `On Error Resume Next`.
    pub fn respawn_orig_pos_npcs(&mut self) {
        let mut i: i16 = 1;
        while i <= self.last_npc {
            let n = &self.npcs[i as usize];
            if n.flags.npc_active
                && self.in_map_bounds(n.orig.map, n.orig.x, n.orig.y)
                && n.numero == GUARDIAS
            {
                let mi_npc = n.clone();
                self.quitar_npc(i);
                let _ = self.respawn_npc(&mi_npc);
            }
            i += 1;
        }
    }

    /// `GrabarMapa` (FileIO.bas:448). `On Error Resume Next`: los errores de
    /// archivo se ignoran. Borra las fogatas del mapa en memoria (sin avisar a
    /// los clientes), como el original.
    pub fn grabar_mapa(&mut self, map: i16, mapfile: &str) {
        self.cerrar_portales_del_mapa(map); // D-250: la salida del portal no se guarda.
        let base = self.paths.save(mapfile);
        if let Some(d) = base.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let ruta = |ext: &str| {
            let mut p = base.clone().into_os_string();
            p.push(ext);
            std::path::PathBuf::from(p)
        };
        let mut m: Vec<u8> = Vec::with_capacity(2 + 263 + 8 + 100 * 100 * 3);
        let mut inf: Vec<u8> = Vec::with_capacity(10 + 100 * 100);
        let Ok(info) = self.map_info(map) else {
            return;
        };
        m.extend_from_slice(&info.map_version.to_le_bytes());
        // `MiCabecera` nunca se carga con mapas .csm: String*255 con Chr(0) + 2 Long en 0.
        m.extend_from_slice(&[0u8; 263]);
        m.extend_from_slice(&[0u8; 8]);
        inf.extend_from_slice(&[0u8; 10]);
        for y in 1..=100i16 {
            for x in 1..=100i16 {
                let Ok(t) = self.tile(map, x, y) else {
                    continue;
                };
                let t = *t;
                let mut by = 0u8;
                if t.blocked != 0 {
                    by |= 1;
                }
                if t.graphic[1] != 0 {
                    by |= 2;
                }
                if t.graphic[2] != 0 {
                    by |= 4;
                }
                if t.graphic[3] != 0 {
                    by |= 8;
                }
                if t.trigger != 0 {
                    by |= 16;
                }
                m.push(by);
                m.extend_from_slice(&t.graphic[0].to_le_bytes());
                for g in &t.graphic[1..4] {
                    if *g != 0 {
                        m.extend_from_slice(&g.to_le_bytes());
                    }
                }
                if t.trigger != 0 {
                    m.extend_from_slice(&(t.trigger as i16).to_le_bytes());
                }

                let mut obj = t.obj_info;
                if obj.obj_index > 0
                    && self.obj(obj.obj_index).map(|o| o.obj_type) == Ok(obj_type::OT_FUEGO)
                {
                    if let Ok(tm) = self.tile_mut(map, x, y) {
                        tm.obj_info.obj_index = 0;
                        tm.obj_info.amount = 0;
                    }
                    obj.obj_index = 0;
                    obj.amount = 0;
                }
                let mut by = 0u8;
                if t.tile_exit.map != 0 {
                    by |= 1;
                }
                if t.npc_index != 0 {
                    by |= 2;
                }
                if obj.obj_index != 0 {
                    by |= 4;
                }
                inf.push(by);
                if t.tile_exit.map != 0 {
                    inf.extend_from_slice(&t.tile_exit.map.to_le_bytes());
                    inf.extend_from_slice(&t.tile_exit.x.to_le_bytes());
                    inf.extend_from_slice(&t.tile_exit.y.to_le_bytes());
                }
                if t.npc_index != 0 {
                    let num = self
                        .npcs
                        .get(t.npc_index as usize)
                        .map(|n| n.numero)
                        .unwrap_or(0);
                    inf.extend_from_slice(&num.to_le_bytes());
                }
                if obj.obj_index != 0 {
                    inf.extend_from_slice(&obj.obj_index.to_le_bytes());
                    inf.extend_from_slice(&obj.amount.to_le_bytes());
                }
            }
        }
        let _ = std::fs::write(ruta(".Map"), &m);
        let _ = std::fs::write(ruta(".Inf"), &inf);

        let info = match self.map_info(map) {
            Ok(i) => i.clone(),
            Err(_) => return,
        };
        let dat = ruta(".dat");
        let sec_m = format!("Mapa{map}");
        let sec_l = format!("mapa{map}");
        let w = |sec: &str, k: &str, v: String| {
            let _ = write_var(&dat, sec, k, Some(&v));
        };
        w(&sec_m, "Name", info.name.clone());
        w(&sec_m, "MusicNum", info.music.clone());
        w(&sec_l, "MagiaSinefecto", info.magia_sin_efecto.to_string());
        w(&sec_l, "InviSinEfecto", info.invi_sin_efecto.to_string());
        w(&sec_l, "ResuSinEfecto", info.resu_sin_efecto.to_string());
        w(
            &sec_m,
            "StartPos",
            format!(
                "{}-{}-{}",
                info.start_pos.map, info.start_pos.x, info.start_pos.y
            ),
        );
        w(&sec_m, "Terreno", info.terreno.clone());
        w(&sec_m, "Zona", info.zona.clone());
        w(&sec_m, "Restringir", info.restringir.clone());
        // `str(BackUp)`: número con espacio inicial.
        w(&sec_m, "BackUp", format!(" {}", info.backup));
        w(&sec_m, "Pk", if info.pk { "0" } else { "1" }.into());
    }

    /// `BackUPnPc` (FileIO.bas:1926): agrega el NPC a `Dat\bkNPCs.dat`.
    pub fn backup_npc(&self, ni: i16) {
        let n = &self.npcs[ni as usize];
        let file = self.paths.save("Dat\\bkNPCs.dat");
        if let Some(d) = file.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let mut p = vb6compat::ini::ProfileFile::load(&file);
        let s = format!("NPC{}", n.numero);
        let mut set = |k: &str, v: String| p.set(&s, k, Some(&v));
        set("Name", n.name.clone());
        set("Desc", n.desc.clone());
        set("Head", n.ch.head.to_string());
        set("Body", n.ch.body.to_string());
        set("Heading", n.ch.heading.to_string());
        set("Movement", n.movement.to_string());
        set("Attackable", n.attackable.to_string());
        set("Comercia", n.comercia.to_string());
        set("TipoItems", n.tipo_items.to_string());
        set("Hostil", n.hostile.to_string());
        set("GiveEXP", n.give_exp.to_string());
        set("GiveGLD", n.give_gld.to_string());
        set("Hostil", n.hostile.to_string());
        set("InvReSpawn", n.inv_respawn.to_string());
        set("NpcType", n.npc_type.to_string());
        set("Alineacion", n.stats.alineacion.to_string());
        set("DEF", n.stats.def.to_string());
        set("MaxHit", n.stats.max_hit.to_string());
        set("MaxHp", n.stats.max_hp.to_string());
        set("MinHit", n.stats.min_hit.to_string());
        set("MinHp", n.stats.min_hp.to_string());
        set("ReSpawn", n.flags.respawn.to_string());
        set("BackUp", n.flags.backup.to_string());
        set("Domable", n.flags.domable.to_string());
        set("NroItems", n.invent.nro_items.to_string());
        if n.invent.nro_items > 0 {
            // D-441: las casillas en uso (25 como el VB6, o 50 en una tienda grande).
            for i in 1..=n.invent.capacidad as usize {
                let o = n.invent.object.get(i - 1).copied().unwrap_or_default();
                // D-080: conserva la probabilidad propia (el VB6 lee sólo dos campos).
                let v = if self.opts.drop_probabilidad_por_objeto && o.prob_tirar != 9 {
                    format!("{}-{}-{}", o.obj_index, o.amount, o.prob_tirar)
                } else {
                    format!("{}-{}", o.obj_index, o.amount)
                };
                set(&format!("Obj{i}"), v);
            }
        }
        let _ = p.save(&file);
    }

    /// `WorldSave` (Admin.bas:125). `On Error Resume Next`.
    pub fn world_save(&mut self) {
        self.console_all("Servidor> Iniciando WorldSave", font::SERVER);
        self.respawn_orig_pos_npcs();
        for m in 1..=self.num_maps() {
            if self.map_info(m).map(|i| i.backup == 1).unwrap_or(false) {
                self.grabar_mapa(m, &format!("WorldBackUp\\Mapa{m}"));
            }
        }
        // ⚠ Borra `bkNpc.dat` pero escribe `bkNPCs.dat`, que nunca se limpia (R-065).
        let _ = std::fs::remove_file(self.paths.save("Dat\\bkNpc.dat"));
        let mut i: i16 = 1;
        while i <= self.last_npc {
            if self.npcs[i as usize].flags.backup == 1 {
                self.backup_npc(i);
            }
            i += 1;
        }
        self.console_all("Servidor> WorldSave ha concluído", font::SERVER);
    }

    /// `DoBackUp` (FileIO.bas:404).
    pub fn do_backup(&mut self) {
        self.haciendo_bk = true;
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.limpiar_mundo();
        self.world_save();
        if self.opts.clanes_con_roles {
            if let Err(e) = self.clanes_por_ausencia() {
                self.log_error(&format!("clanes_por_ausencia: {e}"));
            }
        } else {
            self.v_rutina_elecciones();
        }
        // `ResetCentinelaInfo`.
        self.reset_centinela_info();
        self.send_data(SendTarget::ToAll, 0, &ServerPacket::PauseToggle);
        self.haciendo_bk = false;
        let linea = self.fecha_hora();
        self.append_log("BackUps.log", &[linea]);
    }

    /// `PurgarPenas` (Admin.bas:184).
    pub fn purgar_penas(&mut self) -> VbResult<()> {
        let mut i: i16 = 1;
        while i <= self.last_user {
            let u = &mut self.users[i as usize];
            if u.flags.user_logged && u.counters.pena > 0 {
                u.counters.pena -= 1;
                if u.counters.pena < 1 {
                    u.counters.pena = 0;
                    self.warp_user_char(i, LIBERTAD.map, LIBERTAD.x, LIBERTAD.y, true)?;
                    self.write_console_msg(1, i, "Has sido liberado!", font::INFO);
                    self.flush_buffer(i);
                }
            }
            i += 1;
        }
        Ok(())
    }

    /// `Encarcelar` (Admin.bas:205).
    pub fn encarcelar(&mut self, ui: i16, minutos: i32, gm_name: &str) -> VbResult<()> {
        // D-648: el que estaba en una sala deja la pelea (gana el rival) y no puede volver con /SALIRDEATH ni /SALIRDUELO.
        let en_reto = self.rival_en_reto(ui).is_some();
        self.reto_abandono(ui);
        self.torneo_dejar(ui, "fue a la cárcel");
        let f = &mut self.users[ui as usize].flags;
        (f.en_duelo, f.en_death) = (0, 0);
        self.users[ui as usize].counters.pena = minutos;
        self.warp_user_char(ui, PRISION.map, PRISION.x, PRISION.y, true)?;
        let msg = if gm_name.is_empty() {
            format!("Has sido encarcelado, deberas permanecer en la carcel {minutos} minutos.")
        } else {
            format!(
                "{gm_name} te ha encarcelado, deberas permanecer en la carcel {minutos} minutos."
            )
        };
        self.write_console_msg(1, ui, &msg, font::INFO);
        if en_reto {
            self.guardar_ahora(ui); // D-645: perdió la apuesta y el que ganó ya se guardó.
        }
        Ok(())
    }

    /// `CheckIdleUser` (frmMain.frm:313).
    pub fn check_idle_user(&mut self) {
        for i in 1..=self.max_users {
            let u = &mut self.users[i as usize];
            if u.conn_id != -1 && u.flags.user_logged {
                u.counters.idle_count += 1;
                if u.counters.idle_count >= 5 {
                    self.write_show_message_box(
                        i,
                        "Demasiado tiempo inactivo. Has sido desconectado..",
                    );
                    let dest = self.users[i as usize].com_usu.dest_usu;
                    if dest > 0 {
                        let d = &self.users[dest as usize];
                        if d.flags.user_logged && d.com_usu.dest_usu == i {
                            self.write_console_msg(
                                1,
                                dest,
                                "Comercio cancelado por el otro usuario.",
                                font::TALK,
                            );
                            self.fin_comerciar_usu(dest);
                            self.flush_buffer(dest);
                        }
                        self.fin_comerciar_usu(i);
                    }
                    self.cerrar_usuario(i);
                }
            }
        }
    }

    /// `AutoSave_Timer` (frmMain.frm:366), cada 60 s. `On Error GoTo` con
    /// `Resume Next`: los errores se registran y se sigue.
    pub fn auto_save_timer(&mut self) {
        let st = &mut self.auto_save;
        st.minutos += 1;
        let minutos = st.minutos;
        // `ModAreas.AreasOptimizacion`: sólo dimensiona arrays (D-035).
        if let Err(e) = self.pasar_minuto_centinela() {
            self.log_error(&format!("Error en TimerAutoSave {}: {}", e.number(), e));
        }
        let ws = self.data.server_ini.intervalos.minutos_ws;
        if minutos == ws - 1 {
            self.console_all("Worldsave en 1 minuto ...", font::VENENO);
        }
        if minutos >= ws {
            self.do_backup();
            // `aClon.VaciarColeccion`: anti-clones de IPs, sin estado propio aquí.
            self.auto_save.minutos = 0;
        }
        if self.auto_save.minutos_last_clean >= 15 {
            self.auto_save.minutos_last_clean = 0;
            self.respawn_orig_pos_npcs();
            self.limpiar_mundo();
        } else {
            self.auto_save.minutos_last_clean += 1;
        }
        if let Err(e) = self.purgar_penas() {
            tracing::error!("Error en TimerAutoSave {}: {e}", e.number());
        }
        self.check_idle_user();
        let n = self.num_users;
        let p = self.paths.save("logs\\numusers.log");
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(p, format!("{n}\r\n"));
    }

    /// `KillLog_Timer` (frmMain.frm:698), cada 60 s.
    pub fn kill_log_timer(&mut self) {
        for f in [
            "connect.log",
            "haciendo.log",
            "stats.log",
            "Asesinatos.log",
            "HackAttemps.log",
        ] {
            let _ = std::fs::remove_file(self.paths.save(&format!("logs\\{f}")));
        }
        if !self.paths.save("logs\\nokillwsapi.txt").exists() {
            let _ = std::fs::remove_file(self.paths.save("logs\\wsapi.log"));
        }
    }

    /// `tPiqueteC_Timer` (frmMain.frm:891), cada 6 s.
    pub fn piquete_timer(&mut self) {
        let r = (|| -> VbResult<()> {
            let mut i: i16 = 1;
            while i <= self.last_user {
                if self.users[i as usize].flags.user_logged {
                    let p = self.users[i as usize].pos;
                    if self.tile(p.map, p.x, p.y)?.trigger == ANTIPIQUETE {
                        self.users[i as usize].counters.piquete_c += 1;
                        self.write_console_msg(
                            1,
                            i,
                            "¡¡¡Estás obstruyendo la vía pública, muévete o serás encarcelado!!!",
                            font::INFO,
                        );
                        if self.users[i as usize].counters.piquete_c > 23 {
                            self.users[i as usize].counters.piquete_c = 0;
                            self.encarcelar(i, TIEMPO_CARCEL_PIQUETE, "")?;
                        }
                    } else {
                        self.users[i as usize].counters.piquete_c = 0;
                    }
                    let gi = self.users[i as usize].guild_index;
                    if gi > 0 {
                        let (permanece, nueva_a, nuevo_l) = self.m_validar_permanencia(i, true)?;
                        if !permanece {
                            self.write_console_msg(
                                1,
                                i,
                                if self.opts.clanes_con_roles {
                                    "Tu facción no puede estar en ese clan: quedaste afuera."
                                } else {
                                    "Has sido expulsado del clan. ¡El clan ha sumado un punto de antifacción!"
                                },
                                font::GUILD,
                            );
                        }
                        if nueva_a {
                            self.send_guild_console(
                                gi,
                                "¡El clan ha pasado a tener alineación neutral!".into(),
                            );
                            self.log_clanes("El clan cambio de alineacion!");
                        }
                        if nuevo_l {
                            self.send_guild_console(gi, "¡El clan tiene un nuevo líder!".into());
                            self.log_clanes("El clan tiene nuevo lider!");
                        }
                    }
                    self.flush_buffer(i);
                }
                i += 1;
            }
            Ok(())
        })();
        if let Err(e) = r {
            tracing::error!("Error en tPiqueteC_Timer {}: {e}", e.number());
        }
    }

    /// `FX_Timer` → `SonidosMapas.ReproducirSonidosDeMapas`
    /// (clsMapSoundManager.cls:98), cada 4 s. Errores ⇒ se ignoran.
    pub fn fx_timer(&mut self) {
        let _ = self.reproducir_sonidos_de_mapas();
    }

    fn reproducir_sonidos_de_mapas(&mut self) -> VbResult<()> {
        let pos_x = self.rng.random_number(1, 100);
        let pos_y = self.rng.random_number(1, 100);
        let n = self.data.map_sounds.len();
        for i in 0..n {
            let cant = self.data.map_sounds[i].cantidad;
            if cant > 0 {
                let s = self.rng.random_number(1, cant as i32) as usize;
                let m = &self.data.map_sounds[i];
                let prob = *m
                    .probabilidad
                    .get(s - 1)
                    .ok_or(VbError::SubscriptOutOfRange)?;
                if (self.rng.random_number(1, 100) as f32) <= prob {
                    let flags = m.flags[s - 1];
                    // `flags Xor Lluvia` / `flags Xor ninguna`: suena si el Xor ≠ 0 (R-065).
                    let suena = if self.lloviendo {
                        flags ^ 1 != 0
                    } else {
                        flags != 0
                    };
                    if suena {
                        let wave = vb6compat::num::long_to_byte(m.sound_index[s - 1] as i32)?;
                        self.send_data(
                            SendTarget::ToMap,
                            (i + 1) as i16,
                            &ServerPacket::PlayWave {
                                wave,
                                x: pos_x as u8,
                                y: pos_y as u8,
                            },
                        );
                    }
                }
            }
        }
        Ok(())
    }

    /// Al apagar (D-039): los usuarios que siguen logueados sin conexión (cortaron y están
    /// en la cuenta regresiva de `CerrarUsuario`) no los toca `Form_Unload`, que sólo cierra
    /// `ConnID <> -1`; se cierran con `CloseUser`, que los guarda.
    pub fn cerrar_pendientes_al_apagar(&mut self) {
        for i in 1..=self.max_users {
            let u = &self.users[i as usize];
            if u.flags.user_logged && u.conn_id == -1 {
                self.close_user(i);
            }
        }
    }
}
