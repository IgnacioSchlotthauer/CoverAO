//! Estado del servidor en la pantalla de conexión: cada tanto se abre una conexión TCP a la
//! dirección configurada (en otro hilo) y se mide cuánto tarda en aceptarla. La conexión se
//! cierra enseguida, sin mandar nada.

use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::{Duration, Instant};

/// Cada cuánto se vuelve a comprobar (segundos).
pub const CADA: f64 = 15.0;
const ESPERA: Duration = Duration::from_secs(3);

#[derive(Debug, Clone, PartialEq)]
pub enum Estado {
    Comprobando,
    /// En línea, con lo que tardó en aceptar la conexión (ms).
    EnLinea(u32),
    SinRespuesta,
}

#[derive(Default)]
pub struct Sonda {
    pub estado: Option<Estado>,
    direccion: String,
    ultima: f64,
    rx: Option<Receiver<Option<u32>>>,
}

fn probar(dir: &str) -> Option<u32> {
    let addrs: Vec<_> = dir.to_socket_addrs().ok()?.collect();
    for a in addrs {
        let t = Instant::now();
        if let Ok(s) = TcpStream::connect_timeout(&a, ESPERA) {
            let ms = t.elapsed().as_millis().min(u32::MAX as u128) as u32;
            let _ = s.shutdown(std::net::Shutdown::Both);
            return Some(ms.max(1));
        }
    }
    None
}

impl Sonda {
    /// Llamar en cada cuadro de la pantalla de conexión. `ahora` en segundos; `forzar` para
    /// comprobar ya (botón de actualizar).
    pub fn atender(&mut self, direccion: &str, ahora: f64, forzar: bool) {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(r) => {
                    self.estado = Some(r.map(Estado::EnLinea).unwrap_or(Estado::SinRespuesta));
                    self.rx = None;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.estado = Some(Estado::SinRespuesta);
                    self.rx = None;
                }
            }
        }
        let cambio = direccion != self.direccion;
        if !(forzar || cambio || self.estado.is_none() || ahora - self.ultima >= CADA) {
            return;
        }
        self.direccion = direccion.to_string();
        self.ultima = ahora;
        if cambio || forzar || self.estado.is_none() {
            self.estado = Some(Estado::Comprobando);
        }
        let (tx, rx) = channel();
        let dir = direccion.to_string();
        std::thread::spawn(move || {
            let _ = tx.send(probar(&dir));
        });
        self.rx = Some(rx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn en_linea_y_sin_respuesta() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let dir = l.local_addr().unwrap().to_string();
        assert!(probar(&dir).is_some());
        drop(l);
        assert_eq!(probar("no-existe.invalid:1"), None);
    }
}
