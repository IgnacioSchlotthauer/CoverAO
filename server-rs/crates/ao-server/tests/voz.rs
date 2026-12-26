//! Chat de voz por cercanía (D-531, P-144): las reglas sobre el mundo real y, al final, dos clientes
//! por la red de verdad (TCP para el juego y UDP para la voz) con micrófonos simulados.

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use ao_game::world::{NetCmd, World};
use ao_protocol::voz::{modo, Alcances};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;
use ao_server::net::{self, Timers};
use ao_voz::dispositivo::simulado::Simulado;
use ao_voz::{Motor, Orden};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const PUERTO: u16 = 7666;

fn config() -> (Config, PathBuf) {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-voz-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let datos = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor");
    let toml = format!(
        "data_dir = {datos:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n"
    );
    (Config::from_toml(&toml).unwrap(), save)
}

fn bytes(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).unwrap();
    q.as_slice().to_vec()
}

fn crear_cuenta(cuenta: &str) -> Vec<u8> {
    bytes(&ClientPacket::CreateNewAccount {
        user_name: cuenta.into(),
        user_password: "clave".into(),
        user_email: format!("{cuenta}@example.com"),
        user_answer: "r".into(),
        user_question: 1,
    })
}

fn entrar_a_la_cuenta(cuenta: &str) -> Vec<u8> {
    bytes(&ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "clave".into() })
}

fn crear_pj(cuenta: &str, nombre: &str) -> Vec<u8> {
    bytes(&ClientPacket::LoginNewChar {
        user_name: nombre.into(),
        account: cuenta.into(),
        race: 1,
        gender: 1,
        class: 3,
        skills: [0u8; 27],
        homeland: 1,
        fuerza: 18,
        agilidad: 18,
        carisma: 6,
        constitucion: 10,
        inteligencia: 18,
        cabeza: 1,
    })
}

struct Srv {
    w: World,
    save: PathBuf,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

#[derive(Default)]
struct Salida {
    msgs: Vec<String>,
    invisibles: Vec<(i16, bool)>,
    voz: Option<(u16, u64, Alcances)>,
}

impl Srv {
    fn nuevo() -> Srv {
        let (cfg, save) = config();
        let mut w = ao_server::build_world(&cfg).unwrap();
        w.encender_voz(PUERTO, cfg.voz.alcances);
        Srv { w, save }
    }

    fn mandar(&mut self, conn: i32, b: &[u8]) -> Salida {
        self.w.data(conn, b);
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        let mut b = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, x) if k == conn => b.extend(x),
                NetCmd::Send(..) => {}
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        let mut i = 0;
        while i < b.len() {
            i += match decode_server(&b[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
                        ServerPacket::SetInvisible { char_index, invisible } => out.invisibles.push((char_index, invisible)),
                        _ => {}
                    }
                    n
                }
                DecodedServer::Extra(p, n) => {
                    if let PaqueteExtra::Voz { puerto, token, alcances } = p {
                        out.voz = Some((puerto, token, alcances));
                    }
                    n
                }
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            };
        }
        out
    }

    fn cmd(&mut self, conn: i32, texto: &str) -> Salida {
        self.mandar(conn, &PaqueteExtraCliente::Comando { texto: texto.into() }.bytes())
    }

    /// Personaje nuevo: (conexión, UserIndex, lo que mandó el servidor de voz).
    fn pj(&mut self, k: i32, nombre: &str, hola: &[u8]) -> (i32, i16, Option<(u16, u64, Alcances)>) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.9.0.{c1}"));
        self.mandar(c1, &crear_cuenta(&cuenta));
        self.w.accept(c2, &format!("10.9.0.{c2}"));
        self.mandar(c2, hola);
        self.mandar(c2, &entrar_a_la_cuenta(&cuenta));
        let s = self.mandar(c2, &crear_pj(&cuenta, nombre));
        (c2, self.w.sock_slots[&c2], s.voz)
    }

    /// ¿`a` oye a `b`, por las reglas (sin contar la distancia)?
    fn oye(&self, a: u64, b: u64) -> bool {
        let f = self.w.voz_foto();
        let de = |t| f.iter().find(|p| p.token == t).unwrap();
        let (a, b) = (de(a), de(b));
        a.puede_oir(b) && !b.mudo
    }
}

#[test]
fn cada_sesion_recibe_su_clave() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (_, _, a) = s.pj(1, "Vocero", &nuevo);
    let (_, _, b) = s.pj(2, "Oyente", &nuevo);
    let (a, b) = (a.expect("clave"), b.expect("clave"));
    assert_eq!((a.0, a.2), (PUERTO, ao_protocol::voz::ALCANCES));
    assert!(a.1 != 0 && b.1 != 0 && a.1 != b.1);
    // El cliente viejo no recibe nada y no está en la foto.
    let (_, _, v) = s.pj(3, "Antiguo", &[]);
    assert!(v.is_none());
    assert_eq!(s.w.voz_foto().len(), 2);
    assert!(s.oye(a.1, b.1) && s.oye(b.1, a.1));
}

#[test]
fn los_vivos_no_oyen_a_los_muertos_ni_a_los_gms_invisibles() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (_, ui, a) = s.pj(1, "Vocero", &nuevo);
    let (_, _, b) = s.pj(2, "Oyente", &nuevo);
    let (a, b) = (a.unwrap().1, b.unwrap().1);
    s.w.users[ui as usize].flags.muerto = 1;
    assert!(s.oye(a, b) && !s.oye(b, a));
    s.w.users[ui as usize].flags.muerto = 0;
    s.w.users[ui as usize].flags.admin_invisible = 1;
    assert!(!s.oye(b, a));
}

#[test]
fn hablar_descubre_al_oculto_como_escribir() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (c, ui, a) = s.pj(1, "Vocero", &nuevo);
    let token = a.unwrap().1;
    let ci = s.w.users[ui as usize].ch.char_index;
    s.w.users[ui as usize].flags.oculto = 1;
    s.w.users[ui as usize].counters.tiempo_oculto = 100;
    // Una clave que no es de nadie no hace nada.
    s.w.voz_hablo(token ^ 1);
    s.w.voz_hablo(0);
    assert_eq!(s.w.users[ui as usize].flags.oculto, 1);
    s.w.voz_hablo(token);
    assert_eq!(s.w.users[ui as usize].flags.oculto, 0);
    let r = s.mandar(c, &[]);
    assert!(r.invisibles.contains(&(ci, false)) && r.msgs.iter().any(|m| m == "¡Has vuelto a ser visible!"));
    // El hechizo de invisibilidad sigue: se lo oye sin verlo.
    s.w.users[ui as usize].flags.invisible = 1;
    s.w.voz_hablo(token);
    assert_eq!(s.w.users[ui as usize].flags.invisible, 1);
}

#[test]
fn cada_uno_puede_callar_a_otro() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (_, _, a) = s.pj(1, "Vocero", &nuevo);
    let (cb, _, b) = s.pj(2, "Oyente", &nuevo);
    let (a, b) = (a.unwrap().1, b.unwrap().1);
    s.cmd(cb, "VOZ CALLAR vocero");
    assert!(!s.oye(b, a) && s.oye(a, b));
    s.cmd(cb, "VOZ ESCUCHAR Vocero");
    assert!(s.oye(b, a));
}

#[test]
fn un_gm_deja_sin_voz_y_se_guarda() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (ca, _, a) = s.pj(1, "Vocero", &nuevo);
    let (cb, gm, b) = s.pj(2, "Oyente", &nuevo);
    let (a, b) = (a.unwrap().1, b.unwrap().1);
    // Un jugador común no puede.
    s.cmd(ca, "MUTEVOZ Oyente 10");
    assert!(s.oye(a, b));
    s.w.users[gm as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let r = s.cmd(cb, "MUTEVOZ Vocero 10");
    assert!(r.msgs.iter().any(|m| m.contains("Vocero quedó sin chat de voz por 10 minuto(s).")), "{:?}", r.msgs);
    assert!(!s.oye(b, a));
    // Sigue después de reiniciar el servidor.
    s.w.encender_voz(PUERTO, ao_protocol::voz::ALCANCES);
    assert!(!s.oye(b, a));
    s.cmd(cb, "MUTEVOZ Vocero 0");
    assert!(s.oye(b, a));
}

/// Un cliente de juego por TCP, sólo para quedar conectado y saber su clave de voz.
struct Cliente {
    s: tokio::net::TcpStream,
    b: Vec<u8>,
}

impl Cliente {
    async fn nuevo(addr: std::net::SocketAddr, cuenta: &str, nombre: &str) -> (Cliente, u16, u64, Alcances, i16) {
        let mut c = net::connect(addr).await.unwrap();
        c.write_all(&crear_cuenta(cuenta)).await.unwrap();
        let mut fin = Vec::new();
        tokio::time::timeout(Duration::from_secs(5), c.read_to_end(&mut fin)).await.unwrap().unwrap();
        let mut c = Cliente { s: net::connect(addr).await.unwrap(), b: Vec::new() };
        c.s.write_all(&ao_protocol::hola_cliente_nuevo()).await.unwrap();
        c.s.write_all(&entrar_a_la_cuenta(cuenta)).await.unwrap();
        c.hasta(|p, _| matches!(p, Some(ServerPacket::ShowAccount)).then_some(())).await;
        c.s.write_all(&crear_pj(cuenta, nombre)).await.unwrap();
        let (mut ci, mut voz) = (None, None);
        c.hasta(|p, e| {
            if let Some(ServerPacket::UserCharIndexInServer { char_index }) = p {
                ci = Some(*char_index);
            }
            if let Some(PaqueteExtra::Voz { puerto, token, alcances }) = e {
                voz = Some((*puerto, *token, *alcances));
            }
            (ci.is_some() && voz.is_some()).then_some(())
        })
        .await;
        let (p, t, a) = voz.unwrap();
        (c, p, t, a, ci.unwrap())
    }

    async fn hasta<T>(&mut self, mut f: impl FnMut(Option<&ServerPacket>, Option<&PaqueteExtra>) -> Option<T>) -> T {
        let fin = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            loop {
                let (r, n) = match decode_server(&self.b) {
                    DecodedServer::Packet(p, n) => (f(Some(&p), None), n),
                    DecodedServer::Extra(p, n) => (f(None, Some(&p)), n),
                    DecodedServer::Incomplete => break,
                    otro => panic!("{otro:?}"),
                };
                self.b.drain(..n);
                if let Some(r) = r {
                    return r;
                }
            }
            let mut t = [0u8; 8192];
            let n = tokio::time::timeout_at(fin, self.s.read(&mut t)).await.expect("no llegó").unwrap();
            assert!(n > 0, "el servidor cortó");
            self.b.extend_from_slice(&t[..n]);
        }
    }
}

async fn esperar(que: &str, mut f: impl FnMut() -> bool) {
    for _ in 0..400 {
        if f() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("no pasó: {que}");
}

fn energia(s: &Simulado) -> f32 {
    std::mem::take(&mut *s.sono.lock().unwrap()).iter().map(|v| v * v).sum()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 3)]
async fn dos_clientes_se_oyen_por_la_red() {
    let (cfg, save) = config();
    let world = ao_server::build_world(&cfg).unwrap();
    let listener = net::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let udp = tokio::net::UdpSocket::bind(addr).await.unwrap();
    let handle = net::start_con_voz(world, listener, Timers::default(), None, None, Some((udp, cfg.voz.clone()))).unwrap();

    let (ta, tb) = tokio::join!(Cliente::nuevo(addr, "vozuno", "Vocero"), Cliente::nuevo(addr, "vozdos", "Oyente"));
    let ((_ca, puerto, clave_a, alcances, ci_a), (_cb, _, clave_b, _, _)) = (ta, tb);
    assert_eq!(puerto, addr.port());

    let tono: Vec<f32> = (0..48_000)
        .map(|i| {
            let t = i as f32 / 48_000.0 * std::f32::consts::TAU;
            0.2 * (t * 150.0).sin() + 0.1 * (t * 450.0).sin() + 0.05 * (t * 1200.0).sin()
        })
        .collect();
    let motor = || {
        let s = Simulado { mic: Arc::new(tono.clone()), ..Default::default() };
        let s2 = s.clone();
        (Motor::nuevo(move || Box::new(s2)).unwrap(), s)
    };
    let ((a, _), (b, sono_b)) = (motor(), motor());
    a.mandar(Orden::Ajustar(ao_voz::Ajustes { quitar_ruido: false, ..Default::default() }));
    for (m, token) in [(&a, clave_a), (&b, clave_b)] {
        m.mandar(Orden::Conectar { servidor: addr, token, alcances });
    }
    esperar("conectados", || a.estado().conectado && b.estado().conectado).await;

    a.mandar(Orden::Hablar(Some(modo::HABLAR)));
    esperar("B oye a A", || b.estado().hablan.iter().any(|h| h.char_index == ci_a && h.modo == modo::HABLAR)).await;
    energia(&sono_b);
    tokio::time::sleep(Duration::from_millis(600)).await;
    let e = energia(&sono_b);
    assert!(e > 50.0, "sonó: {e}");
    assert!(a.estado().hablan.is_empty(), "uno no se oye a sí mismo");

    a.mandar(Orden::Hablar(None));
    esperar("A se calló", || b.estado().hablan.is_empty()).await;

    // El que no quiere escuchar no recibe nada.
    b.mandar(Orden::Ajustar(ao_voz::Ajustes { escuchar: false, ..Default::default() }));
    tokio::time::sleep(Duration::from_millis(200)).await;
    a.mandar(Orden::Hablar(Some(modo::GRITAR)));
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(b.estado().hablan.is_empty());

    drop((a, b));
    drop(handle);
    let _ = std::fs::remove_dir_all(&save);
}

/// D-534: el motor del cliente con lo que manda el servidor por el canal del clan: suena parejo en los
/// dos oídos, aunque no se sepa dónde está el que habla, y se sabe quién es.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn el_canal_del_clan_suena_y_dice_quien_es() {
    use ao_protocol::voz::{Cuadro, DelCliente, DelServidor};
    let srv = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let s = Simulado::default();
    let s2 = s.clone();
    let m = Motor::nuevo(move || Box::new(s2)).unwrap();
    m.mandar(Orden::Ajustar(ao_voz::Ajustes { escuchar: false, ..Default::default() }));
    m.mandar(Orden::Conectar { servidor: srv.local_addr().unwrap(), token: 9, alcances: ao_protocol::voz::ALCANCES });
    let mut b = [0u8; 512];
    let (n, de) = tokio::time::timeout(Duration::from_secs(5), srv.recv_from(&mut b)).await.unwrap().unwrap();
    let Some(DelCliente::Hola { token: 9, eco, escucha: false, canales: true, .. }) = DelCliente::leer(&b[..n]) else {
        panic!("esperaba el saludo")
    };
    srv.send_to(&DelServidor::Listo { eco, prueba: 1 }.escribir(), de).await.unwrap();
    let mut cod = ao_voz::codec::Codificador::nuevo().unwrap();
    let mut q = [0f32; ao_voz::codec::CUADRO];
    for i in 0..25u16 {
        for (k, v) in q.iter_mut().enumerate() {
            *v = 0.3 * ((i as usize * ao_voz::codec::CUADRO + k) as f32 / 48_000.0 * 300.0 * std::f32::consts::TAU).sin();
        }
        let audio = cod.codificar(&q).unwrap();
        let cuadro = Cuadro { sec: i, modo: modo::CLAN, fin: i == 24, audio: &audio };
        srv.send_to(&DelServidor::Canal { char_index: 77, nombre: "Lejana", cuadro }.escribir(), de).await.unwrap();
        tokio::time::sleep(Duration::from_millis(20)).await;
        if i == 15 {
            let h = m.estado().hablan;
            assert!(matches!(&h[..], [h] if h.char_index == 77 && h.modo == modo::CLAN && &*h.nombre == "Lejana"), "{h:?}");
        }
    }
    let sono = s.sono.lock().unwrap().clone();
    let oido = |k: usize| sono.iter().skip(k).step_by(2).map(|v| v * v).sum::<f32>();
    assert!(oido(0) > 20.0 && (oido(0) - oido(1)).abs() < 0.01, "{} {}", oido(0), oido(1));
}

/// El canal es el del clan y el grupo de verdad del personaje.
#[test]
fn la_foto_lleva_el_clan_y_el_grupo() {
    let mut s = Srv::nuevo();
    let nuevo = ao_protocol::hola_cliente_nuevo();
    let (_, ua, a) = s.pj(1, "Vocero", &nuevo);
    let (_, ub, b) = s.pj(2, "Oyente", &nuevo);
    let (a, b) = (a.unwrap().1, b.unwrap().1);
    let comparte = |s: &Srv, m| {
        let f = s.w.voz_foto();
        let de = |t| f.iter().find(|p| p.token == t).unwrap();
        de(a).comparte_canal(de(b), m)
    };
    assert!(!comparte(&s, modo::CLAN) && !comparte(&s, modo::GRUPO));
    s.w.users[ua as usize].guild_index = 3;
    s.w.users[ub as usize].guild_index = 3;
    assert!(comparte(&s, modo::CLAN) && !comparte(&s, modo::GRUPO) && !comparte(&s, modo::HABLAR));
    s.w.users[ub as usize].guild_index = 4;
    s.w.users[ua as usize].party_index = 1;
    s.w.users[ub as usize].party_index = 1;
    assert!(!comparte(&s, modo::CLAN) && comparte(&s, modo::GRUPO));
    assert_eq!(s.w.voz_foto()[0].nombre, "Vocero");
}
