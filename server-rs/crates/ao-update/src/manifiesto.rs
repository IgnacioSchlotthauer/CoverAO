//! Manifiesto de una versión del cliente: qué archivos tiene, con su tamaño y SHA-256, firmado
//! con ed25519.
//!
//! En disco (y por HTTP) es un JSON con dos campos:
//!
//! ```json
//! {
//! "firma": "<64 bytes ed25519 en base64>",
//! "contenido": { "formato": 1, "version": 1734000000, ... }
//! }
//! ```
//!
//! La firma cubre `DOMINIO` seguido de los bytes **exactos** de `contenido` tal como aparecen en
//! el archivo (no se re-serializa nada al verificar), así que no hay ambigüedad de
//! "forma canónica": lo que se firmó es lo que se lee.

use crate::Error;
use base64::Engine as _;
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

/// Versión del formato del manifiesto que entiende este cliente.
pub const FORMATO: u32 = 1;

/// Prefijo que se firma antes del contenido (separa estas firmas de cualquier otro uso de la
/// misma clave).
pub const DOMINIO: &[u8] = b"CoverAO manifiesto v1\n";

/// Tamaño máximo aceptado para el manifiesto (con ~3000 archivos ocupa ~400 KB).
pub const MAX_BYTES_MANIFIESTO: u64 = 16 * 1024 * 1024;

/// Un archivo del cliente.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Archivo {
    /// Ruta relativa a la carpeta del cliente, separada con `/` (p. ej. `Graficos/1.bmp`).
    pub ruta: String,
    /// Tamaño en bytes.
    pub tamano: u64,
    /// SHA-256 en hexadecimal minúscula (64 caracteres). En el servidor el archivo está en
    /// `objetos/<sha256>`.
    pub sha256: String,
}

/// Lo que se firma.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Contenido {
    /// Siempre [`FORMATO`].
    pub formato: u32,
    /// Número creciente: el cliente sólo acepta versiones mayores a la que tiene.
    pub version: u64,
    /// Texto para mostrar (p. ej. `"2026-12-11 a1b2c3d"`).
    pub version_texto: String,
    /// Fecha de publicación (RFC 3339, UTC).
    pub fecha: String,
    /// Ruta (dentro de `archivos`) del ejecutable del cliente, si se publica. Al aplicar, ese
    /// archivo reemplaza al ejecutable en uso aunque el jugador lo haya renombrado.
    #[serde(default)]
    pub ejecutable: Option<String>,
    /// Archivos, ordenados por `ruta`.
    pub archivos: Vec<Archivo>,
}

/// Manifiesto con la firma ya verificada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Manifiesto {
    /// Contenido verificado.
    pub contenido: Contenido,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Sobre<'a> {
    firma: String,
    #[serde(borrow)]
    contenido: &'a RawValue,
}

fn mensaje(contenido: &[u8]) -> Vec<u8> {
    let mut m = Vec::with_capacity(DOMINIO.len() + contenido.len());
    m.extend_from_slice(DOMINIO);
    m.extend_from_slice(contenido);
    m
}

/// Valida el contenido y devuelve el archivo `manifiesto.json` firmado.
pub fn firmar(contenido: &Contenido, clave: &SigningKey) -> Result<Vec<u8>, Error> {
    validar(contenido)?;
    let json = serde_json::to_string_pretty(contenido)
        .map_err(|e| Error::Manifiesto(format!("no se pudo serializar: {e}")))?;
    let firma = clave.sign(&mensaje(json.as_bytes()));
    let b64 = base64::engine::general_purpose::STANDARD.encode(firma.to_bytes());
    Ok(format!("{{\n\"firma\": \"{b64}\",\n\"contenido\": {json}\n}}\n").into_bytes())
}

/// Verifica la firma con `clave_publica` y valida el contenido.
pub fn verificar(bytes: &[u8], clave_publica: &[u8; 32]) -> Result<Manifiesto, Error> {
    let sobre: Sobre<'_> = serde_json::from_slice(bytes)
        .map_err(|e| Error::Manifiesto(format!("JSON inválido: {e}")))?;
    let firma = base64::engine::general_purpose::STANDARD
        .decode(sobre.firma.trim())
        .map_err(|_| Error::Firma)?;
    let firma: [u8; 64] = firma.try_into().map_err(|_| Error::Firma)?;
    let clave = VerifyingKey::from_bytes(clave_publica).map_err(|_| Error::SinClave)?;
    clave
        .verify_strict(
            &mensaje(sobre.contenido.get().as_bytes()),
            &Signature::from_bytes(&firma),
        )
        .map_err(|_| Error::Firma)?;
    let contenido: Contenido = serde_json::from_str(sobre.contenido.get())
        .map_err(|e| Error::Manifiesto(format!("contenido inválido: {e}")))?;
    validar(&contenido)?;
    Ok(Manifiesto { contenido })
}

/// Reglas que tiene que cumplir todo manifiesto (además de la firma, por defensa en
/// profundidad: aunque se filtrara la clave, no se puede escribir fuera de la carpeta).
pub fn validar(c: &Contenido) -> Result<(), Error> {
    let mal = |m: String| Err(Error::Manifiesto(m));
    if c.formato != FORMATO {
        return mal(format!(
            "formato {} desconocido (este cliente entiende el {FORMATO}); bajá el cliente de nuevo",
            c.formato
        ));
    }
    let mut vistas = std::collections::HashSet::new();
    for (i, a) in c.archivos.iter().enumerate() {
        validar_ruta(&a.ruta).map_err(Error::Manifiesto)?;
        if !es_sha256(&a.sha256) {
            return mal(format!("sha256 inválido en {}", a.ruta));
        }
        if i > 0 && c.archivos[i - 1].ruta >= a.ruta {
            return mal(format!("archivos desordenados o repetidos en {}", a.ruta));
        }
        // Windows no distingue mayúsculas: dos rutas iguales salvo eso pisarían el mismo archivo.
        if !vistas.insert(a.ruta.to_lowercase()) {
            return mal(format!(
                "ruta repetida (sin distinguir mayúsculas): {}",
                a.ruta
            ));
        }
    }
    if let Some(e) = &c.ejecutable {
        if !c.archivos.iter().any(|a| &a.ruta == e) {
            return mal(format!("el ejecutable {e} no está en la lista de archivos"));
        }
    }
    Ok(())
}

/// `true` si `s` es un SHA-256 en hexadecimal minúscula.
pub fn es_sha256(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Valida una ruta relativa del manifiesto: separada con `/`, sin `..`, sin rutas absolutas,
/// sin caracteres que Windows no acepta y sin tocar la carpeta del parche ni el archivo de
/// versión.
pub fn validar_ruta(ruta: &str) -> Result<(), String> {
    let mal = |m: &str| Err(format!("ruta inválida {ruta:?}: {m}"));
    if ruta.is_empty() || ruta.len() > 240 {
        return mal("vacía o demasiado larga");
    }
    if ruta.starts_with('/') {
        return mal("es absoluta");
    }
    for (i, comp) in ruta.split('/').enumerate() {
        if comp.is_empty() || comp == "." || comp == ".." {
            return mal("componente vacío, `.` o `..`");
        }
        if comp
            .chars()
            .any(|c| c.is_control() || matches!(c, '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        {
            return mal("tiene caracteres no permitidos");
        }
        if comp.ends_with(' ') || comp.ends_with('.') {
            return mal("termina en espacio o punto");
        }
        let base = comp.split('.').next().unwrap_or("").to_ascii_uppercase();
        let reservado = matches!(base.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || ((base.starts_with("COM") || base.starts_with("LPT"))
                && base.len() == 4
                && base.as_bytes()[3].is_ascii_digit());
        if reservado {
            return mal("nombre reservado de Windows");
        }
        if i == 0
            && (comp.eq_ignore_ascii_case(crate::DIR_PARCHE)
                || comp.eq_ignore_ascii_case(crate::ARCHIVO_VERSION))
        {
            return mal("pisa un archivo del actualizador");
        }
    }
    Ok(())
}

/// Genera un par de claves nuevo a partir de 32 bytes aleatorios. Devuelve
/// `(privada_base64, publica_base64)`.
pub fn claves_desde_semilla(semilla: [u8; 32]) -> (String, String) {
    let sk = SigningKey::from_bytes(&semilla);
    let e = &base64::engine::general_purpose::STANDARD;
    (
        e.encode(sk.to_bytes()),
        e.encode(sk.verifying_key().to_bytes()),
    )
}

/// Lee una clave privada en base64 (32 bytes; también acepta los 64 de "privada+pública").
pub fn clave_privada_desde_base64(s: &str) -> Result<SigningKey, Error> {
    let b = base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .map_err(|_| Error::Manifiesto("la clave privada no es base64 válido".into()))?;
    let semilla: [u8; 32] = match b.len() {
        32 => b.try_into().expect("32"),
        64 => b[..32].try_into().expect("32"),
        n => {
            return Err(Error::Manifiesto(format!(
                "la clave privada tiene {n} bytes; se esperaban 32"
            )))
        }
    };
    Ok(SigningKey::from_bytes(&semilla))
}

/// Lee una clave pública en base64 (32 bytes).
pub fn clave_publica_desde_base64(s: &str) -> Option<[u8; 32]> {
    let b = base64::engine::general_purpose::STANDARD
        .decode(s.trim())
        .ok()?;
    let k: [u8; 32] = b.try_into().ok()?;
    VerifyingKey::from_bytes(&k).ok()?;
    Some(k)
}

/// Clave pública (base64) de una privada.
pub fn clave_publica_de(sk: &SigningKey) -> String {
    base64::engine::general_purpose::STANDARD.encode(sk.verifying_key().to_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ejemplo() -> Contenido {
        Contenido {
            formato: FORMATO,
            version: 7,
            version_texto: "prueba ñandú".into(),
            fecha: "2026-12-11T00:00:00Z".into(),
            ejecutable: Some("CoverAO.exe".into()),
            archivos: vec![
                Archivo {
                    ruta: "CoverAO.exe".into(),
                    tamano: 3,
                    sha256: "a".repeat(64),
                },
                Archivo {
                    ruta: "Graficos/1.bmp".into(),
                    tamano: 1,
                    sha256: "b".repeat(64),
                },
            ],
        }
    }

    fn par() -> (SigningKey, [u8; 32]) {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pk = sk.verifying_key().to_bytes();
        (sk, pk)
    }

    #[test]
    fn firmado_y_verificado() {
        let (sk, pk) = par();
        let bytes = firmar(&ejemplo(), &sk).unwrap();
        let m = verificar(&bytes, &pk).unwrap();
        assert_eq!(m.contenido, ejemplo());
    }

    #[test]
    fn firma_de_otra_clave_rechazada() {
        let (sk, _) = par();
        let otra = SigningKey::from_bytes(&[9u8; 32])
            .verifying_key()
            .to_bytes();
        let bytes = firmar(&ejemplo(), &sk).unwrap();
        assert!(matches!(verificar(&bytes, &otra), Err(Error::Firma)));
    }

    #[test]
    fn contenido_alterado_rechazado() {
        let (sk, pk) = par();
        let bytes = String::from_utf8(firmar(&ejemplo(), &sk).unwrap()).unwrap();
        // Cambiar un hash, un tamaño o hasta un espacio invalida la firma.
        for mal in [
            bytes.replace(&"b".repeat(64), &"c".repeat(64)),
            bytes.replace("\"tamano\": 3", "\"tamano\": 4"),
            bytes.replace("\"version\": 7", "\"version\":  7"),
        ] {
            assert_ne!(mal, bytes);
            assert!(matches!(verificar(mal.as_bytes(), &pk), Err(Error::Firma)));
        }
        // Firma corrupta.
        let i = bytes.find("\"firma\": \"").unwrap() + 10;
        let mut b = bytes.into_bytes();
        b[i] = if b[i] == b'A' { b'B' } else { b'A' };
        assert!(matches!(verificar(&b, &pk), Err(Error::Firma)));
    }

    #[test]
    fn rutas() {
        for ok in [
            "a",
            "Graficos/1.bmp",
            "Cover AO.exe",
            "Init/Init.iao",
            "x/.oculto",
        ] {
            validar_ruta(ok).unwrap();
        }
        for mal in [
            "",
            "/etc/passwd",
            "../x",
            "a/../../x",
            "a//b",
            "./a",
            "C:/x",
            "a\\b",
            "con.txt",
            "Init/COM1",
            "a/b.",
            ".parche/x",
            "version-cliente.json",
            "a\u{0}b",
        ] {
            assert!(validar_ruta(mal).is_err(), "{mal}");
        }
    }

    #[test]
    fn manifiesto_inconsistente_rechazado() {
        let (sk, _) = par();
        let mut c = ejemplo();
        c.archivos.swap(0, 1);
        assert!(firmar(&c, &sk).is_err());
        let mut c = ejemplo();
        c.archivos[1].ruta = "coverao.EXE".into();
        c.archivos.sort_by(|a, b| a.ruta.cmp(&b.ruta));
        assert!(firmar(&c, &sk).is_err());
        let mut c = ejemplo();
        c.ejecutable = Some("otro.exe".into());
        assert!(firmar(&c, &sk).is_err());
        let mut c = ejemplo();
        c.archivos[0].sha256 = "A".repeat(64);
        assert!(firmar(&c, &sk).is_err());
    }

    #[test]
    fn claves_base64() {
        let (priv_b64, pub_b64) = claves_desde_semilla([3u8; 32]);
        let sk = clave_privada_desde_base64(&priv_b64).unwrap();
        assert_eq!(clave_publica_de(&sk), pub_b64);
        assert!(clave_publica_desde_base64(&pub_b64).is_some());
        assert!(clave_privada_desde_base64("no es base64!").is_err());
    }
}
