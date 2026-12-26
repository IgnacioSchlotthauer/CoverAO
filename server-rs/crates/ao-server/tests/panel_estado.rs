//! D-449: panel de estado (`/estado`, `/estado.json`) en el puerto del juego: token, JSON e
//! instantánea del mundo.

use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use ao_server::config::Config;
use ao_server::estado::{self, Avisos, Panel};
use ao_server::net::{self, Timers};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const TOKEN: &str = "token-de-prueba-1234";

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn config(nombre: &str, token: &str) -> Config {
    let save = std::env::temp_dir().join(format!("coverao-panel-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    std::fs::create_dir_all(&save).unwrap();
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[actualizaciones]\nhabilitado = false\n[admin]\ntoken = {token:?}\n",
        data_dir(),
        save
    );
    Config::from_toml(&toml).unwrap()
}

/// GET crudo con `Connection: close`: (estado, cabeceras, cuerpo).
async fn pedir(addr: SocketAddr, ruta: &str, extra: &str) -> (u16, String, Vec<u8>) {
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(format!("GET {ruta} HTTP/1.1\r\nHost: x\r\n{extra}Connection: close\r\n\r\n").as_bytes())
        .await
        .unwrap();
    let mut v = Vec::new();
    timeout(Duration::from_secs(10), s.read_to_end(&mut v))
        .await
        .unwrap()
        .unwrap();
    let fin = v.windows(4).position(|w| w == b"\r\n\r\n").expect("cabecera");
    let cab = String::from_utf8_lossy(&v[..fin]).into_owned();
    let estado = cab.split(' ').nth(1).unwrap().parse().unwrap();
    (estado, cab, v[fin + 4..].to_vec())
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn panel_con_token() {
    let cfg = config("http", TOKEN);
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let avisos = Avisos::new();
    let panel = Panel::new(cfg.panel().expect("panel prendido"), avisos.clone());
    // Sin carpeta de actualizaciones igual hay HTTP, sólo para el panel.
    assert!(cfg.http().is_none());
    let timers = Timers {
        game: Duration::from_millis(40),
        segundo: Duration::from_millis(100),
    };
    let h = net::start_completo(world, listener, timers, cfg.http_servidor(), Some(panel)).unwrap();
    let addr = h.local_addr;
    tokio::time::sleep(Duration::from_millis(350)).await;

    // Sin token, con uno equivocado o con un prefijo del bueno: 401 y nada del estado.
    for ruta in [
        "/estado.json".to_string(),
        "/estado.json?token=otro-token-cualquiera".into(),
        format!("/estado.json?token={}", &TOKEN[..TOKEN.len() - 1]),
        format!("/estado?token={TOKEN}x"),
    ] {
        let (st, cab, cuerpo) = pedir(addr, &ruta, "").await;
        assert_eq!(st, 401, "{ruta}");
        assert!(cab.contains("no-store"));
        assert!(!String::from_utf8_lossy(&cuerpo).contains("jugadores"));
    }

    // Con el token: JSON con todo lo del panel.
    let (st, cab, cuerpo) = pedir(addr, &format!("/estado.json?token={TOKEN}"), "").await;
    assert_eq!(st, 200);
    assert!(cab.contains("application/json"));
    let j: serde_json::Value = serde_json::from_slice(&cuerpo).unwrap();
    for k in [
        "version",
        "uptime_seg",
        "inicio_unix",
        "ultimo_despliegue",
        "proceso",
        "jugadores",
        "por_mapa",
        "npcs_vivos",
        "loop_juego",
        "red",
        "avisos",
    ] {
        assert!(j.get(k).is_some(), "falta {k} en {j}");
    }
    assert!(j["jugadores"].as_array().unwrap().is_empty());
    // El loop ya publicó al menos una instantánea (segundo = 100 ms): ~25 ticks de juego/s.
    assert!(j["generado_unix"].as_i64().unwrap() > 0, "{j}");
    assert!(j["loop_juego"]["ticks_juego_seg"].as_f64().unwrap() > 5.0, "{j}");
    if cfg!(target_os = "linux") {
        assert!(j["proceso"]["rss_mb"].as_f64().unwrap() > 1.0);
        assert!(j["proceso"]["cpu_pct"].is_number());
    }

    // Con `Authorization: Bearer` también; la página HTML sale con el mismo token.
    let (st, _, _) = pedir(addr, "/estado.json", &format!("Authorization: Bearer {TOKEN}\r\n")).await;
    assert_eq!(st, 200);
    let (st, cab, cuerpo) = pedir(addr, &format!("/estado?token={TOKEN}"), "").await;
    assert_eq!(st, 200);
    assert!(cab.contains("text/html") && cab.contains("Content-Security-Policy"));
    assert!(String::from_utf8_lossy(&cuerpo).contains("/estado.json?token="));
    // El reporte de balance es del battle: acá no está.
    let (st, _, _) = pedir(addr, &format!("/balance.json?token={TOKEN}"), "").await;
    assert_eq!((st, j["battle"].as_bool()), (404, Some(false)));
    // Un archivo cualquiera sigue siendo 404 (no hay carpeta de actualizaciones).
    let (st, _, _) = pedir(addr, &format!("/manifiesto.json?token={TOKEN}"), "").await;
    assert_eq!(st, 404);

    // Los avisos del log llegan al JSON.
    avisos.agregar(estado::Aviso {
        hora: "2026-12-18 10:00:00".into(),
        nivel: "WARN",
        origen: "prueba".into(),
        mensaje: "algo raro".into(),
    });
    let (_, _, cuerpo) = pedir(addr, &format!("/estado.json?token={TOKEN}"), "").await;
    let j: serde_json::Value = serde_json::from_slice(&cuerpo).unwrap();
    assert_eq!(j["avisos"][0]["mensaje"], "algo raro");
    h.shutdown().await;
}

/// En el battle, `/balance.json` arma el reporte con los registros, sólo con el token (D-518).
#[tokio::test]
async fn balance_del_battle() {
    let mut cfg = config("balance", TOKEN);
    cfg.battle.activo = true;
    std::fs::create_dir_all(cfg.battle_logs()).unwrap();
    std::fs::write(
        cfg.battle_logs().join("Battle-Muertes.csv"),
        "01/01/2020 10:00:00;Ana;Mago;Elfo;1.00;Beto;Bardo;Humano;1.20;118;coliseo;10;muerte 10\n",
    )
    .unwrap();
    let panel = Panel::new(cfg.panel().unwrap(), Avisos::new());
    assert!(panel.estado().battle);
    for (dias, muertes) in [(0, 1), (7, 0)] {
        let j: serde_json::Value = serde_json::from_slice(&panel.balance(dias, false).await.unwrap()).unwrap();
        assert_eq!((j["muertes"].as_i64(), j["clases"].as_array().map(Vec::len)), (Some(muertes), Some(12)));
    }
    cfg.battle.activo = false;
    assert!(Panel::new(cfg.panel().unwrap(), Avisos::new()).balance(0, false).await.is_none());
}

/// Sin token el servidor no atiende `/estado` (y sin carpeta de actualizaciones, ni HTTP).
#[test]
fn panel_apagado_sin_token() {
    let cfg = config("sin", "");
    assert!(cfg.panel().is_none() && cfg.http_servidor().is_none());
}

/// La instantánea que arma el loop: jugadores conectados (nombre, mapa, nivel, clase) y la
/// cuenta por mapa, en JSON.
#[test]
fn instantanea_json() {
    let cfg = config("snap", TOKEN);
    let mut w = ao_server::build_world(&cfg).unwrap();
    for (ui, nombre, mapa, nivel, clase) in [(1usize, "Zeta", 1i16, 30u8, 2i32), (2, "Alfa", 1, 12, 3), (3, "Beta", 34, 45, 9)] {
        let u = &mut w.users[ui];
        u.flags.user_logged = true;
        u.name = nombre.into();
        u.pos.map = mapa;
        u.pos.x = 50;
        u.pos.y = 51;
        u.stats.elv = nivel;
        u.clase = clase;
    }
    w.last_user = 4; // el 4 no está logueado: no cuenta
    let mut m = estado::Medidor::new();
    m.vuelta(Duration::from_millis(3), true);
    let (l, r) = m.cerrar(3);
    let s = estado::instantanea(&w, l, r);
    let nombres: Vec<&str> = s.jugadores.iter().map(|j| j.nombre.as_str()).collect();
    assert_eq!(nombres, ["Alfa", "Beta", "Zeta"]);
    assert_eq!(s.jugadores[0].clase, "Guerrero");
    assert_eq!(s.jugadores[2].clase, "Mago");
    assert_eq!((s.jugadores[1].mapa, s.jugadores[1].nivel), (34, 45));
    assert_eq!(s.por_mapa.get(&1), Some(&2));
    assert_eq!(s.por_mapa.get(&34), Some(&1));
    let j = serde_json::to_value(&s).unwrap();
    assert_eq!(j["jugadores"][0]["nombre"], "Alfa");
    assert_eq!(j["por_mapa"]["1"], 2);
    assert_eq!(j["red"]["conexiones"], 3);

    // Y el panel lo devuelve tal cual dentro del JSON completo.
    let p = Panel::new(cfg.panel().unwrap(), Avisos::new());
    p.publicar(s.clone());
    let j: serde_json::Value = serde_json::from_slice(&p.json()).unwrap();
    assert_eq!(j["jugadores"].as_array().unwrap().len(), 3);
    assert_eq!(j["version"], estado::version_compilada());
    let _: Arc<Panel> = p;
}
