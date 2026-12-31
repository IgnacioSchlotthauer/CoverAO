//! Servidor de actualizaciones del cliente (HTTP en el puerto del juego): rangos, rutas
//! prohibidas, topes, convivencia con conexiones del juego y actualización de punta a punta con
//! `ao-publicar` + `ao-update`.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;
use ao_server::http::HttpConfig;
use ao_server::net::{self, ServerHandle, Timers};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

const WAIT: Duration = Duration::from_secs(10);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn tmp(nombre: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("coverao-act-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

async fn servidor(nombre: &str, act: &Path, max_por_ip: usize) -> ServerHandle {
    let save = tmp(&format!("{nombre}-save"));
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[compat]\nlimite_conexiones_ip = false\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let http = HttpConfig {
        dir: act.to_path_buf(),
        max_conexiones: 32,
        max_por_ip,
        inactividad: Duration::from_secs(5),
        duracion_max: Duration::from_secs(60),
    };
    net::start_con_http(world, listener, Timers::default(), Some(http)).unwrap()
}

/// Respuesta HTTP cruda: (estado, cabeceras en minúscula, cuerpo).
struct Resp {
    estado: u16,
    cab: Vec<(String, String)>,
    cuerpo: Vec<u8>,
}

impl Resp {
    fn h(&self, k: &str) -> Option<&str> {
        self.cab
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.as_str())
    }
}

/// Lee una respuesta (`con_cuerpo = false` para HEAD).
async fn leer_resp(s: &mut TcpStream, buf: &mut Vec<u8>, con_cuerpo: bool) -> Resp {
    let fin = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        let mut t = [0u8; 4096];
        let n = timeout(WAIT, s.read(&mut t)).await.unwrap().unwrap();
        assert!(
            n > 0,
            "cerró sin responder; recibido: {:?}",
            String::from_utf8_lossy(buf)
        );
        buf.extend_from_slice(&t[..n]);
    };
    let texto = String::from_utf8(buf[..fin].to_vec()).unwrap();
    buf.drain(..fin + 4);
    let mut l = texto.split("\r\n");
    let estado = l
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let cab: Vec<(String, String)> = l
        .map(|x| {
            let (k, v) = x.split_once(':').unwrap();
            (k.trim().to_ascii_lowercase(), v.trim().to_string())
        })
        .collect();
    let largo: usize = cab
        .iter()
        .find(|(k, _)| k == "content-length")
        .map(|(_, v)| v.parse().unwrap())
        .unwrap_or(0);
    let mut r = Resp {
        estado,
        cab,
        cuerpo: Vec::new(),
    };
    if con_cuerpo {
        while buf.len() < largo {
            // En el heap: un arreglo de 64 KB en cada `.await` de `leer_resp` hace que, en
            // debug, el futuro del test pase los 2 MB de pila del hilo del test.
            let mut t = vec![0u8; 65536];
            let n = timeout(WAIT, s.read(&mut t)).await.unwrap().unwrap();
            assert!(n > 0, "cuerpo incompleto");
            buf.extend_from_slice(&t[..n]);
        }
        r.cuerpo = buf.drain(..largo).collect();
    }
    r
}

async fn pedir(addr: SocketAddr, pedido: &str) -> Resp {
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(pedido.as_bytes()).await.unwrap();
    let mut buf = Vec::new();
    leer_resp(&mut s, &mut buf, !pedido.starts_with("HEAD")).await
}

fn get(ruta: &str) -> String {
    format!("GET {ruta} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n")
}

/// Cuenta inexistente → "La cuenta no existe." y cierre: prueba que la conexión llegó al juego.
async fn conexion_de_juego_responde(addr: SocketAddr, demora: Duration) {
    let mut s = TcpStream::connect(addr).await.unwrap();
    tokio::time::sleep(demora).await;
    let mut q = ByteQueue::with_capacity(usize::MAX);
    ClientPacket::ConnectAccount {
        user_name: "NoExisteJamas".into(),
        user_password: "x".into(),
    }
    .encode(&mut q)
    .unwrap();
    s.write_all(q.as_slice()).await.unwrap();
    let mut todo = Vec::new();
    loop {
        let mut t = [0u8; 4096];
        match timeout(WAIT, s.read(&mut t))
            .await
            .expect("el juego no respondió")
        {
            Ok(0) | Err(_) => break,
            Ok(n) => todo.extend_from_slice(&t[..n]),
        }
    }
    let mut r = Reader::new(&todo);
    let mut vistos = Vec::new();
    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
        vistos.push(p);
    }
    assert!(
        vistos.iter().any(
            |p| matches!(p, ServerPacket::ErrorMsg { message } if message == "La cuenta no existe.")
        ),
        "vistos: {vistos:?}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn http_y_juego_en_el_mismo_puerto() {
    let base = tmp("http");
    let act = base.join("act");
    std::fs::create_dir_all(act.join("objetos/sub")).unwrap();
    std::fs::create_dir_all(act.join(".oculta")).unwrap();
    let datos: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
    std::fs::write(act.join("objetos/abc"), &datos).unwrap();
    std::fs::write(act.join("manifiesto.json"), b"{}").unwrap();
    std::fs::write(act.join(".oculta/x"), b"no").unwrap();
    std::fs::write(base.join("secreto.txt"), b"secreto").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(base.join("secreto.txt"), act.join("objetos/enlace")).unwrap();

    let h = servidor("http", &act, 4).await;
    let addr = h.local_addr;

    // Archivo completo.
    let r = pedir(addr, &get("/objetos/abc")).await;
    assert_eq!(r.estado, 200);
    assert_eq!(r.cuerpo, datos);
    assert_eq!(r.h("accept-ranges"), Some("bytes"));
    let r = pedir(addr, &get("/manifiesto.json")).await;
    assert_eq!((r.estado, r.cuerpo.as_slice()), (200, &b"{}"[..]));
    assert_eq!(r.h("content-type"), Some("application/json"));

    // Rangos.
    let rango = |r: &str| {
        format!("GET /objetos/abc HTTP/1.1\r\nHost: x\r\nRange: {r}\r\nConnection: close\r\n\r\n")
    };
    let r = pedir(addr, &rango("bytes=1000-")).await;
    assert_eq!(r.estado, 206);
    assert_eq!(r.cuerpo, &datos[1000..]);
    assert_eq!(r.h("content-range"), Some("bytes 1000-99999/100000"));
    let r = pedir(addr, &rango("bytes=10-19")).await;
    assert_eq!((r.estado, r.cuerpo.as_slice()), (206, &datos[10..20]));
    let r = pedir(addr, &rango("bytes=-5")).await;
    assert_eq!((r.estado, r.cuerpo.as_slice()), (206, &datos[99_995..]));
    let r = pedir(addr, &rango("bytes=100000-")).await;
    assert_eq!(r.estado, 416);
    assert_eq!(r.h("content-range"), Some("bytes */100000"));

    // HEAD: cabeceras sin cuerpo.
    let r = pedir(
        addr,
        "HEAD /objetos/abc HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n",
    )
    .await;
    assert_eq!(r.estado, 200);
    assert_eq!(r.h("content-length"), Some("100000"));

    // Rutas prohibidas o inexistentes: nunca sale de la carpeta ni lista nada.
    for ruta in [
        "/",
        "/objetos",
        "/objetos/",
        "/objetos/sub",
        "/../secreto.txt",
        "/objetos/../../secreto.txt",
        "/objetos/../manifiesto.json",
        "/%2e%2e/secreto.txt",
        "/objetos//abc",
        "//etc/passwd",
        "/.oculta/x",
        "/objetos/enlace",
        "/no-existe",
        "objetos/abc",
        "/C:/Windows/win.ini",
        "/objetos\\abc",
    ] {
        let r = pedir(addr, &get(ruta)).await;
        assert!(r.estado == 404 || r.estado == 400, "{ruta}: {}", r.estado);
        assert!(!String::from_utf8_lossy(&r.cuerpo).contains("secreto"));
    }
    // Sólo GET y HEAD (`GETX` empieza con G, así que llega al HTTP y se rechaza).
    let r = pedir(addr, "GETX /objetos/abc HTTP/1.1\r\nHost: x\r\n\r\n").await;
    assert_eq!(r.estado, 405);
    let r = pedir(addr, "GET /objetos/abc HTTP/2.0\r\n\r\n").await;
    assert_eq!(r.estado, 505);
    let r = pedir(addr, &format!("GET /{} HTTP/1.1\r\n\r\n", "a".repeat(9000))).await;
    assert_eq!(r.estado, 431);

    // Conexión persistente: varios pedidos (incluso pegados) en la misma conexión.
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(b"GET /manifiesto.json HTTP/1.1\r\nHost: x\r\n\r\nGET /objetos/abc HTTP/1.1\r\nHost: x\r\nRange: bytes=99990-\r\n\r\n")
        .await
        .unwrap();
    let mut buf = Vec::new();
    let r1 = leer_resp(&mut s, &mut buf, true).await;
    let r2 = leer_resp(&mut s, &mut buf, true).await;
    assert_eq!((r1.estado, r1.cuerpo.as_slice()), (200, &b"{}"[..]));
    assert_eq!((r2.estado, r2.cuerpo.as_slice()), (206, &datos[99_990..]));
    s.write_all(b"GET /no HTTP/1.1\r\n\r\n").await.unwrap();
    assert_eq!(leer_resp(&mut s, &mut buf, true).await.estado, 404);

    // Tope por IP: con 4 abiertas (la de arriba + 3), la quinta recibe 503.
    let mut abiertas = Vec::new();
    for _ in 0..3 {
        let mut c = TcpStream::connect(addr).await.unwrap();
        c.write_all(b"GET /manifiesto.json HTTP/1.1\r\n\r\n")
            .await
            .unwrap();
        let mut b = Vec::new();
        assert_eq!(leer_resp(&mut c, &mut b, true).await.estado, 200);
        abiertas.push(c);
    }
    let r = pedir(addr, &get("/manifiesto.json")).await;
    assert_eq!(r.estado, 503);
    // Mientras tanto el juego atiende normalmente en el mismo puerto.
    conexion_de_juego_responde(addr, Duration::ZERO).await;
    drop(abiertas);
    drop(s);
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert_eq!(pedir(addr, &get("/manifiesto.json")).await.estado, 200);

    // Una conexión de juego que tarda en hablar (más que la espera del primer byte) también
    // llega al juego.
    conexion_de_juego_responde(addr, Duration::from_millis(3500)).await;

    // Algo que no es HTTP ni login (POST: 'P' = 80) va al juego, que lo cierra como siempre.
    let mut s = TcpStream::connect(addr).await.unwrap();
    s.write_all(b"POST / HTTP/1.1\r\n\r\n").await.unwrap();
    let mut t = [0u8; 64];
    assert_eq!(timeout(WAIT, s.read(&mut t)).await.unwrap().unwrap_or(0), 0);

    h.shutdown().await;
    let _ = std::fs::remove_dir_all(&base);
}

/// Publica con `ao-publicar`, sirve con el servidor y actualiza una carpeta de cliente con
/// `ao-update`, incluido el reemplazo del ejecutable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn actualizacion_de_punta_a_punta() {
    use ao_update::{manifiesto, Opciones, Resultado};
    let base = tmp("e2e");
    let origen = base.join("publicar");
    let act = base.join("act");
    let cliente = base.join("cliente");
    std::fs::create_dir_all(origen.join("Graficos")).unwrap();
    std::fs::create_dir_all(origen.join("Init")).unwrap();
    std::fs::create_dir_all(&cliente).unwrap();
    let grande: Vec<u8> = (0..3_000_000u32).map(|i| (i * 7 % 256) as u8).collect();
    std::fs::write(origen.join("CoverAO.exe"), b"MZ exe v1").unwrap();
    std::fs::write(origen.join("Graficos/1.bmp"), &grande).unwrap();
    std::fs::write(origen.join("Init/graficos.ind"), b"indice v1").unwrap();

    let (privada, publica) = ao_publicar::generar_claves().unwrap();
    let sk = manifiesto::clave_privada_desde_base64(&privada).unwrap();
    let pk = manifiesto::clave_publica_desde_base64(&publica).unwrap();
    let mut publ = ao_publicar::Publicacion {
        origen: origen.clone(),
        salida: act.clone(),
        ejecutable: Some("CoverAO.exe".into()),
        version: 1,
        version_texto: "uno".into(),
        excluir: vec![],
        podar: true,
    };
    ao_publicar::publicar(&publ, &sk).unwrap();

    let h = servidor("e2e", &act, 4).await;
    let addr = h.local_addr;
    let mut opc = Opciones::para_carpeta(addr.to_string(), &cliente, pk);
    opc.exe_actual = Some(cliente.join("Juego.exe")); // el jugador lo renombró
    opc.espera_reintento = Duration::from_millis(50);
    std::fs::write(cliente.join("Juego.exe"), b"MZ exe viejo").unwrap();
    std::fs::write(cliente.join("Graficos-propio.txt"), b"del jugador").unwrap();

    let correr = |opc: Opciones| async move {
        tokio::task::spawn_blocking(move || {
            let mut ultimo = ao_update::Progreso::default();
            let r = ao_update::actualizar(&opc, &mut |p| ultimo = p.clone());
            (r, ultimo)
        })
        .await
        .unwrap()
    };

    // Instalación vacía → versión 1 completa, con el exe reemplazado.
    let (r, ultimo) = correr(opc.clone()).await;
    assert_eq!(
        r,
        Resultado::Actualizado {
            version: 1,
            version_texto: "uno".into(),
            reiniciar: true
        }
    );
    assert_eq!(ultimo.fase, ao_update::Fase::Listo);
    assert_eq!(
        std::fs::read(cliente.join("Graficos/1.bmp")).unwrap(),
        grande
    );
    assert_eq!(
        std::fs::read(cliente.join("Juego.exe")).unwrap(),
        b"MZ exe v1"
    );
    assert_eq!(
        std::fs::read(cliente.join("Juego.exe.old")).unwrap(),
        b"MZ exe viejo"
    );
    assert!(!cliente.join("CoverAO.exe").exists());
    assert_eq!(
        std::fs::read(cliente.join("Graficos-propio.txt")).unwrap(),
        b"del jugador"
    );

    // "Reinicio": al día, y el .old desaparece.
    let (r, _) = correr(opc.clone()).await;
    assert_eq!(r, Resultado::AlDia { version: 1 });
    assert!(!cliente.join("Juego.exe.old").exists());

    // Versión 2: cambia un índice; el gráfico grande no se vuelve a bajar.
    std::fs::write(origen.join("Init/graficos.ind"), b"indice v2").unwrap();
    std::fs::write(origen.join("Init/nuevo.dat"), b"nuevo").unwrap();
    publ.version = 2;
    publ.version_texto = "dos".into();
    ao_publicar::publicar(&publ, &sk).unwrap();
    // Si el gráfico se pidiera, fallaría: se borra del servidor.
    let sha_grande = ao_update::sha256_bytes(&grande);
    std::fs::remove_file(act.join("objetos").join(&sha_grande)).unwrap();
    let (r, _) = correr(opc.clone()).await;
    assert_eq!(
        r,
        Resultado::Actualizado {
            version: 2,
            version_texto: "dos".into(),
            reiniciar: false
        }
    );
    assert_eq!(
        std::fs::read(cliente.join("Init/graficos.ind")).unwrap(),
        b"indice v2"
    );
    assert_eq!(
        std::fs::read(cliente.join("Init/nuevo.dat")).unwrap(),
        b"nuevo"
    );
    ao_publicar::publicar(&publ, &sk).unwrap(); // restaura el objeto borrado

    // Versión 3 publicada con OTRA clave: se rechaza y no se toca nada.
    let (otra, _) = ao_publicar::generar_claves().unwrap();
    let sk_otra = manifiesto::clave_privada_desde_base64(&otra).unwrap();
    std::fs::write(origen.join("Init/graficos.ind"), b"indice MALICIOSO").unwrap();
    publ.version = 3;
    ao_publicar::publicar(&publ, &sk_otra).unwrap();
    let (r, _) = correr(opc.clone()).await;
    assert!(
        matches!(r, Resultado::Fallo(ref m) if m.contains("firma")),
        "{r:?}"
    );
    assert_eq!(
        std::fs::read(cliente.join("Init/graficos.ind")).unwrap(),
        b"indice v2"
    );

    // Versión 3 bien firmada pero con un objeto adulterado en el servidor: se rechaza
    // después de reintentar y no se toca nada.
    let c = ao_publicar::publicar(&publ, &sk).unwrap();
    let a = c
        .archivos
        .iter()
        .find(|a| a.ruta == "Init/graficos.ind")
        .unwrap();
    std::fs::write(act.join("objetos").join(&a.sha256), b"indice MALICIOSO!").unwrap();
    let mut opc_rapido = opc.clone();
    opc_rapido.reintentos = 1;
    let (r, _) = correr(opc_rapido).await;
    assert!(
        matches!(r, Resultado::Fallo(ref m) if m.contains("graficos.ind")),
        "{r:?}"
    );
    assert_eq!(
        std::fs::read(cliente.join("Init/graficos.ind")).unwrap(),
        b"indice v2"
    );
    assert_eq!(ao_update::version_local(&cliente).unwrap().version, 2);

    // Servidor caído: se juega igual.
    h.shutdown().await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    let mut caido = opc.clone();
    caido.timeout = Duration::from_secs(2);
    let (r, _) = correr(caido).await;
    assert!(matches!(r, Resultado::SinServidor(_)), "{r:?}");
    let _ = std::fs::remove_dir_all(&base);
}
