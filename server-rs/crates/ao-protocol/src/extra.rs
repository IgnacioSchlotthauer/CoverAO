//! Paquetes servidor → cliente que existen **sólo para el cliente nuevo** (`ao-client`).
//!
//! No son `ServerPacketID` del VB6 (el último es [`crate::server::SERVER_PACKET_COUNT`] − 1): el
//! ejecutable viejo los tomaría como desconocidos y perdería la sincronización, así que el
//! servidor los manda únicamente a las conexiones que se presentaron con el saludo del cliente
//! nuevo ([`crate::ID_HOLA_CLIENTE_NUEVO`]) con una versión que los conoce (ver
//! [`PaqueteExtra::version_minima`]). Los IDs empiezan después del saludo (250).

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// ID de [`PaqueteExtra::PosicionesParty`].
pub const ID_POSICIONES_PARTY: u8 = 251;

/// Máximo de miembros que se mandan (una party tiene 5 como mucho, `PARTY_MAXMEMBERS`).
pub const MAX_MIEMBROS_PARTY: usize = 16;

/// Dónde está un compañero de party.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MiembroParty {
    pub nombre: String,
    pub mapa: i16,
    pub x: u8,
    pub y: u8,
}

/// Un paquete extra del servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaqueteExtra {
    /// Los otros miembros de la party del jugador con su posición (para el minimapa y el mapa
    /// del mundo). Lista vacía: ya no está en una party. Formato: cantidad (byte) y por cada
    /// uno nombre (string), mapa (integer), x (byte), y (byte).
    PosicionesParty { miembros: Vec<MiembroParty> },
}

impl PaqueteExtra {
    /// ID del paquete.
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => ID_POSICIONES_PARTY,
        }
    }

    /// Versión del saludo del cliente nuevo desde la que se entiende este paquete.
    pub fn version_minima(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => 2,
        }
    }

    /// ¿`id` es de un paquete extra?
    pub fn es_extra(id: u8) -> bool {
        id == ID_POSICIONES_PARTY
    }

    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            PaqueteExtra::PosicionesParty { miembros } => {
                let n = miembros.len().min(MAX_MIEMBROS_PARTY);
                q.write_byte(n as u8)?;
                for m in &miembros[..n] {
                    q.write_ascii_string(&m.nombre)?;
                    q.write_integer(m.mapa)?;
                    q.write_byte(m.x)?;
                    q.write_byte(m.y)?;
                }
            }
        }
        Ok(())
    }

    /// Bytes del paquete.
    pub fn bytes(&self) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        // Los strings son nombres de personaje: no hay forma de que no entren.
        let _ = self.encode(&mut q);
        q.as_slice().to_vec()
    }

    /// Decodifica (con el ID). `Ok(None)` si el ID no es de un paquete extra.
    pub fn decode(r: &mut Reader<'_>) -> QResult<Option<PaqueteExtra>> {
        let id = r.byte()?;
        Ok(Some(match id {
            ID_POSICIONES_PARTY => {
                let n = r.byte()? as usize;
                let mut miembros = Vec::with_capacity(n.min(MAX_MIEMBROS_PARTY));
                for _ in 0..n {
                    miembros.push(MiembroParty {
                        nombre: r.string()?,
                        mapa: r.integer()?,
                        x: r.byte()?,
                        y: r.byte()?,
                    });
                }
                PaqueteExtra::PosicionesParty { miembros }
            }
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let p = PaqueteExtra::PosicionesParty {
            miembros: vec![
                MiembroParty { nombre: "Juan".into(), mapa: 1, x: 50, y: 60 },
                MiembroParty { nombre: "Ana María".into(), mapa: 34, x: 100, y: 1 },
            ],
        };
        let b = p.bytes();
        assert_eq!(b[0], ID_POSICIONES_PARTY);
        assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        // Vacía.
        let v = PaqueteExtra::PosicionesParty { miembros: vec![] };
        assert_eq!(v.bytes(), vec![ID_POSICIONES_PARTY, 0]);
        // Cortado: faltan datos.
        let mut r = Reader::new(&b[..b.len() - 1]);
        assert!(PaqueteExtra::decode(&mut r).is_err());
        // El VB6 no lo conoce.
        assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
    }

    #[test]
    fn decode_server_lo_reconoce() {
        let p = PaqueteExtra::PosicionesParty { miembros: vec![MiembroParty { nombre: "X".into(), mapa: 2, x: 3, y: 4 }] };
        let mut b = p.bytes();
        let n = b.len();
        b.extend(crate::encode_server(&[crate::ServerPacket::Logged]).unwrap());
        match crate::decode_server(&b) {
            crate::DecodedServer::Extra(q, k) => {
                assert_eq!(q, p);
                assert_eq!(k, n);
            }
            otro => panic!("{otro:?}"),
        }
        assert_eq!(crate::decode_server(&b[..n - 1]), crate::DecodedServer::Incomplete);
    }
}
