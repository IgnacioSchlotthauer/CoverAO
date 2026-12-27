//! Contraseñas y respuestas secretas guardadas con Argon2id (D-547).
//!
//! El VB6 las guarda tal cual en el `.cnt`: quien lee ese archivo (o una copia de seguridad) sabe la
//! contraseña de todos. Acá `Password=` y `Respuesta=` guardan un hash en formato PHC
//! (`$argon2id$v=19$m=...`), del que no se puede volver a la contraseña. Los textos viejos se siguen
//! reconociendo hasta que la cuenta se convierte.

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::{Algorithm, Argon2, Params, Version};
use vb6compat::strings::ucase;

const PREFIJO: &str = "$argon2id$";

/// Memoria (KiB) y pasadas: el mínimo que recomienda OWASP para Argon2id. Unos 16 ms por contraseña.
const MEMORIA_KIB: u32 = 19 * 1024;
const PASADAS: u32 = 2;

fn argon() -> Argon2<'static> {
    let p = Params::new(MEMORIA_KIB, PASADAS, 1, None).expect("parámetros de Argon2 válidos");
    Argon2::new(Algorithm::Argon2id, Version::V0x13, p)
}

/// ¿Lo guardado ya es un hash (y no el texto del VB6)?
pub fn es_hash(guardada: &str) -> bool {
    guardada.starts_with(PREFIJO)
}

/// El hash de `clave` para guardar, con una sal nueva. Vacía queda vacía: es "sin contraseña" y no
/// abre nada. `Err` si el sistema no da números al azar.
pub fn generar(clave: &str) -> Result<String, String> {
    if clave.is_empty() {
        return Ok(String::new());
    }
    let mut sal = [0u8; 16];
    getrandom::getrandom(&mut sal).map_err(|e| e.to_string())?;
    let sal = SaltString::encode_b64(&sal).map_err(|e| e.to_string())?;
    argon().hash_password(clave.as_bytes(), &sal).map(|h| h.to_string()).map_err(|e| e.to_string())
}

/// ¿`dada` es la contraseña guardada, esté con hash o como la dejó el VB6?
pub fn verificar(guardada: &str, dada: &str) -> bool {
    if guardada.is_empty() {
        return false;
    }
    if !es_hash(guardada) {
        return guardada == dada;
    }
    PasswordHash::new(guardada).is_ok_and(|h| argon().verify_password(dada.as_bytes(), &h).is_ok())
}

/// La respuesta secreta no distingue mayúsculas ni espacios de los costados.
fn normalizar_respuesta(r: &str) -> String {
    ucase(r.trim())
}

/// El hash de una respuesta secreta para guardar.
pub fn generar_respuesta(respuesta: &str) -> Result<String, String> {
    generar(&normalizar_respuesta(respuesta))
}

/// ¿`dada` es la respuesta secreta guardada?
pub fn verificar_respuesta(guardada: &str, dada: &str) -> bool {
    let dada = normalizar_respuesta(dada);
    if es_hash(guardada) {
        verificar(guardada, &dada)
    } else {
        verificar(&normalizar_respuesta(guardada), &dada)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn con_hash_y_como_el_vb6() {
        let h = generar("Clave ñ=1").unwrap();
        assert!(es_hash(&h) && !h.contains("Clave"));
        assert!(verificar(&h, "Clave ñ=1"));
        assert!(!verificar(&h, "clave ñ=1") && !verificar(&h, "") && !verificar(&h, &h));
        // Dos cuentas con la misma contraseña no guardan lo mismo.
        assert_ne!(h, generar("Clave ñ=1").unwrap());
        assert!(verificar("vieja", "vieja") && !verificar("vieja", "Vieja"));
        // Sin contraseña no se abre, y un hash roto tampoco.
        assert_eq!(generar("").unwrap(), "");
        assert!(!verificar("", "") && !verificar("$argon2id$roto", "$argon2id$roto"));
    }

    #[test]
    fn respuesta_sin_mayusculas_ni_espacios() {
        let h = generar_respuesta(" Mi Perro ").unwrap();
        assert!(verificar_respuesta(&h, "mi perro") && !verificar_respuesta(&h, "mi gato"));
        assert!(verificar_respuesta("Mi Perro", " MI PERRO ") && !verificar_respuesta("", ""));
    }

    /// El hash entra entero en una línea del `.cnt` y los dos lectores de `.ini` lo devuelven igual.
    #[test]
    fn se_guarda_y_se_lee_del_ini() {
        let h = generar("x").unwrap();
        let mut f = vb6compat::ini::ProfileFile::parse("[A]\r\nPassword=x\r\n");
        f.set("A", "Password", Some(&h));
        assert_eq!(vb6compat::ini::ProfileFile::parse(&f.to_text()).get("A", "Password"), h);
        assert_eq!(vb6compat::ini::IniReader::parse(&f.to_text()).get_value("A", "Password"), h);
    }
}
