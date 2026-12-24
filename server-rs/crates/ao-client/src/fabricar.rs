//! "Fabricar N" en herrería y carpintería (como el `MacroLadder` del cliente de referencia
//! Argentum Online 2.0: `frmHerrero.frm` / `frmMain.MacroLadder_Timer`).
//!
//! El protocolo no tiene cantidad: `CraftBlacksmith` / `CraftCarpenter` fabrican **uno**
//! (`HandleCraftBlacksmith`, Protocol.bas:2287 → `HerreroConstruirItem`, Trabajo.bas:360;
//! en Rust `ao-game/src/oficios.rs`). El servidor no les pone intervalo, pero para no mandar
//! una ráfaga (y quedar como lo haría la mano de un jugador, igual que el macro de trabajo del
//! cliente viejo) el cliente manda un pedido cada [`INTERVALO`] segundos hasta completar la
//! cantidad. Se corta solo cuando el servidor avisa que faltan materiales o energía, si el
//! personaje muere o se queda sin energía, o con *Detener*.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica::rgb;

/// Segundos entre dos pedidos (`IntervaloTrabajo` de `Server.ini` = 700 ms, con margen; el
/// macro de trabajo del cliente viejo usa 900 ms).
pub const INTERVALO: f64 = 0.9;
/// Cantidad máxima de una tanda.
pub const MAXIMO: u32 = 999;

#[derive(Debug, Clone, PartialEq)]
pub struct Fabricacion {
    /// `true` carpintería, `false` herrería.
    pub carpinteria: bool,
    pub item: i16,
    pub nombre: String,
    pub total: u32,
    /// Pedidos ya mandados.
    pub mandados: u32,
    /// Hora del próximo pedido.
    pub proximo: f64,
}

impl Fabricacion {
    pub fn restantes(&self) -> u32 {
        self.total.saturating_sub(self.mandados)
    }
    /// Texto para la ventana: "Fabricando 3 de 10".
    pub fn estado(&self) -> String {
        format!(
            "Fabricando {} de {}",
            self.mandados.min(self.total),
            self.total
        )
    }
}

/// Cantidad escrita en el campo: de 1 a [`MAXIMO`] (vacío o 0 = 1).
pub fn cantidad(t: &str) -> u32 {
    t.trim().parse::<u32>().unwrap_or(1).clamp(1, MAXIMO)
}

/// ¿El mensaje del servidor corta la fabricación? ("No tenes suficientes lingotes de hierro.",
/// "No tenes suficientes madera.", "No tienes suficiente energía.", `oficios.rs`).
pub fn corta(mensaje: &str) -> bool {
    let m = mensaje.trim().to_lowercase();
    m.starts_with("no tenes suficiente")
        || m.starts_with("no tienes suficiente")
        || m.starts_with("no tenés suficiente")
        // Alquimia/Sastrería sin la herramienta equipada (D-163/D-164).
        || m.starts_with("para fabricar eso")
        // D-110: sin el serrucho o sin skill.
        || m.starts_with("para trabajar la madera")
        || (m.starts_with("necesitás ") && m.ends_with(" para construir eso."))
}

impl App {
    /// Botón *Construir*: uno solo como siempre, o una tanda si la cantidad es mayor que 1.
    pub fn fabricar(&mut self, carpinteria: bool, item: i16, nombre: &str, total: u32) {
        let total = total.clamp(1, MAXIMO);
        self.mandar_fabricar(carpinteria, item);
        if total == 1 {
            self.fabricacion = None;
            return;
        }
        self.consola(
            format!("Comenzás a fabricar {total} {nombre}."),
            rgb(0, 200, 200),
            true,
            false,
            Canal::Chat,
        );
        self.fabricacion = Some(Fabricacion {
            carpinteria,
            item,
            nombre: nombre.to_string(),
            total,
            mandados: 1,
            proximo: get_time() + INTERVALO,
        });
    }

    fn mandar_fabricar(&mut self, carpinteria: bool, item: i16) {
        if carpinteria {
            self.enviar(C::CraftCarpenter { item });
        } else {
            self.enviar(C::CraftBlacksmith { item });
        }
    }

    /// Corta la tanda en curso (con un aviso en la consola).
    pub fn detener_fabricacion(&mut self, motivo: &str) {
        if let Some(f) = self.fabricacion.take() {
            let t = format!(
                "Fabricación detenida ({} de {}){motivo}.",
                f.mandados.min(f.total),
                f.total
            );
            self.consola(t, rgb(0, 200, 200), true, false, Canal::Chat);
        }
    }

    /// Cada cuadro: manda el próximo pedido de la tanda.
    pub fn atender_fabricacion(&mut self) {
        let Some(f) = self.fabricacion.clone() else {
            return;
        };
        if get_time() < f.proximo {
            return;
        }
        if self.user.muerto() {
            self.detener_fabricacion(": estás muerto");
            return;
        }
        if self.user.max_sta > 0 && self.user.min_sta <= 0 {
            self.detener_fabricacion(": no tenés energía");
            return;
        }
        if f.restantes() == 0 {
            self.fabricacion = None;
            self.consola(
                format!("Terminaste de fabricar {} {}.", f.total, f.nombre),
                rgb(0, 200, 200),
                true,
                false,
                Canal::Chat,
            );
            return;
        }
        self.mandar_fabricar(f.carpinteria, f.item);
        self.fabricacion = Some(Fabricacion {
            mandados: f.mandados + 1,
            proximo: get_time() + INTERVALO,
            ..f
        });
    }

    /// Mensajes de la consola que importan a lo que está en curso (fabricar, cambiar la
    /// contraseña).
    pub fn al_mensaje_servidor(&mut self, chat: &str) {
        if self.fabricacion.is_some() && corta(chat) {
            self.detener_fabricacion("");
        }
        self.al_mensaje_contrasena(chat);
        if let Some(v) = self.v.correo.as_mut() {
            crate::foro::carta_enviada(v, chat);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cantidades() {
        assert_eq!(cantidad(""), 1);
        assert_eq!(cantidad("0"), 1);
        assert_eq!(cantidad(" 25 "), 25);
        assert_eq!(cantidad("5000"), MAXIMO);
        assert_eq!(cantidad("abc"), 1);
    }

    #[test]
    fn mensajes_que_cortan() {
        assert!(corta("No tenes suficientes lingotes de hierro."));
        assert!(corta("No tenes suficientes madera."));
        assert!(corta("Para trabajar la madera tenés que tener el serrucho equipado."));
        assert!(corta("Necesitás 40 de carpintería para construir eso."));
        assert!(corta("No tienes suficiente energía."));
        assert!(!corta("Has construido el arma!."));
    }

    #[test]
    fn estado() {
        let f = Fabricacion {
            carpinteria: false,
            item: 1,
            nombre: "Espada".into(),
            total: 10,
            mandados: 3,
            proximo: 0.0,
        };
        assert_eq!(f.restantes(), 7);
        assert_eq!(f.estado(), "Fabricando 3 de 10");
    }
}
