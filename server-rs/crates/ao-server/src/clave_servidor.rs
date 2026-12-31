//! La clave secreta del servidor para la entrada cifrada (D-549, `ao_protocol::sellado`).

use ao_protocol::sellado::{a_hex, azar, de_hex, Clave};
use std::io::Write;
use std::path::Path;

pub const ARCHIVO: &str = "clave-servidor.key";

/// Lee `save_dir/clave-servidor.key` o la crea la primera vez. Los clientes recuerdan la clave: si
/// cambia, les avisan a los jugadores. Por eso un archivo ilegible no se pisa: se sigue sin entrada
/// cifrada y queda en el log.
pub fn cargar(save_dir: &Path) -> Option<Clave> {
    let p = save_dir.join(ARCHIVO);
    match leer_o_crear(&p) {
        Ok(k) => Some(k),
        Err(e) => {
            tracing::error!("Sin entrada cifrada: {}: {e}", p.display());
            None
        }
    }
}

fn leer_o_crear(p: &Path) -> std::io::Result<Clave> {
    match std::fs::read_to_string(p) {
        Ok(s) => return de_hex(&s).ok_or_else(|| std::io::Error::other("no es una clave")),
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e),
        Err(_) => {}
    }
    let k: Clave = azar().map_err(std::io::Error::other)?;
    let tmp = p.with_extension("key.tmp");
    let _ = std::fs::remove_file(&tmp);
    let mut o = std::fs::OpenOptions::new();
    o.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(&tmp)?;
    writeln!(f, "{}", a_hex(&k))?;
    f.sync_all()?;
    std::fs::rename(&tmp, p)?;
    Ok(k)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_crea_una_vez_y_no_se_pisa() {
        let d = std::env::temp_dir().join(format!("ao-clave-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let k = cargar(&d).unwrap();
        assert_eq!(cargar(&d), Some(k));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let m = std::fs::metadata(d.join(ARCHIVO)).unwrap().permissions().mode();
            assert_eq!(m & 0o777, 0o600);
        }
        std::fs::write(d.join(ARCHIVO), "rota").unwrap();
        assert_eq!(cargar(&d), None);
        assert_eq!(std::fs::read_to_string(d.join(ARCHIVO)).unwrap(), "rota");
        std::fs::remove_dir_all(&d).unwrap();
    }
}
