//! Entrada cifrada del cliente nuevo (D-549).
//!
//! El VB6 manda la contraseña tal cual por la red. El cliente nuevo pone lo que lleva una contraseña
//! (entrar, crear la cuenta, recuperarla, cambiar la clave, borrar un personaje) en un sobre que sólo
//! abre el servidor:
//!
//! - El servidor tiene una clave X25519 fija y manda la parte pública y un `reto` nuevo por conexión
//!   en [`crate::PaqueteExtra::ClaveServidor`].
//! - El cliente arma una clave X25519 de un solo uso, deriva la del sobre con HKDF-SHA256 (sal: el
//!   reto; contexto: las dos públicas) y cifra con ChaCha20-Poly1305. La clave se usa una sola vez,
//!   así que el nonce es cero. Un sobre copiado de otra conexión no abre: cambia el reto.
//! - El cliente recuerda la pública de cada servidor y no manda nada si cambió.
//!
//! El resto del juego sigue sin cifrar, como siempre.

use chacha20poly1305::aead::{Aead, KeyInit};
use chacha20poly1305::{ChaCha20Poly1305, Key, Nonce};
use hkdf::Hkdf;
use sha2::Sha256;
use x25519_dalek::{PublicKey, StaticSecret};

pub const LARGO_CLAVE: usize = 32;
pub const LARGO_RETO: usize = 16;
/// Un sobre más grande no es de este cliente.
pub const MAX_SOBRE: usize = 4096;
const CONTEXTO: &[u8] = b"coverao entrada 1";

pub type Clave = [u8; LARGO_CLAVE];
pub type Reto = [u8; LARGO_RETO];

/// `N` bytes al azar del sistema.
pub fn azar<const N: usize>() -> Result<[u8; N], String> {
    let mut b = [0u8; N];
    getrandom::getrandom(&mut b).map_err(|e| e.to_string())?;
    Ok(b)
}

/// La parte pública de una clave secreta.
pub fn publica(secreta: &Clave) -> Clave {
    PublicKey::from(&StaticSecret::from(*secreta)).to_bytes()
}

fn cifrador(propia: &Clave, otra: &Clave, efimera: &Clave, servidor: &Clave, reto: &Reto) -> Option<ChaCha20Poly1305> {
    let comun = StaticSecret::from(*propia).diffie_hellman(&PublicKey::from(*otra));
    if !comun.was_contributory() {
        return None;
    }
    let mut k = [0u8; 32];
    Hkdf::<Sha256>::new(Some(reto), comun.as_bytes())
        .expand_multi_info(&[CONTEXTO, efimera, servidor], &mut k)
        .ok()?;
    Some(ChaCha20Poly1305::new(Key::from_slice(&k)))
}

/// Cifra `carta` para el servidor de clave pública `servidor`: clave de un solo uso y texto cifrado.
pub fn sellar(servidor: &Clave, reto: &Reto, carta: &[u8]) -> Result<Vec<u8>, String> {
    let secreta: Clave = azar()?;
    let efimera = publica(&secreta);
    let c = cifrador(&secreta, servidor, &efimera, servidor, reto).ok_or("clave del servidor inválida")?;
    let mut sobre = efimera.to_vec();
    sobre.extend(c.encrypt(&Nonce::default(), carta).map_err(|e| e.to_string())?);
    Ok(sobre)
}

/// Lo que venía en el sobre, o `None` si no es para esta clave y este reto o está cambiado.
pub fn abrir(secreta: &Clave, reto: &Reto, sobre: &[u8]) -> Option<Vec<u8>> {
    let (efimera, cifrado) = sobre.split_first_chunk::<LARGO_CLAVE>()?;
    let c = cifrador(secreta, efimera, efimera, &publica(secreta), reto)?;
    c.decrypt(&Nonce::default(), cifrado).ok()
}

/// En hexadecimal, para guardarla.
/// Huella corta (SHA-256, 128 bits) de algo que no hace falta guardar entero.
pub fn huella(b: &[u8]) -> String {
    use sha2::Digest;
    a_hex(&Sha256::digest(b)[..16])
}

pub fn a_hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn de_hex(s: &str) -> Option<Clave> {
    let s = s.trim();
    if s.len() != 2 * LARGO_CLAVE || !s.is_ascii() {
        return None;
    }
    let mut k = [0u8; LARGO_CLAVE];
    for (i, b) in k.iter_mut().enumerate() {
        *b = u8::from_str_radix(&s[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_lo_abre_el_servidor_y_en_esa_conexion() {
        let secreta: Clave = azar().unwrap();
        let (publ, reto): (Clave, Reto) = (publica(&secreta), azar().unwrap());
        let sobre = sellar(&publ, &reto, b"clave secreta").unwrap();
        assert!(!sobre.windows(5).any(|w| w == b"clave"));
        assert_eq!(abrir(&secreta, &reto, &sobre).unwrap(), b"clave secreta");
        // Otro servidor, otra conexión, o el sobre tocado o cortado.
        assert!(abrir(&azar().unwrap(), &reto, &sobre).is_none());
        assert!(abrir(&secreta, &azar().unwrap(), &sobre).is_none());
        for i in [0, 40, sobre.len() - 1] {
            let mut s = sobre.clone();
            s[i] ^= 1;
            assert!(abrir(&secreta, &reto, &s).is_none(), "byte {i}");
        }
        assert!(abrir(&secreta, &reto, &sobre[..40]).is_none() && abrir(&secreta, &reto, &[]).is_none());
        // Dos veces lo mismo no se ve igual.
        assert_ne!(sobre, sellar(&publ, &reto, b"clave secreta").unwrap());
        // Una clave pública nula daría un secreto conocido.
        assert!(sellar(&[0; 32], &reto, b"x").is_err());
    }

    #[test]
    fn hexadecimal() {
        let k: Clave = azar().unwrap();
        assert_eq!(de_hex(&format!("{}\n", a_hex(&k))), Some(k));
        assert!(de_hex("abc").is_none() && de_hex(&"zz".repeat(32)).is_none() && de_hex(&"ñ".repeat(32)).is_none());
    }
}
