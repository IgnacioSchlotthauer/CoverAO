//! Envío de datos: modSendData.bas (`SendData` y sus destinos), `EnviarDatosASlot`
//! (TCP.bas:676), `FlushBuffer` (Protocol.bas:16080) y los `Write*` que escriben en el buffer
//! de salida del usuario (`outgoingData`, 10240 bytes).
//!
//! Orden de bytes en el socket: igual que el VB6, `SendData` manda **directo** al socket
//! mientras que los `Write*` se acumulan en `outgoingData` hasta el próximo `FlushBuffer`. Por
//! eso un `SendData` puede llegar antes que `Write*` anteriores del mismo usuario; acá se
//! respeta ese orden.

use crate::world::{NetCmd, World};
use ao_data::consts::player_type as pt;
use ao_data::objs::ARMAS_DEL_EXE;
use ao_protocol::{ByteQueue, ServerPacket};

/// `SendTarget` (modSendData.bas:33).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendTarget {
    ToAll = 1,
    ToMap,
    ToPCArea,
    ToAllButIndex,
    ToMapButIndex,
    ToGM,
    ToNPCArea,
    ToGuildMembers,
    ToAdmins,
    ToPCAreaButIndex,
    ToAdminsAreaButConsejeros,
    ToDiosesYclan,
    ToConsejo,
    ToClanArea,
    ToConsejoCaos,
    ToRolesMasters,
    ToDeadArea,
    ToCiudadanos,
    ToCriminales,
    ToPartyArea,
    ToReal,
    ToCaos,
    ToCiudadanosYRMs,
    ToCriminalesYRMs,
    ToRealYRMs,
    ToCaosYRMs,
}

/// Conversión implícita a `Byte` al escribir un paquete. En el VB6 un valor fuera de rango
/// daba error 6 a mitad del paquete (que quedaba truncado y desincronizaba al cliente); acá
/// se registra y se trunca (MIGRATION_LOG D-021).
pub fn to_u8(x: i32) -> u8 {
    match u8::try_from(x) {
        Ok(v) => v,
        Err(_) => {
            tracing::warn!("valor {x} fuera de rango Byte al escribir un paquete");
            x as u8
        }
    }
}

/// Codifica un paquete en bytes.
pub fn encode(p: &ServerPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    if let Err(e) = p.encode(&mut q) {
        // Sólo puede fallar por strings > 32767 bytes (desborde de Integer en el VB6).
        tracing::warn!("no se pudo codificar {p:?}: {e:?}");
        return Vec::new();
    }
    q.as_slice().to_vec()
}

/// Bytes para mandar con [`World::send_datos`]: los mismos a todos o, D-448, unos para los
/// clientes nuevos con saludo `version` o más y otros para el resto (el VB6 y los clientes
/// nuevos más viejos). Vacío = a ésos no se les manda nada.
#[derive(Debug, Clone, Copy)]
pub enum Datos<'a> {
    Todos(&'a [u8]),
    PorVersion { version: u8, nuevo: &'a [u8], viejo: &'a [u8] },
}

const GMS: i32 = pt::ADMIN | pt::DIOS | pt::SEMI_DIOS | pt::CONSEJERO;

impl World {
    /// `EnviarDatosASlot` + `WsApiEnviar` (UsarQueSocket = 1).
    pub fn enviar_datos_a_slot(&mut self, user_index: i16, datos: &[u8]) {
        if datos.is_empty() {
            return;
        }
        let (conn, valida, saliendo) = {
            let u = &self.users[user_index as usize];
            (u.conn_id, u.conn_id_valida, u.counters.saliendo)
        };
        if conn != -1 && valida {
            // `send()` no bloqueante: la capa de red encola todo (no hay WSAEWOULDBLOCK).
            match self.outbox.last_mut() {
                Some(NetCmd::Send(c, buf)) if *c == conn => buf.extend_from_slice(datos),
                _ => self.outbox.push(NetCmd::Send(conn, datos.to_vec())),
            }
        } else if conn != -1 && !valida && !saliendo {
            // Retorno = -1 ⇒ CloseSocketSL + Cerrar_Usuario.
            self.close_socket_sl(user_index);
            self.cerrar_usuario(user_index);
        }
    }

    /// [`enviar_datos_a_slot`](Self::enviar_datos_a_slot) eligiendo los bytes de [`Datos`]
    /// según el cliente de `user_index`.
    fn enviar_a(&mut self, user_index: i16, data: Datos<'_>) {
        let b = match data {
            Datos::Todos(b) => b,
            Datos::PorVersion { version, nuevo, viejo } => {
                let u = &self.users[user_index as usize];
                if u.cliente_nuevo && u.cliente_nuevo_version >= version {
                    nuevo
                } else {
                    viejo
                }
            }
        };
        self.enviar_datos_a_slot(user_index, b);
    }

    /// `FlushBuffer` (Protocol.bas:16080).
    pub fn flush_buffer(&mut self, user_index: i16) {
        let u = &mut self.users[user_index as usize];
        if u.outgoing_data.is_empty() {
            return;
        }
        let data = u.outgoing_data.as_slice().to_vec();
        u.outgoing_data.clear();
        self.enviar_datos_a_slot(user_index, &data);
    }

    /// Un `Write*` genérico: agrega el paquete al buffer de salida. Si no entra se hace
    /// `FlushBuffer` y se reintenta (`ErrHandler: If NotEnoughSpace Then Flush: Resume`).
    pub fn write(&mut self, user_index: i16, p: &ServerPacket) {
        let viejo = if self.users[user_index as usize].cliente_nuevo { None } else { self.para_el_exe(p) };
        let bytes = viejo.unwrap_or_else(|| encode(p));
        self.write_raw(user_index, &bytes);
    }

    /// `outgoingData.WriteASCIIStringFixed(datos)` con el manejo de falta de espacio.
    pub fn write_raw(&mut self, user_index: i16, bytes: &[u8]) {
        if bytes.is_empty() {
            return;
        }
        let ui = user_index as usize;
        if self.users[ui].outgoing_data.write_raw(bytes).is_ok() {
            return;
        }
        self.flush_buffer(user_index);
        if self.users[ui].outgoing_data.write_raw(bytes).is_err() {
            // Paquete más grande que el buffer: el VB6 entraba en un bucle Flush/Resume;
            // acá se manda directo.
            self.enviar_datos_a_slot(user_index, bytes);
        }
    }

    /// `SendData` (modSendData.bas:62). Tiene `On Error Resume Next`.
    pub fn send_data(&mut self, route: SendTarget, snd_index: i16, p: &ServerPacket) {
        let data = encode(p);
        match self.para_el_exe(p) {
            Some(viejo) => self.send_datos(route, snd_index, Datos::PorVersion { version: 0, nuevo: &data, viejo: &viejo }),
            None => self.send_data_raw(route, snd_index, &data),
        }
    }

    /// D-610: el mismo paquete para el `.exe` viejo, si lleva un arma que no conoce.
    fn para_el_exe(&self, p: &ServerPacket) -> Option<Vec<u8>> {
        let mut p = match p {
            ServerPacket::CharacterCreate { weapon, .. } | ServerPacket::CharacterChange { weapon, .. } if *weapon > ARMAS_DEL_EXE => p.clone(),
            _ => return None,
        };
        if let ServerPacket::CharacterCreate { weapon, .. } | ServerPacket::CharacterChange { weapon, .. } = &mut p {
            *weapon = self.data.objs.arma_del_exe(*weapon);
        }
        Some(encode(&p))
    }

    /// [`send_data`](Self::send_data) con el mensaje ya preparado.
    pub fn send_data_raw(&mut self, route: SendTarget, snd_index: i16, data: &[u8]) {
        self.send_datos(route, snd_index, Datos::Todos(data));
    }

    /// [`send_data_raw`](Self::send_data_raw) con bytes que pueden depender de la conexión
    /// ([`Datos`]).
    pub fn send_datos(&mut self, route: SendTarget, snd_index: i16, data: Datos<'_>) {
        use SendTarget::*;
        let last = self.last_user;
        match route {
            ToPCArea => self.send_to_user_area(snd_index, data, AreaFilter::All),
            ToAdmins => {
                for i in 1..=last {
                    let u = &self.users[i as usize];
                    if u.conn_id != -1 && u.flags.privilegios & GMS != 0 {
                        self.enviar_a(i, data);
                    }
                }
            }
            ToAll => {
                for i in 1..=last {
                    let u = &self.users[i as usize];
                    if u.conn_id != -1 && u.flags.user_logged {
                        self.enviar_a(i, data);
                    }
                }
            }
            ToAllButIndex => {
                for i in 1..=last {
                    let u = &self.users[i as usize];
                    if u.conn_id != -1 && i != snd_index && u.flags.user_logged {
                        self.enviar_a(i, data);
                    }
                }
            }
            ToMap => self.send_to_map_datos(snd_index, data),
            ToMapButIndex => self.send_to_map_but_index_datos(snd_index, data),
            ToGuildMembers | ToDiosesYclan => {
                self.send_to_guild(route, snd_index, data);
            }
            ToDeadArea => self.send_to_user_area(snd_index, data, AreaFilter::Dead),
            ToPCAreaButIndex => self.send_to_user_area(snd_index, data, AreaFilter::ButIndex),
            ToClanArea => self.send_to_user_area(snd_index, data, AreaFilter::Guild),
            ToPartyArea => self.send_to_user_area(snd_index, data, AreaFilter::Party),
            ToAdminsAreaButConsejeros => {
                self.send_to_user_area(snd_index, data, AreaFilter::AdminsButConsejeros)
            }
            ToNPCArea => self.send_to_npc_area(snd_index, data),
            ToConsejo => self.send_by_flag(data, |u| u.flags.privilegios & pt::ROYAL_COUNCIL != 0),
            ToConsejoCaos => {
                self.send_by_flag(data, |u| u.flags.privilegios & pt::CHAOS_COUNCIL != 0)
            }
            ToRolesMasters => {
                self.send_by_flag(data, |u| u.flags.privilegios & pt::ROLE_MASTER != 0)
            }
            ToCiudadanos => self.send_by_flag(data, |u| u.faccion.renegado == 0),
            ToCriminales => self.send_by_flag(data, |u| u.faccion.renegado != 0),
            ToReal => self.send_by_flag(data, |u| u.faccion.armada_real == 1),
            ToCaos => self.send_by_flag(data, |u| u.faccion.fuerzas_caos == 1),
            ToCiudadanosYRMs => self.send_by_flag(data, |u| {
                u.faccion.renegado == 0 || u.flags.privilegios & pt::ROLE_MASTER != 0
            }),
            ToCriminalesYRMs => self.send_by_flag(data, |u| {
                u.faccion.renegado != 0 || u.flags.privilegios & pt::ROLE_MASTER != 0
            }),
            ToRealYRMs => self.send_by_flag(data, |u| {
                u.faccion.armada_real == 1 || u.flags.privilegios & pt::ROLE_MASTER != 0
            }),
            ToCaosYRMs => self.send_by_flag(data, |u| {
                u.faccion.fuerzas_caos == 1 || u.flags.privilegios & pt::ROLE_MASTER != 0
            }),
            // `ToGM` no tiene `Case` en SendData: no se envía nada.
            ToGM => {}
        }
    }

    fn send_by_flag(&mut self, data: Datos<'_>, f: impl Fn(&crate::user::User) -> bool) {
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            if u.conn_id != -1 && f(u) {
                self.enviar_a(i, data);
            }
        }
    }

    fn send_to_guild(&mut self, route: SendTarget, snd_index: i16, data: Datos<'_>) {
        let members = self.guild_online_members(snd_index);
        for i in members {
            if self.users[i as usize].conn_id != -1 {
                self.enviar_a(i, data);
            }
        }
        if route == SendTarget::ToDiosesYclan {
            for i in self.guild_listening_gms(snd_index) {
                if self.users[i as usize].conn_id != -1 {
                    self.enviar_a(i, data);
                }
            }
        }
    }

    /// `SendToUserArea` y variantes (modSendData.bas:280-481).
    fn send_to_user_area(&mut self, user_index: i16, data: Datos<'_>, filter: AreaFilter) {
        let (map, ax, ay, guild, party) = {
            let u = &self.users[user_index as usize];
            (
                u.pos.map,
                u.areas_info.area_pertenece_x,
                u.areas_info.area_pertenece_y,
                u.guild_index,
                u.party_index,
            )
        };
        if !self.mapa_valido(map) {
            return;
        }
        if filter == AreaFilter::Guild && guild == 0 {
            return;
        }
        if filter == AreaFilter::Party && party == 0 {
            return;
        }
        let entries = self.conn_groups[map as usize].clone();
        for t in entries {
            let u = &self.users[t as usize];
            if u.areas_info.area_recive_x & ax == 0 || u.areas_info.area_recive_y & ay == 0 {
                continue;
            }
            let ok = match filter {
                AreaFilter::All => u.conn_id_valida,
                AreaFilter::ButIndex => t != user_index && u.conn_id_valida,
                AreaFilter::Dead => {
                    u.conn_id_valida && (u.flags.muerto == 1 || u.flags.privilegios & GMS != 0)
                }
                AreaFilter::Guild => {
                    u.conn_id_valida
                        && (u.guild_index == guild
                            || (u.flags.privilegios & pt::DIOS != 0
                                && u.flags.privilegios & pt::ROLE_MASTER == 0))
                }
                AreaFilter::Party => u.conn_id_valida && u.party_index == party,
                AreaFilter::AdminsButConsejeros => {
                    u.conn_id_valida
                        && u.flags.privilegios & (pt::SEMI_DIOS | pt::DIOS | pt::ADMIN) != 0
                }
            };
            if ok {
                self.enviar_a(t, data);
            }
        }
    }

    /// `SendToNpcArea` (modSendData.bas:483).
    fn send_to_npc_area(&mut self, npc_index: i16, data: Datos<'_>) {
        let (map, ax, ay) = {
            let n = &self.npcs[npc_index as usize];
            (
                n.pos.map,
                n.areas_info.area_pertenece_x,
                n.areas_info.area_pertenece_y,
            )
        };
        if !self.mapa_valido(map) {
            return;
        }
        let entries = self.conn_groups[map as usize].clone();
        for t in entries {
            let u = &self.users[t as usize];
            if u.areas_info.area_recive_x & ax != 0
                && u.areas_info.area_recive_y & ay != 0
                && u.conn_id_valida
            {
                self.enviar_a(t, data);
            }
        }
    }

    /// `SendToAreaByPos` (modSendData.bas:518).
    pub fn send_to_area_by_pos(&mut self, map: i16, area_x: i16, area_y: i16, p: &ServerPacket) {
        let data = encode(p);
        let ax = (1i32 << (area_x / 9)) as i16;
        let ay = (1i32 << (area_y / 9)) as i16;
        if !self.mapa_valido(map) {
            return;
        }
        let entries = self.conn_groups[map as usize].clone();
        for t in entries {
            let u = &self.users[t as usize];
            if u.areas_info.area_recive_x & ax != 0
                && u.areas_info.area_recive_y & ay != 0
                && u.conn_id_valida
            {
                self.enviar_datos_a_slot(t, &data);
            }
        }
    }

    /// `SendToMap` (modSendData.bas:548).
    pub fn send_to_map(&mut self, map: i16, data: &[u8]) {
        self.send_to_map_datos(map, Datos::Todos(data));
    }

    fn send_to_map_datos(&mut self, map: i16, data: Datos<'_>) {
        if !self.mapa_valido(map) {
            return;
        }
        let entries = self.conn_groups[map as usize].clone();
        for t in entries {
            if self.users[t as usize].conn_id_valida {
                self.enviar_a(t, data);
            }
        }
    }

    /// `SendToMapButIndex` (modSendData.bas:568).
    pub fn send_to_map_but_index(&mut self, user_index: i16, data: &[u8]) {
        self.send_to_map_but_index_datos(user_index, Datos::Todos(data));
    }

    fn send_to_map_but_index_datos(&mut self, user_index: i16, data: Datos<'_>) {
        let map = self.users[user_index as usize].pos.map;
        if !self.mapa_valido(map) {
            return;
        }
        let entries = self.conn_groups[map as usize].clone();
        for t in entries {
            if t != user_index && self.users[t as usize].conn_id_valida {
                self.enviar_a(t, data);
            }
        }
    }

    // ----------------------------------------------------------------- Write* frecuentes

    /// `WriteConsoleMsg(console, UserIndex, Chat, FontIndex)`.
    pub fn write_console_msg(&mut self, console: u8, user_index: i16, chat: &str, font: u8) {
        self.write(
            user_index,
            &ServerPacket::ConsoleMsg {
                chat: chat.to_string(),
                console,
                font_index: font,
            },
        );
    }

    /// `WriteErrorMsg`.
    pub fn write_error_msg(&mut self, user_index: i16, msg: &str) {
        self.write(
            user_index,
            &ServerPacket::ErrorMsg {
                message: msg.to_string(),
            },
        );
    }

    /// `WriteShowMessageBox`.
    pub fn write_show_message_box(&mut self, user_index: i16, msg: &str) {
        self.write(
            user_index,
            &ServerPacket::ShowMessageBox {
                message: msg.to_string(),
            },
        );
    }

    /// `WriteCreateCharParticle` (Protocol.bas:16900): escribe 3 enteros (R-016).
    pub fn write_create_char_particle(
        &mut self,
        user_index: i16,
        char_index: i16,
        particle: i16,
        life: i16,
    ) {
        // El cliente nuevo lee el formato de `HandleCharParticle` (2 enteros); al ejecutable
        // viejo se le mandan los mismos bytes que el VB6 (3 enteros, R-016).
        if self.users[user_index as usize].cliente_nuevo {
            self.write(
                user_index,
                &ServerPacket::CharParticleCreate {
                    particle,
                    char_index,
                },
            );
        } else {
            self.write(
                user_index,
                &ServerPacket::CharParticleCreateAlt {
                    particle,
                    life,
                    char_index,
                },
            );
        }
    }

    /// `WriteObjectCreate` (Protocol.bas:14225).
    pub fn write_object_create(&mut self, user_index: i16, grh: i16, x: i16, y: i16, oi: i16) {
        let name = match self.data.objs.get(oi as i32) {
            Ok(o) => o.name.clone(),
            Err(_) => return,
        };
        self.write(
            user_index,
            &ServerPacket::ObjectCreate {
                x: to_u8(x as i32),
                y: to_u8(y as i32),
                grh_index: grh,
                name,
            },
        );
    }

    /// `Bloquear` (General.bas:81).
    pub fn bloquear(&mut self, to_map: bool, snd_index: i16, x: i16, y: i16, b: bool) {
        let p = ServerPacket::BlockPosition {
            x: to_u8(x as i32),
            y: to_u8(y as i32),
            blocked: b,
        };
        if to_map {
            self.send_data(SendTarget::ToMap, snd_index, &p);
        } else {
            self.write(snd_index, &p);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AreaFilter {
    All,
    ButIndex,
    Dead,
    Guild,
    Party,
    AdminsButConsejeros,
}

/// `FontTypeNames` (Protocol.bas:428).
pub mod font {
    pub const TALK: u8 = 0;
    pub const FIGHT: u8 = 1;
    pub const WARNING: u8 = 2;
    pub const INFO: u8 = 3;
    pub const INFOBOLD: u8 = 4;
    pub const EJECUCION: u8 = 5;
    pub const PARTY: u8 = 6;
    pub const VENENO: u8 = 7;
    pub const GUILD: u8 = 8;
    pub const SERVER: u8 = 9;
    pub const GUILDMSG: u8 = 10;
    pub const CONSEJO: u8 = 11;
    pub const CAOS: u8 = 12;
    pub const CONSEJOCAOS: u8 = 13;
    pub const CONSEJO_VESA: u8 = 14;
    pub const CONSEJOCAOS_VESA: u8 = 15;
    pub const CENTINELA: u8 = 16;
    pub const GMMSG: u8 = 17;
    pub const GM: u8 = 18;
    pub const CITIZEN: u8 = 19;
    pub const CONSE: u8 = 20;
    pub const DIOS: u8 = 21;
    pub const GLOBAL: u8 = 22;
}

/// `PrepareMessageConsoleMsg(console, Chat, FontIndex)`.
pub fn console_msg(console: u8, chat: &str, font: u8) -> ServerPacket {
    ServerPacket::ConsoleMsg {
        chat: chat.to_string(),
        console,
        font_index: font,
    }
}
