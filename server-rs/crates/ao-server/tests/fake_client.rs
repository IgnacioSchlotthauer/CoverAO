//! Test de integración de la Fase 4: un cliente falso (en Rust) se conecta al servidor real
//! (datos de `Servidor/` copiados a un directorio temporal), crea cuenta y personaje, camina
//! y habla; un segundo cliente ve al primero.

use std::path::PathBuf;
use std::time::Duration;

use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;
use ao_server::net::{self, Timers};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{timeout, Instant};

const WAIT: Duration = Duration::from_secs(5);

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

struct FakeClient {
    s: TcpStream,
    pending: Vec<u8>,
    seen: Vec<ServerPacket>,
    closed: bool,
}

impl FakeClient {
    async fn connect(addr: std::net::SocketAddr) -> Self {
        Self {
            s: net::connect(addr).await.expect("connect"),
            pending: Vec::new(),
            seen: Vec::new(),
            closed: false,
        }
    }

    async fn send(&mut self, p: ClientPacket) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.s.write_all(q.as_slice()).await.unwrap();
    }

    /// Decodifica todo lo completo de `pending` y lo agrega a `seen`.
    fn drain(&mut self) {
        loop {
            if self.pending.is_empty() {
                return;
            }
            let mut r = Reader::new(&self.pending);
            match ServerPacket::decode(&mut r) {
                Ok(Some(p)) => {
                    let n = r.consumed();
                    self.pending.drain(..n);
                    self.seen.push(p);
                }
                Ok(None) => panic!("ID de paquete desconocido: {}", self.pending[0]),
                Err(_) => return, // incompleto
            }
        }
    }

    /// Lee hasta que algún paquete visto cumpla `pred` (lo devuelve y lo saca de `seen`).
    async fn wait_for<F: Fn(&ServerPacket) -> bool>(
        &mut self,
        what: &str,
        pred: F,
    ) -> ServerPacket {
        let deadline = Instant::now() + WAIT;
        loop {
            self.drain();
            if let Some(i) = self.seen.iter().position(&pred) {
                return self.seen.remove(i);
            }
            if self.closed {
                panic!("conexión cerrada esperando {what}; vistos: {:?}", self.seen);
            }
            let mut buf = [0u8; 8192];
            let left = deadline.saturating_duration_since(Instant::now());
            match timeout(left, self.s.read(&mut buf)).await {
                Err(_) => panic!("timeout esperando {what}; vistos: {:?}", self.seen),
                Ok(Ok(0)) | Ok(Err(_)) => self.closed = true,
                Ok(Ok(n)) => self.pending.extend_from_slice(&buf[..n]),
            }
        }
    }

    /// Lee hasta EOF.
    async fn wait_close(&mut self) {
        let deadline = Instant::now() + WAIT;
        while !self.closed {
            let mut buf = [0u8; 8192];
            let left = deadline.saturating_duration_since(Instant::now());
            match timeout(left, self.s.read(&mut buf)).await {
                Err(_) => panic!("el servidor no cerró la conexión"),
                Ok(Ok(0)) | Ok(Err(_)) => self.closed = true,
                Ok(Ok(n)) => self.pending.extend_from_slice(&buf[..n]),
            }
        }
        self.drain();
    }

    fn clear(&mut self) {
        self.drain();
        self.seen.clear();
    }
}

async fn crear_cuenta(addr: std::net::SocketAddr, name: &str, pass: &str) {
    let mut c = FakeClient::connect(addr).await;
    c.send(ClientPacket::CreateNewAccount {
        user_name: name.into(),
        user_password: pass.into(),
        user_email: format!("{name}@example.com"),
        user_answer: "respuesta".into(),
        user_question: 1,
    })
    .await;
    c.wait_close().await;
    assert!(
        c.seen
            .iter()
            .any(|p| matches!(p, ServerPacket::ShowMessageBox { message }
            if message == "La cuenta ha sido creada con exito.")),
        "vistos: {:?}",
        c.seen
    );
}

/// Conecta a la cuenta, crea el personaje y devuelve (cliente, char_index, x, y).
async fn crear_pj(
    addr: std::net::SocketAddr,
    cuenta: &str,
    pass: &str,
    pj: &str,
    class: u8,
) -> (FakeClient, i16, u8, u8) {
    let mut c = FakeClient::connect(addr).await;
    c.send(ClientPacket::ConnectAccount {
        user_name: cuenta.into(),
        user_password: pass.into(),
    })
    .await;
    c.wait_for("ShowAccount", |p| matches!(p, ServerPacket::ShowAccount))
        .await;
    let mut skills = [0u8; 27];
    skills[0] = 5;
    skills[1] = 5;
    c.send(ClientPacket::LoginNewChar {
        user_name: pj.into(),
        account: cuenta.into(),
        race: 1,
        gender: 1,
        class,
        skills,
        homeland: 1,
        fuerza: 18,
        agilidad: 18,
        // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
        carisma: 6,
        constitucion: 10,
        inteligencia: 18,
        cabeza: 1,
    })
    .await;
    c.wait_for("Logged", |p| matches!(p, ServerPacket::Logged))
        .await;
    let ci = match c
        .wait_for("UserCharIndexInServer", |p| {
            matches!(p, ServerPacket::UserCharIndexInServer { .. })
        })
        .await
    {
        ServerPacket::UserCharIndexInServer { char_index } => char_index,
        _ => unreachable!(),
    };
    let me = pj.to_string();
    let (x, y) = match c
        .wait_for("CharacterCreate propio", move |p| {
            matches!(p, ServerPacket::CharacterCreate { name, .. } if name.starts_with(&me))
        })
        .await
    {
        ServerPacket::CharacterCreate {
            char_index, x, y, ..
        } => {
            assert_eq!(char_index, ci);
            (x, y)
        }
        _ => unreachable!(),
    };
    (c, ci, x, y)
}

async fn pos(c: &mut FakeClient) -> (u8, u8) {
    c.clear();
    c.send(ClientPacket::RequestPositionUpdate).await;
    match c
        .wait_for("PosUpdate", |p| matches!(p, ServerPacket::PosUpdate { .. }))
        .await
    {
        ServerPacket::PosUpdate { x, y } => (x, y),
        _ => unreachable!(),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cliente_falso_crea_camina_y_habla() {
    let save = std::env::temp_dir().join(format!("coverao-it-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let handle = net::start(world, listener, Timers::default()).unwrap();
    let addr = handle.local_addr;

    // Cuenta inexistente.
    let mut c = FakeClient::connect(addr).await;
    c.send(ClientPacket::ConnectAccount {
        user_name: "NoExisteJamas".into(),
        user_password: "x".into(),
    })
    .await;
    c.wait_close().await;
    assert!(c.seen.iter().any(
        |p| matches!(p, ServerPacket::ErrorMsg { message } if message == "La cuenta no existe.")
    ));

    crear_cuenta(addr, "pruebaauno", "clave1").await;
    crear_cuenta(addr, "pruebados", "clave2").await;

    // Contraseña incorrecta.
    let mut c = FakeClient::connect(addr).await;
    c.send(ClientPacket::ConnectAccount {
        user_name: "pruebaauno".into(),
        user_password: "mala".into(),
    })
    .await;
    c.wait_close().await;
    assert!(c.seen.iter().any(
        |p| matches!(p, ServerPacket::ErrorMsg { message } if message == "Contraseña incorrecta.")
    ));

    let (mut a, ci_a, _, _) = crear_pj(addr, "pruebaauno", "clave1", "Probador", 2).await;

    // Caminar: probar las 4 direcciones hasta que alguna cambie la posición.
    let start = pos(&mut a).await;
    let mut moved = None;
    for h in 1u8..=4 {
        a.send(ClientPacket::Walk { heading: h }).await;
        let p = pos(&mut a).await;
        if p != start {
            moved = Some((h, p));
            break;
        }
    }
    let (h, p) = moved.expect("no pudo caminar en ninguna dirección");
    let (dx, dy): (i32, i32) = match h {
        1 => (0, -1),
        2 => (1, 0),
        3 => (0, 1),
        _ => (-1, 0),
    };
    assert_eq!(
        (p.0 as i32 - start.0 as i32, p.1 as i32 - start.1 as i32),
        (dx, dy)
    );

    // Hablar: el propio cliente recibe su ChatOverHead (ToPCArea incluye al emisor).
    a.clear();
    a.send(ClientPacket::Talk {
        chat: "hola mundo".into(),
        talk_mode: 1,
    })
    .await;
    a.wait_for("ChatOverHead propio", |p| {
        matches!(p, ServerPacket::ChatOverHead { chat, char_index, .. }
            if chat == "hola mundo" && *char_index == ci_a)
    })
    .await;

    // Segundo jugador en la misma ciudad: A lo ve aparecer, oye y lo ve moverse.
    a.clear();
    let (mut b, ci_b, _, _) = crear_pj(addr, "pruebados", "clave2", "Mirador", 1).await;
    a.wait_for(
        "CharacterCreate de B",
        |p| matches!(p, ServerPacket::CharacterCreate { char_index, .. } if *char_index == ci_b),
    )
    .await;
    // B también ve a A.
    b.wait_for(
        "CharacterCreate de A en B",
        |p| matches!(p, ServerPacket::CharacterCreate { char_index, .. } if *char_index == ci_a),
    )
    .await;
    b.send(ClientPacket::Talk {
        chat: "buenas".into(),
        talk_mode: 1,
    })
    .await;
    a.wait_for("ChatOverHead de B", |p| {
        matches!(p, ServerPacket::ChatOverHead { chat, char_index, .. }
            if chat == "buenas" && *char_index == ci_b)
    })
    .await;
    let bstart = pos(&mut b).await;
    for h in 1u8..=4 {
        b.send(ClientPacket::Walk { heading: h }).await;
        if pos(&mut b).await != bstart {
            break;
        }
    }
    a.wait_for(
        "CharacterMove de B",
        |p| matches!(p, ServerPacket::CharacterMove { char_index, .. } if *char_index == ci_b),
    )
    .await;

    // Online lista a ambos.
    a.clear();
    a.send(ClientPacket::Online).await;
    a.wait_for("ConsoleMsg de /online", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. }
            if chat.contains("Probador") && chat.contains("Mirador"))
    })
    .await;

    // Combate: sin modo combate no se puede atacar; con modo combate se gasta energía.
    a.clear();
    a.send(ClientPacket::Attack).await;
    a.wait_for("aviso de modo combate", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat.starts_with("No estás en modo de combate"))
    })
    .await;
    a.send(ClientPacket::CombatModeToggle).await;
    a.wait_for("modo combate activado", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "Has pasado al modo combate.")
    })
    .await;
    a.send(ClientPacket::Attack).await;
    a.wait_for("UpdateSta tras atacar", |p| {
        matches!(p, ServerPacket::UpdateSta { .. })
    })
    .await;
    a.wait_for("UpdateUserStats tras atacar", |p| {
        matches!(p, ServerPacket::UpdateUserStats { .. })
    })
    .await;
    // Seguro: alterna SafeModeOff/On.
    a.send(ClientPacket::SafeToggle).await;
    a.wait_for("SafeMode", |p| {
        matches!(p, ServerPacket::SafeModeOff | ServerPacket::SafeModeOn)
    })
    .await;

    // Hechizos: el mago nuevo tiene "Proyectil magico" en el slot 1 (TCP.bas:406).
    // Click sobre sí mismo y lanzarlo ⇒ "No puedes atacarte a vos mismo."
    let (ax, ay) = pos(&mut a).await;
    a.clear();
    a.send(ClientPacket::SpellInfo { spell_slot: 1 }).await;
    a.wait_for("info del hechizo", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat.contains("Proyectil magico") && chat.contains("de maná"))
    })
    .await;
    a.send(ClientPacket::CastSpell { spell: 1 }).await;
    // D-280: tras un golpe, el hechizo necesita el intervalo de combo (400 ms
    // en V0.9) — si llegara antes, el servidor lo descarta en silencio.
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    a.send(ClientPacket::WorkLeftClick {
        x: ax,
        y: ay,
        skill: 8,
    })
    .await;
    a.wait_for("autoataque con hechizo", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "No puedes atacarte a vos mismo.")
    })
    .await;

    // Comercio seguro entre usuarios: cada uno ofrece una unidad del slot 1.
    let (ax, ay) = pos(&mut a).await;
    let (bx, by) = pos(&mut b).await;
    assert!(
        (ax as i32 - bx as i32).abs() + (ay as i32 - by as i32).abs() <= 3,
        "A y B demasiado lejos para comerciar"
    );
    a.clear();
    b.clear();
    a.send(ClientPacket::LeftClick { x: bx, y: by }).await;
    a.send(ClientPacket::CommerceStart).await;
    b.wait_for("pedido de comercio", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat.starts_with("Probador desea comerciar"))
    })
    .await;
    b.send(ClientPacket::LeftClick { x: ax, y: ay }).await;
    b.send(ClientPacket::CommerceStart).await;
    a.wait_for("UserCommerceInit A", |p| {
        matches!(p, ServerPacket::UserCommerceInit)
    })
    .await;
    b.wait_for("UserCommerceInit B", |p| {
        matches!(p, ServerPacket::UserCommerceInit)
    })
    .await;
    a.send(ClientPacket::UserCommerceOffer { slot: 1, amount: 1 })
        .await;
    b.wait_for("oferta de A", |p| {
        matches!(p, ServerPacket::ChangeUserTradeSlot { amount: 1, .. })
    })
    .await;
    b.send(ClientPacket::UserCommerceOffer { slot: 1, amount: 1 })
        .await;
    a.wait_for("oferta de B", |p| {
        matches!(p, ServerPacket::ChangeUserTradeSlot { amount: 1, .. })
    })
    .await;
    a.send(ClientPacket::UserCommerceOk).await;
    a.wait_for("A espera a B", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "El otro usuario aun no ha aceptado tu oferta.")
    })
    .await;
    b.send(ClientPacket::UserCommerceOk).await;
    a.wait_for("fin comercio A", |p| {
        matches!(p, ServerPacket::UserCommerceEnd)
    })
    .await;
    b.wait_for("fin comercio B", |p| {
        matches!(p, ServerPacket::UserCommerceEnd)
    })
    .await;

    // Target sobre sí mismo: "No puedes comerciar con vos mismo...".
    a.clear();
    a.send(ClientPacket::LeftClick { x: ax, y: ay }).await;
    a.send(ClientPacket::CommerceStart).await;
    a.wait_for("comerciar consigo mismo", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "No puedes comerciar con vos mismo...")
    })
    .await;

    // Meditar (el mago tiene maná): toggle con mensajes.
    a.clear();
    a.send(ClientPacket::Meditate).await;
    a.wait_for("MeditateToggle", |p| {
        matches!(p, ServerPacket::MeditateToggle)
    })
    .await;
    a.wait_for("concentrando", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat.starts_with("Te estás concentrando. En 2 segundos"))
    })
    .await;
    a.send(ClientPacket::Meditate).await;
    a.wait_for(
        "deja de meditar",
        |p| matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "Dejas de meditar."),
    )
    .await;
    // Ocultarse: éxito o fracaso según el azar.
    a.clear();
    a.send(ClientPacket::Work { skill: 11 }).await;
    a.wait_for("intento de ocultarse", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. }
            if chat == "¡Te has escondido entre las sombras!" || chat == "¡No has logrado esconderte!")
    })
    .await;
    // Robar pide target.
    a.send(ClientPacket::Work { skill: 14 }).await;
    a.wait_for("WorkRequestTarget", |p| {
        matches!(p, ServerPacket::WorkRequestTarget { skill: 14 })
    })
    .await;

    drop(a);
    drop(b);
    let world = handle.shutdown().await;
    // Los charfiles se guardaron (ConnectNewUser ⇒ SaveUser).
    assert!(world.paths.charfile("Probador").exists());
    assert!(world.paths.charfile("Mirador").exists());
    // Apagado limpio (Form_Unload): todos desconectados y "server cerrado." en Main.log.
    // (`NumUsers` puede quedar desfasado por la fuga del original, R-022).
    let quedan: Vec<_> = world
        .users
        .iter()
        .enumerate()
        .filter(|(_, u)| u.flags.user_logged)
        .map(|(i, u)| (i, u.name.clone(), u.conn_id, u.conn_id_valida))
        .collect();
    assert!(quedan.is_empty(), "{quedan:?}");
    let main_log = std::fs::read_to_string(save.join("logs").join("Main.log")).unwrap();
    assert!(
        main_log.trim_end().ends_with("server cerrado."),
        "{main_log}"
    );
    let _ = std::fs::remove_dir_all(&save);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn security_ip_una_conexion_por_segundo() {
    // SecurityIp.bas:99-131: la segunda conexión de la misma IP antes de 1000 ms se cierra.
    let save = std::env::temp_dir().join(format!("coverao-sip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let handle = net::start(world, listener, Timers::default()).unwrap();
    let addr = handle.local_addr;
    let _a = FakeClient::connect(addr).await;
    let mut b = FakeClient::connect(addr).await;
    b.wait_close().await;
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    let mut c = FakeClient::connect(addr).await;
    c.send(ClientPacket::ConnectAccount {
        user_name: "NoExisteJamas".into(),
        user_password: "x".into(),
    })
    .await;
    c.wait_close().await;
    assert!(c
        .seen
        .iter()
        .any(|p| matches!(p, ServerPacket::ErrorMsg { .. })));
    let w = handle.shutdown().await;
    assert!(w.ip_intervalos.contains_key("127.0.0.1"));
}

/// C-185 / D-280: con la cadencia del cliente nuevo (golpe 1,5 s, hechizo 1,4 s y 400 ms de combo
/// entre los dos, más 60 ms de margen) el servidor real no descarta ningún golpe ni hechizo por
/// TCP. Con los 600/800 ms que tenía el cliente, la mitad se perdían sin aviso.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cadencia_del_cliente_nuevo_no_pierde_golpes_ni_hechizos() {
    let save = std::env::temp_dir().join(format!("coverao-it-cadencia-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    assert!(cfg.compat.combo_estricto);
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let handle = net::start(world, listener, Timers::default()).unwrap();
    let addr = handle.local_addr;
    crear_cuenta(addr, "cadencia", "clave1").await;
    let (mut a, _, _, _) = crear_pj(addr, "cadencia", "clave1", "Cadencia", 2).await;
    let (x, y) = pos(&mut a).await;
    a.send(ClientPacket::CombatModeToggle).await;
    a.wait_for("modo combate", |p| {
        matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "Has pasado al modo combate.")
    })
    .await;
    // Las constantes de `ao-client/src/hud.rs`.
    const MARGEN: f64 = 0.060;
    const GOLPE: f64 = 1.5 + MARGEN;
    const HECHIZO: f64 = 1.4 + MARGEN;
    const COMBO: f64 = 0.4 + MARGEN;
    let t0 = Instant::now();
    let ahora = || t0.elapsed().as_secs_f64();
    let (mut prox_golpe, mut prox_hechizo) = (0.0f64, 0.0f64);
    for i in 0..6 {
        let golpe = i % 2 == 0;
        let listo = if golpe { prox_golpe } else { prox_hechizo };
        let espera = listo - ahora();
        if espera > 0.0 {
            tokio::time::sleep(Duration::from_secs_f64(espera)).await;
        }
        let t = ahora();
        a.clear();
        if golpe {
            prox_golpe = t + GOLPE;
            prox_hechizo = prox_hechizo.max(t + COMBO);
            a.send(ClientPacket::Attack).await;
            a.wait_for("golpe aceptado", |p| matches!(p, ServerPacket::UpdateSta { .. })).await;
        } else {
            prox_hechizo = t + HECHIZO;
            prox_golpe = prox_golpe.max(t + COMBO);
            a.send(ClientPacket::CastSpell { spell: 1 }).await;
            a.send(ClientPacket::WorkLeftClick { x, y, skill: 8 }).await;
            a.wait_for("hechizo aceptado", |p| {
                matches!(p, ServerPacket::ConsoleMsg { chat, .. } if chat == "No puedes atacarte a vos mismo.")
            })
            .await;
        }
    }
    drop(a);
    handle.shutdown().await;
    let _ = std::fs::remove_dir_all(&save);
}
