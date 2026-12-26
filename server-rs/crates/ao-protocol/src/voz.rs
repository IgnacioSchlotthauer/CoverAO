//! Chat de voz por cercanía (P-144): los datagramas UDP. El audio (Opus, cuadros de 40 ms) va por
//! UDP al mismo número de puerto del juego; todo lo demás (la clave de la sesión, silenciar,
//! sanciones) va por la conexión TCP de siempre ([`crate::extra::PaqueteExtra::Voz`]).
//!
//! No es nada del VB6: el `.exe` viejo no lo usa ni se entera.

/// Cómo se habla: los tres primeros, índice de [`Alcances`].
pub mod modo {
    pub const SUSURRAR: u8 = 0;
    pub const HABLAR: u8 = 1;
    pub const GRITAR: u8 = 2;
    pub const TODOS: [u8; 3] = [SUSURRAR, HABLAR, GRITAR];
    /// D-534: al clan y al grupo, estén donde estén; no los oye nadie más.
    pub const CLAN: u8 = 3;
    pub const GRUPO: u8 = 4;

    /// ¿Es de un canal (y no por cercanía)?
    pub fn es_canal(m: u8) -> bool {
        m > GRITAR
    }
}

/// Tiles hasta los que se oye cada modo (susurrar, hablar, gritar).
pub type Alcances = [u8; 3];
pub const ALCANCES: Alcances = [3, 8, 12];
/// Personas que se escuchan a la vez, como mucho (las más cercanas).
pub const MAX_VOCES: u8 = 6;

/// Lo más grande que puede medir el audio de un cuadro.
pub const MAX_AUDIO: usize = 400;
/// Lo más grande que puede medir un datagrama.
pub const MAX_DATAGRAMA: usize = MAX_AUDIO + MAX_NOMBRE + 16;
/// Bytes del nombre en [`DelServidor::Canal`].
pub const MAX_NOMBRE: usize = 40;
/// Cuadros por segundo de cada persona que habla.
pub const CUADROS_POR_SEGUNDO: u32 = 25;

const C_HOLA: u8 = 0xC1;
const C_VOZ: u8 = 0xC2;
const C_CHAU: u8 = 0xC3;
const S_LISTO: u8 = 0xD1;
const S_VOZ: u8 = 0xD2;
const S_CANAL: u8 = 0xD3;
/// En el byte del modo: es el último cuadro de lo que se dijo.
const FIN: u8 = 0x80;

/// Un cuadro de voz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cuadro<'a> {
    /// Número de cuadro (da la vuelta).
    pub sec: u16,
    pub modo: u8,
    pub fin: bool,
    pub audio: &'a [u8],
}

/// Del cliente al servidor. `token` es la clave de la sesión, que el servidor mandó por TCP.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelCliente<'a> {
    /// "Estoy acá": se repite cada pocos segundos para que el router no cierre el camino de vuelta.
    /// `escucha`: `false` si tiene apagado escuchar a los de cerca (no hace falta mandarle nada);
    /// `canales`: lo mismo con su clan y su grupo.
    /// `prueba`: el número del último `Listo` (0 si todavía no llegó ninguno).
    Hola { token: u64, eco: u32, escucha: bool, canales: bool, prueba: u32 },
    Voz { token: u64, cuadro: Cuadro<'a> },
    Chau { token: u64 },
}

/// Del servidor al cliente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DelServidor<'a> {
    /// Respuesta a `Hola`, con el mismo `eco`. Recién se está conectado cuando `prueba` es la que ya
    /// se había mandado: demuestra que el remitente recibe en esa dirección.
    Listo { eco: u32, prueba: u32 },
    /// Alguien habla: quién y a cuántos tiles está (`dx` > 0: a la derecha; `dy` > 0: abajo).
    Voz { char_index: i16, dx: i8, dy: i8, cuadro: Cuadro<'a> },
    /// Alguien del clan o del grupo habla por su canal. Va el nombre porque puede estar en otro mapa,
    /// donde el cliente no lo ve.
    Canal { char_index: i16, nombre: &'a str, cuadro: Cuadro<'a> },
}

fn poner_cuadro(b: &mut Vec<u8>, c: &Cuadro) {
    b.extend_from_slice(&c.sec.to_le_bytes());
    b.push(c.modo | if c.fin { FIN } else { 0 });
}

/// Los tres bytes de [`poner_cuadro`]; el audio va aparte.
fn leer_cuadro<'a>(b: &[u8], audio: &'a [u8]) -> Option<Cuadro<'a>> {
    let modo = b[2] & !FIN;
    (modo <= modo::GRUPO && !audio.is_empty() && audio.len() <= MAX_AUDIO).then_some(Cuadro {
        sec: u16::from_le_bytes([b[0], b[1]]),
        modo,
        fin: b[2] & FIN != 0,
        audio,
    })
}

impl<'a> DelCliente<'a> {
    pub fn escribir(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16);
        match self {
            Self::Hola { token, eco, escucha, canales, prueba } => {
                b.push(C_HOLA);
                b.extend_from_slice(&token.to_le_bytes());
                b.extend_from_slice(&eco.to_le_bytes());
                b.push(u8::from(*escucha) | u8::from(*canales) << 1);
                b.extend_from_slice(&prueba.to_le_bytes());
            }
            Self::Voz { token, cuadro } => {
                b.push(C_VOZ);
                b.extend_from_slice(&token.to_le_bytes());
                poner_cuadro(&mut b, cuadro);
                b.extend_from_slice(cuadro.audio);
            }
            Self::Chau { token } => {
                b.push(C_CHAU);
                b.extend_from_slice(&token.to_le_bytes());
            }
        }
        b
    }

    /// `None`: no es un datagrama de voz bien formado.
    pub fn leer(b: &'a [u8]) -> Option<Self> {
        let token = u64::from_le_bytes(b.get(1..9)?.try_into().ok()?);
        match b[0] {
            C_HOLA if b.len() == 18 => Some(Self::Hola {
                token,
                eco: u32::from_le_bytes(b[9..13].try_into().ok()?),
                escucha: b[13] & 1 != 0,
                canales: b[13] & 2 != 0,
                prueba: u32::from_le_bytes(b[14..18].try_into().ok()?),
            }),
            C_VOZ if b.len() > 12 => {
                Some(Self::Voz { token, cuadro: leer_cuadro(&b[9..12], &b[12..])? })
            }
            C_CHAU if b.len() == 9 => Some(Self::Chau { token }),
            _ => None,
        }
    }
}

impl<'a> DelServidor<'a> {
    pub fn escribir(&self) -> Vec<u8> {
        let mut b = Vec::with_capacity(16);
        match self {
            Self::Listo { eco, prueba } => {
                b.push(S_LISTO);
                b.extend_from_slice(&eco.to_le_bytes());
                b.extend_from_slice(&prueba.to_le_bytes());
            }
            Self::Voz { char_index, dx, dy, cuadro } => {
                b.push(S_VOZ);
                b.extend_from_slice(&char_index.to_le_bytes());
                b.push(*dx as u8);
                b.push(*dy as u8);
                poner_cuadro(&mut b, cuadro);
                b.extend_from_slice(cuadro.audio);
            }
            Self::Canal { char_index, nombre, cuadro } => {
                let mut n = nombre.len().min(MAX_NOMBRE);
                while !nombre.is_char_boundary(n) {
                    n -= 1;
                }
                b.push(S_CANAL);
                b.extend_from_slice(&char_index.to_le_bytes());
                b.push(n as u8);
                b.extend_from_slice(&nombre.as_bytes()[..n]);
                poner_cuadro(&mut b, cuadro);
                b.extend_from_slice(cuadro.audio);
            }
        }
        b
    }

    pub fn leer(b: &'a [u8]) -> Option<Self> {
        match *b.first()? {
            S_LISTO if b.len() == 9 => Some(Self::Listo {
                eco: u32::from_le_bytes(b[1..5].try_into().ok()?),
                prueba: u32::from_le_bytes(b[5..9].try_into().ok()?),
            }),
            S_VOZ if b.len() > 8 => Some(Self::Voz {
                char_index: i16::from_le_bytes([b[1], b[2]]),
                dx: b[3] as i8,
                dy: b[4] as i8,
                cuadro: leer_cuadro(&b[5..8], &b[8..])?,
            }),
            S_CANAL => {
                let n = usize::from(*b.get(3)?);
                let (nombre, c) = (b.get(4..4 + n)?, b.get(4 + n..)?);
                Some(Self::Canal {
                    char_index: i16::from_le_bytes([b[1], b[2]]),
                    nombre: std::str::from_utf8(nombre).ok()?,
                    cuadro: leer_cuadro(c.get(..3)?, &c[3..])?,
                })
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let cuadro = Cuadro { sec: 65_535, modo: modo::GRITAR, fin: true, audio: &[1, 2, 3] };
        for p in [
            DelCliente::Hola { token: u64::MAX - 5, eco: 77, escucha: true, canales: false, prueba: u32::MAX - 1 },
            DelCliente::Hola { token: 1, eco: 0, escucha: false, canales: true, prueba: 0 },
            DelCliente::Voz { token: 9, cuadro },
            DelCliente::Voz { token: 9, cuadro: Cuadro { fin: false, modo: 0, ..cuadro } },
            DelCliente::Chau { token: 3 },
        ] {
            assert_eq!(DelCliente::leer(&p.escribir()), Some(p));
        }
        let clan = Cuadro { modo: modo::CLAN, ..cuadro };
        for p in [
            DelServidor::Listo { eco: 77, prueba: 5 },
            DelServidor::Voz { char_index: -3, dx: -12, dy: 7, cuadro },
            DelServidor::Canal { char_index: 9, nombre: "Ñandú", cuadro: clan },
            DelServidor::Canal { char_index: 9, nombre: "", cuadro: clan },
        ] {
            assert_eq!(DelServidor::leer(&p.escribir()), Some(p));
        }
    }

    #[test]
    fn lo_que_no_es_se_descarta() {
        for n in 0..14 {
            assert!(DelCliente::leer(&vec![0xC2; n]).is_none(), "{n}");
            assert!(DelServidor::leer(&vec![0; n]).is_none());
        }
        let largo = Cuadro { sec: 1, modo: 1, fin: false, audio: &[0; MAX_AUDIO + 1] };
        assert!(DelCliente::leer(&DelCliente::Voz { token: 1, cuadro: largo }.escribir()).is_none());
        // Un nombre de más se corta; cortado en cualquier parte, el datagrama no entra.
        let c = Cuadro { sec: 1, modo: modo::CLAN, fin: false, audio: &[7] };
        let b = DelServidor::Canal { char_index: 1, nombre: &"ñ".repeat(30), cuadro: c }.escribir();
        assert!(matches!(DelServidor::leer(&b), Some(DelServidor::Canal { nombre, .. }) if nombre == "ñ".repeat(20)));
        for n in 0..b.len() {
            assert!(DelServidor::leer(&b[..n]).is_none(), "{n}");
        }
        let modo = Cuadro { sec: 1, modo: 5, fin: false, audio: &[0; 5] };
        assert!(DelCliente::leer(&DelCliente::Voz { token: 1, cuadro: modo }.escribir()).is_none());
    }
}
