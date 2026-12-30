//! Cambio de contraseña desde Opciones → *Cuenta* (`frmNewPassword` del cliente viejo).
//!
//! Manda `ChangePassword { old_pass, new_pass }` (ID 102, `HandleChangePassword`,
//! Protocol.bas:6003; Rust `ao-game/src/usercmds.rs`). El servidor compara la actual sin
//! distinguir mayúsculas y **guarda la nueva en mayúsculas** (`UCase$`), pero al entrar
//! (`ConectarCuenta`, Cuentas.bas:90) compara la contraseña tal cual: con el servidor de hoy,
//! después de cambiarla hay que escribirla en mayúsculas. El cliente lo avisa y se queda con la
//! nueva en mayúsculas para reconectar.
//!
//! También: borrar un personaje desde la pantalla de cuenta (D-207) y recuperar la contraseña
//! con la respuesta secreta desde la pantalla de entrada (D-208). Los dos mandan un
//! `PaqueteExtraCliente::Comando` (`BORRARPJ nombre|contraseña`, `RECUPERAR cuenta|respuesta|nueva`)
//! que el servidor acepta sin personaje en juego.

use macroquad::prelude::*;

use crate::app::*;
use crate::oscuro::O_APAGADO;
use crate::ui::{self, r, OpcCampo};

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
    if nueva
        .chars()
        .any(|ch| (ch as u32) > 0xFF || ch.is_control())
        || nueva.trim() != nueva
    {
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

/// Cómo empiezan los rechazos del servidor (`handle_change_password` y, en el Battle, `battle_deja_pasar`).
const RECHAZOS: [&str; 7] = [
    "La contraseña actual proporcionada no es correcta",
    "Debe especificar una contraseña nueva",
    "La contraseña nueva",
    "Demasiados intentos fallidos",
    "Esperá unos segundos y probá de nuevo",
    "No se pudo cambiar la contraseña",
    "La contraseña de la cuenta se cambia en el Mundo",
];

/// Una cuenta nueva con el nombre o la contraseña más largos de lo que deja escribir la entrada.
pub fn cuenta_nueva_larga(nombre: &str, clave: &str) -> Option<&'static str> {
    if nombre.chars().count() > MAX_CLAVE {
        Some("El nombre de la cuenta es demasiado largo (hasta 30 letras).")
    } else if clave.chars().count() > MAX_CLAVE {
        Some("La contraseña es demasiado larga (hasta 30 letras).")
    } else {
        None
    }
}

pub fn respuesta(mensaje: &str) -> Option<Respuesta> {
    let m = mensaje.trim();
    if m.starts_with("La contraseña fue cambiada") {
        Some(Respuesta::Cambiada)
    } else if RECHAZOS.iter().any(|t| m.starts_with(t)) {
        Some(Respuesta::Rechazada)
    } else {
        None
    }
}

/// El comando para borrar un personaje, o por qué no se puede. `elegido` es el personaje
/// seleccionado; `escrito` lo que tipeó el jugador para confirmar.
pub fn comando_borrar(elegido: &str, escrito: &str, clave: &str) -> Result<String, &'static str> {
    if !escrito.trim().eq_ignore_ascii_case(elegido.trim()) {
        return Err("Escribí el nombre del personaje tal cual para confirmar.");
    }
    if clave.is_empty() {
        return Err("Escribí la contraseña de la cuenta.");
    }
    Ok(format!("BORRARPJ {}|{clave}", elegido.trim()))
}

/// El comando para recuperar la contraseña (`campos`: cuenta, respuesta, nueva, repetida), o
/// por qué no se puede. Sin respuesta ni contraseña nueva sólo pregunta cuál es la pregunta.
pub fn comando_recuperar(
    campos: &[String; 4],
    solo_pregunta: bool,
) -> Result<String, &'static str> {
    let [cuenta, resp, nueva, repetida] = campos;
    let cuenta = cuenta.trim();
    if cuenta.is_empty() {
        return Err("Escribí el nombre de la cuenta.");
    }
    if cuenta.contains('|') {
        return Err("Nombre de cuenta inválido.");
    }
    if solo_pregunta {
        return Ok(format!("RECUPERAR {cuenta}"));
    }
    if resp.trim().is_empty() {
        return Err("Escribí la respuesta secreta.");
    }
    if resp.contains('|') {
        return Err("La respuesta no puede tener el carácter |.");
    }
    if let Some(e) = validar_cambio_clave(&["-".to_string(), nueva.clone(), repetida.clone()]) {
        return Err(e);
    }
    Ok(format!("RECUPERAR {cuenta}|{}|{nueva}", resp.trim()))
}

/// D-555: el servidor no acepta estas contraseñas para una cuenta nueva.
pub fn clave_nueva_facil(cuenta: &str, clave: &str) -> Option<&'static str> {
    (clave.trim().chars().count() < 5 || clave.trim().eq_ignore_ascii_case(cuenta.trim()))
        .then_some("La contraseña tiene que tener al menos 5 caracteres y no puede ser igual al nombre de la cuenta.")
}

impl App {
    /// Vuelve a la pantalla de entrada desde la cuenta o el juego, sin dejar la contraseña
    /// escrita (el cliente nunca la guarda; "Recordar" guarda sólo el nombre de la cuenta).
    pub fn volver_al_login(&mut self) {
        self.pantalla = Pantalla::Conectar;
        self.cuenta_reintento = false;
        self.clave.clear();
        self.ver_clave = false;
        self.borrar_pj = None;
        self.pjs.clear();
        self.pj_sel = None;
        self.ui.foco = None;
    }

    /// D-207: la ventana de confirmación para borrar el personaje elegido.
    pub fn dialogo_borrar_pj(&mut self) {
        let Some(mut campos) = self.borrar_pj.take() else {
            return;
        };
        let Some(pj) = self
            .pj_sel
            .and_then(|i| self.pjs.get(i))
            .filter(|p| !p.nombre.is_empty())
            .cloned()
        else {
            return;
        };
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        // C-195: con el panel oscuro de los diálogos.
        let a = r(215.0, 150.0, 370.0, 300.0);
        let (mut cerrar, y0) = self.ventana_oscura(a, "Borrar personaje");
        let x = a.x + 26.0;
        let w = a.w - 52.0;
        let aviso = format!(
            "Vas a borrar a {} (nivel {}). No se puede deshacer desde el juego.",
            pj.nombre, pj.nivel
        );
        for (i, l) in self.ui.envolver(&aviso, w, 12.0).iter().enumerate().take(2) {
            self.ui.texto_caja(
                l,
                r(x, y0 + i as f32 * 15.0, w, 15.0),
                ui::Alin::Centro,
                12.0,
                Color::new(1.0, 0.72, 0.55, 1.0),
                true,
                ui::Trazo::Sombra,
            );
        }
        self.etiqueta_oscura("Escribí el nombre del personaje", x, y0 + 38.0);
        let mut enter = self.ui.campo(
            "borrar.0",
            r(x, y0 + 55.0, w, 24.0),
            &mut campos[0],
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        self.etiqueta_oscura("Contraseña de la cuenta", x, y0 + 88.0);
        enter |= self.ui.campo(
            "borrar.1",
            r(x, y0 + 105.0, w, 24.0),
            &mut campos[1],
            OpcCampo {
                clave: true,
                max: 30,
                solo_numeros: false,
            },
        );
        self.ui.texto_caja(
            "Se guarda una copia: un administrador lo puede devolver.",
            r(x, y0 + 136.0, w, 15.0),
            ui::Alin::Centro,
            11.0,
            O_APAGADO,
            false,
            ui::Trazo::Sombra,
        );
        let yb = a.y + a.h - 50.0;
        cerrar |= self.ui.boton(r(x, yb, 140.0, 30.0), "Cancelar") || self.ui.escape;
        let listo =
            campos[0].trim().eq_ignore_ascii_case(pj.nombre.trim()) && !campos[1].is_empty();
        let borrar = self
            .ui
            .boton_ex(r(x + w - 140.0, yb, 140.0, 30.0), "Borrar", listo)
            || (enter && listo);
        self.fin_oscuro();
        if cerrar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if borrar {
            match comando_borrar(&pj.nombre, &campos[0], &campos[1]) {
                Ok(c) if self.red.as_ref().is_some_and(|r| r.conectado) => {
                    self.comando_con_clave(c);
                    campos[1].clear();
                }
                Ok(_) => self
                    .mensaje("Se perdió la conexión con el servidor. Volvé a entrar a la cuenta."),
                Err(e) => self.mensaje(e),
            }
        }
        self.borrar_pj = Some(campos);
    }

    /// D-208: recuperar la contraseña con la respuesta secreta, con el panel oscuro (C-195)
    /// como crear cuenta.
    pub fn pantalla_recuperar(&mut self) {
        self.fondo("conectar.jpg");
        self.ui.rect(
            r(147.0, 229.0, 15.0, 14.0),
            Color::new(0.03, 0.03, 0.03, 1.0),
        );
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        self.tomar_avisos();
        let a = r(190.0, 112.0, 420.0, 430.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Recuperar la contraseña");
        let x = a.x + 28.0;
        let w = a.w - 56.0;
        let nota = "Con la respuesta secreta que elegiste al crear la cuenta podés poner una contraseña nueva.";
        for (i, l) in self.ui.envolver(nota, w, 12.0).iter().enumerate().take(2) {
            self.ui.texto_caja(
                l,
                r(x, y0 + i as f32 * 15.0, w, 15.0),
                ui::Alin::Centro,
                12.0,
                O_APAGADO,
                false,
                ui::Trazo::Sombra,
            );
        }
        let etiquetas = [
            "Nombre de la cuenta",
            "Respuesta secreta",
            "Contraseña nueva",
            "Repetir la contraseña nueva",
        ];
        let mut enter = false;
        let mut y = y0 + 38.0;
        let mut ver_pregunta = false;
        for (i, et) in etiquetas.iter().enumerate() {
            self.etiqueta_oscura(et, x, y);
            let ancho = if i == 0 { w - 136.0 } else { w };
            let mut v = std::mem::take(&mut self.recuperar[i]);
            let antes = v.len();
            enter |= self.ui.campo(
                &format!("rec.{i}"),
                r(x, y + 17.0, ancho, 24.0),
                &mut v,
                OpcCampo {
                    clave: i >= 2,
                    max: 40,
                    solo_numeros: false,
                },
            );
            if v.len() != antes {
                self.aviso_login = None;
            }
            self.recuperar[i] = v;
            if i == 0 {
                ver_pregunta = self
                    .ui
                    .boton(r(x + w - 128.0, y + 16.0, 128.0, 26.0), "Ver mi pregunta");
            }
            y += 50.0;
        }
        let caja = r(x, y, w, 34.0);
        if let Some(m) = self.aviso_login.clone() {
            // La pregunta secreta no es un error: va en un recuadro neutro.
            let tipo = if m.contains("con éxito") {
                1
            } else if m.starts_with("Tu pregunta secreta")
                || m.starts_with("Tu cuenta tiene una pregunta")
            {
                2
            } else {
                0
            };
            self.aviso_oscuro(&m, caja, tipo);
        } else {
            self.ui.texto_caja(
                "Tab: siguiente campo · Enter: cambiar la contraseña",
                caja,
                ui::Alin::Centro,
                12.0,
                O_APAGADO,
                false,
                ui::Trazo::Sombra,
            );
        }
        let yb = a.y + a.h - 52.0;
        let volver = self.ui.boton(r(x, yb, 130.0, 30.0), "Volver");
        let cambiar = self
            .ui
            .boton(r(x + w - 196.0, yb, 196.0, 30.0), "Cambiar la contraseña");
        self.fin_oscuro();
        if ver_pregunta {
            self.enviar_recuperar(true);
        }
        if volver || cerrar || self.ui.escape {
            self.ui.escape = false;
            self.aviso_login = None;
            self.pantalla = Pantalla::Conectar;
            return;
        }
        if cambiar || enter {
            self.aviso_login = None;
            self.enviar_recuperar(false);
        }
        self.tomar_avisos();
    }

    fn enviar_recuperar(&mut self, solo_pregunta: bool) {
        if self.conectando {
            return;
        }
        match comando_recuperar(&self.recuperar, solo_pregunta) {
            Ok(c) => self.conectar(AlConectar::Recuperar(c)),
            Err(e) => self.mensaje(e),
        }
    }

    /// El servidor contestó y cerró la conexión de recuperar.
    pub fn al_terminar_recuperar(&mut self, error: Option<String>) {
        if self.mensajes.iter().any(|m| m.contains("restablecida")) {
            // Lista: a la pantalla de entrada con la cuenta escrita (la contraseña no).
            self.cuenta = self.recuperar[0].trim().to_string();
            self.recuperar = Default::default();
            self.volver_al_login();
            self.ui.foco = Some(ui::id("con.clave"));
            return;
        }
        self.recuperar[2].clear();
        self.recuperar[3].clear();
        if self.mensajes.is_empty() {
            self.mensaje(
                error.unwrap_or_else(|| "El servidor no contestó. Probá de nuevo.".into()),
            );
        }
    }

    /// `ErrorMsg` o `ShowMessageBox`.
    pub(crate) fn mensaje_del_servidor(&mut self, m: String) {
        self.servidor_hablo = true;
        if matches!(self.al_conectar, AlConectar::CrearCuenta { .. } | AlConectar::Recuperar(_)) {
            self.contesto = Some(m);
        } else {
            self.mensaje(m);
        }
    }

    /// C-253: se cerró la conexión que creaba la cuenta. Sólo si el servidor dijo que la creó se va a la
    /// pantalla de entrada con los datos puestos. Si no, el jugador sigue en el formulario con el
    /// motivo: antes quedaba para entrar con un nombre que podía ser de otro.
    pub(crate) fn al_terminar_crear(&mut self, nombre: String, clave: String, contesto: Option<String>, error: Option<String>) {
        self.aviso_login = None;
        if let Some(m) = contesto.as_ref().filter(|m| m.contains("creada con exito")) {
            self.volver_al_login();
            (self.cuenta, self.clave) = (nombre, clave);
            self.nueva_cuenta = Default::default();
            self.mensaje(m.clone());
        } else {
            self.pantalla = Pantalla::CrearCuenta;
            // Un servidor de antes de D-555 corta sin contestar si el nombre está ocupado.
            self.mensaje(contesto.or(error).unwrap_or_else(|| {
                "No se pudo crear la cuenta: ese nombre ya puede estar en uso. Probá con otro.".into()
            }));
        }
    }

    /// Mensaje del servidor mientras se espera la respuesta a `ChangePassword`.
    pub fn al_mensaje_contrasena(&mut self, chat: &str) {
        let Some(nueva) = self.clave_pedida.clone() else {
            return;
        };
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
        assert_eq!(
            validar_cambio_clave(&c("vieja", "nueva", "Nueva")),
            Some("Las contraseñas nuevas no coinciden.")
        );
        assert!(validar_cambio_clave(&c("vieja", &"x".repeat(31), &"x".repeat(31))).is_some());
        assert!(validar_cambio_clave(&c("vieja", " nueva", " nueva")).is_some());
        assert!(validar_cambio_clave(&c("vieja", "año€", "año€")).is_some());
        assert_eq!(validar_cambio_clave(&c("vieja", "año", "año")), None);
    }

    #[test]
    fn contrasenas_faciles() {
        for (cuenta, clave) in [("asd", "asd"), ("paladin", " Paladin "), ("pepe", "1234"), ("pepe", "     ")] {
            assert!(clave_nueva_facil(cuenta, clave).is_some(), "{cuenta} {clave}");
        }
        assert_eq!(clave_nueva_facil("pepe", "clave"), None);
    }

    #[test]
    fn borrar_y_recuperar() {
        assert_eq!(
            comando_borrar("Pepe", " pepe ", "clave"),
            Ok("BORRARPJ Pepe|clave".into())
        );
        assert!(comando_borrar("Pepe", "Pep", "clave").is_err());
        assert!(comando_borrar("Pepe", "Pepe", "").is_err());
        let c = |a: &str, b: &str, n: &str, r: &str| {
            [a.to_string(), b.to_string(), n.to_string(), r.to_string()]
        };
        assert_eq!(
            comando_recuperar(&c(" Mi Cuenta ", "", "", ""), true),
            Ok("RECUPERAR Mi Cuenta".into())
        );
        assert_eq!(
            comando_recuperar(&c("cta", " Rosario ", "nueva", "nueva"), false),
            Ok("RECUPERAR cta|Rosario|nueva".into())
        );
        assert!(comando_recuperar(&c("cta", "", "nueva", "nueva"), false).is_err());
        assert!(comando_recuperar(&c("cta", "r", "nueva", "otra"), false).is_err());
        assert!(comando_recuperar(&c("", "r", "n", "n"), true).is_err());
    }

    #[test]
    fn respuestas_del_servidor() {
        assert_eq!(
            respuesta("La contraseña fue cambiada con éxito"),
            Some(Respuesta::Cambiada)
        );
        assert_eq!(
            respuesta("La contraseña actual proporcionada no es correcta. La contraseña no ha sido cambiada, inténtelo de nuevo."),
            Some(Respuesta::Rechazada)
        );
        assert_eq!(
            respuesta("Debe especificar una contraseña nueva, inténtelo de nuevo"),
            Some(Respuesta::Rechazada)
        );
        // C-308: con cualquiera de estos el botón quedaba en "Esperando al servidor…".
        for m in [
            "Demasiados intentos fallidos. Esperá unos minutos y probá de nuevo.",
            "Esperá unos segundos y probá de nuevo.",
            "La contraseña nueva tiene caracteres que no se pueden usar.",
            "La contraseña nueva puede tener hasta 30 letras.",
            "No se pudo cambiar la contraseña. Probá más tarde.",
            "La contraseña de la cuenta se cambia en el Mundo.",
        ] {
            assert_eq!(respuesta(m), Some(Respuesta::Rechazada), "{m}");
        }
        assert_eq!(respuesta("Has construido el arma!."), None);
    }

    #[test]
    fn largo_de_una_cuenta_nueva() {
        let (justa, larga) = ("a".repeat(30), "a".repeat(31));
        assert!(cuenta_nueva_larga(&justa, &justa).is_none());
        assert!(cuenta_nueva_larga(&larga, "x").is_some_and(|m| m.contains("nombre")));
        assert!(cuenta_nueva_larga("x", &larga).is_some_and(|m| m.contains("contraseña")));
    }
}
