//! Protocolo binario cliente/servidor de CoverAO (protocolo de Maraxus, AO 0.12.x).
//!
//! * [`bytequeue`]: equivalente de `clsByteQueue`.
//! * [`client`]: paquetes cliente → servidor (generado).
//! * [`server`]: paquetes servidor → cliente (generado).
//! * [`extra`]: paquetes servidor → cliente sólo para el cliente nuevo.
//! * [`battle`]: las tablas del ranking del modo Battlemap.
//! * [`voz`]: datagramas UDP del chat de voz.
//!
//! No hay cifrado ni checksum (ver docs-migracion/PROTOCOLO.md y MIGRATION_LOG D-002).

pub mod atributos;
pub mod battle;
pub mod brillo;
pub mod bytequeue;
pub mod cara;
pub mod cuerpos;
pub mod foto;
pub mod clan;
pub mod client;
pub mod extra;
pub mod sellado;
pub mod skills;
pub mod cofre;
pub mod tienda;
pub mod server;
pub mod voz;

pub use bytequeue::{ByteQueue, QResult, QueueError, Reader};
pub use client::ClientPacket;
pub use extra::{AvisoGrupo, Carta, MiembroGrupo, MiembroParty, PaqueteExtra, PaqueteExtraCliente, VERSION_GRUPO};
pub use server::ServerPacket;

/// Resultado de intentar decodificar el próximo paquete de `incomingData`.
#[derive(Debug, Clone, PartialEq)]
pub enum Decoded {
    /// Paquete completo; hay que consumir `consumed` bytes.
    Packet(ClientPacket, usize),
    /// Faltan datos (`NOT_ENOUGH_DATA`). El VB6 pudo haber consumido `consumed` bytes antes de
    /// fallar (handlers sin chequeo de largo correcto); el resto queda para la próxima lectura.
    Incomplete { consumed: usize },
    /// ID desconocido (`Case Else` ⇒ `CloseSocket`).
    Unknown(u8),
    /// Otro error del handler (p.ej. desborde en `ReadASCIIString`) ⇒ `CloseSocket`.
    Error(QueueError),
}

/// Bytes que el handler original consume antes de lanzar `NOT_ENOUGH_DATA` cuando el paquete
/// está incompleto. Ver MIGRATION_LOG R-018.
fn partial_consumption(id: u8, avail: usize) -> usize {
    match id {
        // HandleDrop chequea `length < 4` pero lee 1+1+4: con 4 o 5 bytes consume ID y slot.
        20 if avail >= 4 => 2,
        // HandleOnlineMap, HandleRainToggle y HandleBeta no chequean el largo: el ID ya se leyó.
        146 | 164 | 247 if avail >= 1 => 1,
        _ => 0,
    }
}

/// Decodifica el próximo paquete del cliente sin modificar `data`.
pub fn decode_client(data: &[u8]) -> Decoded {
    decode_client_compat(data, false)
}

/// Primer ID que el ejecutable distribuido (`Hunter AO.exe`) numera corrido: su enum
/// `ClientPacketID` no tiene `Hogar` (74 en el fuente), así que desde ahí manda ID − 1.
pub const EXE_SIN_HOGAR_DESDE: u8 = 74;

/// Traduce el ID que manda el ejecutable sin `Hogar` al ID del fuente (MIGRATION_LOG D-064).
pub fn id_cliente_sin_hogar(id: u8) -> u8 {
    if id >= EXE_SIN_HOGAR_DESDE {
        id.saturating_add(1)
    } else {
        id
    }
}

/// Como [`decode_client`], pero si `sin_hogar` es `true` interpreta el ID con la numeración
/// del ejecutable distribuido (ver [`id_cliente_sin_hogar`]).
pub fn decode_client_compat(data: &[u8], sin_hogar: bool) -> Decoded {
    let Some(&raw) = data.first() else {
        return Decoded::Incomplete { consumed: 0 };
    };
    let id = if sin_hogar {
        id_cliente_sin_hogar(raw)
    } else {
        raw
    };
    let mut r = Reader::new(data);
    let _ = r.byte();
    match ClientPacket::decode_body(id, &mut r) {
        Ok(Some(p)) => Decoded::Packet(p, r.consumed()),
        Ok(None) => Decoded::Unknown(raw),
        Err(QueueError::NotEnoughData) => Decoded::Incomplete {
            consumed: partial_consumption(id, data.len()),
        },
        Err(e) => Decoded::Error(e),
    }
}

/// ID del saludo con que se presenta el **cliente nuevo** (`ao-client`) apenas conecta, antes de
/// cualquier otro paquete: `[ID_HOLA_CLIENTE_NUEVO, VERSION_CLIENTE_NUEVO]`.
///
/// No es un `ClientPacketID` (el último es 247): el ejecutable VB6 nunca lo manda y el servidor
/// original lo rechazaría como desconocido. El servidor en Rust lo consume y marca la conexión
/// como "cliente nuevo", que usa la numeración del fuente (sin la corrida de IDs de D-064) y
/// recibe siempre el formato de `CharParticleCreate` que lee el cliente (R-016). Ver
/// `crates/ao-client/ESTADO.md`.
pub const ID_HOLA_CLIENTE_NUEVO: u8 = 250;
/// Versión del saludo del cliente nuevo. 2: entiende los paquetes de [`extra`]
/// (`PosicionesParty`); el servidor no se los manda a un cliente nuevo más viejo. 3: entiende
/// `CorreoBandeja`/`CorreoAviso` y manda los [`extra::PaqueteExtraCliente`] (comandos de chat
/// nuevos y correo, D-175..D-179); el servidor no los acepta de una conexión con versión menor.
/// 4: entiende `ListaAmigos`, `OroBanco` y `PreguntaServidor` (D-205..D-210) y puede mandar
/// `Comando` desde la pantalla de cuenta y la de recuperar contraseña (D-207/D-208).
/// 5: entiende `Familiar` (panel del familiar, D-350).
/// 6: entiende `FamiliarTipos` (elegir la criatura y sus habilidades por nivel, D-351).
/// 7: manda `FamiliarInicial` (el familiar elegido al crear el personaje, C-195).
/// 8: entiende `VelocidadStaff` (la velocidad de caminata de `/VELOCIDAD` de los GMs, D-417).
/// 9: entiende `FamiliaresPropios` (todos los familiares con su progreso y cuál está elegido,
/// D-424).
/// 10: manda `MoverObjeto` (arrastrar objetos en el inventario y la bóveda, D-427).
/// 11: inventario 6×6 y ranuras de equipo (D-439): entiende `DisposicionInventario` y las
/// casillas 26..=43 de `ChangeInventorySlot`. También manda `ViajarDirecto` ("Viajar ya" en
/// la ventana del pirata del puerto, D-438).
/// 12: entiende `SonidoExt` (sonidos con número de 16 bits, `cliente-editado/WAV`, D-448).
/// 13: entiende `EstadoNpc` (cuánto le queda paralizada a cada criatura, D-454).
/// 14: entiende `Intervalos` (cada cuánto puede pegar, lanzar, tirar y tomar pociones, D-457).
/// 15: entiende el modo Battlemap (`ModoBattle`, `BattleBarra`, `BattleAviso`, D-483): es la
/// mínima para entrar al servidor de batalla. 16: entiende `InsigniaFaccion` (aura y nombre con
/// brillo de los rangos 9 y 10 de facción, D-465). 17: entiende `BattleRanking` (la ventana de
/// Ranking del battle, D-492) y `BattleMarca` (la cabeza con precio, D-494)
/// y `BattleGm` (el panel de GM del battle, D-496). 18: entiende `BattleCola` y `BattleMarcador`
/// (colas, arenas y batallas por equipos, D-510). 19: entiende `BattleAdorno` y `BattleVitrina`
/// (títulos y color del nombre, D-516). 20: entiende `BattleEvento` y `BattleObjetivo` (la bandera
/// y la colina, D-517). 21: `BattleTorneo` y `BattleInsignia` (D-519 y D-520). 22: `BattleBandos`
/// (D-521). 23: `BattleClan` (D-522). 24: `ClanMundo`, `ClanBoveda` y `ClanRegistro` (D-530).
/// 25: `Voz`, el chat de voz por cercanía (D-531). 26: `Zona`, los ataques en el piso (D-536).
/// 27: `MaterialesBoveda`, fabricar con lo de la bóveda (D-542). 28: `ClaveServidor` y `Sellado`,
/// las contraseñas van cifradas (D-549). 29: `Tienda`, `Aspecto` y `Beneficios`, la tienda por créditos (D-550).
/// 30: `CaraDe`, `CaraDibujo` y `CaraMia`, la cara propia hecha con una foto (D-553).
/// 31: `CaraFoto`, el jugador manda su foto (D-554).
/// 32: `CodigoCuenta`, el código por mail (D-561). 33: `Tutorial`, el tutorial guiado (D-562).
/// 34: `BattleArena`, cuántos hay en el Coliseo (D-567). 35: `Grupo`, el estado de cada uno y las invitaciones (D-584).
/// 36: `Compras`, el Proveedor y las listas de compras (D-585). 37: `Brillo`, el efecto de fondo de las armas (D-591).
/// 38: en `Tienda`, en qué arma se ve cada aspecto (D-596).
/// 39: entiende `Conjuro` (los efectos de los hechizos, D-597).
/// 40: entiende `BrilloColgante` (D-604), avisa qué pestaña de la bóveda está abierta (D-602) y deja de trabajar solo al
/// quedarse sin energía (C-289).
/// 41: los aspectos en varios colores: `Colores` y el color en `Aspecto` (D-609).
/// 43: `Premium`, qué caras se pueden elegir (D-626), y `Habilidad`, la que tiene activa cada uno (D-627).
/// 44: `EsperaHechizos`, la de los hechizos de área (D-637).
/// 45: `ColoresTienda`, los colores de cada skin que se compran aparte, y `Tienda` sólo con lo que cambió (D-639).
/// 46: `Jinete`, la propia ropa arriba de la montura (D-642).
/// 47: `Cofre`, el Cofre de la Legión (D-663).
pub const VERSION_CLIENTE_NUEVO: u8 = 47;

/// Bytes del saludo del cliente nuevo.
pub fn hola_cliente_nuevo() -> [u8; 2] {
    [ID_HOLA_CLIENTE_NUEVO, VERSION_CLIENTE_NUEVO]
}

/// Codifica una lista de paquetes de cliente en bytes (lo usa el cliente nuevo).
pub fn encode_client(packets: &[ClientPacket]) -> QResult<Vec<u8>> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    for p in packets {
        p.encode(&mut q)?;
    }
    Ok(q.as_slice().to_vec())
}

/// Resultado de decodificar el próximo paquete del servidor (lado cliente).
// Se devuelve por valor una vez por paquete y se consume enseguida: no vale la pena una caja.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq)]
pub enum DecodedServer {
    /// Paquete completo; hay que consumir `usize` bytes.
    Packet(ServerPacket, usize),
    /// Paquete extra del cliente nuevo ([`extra`]); hay que consumir `usize` bytes.
    Extra(PaqueteExtra, usize),
    /// Faltan datos: esperar más bytes sin consumir nada.
    Incomplete,
    /// ID desconocido: el stream quedó desincronizado.
    Unknown(u8),
    /// Otro error (string inválida, etc.).
    Error(QueueError),
}

/// Decodifica el próximo paquete del servidor sin modificar `data`.
pub fn decode_server(data: &[u8]) -> DecodedServer {
    if data.is_empty() {
        return DecodedServer::Incomplete;
    }
    let mut r = Reader::new(data);
    if PaqueteExtra::es_extra(data[0]) {
        return match PaqueteExtra::decode(&mut r) {
            Ok(Some(p)) => DecodedServer::Extra(p, r.consumed()),
            Ok(None) => DecodedServer::Unknown(data[0]),
            Err(QueueError::NotEnoughData) => DecodedServer::Incomplete,
            Err(e) => DecodedServer::Error(e),
        };
    }
    match ServerPacket::decode(&mut r) {
        Ok(Some(p)) => DecodedServer::Packet(p, r.consumed()),
        Ok(None) => DecodedServer::Unknown(data[0]),
        Err(QueueError::NotEnoughData) => DecodedServer::Incomplete,
        Err(e) => DecodedServer::Error(e),
    }
}

/// Codifica una lista de paquetes de servidor en bytes (útil para tests y el cliente falso).
pub fn encode_server(packets: &[ServerPacket]) -> QResult<Vec<u8>> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    for p in packets {
        p.encode(&mut q)?;
    }
    Ok(q.as_slice().to_vec())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_sin_hogar_warpchar_del_minimapa() {
        // Bytes capturados del ejecutable al hacer clic en el minimapa (frmMain
        // Minimap_MouseUp → WriteWarpChar "YO", 34, 50, 37): llega como 123.
        let bytes = [0x7b, 0x02, 0x00, b'Y', b'O', 0x22, 0x00, 0x32, 0x25];
        match decode_client_compat(&bytes, true) {
            Decoded::Packet(p, n) => {
                assert_eq!(n, bytes.len());
                assert_eq!(p.id(), 124);
            }
            otro => panic!("esperaba WarpChar, vino {otro:?}"),
        }
        // Sin la compatibilidad, 123 es WarpMeToTarget (sin datos): consume solo el ID.
        match decode_client_compat(&bytes, false) {
            Decoded::Packet(p, n) => {
                assert_eq!(p.id(), 123);
                assert_eq!(n, 1);
            }
            otro => panic!("{otro:?}"),
        }
    }

    #[test]
    fn exe_sin_hogar_ids_bajos_iguales() {
        for id in 0..EXE_SIN_HOGAR_DESDE {
            assert_eq!(id_cliente_sin_hogar(id), id);
        }
        assert_eq!(id_cliente_sin_hogar(74), 75);
        assert_eq!(id_cliente_sin_hogar(246), 247);
        assert_eq!(id_cliente_sin_hogar(255), 255);
    }

    fn enc(p: &ClientPacket) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        q.as_slice().to_vec()
    }

    #[test]
    fn login_cuenta_bytes() {
        // WriteConnectAccount del cliente: ID 0, str16 usuario, str16 clave.
        let p = ClientPacket::ConnectAccount {
            user_name: "Eter".into(),
            user_password: "asd".into(),
        };
        let b = enc(&p);
        assert_eq!(
            b,
            vec![0, 4, 0, b'E', b't', b'e', b'r', 3, 0, b'a', b's', b'd']
        );
        assert_eq!(decode_client(&b), Decoded::Packet(p, 12));
        // Incompleto: no consume nada (patrón CopyBuffer).
        assert_eq!(decode_client(&b[..7]), Decoded::Incomplete { consumed: 0 });
    }

    #[test]
    fn round_trip_todos_los_ids() {
        for id in 0..=255u8 {
            let name = ClientPacket::name_of(id);
            // Un cuerpo de ceros alcanza para cualquier paquete (strings vacías).
            let mut buf = vec![id];
            buf.extend(std::iter::repeat_n(0u8, 64));
            match decode_client(&buf) {
                Decoded::Packet(p, n) => {
                    assert!(name.is_some());
                    assert_eq!(p.id(), id);
                    let b = enc(&p);
                    assert_eq!(b.len(), n, "{name:?}");
                    assert_eq!(&b[..], &buf[..n]);
                }
                Decoded::Unknown(u) => {
                    assert_eq!(u, id);
                    assert!(name.is_none(), "{id}");
                }
                other => panic!("{id}: {other:?}"),
            }
        }
        assert_eq!(client::CLIENT_PACKET_COUNT, 248);
    }

    #[test]
    fn consumos_parciales_del_original() {
        // Drop con 4 bytes: el VB6 consume ID y slot.
        assert_eq!(
            decode_client(&[20, 1, 0, 0]),
            Decoded::Incomplete { consumed: 2 }
        );
        assert_eq!(
            decode_client(&[20, 1, 0]),
            Decoded::Incomplete { consumed: 0 }
        );
        assert!(matches!(
            decode_client(&[20, 1, 5, 0, 0, 0]),
            Decoded::Packet(ClientPacket::Drop { slot: 1, amount: 5 }, 6)
        ));
        assert_eq!(decode_client(&[247]), Decoded::Incomplete { consumed: 1 });
        // ModifySkills necesita 28 bytes.
        let mut b = vec![34u8];
        b.extend([1u8; 26]);
        assert_eq!(decode_client(&b), Decoded::Incomplete { consumed: 0 });
        b.push(2);
        match decode_client(&b) {
            Decoded::Packet(ClientPacket::ModifySkills { points }, 28) => {
                assert_eq!(points[26], 2)
            }
            o => panic!("{o:?}"),
        }
    }

    #[test]
    fn ban_ip_condicional() {
        let p = ClientPacket::BanIP {
            by_ip: true,
            ip: [10, 0, 0, 1],
            user_name: String::new(),
            reason: "x".into(),
        };
        let b = enc(&p);
        assert_eq!(b, vec![187, 1, 10, 0, 0, 1, 1, 0, b'x']);
        assert_eq!(decode_client(&b), Decoded::Packet(p, 9));
        let p = ClientPacket::BanIP {
            by_ip: false,
            ip: [0; 4],
            user_name: "Pepe".into(),
            reason: "".into(),
        };
        let b = enc(&p);
        assert_eq!(decode_client(&b), Decoded::Packet(p, b.len()));
    }

    #[test]
    fn chat_over_head_bytes() {
        // PrepareMessageChatOverHead (Protocol.bas): ID 38, str16, CharIndex, y el color Long
        // partido en 3 bytes: `color And &HFF`, `(color And &HFF00&) \ &H100&`, `... \ &H10000`.
        let color: i32 = 0x00_33_22_11;
        let p = ServerPacket::ChatOverHead {
            chat: "hola".into(),
            char_index: 0x0102,
            red: (color & 0xFF) as u8,
            green: ((color & 0xFF00) / 0x100) as u8,
            blue: ((color & 0xFF0000) / 0x10000) as u8,
        };
        assert_eq!(
            encode_server(&[p]).unwrap(),
            vec![38, 4, 0, b'h', b'o', b'l', b'a', 2, 1, 0x11, 0x22, 0x33]
        );
    }

    #[test]
    fn server_round_trip() {
        let pk = vec![
            ServerPacket::Logged,
            ServerPacket::SendSkills { skills: [7; 27] },
            ServerPacket::CarpenterObjects {
                items: vec![server::CarpItem {
                    name: "Arco".into(),
                    madera: 10,
                    index: 480,
                }],
            },
        ];
        let b = encode_server(&pk).unwrap();
        assert_eq!(b[0], 0);
        let mut r = Reader::new(&b);
        for p in &pk {
            assert_eq!(ServerPacket::decode(&mut r).unwrap().as_ref(), Some(p));
        }
        assert_eq!(r.remaining(), 0);
        assert_eq!(server::SERVER_PACKET_COUNT, 115);
    }

    /// Todos los IDs del servidor (0..114) se decodifican y vuelven a codificar igual, con cuerpo
    /// de ceros y con cuerpos pseudoaleatorios; los demás IDs son desconocidos.
    #[test]
    fn servidor_ida_y_vuelta_todos_los_ids() {
        for id in 0..=255u8 {
            let mut buf = vec![id];
            buf.extend(std::iter::repeat_n(0u8, 96));
            match decode_server(&buf) {
                DecodedServer::Packet(p, n) => {
                    assert!(id < server::SERVER_PACKET_COUNT, "{id}");
                    assert_eq!(p.id(), id);
                    let b = encode_server(std::slice::from_ref(&p)).unwrap();
                    assert_eq!(&b[..], &buf[..n], "{p:?}");
                }
                DecodedServer::Unknown(u) => {
                    assert_eq!(u, id);
                    assert!(id >= server::SERVER_PACKET_COUNT, "{id}");
                }
                DecodedServer::Extra(p, n) => {
                    assert!(PaqueteExtra::es_extra(id), "{id}");
                    assert_eq!(p.bytes(), &buf[..n]);
                }
                o => panic!("{id}: {o:?}"),
            }
        }
        let mut semilla: u32 = 12345;
        let mut azar = || {
            semilla = semilla.wrapping_mul(1_103_515_245).wrapping_add(12345);
            ((semilla >> 16) % 5) as u8
        };
        for id in 0..server::SERVER_PACKET_COUNT {
            for _ in 0..40 {
                let mut buf = vec![id];
                buf.extend((0..3000).map(|_| azar()));
                let DecodedServer::Packet(p, _) = decode_server(&buf) else {
                    continue;
                };
                let b = encode_server(std::slice::from_ref(&p)).unwrap();
                match decode_server(&b) {
                    DecodedServer::Packet(p2, n) => {
                        assert_eq!(p2, p);
                        assert_eq!(n, b.len());
                    }
                    o => panic!("{id}: {o:?}"),
                }
            }
        }
        // Incompleto: no se consume nada.
        let b = encode_server(&[ServerPacket::ConsoleMsg {
            chat: "hola".into(),
            console: 1,
            font_index: 3,
        }])
        .unwrap();
        assert_eq!(decode_server(&b[..b.len() - 1]), DecodedServer::Incomplete);
        assert_eq!(decode_server(&[]), DecodedServer::Incomplete);
    }

    /// Todos los IDs del cliente se codifican y se vuelven a leer igual, con cuerpos
    /// pseudoaleatorios (el de ceros lo prueba `round_trip_todos_los_ids`).
    #[test]
    fn cliente_ida_y_vuelta_azar() {
        let mut semilla: u32 = 777;
        let mut azar = || {
            semilla = semilla.wrapping_mul(1_103_515_245).wrapping_add(12345);
            ((semilla >> 16) % 5) as u8
        };
        let mut vistos = std::collections::BTreeSet::new();
        for id in 0..client::CLIENT_PACKET_COUNT {
            for _ in 0..40 {
                let mut buf = vec![id];
                buf.extend((0..3000).map(|_| azar()));
                let Decoded::Packet(p, _) = decode_client(&buf) else {
                    continue;
                };
                vistos.insert(id);
                let b = encode_client(std::slice::from_ref(&p)).unwrap();
                assert_eq!(decode_client(&b), Decoded::Packet(p, b.len()));
            }
        }
        assert_eq!(vistos.len(), client::CLIENT_PACKET_COUNT as usize);
    }

    #[test]
    fn hola_cliente_nuevo_no_es_un_paquete() {
        let h = hola_cliente_nuevo();
        assert!(ClientPacket::name_of(h[0]).is_none());
        assert_eq!(decode_client(&h), Decoded::Unknown(ID_HOLA_CLIENTE_NUEVO));
    }
}
