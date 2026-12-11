//! Test de carga (Fase 6.5): N clientes falsos se conectan a un servidor ya levantado,
//! crean cuenta y personaje y, durante D segundos, caminan, atacan y hablan.
//!
//! Uso: `loadtest <host:puerto> [clientes=200] [segundos=300] [prefijo=lt]`
//!
//! El servidor debe tener `[compat] limite_conexiones_ip = false` (SecurityIp acepta una
//! conexión por IP por segundo y todos los clientes salen de la misma IP).
//! Imprime un resumen: clientes logueados, paquetes enviados/recibidos y desconexiones.

use std::net::SocketAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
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
) -> Result<(), String> {
    let fin = Instant::now() + Duration::from_secs(20);
    loop {
        loop {
            if pend.is_empty() {
                break;
            }
            let mut r = Reader::new(pend);
            match ServerPacket::decode(&mut r) {
                Ok(Some(p)) => {
                    let n = r.consumed();
                    pend.drain(..n);
                    if let ServerPacket::ErrorMsg { message } = &p {
                        return Err(message.clone());
                    }
                    if pred(&p) {
                        return Ok(());
                    }
                }
                Ok(None) => return Err(format!("ID desconocido {}", pend[0])),
                Err(_) => break,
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
) -> Result<TcpStream, String> {
    let mut s = TcpStream::connect(addr).await.map_err(|e| e.to_string())?;
    let _ = s.set_nodelay(true);
    let mut pend = Vec::new();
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
            carisma: 18,
            constitucion: 18,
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
    Ok(s)
}

async fn cliente(addr: SocketAddr, id: u64, prefijo: String, hasta: Instant, st: Arc<Stats>) {
    let cuenta = format!("{prefijo}cta{}", letras(id));
    let pj = format!("{prefijo}{}", letras(id + 1000));
    // Cuenta (si ya existe de una corrida anterior, sigue igual).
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
    // Primero intenta crear el personaje; si ya existía (corrida anterior), entra con él.
    let mut s = match entrar(addr, &cuenta, &pj, id, true).await {
        Ok(s) => s,
        Err(_) => match entrar(addr, &cuenta, &pj, id, false).await {
            Ok(s) => s,
            Err(e) => {
                eprintln!("cliente {id}: {e}");
                st.fallidos.fetch_add(1, Ordering::Relaxed);
                return;
            }
        },
    };
    st.logueados.fetch_add(1, Ordering::Relaxed);
    let (mut rd, mut wr) = s.split();
    let st2 = st.clone();
    let lector = async {
        let mut buf = vec![0u8; 16384];
        loop {
            match rd.read(&mut buf).await {
                Ok(0) | Err(_) => {
                    st2.cortados.fetch_add(1, Ordering::Relaxed);
                    return;
                }
                Ok(n) => {
                    st2.bytes_rx.fetch_add(n as u64, Ordering::Relaxed);
                    st2.recibidos.fetch_add(1, Ordering::Relaxed);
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
            let p = match x % 10 {
                0..=4 => ClientPacket::Walk {
                    heading: 1 + (x / 10 % 4) as u8,
                },
                5..=7 => ClientPacket::Attack,
                8 => ClientPacket::Talk {
                    chat: format!("hola {}", x % 1000),
                    talk_mode: 1,
                },
                _ => ClientPacket::RequestPositionUpdate,
            };
            if wr.write_all(&enc(&p)).await.is_err() {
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
        .expect("uso: loadtest <host:puerto> [clientes] [segundos] [prefijo]")
        .parse()
        .expect("dirección");
    let n: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(200);
    let secs: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(300);
    let prefijo = args.get(4).cloned().unwrap_or_else(|| "lt".into());
    let st = Arc::new(Stats::default());
    let t0 = Instant::now();
    let hasta = t0 + Duration::from_secs(secs);
    let mut tareas = Vec::new();
    for id in 0..n {
        let st = st.clone();
        let pre = prefijo.clone();
        tareas.push(tokio::spawn(cliente(addr, id, pre, hasta, st)));
        // Rampa: 20 conexiones por segundo.
        tokio::time::sleep(Duration::from_millis(50)).await;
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
        "FIN {:.0}s: clientes={} logueados={} fallidos={} cortados_por_servidor={} paquetes_enviados={} ({:.0}/s) bytes_recibidos={} ({:.1} KiB/s)",
        dur,
        n,
        st.logueados.load(Ordering::Relaxed),
        st.fallidos.load(Ordering::Relaxed),
        st.cortados.load(Ordering::Relaxed),
        st.enviados.load(Ordering::Relaxed),
        st.enviados.load(Ordering::Relaxed) as f64 / dur,
        st.bytes_rx.load(Ordering::Relaxed),
        st.bytes_rx.load(Ordering::Relaxed) as f64 / 1024.0 / dur
    );
}
