//! Port de `Modulo_UsUaRiOs.bas`: chars de usuario en el mapa, movimiento, warp, chat y
//! salida.

use crate::gamelogic::{head_to_pos, invert_heading};
use crate::npc::{FXWARP, SND_WARP};
use crate::send::{font, to_u8, SendTarget};
use crate::world::World;
use ao_data::consts::player_type;
use ao_data::maps::WorldPos;
use ao_protocol::ServerPacket;
use vb6compat::num::cbyte;
use vb6compat::strings::{read_field, val};
use vb6compat::{VbError, VbResult};

/// `CHAT_COLOR_DEAD_CHAR` (Declares.bas:52).
pub const CHAT_COLOR_DEAD_CHAR: i32 = 0xC0C0C0;
/// `CHAT_COLOR_GM_YELL` (Declares.bas:56).
pub const CHAT_COLOR_GM_YELL: i32 = 0x0F82FF;
/// `vbRed`.
pub const VB_RED: i32 = 0x0000FF;
/// `vbWhite`.
pub const VB_WHITE: i32 = 0xFFFFFF;

/// `PrepareMessageChatOverHead` (Protocol.bas): el color Long se separa en R, G, B.
pub fn chat_over_head(chat: &str, char_index: i16, color: i32) -> ServerPacket {
    ServerPacket::ChatOverHead {
        chat: chat.to_string(),
        char_index,
        red: (color & 0xFF) as u8,
        green: ((color & 0xFF00) / 0x100) as u8,
        blue: ((color & 0xFF0000) / 0x10000) as u8,
    }
}

impl World {
    /// `modGuilds.GuildName` (modGuilds.bas:1578).
    pub fn guild_name(&self, guild_index: i16) -> String {
        if guild_index <= 0 || guild_index as usize > self.guilds.len() {
            return String::new();
        }
        self.guilds[(guild_index - 1) as usize].guild_name.clone()
    }

    /// `UserTypeColor` (Modulo_UsUaRiOs.bas:1740).
    pub fn user_type_color(&self, ui: i16) -> u8 {
        let u = &self.users[ui as usize];
        let f = &u.faccion;
        if f.renegado == 1 {
            1
        } else if f.ciudadano == 1 {
            2
        } else if f.armada_real == 1 {
            6
        } else if f.fuerzas_caos == 1 {
            3
        } else if f.milicia == 1 || f.republicano == 1 {
            4
        } else if u.flags.privilegios > player_type::USER {
            5
        } else {
            1
        }
    }

    /// `MakeUserChar` (Modulo_UsUaRiOs.bas:264). Ante un error hace `LogError` +
    /// `CloseSocket(UserIndex)` (hayerror) y devuelve `Ok`.
    pub fn make_user_char(
        &mut self,
        to_map: bool,
        snd_index: i16,
        ui: i16,
        map: i16,
        x: i16,
        y: i16,
    ) -> VbResult<()> {
        if let Err(e) = self.make_user_char_inner(to_map, snd_index, ui, map, x, y) {
            tracing::error!("MakeUserChar: num: {} desc: {}", e.number(), e);
            self.close_socket(ui, true);
        }
        Ok(())
    }

    fn make_user_char_inner(
        &mut self,
        to_map: bool,
        snd_index: i16,
        ui: i16,
        map: i16,
        x: i16,
        y: i16,
    ) -> VbResult<()> {
        if !self.in_map_bounds(map, x, y) {
            return Ok(());
        }
        if self.user(ui as i32)?.ch.char_index == 0 {
            let ci = self.next_open_char_index();
            self.users[ui as usize].ch.char_index = ci;
            *self.char_list_mut(ci)? = ui;
        }
        if to_map {
            self.tile_mut(map, x, y)?.user_index = ui;
        }
        let klan = self.etiqueta(ui);
        // `Dim bCr As Byte: bCr = criminal(UserIndex)`: True (-1) en un Byte da error 6
        // (Overflow), así que un renegado nunca llega a crearse (R-023).
        let crim = self.criminal(ui);
        let b_cr: u8 = if crim {
            if self.opts.corregir_overflow_criminal {
                1
            } else {
                return Err(VbError::Overflow);
            }
        } else {
            0
        };
        if to_map {
            let m = self.users[ui as usize].pos.map;
            self.agregar_user(ui, m)?;
            return Ok(());
        }
        let u = &self.users[ui as usize];
        let name = if u.show_name {
            if klan.is_empty() {
                u.name.clone()
            } else {
                format!("{} <{}>", u.name, klan)
            }
        } else {
            String::new()
        };
        let p = ServerPacket::CharacterCreate {
            char_index: u.ch.char_index,
            body: u.ch.body,
            head: u.ch.head,
            heading: to_u8(u.ch.heading),
            x: to_u8(x as i32),
            y: to_u8(y as i32),
            weapon: u.ch.weapon_anim,
            shield: u.ch.shield_anim,
            helmet: u.ch.casco_anim,
            fx: u.ch.fx,
            fx_loops: 999,
            name,
            criminal: b_cr,
            privileges: self.user_type_color(ui),
        };
        self.write(snd_index, &p);
        self.write_insignia(snd_index, ui);
        self.write_aspecto(snd_index, ui);
        self.write_brillo(snd_index, ui);
        self.write_jinete(snd_index, ui);
        self.write_cara(snd_index, ui);
        self.battle_write_marca(snd_index, ui);
        self.battle_write_adorno(snd_index, ui);
        self.write_habilidad(snd_index, ui);
        Ok(())
    }

    /// `EraseUserChar` (Modulo_UsUaRiOs.bas:172).
    pub fn erase_user_char(&mut self, ui: i16) {
        if let Err(e) = self.erase_user_char_inner(ui) {
            tracing::error!("Error en EraseUserchar {}: {}", e.number(), e);
        }
    }

    fn erase_user_char_inner(&mut self, ui: i16) -> VbResult<()> {
        let ci = self.user(ui as i32)?.ch.char_index;
        *self.char_list_mut(ci)? = 0;
        if ci == self.last_char {
            loop {
                if self.char_list_get(self.last_char)? > 0 {
                    break;
                }
                self.last_char -= 1;
                if self.last_char <= 1 {
                    break;
                }
            }
        }
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CharacterRemove { char_index: ci },
        );
        let pos = self.users[ui as usize].pos;
        self.quitar_user(ui, pos.map)?;
        self.tile_mut(pos.map, pos.x, pos.y)?.user_index = 0;
        self.users[ui as usize].ch.char_index = 0;
        self.num_chars -= 1;
        Ok(())
    }

    /// `ChangeUserChar` (Modulo_UsUaRiOs.bas:156).
    #[allow(clippy::too_many_arguments)]
    pub fn change_user_char(
        &mut self,
        ui: i16,
        body: i16,
        head: i16,
        heading: u8,
        arma: i16,
        escudo: i16,
        casco: i16,
    ) {
        let c = &mut self.users[ui as usize].ch;
        c.body = body;
        c.head = head;
        c.heading = heading as i32;
        c.weapon_anim = arma;
        c.shield_anim = escudo;
        c.casco_anim = casco;
        let p = ServerPacket::CharacterChange {
            char_index: c.char_index,
            body,
            head,
            heading,
            weapon: arma,
            shield: escudo,
            helmet: casco,
            fx: c.fx,
            fx_loops: c.loops,
        };
        self.send_data(SendTarget::ToPCArea, ui, &p);
        self.aspecto_revisar(ui);
        self.brillo_revisar(ui);
        self.jinete_revisar(ui);
        self.velocidad_revisar(ui);
        self.cara_revisar(ui);
    }

    /// `MoveUserChar` (Modulo_UsUaRiOs.bas:645).
    pub fn move_user_char(&mut self, ui: i16, n_heading: i32) -> VbResult<()> {
        let sailing = self.puede_atravesar_agua(ui);
        let mut npos = self.users[ui as usize].pos;
        head_to_pos(n_heading, &mut npos);
        let upos = self.users[ui as usize].pos;
        if self.move_to_legal_pos(upos.map, npos.x, npos.y, sailing, !sailing)? {
            if self.map_info(upos.map)?.num_users > 1 {
                let casper = self.tile(upos.map, npos.x, npos.y)?.user_index;
                if casper > 0 {
                    let ch = invert_heading(n_heading);
                    let mut cpos = self.user(casper as i32)?.pos;
                    head_to_pos(ch, &mut cpos);
                    let cci = self.users[casper as usize].ch.char_index;
                    self.send_data(
                        SendTarget::ToPCAreaButIndex,
                        casper,
                        &ServerPacket::CharacterMove {
                            char_index: cci,
                            x: to_u8(cpos.x as i32),
                            y: to_u8(cpos.y as i32),
                        },
                    );
                    self.write(
                        casper,
                        &ServerPacket::ForceCharMove {
                            direccion: to_u8(ch),
                        },
                    );
                    {
                        let c = &mut self.users[casper as usize];
                        c.pos = cpos;
                        c.ch.heading = ch;
                    }
                    self.tile_mut(cpos.map, cpos.x, cpos.y)?.user_index = casper;
                    self.check_update_needed_user(casper, ch as u8)?;
                }
                let ci = self.users[ui as usize].ch.char_index;
                self.send_data(
                    SendTarget::ToPCAreaButIndex,
                    ui,
                    &ServerPacket::CharacterMove {
                        char_index: ci,
                        x: to_u8(npos.x as i32),
                        y: to_u8(npos.y as i32),
                    },
                );
            }
            let upos = self.users[ui as usize].pos;
            if self.tile(upos.map, upos.x, upos.y)?.user_index == ui {
                self.tile_mut(upos.map, upos.x, upos.y)?.user_index = 0;
            }
            {
                let u = &mut self.users[ui as usize];
                u.pos = npos;
                u.ch.heading = n_heading;
            }
            self.tile_mut(npos.map, npos.x, npos.y)?.user_index = ui;
            self.check_update_needed_user(ui, n_heading as u8)?;
            self.battle_al_moverse(ui)?;
        } else {
            self.write_pos_update(ui);
        }
        let c = &mut self.users[ui as usize].counters;
        if c.trabajando != 0 {
            c.trabajando -= 1;
        }
        if c.ocultando != 0 {
            c.ocultando -= 1;
        }
        Ok(())
    }

    /// `WritePosUpdate`.
    pub fn write_pos_update(&mut self, ui: i16) {
        let p = self.users[ui as usize].pos;
        self.write(
            ui,
            &ServerPacket::PosUpdate {
                x: to_u8(p.x as i32),
                y: to_u8(p.y as i32),
            },
        );
    }

    /// `WritePlayMidi` con el número de `MapInfo.Music` (`val(ReadField(1, Music, 45))`).
    pub fn write_play_midi_map(&mut self, ui: i16, map: i16) -> VbResult<()> {
        let music = self.map_info(map)?.music.clone();
        let midi = cbyte(val(&read_field(1, &music, 45)))?;
        self.write(ui, &ServerPacket::PlayMidi { midi, loops: -1 });
        Ok(())
    }

    /// `WarpUserChar` (Modulo_UsUaRiOs.bas:1350). No tiene `On Error`: los errores suben
    /// al llamador.
    pub fn warp_user_char(&mut self, ui: i16, map: i16, x: i16, y: i16, fx: bool) -> VbResult<()> {
        // D-422: nunca a una baldosa bloqueada o fuera de los bordes.
        let (x, y) = self.destino_warp_valido(ui, map, x, y)?;
        let ci = self.users[ui as usize].ch.char_index;
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::RemoveCharDialog { char_index: ci },
        );
        self.write(ui, &ServerPacket::RemoveDialogs);
        let old = self.users[ui as usize].pos;
        self.erase_user_char(ui);
        if old.map != map {
            // Usa MapVersion y nombre del mapa VIEJO: `.Pos` todavía no se actualizó.
            // Con `corregir_nombre_mapa` (D-066) se manda el del mapa nuevo.
            let fuente = if self.opts.corregir_nombre_mapa {
                map
            } else {
                old.map
            };
            let (ver, name) = {
                let mi = self.map_info(fuente)?;
                (mi.map_version, mi.name.clone())
            };
            self.write(
                ui,
                &ServerPacket::ChangeMap {
                    map: self.mapa_para_cliente(map),
                    version: ver,
                    map_name: name,
                },
            );
            self.write_play_midi_map(ui, map)?;
            self.map_info_mut(map)?.num_users += 1;
            let mi = self.map_info_mut(old.map)?;
            mi.num_users -= 1;
            if mi.num_users < 0 {
                mi.num_users = 0;
            }
        }
        self.users[ui as usize].pos = WorldPos { map, x, y };
        // D-283: en tierra no se llega navegando (ni al agua a pie con un barco).
        let toggle_barco = self.navegacion_al_llegar(ui, map, x, y)?;
        self.make_user_char(true, map, ui, map, x, y)?;
        let ci = self.users[ui as usize].ch.char_index;
        self.write(ui, &ServerPacket::UserCharIndexInServer { char_index: ci });
        if toggle_barco {
            self.write(ui, &ServerPacket::NavigateToggle);
        }
        // D-286: montado a un dungeon o bajo techo.
        self.desmontar_si_corresponde(ui)?;
        self.flush_buffer(ui);
        let (inv, oculto, admin_inv, ci) = {
            let u = &self.users[ui as usize];
            (
                u.flags.invisible,
                u.flags.oculto,
                u.flags.admin_invisible,
                u.ch.char_index,
            )
        };
        if (inv == 1 || oculto == 1) && admin_inv != 1 {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: true,
                },
            );
        }
        if fx && admin_inv == 0 {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::PlayWave {
                    wave: SND_WARP,
                    x: to_u8(x as i32),
                    y: to_u8(y as i32),
                },
            );
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::CreateFX {
                    char_index: ci,
                    fx: FXWARP,
                    fx_loops: 0,
                },
            );
        }
        if self.users[ui as usize].nro_mascotas != 0 {
            self.warp_mascotas(ui)?;
        }
        Ok(())
    }

    /// `IIf((Privilegios And User) And MapInfo(map).Pk, IntervaloCerrarConexion, 0)`.
    fn intervalo_salir(&self, ui: i16) -> i16 {
        let u = &self.users[ui as usize];
        let pk = self.map_info(u.pos.map).map(|m| m.pk).unwrap_or(false);
        // `(Privilegios And User) And Pk`: Pk es Boolean (-1) ⇒ And bit a bit con 1.
        // D-437: en una zona segura para uno mismo (ciudad de su facción o neutral, zona
        // segura del mapa) se sale en el momento; afuera, la espera de siempre.
        if self.opts.salir_directo_zona_segura && pk && self.en_zona_segura_salir(ui) {
            return 0;
        }
        if (u.flags.privilegios & player_type::USER) != 0 && pk {
            self.data.server_ini.intervalos.intervalo_cerrar_conexion as i16
        } else {
            0
        }
    }

    /// `Cerrar_Usuario` (Modulo_UsUaRiOs.bas:1498).
    pub fn cerrar_usuario(&mut self, ui: i16) {
        let (logged, saliendo) = {
            let u = &self.users[ui as usize];
            (u.flags.user_logged, u.counters.saliendo)
        };
        if !(logged && !saliendo) {
            return;
        }
        let salir = self.intervalo_salir(ui);
        let not_visible = {
            let u = &mut self.users[ui as usize];
            u.counters.saliendo = true;
            u.counters.salir = salir;
            (u.flags.oculto | u.flags.invisible) != 0
        };
        if not_visible {
            let ci = {
                let u = &mut self.users[ui as usize];
                u.flags.oculto = 0;
                u.flags.invisible = 0;
                u.ch.char_index
            };
            self.write_console_msg(1, ui, "Has vuelto a ser visible.", font::INFO);
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: false,
                },
            );
        }
        self.write_console_msg(
            1,
            ui,
            &format!("Cerrando...Se cerrará el juego en {salir} segundos..."),
            font::INFO,
        );
    }

    /// `CancelExit` (Modulo_UsUaRiOs.bas:1527).
    pub fn cancel_exit(&mut self, ui: i16) {
        if !self.users[ui as usize].counters.saliendo {
            return;
        }
        if self.users[ui as usize].conn_id_valida {
            let c = &mut self.users[ui as usize].counters;
            c.saliendo = false;
            c.salir = 0;
            self.write_console_msg(1, ui, "/salir cancelado.", font::WARNING);
        } else {
            let s = self.intervalo_salir(ui);
            self.users[ui as usize].counters.salir = s;
        }
    }

    /// `Empollando` (Modulo_UsUaRiOs.bas:1565).
    pub fn empollando(&mut self, ui: i16) -> VbResult<()> {
        let p = self.users[ui as usize].pos;
        let hay = self.tile(p.map, p.x, p.y)?.obj_info.obj_index > 0;
        let u = &mut self.users[ui as usize];
        if hay {
            u.flags.esta_empo = 1;
        } else {
            u.flags.esta_empo = 0;
            u.empo_cont = 0;
        }
        Ok(())
    }

    /// Deja de estar oculto al hablar (bloque "I see you...." de `TalkNormal`/`TalkGritar`).
    pub(crate) fn talk_unhide(&mut self, ui: i16) {
        if self.users[ui as usize].flags.oculto == 0 {
            return;
        }
        let (inv, ci) = {
            let u = &mut self.users[ui as usize];
            u.flags.oculto = 0;
            u.counters.tiempo_oculto = 0;
            (u.flags.invisible, u.ch.char_index)
        };
        if inv == 0 {
            self.send_data(
                SendTarget::ToPCArea,
                ui,
                &ServerPacket::SetInvisible {
                    char_index: ci,
                    invisible: false,
                },
            );
            self.write_console_msg(1, ui, "¡Has vuelto a ser visible!", font::INFO);
        }
    }

    fn log_gm_chat(&self, ui: i16, prefix: &str, chat: &str) {
        let u = &self.users[ui as usize];
        if u.flags.privilegios & (player_type::CONSEJERO | player_type::SEMI_DIOS) != 0 {
            tracing::info!(target: "gm", "{}: {}{}", u.name, prefix, chat);
        }
    }

    /// `TalkNormal` (Modulo_UsUaRiOs.bas:1659). `Statistics.ParseChat` sólo alimenta
    /// estadísticas internas del servidor y no se porta.
    pub fn talk_normal(&mut self, ui: i16, chat: &str) {
        self.log_gm_chat(ui, "Dijo: ", chat);
        self.talk_unhide(ui);
        if chat.is_empty() {
            return;
        }
        let u = &self.users[ui as usize];
        let ci = u.ch.char_index;
        if u.flags.muerto == 1 {
            let p = chat_over_head(chat, ci, CHAT_COLOR_DEAD_CHAR);
            self.send_data(SendTarget::ToDeadArea, ui, &p);
        } else {
            let p = chat_over_head(chat, ci, u.flags.chat_color);
            self.send_data(SendTarget::ToPCArea, ui, &p);
        }
    }

    /// `TalkGritar` (Modulo_UsUaRiOs.bas:1687).
    pub fn talk_gritar(&mut self, ui: i16, chat: &str) {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estas muerto!! Los muertos no pueden comunicarse con el mundo de los vivos.",
                font::INFO,
            );
            return;
        }
        self.log_gm_chat(ui, "Grito: ", chat);
        self.talk_unhide(ui);
        if chat.is_empty() {
            return;
        }
        let u = &self.users[ui as usize];
        let color = if u.flags.privilegios & player_type::USER != 0 {
            VB_RED
        } else {
            CHAT_COLOR_GM_YELL
        };
        let (map, nombre, oculto) = (u.pos.map, u.name.clone(), u.flags.admin_invisible == 1);
        let (ax, ay) = (u.areas_info.area_pertenece_x, u.areas_info.area_pertenece_y);
        let p = chat_over_head(chat, u.ch.char_index, color);
        self.send_data(SendTarget::ToPCArea, ui, &p);
        // D-648: el VB6 pasaba el usuario donde va el mapa y el grito salía en otro. A los del mapa que no lo
        // tienen a la vista les llega por la consola (el cliente descarta el cartel de quien no ve).
        if oculto || !self.mapa_valido(map) || !self.puede_gritar_lejos(ui) {
            return;
        }
        let texto = crate::sociales::limpiar_texto(chat, crate::sociales::MAX_LARGO_CHAT);
        let lejos = crate::send::console_msg(1, &format!("[{nombre}] grita: {texto}"), font::TALK);
        for t in self.conn_groups[map as usize].clone() {
            let a = &self.users[t as usize].areas_info;
            if a.area_recive_x & ax == 0 || a.area_recive_y & ay == 0 {
                self.write(t, &lejos);
            }
        }
    }

    /// `TalkGlobal` (Modulo_UsUaRiOs.bas:1720).
    pub fn talk_global(&mut self, ui: i16, chat: &str) {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estas muerto!! Los muertos no pueden comunicarse con el mundo de los vivos.",
                font::INFO,
            );
            return;
        }
        self.log_gm_chat(ui, "Global: ", chat);
        if chat.is_empty() {
            return;
        }
        let name = self.users[ui as usize].name.clone();
        let p = ServerPacket::ConsoleMsg {
            chat: format!("{name}>{chat}"),
            console: 3,
            font_index: font::GLOBAL,
        };
        self.send_data(SendTarget::ToAll, 0, &p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colores_chat() {
        // Protocol.bas PrepareMessageChatOverHead: R = color And &HFF ...
        match chat_over_head("a", 1, CHAT_COLOR_GM_YELL) {
            ServerPacket::ChatOverHead {
                red, green, blue, ..
            } => {
                // Declares.bas:56 CHAT_COLOR_GM_YELL = &HF82FF.
                assert_eq!((red, green, blue), (0xFF, 0x82, 0x0F));
            }
            _ => unreachable!(),
        }
        match chat_over_head("a", 1, VB_RED) {
            ServerPacket::ChatOverHead {
                red, green, blue, ..
            } => {
                assert_eq!((red, green, blue), (255, 0, 0));
            }
            _ => unreachable!(),
        }
    }
}
