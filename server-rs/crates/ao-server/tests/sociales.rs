//! Chat global y de facción (D-175), transferir oro (D-176), correo (D-177), retos (D-178) y
//! subastas (D-179), sobre los datos reales con `datos-editados/` encima y con el cliente nuevo
//! de verdad: saludo versión 3 y `PaqueteExtraCliente` por el socket.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_protocol::extra::accion_correo;
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-sociales-datos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dst);
        fn enlazar(src: &Path, dst: &Path, reemplazar: bool) {
            std::fs::create_dir_all(dst).unwrap();
            for e in std::fs::read_dir(src).unwrap() {
                let e = e.unwrap();
                let nombre = e.file_name();
                let n = nombre.to_string_lossy().to_string();
                if !reemplazar && n == "Codigo" {
                    continue;
                }
                let p = e.path();
                if p.is_dir() {
                    let destino = std::fs::read_dir(dst)
                        .unwrap()
                        .filter_map(|x| x.ok())
                        .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
                        .map(|x| x.path())
                        .unwrap_or_else(|| dst.join(&nombre));
                    enlazar(&p, &destino, reemplazar);
                } else {
                    if reemplazar {
                        for x in std::fs::read_dir(dst).unwrap().filter_map(|x| x.ok()) {
                            if x.file_name().to_string_lossy().eq_ignore_ascii_case(&n) {
                                std::fs::remove_file(x.path()).unwrap();
                            }
                        }
                    }
                    std::os::unix::fs::symlink(&p, dst.join(&nombre)).unwrap();
                }
            }
        }
        enlazar(&raiz().join("Servidor"), &dst, false);
        enlazar(&raiz().join("datos-editados"), &dst, true);
        dst
    })
}

struct Srv {
    w: World,
    save: PathBuf,
    reloj: Arc<AtomicU32>,
    /// Bytes recibidos por cada conexión que todavía no se miraron.
    pend: std::collections::HashMap<i32, Vec<u8>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// (consola, texto) de cada `ConsoleMsg`.
    consolas: Vec<(u8, String)>,
    extras: Vec<PaqueteExtra>,
    show_correo: bool,
    /// Lo que se ve sobre las cabezas.
    dialogos: Vec<String>,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-sociales-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        Srv { w, save, reloj, pend: Default::default() }
    }

    fn pasar_ms(&self, ms: u32) {
        self.reloj.fetch_add(ms, Ordering::SeqCst);
    }

    fn drain(&mut self, conn: i32) -> Salida {
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => self.pend.entry(k).or_default().extend(b),
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        let b = self.pend.remove(&conn).unwrap_or_default();
        let mut i = 0;
        while i < b.len() {
            match decode_server(&b[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, console, .. } => {
                            out.consolas.push((console, chat.clone()));
                            out.msgs.push(chat);
                        }
                        ServerPacket::ShowCorreo => out.show_correo = true,
                        ServerPacket::ChatOverHead { chat, .. } => out.dialogos.push(chat),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(p, n) => {
                    out.extras.push(p);
                    i += n;
                }
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            }
        }
        out
    }

    /// Corta la conexión y saca al personaje enseguida (sin los segundos de `/SALIR`).
    fn salir(&mut self, conn: i32) {
        let ui = self.w.sock_slots[&conn];
        self.w.closed(conn);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain(conn);
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    fn extra(&mut self, conn: i32, p: &PaqueteExtraCliente) -> Salida {
        self.w.data(conn, &p.bytes());
        self.drain(conn)
    }

    fn cmd(&mut self, conn: i32, texto: &str) -> Salida {
        self.extra(conn, &PaqueteExtraCliente::Comando { texto: texto.into() })
    }

    /// Personaje nuevo nivel 20 en la conexión `2 * k`, con el cliente nuevo (`nuevo`) o el viejo.
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.9.0.{c1}"));
        self.drain(c1);
        self.enviar(
            c1,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        self.w.accept(c2, &format!("10.9.0.{c2}"));
        self.drain(c2);
        if nuevo {
            self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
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
            },
        );
        let ui = self.w.sock_slots[&c2];
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 20;
        self.drain(c2);
        (c2, ui)
    }

    /// Vuelve a entrar con un personaje ya creado (cuenta `ctaK`).
    fn reentrar(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let c = 100 + k;
        self.w.accept(c, &format!("10.9.1.{k}"));
        self.drain(c);
        self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.w.data(c, &{
            let mut q = ByteQueue::with_capacity(usize::MAX);
            ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta }.encode(&mut q).unwrap();
            q.as_slice().to_vec()
        });
        let ui = self.w.sock_slots[&c];
        (c, ui)
    }

    /// Un NPC activo de tipo `tipo` en el mapa del usuario; lo pone a su lado y lo selecciona.
    fn npc_al_lado(&mut self, ui: i16, tipo: i32) -> i16 {
        let n = (1..self.w.npcs.len())
            .find(|&i| self.w.npcs[i].flags.npc_active && self.w.npcs[i].npc_type == tipo)
            .unwrap_or_else(|| panic!("no hay NPC de tipo {tipo}")) as i16;
        let p = self.w.users[ui as usize].pos;
        self.w.npcs[n as usize].pos = ao_data::maps::WorldPos { map: p.map, x: p.x + 1, y: p.y };
        self.w.users[ui as usize].flags.target_npc = n;
        n
    }
}

/// Un objeto común que se puede mandar y subastar (no de newbie, se cae al morir).
fn obj_comun(w: &World) -> i16 {
    (1..500)
        .find(|&i| {
            w.obj(i).map(|o| o.newbie != 1 && !o.name.is_empty() && o.obj_type == 1).unwrap_or(false)
                && w.item_se_cae(i).unwrap_or(false)
        })
        .expect("sin objeto común")
}

fn compat_todo() -> &'static str {
    "chat_global = true\ntransferir_oro = true\ncorreo = true\nretos = true\nsubastas = true\narenas_duelo = true"
}

/// D-648: el prefijo ';' del cliente (`Talk` 3) sigue las reglas del chat global.
#[test]
fn punto_y_coma_sigue_las_reglas_del_global() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, _) = s.pj(2, "Dos", false);
    let (cg, g) = s.pj(3, "Tres", true);
    s.w.users[g as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let dice = |s: &mut Srv, t: &str| {
        s.drain(cb);
        let m = s.enviar(ca, &ClientPacket::Talk { chat: t.into(), talk_mode: 3 });
        (m, s.drain(cb))
    };
    let (_, d) = dice(&mut s, "hola~255~0~0");
    assert!(d.consolas.contains(&(3, "[Global] Uno: hola25500".into())), "{d:?}");
    let (m, d) = dice(&mut s, "otra");
    assert!(m.dice("Esperá 10 segundo") && d.msgs.is_empty(), "{m:?} {d:?}");
    s.pasar_ms(20_000);
    s.w.users[a as usize].stats.elv = 2;
    let (m, d) = dice(&mut s, "soy nuevo");
    assert!(m.dice("Tenés que ser nivel 5") && d.msgs.is_empty(), "{m:?} {d:?}");
    s.w.users[a as usize].stats.elv = 20;
    s.cmd(cg, "MUTEGLOBAL Uno 5");
    let (m, d) = dice(&mut s, "me callaron");
    assert!(m.dice("te silenciaron del chat global") && d.msgs.is_empty(), "{m:?} {d:?}");
}

/// D-648: el grito lo leen todos los del mapa: los que lo ven, sobre la cabeza; los demás, en la consola.
#[test]
fn gritar_se_lee_en_el_mapa() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, _) = s.pj(2, "Dos", true);
    let (cc, c) = s.pj(3, "Tres", true);
    let (cd, d) = s.pj(4, "Cuatro", true);
    let p = s.w.users[a as usize].pos;
    assert_ne!(p.map, a, "si no, la prueba no dice nada");
    let lejos = (10..=90)
        .flat_map(|y| (10..=90).map(move |x| (x, y)))
        .find(|&(x, y)| ((x - p.x).abs() > 30 || (y - p.y).abs() > 30) && s.w.legal_pos(p.map, x, y, false, true).unwrap())
        .unwrap();
    s.w.warp_user_char(c, p.map, lejos.0, lejos.1, false).unwrap();
    s.w.warp_user_char(d, 1, 50, 50, false).unwrap();
    for x in [ca, cb, cc, cd] {
        s.drain(x);
    }
    let m = s.enviar(ca, &ClientPacket::Talk { chat: "a mí".into(), talk_mode: 2 });
    assert_eq!((m.dialogos, m.msgs.len()), (vec!["a mí".to_string()], 0));
    assert_eq!(s.drain(cb).dialogos, ["a mí"]);
    let m = s.drain(cc);
    assert!(m.dice("[Uno] grita: a mí") && m.dialogos.is_empty(), "{m:?}");
    let m = s.drain(cd);
    assert!(m.msgs.is_empty() && m.dialogos.is_empty(), "{m:?}");
    // Enseguida, o silenciado por un GM, sólo lo ven los que están cerca.
    let grita = |s: &mut Srv, t: &str| {
        s.enviar(ca, &ClientPacket::Talk { chat: t.into(), talk_mode: 2 });
        (s.drain(cb).dialogos, s.drain(cc).msgs.len())
    };
    assert_eq!(grita(&mut s, "otra"), (vec!["otra".to_string()], 0));
    s.pasar_ms(4_000);
    assert_eq!(grita(&mut s, "va"), (vec!["va".to_string()], 1));
    s.pasar_ms(4_000);
    s.w.users[d as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.cmd(cd, "MUTEGLOBAL Uno 5");
    assert_eq!(grita(&mut s, "callado"), (vec!["callado".to_string()], 0));
}

/// D-648: el que va a la cárcel en medio de un reto lo pierde y no sale de la cárcel cuando el reto termina.
#[test]
fn a_la_carcel_en_medio_de_un_reto() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    for ui in [a, b] {
        s.w.users[ui as usize].stats.gld = 1000;
    }
    s.cmd(ca, "RETAR Dos 300");
    s.cmd(cb, "RETAR Uno");
    assert!(s.w.sociales.reto.is_some());
    s.w.encarcelar(b, 5, "Gm").unwrap();
    assert!(s.w.sociales.reto.is_none());
    assert_eq!((s.w.users[a as usize].stats.gld, s.w.users[b as usize].stats.gld), (1300, 700));
    assert_eq!(vb6compat::ini::get_var(&s.w.paths.charfile("Dos"), "STATS", "GLD"), "700");
    let carcel = s.w.users[b as usize].pos.map;
    assert_ne!(carcel, 34);
    s.enviar(cb, &ClientPacket::SinDuelo);
    let u = &s.w.users[b as usize];
    assert_eq!((u.pos.map, u.flags.en_duelo, u.counters.pena), (carcel, 0, 5));
}

#[test]
fn chat_global_y_de_faccion() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", false);
    let (cc, c) = s.pj(3, "Tres", true);
    // A todos, en la consola "Global" (3); también al cliente viejo.
    s.cmd(ca, "GLOBAL hola a todos");
    let m = s.drain(cb);
    assert!(m.consolas.contains(&(3, "[Global] Uno: hola a todos".into())), "{m:?}");
    // Anti-spam: 10 segundos entre mensajes y no repetir.
    let m = s.cmd(ca, "GLOBAL otra vez");
    assert!(m.dice("Esperá 10 segundo"), "{m:?}");
    s.pasar_ms(10_000);
    let m = s.cmd(ca, "GLOBAL hola a todos");
    assert!(m.dice("No repitas"), "{m:?}");
    let m = s.cmd(ca, "GLOBAL otra cosa");
    assert!(m.dice("[Global] Uno: otra cosa"), "{m:?}");
    // Nivel mínimo.
    s.w.users[c as usize].stats.elv = 2;
    let m = s.cmd(cc, "GLOBAL soy nuevo");
    assert!(m.dice("Tenés que ser nivel 5"), "{m:?}");
    // Mute de GM.
    s.w.users[c as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let m = s.cmd(cc, "MUTEGLOBAL Uno 5");
    assert!(m.dice("Uno quedó silenciado del chat global por 5 minuto(s)."), "{m:?}");
    s.pasar_ms(20_000);
    let m = s.cmd(ca, "GLOBAL me callaron");
    assert!(m.dice("te silenciaron del chat global por 5 minuto(s) más"), "{m:?}");
    s.cmd(cc, "MUTEGLOBAL Uno 0");
    let m = s.cmd(ca, "GLOBAL volví");
    assert!(m.dice("[Global] Uno: volví"), "{m:?}");
    // D-607: el aviso de un GM les llega a todos con su nombre; un jugador no puede.
    s.drain(cb);
    s.cmd(cc, "AVISO El torneo empieza en 10 minutos");
    let m = s.drain(cb);
    assert!(m.dice("[GM] Tres: El torneo empieza en 10 minutos"), "{m:?}");
    let m = s.cmd(ca, "AVISO soy GM");
    assert!(m.dice("Sólo un GM") && !s.drain(cb).dice("soy GM"), "{m:?}");
    // Un usuario común no puede silenciar.
    let m = s.cmd(ca, "MUTEGLOBAL Tres 5");
    assert!(m.dice("Comando desconocido."), "{m:?}");
    // /ACTIVARGLOBAL lo apaga para los jugadores (no para los GMs).
    s.cmd(cc, "ACTIVARGLOBAL");
    s.pasar_ms(20_000);
    let m = s.cmd(ca, "GLOBAL apagado?");
    assert!(m.dice("desactivado por los administradores"), "{m:?}");
    s.cmd(cc, "ACTIVARGLOBAL");
    s.drain(cb);

    // /FMSG: sólo a los del mismo ejército.
    let m = s.cmd(ca, "FMSG hola");
    assert!(m.dice("El chat de facción es para los alistados"), "{m:?}");
    // C-239: sin clan ni grupo se avisa que no lo leyó nadie.
    let m = s.enviar(ca, &ClientPacket::GuildMessage { chat: "hola".into() });
    assert!(m.dice("No pertenecés a ningún clan"), "{m:?}");
    let m = s.enviar(ca, &ClientPacket::PartyMessage { chat: "hola".into() });
    assert!(m.dice("No estás en ningún grupo"), "{m:?}");
    s.w.users[a as usize].faccion.armada_real = 1;
    s.w.users[b as usize].faccion.fuerzas_caos = 1;
    s.w.users[c as usize].faccion.armada_real = 1;
    s.cmd(ca, "FMSG a formar");
    assert!(s.drain(cc).consolas.contains(&(3, "[Armada Real] Uno: a formar".into())));
    assert!(!s.drain(cb).dice("a formar"));
    // Al grupo: lo leen los dos que están en él y el tercero no.
    for ui in [a, c] {
        s.w.users[ui as usize].stats.user_skills[ao_data::consts::skill::LIDERAZGO as usize - 1] = 100;
        s.w.users[ui as usize].stats.elv = 30;
    }
    s.w.users[c as usize].flags.privilegios = ao_data::consts::player_type::USER;
    s.w.crear_party(a).unwrap();
    s.w.users[c as usize].flags.target_user = a;
    s.w.solicitar_ingreso_a_party(c).unwrap();
    s.w.handle_party_accept_member(a, "Tres").unwrap();
    assert_eq!(s.w.users[c as usize].party_index, s.w.users[a as usize].party_index);
    s.drain(cb);
    let m = s.enviar(ca, &ClientPacket::PartyMessage { chat: "yo voy adelante".into() });
    assert!(m.dice("[Uno] yo voy adelante"), "{m:?}");
    assert!(s.drain(cc).dice("[Uno] yo voy adelante"));
    assert!(!s.drain(cb).dice("yo voy adelante"));
}

#[test]
fn sin_la_opcion_o_con_el_cliente_viejo() {
    let mut s = Srv::nuevo("chat_global = false\ntransferir_oro = false\ncorreo = false\nretos = false\nsubastas = false");
    let (ca, _) = s.pj(1, "Uno", true);
    for c in ["GLOBAL hola", "FMSG hola", "TRANSFERIR Dos 10", "RETAR Dos", "OFERTAR 10", "SUBASTAR 1 1 10"] {
        let m = s.cmd(ca, c);
        assert!(m.dice("no está habilitado"), "{c}: {m:?}");
    }
    // El cliente viejo no puede mandar paquetes extra: se lo desconecta como a un ID desconocido.
    let (cb, b) = s.pj(2, "Dos", false);
    s.w.data(cb, &PaqueteExtraCliente::Comando { texto: "GLOBAL hola".into() }.bytes());
    s.drain(cb);
    assert!(!s.w.users[b as usize].flags.user_logged);
    // El cliente nuevo de versión 2 tampoco.
    let (cc, c) = s.pj(3, "Tres", true);
    s.w.users[c as usize].cliente_nuevo_version = 2;
    s.w.data(cc, &PaqueteExtraCliente::Comando { texto: "GLOBAL hola".into() }.bytes());
    s.drain(cc);
    assert!(!s.w.users[c as usize].flags.user_logged);
}

#[test]
fn transferir_oro_conectado_y_desconectado() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    s.w.users[a as usize].stats.banco = 10_000;
    let m = s.cmd(ca, "TRANSFERIR Dos 1000");
    assert!(m.dice("Tenés que hacer clic en un banquero"), "{m:?}");
    s.npc_al_lado(a, 4);
    let m = s.cmd(ca, "TRANSFERIR Nadie 1000");
    assert!(m.dice("El personaje no existe."), "{m:?}");
    let m = s.cmd(ca, "TRANSFERIR Uno 1000");
    assert!(m.dice("No podés transferirte"), "{m:?}");
    let m = s.cmd(ca, "TRANSFERIR Dos 20000");
    assert!(m.dice("No tenés suficientes monedas"), "{m:?}");
    let antes = s.w.users[b as usize].stats.banco;
    let m = s.cmd(ca, "TRANSFERIR Dos 1000");
    assert!(m.dice("¡Transferiste 1000 monedas de oro a Dos! Te quedan 9000"), "{m:?}");
    assert_eq!(s.w.users[b as usize].stats.banco, antes + 1000);
    assert!(s.drain(cb).dice("¡Uno transfirió 1000 monedas de oro"));
    // Desconectado: va al charfile.
    s.salir(cb);
    let m = s.cmd(ca, "TRANSFERIR dos 500");
    assert!(m.dice("Te quedan 8500"), "{m:?}");
    let chr = s.w.paths.charfile("Dos");
    assert_eq!(vb6compat::ini::get_var(&chr, "STATS", "BANCO"), (antes + 1500).to_string());
    let log = std::fs::read_to_string(s.save.join("logs/Transferencias.log")).unwrap();
    assert!(log.contains("Uno -> Dos (conectado): 1000") && log.contains("Uno -> dos (desconectado): 500"), "{log}");
    // Y le llegó una carta del banco por cada una.
    let (_, b) = s.reentrar(2, "Dos");
    assert_eq!(s.w.users[b as usize].stats.banco, antes + 1500);
    assert_eq!(s.w.correo_leer("Dos").iter().filter(|c| c.emisor == "Banco").count(), 2);
    // D-645: muchas transferencias no le llenan la casilla.
    for _ in 0..45 {
        s.cmd(ca, "TRANSFERIR dos 1");
    }
    assert_eq!(s.w.correo_leer("Dos").len(), 5);
}

/// D-645: con la casilla llena, lo que el sistema manda con un objeto u oro entra igual (antes se perdía).
#[test]
fn el_correo_del_sistema_no_pierde_lo_que_trae() {
    let mut s = Srv::nuevo(compat_todo());
    let (_, a) = s.pj(1, "Uno", true);
    let oi = obj_comun(&s.w);
    let lleva = |s: &Srv| s.w.users[a as usize].invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount).sum::<i16>();
    let antes = lleva(&s);
    for i in 0..60 {
        assert!(s.w.correo_sistema("Uno", "Subastador", "Ganaste.", Some(ao_game::inv::Obj { obj_index: oi, amount: 1 }), i));
    }
    let hay = s.w.correo_leer("Uno");
    assert_eq!((hay.len(), hay.iter().map(|c| c.cant).sum::<i16>()), (60, 60));
    // Al retirar queda guardado en el momento: si el servidor se corta, no se pierde ni se duplica.
    s.npc_al_lado(a, 4);
    let c = s.w.users[a as usize].conn_id;
    s.cmd(c, "CORREO");
    let gld = s.w.users[a as usize].stats.gld;
    s.extra(c, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::RETIRAR, indice: 60 });
    assert_eq!((lleva(&s), s.w.users[a as usize].stats.gld), (antes + 1, gld + 59));
    assert!(!s.w.correo_leer("Uno")[59].tiene_adjuntos());
    assert_eq!(vb6compat::ini::get_var(&s.w.paths.charfile("Uno"), "STATS", "GLD"), (gld + 59).to_string());
}

/// D-645: lo ofrecido no se puede cambiar por otra cosa antes de aceptar.
#[test]
fn en_el_comercio_se_entrega_lo_que_se_ofrecio() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    for (x, y) in [(a, b), (b, a)] {
        let nick = s.w.users[y as usize].name.clone();
        let u = &mut s.w.users[x as usize];
        (u.com_usu.dest_usu, u.com_usu.dest_nick, u.flags.comerciando) = (y, nick, true);
        u.invent.object.fill(Default::default());
    }
    let oi = obj_comun(&s.w);
    s.w.users[a as usize].invent.object[4] = ao_game::user::UserObj { obj_index: oi, amount: 1, ..Default::default() };
    s.w.users[b as usize].stats.gld = 5_000;
    let oro = s.w.users[b as usize].invent.flag_oro();
    s.enviar(ca, &ClientPacket::UserCommerceOffer { slot: 5, amount: 1 });
    s.enviar(cb, &ClientPacket::UserCommerceOffer { slot: oro, amount: 5_000 });
    s.enviar(cb, &ClientPacket::UserCommerceOk);
    // En la casilla queda otra cosa.
    s.w.users[a as usize].invent.object[4].obj_index = 38;
    let gld = s.w.users[a as usize].stats.gld;
    let m = s.enviar(ca, &ClientPacket::UserCommerceOk);
    assert_eq!((s.w.users[b as usize].stats.gld, s.w.users[a as usize].stats.gld), (5_000, gld), "{m:?}");
    assert_eq!(s.w.users[a as usize].invent.object[4].obj_index, 38);
    assert!(s.drain(cb).dice("ya no tiene lo que ofreció"));
    assert_eq!(s.w.users[b as usize].com_usu, Default::default());

    // Con lo ofrecido en su lugar se hace, y los dos quedan guardados en el momento.
    for (x, y) in [(a, b), (b, a)] {
        let nick = s.w.users[y as usize].name.clone();
        let u = &mut s.w.users[x as usize];
        (u.com_usu.dest_usu, u.com_usu.dest_nick, u.flags.comerciando) = (y, nick, true);
    }
    s.w.users[a as usize].invent.object[4].obj_index = oi;
    s.enviar(ca, &ClientPacket::UserCommerceOffer { slot: 5, amount: 1 });
    s.enviar(cb, &ClientPacket::UserCommerceOffer { slot: oro, amount: 5_000 });
    s.enviar(cb, &ClientPacket::UserCommerceOk);
    s.enviar(ca, &ClientPacket::UserCommerceOk);
    assert_eq!((s.w.users[a as usize].stats.gld, s.w.users[b as usize].stats.gld), (gld + 5_000, 0));
    for (n, oro) in [("Uno", gld + 5_000), ("Dos", 0)] {
        assert_eq!(vb6compat::ini::get_var(&s.w.paths.charfile(n), "STATS", "GLD"), oro.to_string(), "{n}");
    }
}

/// D-645: la pregunta de amistad abre una ventana; repetirla trababa el teclado del otro.
#[test]
fn no_se_insiste_con_los_pedidos_de_amistad() {
    let mut s = Srv::nuevo("amigos = true");
    let (ca, _) = s.pj(1, "Uno", true);
    let (cb, _) = s.pj(2, "Dos", true);
    let (cc, _) = s.pj(3, "Tres", true);
    let pregunta = |o: &Salida| o.extras.iter().any(|e| matches!(e, PaqueteExtra::PreguntaServidor { .. }));
    s.cmd(ca, "ADDAMIGO Dos");
    assert!(pregunta(&s.drain(cb)));
    s.cmd(cb, "DELAMIGO Uno");
    s.drain(cb);
    for _ in 0..5 {
        assert!(s.cmd(ca, "ADDAMIGO Dos").dice("Ya le preguntaste a Dos"));
        assert!(!pregunta(&s.drain(cb)));
    }
    assert!(s.cmd(ca, "ADDAMIGO Tres").dice("Esperá unos segundos"));
    s.pasar_ms(11_000);
    s.cmd(ca, "ADDAMIGO Tres");
    assert!(pregunta(&s.drain(cc)));
    s.pasar_ms(120_000);
    s.cmd(ca, "ADDAMIGO Dos");
    assert!(pregunta(&s.drain(cb)));
}

/// D-661: los buzones de las ciudades estaban en los mapas y no en `obj.dat`: se veían como un "0" y no hacían nada.
#[test]
fn los_buzones_de_las_ciudades_abren_el_correo() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    // Ullathorpe, Nix, Banderbill, Lindos, Arghâl, Orac, Suramei, Illiandor, Rinkel, Tiama y Nueva Esperanza.
    for (map, x, y) in [(1, 48, 70), (34, 23, 72), (59, 38, 18), (59, 53, 46), (62, 70, 37), (151, 28, 74), (180, 42, 68), (184, 39, 44), (194, 53, 53), (20, 79, 58), (218, 48, 35), (111, 88, 84)] {
        let cerca = (y - 2..=y + 2).flat_map(|b| (x - 2..=x + 2).map(move |a| (a, b))).filter(|&(a, b): &(i16, i16)| (a - x).abs() + (b - y).abs() <= 2).find(|&(a, b)| s.w.legal_pos(map, a, b, false, true).unwrap());
        let (px, py) = cerca.unwrap_or_else(|| panic!("no se llega al buzón de {map} ({x}, {y})"));
        s.w.warp_user_char(a, map, px, py, false).unwrap();
        s.drain(ca);
        let m = s.enviar(ca, &ClientPacket::DoubleClick { x: x as u8, y: y as u8 });
        assert!(m.show_correo, "{map} ({x}, {y}): {m:?}");
        let m = s.cmd(ca, "CORREO");
        assert!(m.show_correo, "{map} ({x}, {y}): {m:?}");
    }
}

#[test]
fn correo_con_objeto_y_oro_aunque_no_este() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, _b) = s.pj(2, "Dos", true);
    s.salir(cb);
    // Sin estar en un buzón no se manda.
    let enviar = |slot, cant, oro| PaqueteExtraCliente::CorreoEnviar { destino: "Dos".into(), mensaje: "Tomá, para vos".into(), slot, cantidad: cant, oro };
    let m = s.extra(ca, &enviar(0, 0, 0));
    assert!(m.dice("Tenés que estar al lado de un buzón o frente a un banquero"), "{m:?}");
    // Lejos del banquero, /CORREO sólo dice cuántas cartas hay.
    let m = s.cmd(ca, "CORREO");
    assert!(m.dice("clic en un banquero") && !m.show_correo, "{m:?}");
    // Frente a un banquero abre la bandeja.
    s.npc_al_lado(a, 4);
    let m = s.cmd(ca, "CORREO");
    assert!(m.show_correo);
    assert_eq!(m.extras.first(), Some(&PaqueteExtra::CorreoBandeja { cartas: vec![] }));
    // Sin oro para el envío (1750).
    s.w.users[a as usize].stats.gld = 1000;
    let m = s.extra(ca, &enviar(0, 0, 0));
    assert!(m.dice("cuesta 1750 monedas"), "{m:?}");
    s.w.users[a as usize].stats.gld = 10_000;
    // Con el primer objeto del inventario (las pociones del personaje nuevo) y 500 de oro.
    let slot = (1..=25u8).find(|&i| {
        let o = s.w.users[a as usize].invent.slot(i as i32).unwrap();
        o.obj_index > 0 && o.amount >= 2 && s.w.item_se_cae(o.obj_index).unwrap() && s.w.obj(o.obj_index).unwrap().newbie != 1
    });
    let (slot, oi, antes) = match slot {
        Some(i) => {
            let o = *s.w.users[a as usize].invent.slot(i as i32).unwrap();
            (i, o.obj_index, o.amount)
        }
        None => {
            // Si no trae nada que se pueda mandar, se le da algo de comer.
            let oi = obj_comun(&s.w);
            assert!(s.w.meter_item_en_inventario(a, ao_game::inv::Obj { obj_index: oi, amount: 5 }));
            let i = (1..=25u8).find(|&i| s.w.users[a as usize].invent.slot(i as i32).unwrap().obj_index == oi).unwrap();
            (i, oi, s.w.users[a as usize].invent.slot(i as i32).unwrap().amount)
        }
    };
    let m = s.extra(ca, &enviar(slot, 2, 500));
    assert!(m.dice("El mensaje fue enviado correctamente."), "{m:?}");
    assert_eq!(s.w.users[a as usize].stats.gld, 10_000 - 1750 - 500);
    assert_eq!(s.w.users[a as usize].invent.slot(slot as i32).unwrap().amount, antes - 2);
    let c = s.w.correo_leer("Dos");
    assert_eq!(c.len(), 1);
    assert_eq!((c[0].emisor.as_str(), c[0].obj, c[0].cant, c[0].oro, c[0].leida), ("Uno", oi, 2, 500, false));
    // Al entrar se avisa.
    let (cb, b) = s.reentrar(2, "Dos");
    let m = s.drain(cb);
    assert!(m.dice("Tenés 1 carta(s) sin leer"), "{m:?}");
    assert!(m.extras.contains(&PaqueteExtra::CorreoAviso { no_leidas: 1 }), "{m:?}");
    // Leer, no se puede borrar con adjuntos, retirar y borrar.
    let pos = s.w.users[b as usize].pos;
    s.w.correo_abrir(b, pos);
    let m = s.drain(cb);
    match m.extras.iter().find(|e| matches!(e, PaqueteExtra::CorreoBandeja { .. })) {
        Some(PaqueteExtra::CorreoBandeja { cartas }) => {
            assert_eq!(cartas.len(), 1);
            assert_eq!((cartas[0].texto.as_str(), cartas[0].cantidad, cartas[0].oro), ("Tomá, para vos", 2, 500));
            assert!(!cartas[0].obj_nombre.is_empty());
        }
        _ => panic!("{m:?}"),
    }
    let m = s.extra(cb, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::LEER, indice: 1 });
    assert!(m.extras.contains(&PaqueteExtra::CorreoAviso { no_leidas: 0 }), "{m:?}");
    let m = s.extra(cb, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::BORRAR, indice: 1 });
    assert!(m.dice("Retirá primero"), "{m:?}");
    let oro = s.w.users[b as usize].stats.gld;
    let m = s.extra(cb, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::RETIRAR, indice: 1 });
    assert!(m.dice("Retiraste 500 monedas de oro."), "{m:?}");
    assert_eq!(s.w.users[b as usize].stats.gld, oro + 500);
    assert!(s.w.tiene_objetos(oi, 2, b));
    let m = s.extra(cb, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::BORRAR, indice: 1 });
    assert_eq!(m.extras.last(), Some(&PaqueteExtra::CorreoBandeja { cartas: vec![] }), "{m:?}");
    assert!(s.w.correo_leer("Dos").is_empty());

    // Bandeja llena (10 cartas).
    let cartas: Vec<_> = (0..10).map(|i| ao_game::correo::CartaGuardada { emisor: "X".into(), texto: format!("{i}"), ..Default::default() }).collect();
    s.w.correo_guardar("Dos", &cartas);
    let m = s.extra(ca, &enviar(0, 0, 0));
    assert!(m.dice("no tiene más espacio"), "{m:?}");
    // El cliente viejo en el buzón: ventana vieja y un aviso.
    let (cc, c) = s.pj(3, "Tres", false);
    let pos = s.w.users[c as usize].pos;
    s.w.correo_abrir(c, pos);
    let m = s.drain(cc);
    assert!(m.show_correo && m.extras.is_empty() && m.dice("usá el cliente nuevo"), "{m:?}");
}

#[test]
fn reto_con_apuesta() {
    let mut s = Srv::nuevo(compat_todo());
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let (cc, c) = s.pj(3, "Tres", true);
    let origen_a = s.w.users[a as usize].pos;
    s.w.users[a as usize].stats.gld = 5000;
    s.w.users[b as usize].stats.gld = 800;
    let m = s.cmd(ca, "RETAR Uno");
    assert!(m.dice("No podés retarte"), "{m:?}");
    let m = s.cmd(ca, "RETAR Dos 1000");
    assert!(m.dice("Retaste a Dos por 1000 monedas de oro"), "{m:?}");
    assert!(s.drain(cb).dice("Uno te desafía a un duelo por 1000 monedas de oro. Para aceptar escribí /RETAR Uno"));
    // Dos no tiene la apuesta.
    let m = s.cmd(cb, "RETAR Uno");
    assert!(m.dice("No podés aceptar el reto: no tiene 1000 monedas"), "{m:?}");
    s.w.users[b as usize].stats.gld = 3000;
    let m = s.cmd(cb, "RETAR Uno");
    assert!(m.dice("Retos> Uno y Dos se enfrentan en la sala de duelos por 2000 monedas de oro."), "{m:?}");
    for ui in [a, b] {
        let u = &s.w.users[ui as usize];
        assert_eq!((u.pos.map, u.flags.en_duelo), (840, 1));
    }
    assert_eq!((s.w.users[a as usize].stats.gld, s.w.users[b as usize].stats.gld), (4000, 2000));
    // Otro no puede retar mientras tanto, ni entrar a la sala.
    let m = s.cmd(cc, "RETAR Uno");
    assert!(m.dice("Ya hay un reto en curso"), "{m:?}");
    let m = s.enviar(cc, &ClientPacket::Duelo);
    assert!(m.dice("La sala de duelos está llena."), "{m:?}");
    assert_eq!(s.w.users[c as usize].pos.map, 34);
    // D-645: si algo lo guarda en medio del reto, queda con la apuesta y donde estaba: por si el servidor se corta.
    let guardado = |s: &Srv, n: &str| {
        let chr = s.w.paths.charfile(n);
        (vb6compat::ini::get_var(&chr, "STATS", "GLD"), vb6compat::ini::get_var(&chr, "INIT", "Position"))
    };
    let antes = format!("{}-{}-{}", origen_a.map, origen_a.x, origen_a.y);
    s.w.correo_sistema("Uno", "Subastador", "Tomá.", None, 7);
    s.npc_al_lado(a, 4);
    s.cmd(ca, "CORREO");
    s.extra(ca, &PaqueteExtraCliente::CorreoAccion { accion: accion_correo::RETIRAR, indice: 1 });
    assert_eq!((guardado(&s, "Uno"), s.w.users[a as usize].stats.gld), (("5007".into(), antes), 4007));
    s.w.users[a as usize].stats.gld = 4000;
    s.w.gmb_guardar_usuarios(); // D-646
    assert_eq!((guardado(&s, "Dos").0.as_str(), s.w.users[b as usize].stats.gld), ("3000", 2000));
    // Muere Dos: gana Uno, cobra el pozo y los dos vuelven.
    s.w.user_die(b);
    let m = s.drain(ca);
    assert!(m.dice("Retos> Uno venció a Dos y se lleva 2000 monedas de oro."), "{m:?}");
    let u = &s.w.users[a as usize];
    assert_eq!((u.pos, u.flags.en_duelo, u.stats.gld), (origen_a, 0, 6000));
    let u = &s.w.users[b as usize];
    assert_eq!((u.pos.map, u.flags.en_duelo, u.flags.muerto), (34, 0, 1));
    assert!(s.w.sociales.reto.is_none());
    assert_eq!(s.w.map_info(840).unwrap().num_users, 0);
    // Los dos quedaron guardados con el resultado.
    assert_eq!((guardado(&s, "Uno").0, guardado(&s, "Dos").0), ("6000".into(), s.w.users[b as usize].stats.gld.to_string()));

    // Abandonar (desconectarse) es perder; empate por tiempo devuelve la apuesta.
    s.w.revivir_usuario(b);
    s.w.users[b as usize].flags.muerto = 0;
    s.w.users[c as usize].stats.gld = 100;
    s.cmd(cc, "RETAR Uno 100");
    s.cmd(ca, "RETAR Tres");
    assert!(s.w.sociales.reto.is_some());
    s.salir(cc);
    let m = s.drain(ca);
    assert!(m.dice("Retos> Uno venció a Tres (abandonó) y se lleva 200 monedas de oro."), "{m:?}");
    assert_eq!(s.w.users[a as usize].pos, origen_a);
    let m1 = s.cmd(cb, "RETAR Uno");
    let m2 = s.cmd(ca, "RETAR Dos");
    assert!(s.w.sociales.reto.is_some(), "{m1:?} {m2:?}");
    for _ in 0..300 {
        s.w.pasar_segundo();
    }
    let m = s.drain(ca);
    assert!(m.dice("terminó empatado"), "{m:?}");
    assert_eq!(s.w.users[a as usize].pos, origen_a);
    assert_eq!(s.w.users[b as usize].flags.en_duelo, 0);
}

#[test]
fn subasta_con_entrega_por_correo() {
    // La subasta global de antes (sin la casa de subastas de D-445).
    let mut s = Srv::nuevo("chat_global = true\ntransferir_oro = true\ncorreo = true\nretos = true\nsubastas = true\narenas_duelo = true\ncasa_subastas = false");
    let (ca, a) = s.pj(1, "Uno", true);
    let (cb, b) = s.pj(2, "Dos", true);
    let (cc, c) = s.pj(3, "Tres", true);
    let oi = obj_comun(&s.w);
    assert!(s.w.meter_item_en_inventario(a, ao_game::inv::Obj { obj_index: oi, amount: 10 }));
    let slot = (1..=25u8).find(|&i| s.w.users[a as usize].invent.slot(i as i32).unwrap().obj_index == oi).unwrap();
    let m = s.cmd(ca, &format!("SUBASTAR {slot} 4 1000"));
    assert!(m.dice("Tenés que hacer clic en el Subastador."), "{m:?}");
    s.npc_al_lado(a, 16);
    let m = s.cmd(ca, &format!("SUBASTAR {slot} 4 1000"));
    assert!(m.dice("Subastas> Uno subasta 4 "), "{m:?}");
    assert_eq!(s.w.users[a as usize].invent.slot(slot as i32).unwrap().amount, 6);
    // Ofertas: mínimo el precio inicial, después +5 %.
    s.w.users[b as usize].stats.gld = 5000;
    s.w.users[c as usize].stats.gld = 5000;
    let m = s.cmd(cb, "OFERTAR 900");
    assert!(m.dice("al menos 1000"), "{m:?}");
    let m = s.cmd(ca, "OFERTAR 2000");
    assert!(m.dice("No podés ofertar en tu propia subasta."), "{m:?}");
    s.cmd(cb, "OFERTAR 1000");
    assert_eq!(s.w.users[b as usize].stats.gld, 4000);
    let m = s.cmd(cc, "OFERTAR 1020");
    assert!(m.dice("al menos 1050"), "{m:?}");
    s.cmd(cc, "OFERTAR 1500");
    // A Dos le vuelve su oro por correo.
    let c_dos = s.w.correo_leer("Dos");
    assert_eq!((c_dos.len(), c_dos[0].oro, c_dos[0].emisor.as_str()), (1, 1000, "Subastador"));
    // Sobrevive a un reinicio: se guarda y se vuelve a leer.
    let guardada = std::fs::read_to_string(s.save.join("Subastas/actual.txt")).unwrap();
    assert!(guardada.contains("Ofertante=Tres") && guardada.contains("MejorOferta=1500"), "{guardada}");
    s.w.sociales.subasta = None;
    s.w.sociales.subasta_cargada = false;
    let m = s.cmd(cb, "SUBASTA");
    assert!(m.dice("mejor oferta 1500 de Tres"), "{m:?}");
    // Cierre: el objeto a Tres y el oro a Uno, por correo.
    for _ in 0..200 {
        s.w.pasar_segundo();
    }
    assert!(s.w.sociales.subasta.is_none());
    assert!(s.drain(ca).dice("Subastas> Tres ganó la subasta de 4 "));
    let c_tres = s.w.correo_leer("Tres");
    assert_eq!((c_tres[0].obj, c_tres[0].cant), (oi, 4));
    let c_uno = s.w.correo_leer("Uno");
    assert_eq!(c_uno[0].oro, 1500);
    assert!(!s.save.join("Subastas/actual.txt").exists());
    let _ = (cc,);
}
