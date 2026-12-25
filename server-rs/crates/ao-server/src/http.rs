//! Servidor HTTP mínimo para las actualizaciones del cliente, en el mismo puerto del juego.
//!
//! `net` le pasa las conexiones cuyo primer byte es `G` o `H` (`GET `/`HEAD `). Ningún cliente
//! del juego empieza así: una conexión sin loguear cuyo primer paquete no es de login (IDs 0 a
//! 3) se cierra en `handle_incoming_data` (Protocol.bas `HandleIncomingData`), y `G` = 71
//! (`TrainList`) y `H` = 72 (`Rest`) no lo son. El cliente nuevo saluda primero con
//! `ao_protocol::ID_HOLA_CLIENTE_NUEVO` (250), que tampoco.
//!
//! Sirve archivos de una carpeta (`[actualizaciones] dir`): sólo `GET` y `HEAD`, con `Range`,
//! conexión persistente, sin listado de carpetas, sin `..`, sin archivos ocultos ni enlaces que
//! salgan de la carpeta, con tope de conexiones (total y por IP) y de tiempo.
//!
//! D-449: con `[admin] token` configurado atiende además `/estado` (página) y `/estado.json`
//! (ver [`crate::estado`]), sólo con el token correcto (`?token=` o `Authorization: Bearer`).
//!
//! D-493: en el battle atiende además `/ranking` y `/ranking.json`, públicos (ver
//! [`crate::ranking_web`]).

use std::collections::HashMap;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::net::TcpStream;

/// Tamaño máximo de la cabecera de un pedido.
const MAX_CABECERA: usize = 8 * 1024;
/// Pedidos por conexión persistente.
const MAX_PEDIDOS: usize = 10_000;

/// Configuración del servidor de actualizaciones.
#[derive(Debug, Clone)]
pub struct HttpConfig {
    /// Carpeta servida.
    pub dir: PathBuf,
    /// Conexiones HTTP simultáneas en total.
    pub max_conexiones: usize,
    /// Conexiones HTTP simultáneas por IP.
    pub max_por_ip: usize,
    /// Tiempo máximo sin recibir ni poder enviar datos.
    pub inactividad: Duration,
    /// Duración máxima de una conexión.
    pub duracion_max: Duration,
}

/// `true` si una conexión que empieza con este byte se atiende como HTTP.
pub fn parece_http(primer_byte: u8) -> bool {
    primer_byte == b'G' || primer_byte == b'H'
}

/// Estado compartido entre conexiones.
pub struct Http {
    cfg: HttpConfig,
    panel: Option<Arc<crate::estado::Panel>>,
    ranking: Option<Arc<crate::ranking_web::Pagina>>,
    activas: Mutex<(usize, HashMap<IpAddr, usize>)>,
}

/// Lugar ocupado en los topes de conexiones; se libera al soltarlo.
struct Cupo<'a> {
    http: &'a Http,
    ip: IpAddr,
}

impl Drop for Cupo<'_> {
    fn drop(&mut self) {
        if let Ok(mut g) = self.http.activas.lock() {
            g.0 = g.0.saturating_sub(1);
            if let Some(n) = g.1.get_mut(&self.ip) {
                *n -= 1;
                if *n == 0 {
                    g.1.remove(&self.ip);
                }
            }
        }
    }
}

impl Http {
    /// Prepara el servidor.
    pub fn new(cfg: HttpConfig) -> Arc<Self> {
        Self::con_panel(cfg, None)
    }

    /// Como [`Http::new`], con el panel de estado (D-449).
    pub fn con_panel(cfg: HttpConfig, panel: Option<Arc<crate::estado::Panel>>) -> Arc<Self> {
        Self::completo(cfg, panel, None)
    }

    /// Como [`Http::con_panel`], con la página pública del ranking (D-493).
    pub fn completo(
        cfg: HttpConfig,
        panel: Option<Arc<crate::estado::Panel>>,
        ranking: Option<Arc<crate::ranking_web::Pagina>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            cfg,
            panel,
            ranking,
            activas: Mutex::new((0, HashMap::new())),
        })
    }

    fn ocupar(&self, ip: IpAddr) -> Option<Cupo<'_>> {
        let mut g = self.activas.lock().ok()?;
        let por_ip = g.1.get(&ip).copied().unwrap_or(0);
        if g.0 >= self.cfg.max_conexiones || por_ip >= self.cfg.max_por_ip {
            return None;
        }
        g.0 += 1;
        *g.1.entry(ip).or_insert(0) += 1;
        Some(Cupo { http: self, ip })
    }

    /// Atiende una conexión HTTP hasta que se cierre o se pase de tiempo.
    pub async fn atender(self: Arc<Self>, mut s: TcpStream, ip: IpAddr) {
        let Some(_cupo) = self.ocupar(ip) else {
            tracing::debug!(%ip, "HTTP: sin lugar, 503");
            let _ = tokio::time::timeout(
                Duration::from_secs(2),
                responder_error(&mut s, 503, "Service Unavailable", true),
            )
            .await;
            return;
        };
        let r = tokio::time::timeout(self.cfg.duracion_max, self.conexion(&mut s, ip)).await;
        if r.is_err() {
            tracing::debug!(%ip, "HTTP: conexión cerrada por tiempo máximo");
        }
        let _ = s.shutdown().await;
    }

    async fn conexion(&self, s: &mut TcpStream, ip: IpAddr) {
        let mut buf: Vec<u8> = Vec::with_capacity(1024);
        for _ in 0..MAX_PEDIDOS {
            let cab = match leer_cabecera(s, &mut buf, self.cfg.inactividad).await {
                Ok(Some(c)) => c,
                Ok(None) => return, // el cliente cerró o se quedó callado
                Err(Mal(code, txt)) => {
                    let _ = self.con_tiempo(responder_error(s, code, txt, true)).await;
                    return;
                }
            };
            let seguir = match self.responder(s, &cab, ip).await {
                Ok(seguir) => seguir,
                Err(e) => {
                    tracing::debug!(%ip, "HTTP: {e}");
                    return;
                }
            };
            tracing::debug!(%ip, metodo = cab.metodo, ruta = cab.ruta, "HTTP");
            if !seguir || cab.cerrar {
                return;
            }
        }
    }

    async fn con_tiempo<F: std::future::Future<Output = std::io::Result<()>>>(
        &self,
        f: F,
    ) -> std::io::Result<()> {
        tokio::time::timeout(self.cfg.inactividad, f)
            .await
            .map_err(|_| std::io::Error::new(std::io::ErrorKind::TimedOut, "inactividad"))?
    }

    /// Responde un pedido. `Ok(false)`: cerrar la conexión.
    async fn responder(&self, s: &mut TcpStream, cab: &Pedido, ip: IpAddr) -> std::io::Result<bool> {
        let cerrar = cab.cerrar;
        if cab.metodo != "GET" && cab.metodo != "HEAD" {
            self.con_tiempo(responder_error(s, 405, "Method Not Allowed", true))
                .await?;
            return Ok(false);
        }
        if let (Some(panel), "/estado" | "/estado.json" | "/balance.json") = (&self.panel, cab.ruta.as_str()) {
            self.responder_panel(s, cab, panel).await?;
            return Ok(true);
        }
        if let (Some(pagina), "/ranking" | "/ranking.json") = (&self.ranking, cab.ruta.as_str()) {
            self.responder_ranking(s, cab, pagina, ip).await?;
            return Ok(true);
        }
        let Some(path) = resolver(&self.cfg.dir, &cab.ruta).await else {
            self.con_tiempo(responder_error(s, 404, "Not Found", cerrar))
                .await?;
            return Ok(true);
        };
        let mut f = match tokio::fs::File::open(&path).await {
            Ok(f) => f,
            Err(_) => {
                self.con_tiempo(responder_error(s, 404, "Not Found", cerrar))
                    .await?;
                return Ok(true);
            }
        };
        let largo = f.metadata().await?.len();
        let (estado, desde, n, rango) = match cab.rango.as_deref().map(|r| parse_rango(r, largo)) {
            Some(Rango::Insatisfacible) => {
                let extra = format!("Content-Range: bytes */{largo}\r\n");
                self.con_tiempo(responder(
                    s,
                    416,
                    "Range Not Satisfiable",
                    &extra,
                    b"",
                    cerrar,
                ))
                .await?;
                return Ok(true);
            }
            Some(Rango::Parte(a, b)) => (
                206,
                a,
                b - a + 1,
                Some(format!("Content-Range: bytes {a}-{b}/{largo}\r\n")),
            ),
            Some(Rango::Ignorar) | None => (200, 0, largo, None),
        };
        let tipo = if path.extension().is_some_and(|e| e == "json") {
            "application/json"
        } else {
            "application/octet-stream"
        };
        let cabecera = format!(
            "HTTP/1.1 {estado} {}\r\nContent-Length: {n}\r\nContent-Type: {tipo}\r\nAccept-Ranges: bytes\r\nCache-Control: no-cache\r\n{}Connection: {}\r\n\r\n",
            if estado == 206 { "Partial Content" } else { "OK" },
            rango.unwrap_or_default(),
            if cerrar { "close" } else { "keep-alive" }
        );
        self.con_tiempo(s.write_all(cabecera.as_bytes())).await?;
        if cab.metodo == "HEAD" {
            return Ok(true);
        }
        f.seek(std::io::SeekFrom::Start(desde)).await?;
        let mut faltan = n;
        let mut b = vec![0u8; 64 * 1024];
        while faltan > 0 {
            let k = (b.len() as u64).min(faltan) as usize;
            let leidos = f.read(&mut b[..k]).await?;
            if leidos == 0 {
                // El archivo se achicó mientras se mandaba (se está publicando uno nuevo).
                return Ok(false);
            }
            self.con_tiempo(s.write_all(&b[..leidos])).await?;
            faltan -= leidos as u64;
        }
        Ok(true)
    }
}

struct Pedido {
    metodo: String,
    ruta: String,
    /// Lo que viene después de `?` (no se loguea: puede traer el token del panel).
    query: String,
    /// `Authorization: Bearer ...` (no se loguea).
    bearer: Option<String>,
    rango: Option<String>,
    cerrar: bool,
}

impl Http {
    /// `/estado` y `/estado.json` (D-449). Sin el token correcto: 401, sin decir nada más.
    async fn responder_panel(
        &self,
        s: &mut TcpStream,
        cab: &Pedido,
        panel: &crate::estado::Panel,
    ) -> std::io::Result<()> {
        let dado = cab
            .bearer
            .clone()
            .or_else(|| parametro(&cab.query, "token"))
            .unwrap_or_default();
        let seguridad = "Cache-Control: no-store\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\n";
        if !panel.autorizado(&dado) {
            // Un poco de espera para que probar tokens a ciegas sea lento.
            tokio::time::sleep(Duration::from_millis(300)).await;
            return self
                .con_tiempo(responder(
                    s,
                    401,
                    "Unauthorized",
                    seguridad,
                    b"401 Unauthorized\n",
                    cab.cerrar,
                ))
                .await;
        }
        let (tipo, cuerpo) = if cab.ruta == "/estado.json" {
            ("application/json; charset=utf-8", panel.json())
        } else if cab.ruta == "/balance.json" {
            let dias = parametro(&cab.query, "dias").and_then(|d| d.parse().ok()).unwrap_or(7);
            let parejo = parametro(&cab.query, "parejo").is_some_and(|p| p == "1");
            let Some(j) = panel.balance(dias.min(3650), parejo).await else {
                return self.con_tiempo(responder(s, 404, "Not Found", seguridad, b"404 Not Found\n", cab.cerrar)).await;
            };
            ("application/json; charset=utf-8", j)
        } else {
            (
                "text/html; charset=utf-8",
                crate::estado::PAGINA.as_bytes().to_vec(),
            )
        };
        let extra = format!(
            "{seguridad}Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; connect-src 'self'\r\n"
        );
        let cuerpo = if cab.metodo == "HEAD" { Vec::new() } else { cuerpo };
        self.con_tiempo(responder_tipo(s, 200, "OK", tipo, &extra, &cuerpo, cab.cerrar))
            .await
    }
}

impl Http {
    /// `/ranking` y `/ranking.json` del battle (D-493): sin token, sólo datos públicos.
    async fn responder_ranking(
        &self,
        s: &mut TcpStream,
        cab: &Pedido,
        pagina: &crate::ranking_web::Pagina,
        ip: IpAddr,
    ) -> std::io::Result<()> {
        if !pagina.permitir(ip) {
            let extra = "Retry-After: 60\r\nCache-Control: no-store\r\n";
            let txt = "Demasiados pedidos. Probá de nuevo en un minuto.\n".as_bytes();
            let tipo = "text/plain; charset=utf-8";
            return self
                .con_tiempo(responder_tipo(s, 429, "Too Many Requests", tipo, extra, txt, cab.cerrar))
                .await;
        }
        // Sólo se miran estas cuatro claves y cada una elige entre valores fijos: nada de lo que
        // viene en el pedido vuelve en la respuesta.
        let de = |k: &str| parametro(&cab.query, k).unwrap_or_default();
        let pedido = pagina.pedido(&["tabla", "periodo", "clase"].map(de).join(" "), &de("temporada"));
        let (tipo, cuerpo) = if cab.ruta == "/ranking.json" {
            ("application/json; charset=utf-8", pagina.json(pedido))
        } else {
            ("text/html; charset=utf-8", pagina.html(pedido).into_bytes())
        };
        let extra = "Cache-Control: public, max-age=30\r\nReferrer-Policy: no-referrer\r\nX-Content-Type-Options: nosniff\r\nX-Frame-Options: DENY\r\nContent-Security-Policy: default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'\r\n";
        let cuerpo = if cab.metodo == "HEAD" { Vec::new() } else { cuerpo };
        self.con_tiempo(responder_tipo(s, 200, "OK", tipo, extra, &cuerpo, cab.cerrar))
            .await
    }
}

/// Valor de `clave` en una query `a=1&b=2` (con `%XX` y `+` decodificados).
fn parametro(query: &str, clave: &str) -> Option<String> {
    query.split('&').find_map(|p| {
        let (k, v) = p.split_once('=')?;
        (k == clave).then(|| decodificar(v))
    })
}

fn decodificar(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let hex = |c: u8| (c as char).to_digit(16);
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                match (hex(b[i + 1]), hex(b[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 2;
                    }
                    _ => out.push(b'%'),
                }
            }
            x => out.push(x),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

struct Mal(u16, &'static str);

/// Lee una cabecera completa. Los bytes que sobran (un pedido siguiente) quedan en `buf`.
async fn leer_cabecera(
    s: &mut TcpStream,
    buf: &mut Vec<u8>,
    inactividad: Duration,
) -> Result<Option<Pedido>, Mal> {
    let fin = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > MAX_CABECERA {
            return Err(Mal(431, "Request Header Fields Too Large"));
        }
        let mut tmp = [0u8; 2048];
        match tokio::time::timeout(inactividad, s.read(&mut tmp)).await {
            Ok(Ok(0)) | Ok(Err(_)) | Err(_) => return Ok(None),
            Ok(Ok(n)) => buf.extend_from_slice(&tmp[..n]),
        }
    };
    if fin > MAX_CABECERA {
        return Err(Mal(431, "Request Header Fields Too Large"));
    }
    let texto = std::str::from_utf8(&buf[..fin]).map_err(|_| Mal(400, "Bad Request"))?;
    let mut lineas = texto.split("\r\n");
    let primera = lineas.next().unwrap_or("");
    let mut p = primera.split(' ');
    let (Some(metodo), Some(objetivo), Some(version), None) =
        (p.next(), p.next(), p.next(), p.next())
    else {
        return Err(Mal(400, "Bad Request"));
    };
    if version != "HTTP/1.1" && version != "HTTP/1.0" {
        return Err(Mal(505, "HTTP Version Not Supported"));
    }
    let (ruta, query) = objetivo.split_once('?').unwrap_or((objetivo, ""));
    let mut pedido = Pedido {
        metodo: metodo.to_string(),
        ruta: ruta.to_string(),
        query: query.to_string(),
        bearer: None,
        rango: None,
        cerrar: version == "HTTP/1.0",
    };
    for l in lineas {
        let Some((k, v)) = l.split_once(':') else {
            return Err(Mal(400, "Bad Request"));
        };
        let v = v.trim();
        match k.trim().to_ascii_lowercase().as_str() {
            "range" => pedido.rango = Some(v.to_string()),
            "authorization" => {
                if let Some(t) = v.strip_prefix("Bearer ") {
                    pedido.bearer = Some(t.trim().to_string());
                }
            }
            "connection" => {
                if v.eq_ignore_ascii_case("close") {
                    pedido.cerrar = true;
                } else if v.eq_ignore_ascii_case("keep-alive") {
                    pedido.cerrar = false;
                }
            }
            // GET y HEAD no llevan cuerpo; con uno no se sabría dónde empieza el siguiente.
            "content-length" if v != "0" => return Err(Mal(400, "Bad Request")),
            "transfer-encoding" => return Err(Mal(400, "Bad Request")),
            _ => {}
        }
    }
    buf.drain(..fin + 4);
    Ok(Some(pedido))
}

/// Ruta del pedido → archivo dentro de `raiz`. `None` si no es válida, no existe, es una
/// carpeta o sale de `raiz` (por `..`, por un enlace o por lo que sea).
pub async fn resolver(raiz: &Path, ruta: &str) -> Option<PathBuf> {
    let rel = ruta.strip_prefix('/')?;
    if rel.is_empty() || rel.len() > 512 {
        return None;
    }
    // Sólo caracteres simples: nada de %, \, :, espacios, etc. (los nombres publicados son
    // `manifiesto.json` y `objetos/<sha256>`).
    if !rel
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
    {
        return None;
    }
    let mut p = raiz.to_path_buf();
    for comp in rel.split('/') {
        if comp.is_empty() || comp.starts_with('.') {
            return None; // `..`, `.`, `//`, ocultos
        }
        p.push(comp);
    }
    let raiz_c = tokio::fs::canonicalize(raiz).await.ok()?;
    let p_c = tokio::fs::canonicalize(&p).await.ok()?;
    if !p_c.starts_with(&raiz_c) {
        return None;
    }
    let m = tokio::fs::metadata(&p_c).await.ok()?;
    m.is_file().then_some(p_c)
}

#[derive(Debug, PartialEq, Eq)]
enum Rango {
    /// Bytes `a..=b`.
    Parte(u64, u64),
    /// Fuera del archivo: 416.
    Insatisfacible,
    /// Mal formado o múltiple: se manda todo (RFC 9110 §14.2 permite ignorarlo).
    Ignorar,
}

fn parse_rango(r: &str, largo: u64) -> Rango {
    let Some(spec) = r.trim().strip_prefix("bytes=") else {
        return Rango::Ignorar;
    };
    if spec.contains(',') {
        return Rango::Ignorar;
    }
    let Some((a, b)) = spec.trim().split_once('-') else {
        return Rango::Ignorar;
    };
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() {
        // Sufijo: los últimos n bytes.
        let Ok(n) = b.parse::<u64>() else {
            return Rango::Ignorar;
        };
        if n == 0 || largo == 0 {
            return Rango::Insatisfacible;
        }
        return Rango::Parte(largo.saturating_sub(n), largo - 1);
    }
    let Ok(a) = a.parse::<u64>() else {
        return Rango::Ignorar;
    };
    let b = if b.is_empty() {
        largo.saturating_sub(1)
    } else {
        match b.parse::<u64>() {
            Ok(b) if b >= a => b.min(largo.saturating_sub(1)),
            _ => return Rango::Ignorar,
        }
    };
    if a >= largo {
        return Rango::Insatisfacible;
    }
    Rango::Parte(a, b)
}

async fn responder(
    s: &mut TcpStream,
    code: u16,
    txt: &str,
    extra: &str,
    cuerpo: &[u8],
    cerrar: bool,
) -> std::io::Result<()> {
    responder_tipo(s, code, txt, "text/plain; charset=utf-8", extra, cuerpo, cerrar).await
}

async fn responder_tipo(
    s: &mut TcpStream,
    code: u16,
    txt: &str,
    tipo: &str,
    extra: &str,
    cuerpo: &[u8],
    cerrar: bool,
) -> std::io::Result<()> {
    let c = format!(
        "HTTP/1.1 {code} {txt}\r\nContent-Length: {}\r\nContent-Type: {tipo}\r\n{extra}Connection: {}\r\n\r\n",
        cuerpo.len(),
        if cerrar { "close" } else { "keep-alive" }
    );
    let mut v = c.into_bytes();
    v.extend_from_slice(cuerpo);
    s.write_all(&v).await
}

async fn responder_error(
    s: &mut TcpStream,
    code: u16,
    txt: &str,
    cerrar: bool,
) -> std::io::Result<()> {
    let extra = if code == 405 {
        "Allow: GET, HEAD\r\n"
    } else {
        ""
    };
    responder(
        s,
        code,
        txt,
        extra,
        format!("{code} {txt}\n").as_bytes(),
        cerrar,
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rangos() {
        assert_eq!(parse_rango("bytes=0-9", 100), Rango::Parte(0, 9));
        assert_eq!(parse_rango("bytes=10-", 100), Rango::Parte(10, 99));
        assert_eq!(parse_rango("bytes=-10", 100), Rango::Parte(90, 99));
        assert_eq!(parse_rango("bytes=-1000", 100), Rango::Parte(0, 99));
        assert_eq!(parse_rango("bytes=50-1000", 100), Rango::Parte(50, 99));
        assert_eq!(parse_rango("bytes=100-", 100), Rango::Insatisfacible);
        assert_eq!(parse_rango("bytes=0-", 0), Rango::Insatisfacible);
        assert_eq!(parse_rango("bytes=5-1", 100), Rango::Ignorar);
        assert_eq!(parse_rango("bytes=0-1,5-6", 100), Rango::Ignorar);
        assert_eq!(parse_rango("items=0-1", 100), Rango::Ignorar);
    }

    #[test]
    fn primer_byte_del_juego_no_es_http() {
        // Los paquetes de login (los únicos aceptados antes de loguear) son IDs 0..=3.
        for id in 0u8..=3 {
            assert!(!parece_http(id));
        }
        assert!(!parece_http(ao_protocol::ID_HOLA_CLIENTE_NUEVO));
        assert!(parece_http(b'G') && parece_http(b'H'));
    }
}
