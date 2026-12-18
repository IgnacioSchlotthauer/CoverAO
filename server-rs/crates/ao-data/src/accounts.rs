//! Cuentas `Cuentas/NOMBRE.cnt` (Cuentas.bas). Sólo la parte de archivos; el envío de
//! paquetes (`WriteShowAccount`, `WriteAddPj`, ...) lo hace el juego.

use crate::paths::DataPaths;
use std::io::Write;
use std::path::Path;
use vb6compat::encoding::encode_cp1252;
use vb6compat::ini::{IniReader, ProfileFile};
use vb6compat::strings::{cbyte_str, ltrim, rtrim, str_int, trim, ucase};
use vb6compat::{VbError, VbResult};

/// Contraseña maestra de `ConectarCuenta` (Cuentas.bas:90). Ver MIGRATION_LOG D-007.
pub const MASTER_PASSWORD: &str = "ISNOTHING123456789";

/// `UCase$(LTrim(RTrim(name)))`, normalización de `CrearCuenta`/`ConectarCuenta`.
pub fn normalize_name(name: &str) -> String {
    ucase(&ltrim(&rtrim(name)))
}

/// Contenido de un `.cnt` tal como lo usa `ConectarCuenta`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// `Leer.GetValue(name, "Password")`.
    pub password: String,
    /// `NumPjs` (asignación String → Byte).
    pub num_pjs: u8,
    /// `PJ1..PJn` con n = `NumPjs`.
    pub pjs: Vec<String>,
}

impl Account {
    /// Lee el archivo como `ConectarCuenta` (clsIniReader). `name` ya normalizado.
    pub fn load(path: &Path, name: &str) -> VbResult<Self> {
        let leer = IniReader::load(path).map_err(|_| VbError::FileNotFound)?;
        let password = leer.get_value(name, "Password");
        let num_pjs = cbyte_str(&leer.get_value("PJS", "NumPjs"))?;
        let pjs = (1..=num_pjs)
            .map(|i| leer.get_value("PJS", &format!("PJ{i}")))
            .collect();
        Ok(Self {
            password,
            num_pjs,
            pjs,
        })
    }

    /// `Pass <> Password And Not Pass = MASTER` invertido: `true` si puede entrar.
    pub fn password_ok(&self, pass: &str, master_enabled: bool) -> bool {
        pass == self.password || (master_enabled && pass == MASTER_PASSWORD)
    }
}

/// `CrearCuenta` (Cuentas.bas:46): escribe el archivo con `Print #` (CRLF, ANSI).
/// Devuelve `Ok(false)` si ya existía (el VB6 cierra el socket sin avisar).
pub fn create_account(
    paths: &DataPaths,
    name: &str,
    pass: &str,
    mail: &str,
    respuesta: &str,
    pregunta: u8,
) -> std::io::Result<bool> {
    let name = normalize_name(name);
    let path = paths.account(&name);
    if path.exists() {
        return Ok(false);
    }
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let mut lines = vec![
        format!("[{name}]"),
        format!("Password={pass}"),
        format!("Mail={mail}"),
        "Ban=0".to_string(),
        format!("Pregunta={}", trim(&str_int(pregunta as i64))),
        format!("Respuesta={respuesta}"),
        "[PJS]".to_string(),
        "NumPjs=0".to_string(),
    ];
    for i in 1..=10 {
        lines.push(format!("PJ{i}="));
    }
    let mut text = String::new();
    for l in lines {
        text.push_str(&l);
        text.push_str("\r\n");
    }
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    f.write_all(&encode_cp1252(&text))?;
    Ok(true)
}

/// `AddUserInAccount` (Cuentas.bas:6). `account` tal cual lo pasa el llamador.
/// `CByte(GetVar(...)) + 1` en un `Byte`: con 255 da error 6.
pub fn add_user_in_account(paths: &DataPaths, name: &str, account: &str) -> VbResult<()> {
    let path = paths.account(account);
    let mut f = ProfileFile::load(&path);
    let n = cbyte_str(&f.get("PJS", "NumPjs"))?
        .checked_add(1)
        .ok_or(VbError::Overflow)?;
    f.set("PJS", &format!("PJ{n}"), Some(name));
    f.set("PJS", "NumPjs", Some(&n.to_string()));
    f.save(&path).map_err(|_| VbError::FileNotFound)
}

/// `IsPJOfAccount` (Cuentas.bas:20).
pub fn is_pj_of_account(paths: &DataPaths, name: &str, account: &str) -> VbResult<bool> {
    let f = ProfileFile::load(&paths.account(account));
    let n = cbyte_str(&f.get("PJS", "NumPjs"))?;
    let un = ucase(name);
    Ok((1..=n).any(|i| un == ucase(&f.get("PJS", &format!("PJ{i}")))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuenta_real_y_alta() {
        let data = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let a = Account::load(&data.data("Cuentas/ETER.cnt"), "ETER").unwrap();
        assert_eq!(a.password, "asd");
        assert_eq!(a.num_pjs, 4);
        assert_eq!(a.pjs, vec!["Eter", "Valquidia", "Neotrix", "Rexina"]);
        assert!(a.password_ok("asd", false));
        assert!(!a.password_ok("ASD", false));
        assert!(a.password_ok(MASTER_PASSWORD, true));
        assert!(!a.password_ok(MASTER_PASSWORD, false));

        let dir = std::env::temp_dir().join(format!("ao-cnt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = DataPaths::new(&dir, &dir);
        assert!(create_account(&p, "  nuevo ", "pw", "a@b.c", "resp", 3).unwrap());
        assert!(!create_account(&p, "NUEVO", "x", "x", "x", 1).unwrap());
        let txt = std::fs::read_to_string(p.account("NUEVO")).unwrap();
        assert!(txt.starts_with("[NUEVO]\r\nPassword=pw\r\nMail=a@b.c\r\nBan=0\r\nPregunta=3\r\n"));
        assert!(txt.ends_with("PJ10=\r\n"));
        add_user_in_account(&p, "Pepe", "NUEVO").unwrap();
        add_user_in_account(&p, "Lola", "NUEVO").unwrap();
        let a = Account::load(&p.account("NUEVO"), "NUEVO").unwrap();
        assert_eq!(a.password, "pw");
        assert_eq!(a.pjs, vec!["Pepe", "Lola"]);
        assert!(is_pj_of_account(&p, "PEPE", "NUEVO").unwrap());
        assert!(!is_pj_of_account(&p, "Juan", "NUEVO").unwrap());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
