//! Test de carga (Fase 6.5): N clientes falsos se conectan a un servidor ya levantado,
//! crean cuenta y personaje y, durante D segundos, caminan, atacan, hablan y usan el chat
//! global, los grupos y el correo.
//!
//! Uso: `loadtest <host:puerto> [clientes=200] [segundos=300] [prefijo=lt] [preparar]`
//!
//! Todos los personajes nuevos aparecen en el mismo lugar (Nix) y el anti-"telefrag" del
//! original (TCP.bas:980) expulsa al que esté parado ahí si el 3x3 alrededor está lleno. Por eso
//! la prueba va en dos pasadas con el mismo prefijo:
//! 1. `... preparar`: crea cada cuenta y personaje de a uno, lo aleja del punto de entrada y
//!    sale (`/SALIR`), así queda guardado en una posición distinta.
//! 2. Sin `preparar`: los N entran en sus posiciones guardadas y juegan durante D segundos.
//!
//! Con `LOADTEST_NIVEL=1` en la pasada `preparar` (y `beta_packet_enabled = true` en el servidor de
//! prueba) los personajes quedan en nivel 50, para que también usen el chat global.
//!
//! El servidor debe tener `[compat] limite_conexiones_ip = false` (SecurityIp acepta una
//! conexión por IP por segundo y todos los clientes salen de la misma IP).
//! Imprime un resumen: clientes logueados, paquetes enviados/recibidos y desconexiones.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ao_protocol::{ByteQueue, ClientPacket, DecodedServer, PaqueteExtraCliente, ServerPacket};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::timeout;

#[derive(Default)]
struct Stats {
    logueados: AtomicU64,
    fallidos: AtomicU64,
    enviados: AtomicU64,
    recibidos: AtomicU64,
    bytes_rx: AtomicU64,
    cortados: AtomicU64,
    sin_alejarse: AtomicU64,
}

fn enc(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).expect("encode");
    q.as_slice().to_vec()
}

/// Lee hasta ver un paquete que cumpla `pred` (o error/timeout).
async fn esperar(
    s: &mut TcpStream,
    pend: &mut Vec<u8>,
    pred: impl Fn(&ServerPacket) -> bool,
) -> Result<ServerPacket, String> {
    let fin = Instant::now() + Duration::from_secs(20);
    loop {
        loop {
            if pend.is_empty() {
                break;
            }
            // El servidor también manda paquetes extra al cliente nuevo (posiciones del grupo,
            // correo...): se saltean.
            match ao_protocol::decode_server(pend) {
                DecodedServer::Packet(p, n) => {
                    pend.drain(..n);
                    if let ServerPacket::ErrorMsg { message } = &p {
                        return Err(message.clone());
                    }
                    if pred(&p) {
                        return Ok(p);
                    }
                }
                DecodedServer::Extra(_, n) => {
                    pend.drain(..n);
                }
                DecodedServer::Unknown(id) => return Err(format!("ID desconocido {id}")),
                _ => break,
            }
        }
        let mut buf = [0u8; 8192];
        let left = fin.saturating_duration_since(Instant::now());
        match timeout(left, s.read(&mut buf)).await {
            Err(_) => return Err("timeout".into()),
            Ok(Ok(0)) | Ok(Err(_)) => return Err("conexión cerrada".into()),
            Ok(Ok(n)) => pend.extend_from_slice(&buf[..n]),
        }
    }
}

fn letras(mut n: u64) -> String {
    let mut s = String::new();
    loop {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
        if n == 0 {
            return s;
        }
    }
}

/// Conecta a la cuenta y entra con un personaje nuevo (`nuevo`) o existente.
async fn entrar(
    addr: SocketAddr,
    cuenta: &str,
    pj: &str,
    id: u64,
    nuevo: bool,
) -> Result<(TcpStream, Vec<u8>), String> {
    let mut s = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let _ = s.set_nodelay(true);
    let mut pend = Vec::new();
    // Saluda como el cliente nuevo: así el servidor acepta los comandos nuevos (/GLOBAL...).
    s.write_all(&ao_protocol::hola_cliente_nuevo()).await.map_err(|e| e.to_string())?;
    s.write_all(&enc(&ClientPacket::ConnectAccount {
        user_name: cuenta.into(),
        user_password: "clave".into(),
    }))
    .await
    .map_err(|e| e.to_string())?;
    esperar(&mut s, &mut pend, |p| {
        matches!(p, ServerPacket::ShowAccount)
    })
    .await?;
    let pkt = if nuevo {
        let mut skills = [0u8; 27];
        skills[0] = 5;
        skills[1] = 5;
        ClientPacket::LoginNewChar {
            user_name: pj.into(),
            account: cuenta.into(),
            race: 1 + (id % 5) as u8,
            gender: 1 + (id % 2) as u8,
            class: 1 + (id % 12) as u8,
            skills,
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
            carisma: 6,
            constitucion: 10,
            inteligencia: 18,
            cabeza: 1,
        }
    } else {
        ClientPacket::LoginExistingChar {
            user_name: pj.into(),
            cuenta: cuenta.into(),
        }
    };
    s.write_all(&enc(&pkt)).await.map_err(|e| e.to_string())?;
    esperar(&mut s, &mut pend, |p| matches!(p, ServerPacket::Logged)).await?;
    Ok((s, pend))
}

/// Sale del punto de entrada. El anti-"telefrag" del original (`ConnectUser`, TCP.bas:980)
/// sólo busca lugar libre en el 3x3 alrededor; si está lleno, el que entra expulsa al que está
/// parado ahí. Por eso cada cliente camina (confirmando con `PosUpdate`) hasta quedar a 3 o más
/// casillas de donde apareció, antes de que entre el siguiente.
async fn alejarse(
    s: &mut TcpStream,
    pend: &mut Vec<u8>,
    id: u64,
    objetivo: i32,
) -> Result<(i32, i32), String> {
    let pos = |p: &ServerPacket| match p {
        ServerPacket::PosUpdate { x, y } => Some((*x as i32, *y as i32)),
        _ => None,
    };
    let pedir_pos = enc(&ClientPacket::RequestPositionUpdate);
    s.write_all(&pedir_pos).await.map_err(|e| e.to_string())?;
    let p0 = esperar(s, pend, |p| pos(p).is_some()).await?;
    let (x0, y0) = pos(&p0).unwrap_or_default();
    let mut dir = 1 + (id % 4) as u8; // 1=N 2=E 3=S 4=O
    let (mut x, mut y) = (x0, y0);
    for intento in 0..(objetivo as u64 * 10) {
        if (x - x0).abs().max((y - y0).abs()) >= objetivo {
            return Ok((x, y));
        }
        s.write_all(&enc(&ClientPacket::Walk { heading: dir }))
            .await
            .map_err(|e| e.to_string())?;
        s.write_all(&pedir_pos).await.map_err(|e| e.to_string())?;
        // Un paso bloqueado también responde `PosUpdate`: se toma el último que llegue.
        let p = esperar(s, pend, |p| pos(p).is_some()).await?;
        let (mut nx, mut ny) = pos(&p).unwrap_or_default();
        while let Ok(Ok(p)) = timeout(
            Duration::from_millis(60),
            esperar(s, pend, |p| pos(p).is_some()),
        )
        .await
        {
            (nx, ny) = pos(&p).unwrap_or_default();
        }
        if std::env::var_os("LOADTEST_DEBUG").is_some() {
            eprintln!("cliente {id}: dir {dir} ({x},{y}) -> ({nx},{ny})");
        }
        if (nx, ny) == (x, y) {
            // Bloqueado: probar otra dirección.
            dir = 1 + ((dir as u64 + 1 + intento + id) % 4) as u8;
        }
        (x, y) = (nx, ny);
    }
    Err(format!("sigue en ({x},{y}), entró en ({x0},{y0})"))
}

/// Crea la cuenta (si no existe) y entra con el personaje (creándolo si no existe).
/// Devuelve la conexión ya logueada; un personaje recién creado se aleja del punto de entrada.
async fn conectar_pj(
    addr: SocketAddr,
    id: u64,
    prefijo: &str,
    st: &Stats,
) -> Option<(TcpStream, Vec<u8>)> {
    let cuenta = format!("{prefijo}cta{}", letras(id));
    let pj = format!("{prefijo}{}", letras(id + 1000));
    // Primero intenta entrar con un personaje existente (pasada `preparar` anterior).
    if let Ok(x) = entrar(addr, &cuenta, &pj, id, false).await {
        st.logueados.fetch_add(1, Ordering::Relaxed);
        return Some(x);
    }
    if let Ok(mut s) = TcpStream::connect(addr).await {
        let _ = s
            .write_all(&enc(&ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            }))
            .await;
        let mut sink = Vec::new();
        let _ = timeout(Duration::from_secs(10), s.read_to_end(&mut sink)).await;
    }
    match entrar(addr, &cuenta, &pj, id, true).await {
        Ok((mut s, mut pend)) => {
            st.logueados.fetch_add(1, Ordering::Relaxed);
            let objetivo = 4 + (id * 7 % 16) as i32;
            if let Err(e) = alejarse(&mut s, &mut pend, id, objetivo).await {
                eprintln!("cliente {id}: no pudo alejarse del punto de entrada: {e}");
                st.sin_alejarse.fetch_add(1, Ordering::Relaxed);
            }
            Some((s, pend))
        }
        Err(e) => {
            eprintln!("cliente {id}: {e}");
            st.fallidos.fetch_add(1, Ordering::Relaxed);
            None
        }
    }
}

/// Pasada `preparar`: deja el personaje guardado lejos del punto de entrada.
/// `ocupadas` guarda dónde quedó cada personaje: si en el 3x3 alrededor ya hay 3 o más, sigue
/// caminando (al volver a entrar, el anti-"telefrag" sólo busca lugar en ese 3x3).
async fn preparar(
    addr: SocketAddr,
    id: u64,
    prefijo: String,
    st: Arc<Stats>,
    ocupadas: Arc<std::sync::Mutex<Vec<(i32, i32)>>>,
) {
    let Some((mut s, mut pend)) = conectar_pj(addr, id, &prefijo, &st).await else {
        return;
    };
    // Con `LOADTEST_NIVEL=1` (y `[compat] beta_packet_enabled = true` en el servidor de prueba)
    // los personajes pasan a nivel 50: así usan el chat global (nivel 5 o más), dejan de ser
    // newbies para los guardias defensores y pelean de verdad fuera de la ciudad.
    if std::env::var_os("LOADTEST_NIVEL").is_some() {
        let _ = s.write_all(&enc(&ClientPacket::Beta { arg: 1 })).await;
    }
    for k in 0..8 {
        let Ok((x, y)) = alejarse(&mut s, &mut pend, id + k * 3, 3).await else {
            break;
        };
        let mut o = ocupadas.lock().unwrap_or_else(|e| e.into_inner());
        let vecinos = o
            .iter()
            .filter(|(ox, oy)| (ox - x).abs() <= 1 && (oy - y).abs() <= 1)
            .count();
        if vecinos < 3 || k == 7 {
            o.push((x, y));
            break;
        }
    }
    let _ = s.write_all(&enc(&ClientPacket::Quit)).await;
    // `/SALIR` cierra tras la cuenta regresiva; el servidor guarda el charfile al cerrar.
    let mut sink = Vec::new();
    let _ = timeout(Duration::from_secs(30), s.read_to_end(&mut sink)).await;
}

/// Cliente de la pasada de carga: entra y, hasta `hasta`, cada 250 ms camina, ataca, habla o
/// pide su posición.
async fn cliente(addr: SocketAddr, id: u64, prefijo: String, hasta: Instant, st: Arc<Stats>) {
    let Some((s, _pend)) = conectar_pj(addr, id, &prefijo, &st).await else {
        return;
    };
    let mut s = s;
    let (mut rd, mut wr) = s.split();
    let st2 = st.clone();
    let lector = async {
        let mut buf = vec![0u8; 16384];
        // Con LOADTEST_DEBUG=1 decodifica lo recibido para mostrar el motivo de un corte.
        let debug = std::env::var_os("LOADTEST_DEBUG").is_some();
        let mut pend: Vec<u8> = Vec::new();
        let mut ultimos: std::collections::VecDeque<String> = Default::default();
        loop {
            match rd.read(&mut buf).await {
                Ok(0) | Err(_) => {
                    st2.cortados.fetch_add(1, Ordering::Relaxed);
                    if debug && Instant::now() < hasta {
                        eprintln!("cliente {id} cortado; últimos paquetes: {ultimos:?}");
                    }
                    return;
                }
                Ok(n) => {
                    st2.bytes_rx.fetch_add(n as u64, Ordering::Relaxed);
                    st2.recibidos.fetch_add(1, Ordering::Relaxed);
                    if debug {
                        pend.extend_from_slice(&buf[..n]);
                        loop {
                            let (mut t, c) = match ao_protocol::decode_server(&pend) {
                                DecodedServer::Packet(p, c) => (format!("{p:?}"), c),
                                DecodedServer::Extra(p, c) => (format!("{p:?}"), c),
                                DecodedServer::Unknown(_) => {
                                    pend.clear();
                                    break;
                                }
                                _ => break,
                            };
                            pend.drain(..c);
                            t.truncate(160);
                            ultimos.push_back(t);
                            if ultimos.len() > 4 {
                                ultimos.pop_front();
                            }
                        }
                    }
                }
            }
        }
    };
    let escritor = async {
        let mut x = id.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
        let mut tick = tokio::time::interval(Duration::from_millis(250));
        while Instant::now() < hasta {
            tick.tick().await;
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let bytes = match x % 20 {
                // Deriva: 2 de cada 3 pasos en la dirección preferida del cliente, así se
                // dispersan lejos del punto de entrada en vez de amontonarse alrededor.
                0..=9 => enc(&ClientPacket::Walk {
                    heading: if x / 20 % 3 == 0 {
                        1 + (x / 60 % 4) as u8
                    } else {
                        1 + (id % 4) as u8
                    },
                }),
                10..=15 => enc(&ClientPacket::Attack),
                16 => enc(&ClientPacket::Talk {
                    chat: format!("hola {}", x % 1000),
                    talk_mode: 1,
                }),
                // Opciones nuevas: chat global (con su anti-spam), grupos y correo.
                17 => match x / 20 % 8 {
                    0 => PaqueteExtraCliente::Comando { texto: format!("/GLOBAL hola a todos {}", x % 1000) }.bytes(),
                    1 => enc(&ClientPacket::PartyCreate),
                    2 => enc(&ClientPacket::PartyJoin),
                    3 => enc(&ClientPacket::PartyLeave),
                    4 => PaqueteExtraCliente::Comando { texto: "/CORREO".into() }.bytes(),
                    5 => PaqueteExtraCliente::Comando { texto: format!("/FMSG hola faccion {}", x % 1000) }.bytes(),
                    _ => enc(&ClientPacket::Meditate),
                },
                _ => enc(&ClientPacket::RequestPositionUpdate),
            };
            if wr.write_all(&bytes).await.is_err() {
                return;
            }
            st.enviados.fetch_add(1, Ordering::Relaxed);
        }
        let _ = wr.write_all(&enc(&ClientPacket::Quit)).await;
    };
    tokio::select! {
        _ = lector => {}
        _ = escritor => {}
    }
}

#[tokio::main(flavor = "multi_thread", worker_threads = 4)]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let addr: SocketAddr = args
        .get(1)
        .expect("uso: loadtest <host:puerto> [clientes] [segundos] [prefijo] [preparar]")
        .parse()
        .expect("dirección");
    let n: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(200);
    let secs: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(300);
    let prefijo = args.get(4).cloned().unwrap_or_else(|| "lt".into());
    let modo_preparar = args.get(5).is_some_and(|m| m == "preparar");
    let st = Arc::new(Stats::default());
    let t0 = Instant::now();
    if modo_preparar {
        // De a 2 por segundo: cada uno se aleja y sale antes de que se junten muchos.
        let mut tareas = Vec::new();
        let ocupadas = Arc::new(std::sync::Mutex::new(Vec::new()));
        for id in 0..n {
            tareas.push(tokio::spawn(preparar(
                addr,
                id,
                prefijo.clone(),
                st.clone(),
                ocupadas.clone(),
            )));
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        for t in tareas {
            let _ = t.await;
        }
        println!(
            "PREPARADOS {:.0}s: clientes={} logueados={} fallidos={} sin_alejarse={}",
            t0.elapsed().as_secs_f64(),
            n,
            st.logueados.load(Ordering::Relaxed),
            st.fallidos.load(Ordering::Relaxed),
            st.sin_alejarse.load(Ordering::Relaxed)
        );
        return;
    }
    // Rampa: 10 conexiones por segundo. Los `segundos` de prueba cuentan desde que entró el
    // último.
    let rampa = Duration::from_millis(100);
    let fin_rampa = t0 + rampa * n as u32;
    let hasta = fin_rampa + Duration::from_secs(secs);
    let mut tareas = Vec::new();
    for id in 0..n {
        let st = st.clone();
        let pre = prefijo.clone();
        tareas.push(tokio::spawn(cliente(addr, id, pre, hasta, st)));
        tokio::time::sleep(rampa).await;
    }
    let mon = {
        let st = st.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                println!(
                    "[{:>4}s] logueados={} fallidos={} cortados={} enviados={} rx={} KiB",
                    t0.elapsed().as_secs(),
                    st.logueados.load(Ordering::Relaxed),
                    st.fallidos.load(Ordering::Relaxed),
                    st.cortados.load(Ordering::Relaxed),
                    st.enviados.load(Ordering::Relaxed),
                    st.bytes_rx.load(Ordering::Relaxed) / 1024
                );
            }
        })
    };
    for t in tareas {
        let _ = t.await;
    }
    mon.abort();
    let dur = t0.elapsed().as_secs_f64();
    println!(
        "FIN {:.0}s: clientes={} logueados={} fallidos={} cortados_por_servidor={} sin_alejarse={} paquetes_enviados={} ({:.0}/s) bytes_recibidos={} ({:.1} KiB/s)",
        dur,
        n,
        st.logueados.load(Ordering::Relaxed),
        st.fallidos.load(Ordering::Relaxed),
        st.cortados.load(Ordering::Relaxed),
        st.sin_alejarse.load(Ordering::Relaxed),
        st.enviados.load(Ordering::Relaxed),
        st.enviados.load(Ordering::Relaxed) as f64 / dur,
        st.bytes_rx.load(Ordering::Relaxed),
        st.bytes_rx.load(Ordering::Relaxed) as f64 / 1024.0 / dur
    );
}
