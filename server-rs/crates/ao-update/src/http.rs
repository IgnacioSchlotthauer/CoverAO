//! Cliente HTTP/1.1 mínimo sobre `std::net::TcpStream`: sólo `GET`, con `Range` y conexión
//! persistente. Sin TLS: la integridad la dan la firma del manifiesto y el SHA-256 de cada
//! archivo, no el canal.

use crate::Error;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Tamaño máximo de la cabecera de una respuesta.
const MAX_CABECERA: usize = 16 * 1024;

/// Conexión (reutilizable) a un servidor `host:puerto`.
pub struct Cliente {
    servidor: String,
    timeout: Duration,
    conexion: Option<BufReader<TcpStream>>,
}

/// Resultado de un `GET`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Respuesta {
    /// Se recibió el cuerpo (o la parte pedida). `desde` es el byte donde empieza lo recibido:
    /// 0 si el servidor ignoró el `Range` y mandó todo.
    Ok {
        /// Primer byte recibido.
        desde: u64,
        /// Bytes recibidos.
        largo: u64,
    },
    /// 404.
    NoEncontrado,
    /// 416: el `Range` pedido está fuera del archivo (lo descargado ya es más largo que él).
    RangoInvalido,
}

impl Cliente {
    /// Prepara un cliente; no conecta hasta el primer pedido.
    pub fn new(servidor: impl Into<String>, timeout: Duration) -> Self {
        Self {
            servidor: servidor.into(),
            timeout,
            conexion: None,
        }
    }

    fn conectar(&self) -> Result<BufReader<TcpStream>, Error> {
        let addrs = self
            .servidor
            .to_socket_addrs()
            .map_err(|e| Error::Red(format!("no se encontró {}: {e}", self.servidor)))?;
        let mut ultimo = None;
        for a in addrs {
            match TcpStream::connect_timeout(&a, self.timeout) {
                Ok(s) => {
                    s.set_read_timeout(Some(self.timeout)).ok();
                    s.set_write_timeout(Some(self.timeout)).ok();
                    s.set_nodelay(true).ok();
                    return Ok(BufReader::with_capacity(64 * 1024, s));
                }
                Err(e) => ultimo = Some(e),
            }
        }
        Err(Error::Red(match ultimo {
            Some(e) => format!("no se pudo conectar a {}: {e}", self.servidor),
            None => format!("no se encontró {}", self.servidor),
        }))
    }

    /// `GET ruta` desde el byte `desde` (0 = todo). El cuerpo se pasa a `destino` en pedazos,
    /// junto con la posición de cada pedazo dentro del archivo completo (si el servidor ignora
    /// el `Range`, el primer pedazo llega con posición 0 y hay que descartar lo que se tenía).
    /// Rechaza cuerpos de más de `max` bytes. Si una conexión reutilizada se cayó antes de
    /// responder, reintenta una vez con una conexión nueva.
    pub fn get(
        &mut self,
        ruta: &str,
        desde: u64,
        max: u64,
        destino: &mut dyn FnMut(u64, &[u8]) -> std::io::Result<()>,
    ) -> Result<Respuesta, Error> {
        let reutilizada = self.conexion.is_some();
        match self.get_una_vez(ruta, desde, max, destino) {
            Err(Error::SinRespuesta(_)) if reutilizada => {
                self.conexion = None;
                self.get_una_vez(ruta, desde, max, destino)
            }
            Err(Error::SinRespuesta(m)) => Err(Error::Red(m)),
            r => r,
        }
    }

    fn get_una_vez(
        &mut self,
        ruta: &str,
        desde: u64,
        max: u64,
        destino: &mut dyn FnMut(u64, &[u8]) -> std::io::Result<()>,
    ) -> Result<Respuesta, Error> {
        let mut c = match self.conexion.take() {
            Some(c) => c,
            None => self.conectar()?,
        };
        let mut pedido = format!(
            "GET /{ruta} HTTP/1.1\r\nHost: {}\r\nUser-Agent: CoverAO-actualizador\r\nAccept-Encoding: identity\r\n",
            self.servidor
        );
        if desde > 0 {
            pedido.push_str(&format!("Range: bytes={desde}-\r\n"));
        }
        pedido.push_str("\r\n");
        c.get_mut()
            .write_all(pedido.as_bytes())
            .map_err(|e| Error::SinRespuesta(format!("enviando pedido: {e}")))?;

        let cab = leer_cabecera(&mut c)?;
        let largo = cab.content_length;
        let mantener = !cab.cerrar;
        let resultado = match cab.estado {
            200 | 206 => {
                let inicio = if cab.estado == 206 {
                    match cab.rango_desde {
                        Some(d) if d == desde => d,
                        _ => {
                            return Err(Error::RespuestaInvalida("Content-Range inesperado".into()))
                        }
                    }
                } else {
                    0
                };
                let largo =
                    largo.ok_or_else(|| Error::Red("respuesta sin Content-Length".into()))?;
                if largo > max {
                    return Err(Error::RespuestaInvalida(format!(
                        "/{ruta}: {largo} bytes, más de lo esperado ({max})"
                    )));
                }
                copiar_cuerpo(&mut c, inicio, largo, destino)?;
                Respuesta::Ok {
                    desde: inicio,
                    largo,
                }
            }
            404 | 416 => {
                // Descartar el cuerpo (corto) para poder reutilizar la conexión.
                let n = largo.unwrap_or(0);
                if n > 64 * 1024 {
                    return Err(Error::Red("cuerpo de error demasiado largo".into()));
                }
                copiar_cuerpo(&mut c, 0, n, &mut |_, _| Ok(()))?;
                if cab.estado == 404 {
                    Respuesta::NoEncontrado
                } else {
                    Respuesta::RangoInvalido
                }
            }
            e => {
                return Err(Error::Red(format!("el servidor respondió {e} a /{ruta}")));
            }
        };
        if mantener && largo.is_some() {
            self.conexion = Some(c);
        }
        Ok(resultado)
    }

    /// `GET` completo a memoria.
    pub fn get_todo(&mut self, ruta: &str, max: u64) -> Result<Option<Vec<u8>>, Error> {
        let mut v = Vec::new();
        match self.get(ruta, 0, max, &mut |_, b| {
            v.extend_from_slice(b);
            Ok(())
        })? {
            Respuesta::Ok { .. } => Ok(Some(v)),
            Respuesta::NoEncontrado => Ok(None),
            Respuesta::RangoInvalido => Err(Error::Red("416 sin Range".into())),
        }
    }
}

struct Cabecera {
    estado: u16,
    content_length: Option<u64>,
    rango_desde: Option<u64>,
    cerrar: bool,
}

fn leer_cabecera(c: &mut BufReader<TcpStream>) -> Result<Cabecera, Error> {
    let mut total = 0usize;
    let mut linea = String::new();
    let mut primera = true;
    let mut cab = Cabecera {
        estado: 0,
        content_length: None,
        rango_desde: None,
        cerrar: false,
    };
    loop {
        linea.clear();
        let n = c
            .by_ref()
            .take((MAX_CABECERA - total) as u64 + 1)
            .read_line(&mut linea);
        let n = match n {
            Ok(0) if primera => {
                return Err(Error::SinRespuesta("el servidor cerró la conexión".into()))
            }
            Ok(0) => return Err(Error::Red("cabecera incompleta".into())),
            Ok(n) => n,
            Err(e) if primera => {
                return Err(Error::SinRespuesta(format!("leyendo respuesta: {e}")))
            }
            Err(e) => return Err(Error::Red(format!("leyendo respuesta: {e}"))),
        };
        total += n;
        if total > MAX_CABECERA {
            return Err(Error::Red("cabecera demasiado larga".into()));
        }
        let l = linea.trim_end_matches(['\r', '\n']);
        if primera {
            primera = false;
            let mut p = l.split(' ');
            let ver = p.next().unwrap_or("");
            if !ver.starts_with("HTTP/1.") {
                return Err(Error::Red(format!("respuesta que no es HTTP: {l:?}")));
            }
            if ver == "HTTP/1.0" {
                cab.cerrar = true;
            }
            cab.estado = p
                .next()
                .and_then(|s| s.parse().ok())
                .ok_or_else(|| Error::Red(format!("línea de estado inválida: {l:?}")))?;
            continue;
        }
        if l.is_empty() {
            return Ok(cab);
        }
        let Some((k, v)) = l.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim().to_ascii_lowercase().as_str() {
            "content-length" => {
                cab.content_length = Some(
                    v.parse()
                        .map_err(|_| Error::Red("Content-Length inválido".into()))?,
                )
            }
            "content-range" => {
                // "bytes a-b/total"
                cab.rango_desde = v
                    .strip_prefix("bytes ")
                    .and_then(|r| r.split('-').next())
                    .and_then(|a| a.trim().parse().ok());
            }
            "connection" => {
                if v.eq_ignore_ascii_case("close") {
                    cab.cerrar = true;
                }
            }
            "transfer-encoding" => {
                return Err(Error::Red("Transfer-Encoding no soportado".into()));
            }
            _ => {}
        }
    }
}

fn copiar_cuerpo(
    c: &mut BufReader<TcpStream>,
    mut pos: u64,
    mut faltan: u64,
    destino: &mut dyn FnMut(u64, &[u8]) -> std::io::Result<()>,
) -> Result<(), Error> {
    let mut buf = vec![0u8; 64 * 1024];
    while faltan > 0 {
        let n = (buf.len() as u64).min(faltan) as usize;
        let leidos = c
            .read(&mut buf[..n])
            .map_err(|e| Error::Red(format!("descarga cortada: {e}")))?;
        if leidos == 0 {
            return Err(Error::Red("descarga cortada: el servidor cerró".into()));
        }
        destino(pos, &buf[..leidos]).map_err(Error::Io)?;
        pos += leidos as u64;
        faltan -= leidos as u64;
    }
    Ok(())
}
