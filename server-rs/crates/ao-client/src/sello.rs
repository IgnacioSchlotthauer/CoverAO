//! Entrada cifrada (C-247, D-549): lo que lleva una contraseña sale en un sobre que sólo abre el
//! servidor (`ao_protocol::sellado`).
//!
//! Al conectar se espera la clave pública del servidor antes de mandar nada. La primera vez se
//! recuerda (`servidores-conocidos.txt`, al lado de la configuración); si después cambia o falta,
//! no se manda la contraseña: puede haber alguien en el medio.

use std::path::{Path, PathBuf};

use ao_protocol::sellado::{a_hex, de_hex, sellar, Clave, Reto};
use ao_protocol::{ClientPacket, PaqueteExtraCliente};
use macroquad::prelude::*;

use crate::app::*;
use crate::ui::{self, r};

/// Cuánto se espera la clave del servidor después de conectar.
const ESPERA: f64 = 6.0;
const ARCHIVO: &str = "servidores-conocidos.txt";

/// La clave de un servidor conocido cambió: qué se estaba por hacer.
struct Cambio {
    direccion: String,
    publica: Clave,
    accion: AlConectar,
}

#[derive(Default)]
pub struct Sello {
    /// Lo que ofreció el servidor de esta conexión.
    ofrecido: Option<(Clave, Reto)>,
    /// Hasta cuándo se espera la clave; `None` si no se está esperando.
    hasta: Option<f64>,
    direccion: String,
    cambio: Option<Cambio>,
}

impl Sello {
    pub fn direccion(&self) -> &str {
        &self.direccion
    }

    pub fn preguntando(&self) -> bool {
        self.cambio.is_some()
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Decision {
    /// Es la de siempre.
    Mandar,
    /// Primera vez en este servidor.
    Recordar,
    Cambio,
    /// Nunca ofreció cifrar: es un servidor sin entrada cifrada.
    SinCifrar,
    /// Antes cifraba y ahora no dice nada.
    Falta,
}

fn decidir(conocida: Option<&Clave>, ofrecida: Option<&Clave>) -> Decision {
    match (conocida, ofrecida) {
        (Some(c), Some(o)) if c == o => Decision::Mandar,
        (Some(_), Some(_)) => Decision::Cambio,
        (None, Some(_)) => Decision::Recordar,
        (None, None) => Decision::SinCifrar,
        (Some(_), None) => Decision::Falta,
    }
}

fn conocida(archivo: &Path, direccion: &str) -> Option<Clave> {
    std::fs::read_to_string(archivo).ok()?.lines().find_map(|l| {
        let (d, k) = l.split_once(' ')?;
        (d == direccion).then(|| de_hex(k)).flatten()
    })
}

fn recordar(archivo: &Path, direccion: &str, publica: &Clave) -> std::io::Result<()> {
    let antes = std::fs::read_to_string(archivo).unwrap_or_default();
    let mut t: String = antes
        .lines()
        .filter(|l| l.split_once(' ').is_some_and(|(d, _)| d != direccion))
        .map(|l| format!("{l}\n"))
        .collect();
    t.push_str(&format!("{direccion} {}\n", a_hex(publica)));
    std::fs::write(archivo, t)
}

impl App {
    fn archivo_conocidos(&self) -> PathBuf {
        self.ruta_cfg.with_file_name(ARCHIVO)
    }

    /// Conexión nueva a `direccion`.
    pub fn sello_nuevo(&mut self, direccion: &str) {
        self.sello = Sello {
            direccion: direccion.into(),
            ..Default::default()
        };
    }

    /// Se abrió la conexión y hay algo para mandar: esperar la clave.
    pub fn sello_esperar(&mut self) {
        self.sello.hasta = Some(get_time() + ESPERA);
    }

    pub fn sello_recibido(&mut self, publica: Clave, reto: Reto) {
        self.sello.ofrecido = Some((publica, reto));
        self.sello_resolver();
    }

    /// Cada cuadro: ¿se terminó la espera?
    pub fn sello_revisar(&mut self) {
        if self.red.is_none() {
            self.sello.hasta = None;
        } else if self.sello.hasta.is_some_and(|t| get_time() >= t) {
            self.sello_resolver();
        }
    }

    fn sello_resolver(&mut self) {
        if self.sello.hasta.take().is_none() {
            return;
        }
        let archivo = self.archivo_conocidos();
        let dir = self.sello.direccion.clone();
        let publica = self.sello.ofrecido.map(|(p, _)| p);
        match decidir(conocida(&archivo, &dir).as_ref(), publica.as_ref()) {
            Decision::Mandar => {}
            Decision::Recordar => self.sello_guardar(&dir, &publica.unwrap_or_default()),
            Decision::SinCifrar => {
                crate::registro::info("el servidor no ofrece la entrada cifrada");
            }
            Decision::Cambio => {
                crate::registro::error(&format!("la clave de {dir} cambió"));
                let accion = std::mem::replace(&mut self.al_conectar, AlConectar::Nada);
                self.desconectar();
                self.sello.cambio = Some(Cambio {
                    direccion: dir,
                    publica: publica.unwrap_or_default(),
                    accion,
                });
                return;
            }
            Decision::Falta => {
                crate::registro::error(&format!("{dir} no mandó su clave"));
                self.al_conectar = AlConectar::Nada;
                self.desconectar();
                self.sello_salir();
                self.mensaje("El servidor no confirmó que la conexión sea segura, así que no se mandó tu contraseña. Probá de nuevo en un rato.");
                return;
            }
        }
        self.mandar_al_conectar();
    }

    fn sello_guardar(&mut self, dir: &str, publica: &Clave) {
        if let Err(e) = recordar(&self.archivo_conocidos(), dir, publica) {
            crate::registro::error(&format!("no se pudo guardar la clave de {dir}: {e}"));
        }
    }

    /// Sin conexión, la pantalla de la cuenta no sirve.
    fn sello_salir(&mut self) {
        if matches!(self.pantalla, Pantalla::Cuenta | Pantalla::CrearPj) {
            self.volver_al_login();
        }
    }

    /// La pregunta cuando cambió la clave de un servidor conocido.
    pub fn dialogo_sello(&mut self) {
        if self.sello.cambio.is_none() {
            return;
        }
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.45),
        );
        let b = self.dialogo_oscuro(
            Some("La clave del servidor cambió"),
            "No es la misma que la última vez que entraste. Puede ser que hayan reinstalado el servidor, pero también que alguien esté en el medio para quedarse con tu contraseña. Si nadie avisó del cambio, no entres.",
            &["No entrar", "Entrar igual"],
        );
        self.ui.click_usado = true;
        let no = b == Some(0) || self.ui.escape;
        self.ui.escape = false;
        if no {
            self.sello.cambio = None;
            self.sello_salir();
        } else if b == Some(1) {
            if let Some(c) = self.sello.cambio.take() {
                self.sello_guardar(&c.direccion, &c.publica);
                self.conectar(c.accion);
            }
        }
    }

    /// Manda un paquete que lleva una contraseña.
    pub fn enviar_con_clave(&mut self, p: ClientPacket) {
        if self.sello.ofrecido.is_none() {
            return self.enviar(p);
        }
        match ao_protocol::encode_client(std::slice::from_ref(&p)) {
            Ok(b) => self.enviar_sobre(&b),
            // Sin el paquete en el registro: lleva la contraseña.
            Err(e) => crate::registro::error(&format!("no se pudo codificar la contraseña: {e}")),
        }
    }

    /// Lo mismo, para los comandos de cuenta (`BORRARPJ`, `RECUPERAR`).
    pub fn comando_con_clave(&mut self, texto: String) {
        if self.sello.ofrecido.is_none() {
            return self.comando_extra(texto);
        }
        self.enviar_sobre(&PaqueteExtraCliente::Comando { texto }.bytes());
    }

    /// `carta` en un sobre que sólo abre este servidor. `None`: no se puede (sin clave no se manda nada).
    pub fn sellar(&self, carta: &[u8]) -> Option<Vec<u8>> {
        let (publica, reto) = self.sello.ofrecido?;
        sellar(&publica, &reto, carta).map_err(|e| crate::registro::error(&format!("no se pudo cifrar: {e}"))).ok()
    }

    fn enviar_sobre(&mut self, carta: &[u8]) {
        let Some((publica, reto)) = self.sello.ofrecido else {
            return;
        };
        match sellar(&publica, &reto, carta) {
            Ok(sobre) => self.enviar_extra(PaqueteExtraCliente::Sellado { sobre }),
            Err(e) => {
                crate::registro::error(&format!("no se pudo cifrar: {e}"));
                self.mensaje("No se pudo mandar tu contraseña de forma segura. Probá de nuevo.");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_se_manda_a_quien_corresponde() {
        let (a, b): (Clave, Clave) = ([1; 32], [2; 32]);
        assert_eq!(decidir(None, Some(&a)), Decision::Recordar);
        assert_eq!(decidir(Some(&a), Some(&a)), Decision::Mandar);
        assert_eq!(decidir(Some(&a), Some(&b)), Decision::Cambio);
        assert_eq!(decidir(Some(&a), None), Decision::Falta);
        assert_eq!(decidir(None, None), Decision::SinCifrar);
    }

    #[test]
    fn recuerda_la_clave_de_cada_servidor() {
        let d = std::env::temp_dir().join(format!("coverao-sello-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let f = d.join(ARCHIVO);
        let (a, b): (Clave, Clave) = ([1; 32], [2; 32]);
        assert_eq!(conocida(&f, "1.2.3.4:7666"), None);
        recordar(&f, "1.2.3.4:7666", &a).unwrap();
        recordar(&f, "1.2.3.4:7667", &b).unwrap();
        assert_eq!((conocida(&f, "1.2.3.4:7666"), conocida(&f, "1.2.3.4:7667")), (Some(a), Some(b)));
        recordar(&f, "1.2.3.4:7666", &b).unwrap();
        assert_eq!(conocida(&f, "1.2.3.4:7666"), Some(b));
        assert_eq!(std::fs::read_to_string(&f).unwrap().lines().count(), 2);
        std::fs::remove_dir_all(&d).unwrap();
    }
}
