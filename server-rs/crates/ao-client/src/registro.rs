//! Registro de errores para soporte: `coverao.log` junto al ejecutable.
//!
//! Se guarda lo importante (conexión, errores, paquetes desconocidos, cierres inesperados con
//! su causa). Al abrir, si el archivo pasa de 1 MB se renombra a `coverao.log.1`.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::Path;
use std::sync::Mutex;

static ARCHIVO: Mutex<Option<File>> = Mutex::new(None);

pub fn iniciar(carpeta: &Path) {
    let ruta = carpeta.join("coverao.log");
    if std::fs::metadata(&ruta)
        .map(|m| m.len() > 1_000_000)
        .unwrap_or(false)
    {
        let _ = std::fs::rename(&ruta, carpeta.join("coverao.log.1"));
    }
    let f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&ruta)
        .ok();
    if let Ok(mut g) = ARCHIVO.lock() {
        *g = f;
    }
    let anterior = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let donde = info
            .location()
            .map(|l| format!("{}:{}", l.file(), l.line()))
            .unwrap_or_default();
        let msg = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| s.to_string())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        if donde.contains("quad-snd") || donde.contains("quad_snd") {
            crate::sonido::AUDIO_ROTO.store(true, std::sync::atomic::Ordering::Relaxed);
            escribir(
                "ERROR",
                &format!("no se pudo usar el sonido ({msg}); el juego sigue sin sonido"),
            );
        } else {
            escribir("ERROR", &format!("error interno en {donde}: {msg}"));
        }
        anterior(info);
    }));
}

pub fn escribir(nivel: &str, msg: &str) {
    let linea = format!(
        "{} [{nivel}] {msg}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    );
    if cfg!(debug_assertions) || std::env::var_os("COVERAO_LOG_STDERR").is_some() {
        eprint!("{linea}");
    }
    if let Ok(mut g) = ARCHIVO.lock() {
        if let Some(f) = g.as_mut() {
            let _ = f.write_all(linea.as_bytes());
            let _ = f.flush();
        }
    }
}

pub fn info(msg: &str) {
    escribir("INFO", msg);
}

pub fn error(msg: &str) {
    escribir("ERROR", msg);
}
