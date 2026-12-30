//! Port de `HandleIncomingData` y de los handlers de `Protocol.bas`.
//!
//! Diferencias de implementación (mismo efecto observable):
//! * El VB6 decodifica dentro de cada handler sobre una copia de `incomingData` y copia de
//!   vuelta si el paquete estaba completo. Acá [`ao_protocol::decode_client`] decodifica,
//!   se consume el paquete y recién después se ejecuta el handler.
//! * Un handler que sale sin consumir (R-020) haría recursión infinita en el VB6 (error 28):
//!   se cierra el socket.
//! * Paquetes de fases posteriores: se consumen y se ignoran (ver PLAN.md).

use crate::gamelogic::heading;
use crate::send::{font, SendTarget};
use crate::usuarios::chat_over_head;
use crate::world::World;
use ao_data::consts::player_type;
use ao_protocol::{decode_client_compat, ClientPacket, Decoded, ServerPacket};
use vb6compat::VbResult;

/// `LAST_CLIENT_PACKET_ID` (Protocol.bas).
pub const LAST_CLIENT_PACKET_ID: u8 = 244;
/// `vbBlue` / `vbYellow`.
pub const VB_BLUE: i32 = 0xFF0000;
pub const VB_YELLOW: i32 = 0x00FFFF;

/// Resultado de un handler.
enum Flow {
    /// Seguir con el próximo paquete.
    Next,
    /// El handler no consumió el paquete (R-020).
    NoConsume,
}

impl World {
    /// `HandleIncomingData` (Protocol.bas:477), en forma iterativa.
    pub fn handle_incoming_data(&mut self, ui: i16) {
        loop {
            let conn = self.users[ui as usize].conn_id;
            if conn == -1 || self.users[ui as usize].esperando_clave {
                return;
            }
            let Ok(packet_id) = self.users[ui as usize].incoming_data.peek_byte() else {
                self.flush_buffer(ui);
                return;
            };
            // Saludo del cliente nuevo (no existe en el VB6): sólo antes de loguear.
            if packet_id == ao_protocol::ID_HOLA_CLIENTE_NUEVO
                && !self.users[ui as usize].flags.user_logged
            {
                if self.users[ui as usize].incoming_data.len() < 2 {
                    self.flush_buffer(ui);
                    return;
                }
                let version = self.users[ui as usize].incoming_data.as_slice()[1];
                self.users[ui as usize].incoming_data.remove(2);
                self.users[ui as usize].cliente_nuevo = true;
                self.users[ui as usize].cliente_nuevo_version = version;
                self.ofrecer_clave(ui);
                self.battle_al_saludar(ui);
                continue;
            }
            // D-483: el battle sólo se juega con el cliente nuevo al día.
            if !self.battle_cliente_aceptado(ui) {
                return;
            }
            // D-175: paquetes que sólo manda el cliente nuevo (versión ≥ 3). De cualquier otra
            // conexión el ID es desconocido y se corta más abajo, como en el VB6.
            if self.users[ui as usize].cliente_nuevo
                && ao_protocol::PaqueteExtraCliente::es_extra(packet_id)
            {
                match self.paquete_extra_cliente(ui) {
                    Some(true) => {
                        if self.users[ui as usize].conn_id != conn {
                            return;
                        }
                        if self.users[ui as usize].incoming_data.is_empty() {
                            self.flush_buffer(ui);
                            return;
                        }
                        continue;
                    }
                    Some(false) => {
                        self.flush_buffer(ui);
                        return;
                    }
                    None => {
                        self.close_socket(ui, true);
                        return;
                    }
                }
            }
            let sin_hogar = self.opts.cliente_sin_hogar && !self.users[ui as usize].cliente_nuevo;
            // El `packetID <= LAST_CLIENT_PACKET_ID` del VB6 compara el ID del enum del
            // servidor: con el exe sin `Hogar` (D-064) hay que traducirlo antes (si no, el
            // 244 del exe, que es `Death` = 245, reseteaba `IdleCount`; R-007).
            let packet_id = if sin_hogar {
                ao_protocol::id_cliente_sin_hogar(packet_id)
            } else {
                packet_id
            };
            let is_login = packet_id <= 3;
            let logged = self.users[ui as usize].flags.user_logged;
            if !is_login {
                if !logged {
                    self.close_socket(ui, true);
                    return;
                } else if packet_id <= LAST_CLIENT_PACKET_ID {
                    self.users[ui as usize].counters.idle_count = 0;
                }
            } else if packet_id <= LAST_CLIENT_PACKET_ID {
                self.users[ui as usize].counters.idle_count = 0;
                if logged {
                    self.close_socket(ui, true);
                    return;
                }
            }
            let decoded =
                decode_client_compat(self.users[ui as usize].incoming_data.as_slice(), sin_hogar);
            let (packet, len) = match decoded {
                Decoded::Packet(p, n) => (p, n),
                Decoded::Incomplete { consumed } => {
                    self.users[ui as usize].incoming_data.remove(consumed);
                    self.flush_buffer(ui);
                    return;
                }
                Decoded::Unknown(_) => {
                    // Case Else ⇒ CloseSocket; luego length = 0 ⇒ FlushBuffer (no-op).
                    self.close_socket(ui, true);
                    return;
                }
                Decoded::Error(e) => {
                    tracing::error!(
                        "Error: {:?} - UserIndex: {} - producido al manejar el paquete: {}",
                        e,
                        ui,
                        packet_id
                    );
                    self.close_socket(ui, true);
                    return;
                }
            };
            self.users[ui as usize].incoming_data.remove(len);
            match self.dispatch(ui, packet) {
                Ok(Flow::Next) => {}
                Ok(Flow::NoConsume) => {
                    tracing::warn!(
                        "Paquete {} sin consumir (R-020): se cierra la conexión del slot {}",
                        packet_id,
                        ui
                    );
                    self.flush_buffer(ui);
                    self.close_socket(ui, true);
                    return;
                }
                Err(e) => {
                    tracing::error!(
                        "Error: {} [{}] - UserIndex: {} - producido al manejar el paquete: {}",
                        e.number(),
                        e,
                        ui,
                        packet_id
                    );
                    self.close_socket(ui, true);
                    return;
                }
            }
            if self.users[ui as usize].conn_id != conn {
                // El handler cerró la conexión (CloseSocket vacía incomingData).
                return;
            }
            if self.users[ui as usize].incoming_data.is_empty() {
                self.flush_buffer(ui);
                return;
            }
        }
    }

    /// D-175: decodifica y atiende un [`ao_protocol::PaqueteExtraCliente`]. `Some(true)`: se
    /// consumió; `Some(false)`: faltan datos; `None`: hay que cortar la conexión (sin loguear,
    /// versión vieja o datos inválidos).
    fn paquete_extra_cliente(&mut self, ui: i16) -> Option<bool> {
        let u = &self.users[ui as usize];
        if u.cliente_nuevo_version < ao_protocol::PaqueteExtraCliente::VERSION_MINIMA {
            return None;
        }
        let logueado = u.flags.user_logged;
        let mut r = ao_protocol::Reader::new(u.incoming_data.as_slice());
        let p = match ao_protocol::PaqueteExtraCliente::decode(&mut r) {
            Ok(Some(p)) => p,
            Err(ao_protocol::QueueError::NotEnoughData) => return Some(false),
            _ => return None,
        };
        // D-207/D-208: sin personaje en juego sólo se aceptan borrar personaje y recuperar
        // la contraseña (pantallas de cuenta y de entrada del cliente nuevo).
        if !logueado {
            match &p {
                ao_protocol::PaqueteExtraCliente::Comando { texto }
                    if crate::cuentas_cliente::es_comando_de_cuenta(texto) => {}
                // C-195: el familiar elegido al crear el personaje, antes de `LoginNewChar`.
                ao_protocol::PaqueteExtraCliente::FamiliarInicial { .. }
                    if u.cliente_nuevo_version >= ao_protocol::PaqueteExtraCliente::VERSION_FAMILIAR_INICIAL => {}
                ao_protocol::PaqueteExtraCliente::Sellado { .. } => {}
                _ => return None,
            }
        }
        let n = r.consumed();
        let u = &mut self.users[ui as usize];
        u.incoming_data.remove(n);
        // D-645: sin haber entrado a una cuenta no alarga la espera, o una conexión ocuparía un lugar para siempre.
        if logueado || u.cuenta_autenticada.is_some() {
            u.counters.idle_count = 0;
        }
        // D-549: lo que lleva una contraseña viene en un sobre cifrado.
        if let ao_protocol::PaqueteExtraCliente::Sellado { sobre } = &p {
            return self.abrir_sobre(ui, sobre).then_some(true);
        }
        if !logueado {
            match p {
                ao_protocol::PaqueteExtraCliente::Comando { texto } => self.comando_de_cuenta(ui, &texto),
                ao_protocol::PaqueteExtraCliente::FamiliarInicial { tipo, nombre } => {
                    self.users[ui as usize].familiar_inicial = Some((tipo, nombre));
                }
                _ => {}
            }
            return Some(true);
        }
        if let Err(e) = self.handle_extra_cliente(ui, p) {
            tracing::error!(
                "Error: {} [{}] - UserIndex: {} - producido al manejar un paquete extra",
                e.number(),
                e,
                ui
            );
        }
        Some(true)
    }

    /// D-549: a un cliente nuevo que la entiende, la clave pública del servidor y un reto.
    fn ofrecer_clave(&mut self, ui: i16) {
        let Some(k) = self.clave_servidor else { return };
        let u = &self.users[ui as usize];
        if u.cliente_nuevo_version < ao_protocol::extra::VERSION_CLAVE_SERVIDOR || u.reto.is_some() {
            return;
        }
        match ao_protocol::sellado::azar() {
            Ok(reto) => {
                self.users[ui as usize].reto = Some(reto);
                let p = ao_protocol::PaqueteExtra::ClaveServidor { publica: ao_protocol::sellado::publica(&k), reto };
                self.write_raw(ui, &p.bytes());
                self.flush_buffer(ui);
            }
            Err(e) => tracing::error!("Sin números al azar para la entrada cifrada: {e}"),
        }
    }

    /// Abre un sobre y atiende lo que trae: sólo lo que lleva una contraseña. `false`: hay que cortar.
    fn abrir_sobre(&mut self, ui: i16, sobre: &[u8]) -> bool {
        let u = &self.users[ui as usize];
        let (Some(k), Some(reto)) = (self.clave_servidor, u.reto) else { return false };
        let logueado = u.flags.user_logged;
        let Some(carta) = ao_protocol::sellado::abrir(&k, &reto, sobre) else {
            tracing::warn!("Sobre cifrado que no abre - UserIndex: {ui} IP: {}", u.ip);
            return false;
        };
        if carta.first().is_some_and(|&id| ao_protocol::PaqueteExtraCliente::es_extra(id)) {
            let mut r = ao_protocol::Reader::new(&carta);
            return match ao_protocol::PaqueteExtraCliente::decode(&mut r) {
                Ok(Some(ao_protocol::PaqueteExtraCliente::Comando { texto }))
                    if crate::cuentas_cliente::es_comando_de_cuenta(&texto)
                        && (!logueado || crate::codigos::es_comando(texto.split(' ').next().unwrap_or(""))) =>
                {
                    self.comando_de_cuenta(ui, &texto);
                    true
                }
                _ => false,
            };
        }
        let ao_protocol::Decoded::Packet(p, _) = ao_protocol::decode_client(&carta) else { return false };
        let vale = match &p {
            ClientPacket::ConnectAccount { .. } | ClientPacket::CreateNewAccount { .. } => !logueado,
            ClientPacket::ChangePassword { .. } => logueado,
            _ => false,
        };
        if !vale {
            return false;
        }
        if let Err(e) = self.dispatch(ui, p) {
            tracing::error!("Error: {} [{e}] - UserIndex: {ui} - producido al manejar un sobre", e.number());
            return false;
        }
        true
    }

    fn dispatch(&mut self, ui: i16, p: ClientPacket) -> VbResult<Flow> {
        if !self.battle_deja_pasar(ui, &p)? {
            return Ok(Flow::Next);
        }
        match p {
            ClientPacket::ConnectAccount {
                user_name,
                user_password,
            } => {
                self.conectar_cuenta(ui, &user_name, &user_password)?;
            }
            ClientPacket::CreateNewAccount {
                user_name,
                user_password,
                user_email,
                user_answer,
                user_question,
            } => {
                self.crear_cuenta(
                    ui,
                    &user_name,
                    &user_password,
                    &user_email,
                    &user_answer,
                    user_question,
                );
            }
            ClientPacket::LoginExistingChar { user_name, cuenta } => {
                let cuenta = ao_data::accounts::normalize_name(&cuenta);
                self.handle_login_existing_char(ui, &user_name, &cuenta)?;
            }
            ClientPacket::LoginNewChar {
                user_name,
                account,
                race,
                gender,
                class,
                skills,
                homeland,
                fuerza,
                agilidad,
                carisma,
                constitucion,
                inteligencia,
                cabeza,
            } => {
                if self.data.server_ini.puede_crear_personajes == 0 {
                    self.write_error_msg(
                        ui,
                        "La creacion de personajes en este servidor se ha deshabilitado.",
                    );
                    self.flush_buffer(ui);
                    return Ok(Flow::NoConsume);
                }
                if self.data.server_ini.server_solo_gms != 0 {
                    self.write_error_msg(
                        ui,
                        "Servidor restringido a administradores. Consulte la página oficial o el foro oficial para mas información.",
                    );
                    self.flush_buffer(ui);
                    return Ok(Flow::NoConsume);
                }
                // Como se escribió al entrar: con minúsculas o espacios es la misma cuenta.
                let account = ao_data::accounts::normalize_name(&account);
                if !self.cuenta_permitida(ui, &account) {
                    return Ok(Flow::Next);
                }
                self.connect_new_user(
                    ui,
                    &user_name,
                    &account,
                    race,
                    gender,
                    class,
                    &skills,
                    "",
                    homeland,
                    fuerza,
                    agilidad,
                    inteligencia,
                    carisma,
                    constitucion,
                    cabeza,
                )?;
            }
            ClientPacket::Talk { chat, talk_mode } => match talk_mode {
                1 => self.talk_normal(ui, &chat),
                2 => self.talk_gritar(ui, &chat),
                // D-648: ';' es el mismo chat global de D-175, con su silencio, nivel, espera y registro.
                3 if self.opts.chat_global => self.chat_global(ui, &chat),
                3 => self.talk_global(ui, &chat),
                _ => {}
            },
            ClientPacket::Whisper {
                target_char_index,
                chat,
            } => self.handle_whisper(ui, target_char_index, &chat)?,
            ClientPacket::Walk { heading } => self.handle_walk(ui, heading as i32)?,
            ClientPacket::RequestPositionUpdate => self.write_pos_update(ui),
            ClientPacket::ChangeHeading { heading } => self.handle_change_heading(ui, heading)?,
            ClientPacket::Online => self.handle_online(ui),
            ClientPacket::Quit => self.handle_quit(ui),
            ClientPacket::Attack => self.handle_attack(ui)?,
            ClientPacket::PickUp => self.handle_pick_up(ui)?,
            ClientPacket::CombatModeToggle => self.handle_combat_mode_toggle(ui),
            ClientPacket::SafeToggle => self.handle_safe_toggle(ui),
            ClientPacket::ResuscitationSafeToggle => self.handle_resuscitation_toggle(ui),
            ClientPacket::Drop { slot, amount } => self.handle_drop(ui, slot, amount)?,
            ClientPacket::UseItem { slot } => self.handle_use_item(ui, slot)?,
            ClientPacket::EquipItem { item_slot } => self.handle_equip_item(ui, item_slot),
            ClientPacket::CastSpell { spell } => self.handle_cast_spell(ui, spell),
            ClientPacket::LeftClick { x, y } => {
                let map = self.users[ui as usize].pos.map;
                self.look_at_tile(ui, map, x as i16, y as i16)?
            }
            ClientPacket::WorkLeftClick { x, y, skill } => {
                self.handle_work_left_click(ui, x as i16, y as i16, skill)?
            }
            ClientPacket::SpellInfo { spell_slot } => self.handle_spell_info(ui, spell_slot),
            ClientPacket::MoveSpell { unused, unused2 } => {
                // (ReadBoolean → dir, ReadByte → slot)
                self.desplazar_hechizo(ui, if unused { 1 } else { -1 }, unused2 as i32)
            }
            ClientPacket::CommerceEnd => self.handle_commerce_end(ui),
            ClientPacket::UserCommerceEnd => self.handle_user_commerce_end(ui)?,
            ClientPacket::UserCommerceOk => self.aceptar_comercio_usu(ui)?,
            ClientPacket::UserCommerceReject => self.handle_user_commerce_reject(ui)?,
            ClientPacket::CommerceBuy { slot, amount } => {
                self.handle_commerce_buy(ui, slot, amount)?
            }
            ClientPacket::CommerceSell { slot, amount } => {
                self.handle_commerce_sell(ui, slot, amount)?
            }
            ClientPacket::UserCommerceOffer { slot, amount } => {
                self.handle_user_commerce_offer(ui, slot, amount)?
            }
            ClientPacket::CommerceStart => self.handle_commerce_start(ui)?,
            ClientPacket::Work { skill } => self.handle_work(ui, skill),
            ClientPacket::CraftBlacksmith { item } => self.handle_craft_blacksmith(ui, item)?,
            ClientPacket::CraftCarpenter { item } => self.handle_craft_carpenter(ui, item)?,
            ClientPacket::Meditate => self.handle_meditate(ui),
            ClientPacket::Enlist => self.handle_enlist(ui)?,
            ClientPacket::Information => self.handle_information(ui)?,
            ClientPacket::Reward => self.handle_reward(ui)?,
            ClientPacket::LeaveFaction => self.handle_leave_faction(ui)?,
            ClientPacket::PetStand => self.handle_pet_stand(ui)?,
            ClientPacket::PetFollow => self.handle_pet_follow(ui)?,
            ClientPacket::TrainList => self.handle_train_list(ui)?,
            ClientPacket::Train { pet_index } => self.handle_train(ui, pet_index)?,
            ClientPacket::PartyLeave => self.salir_de_party(ui)?,
            ClientPacket::PartyCreate => {
                if self.puede_crear_party(ui) {
                    self.crear_party(ui)?;
                }
            }
            ClientPacket::PartyJoin => self.solicitar_ingreso_a_party(ui)?,
            ClientPacket::PartyMessage { chat } => self.handle_party_message(ui, &chat)?,
            ClientPacket::PartyOnline => self.online_party(ui)?,
            ClientPacket::PartyKick { user_name } => self.handle_party_kick(ui, &user_name)?,
            ClientPacket::PartySetLeader { user_name } => {
                self.handle_party_set_leader(ui, &user_name)?
            }
            ClientPacket::PartyAcceptMember { user_name } => {
                self.handle_party_accept_member(ui, &user_name)?
            }
            ClientPacket::DoubleClick { x, y } => {
                let map = self.users[ui as usize].pos.map;
                // `Accion` tiene `On Error Resume Next`: un error nunca sale de ahí.
                if let Err(e) = self.accion(ui, map, x as i16, y as i16) {
                    tracing::debug!("Accion: {}", e);
                }
            }
            ClientPacket::ForumPost { title, msg } => self.handle_forum_post(ui, &title, &msg)?,
            ClientPacket::BankEnd => self.handle_bank_end(ui),
            ClientPacket::BankStart => self.handle_bank_start(ui)?,
            ClientPacket::BankExtractItem { slot, amount } => {
                self.handle_bank_extract_item(ui, slot, amount)?
            }
            ClientPacket::BankDeposit { slot, amount } => {
                self.handle_bank_deposit(ui, slot, amount)?
            }
            ClientPacket::BankExtractGold { amount } => {
                self.handle_bank_extract_gold(ui, amount)?
            }
            ClientPacket::BankDepositGold { amount } => {
                self.handle_bank_deposit_gold(ui, amount)?
            }
            ClientPacket::CentinelReport { clave } => {
                // `HandleCentinelReport` (Protocol.bas:5565).
                self.centinela_check_clave(ui, clave)?
            }
            other => {
                let Some(other) = self.handle_guild_packet(ui, other)? else {
                    return Ok(Flow::Next);
                };
                let Some(other) = self.handle_gm_a_packet(ui, other)? else {
                    return Ok(Flow::Next);
                };
                let Some(other) = self.handle_gm_b_packet(ui, other)? else {
                    return Ok(Flow::Next);
                };
                let Some(other) = self.handle_user_cmd_packet(ui, other)? else {
                    return Ok(Flow::Next);
                };
                tracing::debug!(
                    "Paquete {} ({:?}) todavía no portado: se ignora",
                    other.id(),
                    ClientPacket::name_of(other.id())
                );
            }
        }
        Ok(Flow::Next)
    }

    /// Chequeo opcional `login_estricto` (D-020): la cuenta debe ser la autenticada con
    /// contraseña en esta conexión. Si falla, se rechaza como "no es de su cuenta".
    fn cuenta_permitida(&mut self, ui: i16, account: &str) -> bool {
        if !self.opts.login_estricto {
            return true;
        }
        let ok = self.users[ui as usize]
            .cuenta_autenticada
            .as_deref()
            .is_some_and(|c| c == ao_data::accounts::normalize_name(account));
        if !ok {
            self.write_error_msg(
                ui,
                "El personaje que con el que intenta conectarse no es de su cuenta.",
            );
            self.flush_buffer(ui);
            self.close_socket(ui, true);
        }
        ok
    }

    /// `HandleLoginExistingChar` (Protocol.bas:1289).
    fn handle_login_existing_char(&mut self, ui: i16, name: &str, cuenta: &str) -> VbResult<()> {
        if !crate::tcp::ascii_validos(name) {
            self.write_error_msg(ui, "Nombre invalido.");
            self.flush_buffer(ui);
            self.close_socket(ui, true);
            return Ok(());
        }
        let path = self.paths.charfile(name);
        if !path.exists() {
            self.write_error_msg(ui, "El personaje no existe.");
            self.flush_buffer(ui);
            self.close_socket(ui, true);
            return Ok(());
        }
        // BANCheck (Admin.bas:228): val(GetVar(..., "FLAGS", "Ban")) = 1.
        let ban = vb6compat::ini::ProfileFile::load(&path).get("FLAGS", "Ban");
        if vb6compat::strings::val(&ban) == 1.0 {
            self.write_error_msg(
                ui,
                "Se te ha prohibido la entrada a Argentum debido a tu mal comportamiento. Puedes consultar el reglamento y el sistema de soporte desde www.argentumonline.com.ar",
            );
            return Ok(());
        }
        if !self.cuenta_permitida(ui, cuenta) {
            return Ok(());
        }
        self.connect_user(ui, name, cuenta)
    }

    /// `CharIndexToUserIndex` (Characters.bas:36).
    pub fn char_index_to_user_index(&self, ci: i16) -> VbResult<i16> {
        let ui = self.char_list_get(ci)?;
        if ui < 1 || ui > self.max_users {
            return Ok(0);
        }
        if self.users[ui as usize].ch.char_index != ci {
            return Ok(0);
        }
        Ok(ui)
    }

    /// `EstaPCarea` (TCP.bas:752).
    pub fn esta_pc_area(&self, a: i16, b: i16) -> VbResult<bool> {
        let p = self.users[a as usize].pos;
        let br = self.borders;
        for y in (p.y - br.min_y + 1)..=(p.y + br.min_y - 1) {
            for x in (p.x - br.min_x + 1)..=(p.x + br.min_x - 1) {
                if self.tile(p.map, x, y)?.user_index == b {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// `HandleWhisper` (Protocol.bas:1493).
    fn handle_whisper(&mut self, ui: i16, target_ci: i16, chat: &str) -> VbResult<()> {
        // D-144: el destino no es un usuario (un NPC, o ya no está): avisar en vez de cortar.
        let target = if self.opts.susurro_sin_destino {
            self.char_index_to_user_index(target_ci).unwrap_or(0)
        } else {
            self.char_index_to_user_index(target_ci)?
        };
        if self.opts.susurro_sin_destino
            && (target <= 0 || !self.users[target as usize].flags.user_logged)
        {
            self.write_console_msg(1, ui, "Usuario inexistente.", font::INFO);
            return Ok(());
        }
        // UserList(INVALID_INDEX = 0) ⇒ error 9 (UserList es 1 To MaxUsers).
        let target_priv = self.user(target as i32)?.flags.privilegios;
        let me = &self.users[ui as usize];
        let my_priv = me.flags.privilegios;
        if me.flags.muerto != 0 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estas muerto!! Los muertos no pueden comunicarse con el mundo de los vivos. ",
                font::INFO,
            );
            return Ok(());
        }
        if target_priv & (player_type::DIOS | player_type::ADMIN) != 0
            && my_priv & (player_type::USER | player_type::CONSEJERO | player_type::SEMI_DIOS) != 0
        {
            self.write_console_msg(
                1,
                ui,
                "No puedes susurrarle a los Dioses y Admins.",
                font::INFO,
            );
        } else if my_priv & player_type::USER != 0 && (!target_priv & player_type::USER) != 0 {
            self.write_console_msg(1, ui, "No puedes susurrarle a los GMs.", font::INFO);
        } else if !self.esta_pc_area(ui, target)? {
            self.write_console_msg(1, ui, "Estas muy lejos del usuario.", font::INFO);
        } else {
            let (myname, ci) = {
                let u = &self.users[ui as usize];
                (u.name.clone(), u.ch.char_index)
            };
            let tname = self.users[target as usize].name.clone();
            if my_priv & (player_type::CONSEJERO | player_type::SEMI_DIOS) != 0 {
                tracing::info!(target: "gm", "{}: Le dijo a '{}' {}", myname, tname, chat);
            }
            if !chat.is_empty() {
                self.write(ui, &chat_over_head(chat, ci, VB_BLUE));
                self.write(target, &chat_over_head(chat, ci, VB_BLUE));
                self.flush_buffer(target);
                if my_priv & (player_type::USER | player_type::CONSEJERO) != 0 {
                    let p = chat_over_head(&format!("a {tname}> {chat}"), ci, VB_YELLOW);
                    self.send_data(SendTarget::ToAdminsAreaButConsejeros, ui, &p);
                }
            }
        }
        Ok(())
    }

    /// `ParticleToLevel` (GameLogic.bas:1254).
    pub fn particle_to_level(&self, ui: i16) -> i16 {
        let u = &self.users[ui as usize];
        let elv = u.stats.elv;
        let f = &u.faccion;
        if elv < 13 {
            42
        } else if elv < 25 {
            81
        } else if elv < 35 {
            41
        } else if elv < 50 {
            39
        } else if elv == 57 {
            36
        } else if elv == 59 {
            26
        } else if elv == 60 {
            if f.renegado == 50 {
                109
            } else if f.ciudadano == 50 {
                113
            } else if f.republicano == 50 {
                110
            } else if f.armada_real == 50 {
                112
            } else if f.fuerzas_caos == 50 {
                108
            } else if f.milicia == 50 {
                110
            } else {
                107
            }
        } else {
            107
        }
    }

    /// `HandleWalk` (Protocol.bas:1586).
    fn handle_walk(&mut self, ui: i16, h: i32) -> VbResult<()> {
        self.users[ui as usize].flags.times_walk += 1;
        self.cancel_exit(ui);
        if self.users[ui as usize].flags.paralizado == 0 {
            if self.users[ui as usize].flags.meditando {
                let ci = {
                    let u = &mut self.users[ui as usize];
                    u.flags.meditando = false;
                    u.ch.fx = 0;
                    u.ch.loops = 0;
                    u.ch.char_index
                };
                self.write(ui, &ao_protocol::ServerPacket::MeditateToggle);
                self.write_console_msg(1, ui, "Dejas de meditar.", font::INFO);
                let particle = self.particle_to_level(ui);
                self.send_data(
                    SendTarget::ToPCArea,
                    ui,
                    &ao_protocol::ServerPacket::DestCharParticle {
                        particle,
                        char_index: ci,
                    },
                );
            } else if self.opts.combate_sincronizado && self.users[ui as usize].flags.descansar {
                // D-330: los clientes no mueven al personaje descansando; el VB6 sí lo movía acá
                // y quedaban a una baldosa de distancia. Como meditando: sólo deja de descansar.
                self.users[ui as usize].flags.descansar = false;
                self.write(ui, &ao_protocol::ServerPacket::RestOK);
                self.write_console_msg(1, ui, "Has dejado de descansar.", font::INFO);
            } else if !self.paso_permitido(ui) {
                // D-285: más rápido de lo que camina el cliente.
                self.write_pos_update(ui);
            } else {
                let antes = self.users[ui as usize].pos;
                // D-284: sube o baja del barco si el paso cruza la costa.
                self.navegacion_al_caminar(ui, h)?;
                self.move_user_char(ui, h)?;
                if self.users[ui as usize].pos != antes {
                    // D-286: bajo techo o en un dungeon no se anda montado.
                    self.desmontar_si_corresponde(ui)?;
                }
                if self.opts.skills_montar_navegar && self.users[ui as usize].pos != antes {
                    self.skill_por_andar(ui)?;
                }
                if self.users[ui as usize].flags.entrenando == 1 {
                    self.write_console_msg(1, ui, "Dejas a trabajar...", font::INFO);
                    self.users[ui as usize].flags.entrenando = 0;
                }
                if self.users[ui as usize].flags.descansar {
                    self.users[ui as usize].flags.descansar = false;
                    self.write(ui, &ao_protocol::ServerPacket::RestOK);
                    self.write_console_msg(1, ui, "Has dejado de descansar.", font::INFO);
                }
            }
        } else {
            if self.users[ui as usize].flags.ultimo_mensaje != 1 {
                self.users[ui as usize].flags.ultimo_mensaje = 1;
                self.write_console_msg(
                    1,
                    ui,
                    "No podes moverte porque estas paralizado.",
                    font::INFO,
                );
            }
            self.users[ui as usize].flags.count_sh = 0;
            // D-330: si el paso salió antes de que llegara el `ParalizeOK`, el cliente ya movió
            // al personaje: se le confirma dónde está.
            if self.opts.combate_sincronizado {
                self.write_pos_update(ui);
            }
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.empollando(ui)?;
        } else {
            let u = &mut self.users[ui as usize];
            u.flags.esta_empo = 0;
            u.empo_cont = 0;
        }
        Ok(())
    }

    /// `HandleChangeHeading` (Protocol.bas:2924).
    fn handle_change_heading(&mut self, ui: i16, h: u8) -> VbResult<()> {
        let u = &self.users[ui as usize];
        if u.flags.paralizado == 1 && u.flags.inmovilizado == 0 {
            let (mut dx, mut dy) = (0i16, 0i16);
            match h as i32 {
                heading::NORTH => dy = -1,
                heading::EAST => dx = 1,
                heading::SOUTH => dy = 1,
                heading::WEST => dx = -1,
                _ => {}
            }
            let nav = u.flags.navegando != 0;
            let p = u.pos;
            if self.legal_pos(p.map, p.x + dx, p.y + dy, nav, !nav)? {
                return Ok(());
            }
        }
        if h > 0 && h < 5 {
            let c = self.users[ui as usize].ch;
            self.users[ui as usize].ch.heading = h as i32;
            self.change_user_char(
                ui,
                c.body,
                c.head,
                h,
                c.weapon_anim,
                c.shield_anim,
                c.casco_anim,
            );
        }
        Ok(())
    }

    /// `HandleOnline` (Protocol.bas:4552).
    fn handle_online(&mut self, ui: i16) {
        let mut list = String::new();
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            if u.flags.privilegios != 0 {
                list.push_str(&u.name);
                list.push_str(", ");
            }
        }
        if list.chars().count() > 2 {
            let n = list.chars().count() - 2;
            list = list.chars().take(n).collect();
        }
        self.write_console_msg(
            1,
            ui,
            &format!("Servidor> Usúarios Online: {list}"),
            font::INFO,
        );
    }

    /// `HandleQuit` (Protocol.bas:4580).
    fn handle_quit(&mut self, ui: i16) {
        if self.users[ui as usize].flags.paralizado == 1 {
            self.write_console_msg(1, ui, "No puedes salir estando paralizado.", font::WARNING);
            return;
        }
        let t = self.users[ui as usize].com_usu.dest_usu;
        if t > 0 {
            if self.users[t as usize].flags.user_logged
                && self.users[t as usize].com_usu.dest_usu == ui
            {
                self.write_console_msg(1, t, "Comercio cancelado por el otro usuario", font::TALK);
                self.fin_comerciar_usu(t);
            }
            self.write_console_msg(1, ui, "Comercio cancelado. ", font::TALK);
            self.fin_comerciar_usu(ui);
        }
        self.cerrar_usuario(ui);
    }
}

// ------------------------------------------------------------------ combate e inventario
impl World {
    /// `HandleAttack` (Protocol.bas:1696).
    fn handle_attack(&mut self, ui: i16) -> VbResult<()> {
        {
            let u = &self.users[ui as usize];
            if u.flags.muerto == 1 {
                self.write_console_msg(
                    1,
                    ui,
                    "¡¡No podes atacar a nadie porque estas muerto!!.",
                    crate::send::font::INFO,
                );
                return Ok(());
            }
            if !u.flags.modo_combate {
                self.write_console_msg(
                    1,
                    ui,
                    "No estás en modo de combate, presiona la tecla \"C\" para pasar al modo combate.",
                    crate::send::font::INFO,
                );
                return Ok(());
            }
            if u.flags.meditando {
                return Ok(());
            }
        }
        let w = self.users[ui as usize].invent.weapon_eqp_obj_index;
        if w > 0 && (self.obj(w)?.proyectil == 1 || self.arrojadiza(w)) {
            self.write_console_msg(
                1,
                ui,
                "No podés usar así esta arma.",
                crate::send::font::INFO,
            );
            return Ok(());
        }
        self.cancel_exit(ui);
        self.usuario_ataca(ui)?;
        let u = &mut self.users[ui as usize];
        if u.flags.oculto > 0 && u.flags.admin_invisible == 0 {
            u.flags.oculto = 0;
            u.counters.tiempo_oculto = 0;
            if u.flags.invisible == 0 {
                let ci = u.ch.char_index;
                self.send_data(
                    crate::send::SendTarget::ToPCArea,
                    ui,
                    &ServerPacket::SetInvisible {
                        char_index: ci,
                        invisible: false,
                    },
                );
                self.write_console_msg(
                    1,
                    ui,
                    "¡Has vuelto a ser visible!",
                    crate::send::font::INFO,
                );
            }
        }
        Ok(())
    }

    /// `HandlePickUp` (Protocol.bas:1755).
    fn handle_pick_up(&mut self, ui: i16) -> VbResult<()> {
        let f = &self.users[ui as usize].flags;
        if f.muerto == 1 {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estás muerto!! Los muertos no pueden tomar objetos.",
                crate::send::font::INFO,
            );
            return Ok(());
        }
        if f.privilegios & player_type::CONSEJERO != 0
            && (!f.privilegios & player_type::ROLE_MASTER) != 0
        {
            self.write_console_msg(
                1,
                ui,
                "No puedes tomar ningun objeto.",
                crate::send::font::INFO,
            );
            return Ok(());
        }
        self.get_obj(ui)
    }

    /// `HanldeCombatModeToggle` (Protocol.bas:1787).
    fn handle_combat_mode_toggle(&mut self, ui: i16) {
        let msg = if self.users[ui as usize].flags.modo_combate {
            crate::modos::SALE_COMBATE
        } else {
            crate::modos::ENTRA_COMBATE
        };
        self.write_console_msg(1, ui, msg, crate::send::font::INFO);
        let f = &mut self.users[ui as usize].flags;
        f.modo_combate = !f.modo_combate;
    }

    /// `HandleSafeToggle` (Protocol.bas:1813).
    fn handle_safe_toggle(&mut self, ui: i16) {
        if self.users[ui as usize].flags.seguro {
            self.write(ui, &ServerPacket::SafeModeOff);
        } else {
            self.write(ui, &ServerPacket::SafeModeOn);
        }
        let f = &mut self.users[ui as usize].flags;
        f.seguro = !f.seguro;
    }

    /// `HandleResuscitationToggle` (Protocol.bas:1837).
    fn handle_resuscitation_toggle(&mut self, ui: i16) {
        let f = &mut self.users[ui as usize].flags;
        f.seguro_resu = !f.seguro_resu;
        if f.seguro_resu {
            self.write(ui, &ServerPacket::ResuscitationSafeOn);
        } else {
            self.write(ui, &ServerPacket::ResuscitationSafeOff);
        }
    }

    /// `HandleDrop` (Protocol.bas:2014).
    fn handle_drop(&mut self, ui: i16, slot: u8, amount: i32) -> VbResult<()> {
        let (nav, muerto, privs, pos) = {
            let u = &self.users[ui as usize];
            (
                u.flags.navegando,
                u.flags.muerto,
                u.flags.privilegios,
                u.pos,
            )
        };
        if nav == 1
            || muerto == 1
            || (privs & player_type::CONSEJERO != 0 && (!privs & player_type::ROLE_MASTER) != 0)
        {
            return Ok(());
        }
        // D-439: el oro llega con el `FLAGORO` de la conexión (26, o 44 con 36 casillas).
        if slot == self.users[ui as usize].invent.flag_oro() {
            if amount > 100000 {
                return Ok(());
            }
            self.tirar_oro(amount, ui);
            let gld = self.users[ui as usize].stats.gld;
            self.write(ui, &ServerPacket::UpdateGold { gld });
        } else if self.users[ui as usize].invent.valido(slot as i32) {
            if self.users[ui as usize].invent.object[(slot - 1) as usize].obj_index == 0 {
                return Ok(());
            }
            // `num As Integer`: un Long fuera de rango da error 6.
            let num = vb6compat::num::long_to_int(amount)?;
            self.drop_obj(ui, slot, num, pos.map, pos.x, pos.y)?;
        }
        Ok(())
    }

    /// `HandleUseItem` (Protocol.bas:2251).
    fn handle_use_item(&mut self, ui: i16, slot: u8) -> VbResult<()> {
        // D-439: si la casilla quedó vacía porque lo recién equipado pasó a su ranura, se usa
        // la ranura (equipar y usar seguidos, como el doble clic del cliente).
        let slot = self.redireccion_de_uso(ui, slot);
        if self.users[ui as usize].invent.valido(slot as i32)
            && self.users[ui as usize].invent.object[(slot - 1) as usize].obj_index == 0
        {
            return Ok(());
        }
        if self.users[ui as usize].flags.meditando {
            return Ok(());
        }
        // D-439: con las ranuras de equipo, la barca, la montura y la runa pasan a su ranura.
        let slot = self.a_ranura_al_usar(ui, slot)?;
        self.use_inv_item(ui, slot)
    }

    /// `HandleEquipItem` (Protocol.bas:2885).
    fn handle_equip_item(&mut self, ui: i16, slot: u8) {
        // D-071: la runa también anda muerto.
        let es_runa = self.opts.runa_muerto && self.users[ui as usize].invent.valido(slot as i32) && {
            let oi = self.users[ui as usize].invent.object[(slot - 1) as usize].obj_index;
            oi > 0
                && self
                    .data
                    .objs
                    .get(oi as i32)
                    .is_ok_and(|o| o.obj_type == ao_data::consts::obj_type::OT_RUNA)
        };
        if self.users[ui as usize].flags.muerto == 1 && !es_runa {
            self.write_console_msg(
                1,
                ui,
                "¡¡Estás muerto!! Sólo podés usar items cuando estás vivo.",
                crate::send::font::INFO,
            );
            return;
        }
        if !self.users[ui as usize].invent.valido(slot as i32) {
            return;
        }
        if self.users[ui as usize].invent.object[(slot - 1) as usize].obj_index == 0 {
            return;
        }
        // D-439: con las ranuras de equipo, lo equipado pasa a su ranura.
        self.equipar_con_ranuras(ui, slot);
    }
}

// ------------------------------------------------------------------ hechizos y trabajo
impl World {
    /// `HandleCastSpell` (Protocol.bas:2066): sólo selecciona el hechizo.
    fn handle_cast_spell(&mut self, ui: i16, spell: u8) {
        if self.users[ui as usize].flags.muerto == 1 {
            self.write_console_msg(1, ui, "¡¡Estas muerto!!.", crate::send::font::INFO);
            return;
        }
        let f = &mut self.users[ui as usize].flags;
        f.hechizo = spell as i16;
        if f.hechizo < 1 || f.hechizo > ao_data::consts::MAXUSERHECHIZOS as i16 {
            f.hechizo = 0;
        }
    }

    /// `HandleSpellInfo` (Protocol.bas:2837).
    fn handle_spell_info(&mut self, ui: i16, slot: u8) {
        if !(1..=ao_data::consts::MAXUSERHECHIZOS).contains(&slot) {
            self.write_console_msg(
                1,
                ui,
                "¡Primero selecciona el hechizo.!",
                crate::send::font::INFO,
            );
            return;
        }
        let spell = self.users[ui as usize].stats.user_hechizos[(slot - 1) as usize];
        if spell > 0 && spell < self.data.spells.num() + 1 {
            if let Ok(h) = self.data.spells.get(spell as i32) {
                // D-579: además de lo que decía el VB6, qué hace a tu nivel, cuánto dura y a quién se le lanza.
                use ao_data::ficha_hechizo as ficha;
                let i = &self.data.server_ini.intervalos;
                let d = ficha::Duraciones::de(i.intervalo_paralizado, i.intervalo_invisible, i.timer_ai, self.opts.paralisis_criaturas_ms);
                let npc = |n: i32| self.data.npcs_dat.as_ref().map(|r| r.get_value(&format!("NPC{n}"), "Name")).filter(|s| !s.is_empty());
                let obj = |n: i32| self.data.objs.get(n).ok().map(|o| o.name.clone());
                let mut msg = format!("{}\r\n{}\r\n", h.nombre, h.desc);
                for l in ficha::efectos(h, &d, self.users[ui as usize].stats.elv, &npc, &obj) {
                    msg += &format!("{l}.\r\n");
                }
                msg += &format!("Se lanza sobre {}.\r\n{}.", ficha::objetivo(h), ficha::costo(h, Some(self.users[ui as usize].clase)));
                let gasta = self.mana_que_gasta(ui, h);
                if !h.es_habilidad() && gasta < h.mana_de(self.users[ui as usize].clase) {
                    msg += &format!(" Con tu báculo, {gasta} de maná.");
                }
                self.write_console_msg(1, ui, &msg, crate::send::font::INFO);
            }
        }
    }

    /// `HandleWorkLeftClick` (Protocol.bas:2351). Fase 5.2: proyectiles y magia;
    /// el resto de los oficios está en `oficios.rs`.
    fn handle_work_left_click(&mut self, ui: i16, x: i16, y: i16, sk: u8) -> VbResult<()> {
        use crate::consts::{RANGO_VISION_X, RANGO_VISION_Y};
        use crate::send::font;
        use ao_data::consts::{gender, obj_type as ot, skill};
        {
            let u = &self.users[ui as usize];
            if u.flags.muerto == 1 || u.flags.descansar || u.flags.meditando {
                return Ok(());
            }
            let map = u.pos.map;
            if !self.in_map_bounds(map, x, y) {
                return Ok(());
            }
        }
        if !self.in_rango_vision(ui, x, y) {
            self.write_pos_update(ui);
            return Ok(());
        }
        self.cancel_exit(ui);
        match sk {
            skill::ARROJADIZAS if self.opts.arrojadizas => {
                // D-523: si eligió unas boleadoras, van ésas.
                if !self.lanzar_boleadoras(ui, x, y)? {
                    self.lanzar_arrojadiza(ui, x, y)?
                }
            }
            skill::PROYECTILES => {
                if !self.intervalo_permite_atacar(ui, false) {
                    return Ok(());
                }
                if !self.intervalo_permite_lanzar_spell(ui, false) {
                    return Ok(());
                }
                if !self.intervalo_permite_usar_arcos(ui, true) {
                    return Ok(());
                }
                let (dummy, w_slot, m_slot) = {
                    let inv = &self.users[ui as usize].invent;
                    let d = if inv.weapon_eqp_obj_index == 0
                        || !inv.valido(inv.weapon_eqp_slot as i32)
                        || !inv.valido(inv.municion_eqp_slot as i32)
                        || inv.municion_eqp_obj_index == 0
                    {
                        1
                    } else if self.obj(inv.weapon_eqp_obj_index)?.proyectil != 1 {
                        2
                    } else if self.obj(inv.municion_eqp_obj_index)?.obj_type != ot::OT_FLECHAS
                        || inv.slot(inv.municion_eqp_slot as i32)?.amount < 1
                    {
                        1
                    } else {
                        0
                    };
                    (d, inv.weapon_eqp_slot, inv.municion_eqp_slot)
                };
                if dummy != 0 {
                    if dummy == 1 {
                        self.write_console_msg(1, ui, "No tenés municiones.", font::INFO);
                        self.desequipar(ui, w_slot)?;
                    }
                    self.desequipar(ui, m_slot)?;
                    return Ok(());
                }
                if self.users[ui as usize].stats.min_sta >= 10 {
                    let r = self.rng.random_number(1, 10);
                    self.quitar_sta(ui, r as i16)?;
                } else {
                    let msg = if self.users[ui as usize].genero == gender::HOMBRE as i32 {
                        "Estas muy cansado para luchar."
                    } else {
                        "Estas muy cansada para luchar."
                    };
                    self.write_console_msg(1, ui, msg, font::INFO);
                    return Ok(());
                }
                let map = self.users[ui as usize].pos.map;
                self.look_at_tile_con(ui, map, x, y, crate::gamelogic::Mira::Ataque)?;
                let (tu, tn, my) = {
                    let u = &self.users[ui as usize];
                    (u.flags.target_user, u.flags.target_npc, u.pos)
                };
                if tu > 0 {
                    if (self.user(tu as i32)?.pos.y - my.y).abs() > RANGO_VISION_Y {
                        self.write_console_msg(
                            1,
                            ui,
                            "Estás demasiado lejos para atacar.",
                            font::WARNING,
                        );
                        return Ok(());
                    }
                    if tu == ui {
                        self.write_console_msg(
                            1,
                            ui,
                            "¡No puedes atacarte a vos mismo!",
                            font::INFO,
                        );
                        return Ok(());
                    }
                    if !self.puede_atacar(ui, tu)? {
                        return Ok(());
                    }
                    self.usuario_ataca_usuario(ui, tu)?;
                } else if tn > 0 {
                    let np = self.npc(tn as i32)?.pos;
                    // El original usa `And` (ambos ejes fuera de rango), R-040.
                    if (np.y - my.y).abs() > RANGO_VISION_Y && (np.x - my.x).abs() > RANGO_VISION_X
                    {
                        self.write_console_msg(
                            1,
                            ui,
                            "Estas demasiado lejos para atacar.",
                            font::WARNING,
                        );
                        return Ok(());
                    }
                    if self.npcs[tn as usize].attackable != 0 {
                        self.usuario_ataca_npc(ui, tn)?;
                    }
                }
                let slot = self.users[ui as usize].invent.municion_eqp_slot;
                self.quitar_user_inv_item(ui, slot, 1)?;
                {
                    let inv = &mut self.users[ui as usize].invent;
                    let o = *inv.slot(slot as i32)?;
                    if o.amount > 0 {
                        inv.municion_eqp_slot = slot;
                        inv.municion_eqp_obj_index = o.obj_index;
                        inv.slot_mut(slot as i32)?.equipped = 1;
                    } else {
                        inv.municion_eqp_slot = 0;
                        inv.municion_eqp_obj_index = 0;
                    }
                }
                self.update_user_inv(false, ui, slot)?;
            }
            skill::MAGIA => {
                let (map, pos) = {
                    let u = &self.users[ui as usize];
                    (u.pos.map, u.pos)
                };
                if self.map_info(map)?.magia_sin_efecto > 0 {
                    self.write_console_msg(
                        1,
                        ui,
                        "Una fuerza oscura te impide canalizar tu energía",
                        font::FIGHT,
                    );
                    return Ok(());
                }
                let st = &self.users[ui as usize];
                let h = st.stats.hechizo(st.flags.hechizo as i32).unwrap_or(0);
                self.look_at_tile_con(ui, map, x, y, crate::gamelogic::Mira::Hechizo(h))?;
                if (pos.x - x).abs() > RANGO_VISION_X || (pos.y - y).abs() > RANGO_VISION_Y {
                    let u = &self.users[ui as usize];
                    tracing::warn!(
                        target: "cheating",
                        "Ataque fuera de rango de {}({}/{}/{}) ip: {} a la posicion ({}/{}/{})",
                        u.name, map, pos.x, pos.y, u.ip, map, x, y
                    );
                    return Ok(());
                }
                // D-637: antes de los intervalos, así puede tirar otro enseguida.
                if self.hechizo_de_area_espera(ui, h) {
                    return Ok(());
                }
                if !self.intervalo_permite_usar_arcos(ui, false) {
                    return Ok(());
                }
                if self.opts.combo_estricto {
                    if !self.intervalo_permite_hechizo_combo(ui) {
                        return Ok(());
                    }
                } else if !self.intervalo_permite_golpe_magia(ui, true)
                    && !self.intervalo_permite_lanzar_spell(ui, true)
                {
                    return Ok(());
                }
                let h = self.users[ui as usize].flags.hechizo;
                if h > 0 {
                    self.lanzar_hechizo(h, ui)?;
                    self.users[ui as usize].flags.hechizo = 0;
                } else {
                    self.write_console_msg(
                        1,
                        ui,
                        "Primero selecciona el hechizo que quieres lanzar",
                        font::INFO,
                    );
                }
            }
            _ => self.work_left_click_oficio(ui, x, y, sk)?,
        }
        Ok(())
    }
}
