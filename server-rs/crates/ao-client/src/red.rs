//! Conexión con el servidor en un hilo aparte.
//!
//! El hilo conecta (con tiempo límite), manda el saludo del cliente nuevo, lee del socket y
//! decodifica los paquetes con `ao-protocol`; el bucle del juego los recibe por un canal sin
//! bloquearse nunca. Escribir es directo sobre un clon del socket (paquetes chicos, `nodelay`).

use ao_protocol::{ClientPacket, DecodedServer, ServerPacket};
use std::io::{Read, Write};
use std::net::{Shutdown, TcpStream, ToSocketAddrs};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::time::Duration;

pub enum Evento {
    Conectado(TcpStream),
    Paquete(Box<ServerPacket>),
    /// Paquete que sólo manda el servidor nuevo al cliente nuevo (`ao_protocol::extra`).
    Extra(Box<ao_protocol::PaqueteExtra>),
    /// La conexión terminó. `Some` si fue por un error (texto para el jugador).
    Cerrado(Option<String>),
}

pub struct Red {
    rx: Receiver<Evento>,
    escritor: Option<TcpStream>,
    pub conectado: bool,
    pub cerrado: bool,
    /// Bytes enviados y recibidos (para el panel de depuración).
    pub enviados: u64,
}

fn hilo(direccion: String, tx: std::sync::mpsc::Sender<Evento>) {
    let addrs: Vec<_> = match direccion.to_socket_addrs() {
        Ok(a) => a.collect(),
        Err(e) => {
            crate::registro::error(&format!("no se pudo resolver {direccion}: {e}"));
            let _ = tx.send(Evento::Cerrado(Some(
                "No se encontró el servidor. Revisá la dirección en las opciones.".into(),
            )));
            return;
        }
    };
    let mut stream = None;
    let mut ultimo_error = String::new();
    for a in &addrs {
        match TcpStream::connect_timeout(a, Duration::from_secs(8)) {
            Ok(s) => {
                stream = Some(s);
                break;
            }
            Err(e) => ultimo_error = e.to_string(),
        }
    }
    let Some(mut s) = stream else {
        crate::registro::error(&format!(
            "no se pudo conectar a {direccion}: {ultimo_error}"
        ));
        let _ = tx.send(Evento::Cerrado(Some(
            "No se pudo conectar con el servidor. Puede estar apagado o sin Internet.".into(),
        )));
        return;
    };
    let _ = s.set_nodelay(true);
    let _ = s.write_all(&ao_protocol::hola_cliente_nuevo());
    match s.try_clone() {
        Ok(c) => {
            if tx.send(Evento::Conectado(c)).is_err() {
                return;
            }
        }
        Err(e) => {
            let _ = tx.send(Evento::Cerrado(Some(format!("Error de conexión: {e}"))));
            return;
        }
    }
    crate::registro::info(&format!("conectado a {direccion}"));
    let mut buf: Vec<u8> = Vec::with_capacity(16384);
    let mut tmp = [0u8; 8192];
    loop {
        let n = match s.read(&mut tmp) {
            Ok(0) => {
                let _ = tx.send(Evento::Cerrado(None));
                return;
            }
            Ok(n) => n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => {
                crate::registro::info(&format!("conexión cerrada: {e}"));
                let _ = tx.send(Evento::Cerrado(None));
                return;
            }
        };
        buf.extend_from_slice(&tmp[..n]);
        let mut consumido = 0;
        loop {
            match ao_protocol::decode_server(&buf[consumido..]) {
                DecodedServer::Packet(p, k) => {
                    consumido += k;
                    if tx.send(Evento::Paquete(Box::new(p))).is_err() {
                        return;
                    }
                }
                DecodedServer::Extra(p, k) => {
                    consumido += k;
                    if tx.send(Evento::Extra(Box::new(p))).is_err() {
                        return;
                    }
                }
                DecodedServer::Incomplete => break,
                DecodedServer::Unknown(id) => {
                    crate::registro::error(&format!(
                        "paquete desconocido del servidor (ID {id}); bytes: {:?}",
                        &buf[consumido..buf.len().min(consumido + 32)]
                    ));
                    let _ = s.shutdown(Shutdown::Both);
                    let _ = tx.send(Evento::Cerrado(Some(
                        "Se perdió la sincronización con el servidor. Volvé a conectar.".into(),
                    )));
                    return;
                }
                DecodedServer::Error(e) => {
                    crate::registro::error(&format!("paquete inválido del servidor: {e}"));
                    let _ = s.shutdown(Shutdown::Both);
                    let _ = tx.send(Evento::Cerrado(Some(
                        "Se recibió un paquete inválido del servidor.".into(),
                    )));
                    return;
                }
            }
        }
        buf.drain(..consumido);
    }
}

impl Red {
    pub fn conectar(direccion: &str) -> Red {
        let (tx, rx) = channel();
        let d = direccion.to_string();
        std::thread::Builder::new()
            .name("red".into())
            .spawn(move || hilo(d, tx))
            .expect("no se pudo crear el hilo de red");
        Red {
            rx,
            escritor: None,
            conectado: false,
            cerrado: false,
            enviados: 0,
        }
    }

    /// Próximo evento, si hay.
    pub fn recibir(&mut self) -> Option<Evento> {
        match self.rx.try_recv() {
            Ok(Evento::Conectado(s)) => {
                self.escritor = Some(s);
                self.conectado = true;
                Some(Evento::Conectado(self.escritor.as_ref()?.try_clone().ok()?))
            }
            Ok(Evento::Cerrado(m)) => {
                self.conectado = false;
                self.cerrado = true;
                self.escritor = None;
                Some(Evento::Cerrado(m))
            }
            Ok(e) => Some(e),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                if self.cerrado {
                    None
                } else {
                    self.cerrado = true;
                    self.conectado = false;
                    Some(Evento::Cerrado(None))
                }
            }
        }
    }

    pub fn enviar(&mut self, p: ClientPacket) {
        self.enviar_con_cola(p, &[]);
    }

    /// Manda `p` seguido de `cola` en una sola escritura. Para los paquetes cuyo último campo
    /// el servidor lee aparte de la cola (`/CI` lee la cantidad después de validar, R-019/R-091)
    /// y que `ClientPacket` no trae.
    pub fn enviar_con_cola(&mut self, p: ClientPacket, cola: &[u8]) {
        let Some(s) = self.escritor.as_mut() else {
            return;
        };
        match ao_protocol::encode_client(std::slice::from_ref(&p)) {
            Ok(mut b) => {
                b.extend_from_slice(cola);
                self.enviados += b.len() as u64;
                if let Err(e) = s.write_all(&b) {
                    crate::registro::error(&format!("no se pudo enviar: {e}"));
                    let _ = s.shutdown(Shutdown::Both);
                }
            }
            Err(e) => crate::registro::error(&format!("no se pudo codificar {p:?}: {e}")),
        }
    }

    /// Manda un paquete que sólo entiende el servidor nuevo (`ao_protocol::PaqueteExtraCliente`).
    pub fn enviar_extra(&mut self, p: &ao_protocol::PaqueteExtraCliente) {
        let Some(s) = self.escritor.as_mut() else {
            return;
        };
        let b = p.bytes();
        if b.is_empty() {
            crate::registro::error(&format!("no se pudo codificar {p:?}"));
            return;
        }
        self.enviados += b.len() as u64;
        if let Err(e) = s.write_all(&b) {
            crate::registro::error(&format!("no se pudo enviar: {e}"));
            let _ = s.shutdown(Shutdown::Both);
        }
    }

    /// Dirección del servidor al que se está conectado.
    pub fn ip_servidor(&self) -> Option<std::net::IpAddr> {
        Some(self.escritor.as_ref()?.peer_addr().ok()?.ip())
    }

    pub fn cerrar(&mut self) {
        if let Some(s) = self.escritor.take() {
            let _ = s.shutdown(Shutdown::Both);
        }
        self.conectado = false;
    }
}

impl Drop for Red {
    fn drop(&mut self) {
        self.cerrar();
    }
}
