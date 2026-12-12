//! Paquetes servidor → cliente que existen **sólo para el cliente nuevo** (`ao-client`).
//!
//! No son `ServerPacketID` del VB6 (el último es [`crate::server::SERVER_PACKET_COUNT`] − 1): el
//! ejecutable viejo los tomaría como desconocidos y perdería la sincronización, así que el
//! servidor los manda únicamente a las conexiones que se presentaron con el saludo del cliente
//! nuevo ([`crate::ID_HOLA_CLIENTE_NUEVO`]) con una versión que los conoce (ver
//! [`PaqueteExtra::version_minima`]). Los IDs empiezan después del saludo (250).
//!
//! En el otro sentido, [`PaqueteExtraCliente`] son los paquetes cliente → servidor que sólo manda
//! el cliente nuevo (desde la versión 3 del saludo): el servidor los acepta únicamente de una
//! conexión que saludó como cliente nuevo; de cualquier otra, el ID es desconocido y se corta
//! como hace el VB6 con un `ClientPacketID` que no existe (el último es 247).

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// ID de [`PaqueteExtra::PosicionesParty`].
pub const ID_POSICIONES_PARTY: u8 = 251;
// 252 y 253 quedan libres (los oficios usan el 240, `ID_RECETAS_OFICIO`).
/// ID de [`PaqueteExtra::CorreoBandeja`] (D-177).
pub const ID_CORREO_BANDEJA: u8 = 254;
/// ID de [`PaqueteExtra::CorreoAviso`] (D-177).
pub const ID_CORREO_AVISO: u8 = 255;

/// ID de [`PaqueteExtraCliente::Comando`] (cliente → servidor, D-175).
pub const ID_CLI_COMANDO: u8 = 252;
/// ID de [`PaqueteExtraCliente::CorreoEnviar`] (cliente → servidor, D-177).
pub const ID_CLI_CORREO_ENVIAR: u8 = 253;
/// ID de [`PaqueteExtraCliente::CorreoAccion`] (cliente → servidor, D-177).
pub const ID_CLI_CORREO_ACCION: u8 = 254;

/// Máximo de cartas en una bandeja que se mandan.
pub const MAX_CARTAS: usize = 40;

/// Una carta de la bandeja de correo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carta {
    pub emisor: String,
    /// Fecha y hora de envío (texto ya formateado).
    pub fecha: String,
    pub texto: String,
    pub leida: bool,
    /// Objeto adjunto (0 = ninguno).
    pub obj_index: i16,
    pub cantidad: i16,
    /// Gráfico y nombre del objeto adjunto, para mostrarlo sin `obj.dat`.
    pub grh: i32,
    pub obj_nombre: String,
    /// Oro adjunto.
    pub oro: i32,
}

/// Qué hacer con una carta (o con la bandeja) en [`PaqueteExtraCliente::CorreoAccion`].
pub mod accion_correo {
    /// Pedir la bandeja (el índice no se usa).
    pub const PEDIR: u8 = 0;
    /// Marcar como leída.
    pub const LEER: u8 = 1;
    /// Borrar (si tiene adjuntos sin retirar, no se borra).
    pub const BORRAR: u8 = 2;
    /// Retirar el objeto y el oro adjuntos.
    pub const RETIRAR: u8 = 3;
}

/// ID de [`PaqueteExtra::RecetasOficio`] (D-163/D-164). Está por debajo del saludo (los IDs
/// del VB6 terminan en [`crate::server::SERVER_PACKET_COUNT`] − 1) para no chocar con los que se
/// van sumando desde el 251.
pub const ID_RECETAS_OFICIO: u8 = 240;

/// Oficios de [`PaqueteExtra::RecetasOficio`].
pub mod oficio {
    /// Alquimia (Olla, raíces, `ObjDruida.dat`).
    pub const ALQUIMIA: u8 = 1;
    /// Sastrería (Costurero, pieles, `ObjSastre.dat`).
    pub const SASTRERIA: u8 = 2;
}

/// Máximo de recetas y de materiales por receta que se mandan.
pub const MAX_RECETAS: usize = 500;
pub const MAX_MATERIALES: usize = 8;

/// Un material de una receta: objeto, su nombre y cuántos hacen falta para uno.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaterialReceta {
    pub obj: i16,
    pub nombre: String,
    pub cantidad: i16,
}

/// Algo que se puede fabricar con un oficio.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Receta {
    pub index: i16,
    pub nombre: String,
    pub materiales: Vec<MaterialReceta>,
}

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
    /// La bandeja de correo (D-177). Formato: cantidad (byte) y por cada carta emisor, fecha y
    /// texto (strings), leída (boolean), objeto (integer), cantidad (integer), grh (long),
    /// nombre del objeto (string) y oro (long).
    CorreoBandeja { cartas: Vec<Carta> },
    /// Cuántas cartas sin leer hay (D-177): al entrar y cuando llega una. Formato: byte.
    CorreoAviso { no_leidas: u8 },
    /// Lo que el jugador puede fabricar con un oficio de V0.9 que el VB6 no tiene (Alquimia,
    /// Sastrería; D-163/D-164) y abre su ventana (como `AbrirFormularios` de V0.9). Para
    /// fabricar el cliente manda `CraftCarpenter` con el índice de la receta. Formato: oficio
    /// (byte), cantidad (integer) y por cada receta índice (integer), nombre (string),
    /// cantidad de materiales (byte) y por cada uno objeto (integer), nombre (string) y
    /// cantidad (integer).
    RecetasOficio { oficio: u8, recetas: Vec<Receta> },
}

impl PaqueteExtra {
    /// ID del paquete.
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => ID_POSICIONES_PARTY,
            PaqueteExtra::CorreoBandeja { .. } => ID_CORREO_BANDEJA,
            PaqueteExtra::CorreoAviso { .. } => ID_CORREO_AVISO,
            PaqueteExtra::RecetasOficio { .. } => ID_RECETAS_OFICIO,
        }
    }

    /// Versión del saludo del cliente nuevo desde la que se entiende este paquete.
    pub fn version_minima(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => 2,
            PaqueteExtra::CorreoBandeja { .. } | PaqueteExtra::CorreoAviso { .. } => 3,
            PaqueteExtra::RecetasOficio { .. } => 3,
        }
    }

    /// ¿`id` es de un paquete extra?
    pub fn es_extra(id: u8) -> bool {
        matches!(id, ID_POSICIONES_PARTY | ID_CORREO_BANDEJA | ID_CORREO_AVISO | ID_RECETAS_OFICIO)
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
            PaqueteExtra::CorreoBandeja { cartas } => {
                let n = cartas.len().min(MAX_CARTAS);
                q.write_byte(n as u8)?;
                for c in &cartas[..n] {
                    q.write_ascii_string(&c.emisor)?;
                    q.write_ascii_string(&c.fecha)?;
                    q.write_ascii_string(&c.texto)?;
                    q.write_boolean(c.leida)?;
                    q.write_integer(c.obj_index)?;
                    q.write_integer(c.cantidad)?;
                    q.write_long(c.grh)?;
                    q.write_ascii_string(&c.obj_nombre)?;
                    q.write_long(c.oro)?;
                }
            }
            PaqueteExtra::CorreoAviso { no_leidas } => q.write_byte(*no_leidas)?,
            PaqueteExtra::RecetasOficio { oficio, recetas } => {
                q.write_byte(*oficio)?;
                let n = recetas.len().min(MAX_RECETAS);
                q.write_integer(n as i16)?;
                for rc in &recetas[..n] {
                    q.write_integer(rc.index)?;
                    q.write_ascii_string(&rc.nombre)?;
                    let m = rc.materiales.len().min(MAX_MATERIALES);
                    q.write_byte(m as u8)?;
                    for mat in &rc.materiales[..m] {
                        q.write_integer(mat.obj)?;
                        q.write_ascii_string(&mat.nombre)?;
                        q.write_integer(mat.cantidad)?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Bytes del paquete.
    pub fn bytes(&self) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        // Los strings son nombres y cartas cortas (el servidor las limita): siempre entran.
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
            ID_CORREO_BANDEJA => {
                let n = r.byte()? as usize;
                let mut cartas = Vec::with_capacity(n.min(MAX_CARTAS));
                for _ in 0..n {
                    cartas.push(Carta {
                        emisor: r.string()?,
                        fecha: r.string()?,
                        texto: r.string()?,
                        leida: r.boolean()?,
                        obj_index: r.integer()?,
                        cantidad: r.integer()?,
                        grh: r.long()?,
                        obj_nombre: r.string()?,
                        oro: r.long()?,
                    });
                }
                PaqueteExtra::CorreoBandeja { cartas }
            }
            ID_CORREO_AVISO => PaqueteExtra::CorreoAviso { no_leidas: r.byte()? },
            ID_RECETAS_OFICIO => {
                let oficio = r.byte()?;
                let n = (r.integer()?.max(0) as usize).min(MAX_RECETAS);
                let mut recetas = Vec::with_capacity(n);
                for _ in 0..n {
                    let index = r.integer()?;
                    let nombre = r.string()?;
                    let m = (r.byte()? as usize).min(MAX_MATERIALES);
                    let mut materiales = Vec::with_capacity(m);
                    for _ in 0..m {
                        materiales.push(MaterialReceta { obj: r.integer()?, nombre: r.string()?, cantidad: r.integer()? });
                    }
                    recetas.push(Receta { index, nombre, materiales });
                }
                PaqueteExtra::RecetasOficio { oficio, recetas }
            }
            _ => return Ok(None),
        }))
    }
}

/// Un paquete extra del cliente nuevo al servidor (versión del saludo ≥ 3).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaqueteExtraCliente {
    /// Un comando de chat que el protocolo del VB6 no tiene (`/GLOBAL`, `/FMSG`, `/TRANSFERIR`,
    /// `/RETAR`, `/SUBASTAR`, `/OFERTAR`, `/CORREO`, ... D-175): el texto sin la barra, tal
    /// cual lo escribió el jugador (el servidor lo separa). Formato: string.
    Comando { texto: String },
    /// Enviar una carta (D-177): destinatario y mensaje (strings), slot del inventario del
    /// objeto adjunto (byte, 0 = ninguno), cantidad (integer) y oro adjunto (long).
    CorreoEnviar { destino: String, mensaje: String, slot: u8, cantidad: i16, oro: i32 },
    /// Una acción sobre la bandeja ([`accion_correo`]) y el número de carta (1..). Formato:
    /// acción (byte) e índice (byte).
    CorreoAccion { accion: u8, indice: u8 },
}

impl PaqueteExtraCliente {
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtraCliente::Comando { .. } => ID_CLI_COMANDO,
            PaqueteExtraCliente::CorreoEnviar { .. } => ID_CLI_CORREO_ENVIAR,
            PaqueteExtraCliente::CorreoAccion { .. } => ID_CLI_CORREO_ACCION,
        }
    }

    /// Versión del saludo desde la que el cliente nuevo los manda.
    pub const VERSION_MINIMA: u8 = 3;

    /// ¿`id` es de un paquete extra del cliente?
    pub fn es_extra(id: u8) -> bool {
        matches!(id, ID_CLI_COMANDO | ID_CLI_CORREO_ENVIAR | ID_CLI_CORREO_ACCION)
    }

    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            PaqueteExtraCliente::Comando { texto } => q.write_ascii_string(texto)?,
            PaqueteExtraCliente::CorreoEnviar { destino, mensaje, slot, cantidad, oro } => {
                q.write_ascii_string(destino)?;
                q.write_ascii_string(mensaje)?;
                q.write_byte(*slot)?;
                q.write_integer(*cantidad)?;
                q.write_long(*oro)?;
            }
            PaqueteExtraCliente::CorreoAccion { accion, indice } => {
                q.write_byte(*accion)?;
                q.write_byte(*indice)?;
            }
        }
        Ok(())
    }

    /// Bytes del paquete (vacío si un string no entra).
    pub fn bytes(&self) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        match self.encode(&mut q) {
            Ok(()) => q.as_slice().to_vec(),
            Err(_) => Vec::new(),
        }
    }

    /// Decodifica (con el ID). `Ok(None)` si el ID no es de un paquete extra del cliente.
    pub fn decode(r: &mut Reader<'_>) -> QResult<Option<PaqueteExtraCliente>> {
        let id = r.byte()?;
        Ok(Some(match id {
            ID_CLI_COMANDO => PaqueteExtraCliente::Comando { texto: r.string()? },
            ID_CLI_CORREO_ENVIAR => PaqueteExtraCliente::CorreoEnviar {
                destino: r.string()?,
                mensaje: r.string()?,
                slot: r.byte()?,
                cantidad: r.integer()?,
                oro: r.long()?,
            },
            ID_CLI_CORREO_ACCION => PaqueteExtraCliente::CorreoAccion { accion: r.byte()?, indice: r.byte()? },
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
    fn recetas_oficio_ida_y_vuelta() {
        let p = PaqueteExtra::RecetasOficio {
            oficio: oficio::ALQUIMIA,
            recetas: vec![
                Receta {
                    index: 890,
                    nombre: "Poción Violeta (Alquimia)".into(),
                    materiales: vec![MaterialReceta { obj: 888, nombre: "Raíz".into(), cantidad: 12 }],
                },
                Receta { index: 31, nombre: "Vestimentas".into(), materiales: vec![] },
            ],
        };
        let b = p.bytes();
        assert_eq!(b[0], ID_RECETAS_OFICIO);
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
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

    #[test]
    fn correo_ida_y_vuelta() {
        let p = PaqueteExtra::CorreoBandeja {
            cartas: vec![
                Carta {
                    emisor: "Pepe".into(),
                    fecha: "12/12/2026 10:00".into(),
                    texto: "Hola, ¿cómo andás?".into(),
                    leida: false,
                    obj_index: 15,
                    cantidad: 3,
                    grh: 600,
                    obj_nombre: "Daga".into(),
                    oro: 1500,
                },
                Carta { emisor: "Ana".into(), texto: "x".into(), leida: true, ..Default::default() },
            ],
        };
        for p in [p, PaqueteExtra::CorreoAviso { no_leidas: 2 }, PaqueteExtra::CorreoBandeja { cartas: vec![] }] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 3);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            if b.len() > 1 {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            }
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        // El 251 sigue siendo `PosicionesParty`.
        assert_eq!(PaqueteExtra::PosicionesParty { miembros: vec![] }.id(), 251);
    }

    #[test]
    fn extras_del_cliente() {
        let ps = [
            PaqueteExtraCliente::Comando { texto: "GLOBAL hola a todos".into() },
            PaqueteExtraCliente::CorreoEnviar { destino: "Pepe".into(), mensaje: "Te mando esto".into(), slot: 3, cantidad: 10, oro: 500 },
            PaqueteExtraCliente::CorreoAccion { accion: accion_correo::RETIRAR, indice: 2 },
        ];
        for p in ps {
            let b = p.bytes();
            assert!(PaqueteExtraCliente::es_extra(b[0]));
            // No chocan con ningún `ClientPacketID` del VB6 ni con el saludo.
            assert!(b[0] > 247 && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(crate::decode_client(&b), crate::Decoded::Unknown(b[0]));
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtraCliente::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtraCliente::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= PaqueteExtraCliente::VERSION_MINIMA) };
    }
}
