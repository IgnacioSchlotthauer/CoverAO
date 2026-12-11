//! Protocolo binario cliente/servidor de CoverAO (protocolo de Maraxus, AO 0.12.x).
//!
//! * [`bytequeue`]: equivalente de `clsByteQueue`.
//! * [`client`]: paquetes cliente → servidor (generado).
//! * [`server`]: paquetes servidor → cliente (generado).
//!
//! No hay cifrado ni checksum (ver docs-migracion/PROTOCOLO.md y MIGRATION_LOG D-002).

pub mod bytequeue;
pub mod client;
pub mod server;

pub use bytequeue::{ByteQueue, QResult, QueueError, Reader};
pub use client::ClientPacket;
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
    let Some(&id) = data.first() else {
        return Decoded::Incomplete { consumed: 0 };
    };
    let mut r = Reader::new(data);
    let _ = r.byte();
    match ClientPacket::decode_body(id, &mut r) {
        Ok(Some(p)) => Decoded::Packet(p, r.consumed()),
        Ok(None) => Decoded::Unknown(id),
        Err(QueueError::NotEnoughData) => Decoded::Incomplete {
            consumed: partial_consumption(id, data.len()),
        },
        Err(e) => Decoded::Error(e),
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
}
