//! Cambio de contraseña desde Opciones → *Cuenta* (`frmNewPassword` del cliente viejo).
//!
//! Manda `ChangePassword { old_pass, new_pass }` (ID 102, `HandleChangePassword`,
//! Protocol.bas:6003; Rust `ao-game/src/usercmds.rs`). El servidor compara la actual sin
//! distinguir mayúsculas y **guarda la nueva en mayúsculas** (`UCase$`), pero al entrar
//! (`ConectarCuenta`, Cuentas.bas:90) compara la contraseña tal cual: con el servidor de hoy,
//! después de cambiarla hay que escribirla en mayúsculas. El cliente lo avisa y se queda con la
//! nueva en mayúsculas para reconectar.

use crate::app::*;

/// Largo máximo (el del campo de la pantalla de entrada).
pub const MAX_CLAVE: usize = 30;

/// Revisa los tres campos (actual, nueva, repetida). `None` si se puede mandar.
pub fn validar_cambio_clave(c: &[String; 3]) -> Option<&'static str> {
    let [actual, nueva, repetida] = c;
    if actual.is_empty() {
        return Some("Escribí tu contraseña actual.");
    }
    if nueva.is_empty() {
        return Some("Escribí la contraseña nueva.");
    }
    if nueva != repetida {
        return Some("Las contraseñas nuevas no coinciden.");
    }
    if nueva.chars().count() > MAX_CLAVE {
        return Some("La contraseña nueva es demasiado larga (hasta 30 letras).");
    }
    // `WriteASCIIString`: sólo letras que entran en un byte, y nada de espacios al principio o
    // al final (el campo de entrada no los distingue a simple vista).
    if nueva.chars().any(|ch| (ch as u32) > 0xFF || ch.is_control()) || nueva.trim() != nueva {
        return Some("La contraseña nueva tiene caracteres que no se pueden usar.");
    }
    None
}

/// Qué contestó el servidor a `ChangePassword`, según el mensaje de consola.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Respuesta {
    Cambiada,
    Rechazada,
}

pub fn respuesta(mensaje: &str) -> Option<Respuesta> {
    let m = mensaje.trim();
    if m.starts_with("La contraseña fue cambiada") {
        Some(Respuesta::Cambiada)
    } else if m.starts_with("La contraseña actual proporcionada no es correcta") || m.starts_with("Debe especificar una contraseña nueva") {
        Some(Respuesta::Rechazada)
    } else {
        None
    }
}

impl App {
    /// Mensaje del servidor mientras se espera la respuesta a `ChangePassword`.
    pub fn al_mensaje_contrasena(&mut self, chat: &str) {
        let Some(nueva) = self.clave_pedida.clone() else { return };
        match respuesta(chat) {
            Some(Respuesta::Cambiada) => {
                self.clave_pedida = None;
                // El servidor (D-091) la guarda tal cual se escribió.
                self.clave = nueva;
                self.mensaje("La contraseña fue cambiada.");
            }
            Some(Respuesta::Rechazada) => {
                self.clave_pedida = None;
                self.mensaje(chat.trim().to_string());
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(a: &str, b: &str, r: &str) -> [String; 3] {
        [a.into(), b.into(), r.into()]
    }

    #[test]
    fn validacion() {
        assert_eq!(validar_cambio_clave(&c("vieja", "nueva", "nueva")), None);
        assert!(validar_cambio_clave(&c("", "nueva", "nueva")).is_some());
        assert!(validar_cambio_clave(&c("vieja", "", "")).is_some());
        assert_eq!(validar_cambio_clave(&c("vieja", "nueva", "Nueva")), Some("Las contraseñas nuevas no coinciden."));
        assert!(validar_cambio_clave(&c("vieja", &"x".repeat(31), &"x".repeat(31))).is_some());
        assert!(validar_cambio_clave(&c("vieja", " nueva", " nueva")).is_some());
        assert!(validar_cambio_clave(&c("vieja", "año€", "año€")).is_some());
        assert_eq!(validar_cambio_clave(&c("vieja", "año", "año")), None);
    }

    #[test]
    fn respuestas_del_servidor() {
        assert_eq!(respuesta("La contraseña fue cambiada con éxito"), Some(Respuesta::Cambiada));
        assert_eq!(
            respuesta("La contraseña actual proporcionada no es correcta. La contraseña no ha sido cambiada, inténtelo de nuevo."),
            Some(Respuesta::Rechazada)
        );
        assert_eq!(respuesta("Debe especificar una contraseña nueva, inténtelo de nuevo"), Some(Respuesta::Rechazada));
        assert_eq!(respuesta("Has construido el arma!."), None);
    }
}
