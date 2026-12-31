//! Capa de red: equivalente de `wskapiAO.bas` + los timers de `frmMain`.

use ao_game::{NetCmd, World};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, oneshot};
use tokio::task::{AbortHandle, JoinHandle};
use tokio::time::MissedTickBehavior;

/// Tamaño de lectura de `recv` en `WndProc` (wskapiAO.bas: `ReDim Preserve Tmp(SIZE_RCVBUF)`).
pub const RECV_CHUNK: usize = 8192;

/// Intervalos de los timers de `frmMain.frm`.
#[derive(Debug, Clone, Copy)]
pub struct Timers {
    /// `GameTimer` (40 ms).
    pub game: Duration,
    /// `Auditoria` (1000 ms) ⇒ `PasarSegundo`.
    pub segundo: Duration,
}

impl Default for Timers {
    fn default() -> Self {
        Self {
            game: Duration::from_millis(40),
            segundo: Duration::from_millis(1000),
        }
    }
}

pub(crate) enum Event {
    Accept {
        conn: i32,
        ip: String,
        tx: mpsc::UnboundedSender<Out>,
        reader: AbortHandle,
    },
    Data(i32, Vec<u8>),
    Closed(i32),
    ReadError(i32),
    /// D-564: un pedido de la página de la cuenta y por dónde contestarle.
    #[cfg_attr(not(unix), allow(dead_code))]
    Web(ao_game::cuenta_web::PedidoWeb, oneshot::Sender<serde_json::Value>),
}

pub(crate) enum Out {
    Data(Vec<u8>),
    Close,
}

struct Conn {
    tx: mpsc::UnboundedSender<Out>,
    reader: AbortHandle,
}

/// Servidor en marcha.
pub struct ServerHandle {
    /// Dirección efectiva de escucha.
    pub local_addr: SocketAddr,
    shutdown: Option<oneshot::Sender<()>>,
    join: JoinHandle<World>,
    stopped: tokio::sync::watch::Receiver<bool>,
}

impl ServerHandle {
    /// Espera a que el loop de juego termine solo (p.ej. `/APAGAR` de un GM).
    pub async fn stopped(&mut self) {
        let _ = self.stopped.wait_for(|v| *v).await;
    }

    /// Pide el apagado y espera a que el task de juego termine; devuelve el mundo final.
    pub async fn shutdown(mut self) -> World {
        if let Some(s) = self.shutdown.take() {
            let _ = s.send(());
        }
        self.join.await.expect("task de juego")
    }
}

/// Arranca el servidor sobre un listener ya abierto.
pub fn start(world: World, listener: TcpListener, timers: Timers) -> std::io::Result<ServerHandle> {
    start_con_http(world, listener, timers, None)
}

/// Como [`start`], y además atiende como HTTP (actualizaciones del cliente) las conexiones que
/// empiezan con `G`/`H` (ver [`crate::http`]). Con `http = None` es exactamente [`start`].
pub fn start_con_http(
    world: World,
    listener: TcpListener,
    timers: Timers,
    http: Option<crate::http::HttpConfig>,
) -> std::io::Result<ServerHandle> {
    start_completo(world, listener, timers, http, None)
}

/// Como [`start_con_http`], y con el panel de estado (D-449): el loop de juego le publica una
/// [`crate::estado::Instantanea`] por segundo y el HTTP atiende `/estado` y `/estado.json`.
pub fn start_completo(
    world: World,
    listener: TcpListener,
    timers: Timers,
    http: Option<crate::http::HttpConfig>,
    panel: Option<std::sync::Arc<crate::estado::Panel>>,
) -> std::io::Result<ServerHandle> {
    start_con_voz(world, listener, timers, http, panel, None)
}

/// Como [`start_completo`], y con el chat de voz (D-531) sobre un socket UDP ya abierto.
pub fn start_con_voz(
    mut world: World,
    listener: TcpListener,
    timers: Timers,
    http: Option<crate::http::HttpConfig>,
    panel: Option<std::sync::Arc<crate::estado::Panel>>,
    voz: Option<(tokio::net::UdpSocket, crate::config::Voz)>,
) -> std::io::Result<ServerHandle> {
    let local_addr = listener.local_addr()?;
    world.claves_en_hilo();
    let voz = match voz {
        Some((s, c)) => {
            let alcances = c.alcances.map(|a| a.clamp(1, 100));
            world.encender_voz(s.local_addr()?.port(), alcances);
            Some(crate::voz::arrancar(s, alcances, c.max_voces))
        }
        None => None,
    };
    // D-493: en el battle, además, la página pública del ranking.
    let ranking = (http.is_some() && world.battle.as_ref().is_some_and(|b| b.opciones.ranking_web))
        .then(|| crate::ranking_web::Pagina::new(&world.data.server_ini.nombre_juego));
    let http = http.map(|h| crate::http::Http::completo(h, panel.clone(), ranking.clone()));
    let (ev_tx, ev_rx) = mpsc::unbounded_channel();
    let (sd_tx, sd_rx) = oneshot::channel();
    let (st_tx, st_rx) = tokio::sync::watch::channel(false);
    #[cfg(unix)]
    let web = (world.battle.is_none() && world.opts.cuenta_web).then(|| tokio::spawn(crate::web::escuchar(world.paths.save("Web"), ev_tx.clone())));
    let accept = tokio::spawn(accept_loop(listener, ev_tx, http));
    let join = tokio::spawn(async move {
        let (enlace, reparto) = voz.unzip();
        let w = game_loop(world, ev_rx, sd_rx, timers, panel, ranking, enlace).await;
        accept.abort();
        #[cfg(unix)]
        if let Some(t) = web {
            t.abort();
        }
        if let Some(r) = reparto {
            r.abort();
        }
        let _ = st_tx.send(true);
        w
    });
    Ok(ServerHandle {
        local_addr,
        shutdown: Some(sd_tx),
        join,
        stopped: st_rx,
    })
}

/// Espera máxima del primer byte para decidir si una conexión es HTTP. Los clientes (del juego y
/// HTTP) hablan apenas conectan; una conexión callada se trata como del juego, como siempre.
const ESPERA_PRIMER_BYTE: Duration = Duration::from_secs(3);

async fn accept_loop(
    listener: TcpListener,
    ev: mpsc::UnboundedSender<Event>,
    http: Option<std::sync::Arc<crate::http::Http>>,
) {
    let mut next_conn: i32 = 1;
    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(x) => x,
            Err(e) => {
                tracing::warn!("accept: {e}");
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }
        };
        let _ = stream.set_nodelay(true);
        let conn = next_conn;
        next_conn = next_conn.wrapping_add(1).max(1);
        match &http {
            None => {
                if !registrar_juego(conn, stream, addr, &ev) {
                    return;
                }
            }
            Some(h) => {
                // Mirar el primer byte sin consumirlo; no frena el accept de los demás.
                let (h, ev) = (h.clone(), ev.clone());
                tokio::spawn(async move {
                    let mut b = [0u8; 1];
                    let primero =
                        tokio::time::timeout(ESPERA_PRIMER_BYTE, stream.peek(&mut b)).await;
                    if matches!(primero, Ok(Ok(1))) && crate::http::parece_http(b[0]) {
                        h.atender(stream, addr.ip()).await;
                    } else if matches!(primero, Ok(Ok(0))) {
                        // D-645: cerró sin mandar nada (el "en línea" del cliente). No gasta el límite de conexiones de su IP, que hacía
                        // rebotar al que entraba en ese segundo.
                    } else {
                        registrar_juego(conn, stream, addr, &ev);
                    }
                });
            }
        }
    }
}

/// Entrega una conexión al juego. `false` si el loop de juego ya terminó.
fn registrar_juego(
    conn: i32,
    stream: TcpStream,
    addr: SocketAddr,
    ev: &mpsc::UnboundedSender<Event>,
) -> bool {
    let (rd, wr) = stream.into_split();
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(writer(wr, rx));
    // El evento Accept se encola antes de que el lector pueda mandar datos.
    let ev2 = ev.clone();
    let (start_tx, start_rx) = oneshot::channel::<()>();
    let reader = tokio::spawn(async move {
        let _ = start_rx.await;
        reader_task(conn, rd, ev2).await;
    });
    let ok = ev
        .send(Event::Accept {
            conn,
            ip: addr.ip().to_string(),
            tx,
            reader: reader.abort_handle(),
        })
        .is_ok();
    let _ = start_tx.send(());
    ok
}

async fn reader_task(
    conn: i32,
    mut rd: tokio::net::tcp::OwnedReadHalf,
    ev: mpsc::UnboundedSender<Event>,
) {
    let mut buf = vec![0u8; RECV_CHUNK];
    loop {
        match rd.read(&mut buf).await {
            Ok(0) => {
                let _ = ev.send(Event::Closed(conn));
                return;
            }
            Ok(n) => {
                if ev.send(Event::Data(conn, buf[..n].to_vec())).is_err() {
                    return;
                }
            }
            Err(_) => {
                let _ = ev.send(Event::ReadError(conn));
                return;
            }
        }
    }
}

async fn writer(mut wr: tokio::net::tcp::OwnedWriteHalf, mut rx: mpsc::UnboundedReceiver<Out>) {
    while let Some(m) = rx.recv().await {
        match m {
            Out::Data(b) => {
                if wr.write_all(&b).await.is_err() {
                    return;
                }
            }
            Out::Close => {
                let _ = wr.shutdown().await;
                return;
            }
        }
    }
}

/// Lo que despertó al loop de juego.
enum Paso {
    Apagar,
    Evento(Option<Event>),
    Game,
    Segundo,
    Ai,
    NpcAtaca,
    AutoSave,
    KillLog,
    Piquete,
    Fx,
}

async fn game_loop(
    mut world: World,
    mut ev: mpsc::UnboundedReceiver<Event>,
    mut shutdown: oneshot::Receiver<()>,
    timers: Timers,
    panel: Option<std::sync::Arc<crate::estado::Panel>>,
    ranking: Option<std::sync::Arc<crate::ranking_web::Pagina>>,
    mut voz: Option<crate::voz::Enlace>,
) -> World {
    let mut conns: HashMap<i32, Conn> = HashMap::new();
    let mut web: HashMap<u64, oneshot::Sender<serde_json::Value>> = HashMap::new();
    let mut web_n = 0u64;
    let mut game = tokio::time::interval(timers.game);
    game.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let mut segundo = tokio::time::interval(timers.segundo);
    segundo.set_missed_tick_behavior(MissedTickBehavior::Skip);
    // `TIMER_AI` y `npcataca` toman su intervalo de Server.ini (FileIO.bas:1629);
    // un Timer de VB6 con Interval = 0 no dispara.
    let iv = &world.data.server_ini.intervalos;
    let mut ai = timer_opcional(iv.timer_ai);
    let mut npc_ataca = timer_opcional(iv.npc_ataca);
    // Intervalos fijos de frmMain.frm (líneas 31-114). `tLluvia`/`tLluviaEvent` nunca se
    // habilitan en el original (R-065) y `packetResend`/`securityTimer` no aplican.
    let mut auto_save = timer_vb(60_000);
    let mut kill_log = timer_vb(60_000);
    let mut piquete = timer_vb(6_000);
    let mut fx = timer_vb(4_000);
    // D-449: mediciones para el panel (sólo si está prendido).
    let mut med = panel.as_ref().map(|_| crate::estado::Medidor::new());
    loop {
        let paso = tokio::select! {
            biased;
            _ = &mut shutdown => Paso::Apagar,
            e = ev.recv() => Paso::Evento(e),
            _ = game.tick() => Paso::Game,
            _ = segundo.tick() => Paso::Segundo,
            _ = tick_opcional(&mut ai) => Paso::Ai,
            _ = tick_opcional(&mut npc_ataca) => Paso::NpcAtaca,
            _ = auto_save.tick() => Paso::AutoSave,
            _ = kill_log.tick() => Paso::KillLog,
            _ = piquete.tick() => Paso::Piquete,
            _ = fx.tick() => Paso::Fx,
        };
        let t0 = med.as_ref().map(|_| std::time::Instant::now());
        let es_game = matches!(paso, Paso::Game);
        let es_segundo = matches!(paso, Paso::Segundo);
        match paso {
            Paso::Apagar => {
                // SIGTERM/Ctrl+C: igual que cerrar frmMain (`Form_Unload`): `CloseSocket` a
                // todos (guarda a los logueados) y "server cerrado." en Main.log (D-039).
                world.gmb_unload_frm_main();
                break;
            }
            Paso::Evento(None) => break,
            Paso::Evento(Some(e)) => match e {
                Event::Accept { conn, ip, tx, reader } => {
                    conns.insert(conn, Conn { tx, reader });
                    world.accept(conn, &ip);
                }
                Event::Data(conn, b) => {
                    if let Some(m) = med.as_mut() {
                        m.entrada(b.len());
                    }
                    world.data(conn, &b)
                }
                Event::Closed(conn) => {
                    world.closed(conn);
                    conns.remove(&conn);
                }
                Event::ReadError(conn) => world.read_error(conn),
                Event::Web(p, r) => {
                    web_n += 1;
                    web.insert(web_n, r);
                    world.web_pedido(web_n, p);
                }
            },
            Paso::Game => world.game_timer(),
            Paso::Segundo => world.auditoria_timer(),
            Paso::Ai => world.timer_ai(),
            Paso::NpcAtaca => world.npc_ataca_timer(),
            Paso::AutoSave => world.auto_save_timer(),
            Paso::KillLog => world.kill_log_timer(),
            Paso::Piquete => world.piquete_timer(),
            Paso::Fx => world.fx_timer(),
        }
        if es_game {
            if let Some(v) = voz.as_mut() {
                v.vuelta(&mut world);
            }
        }
        dispatch(&mut world, &mut conns, med.as_mut());
        for (id, r) in world.web_respuestas() {
            if let Some(tx) = web.remove(&id) {
                let _ = tx.send(r); // Si ya se fue, no importa.
            }
        }
        if es_segundo {
            if let (Some(p), Some(b)) = (&ranking, &world.battle) {
                if p.toca() {
                    p.publicar(b.foto(world.battle_fechas()), &b.pasadas);
                }
            }
        }
        if let (Some(m), Some(t0)) = (med.as_mut(), t0) {
            m.vuelta(t0.elapsed(), es_game);
            if es_segundo {
                if let Some(p) = &panel {
                    let (l, r) = m.cerrar(conns.len());
                    p.publicar(crate::estado::instantanea(&world, l, r));
                }
            }
        }
        if world.gmb.apagar_pedido {
            // `/APAGAR`: `Unload frmMain` ya cerró y guardó a todos (D-052).
            tracing::info!("Apagado pedido por un GM");
            break;
        }
    }
    world.cerrar_pendientes_al_apagar();
    dispatch(&mut world, &mut conns, None);
    world
}

/// Timer de VB6: el primer disparo ocurre al cumplirse el intervalo, no al habilitarlo.
fn timer_vb(ms: u64) -> tokio::time::Interval {
    let d = Duration::from_millis(ms);
    let mut i = tokio::time::interval_at(tokio::time::Instant::now() + d, d);
    i.set_missed_tick_behavior(MissedTickBehavior::Skip);
    i
}

fn timer_opcional(ms: i32) -> Option<tokio::time::Interval> {
    if ms <= 0 {
        return None;
    }
    let mut i = tokio::time::interval(Duration::from_millis(ms as u64));
    i.set_missed_tick_behavior(MissedTickBehavior::Skip);
    Some(i)
}

async fn tick_opcional(t: &mut Option<tokio::time::Interval>) {
    match t {
        Some(i) => {
            i.tick().await;
        }
        None => std::future::pending::<()>().await,
    }
}

fn dispatch(
    world: &mut World,
    conns: &mut HashMap<i32, Conn>,
    mut med: Option<&mut crate::estado::Medidor>,
) {
    for cmd in world.take_outbox() {
        match cmd {
            NetCmd::Send(c, b) => {
                if let Some(cn) = conns.get(&c) {
                    if let Some(m) = med.as_deref_mut() {
                        m.salida(b.len());
                    }
                    let _ = cn.tx.send(Out::Data(b));
                }
            }
            NetCmd::Close(c) => {
                if let Some(cn) = conns.remove(&c) {
                    cn.reader.abort();
                    let _ = cn.tx.send(Out::Close);
                }
            }
        }
    }
}

/// Abre el listener en la dirección configurada.
pub async fn bind(addr: &str) -> std::io::Result<TcpListener> {
    TcpListener::bind(addr).await
}

/// Conveniencia para tests: conecta un `TcpStream` al servidor.
pub async fn connect(addr: SocketAddr) -> std::io::Result<TcpStream> {
    TcpStream::connect(addr).await
}
