//! Timers de `frmMain` (los intervalos están en `frmMain.frm`):
//!
//! | Timer        | Intervalo | Rutina                         |
//! |--------------|-----------|--------------------------------|
//! | GameTimer    | 40 ms     | [`World::game_timer`]          |
//! | Auditoria    | 1000 ms   | [`World::auditoria_timer`]     |
//! | TIMER_AI     | Server.ini `IntervaloNpcAI` | IA de NPCs (Fase 5.3) |
//! | npcataca     | Server.ini `IntervaloNpcPuedeAtacar` | Fase 5.3 |
//! | AutoSave     | 60 s      | Fase 6                         |
//! | tLluvia/tLluviaEvent | Server.ini / 60 s | Fase 5          |
//! | FX           | 4000 ms   | sonidos ambiente (Fase 5)      |
//! | packetResend | 10 ms     | reenvío de colas (no aplica: tokio escribe todo) |

use crate::send::font;
use crate::world::World;
use ao_data::accounts::normalize_name;
use ao_protocol::ServerPacket;

impl World {
    /// `GameTimer_Timer` (frmMain.frm:532). Un error corta el recorrido del tick
    /// entero (`On Error GoTo hayerror` sale de la Sub), como en el original (R-064).
    pub fn game_timer(&mut self) {
        self.claves_juego(); // D-547
        for ui in 1..=self.max_users {
            let u = &self.users[ui as usize];
            if u.conn_id == -1 {
                continue;
            }
            if u.conn_id_valida && u.flags.user_logged {
                if let Err(e) = self.game_timer_user(ui) {
                    tracing::error!("Error en GameTimer: {e} UserIndex = {ui}");
                    return;
                }
            } else {
                let limite = self.data.server_ini.intervalos.intervalo_para_conexion;
                let u = &mut self.users[ui as usize];
                // D-561: tiempo para mirar el mail.
                let limite = if u.codigo.is_some() { limite.max(crate::codigos::ESPERA_TICKS) } else { limite };
                u.counters.idle_count += 1;
                if u.counters.idle_count > limite {
                    u.counters.idle_count = 0;
                    self.close_socket(ui, true);
                }
            }
            self.flush_buffer(ui);
        }
        // D-350: invocaciones de familiares en curso.
        self.familiares_juego();
        self.segundos_pasos(); // D-655
        self.invocaciones_juego();
        self.zonas_juego();
    }

    /// `Auditoria_Timer` (frmMain.frm:340), cada 1000 ms: cada 5 ticks llama a
    /// `CallUserAttention` y siempre a `PasarSegundo`. `On Error` + `Resume Next`.
    pub fn auditoria_timer(&mut self) {
        self.centinel_secs = self.centinel_secs.wrapping_add(1);
        if self.centinel_secs == 5 {
            if let Err(e) = self.call_user_attention() {
                self.log_error(&format!(
                    "Error en Timer Auditoria. Err: {} - {}",
                    e,
                    e.number()
                ));
            }
            self.centinel_secs = 0;
        }
        self.pasar_segundo();
        // `ActualizaEstadisticasWeb`: estadísticas web, sin efecto en el juego (D-036).
    }

    /// `PasarSegundo` (General.bas:1215).
    pub fn pasar_segundo(&mut self) {
        for (i, conn, account) in std::mem::take(&mut self.cuentas_diferidas) {
            let u = &self.users[i as usize];
            if u.conn_id == conn && u.conn_id_valida && !u.flags.user_logged {
                self.reconectar_cuenta(i, &account);
                self.flush_buffer(i);
            }
        }
        let mut i: i16 = 1;
        while i <= self.last_user {
            self.pasar_segundo_user(i);
            i += 1;
        }
        self.flechas_segundo(); // D-649
        self.enviar_posiciones_party();
        self.grupo_segundo(); // D-584
        self.sociales_segundo();
        self.torneos_segundo();
        self.portales_segundo(); // D-250
        self.invasiones_segundo(); // D-281, D-282
        self.familiares_segundo(); // D-350
        self.posiciones_segundo(); // D-422
        self.battle_segundo(); // D-486
        self.trabajo_segundo(); // D-540
        self.claves_segundo(); // D-547
        self.premium_segundo(); // D-550
        self.mercado_segundo(); // D-565
        self.tutoriales_segundo(); // D-562
    }

    /// `ConectarCuenta(i, Account, "ISNOTHING123456789")` tras `/SALIR` (General.bas:1215): el VB6
    /// vuelve al panel de cuenta con su contraseña maestra. Acá la maestra no existe (D-544): el
    /// personaje ya entró con esa cuenta, así que se muestra el panel directamente.
    fn reconectar_cuenta(&mut self, i: i16, account: &str) {
        let name = normalize_name(account);
        if !self.paths.account(&name).is_file() {
            self.fail_login(i, "La cuenta no existe.");
            return;
        }
        if let Err(e) = self.mostrar_cuenta(i, name) {
            tracing::error!("Error en PasarSegundo. Err: {} - {} - UserIndex: {}", e, e.number(), i);
        }
    }

    /// Saca al personaje del juego sin cortar la conexión.
    pub(crate) fn cerrar_para_panel(&mut self, i: i16) {
        self.write(i, &ServerPacket::Disconnect);
        self.flush_buffer(i);
        // CloseUser (no CloseSocket): NumUsers no se decrementa en el VB6 (R-022).
        self.close_user(i);
        if self.opts.corregir_fuga_numusers && self.num_users > 0 {
            self.num_users -= 1;
        }
    }

    /// Después de [`World::cerrar_para_panel`]: la lista de personajes de su cuenta.
    pub(crate) fn volver_al_panel(&mut self, i: i16) {
        let account = self.users[i as usize].account.clone();
        if self.opts.cuenta_diferida_al_salir && !self.users[i as usize].cliente_nuevo {
            // D-065: el panel de cuenta va en el próximo segundo, no pegado al `Disconnect` (el
            // Hunter AO.exe se cae si llegan juntos).
            let conn = self.users[i as usize].conn_id;
            self.cuentas_diferidas.push((i, conn, account));
            return;
        }
        self.reconectar_cuenta(i, &account);
    }

    fn pasar_segundo_user(&mut self, i: i16) {
        let u = &self.users[i as usize];
        if !u.flags.user_logged {
            return;
        }
        if u.counters.saliendo {
            let salir = {
                let u = &mut self.users[i as usize];
                u.counters.salir -= 1;
                u.counters.salir
            };
            self.write_console_msg(
                1,
                i,
                &format!("En {salir} segundos cerrará el juego..."),
                font::INFO,
            );
            if salir <= 0 {
                self.write_console_msg(1, i, "Gracias por jugar Argentum Online", font::INFO);
                self.cerrar_para_panel(i);
                self.volver_al_panel(i);
            }
        } else if u.flags.esta_empo == 1 {
            let c = {
                let u = &mut self.users[i as usize];
                u.empo_cont = u.empo_cont.wrapping_add(1);
                u.empo_cont
            };
            if c == 30 {
                self.write_show_message_box(
                    i,
                    "Fuiste expulsado por permanecer muerto sobre un item",
                );
                self.users[i as usize].empo_cont = 0;
                self.flush_buffer(i);
                self.close_socket(i, true);
            } else if c == 15 {
                self.write_console_msg(
                    1,
                    i,
                    "LLevas 15 segundos bloqueando el item, muévete o serás desconectado.",
                    font::WARNING,
                );
                self.flush_buffer(i);
            }
        }
    }
}
