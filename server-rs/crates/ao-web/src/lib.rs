//! La página de la cuenta de LegionAO (D-564, `docs-migracion/PLAN-WEB.md`).
//!
//! Este programa da la cara a internet, así que sabe lo menos posible: muestra la página, le pasa cada pedido
//! al servidor del juego por un socket local ([`juego`]) y dibuja los personajes ([`dibujo`]). No abre cuentas
//! ni personajes, no ve la base de créditos y no decide quién es cada uno: eso lo hace
//! `ao-game/src/cuenta_web.rs`.
//!
//! Escucha sólo en la propia máquina. El candado (https) y la dirección de verdad de cada uno los pone el túnel
//! de Cloudflare, que instala `deploy/instalar-web.sh`.

pub mod config;
pub mod dibujo;
pub mod juego;
pub mod limite;

use ao_protocol::sellado::huella;
use axum::body::{Body, Bytes};
use axum::extract::{ConnectInfo, DefaultBodyLimit, Path, Request, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::Router;
use config::Config;
use dibujo::Figuras;
use limite::Limite;
use serde_json::{json, Value};
use std::net::{IpAddr, Ipv6Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Lo que puede pedir la página.
const ACCIONES: [&str; 33] = [
    "entrar",
    "codigo",
    "reenviar",
    "cancelar",
    "salir",
    "resumen",
    "clave",
    "mail",
    "codigomail",
    "olvidar",
    "cerrar_todo",
    "mercado",
    "mercado_boveda",
    "mercado_publicar",
    "mercado_publicar_personaje",
    "mercado_mios",
    "mercado_personaje",
    "mercado_retirar",
    "mercado_reservar",
    "mercado_cancelar",
    "mercado_pagar",
    "mercado_cobre",
    "mercado_recibir",
    "mercado_decir",
    "mercado_comprobante",
    "mercado_resolver",
    "mercado_captura",
    "mercado_reclamar",
    "mercado_reclamo_decir",
    "mercado_reclamo_resolver",
    "mercado_cuenta",
    "mercado_marca",
    "mercado_bloquear",
];
/// Las que pueden traer una imagen.
const CON_FOTO: [&str; 4] = ["mercado_pagar", "mercado_decir", "mercado_reclamar", "mercado_reclamo_decir"];
const MAX_CUERPO: usize = 4 * 1024;
/// Un comprobante de 700 KB (`MAX_COMPROBANTE` del juego) en base64 y un poco más.
const MAX_CON_FOTO: usize = 960 * 1024;
/// Lo que se recuerda un navegador (`DIAS_RECORDADO` del juego).
const DIAS_EQUIPO: u32 = 60;
const EMPEZAR_DE_NUEVO: &str = "Pasó algo raro. Recargá la página y probá de nuevo.";

pub struct Web {
    cfg: Config,
    figuras: Figuras,
    limite: Limite,
    pagina: String,
    /// Cambia con cada versión de los archivos de la página, para que el navegador no mezcle dos.
    version: String,
}

impl Web {
    pub fn new(cfg: Config) -> Arc<Self> {
        let todo: Vec<u8> = ARCHIVOS.iter().flat_map(|a| a.2.iter().copied()).collect();
        let version = huella(&todo)[..12].to_string();
        let sitio = escapar(&cfg.sitio);
        let pagina = include_str!("../pagina/index.html").replace("{{version}}", &version).replace("{{sitio}}", &sitio);
        Arc::new(Web { figuras: Figuras::new(cfg.actualizaciones.clone()), limite: Limite::default(), pagina, version, cfg })
    }

    /// El que mira de verdad. Detrás del túnel todas las conexiones vienen de la propia máquina y la dirección
    /// la dice Cloudflare; sin túnel (para probar) es la de la conexión. `None`: no vino por el túnel.
    fn ip(&self, h: &HeaderMap, de: SocketAddr) -> Option<IpAddr> {
        if self.cfg.local() {
            return Some(de.ip());
        }
        if !de.ip().is_loopback() {
            return None;
        }
        h.get("cf-connecting-ip")?.to_str().ok()?.trim().parse().ok()
    }

    fn cookie(&self, nombre: &str) -> String {
        // `__Host-` hace que el navegador la acepte sólo con https y sin que otra página del dominio la pise.
        format!("{}{nombre}", if self.cfg.local() { "" } else { "__Host-" })
    }

    fn poner_cookie(&self, h: &mut HeaderMap, nombre: &str, valor: &str, segundos: Option<u32>) {
        let edad = segundos.map(|s| format!("; Max-Age={s}")).unwrap_or_default();
        let segura = if self.cfg.local() { "" } else { "; Secure" };
        let c = format!("{}={valor}; Path=/; HttpOnly; SameSite=Strict{segura}{edad}", self.cookie(nombre));
        if let Ok(v) = HeaderValue::from_str(&c) {
            h.append(header::SET_COOKIE, v);
        }
    }
}

/// Un IPv6 de casa cambia dentro de su red: cuenta la red, no la dirección.
fn sin_vecinos(ip: IpAddr) -> IpAddr {
    match ip.to_canonical() {
        IpAddr::V6(v) => {
            let s = v.segments();
            IpAddr::V6(Ipv6Addr::new(s[0], s[1], s[2], s[3], 0, 0, 0, 0))
        }
        v4 => v4,
    }
}

fn escapar(t: &str) -> String {
    t.replace('&', "&amp;").replace('"', "&quot;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Una cookie del navegador, sólo si tiene la forma de las nuestras (hexadecimal de ese largo).
fn leer_cookie(h: &HeaderMap, nombre: &str, largo: usize) -> String {
    h.get_all(header::COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(';'))
        .filter_map(|c| c.trim().split_once('='))
        .find(|(n, _)| *n == nombre)
        .map(|(_, v)| v)
        .filter(|v| v.len() == largo && v.bytes().all(|b| b.is_ascii_hexdigit()))
        .unwrap_or_default()
        .to_string()
}

pub fn app(w: Arc<Web>) -> Router {
    let mut r = Router::new().route("/", get(portada)).route("/api/{accion}", post(api));
    for a in CON_FOTO {
        let con_foto = move |w: State<Arc<Web>>, de: ConnectInfo<SocketAddr>, h: HeaderMap, cuerpo: Bytes| api(w, de, Path(a.to_string()), h, cuerpo);
        r = r.route(&format!("/api/{a}"), post(con_foto).layer(DefaultBodyLimit::max(MAX_CON_FOTO)));
    }
    r
        .route("/icono/{grh}", get(icono))
        .route("/{*ruta}", get(archivo))
        .layer(DefaultBodyLimit::max(MAX_CUERPO))
        .layer(axum::middleware::from_fn_with_state(w.clone(), seguridad))
        .with_state(w)
}

/// Va en todas las respuestas, y afuera el que no pregunta por esta página.
async fn seguridad(State(w): State<Arc<Web>>, r: Request, sigue: Next) -> Response {
    let host = r.headers().get(header::HOST).and_then(|h| h.to_str().ok()).unwrap_or("");
    let mut res = if w.cfg.local() || host.eq_ignore_ascii_case(&w.cfg.dominio) {
        sigue.run(r).await
    } else {
        StatusCode::MISDIRECTED_REQUEST.into_response()
    };
    let h = res.headers_mut();
    for (k, v) in [
        ("content-security-policy", "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self' data:; font-src 'self'; connect-src 'self'; form-action 'none'; base-uri 'none'; frame-ancestors 'none'"),
        ("x-content-type-options", "nosniff"),
        ("x-frame-options", "DENY"),
        ("referrer-policy", "no-referrer"),
        ("cross-origin-opener-policy", "same-origin"),
        ("cross-origin-resource-policy", "same-origin"),
        ("permissions-policy", "camera=(), microphone=(), geolocation=()"),
    ] {
        h.insert(HeaderName::from_static(k), HeaderValue::from_static(v));
    }
    if !w.cfg.local() {
        h.insert(header::STRICT_TRANSPORT_SECURITY, HeaderValue::from_static("max-age=31536000"));
    }
    if !h.contains_key(header::CACHE_CONTROL) {
        h.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    }
    res
}

async fn portada(State(w): State<Arc<Web>>) -> Response {
    ([(header::CONTENT_TYPE, "text/html; charset=utf-8")], w.pagina.clone()).into_response()
}

/// (dirección, tipo, contenido). El estilo y las letras son los del sitio y el juego.
type Archivo = (&'static str, &'static str, &'static [u8]);
const ARCHIVOS: [Archivo; 9] = [
    ("estilo.css", "text/css; charset=utf-8", include_bytes!("../../../web/estatico/estilo.css")),
    ("cuenta.css", "text/css; charset=utf-8", include_bytes!("../pagina/cuenta.css")),
    ("cuenta.js", "text/javascript; charset=utf-8", include_bytes!("../pagina/cuenta.js")),
    ("mercado.js", "text/javascript; charset=utf-8", include_bytes!("../pagina/mercado.js")),
    ("img/icono.png", "image/png", include_bytes!("../../../web/estatico/img/icono.png")),
    ("img/madera.webp", "image/jpeg", include_bytes!("../../ao-client/assets/clasica/panel-madera.jpg")),
    ("letras/AlmendraSC-Regular.ttf", "font/ttf", include_bytes!("../../ao-client/assets/clasica/logo/AlmendraSC-Regular.ttf")),
    ("letras/alegreya-sans-latin-400-normal.woff2", "font/woff2", include_bytes!("../../../web/estatico/letras/alegreya-sans-latin-400-normal.woff2")),
    ("letras/alegreya-sans-latin-700-normal.woff2", "font/woff2", include_bytes!("../../../web/estatico/letras/alegreya-sans-latin-700-normal.woff2")),
];

async fn archivo(State(w): State<Arc<Web>>, Path(ruta): Path<String>, r: Request) -> Response {
    let Some((_, tipo, b)) = ARCHIVOS.iter().find(|a| a.0 == ruta) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    // Con la versión en la dirección no cambia nunca.
    let edad = if r.uri().query().is_some_and(|q| q == w.version) { "public, max-age=31536000, immutable" } else { "public, max-age=3600" };
    ([(header::CONTENT_TYPE, *tipo), (header::CACHE_CONTROL, edad)], Body::from(*b)).into_response()
}

async fn icono(State(w): State<Arc<Web>>, Path(grh): Path<String>) -> Response {
    let Some(n) = grh.strip_suffix(".png").and_then(|n| n.parse().ok()) else { return StatusCode::NOT_FOUND.into_response() };
    match tokio::task::spawn_blocking(move || w.figuras.icono(n)).await {
        Ok(Some(b)) => ([(header::CONTENT_TYPE, "image/png"), (header::CACHE_CONTROL, "public, max-age=3600")], b.to_vec()).into_response(),
        _ => StatusCode::NOT_FOUND.into_response(),
    }
}

fn contestar(estado: StatusCode, v: &Value) -> Response {
    (estado, [(header::CONTENT_TYPE, "application/json; charset=utf-8")], v.to_string()).into_response()
}

fn no(estado: StatusCode, m: &str) -> Response {
    contestar(estado, &json!({"ok": false, "error": m}))
}

async fn api(State(w): State<Arc<Web>>, ConnectInfo(de): ConnectInfo<SocketAddr>, Path(accion): Path<String>, h: HeaderMap, cuerpo: Bytes) -> Response {
    // Sólo lo que manda nuestra página: otra no puede poner estos encabezados sin permiso, y no se lo damos.
    let origen = h.get(header::ORIGIN).and_then(|o| o.to_str().ok()).unwrap_or("");
    let nuestro = if w.cfg.local() {
        h.get(header::HOST).and_then(|x| x.to_str().ok()).is_some_and(|x| origen == format!("http://{x}"))
    } else {
        origen.strip_prefix("https://").is_some_and(|o| o.eq_ignore_ascii_case(&w.cfg.dominio))
    };
    let es_json = h.get(header::CONTENT_TYPE).is_some_and(|t| t.as_bytes().starts_with(b"application/json"));
    let Some(ip) = w.ip(&h, de).filter(|_| nuestro && es_json && h.contains_key("x-legion")) else {
        return no(StatusCode::FORBIDDEN, EMPEZAR_DE_NUEVO);
    };
    let ip = sin_vecinos(ip);
    if !ACCIONES.contains(&accion.as_str()) {
        return no(StatusCode::NOT_FOUND, EMPEZAR_DE_NUEVO);
    }
    if !w.limite.deja(ip, if accion == "entrar" || cuerpo.len() > MAX_CUERPO { 4.0 } else { 1.0 }, Instant::now()) {
        return no(StatusCode::TOO_MANY_REQUESTS, "Vas muy rápido. Esperá unos segundos y probá de nuevo.");
    }
    let Ok(datos @ Value::Object(_)) = serde_json::from_slice::<Value>(&cuerpo) else {
        return no(StatusCode::BAD_REQUEST, EMPEZAR_DE_NUEVO);
    };
    let pedido = json!({
        "ip": ip.to_string(),
        "accion": accion,
        "sesion": leer_cookie(&h, &w.cookie("sesion"), 64),
        "equipo": leer_cookie(&h, &w.cookie("equipo"), 32),
        "datos": datos,
    });
    let mut r = match tokio::time::timeout(Duration::from_secs(20), juego::pedir(&w.cfg.juego, &pedido)).await {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => {
            tracing::warn!("El juego no contesta: {e}");
            return no(StatusCode::SERVICE_UNAVAILABLE, "El servidor del juego se está reiniciando. Probá en un minuto.");
        }
        Err(_) => return no(StatusCode::GATEWAY_TIMEOUT, "El servidor tardó demasiado. Probá de nuevo."),
    };
    let mut cookies = HeaderMap::new();
    // Las dos quedan en el navegador, donde la página no las puede leer.
    let mut sacar = |k: &str| r.as_object_mut().and_then(|o| o.remove(k)).and_then(|v| v.as_str().map(String::from));
    match sacar("sesion") {
        Some(s) => w.poner_cookie(&mut cookies, "sesion", &s, None),
        None if r["afuera"] == true || accion == "salir" => w.poner_cookie(&mut cookies, "sesion", "", Some(0)),
        None => {}
    }
    if let Some(e) = r.as_object_mut().and_then(|o| o.remove("equipo")).and_then(|v| v.as_str().map(String::from)) {
        w.poner_cookie(&mut cookies, "equipo", &e, Some(DIAS_EQUIPO * 24 * 3600));
    }
    if r["objetos"].is_array() || r["mios"].is_array() || r["personajes"][0].is_object() {
        let w = w.clone();
        r = match tokio::task::spawn_blocking(move || dibujar(&w, r)).await {
            Ok(r) => r,
            Err(_) => return no(StatusCode::INTERNAL_SERVER_ERROR, EMPEZAR_DE_NUEVO),
        };
    }
    let mut res = contestar(StatusCode::OK, &r);
    res.headers_mut().extend(cookies);
    res
}

/// Cambia el `dibujo` de cada personaje (números de gráficos) por su `imagen`, esté donde esté, y los números de
/// los `objetos` por lo que se sabe de cada uno.
fn dibujar(w: &Web, mut r: Value) -> Value {
    if let Some(v) = r["objetos"].as_array() {
        let de = |n: &Value| Some((n.to_string(), serde_json::to_value(w.figuras.objeto(n.as_i64()?)?).ok()?));
        r["objetos"] = Value::Object(v.iter().filter_map(de).collect());
    }
    con_imagen(w, &mut r);
    r
}

fn con_imagen(w: &Web, v: &mut Value) {
    match v {
        Value::Array(a) => a.iter_mut().for_each(|x| con_imagen(w, x)),
        Value::Object(o) => {
            if let Some(d) = o.remove("dibujo") {
                let i = serde_json::from_value(d).ok().and_then(|v| w.figuras.de(&v));
                o.insert("imagen".into(), i.map_or(Value::Null, Value::String));
            }
            o.values_mut().for_each(|x| con_imagen(w, x));
        }
        _ => {}
    }
}
