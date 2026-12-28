//! La página de la cuenta con un juego de mentira del otro lado del socket.
#![cfg(unix)]

use ao_web::dibujo::{Figuras, Vista};
use ao_web::{app, config::Config, Web};
use serde_json::{json, Value};
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};

fn carpeta(n: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ao-web-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

struct Prueba {
    en: SocketAddr,
    pedidos: Arc<Mutex<Vec<Value>>>,
}

/// Contesta siempre `respuesta` y anota lo que le piden.
async fn prender(n: &str, dominio: &str, respuesta: Value) -> Prueba {
    let sock = carpeta(n).join("juego.sock");
    let l = tokio::net::UnixListener::bind(&sock).unwrap();
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let anota = pedidos.clone();
    tokio::spawn(async move {
        loop {
            let (mut s, _) = l.accept().await.unwrap();
            let (rd, mut wr) = s.split();
            let mut t = String::new();
            BufReader::new(rd).read_line(&mut t).await.unwrap();
            anota.lock().unwrap().push(serde_json::from_str(&t).unwrap());
            wr.write_all(format!("{respuesta}\n").as_bytes()).await.unwrap();
        }
    });
    let mut cfg = Config::leer(&format!("dominio = \"{dominio}\"\nsitio = \"https://ejemplo.com\"")).unwrap();
    cfg.juego = sock;
    cfg.actualizaciones = "/no/existe".into();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let en = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app(Web::new(cfg)).into_make_service_with_connect_info::<SocketAddr>()).await });
    Prueba { en, pedidos }
}

impl Prueba {
    /// (estado, encabezados, cuerpo)
    async fn http(&self, linea: &str, encabezados: &[(&str, &str)], cuerpo: &str) -> (u16, String, String) {
        let mut s = tokio::net::TcpStream::connect(self.en).await.unwrap();
        let mut t = format!("{linea} HTTP/1.1\r\nConnection: close\r\nContent-Length: {}\r\n", cuerpo.len());
        for (k, v) in encabezados {
            t += &format!("{k}: {v}\r\n");
        }
        s.write_all(format!("{t}\r\n{cuerpo}").as_bytes()).await.unwrap();
        let mut r = Vec::new();
        s.read_to_end(&mut r).await.unwrap();
        let r = String::from_utf8_lossy(&r).into_owned();
        let (h, c) = r.split_once("\r\n\r\n").unwrap();
        (h[9..12].parse().unwrap(), h.to_ascii_lowercase(), c.to_string())
    }
}

const D: &str = "cuenta.ejemplo.com";
const BIEN: [(&str, &str); 5] =
    [("Host", D), ("Origin", "https://cuenta.ejemplo.com"), ("Content-Type", "application/json"), ("X-Legion", "1"), ("CF-Connecting-IP", "200.1.2.3")];

#[tokio::test]
async fn pasa_el_pedido_y_se_queda_con_las_cookies() {
    let (s, e) = ("ab".repeat(32), "cd".repeat(16));
    let p = prender("pasa", D, json!({"ok": true, "adentro": true, "sesion": s, "equipo": e})).await;
    let (estado, h, c) = p.http("POST /api/entrar", &BIEN, r#"{"cuenta":"ana","clave":"x"}"#).await;
    assert_eq!((estado, serde_json::from_str::<Value>(&c).unwrap()), (200, json!({"ok": true, "adentro": true})));
    assert!(h.contains(&format!("set-cookie: __host-sesion={s}; path=/; httponly; samesite=strict; secure\r\n")), "{h}");
    assert!(h.contains(&format!("set-cookie: __host-equipo={e}; path=/; httponly; samesite=strict; secure; max-age=5184000")), "{h}");
    assert!(h.contains("cache-control: no-store"));
    // La próxima vez las manda el navegador; una con otra forma no pasa.
    let galletas = format!("otra=1; __Host-sesion={s}; __Host-equipo=../../x");
    let mut con = BIEN.to_vec();
    con[4].1 = "2800:810:4a5:1:aaaa:bbbb:cccc:dddd";
    con.push(("Cookie", &galletas));
    p.http("POST /api/resumen", &con, "{}").await;
    let v = p.pedidos.lock().unwrap().clone();
    assert_eq!(v[0], json!({"ip": "200.1.2.3", "accion": "entrar", "sesion": "", "equipo": "", "datos": {"cuenta": "ana", "clave": "x"}}));
    assert_eq!(v[1], json!({"ip": "2800:810:4a5:1::", "accion": "resumen", "sesion": s, "equipo": "", "datos": {}}));
}

#[tokio::test]
async fn otra_pagina_no_puede_pedir_nada() {
    let p = prender("otra", D, json!({"ok": true})).await;
    // Un encabezado cambiado o que falta alcanza para que no pase.
    for (i, malo) in [(0, "otro.com"), (1, "https://otro.com"), (1, "https://cuenta.ejemplo.com.otro.com"), (1, "null"), (2, "text/plain"), (4, "nada")] {
        let mut h = BIEN.to_vec();
        h[i].1 = malo;
        assert!(matches!(p.http("POST /api/resumen", &h, "{}").await.0, 403 | 421), "{malo}");
    }
    for (i, falta) in BIEN.iter().enumerate().skip(1) {
        let mut h = BIEN.to_vec();
        h.remove(i);
        assert_eq!(p.http("POST /api/resumen", &h, "{}").await.0, 403, "sin {}", falta.0);
    }
    assert_eq!(p.http("POST /api/borrar", &BIEN, "{}").await.0, 404);
    assert_eq!(p.http("GET /api/resumen", &BIEN, "").await.0, 405);
    assert_eq!(p.http("POST /api/resumen", &BIEN, "[1]").await.0, 400);
    assert_eq!(p.http("POST /api/resumen", &BIEN, &format!("{{\"a\":\"{}\"}}", "x".repeat(5000))).await.0, 413);
    assert!(p.pedidos.lock().unwrap().is_empty());
    // El apurado, afuera; los demás siguen.
    let mut frenado = false;
    for _ in 0..15 {
        frenado |= p.http("POST /api/entrar", &BIEN, "{}").await.0 == 429;
    }
    let mut h = BIEN.to_vec();
    h[4].1 = "200.1.2.4";
    assert!(frenado && p.http("POST /api/entrar", &h, "{}").await.0 == 200);
}

#[tokio::test]
async fn la_pagina_y_sus_archivos() {
    let p = prender("archivos", D, json!({"ok": false, "afuera": true})).await;
    let (estado, h, c) = p.http("GET /", &BIEN[..1], "").await;
    assert_eq!(estado, 200);
    assert!(h.contains("content-security-policy: default-src 'none'") && h.contains("strict-transport-security") && h.contains("x-frame-options: deny"), "{h}");
    assert!(c.contains("data-sitio=\"https://ejemplo.com\"") && !c.contains("{{"));
    // Todo lo que nombra la página está, y nada más.
    let mut n = 0;
    for x in c.split(['"', '(']).filter(|x| x.starts_with('/') && x.len() > 1) {
        assert_eq!(p.http(&format!("GET {x}"), &BIEN[..1], "").await.0, 200, "{x}");
        n += 1;
    }
    assert!(n >= 4);
    for x in ["letras/AlmendraSC-Regular.ttf", "letras/alegreya-sans-latin-400-normal.woff2", "img/madera.webp"] {
        assert_eq!(p.http(&format!("GET /{x}"), &BIEN[..1], "").await.0, 200, "{x}");
    }
    for x in ["otro.html", "../Cargo.toml", "%2e%2e/Cargo.toml", "img"] {
        assert_eq!(p.http(&format!("GET /{x}"), &BIEN[..1], "").await.0, 404, "{x}");
    }
    // Si el juego dice que está afuera, se borra la cookie.
    let (_, h, _) = p.http("POST /api/resumen", &BIEN, "{}").await;
    assert!(h.contains("set-cookie: __host-sesion=; path=/; httponly; samesite=strict; secure; max-age=0"), "{h}");
}

#[tokio::test]
async fn sin_el_juego_lo_dice() {
    let mut cfg = Config::leer("").unwrap();
    cfg.juego = "/no/existe.sock".into();
    let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let en = l.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(l, app(Web::new(cfg)).into_make_service_with_connect_info::<SocketAddr>()).await });
    let p = Prueba { en, pedidos: Default::default() };
    let (host, origen) = (en.to_string(), format!("http://{en}"));
    let h = [("Host", host.as_str()), ("Origin", &origen), ("Content-Type", "application/json"), ("X-Legion", "1")];
    let (estado, _, c) = p.http("POST /api/resumen", &h, "{}").await;
    assert!(estado == 503 && c.contains("se está reiniciando"), "{c}");
}

/// Lo único grande que se acepta son las capturas, y sólo en su lugar.
#[tokio::test]
async fn hasta_cuanto_se_puede_mandar() {
    let p = prender("largo", D, json!({"ok": true, "objetos": [1, 2], "personajes": ["Ana"]})).await;
    let con = |n: usize| format!("{{\"imagen\":\"{}\"}}", "A".repeat(n));
    // `prender` no tiene los gráficos: los objetos quedan sin datos, y los nombres como estaban.
    let (estado, _, c) = p.http("POST /api/mercado", &BIEN, "{}").await;
    assert_eq!((estado, serde_json::from_str::<Value>(&c).unwrap()), (200, json!({"ok": true, "objetos": {}, "personajes": ["Ana"]})));
    assert_eq!(p.http("POST /api/mercado_pagar", &BIEN, &con(940_000)).await.0, 200);
    assert_eq!(p.pedidos.lock().unwrap()[1]["accion"], "mercado_pagar");
    for (i, a) in ["mercado_decir", "mercado_reclamar", "mercado_reclamo_decir"].into_iter().enumerate() {
        assert_eq!(p.http(&format!("POST /api/{a}"), &BIEN, &con(10_000)).await.0, 200, "{a}");
        assert_eq!(p.pedidos.lock().unwrap()[i + 2]["accion"], a);
    }
    assert_eq!(p.http("POST /api/mercado_pagar", &BIEN, &con(990_000)).await.0, 413);
    assert_eq!(p.http("POST /api/mercado_publicar", &BIEN, &con(10_000)).await.0, 413);
    assert_eq!(p.http("POST /api/mercado_reclamo_resolver", &BIEN, &con(10_000)).await.0, 413);
    assert_eq!(p.http("GET /icono/506.png", &BIEN[..1], "").await.0, 404);
    assert_eq!(p.pedidos.lock().unwrap().len(), 5);
}

/// D-566: los personajes vienen en distintos lugares de la respuesta, y a la página no le llegan los números con los que
/// se dibujan.
#[tokio::test]
async fn los_personajes_del_mercado() {
    let pj = |n: &str| json!({"nombre": n, "dibujo": {"cuerpo": 1, "cabeza": 1, "cara": ""}});
    let r = json!({"ok": true, "objetos": [2], "venta": [{"id": 1, "personaje": pj("Ana")}], "mios": [pj("Beto")], "ficha": pj("Caro")});
    let p = prender("mercado", D, r).await;
    for accion in ["mercado", "mercado_mios", "mercado_personaje"] {
        let (estado, _, c) = p.http(&format!("POST /api/{accion}"), &BIEN, "{}").await;
        let v: Value = serde_json::from_str(&c).unwrap();
        assert_eq!(estado, 200, "{accion}");
        for x in [&v["venta"][0]["personaje"], &v["mios"][0], &v["ficha"]] {
            assert!(x["nombre"].is_string() && x.get("dibujo").is_none() && x.get("imagen").is_some(), "{accion}: {x}");
        }
    }
    assert_eq!(p.http("POST /api/mercado_publicar_personaje", &BIEN, "{}").await.0, 200);
    assert_eq!(p.http("POST /api/mercado_cualquiera", &BIEN, "{}").await.0, 404);
}

/// Con los gráficos de `Cliente/`, publicados como los publica `ao-publicar`.
#[test]
fn los_personajes_se_dibujan() {
    let cliente = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cliente");
    let d = carpeta("dibujo");
    std::fs::create_dir_all(d.join("objetos")).unwrap();
    let mut archivos = Vec::new();
    for c in ["Graficos", "Init"] {
        for f in std::fs::read_dir(cliente.join(c)).unwrap().flatten().filter(|f| f.path().is_file()) {
            archivos.push((format!("{c}/{}", f.file_name().to_string_lossy()), f.path()));
        }
    }
    // Los datos de los objetos, como se publican: si cambia la forma de un campo, esto lo nota.
    let datos = d.join("datos.json");
    let raiz = cliente.join("..");
    let origen = ao_publicar::datos_cliente::Origen { servidor: raiz.join("Servidor"), editados: Some(raiz.join("datos-editados")) };
    std::fs::write(&datos, serde_json::to_vec(&ao_publicar::datos_cliente::armar(&origen).unwrap()).unwrap()).unwrap();
    archivos.push(("Init/coverao-datos.json".into(), datos));
    archivos.sort();
    let lista: Vec<Value> = archivos
        .iter()
        .enumerate()
        .map(|(i, (ruta, de))| {
            let sha = format!("{i:064x}");
            std::os::unix::fs::symlink(de, d.join("objetos").join(&sha)).unwrap();
            json!({"ruta": ruta, "tamano": 1, "sha256": sha})
        })
        .collect();
    let m = json!({"firma": "", "contenido": {"formato": 1, "version": 1, "version_texto": "", "fecha": "", "archivos": lista}});
    std::fs::write(d.join("manifiesto.json"), m.to_string()).unwrap();
    let f = Figuras::new(d);
    let solo = f.de(&Vista { cuerpo: 1, cabeza: 1, ..Default::default() }).unwrap();
    let vestido = f.de(&Vista { cuerpo: 1, cabeza: 1, casco: 4, arma: 3, escudo: 3, ..Default::default() }).unwrap();
    assert!(solo.starts_with("data:image/png;base64,") && solo != vestido);
    // Una cara propia reemplaza a la cabeza; una rota, no.
    let mut cara = vec![1u8, 200, 10, 10];
    cara.extend([1u8; 4 * 16 * 16]);
    let hexa = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
    let con = |c: String| f.de(&Vista { cuerpo: 1, cabeza: 1, cara: c, ..Default::default() }).unwrap();
    assert_ne!(con(hexa(&cara)), solo);
    assert_eq!(con(hexa(&cara[..90])), solo);
    assert_eq!(con("zz".into()), solo);
    assert!(f.de(&Vista { cuerpo: 30000, ..Default::default() }).is_none());
    // Los objetos del mercado: lo que hacen y su ícono. Otros gráficos no se dan.
    let espada = serde_json::to_value(f.objeto(2).unwrap()).unwrap();
    assert!(espada["tipo_nombre"] == "Arma" && espada["efecto"].as_str().unwrap().contains("Golpe") && !espada["clases_prohibidas"].as_array().unwrap().is_empty(), "{espada}");
    assert!(f.icono(espada["grh"].as_i64().unwrap() as i32).unwrap().starts_with(b"\x89PNG"));
    assert!(f.icono(1).is_none() && f.icono(-5).is_none() && f.icono(i32::MAX).is_none() && f.objeto(999_999).is_none());
}
