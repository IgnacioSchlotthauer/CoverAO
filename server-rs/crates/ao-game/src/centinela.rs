//! `modCentinela.bas`: el centinela anti-macro. Cada minuto (si está activado) elige al
//! primer usuario que esté trabajando y no haya respondido, aparece a su lado y le pide
//! que escriba `/CENTINELA <clave>`. Si no responde en `TIEMPO_INICIAL` minutos lo banea.

use crate::send::{font, SendTarget};
use crate::usuarios::{chat_over_head, VB_RED, VB_WHITE};
use crate::world::World;
use ao_data::consts::player_type;
use ao_protocol::ServerPacket;
use vb6compat::{VbError, VbResult};

/// `NPC_CENTINELA_TIERRA` (modCentinela.bas:39).
pub const NPC_CENTINELA_TIERRA: i16 = 16;
/// `NPC_CENTINELA_AGUA` (modCentinela.bas:40): el mismo NPC que en tierra.
pub const NPC_CENTINELA_AGUA: i16 = 16;
/// `TIEMPO_INICIAL` (modCentinela.bas:43), en minutos.
pub const TIEMPO_INICIAL: i16 = 2;
/// `vbGreen`.
pub const VB_GREEN: i32 = 0x00FF00;

/// `tCentinela` (modCentinela.bas:45).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Centinela {
    pub revisando_user_index: i16,
    pub tiempo_restante: i16,
    pub clave: i16,
    pub spawn_time: i32,
}

impl World {
    /// `LogCentinela` (modCentinela.bas:302): `logs\Centinela.log`.
    fn log_centinela(&self, texto: &str) {
        tracing::info!(target: "centinela", "{}", texto);
        self.append_log(
            "Centinela.log",
            &[format!("{} {}", self.fecha_hora(), texto)],
        );
    }

    /// CharIndex del NPC centinela (`Npclist(CentinelaNPCIndex).Char.CharIndex`): con
    /// índice 0 el VB6 da "Subscript out of range" (`Npclist(1 To MAXNPCS)`).
    fn centinela_char_index(&self) -> VbResult<i16> {
        Ok(self.npc(self.centinela_npc_index as i32)?.ch.char_index)
    }

    /// `CallUserAttention` (modCentinela.bas:56): cada 5 s desde `Auditoria_Timer`.
    pub fn call_user_attention(&mut self) -> VbResult<()> {
        if self.tactual() - self.centinela.spawn_time >= 5000 {
            let ui = self.centinela.revisando_user_index;
            if ui != 0 && self.centinela_activado && !self.user(ui as i32)?.flags.centinela_ok {
                let n = self.npc(self.centinela_npc_index as i32)?;
                let (x, y, ci) = (n.pos.x, n.pos.y, n.ch.char_index);
                self.write(
                    ui,
                    &ServerPacket::PlayWave {
                        wave: crate::npc::SND_WARP,
                        x: crate::send::to_u8(x as i32),
                        y: crate::send::to_u8(y as i32),
                    },
                );
                self.write(
                    ui,
                    &ServerPacket::CreateFX {
                        char_index: ci,
                        fx: crate::npc::FXWARP,
                        fx_loops: 0,
                    },
                );
                self.centinela_send_clave(ui)?;
                self.flush_buffer(ui);
            }
        }
        Ok(())
    }

    fn centinela_quitar_npc(&mut self) {
        if self.centinela_npc_index != 0 {
            self.quitar_npc(self.centinela_npc_index);
            self.centinela_npc_index = 0;
        }
    }

    /// `GoToNextWorkingChar` (modCentinela.bas:83).
    fn go_to_next_working_char(&mut self) -> VbResult<()> {
        let mut lc: i16 = 1;
        while lc <= self.last_user {
            let u = &self.users[lc as usize];
            if u.flags.user_logged
                && u.counters.trabajando > 0
                && (u.flags.privilegios & player_type::USER) != 0
                && !u.flags.centinela_ok
            {
                self.centinela.revisando_user_index = lc;
                self.centinela.tiempo_restante = TIEMPO_INICIAL;
                self.centinela.clave = self.rng.random_number(1, 32000) as i16;
                self.centinela.spawn_time = self.tactual();
                self.warp_centinela(lc)?;
                if self.centinela_npc_index != 0 {
                    let ci = self.centinela_char_index()?;
                    let msg = format!(
                        "Saludos {}, soy el Centinela de estas tierras. Me gustaría que escribas /CENTINELA {} en no más de dos minutos.",
                        self.users[lc as usize].name, self.centinela.clave
                    );
                    self.write(lc, &chat_over_head(&msg, ci, VB_GREEN));
                    self.write_console_msg(
                        1,
                        lc,
                        "El centinela intenta llamar tu atención. ¡Respóndele rápido!",
                        font::CENTINELA,
                    );
                    self.flush_buffer(lc);
                }
                return Ok(());
            }
            lc += 1;
        }
        self.centinela_quitar_npc();
        self.centinela.revisando_user_index = 0;
        Ok(())
    }

    /// `CentinelaFinalCheck` (modCentinela.bas:126). El `Error_Handler` limpia el estado
    /// y loguea el error.
    fn centinela_final_check(&mut self) {
        if let Err(e) = self.centinela_final_check_inner() {
            self.centinela.clave = 0;
            self.centinela.tiempo_restante = 0;
            self.centinela.revisando_user_index = 0;
            self.centinela_quitar_npc();
            self.log_error(&format!("Error en el checkeo del centinela: {e}"));
        }
    }

    fn centinela_final_check_inner(&mut self) -> VbResult<()> {
        let rev = self.centinela.revisando_user_index;
        if !self.user(rev as i32)?.flags.centinela_ok {
            let name = self.users[rev as usize].name.clone();
            self.log_centinela(&format!(
                "Centinela baneo a {name} por uso de macro inasistido"
            ));
            self.users[rev as usize].flags.ban = 1;
            self.send_data(
                SendTarget::ToAdmins,
                0,
                &crate::send::console_msg(
                    1,
                    &format!("Servidor> El centinela ha baneado a {name}"),
                    font::SERVER,
                ),
            );
            let path = self.paths.charfile(&name);
            let wv = |k: &str, s: &str, v: &str| {
                if let Err(e) = vb6compat::ini::write_var(&path, k, s, Some(v)) {
                    tracing::error!("No se pudo escribir {}: {}", path.display(), e);
                }
            };
            wv("FLAGS", "Ban", "1");
            // `val(GetVar(...))` As Integer.
            let num_penas = vb6compat::num::cint(vb6compat::strings::val(
                &vb6compat::ini::get_var(&path, "PENAS", "Cant"),
            ))?;
            let sig = num_penas.checked_add(1).ok_or(VbError::Overflow)?;
            wv("PENAS", "Cant", &sig.to_string());
            wv(
                "PENAS",
                &format!("P{sig}"),
                &format!("CENTINELA : BAN POR MACRO INASISTIDO {}", self.fecha_hora()),
            );
            self.centinela.revisando_user_index = 0;
            self.close_socket(rev, true);
        }
        self.centinela.clave = 0;
        self.centinela.tiempo_restante = 0;
        self.centinela.revisando_user_index = 0;
        self.centinela_quitar_npc();
        Ok(())
    }

    /// `CentinelaCheckClave` (modCentinela.bas:182), desde `HandleCentinelReport`.
    pub fn centinela_check_clave(&mut self, ui: i16, clave: i16) -> VbResult<()> {
        let rev = self.centinela.revisando_user_index;
        if clave == self.centinela.clave && ui == rev {
            self.users[rev as usize].flags.centinela_ok = true;
            let ci = self.centinela_char_index()?;
            let msg = format!(
                "¡Muchas gracias {}! Espero no haber sido una molestia",
                self.users[rev as usize].name
            );
            self.write(ui, &chat_over_head(&msg, ci, VB_WHITE));
            self.centinela.revisando_user_index = 0;
            self.flush_buffer(ui);
        } else {
            self.centinela_send_clave(ui)?;
            let name = self.users[ui as usize].name.clone();
            if ui != rev {
                self.log_centinela(&format!(
                    "El usuario {name} respondió aunque no se le hablaba a él."
                ));
            } else {
                self.log_centinela(&format!(
                    "El usuario {name} respondió una clave incorrecta: {clave} - Se esperaba : {}",
                    self.centinela.clave
                ));
            }
        }
        Ok(())
    }

    /// `ResetCentinelaInfo` (modCentinela.bas:211), desde `DoBackUp`.
    pub fn reset_centinela_info(&mut self) {
        let rev = self.centinela.revisando_user_index;
        let mut lc: i16 = 1;
        while lc <= self.last_user {
            let u = &mut self.users[lc as usize];
            if !u.name.is_empty() && lc != rev {
                u.flags.centinela_ok = false;
            }
            lc += 1;
        }
    }

    /// `CentinelaSendClave` (modCentinela.bas:227). También desde `LookatTile`.
    pub fn centinela_send_clave(&mut self, ui: i16) -> VbResult<()> {
        if self.centinela_npc_index == 0 {
            return Ok(());
        }
        let ci = self.centinela_char_index()?;
        let rev = self.centinela.revisando_user_index;
        if ui == rev {
            if !self.users[ui as usize].flags.centinela_ok {
                let msg = format!(
                    "¡La clave que te he dicho es /CENTINELA {}, escríbelo rápido!",
                    self.centinela.clave
                );
                self.write(ui, &chat_over_head(&msg, ci, VB_GREEN));
                self.write_console_msg(
                    1,
                    ui,
                    "El centinela intenta llamar tu atención. ¡Respondele rápido!",
                    font::CENTINELA,
                );
            } else {
                self.log_centinela(&format!(
                    "El usuario {} respondió más de una vez la contraseña correcta.",
                    self.users[rev as usize].name
                ));
                self.write(
                    ui,
                    &chat_over_head(
                        "Te agradezco, pero ya me has respondido. Me retiraré pronto.",
                        ci,
                        VB_GREEN,
                    ),
                );
            }
        } else {
            self.write(
                ui,
                &chat_over_head("No es a ti a quien estoy hablando, ¿no ves?", ci, VB_WHITE),
            );
        }
        Ok(())
    }

    /// `PasarMinutoCentinela` (modCentinela.bas:249), desde `AutoSave_Timer`.
    pub fn pasar_minuto_centinela(&mut self) -> VbResult<()> {
        if !self.centinela_activado {
            return Ok(());
        }
        if self.centinela.revisando_user_index == 0 {
            self.go_to_next_working_char()?;
        } else {
            self.centinela.tiempo_restante -= 1;
            if self.centinela.tiempo_restante == 0 {
                self.centinela_final_check();
                self.go_to_next_working_char()?;
            } else {
                let rev = self.centinela.revisando_user_index;
                let npos = self.npc(self.centinela_npc_index as i32)?.pos;
                if crate::inv::distancia(npos, self.user(rev as i32)?.pos) > 5 {
                    self.warp_centinela(rev)?;
                }
                let ci = self.centinela_char_index()?;
                let name = self.users[rev as usize].name.clone();
                let msg = format!(
                    "¡{name}, tienes un minuto más para responder! Debes escribir /CENTINELA {}.",
                    self.centinela.clave
                );
                self.write(rev, &chat_over_head(&msg, ci, VB_RED));
                self.write_console_msg(
                    1,
                    rev,
                    &format!("¡{name}, tienes un minuto más para responder!"),
                    font::CENTINELA,
                );
                self.flush_buffer(rev);
            }
        }
        Ok(())
    }

    /// `WarpCentinela` (modCentinela.bas:276).
    fn warp_centinela(&mut self, ui: i16) -> VbResult<()> {
        self.centinela_quitar_npc();
        let pos = self.users[ui as usize].pos;
        let num = if self.hay_agua(pos.map, pos.x, pos.y) {
            NPC_CENTINELA_AGUA
        } else {
            NPC_CENTINELA_TIERRA
        };
        self.centinela_npc_index = self.spawn_npc(num, pos, true, false)?;
        if self.centinela_npc_index == 0 {
            self.centinela.revisando_user_index = 0;
        }
        Ok(())
    }

    /// `CentinelaUserLogout` (modCentinela.bas:290), desde `CloseSocket` cuando el que se
    /// va es el usuario revisado.
    pub fn centinela_user_logout(&mut self) {
        let rev = self.centinela.revisando_user_index;
        if rev != 0 {
            self.log_centinela(&format!(
                "El usuario {} se desolgueó al pedirsele la contraseña",
                self.users[rev as usize].name
            ));
            self.centinela.clave = 0;
            self.centinela.tiempo_restante = 0;
            self.centinela.revisando_user_index = 0;
            self.centinela_quitar_npc();
        }
    }
}
