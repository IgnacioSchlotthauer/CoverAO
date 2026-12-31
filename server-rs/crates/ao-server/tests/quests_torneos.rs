//! Misiones (D-190..D-193) y torneos (D-195..D-197), sobre los datos reales con
//! `datos-editados/` encima (`Dat/Quests.dat`, gobernadores en los mapas) y con el cliente nuevo
//! de verdad: saludo y `PaqueteExtraCliente::Comando` por el socket.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_game::world::{NetCmd, World};
use ao_protocol::extra::{estado_quest, InfoQuest};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-quests-datos-{}", std::process::id()));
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
        let save = std::env::temp_dir().join(format!("coverao-quests-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        let r = Arc::new(AtomicU32::new(1_000_000));
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        Srv { w, save, pend: Default::default() }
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
                        ServerPacket::ChatOverHead { chat, .. } => out.msgs.push(chat),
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
}

fn compat() -> &'static str {
    "quests = true\ntorneos = true\narenas_duelo = true\ntorneo_cada_minutos = 0\nretos = true"
}

impl Srv {
    /// Índice del NPC `numero` activo en el mapa `map`.
    fn npc_en(&self, numero: i16, map: i16) -> i16 {
        (1..self.w.npcs.len())
            .find(|&i| self.w.npcs[i].flags.npc_active && self.w.npcs[i].numero == numero && self.w.npcs[i].pos.map == map)
            .unwrap_or_else(|| panic!("no está el NPC {numero} en el mapa {map}")) as i16
    }

    /// Lleva al usuario al lado del NPC y le hace doble clic.
    fn doble_clic_npc(&mut self, conn: i32, ui: i16, ni: i16) -> Salida {
        let p = self.w.npcs[ni as usize].pos;
        let mut dest = ao_data::maps::WorldPos { map: p.map, x: p.x, y: p.y + 1 };
        let orig = dest;
        self.w.closest_legal_pos(orig, &mut dest, false, true).unwrap();
        self.w.warp_user_char(ui, dest.map, dest.x, dest.y, false).unwrap();
        self.drain(conn);
        self.enviar(conn, &ClientPacket::DoubleClick { x: p.x as u8, y: p.y as u8 })
    }

    /// Mata `n` criaturas `numero` (cualquiera activa) como si las matara `ui`.
    fn matar(&mut self, ui: i16, numero: i16, n: usize) {
        for _ in 0..n {
            let ni = (1..self.w.npcs.len())
                .find(|&i| self.w.npcs[i].flags.npc_active && self.w.npcs[i].numero == numero)
                .unwrap_or_else(|| panic!("no hay NPC {numero}")) as i16;
            self.w.muere_npc(ni, ui);
        }
    }
}

fn quests_de(s: &Salida) -> Option<(String, bool, Vec<InfoQuest>)> {
    s.extras.iter().rev().find_map(|p| match p {
        PaqueteExtra::Quests { npc, abrir, quests } => Some((npc.clone(), *abrir, quests.clone())),
        _ => None,
    })
}

fn estado(qs: &[InfoQuest], n: i16) -> Option<u8> {
    qs.iter().find(|q| q.numero == n).map(|q| q.estado)
}

#[test]
fn quests_dat_carga_sin_problemas() {
    let s = Srv::nuevo(compat());
    let db = &s.w.data.quests;
    assert!(db.problemas.is_empty(), "{:?}", db.problemas);
    assert!(db.todas().count() >= 8);
    // Cada misión tiene un NPC que existe y está puesto en un mapa donde la da; los objetivos
    // y premios apuntan a NPCs y objetos que existen.
    for q in db.todas() {
        let puesto = (1..s.w.npcs.len()).any(|i| {
            let n = &s.w.npcs[i];
            n.flags.npc_active && q.la_da(n.numero, n.pos.map)
        });
        assert!(puesto, "nadie da la misión {} ({})", q.numero, q.nombre);
        for &(n, _) in &q.matar {
            assert!(!s.w.nombre_npc_numero(n).starts_with("NPC "), "misión {}: NPC {n}", q.numero);
        }
        for &(o, _) in q.traer.iter().chain(q.premio_objs.iter()) {
            assert!(!s.w.obj(o).unwrap().name.is_empty(), "misión {}: objeto {o}", q.numero);
        }
        if q.requiere > 0 {
            assert!(db.get(q.requiere).is_some());
        }
    }
}

#[test]
fn mision_de_matar_hablar_y_traer() {
    let mut s = Srv::nuevo(compat());
    let (c, ui) = s.pj(1, "Uno", true);
    s.w.users[ui as usize].stats.elv = 3;
    let markman = s.npc_en(151, 1);
    let m = s.doble_clic_npc(c, ui, markman);
    let (npc, abrir, qs) = quests_de(&m).expect("sin ventana de misiones");
    assert_eq!(npc, "Markman");
    assert!(abrir);
    assert_eq!(estado(&qs, 1), Some(estado_quest::DISPONIBLE));
    assert_eq!(estado(&qs, 2), Some(estado_quest::BLOQUEADA), "nivel 4");
    assert_eq!(estado(&qs, 7), Some(estado_quest::BLOQUEADA), "requiere la 6");
    assert_eq!(estado(&qs, 8), None, "la 8 es de Markman en Rinkel");
    // Aceptar y matar 15 murciélagos.
    let m = s.cmd(c, "QUEST ACEPTAR 1");
    assert!(m.dice("Aceptaste la misión «Murciélagos en los caminos»"), "{m:?}");
    assert_eq!(estado(&quests_de(&m).unwrap().2, 1), Some(estado_quest::EN_CURSO));
    let m = s.cmd(c, "QUEST ENTREGAR 1");
    assert!(m.dice("Todavía no cumpliste"), "{m:?}");
    s.matar(ui, 500, 14);
    let m = s.drain(c);
    assert!(m.dice("Murciélago 14/15"), "{m:?}");
    s.matar(ui, 500, 2);
    let m = s.drain(c);
    assert!(m.dice("Murciélago 15/15") && !m.dice("16/15"), "{m:?}");
    assert!(m.dice("¡Cumpliste los objetivos de «Murciélagos en los caminos»! Volvé con Markman"), "{m:?}");
    // La actualización del diario no abre la ventana.
    assert!(!quests_de(&m).unwrap().1);
    // Matar deselecciona al NPC (`MuereNpc`): para cobrar se vuelve a hacer doble clic.
    let m = s.cmd(c, "QUEST ENTREGAR 1");
    assert!(m.dice("Primero hacé doble clic sobre el NPC"), "{m:?}");
    let m = s.doble_clic_npc(c, ui, markman);
    assert_eq!(estado(&quests_de(&m).unwrap().2, 1), Some(estado_quest::LISTA));
    let oro = s.w.users[ui as usize].stats.gld;
    let m = s.cmd(c, "QUEST ENTREGAR 1");
    assert!(m.dice("¡Completaste la misión «Murciélagos en los caminos»!"), "{m:?}");
    let premio = s.w.data.quests.quests[0].oro;
    assert!(premio > 0);
    assert_eq!(s.w.users[ui as usize].stats.gld as i64, oro as i64 + premio as i64);
    assert!(s.w.tiene_objetos(38, 10, ui), "10 pociones rojas");
    assert_eq!(estado(&quests_de(&m).unwrap().2, 1), Some(estado_quest::HECHA));
    let m = s.cmd(c, "QUEST ACEPTAR 1");
    assert!(m.dice("Ya la hiciste"), "{m:?}");

    // Traer: 30 leños.
    s.cmd(c, "QUEST ACEPTAR 3");
    s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: 58, amount: 20 });
    let m = s.cmd(c, "QUEST ENTREGAR 3");
    assert!(m.dice("Todavía no cumpliste"), "{m:?}");
    s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: 58, amount: 15 });
    let m = s.cmd(c, "QUEST ENTREGAR 3");
    assert!(m.dice("¡Completaste la misión «Leña para el invierno»!"), "{m:?}");
    assert!(s.w.tiene_objetos(58, 5, ui) && !s.w.tiene_objetos(58, 6, ui), "se lleva 30 leños");

    // Hablar: la carta de Aleroy (Nix) para Markman.
    let aleroy = s.npc_en(150, 34);
    s.doble_clic_npc(c, ui, aleroy);
    let m = s.cmd(c, "QUEST ACEPTAR 5");
    assert!(m.dice("Aceptaste la misión «Carta para Ullathorpe»"), "{m:?}");
    // Con Aleroy no se cobra.
    let m = s.cmd(c, "QUEST ENTREGAR 5");
    assert!(m.dice("se cobra con Markman") || m.dice("Esta misión se cobra con Markman"), "{m:?}");
    let m = s.doble_clic_npc(c, ui, markman);
    assert!(m.dice("hablaste con Markman"), "{m:?}");
    let (_, _, qs) = quests_de(&m).unwrap();
    let q5 = qs.iter().find(|q| q.numero == 5).expect("la 5 aparece en Markman");
    assert_eq!(q5.estado, estado_quest::LISTA);
    assert!(q5.se_entrega_aca);
    let m = s.cmd(c, "QUEST ENTREGAR 5");
    assert!(m.dice("¡Completaste la misión «Carta para Ullathorpe»!"), "{m:?}");
}

#[test]
fn el_avance_se_guarda_en_el_charfile() {
    let mut s = Srv::nuevo(compat());
    let (c, ui) = s.pj(1, "Uno", true);
    s.w.users[ui as usize].stats.elv = 5;
    let markman = s.npc_en(151, 1);
    s.doble_clic_npc(c, ui, markman);
    s.cmd(c, "QUEST ACEPTAR 1");
    s.cmd(c, "QUEST ACEPTAR 2");
    s.cmd(c, "QUEST ABANDONAR 1");
    s.matar(ui, 501, 3);
    s.salir(c);
    let txt = std::fs::read_to_string(s.save.join("Charfile/UNO.chr")).or_else(|_| {
        // El nombre del archivo depende de cómo lo guarda `paths.charfile`.
        let p = s.w.paths.charfile("Uno");
        std::fs::read_to_string(p)
    });
    let txt = txt.unwrap();
    assert!(txt.contains("[QUESTS]") && txt.contains("Activa1=2;3;0"), "{txt}");
    let (c2, ui2) = s.reentrar(1, "Uno");
    let m = s.drain(c2);
    assert!(m.dice("Tenés 1 misión(es) aceptada(s)"), "{m:?}");
    assert_eq!(s.w.users[ui2 as usize].quests.activa(2).unwrap().muertes, vec![3]);
    let m = s.cmd(c2, "QUEST");
    let (npc, abrir, qs) = quests_de(&m).unwrap();
    assert!(npc.is_empty() && abrir);
    assert_eq!(qs.len(), 1);
    assert_eq!((qs[0].objetivos[0].hecho, qs[0].objetivos[0].total), (3, 10));
}

#[test]
fn sin_la_opcion_o_con_el_cliente_viejo() {
    let mut s = Srv::nuevo("quests = false\ntorneos = false");
    let (c, _) = s.pj(1, "Uno", true);
    for t in ["QUEST", "TORNEO", "PARTICIPAR"] {
        assert!(s.cmd(c, t).dice("no está habilitado"), "{t}");
    }
    let mut s = Srv::nuevo(compat());
    let (c, ui) = s.pj(1, "Viejo", false);
    let markman = s.npc_en(151, 1);
    let m = s.doble_clic_npc(c, ui, markman);
    assert!(quests_de(&m).is_none());
    assert!(m.dice("las misiones se ven con el cliente nuevo"), "{m:?}");
}

fn segundos(s: &mut Srv, n: usize) {
    for _ in 0..n {
        s.w.torneos_segundo();
    }
}

#[test]
fn torneo_con_rondas_y_premio() {
    let mut s = Srv::nuevo(compat());
    let (cg, g) = s.pj(1, "Gm", true);
    s.w.users[g as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let mut js = Vec::new();
    for (k, n) in [(2, "Ana"), (3, "Beto"), (4, "Ciro")] {
        let (c, ui) = s.pj(k, n, true);
        s.w.users[ui as usize].stats.gld = 5_000;
        js.push((c, ui, n));
    }
    // Un jugador no puede crear torneos: ve el estado.
    let m = s.cmd(js[0].0, "TORNEO CREAR 4");
    assert!(m.dice("No hay ningún torneo"), "{m:?}");
    let m = s.cmd(cg, "TORNEO CREAR 4 1000 10000");
    assert!(m.consolas.iter().any(|(k, t)| *k == 3 && t.contains("Se abrió la inscripción")), "{m:?}");
    let m = s.cmd(cg, "PARTICIPAR");
    assert!(m.dice("Los GMs no participan"), "{m:?}");
    for &(c, ui, _) in &js {
        let m = s.cmd(c, "PARTICIPAR");
        assert!(m.dice("Te anotaste"), "{m:?}");
        assert_eq!(s.w.users[ui as usize].stats.gld, 4_000);
    }
    assert!(s.cmd(js[0].0, "PARTICIPAR").dice("Ya estás anotado"));
    // El último se borra y se vuelve a anotar (le devuelven la inscripción).
    s.cmd(js[2].0, "SALIRTORNEO");
    assert_eq!(s.w.users[js[2].1 as usize].stats.gld, 5_000);
    s.cmd(js[2].0, "PARTICIPAR");
    s.cmd(cg, "TORNEO EMPEZAR");
    segundos(&mut s, 1);
    let t = s.w.torneos.actual.clone().unwrap();
    assert!(t.en_curso && t.ronda == 1 && t.pendientes.len() == 3);
    // /DUELO y /RETAR esperan.
    let m = s.cmd(js[0].0, "RETAR Beto");
    assert!(m.dice("reservada para el torneo"), "{m:?}");
    // Primera pelea: anuncio y, 10 segundos después, a la sala.
    segundos(&mut s, 1);
    let p = s.w.torneos.actual.as_ref().unwrap().pelea.clone().unwrap();
    assert!(!p.en_sala);
    let (ua, ub) = (s.w.usuario_conectado(&p.a), s.w.usuario_conectado(&p.b));
    // D-647: van curados también de la parálisis, el veneno y lo demás.
    let u = &mut s.w.users[ua as usize];
    (u.flags.paralizado, u.flags.inmovilizado, u.flags.envenenado, u.flags.estupidez) = (1, 1, 2, 1);
    (u.counters.paralisis, u.counters.veneno_fuerte) = (5000, 10);
    segundos(&mut s, 11);
    let u = &s.w.users[ua as usize];
    assert_eq!((u.flags.paralizado, u.flags.inmovilizado, u.flags.envenenado, u.flags.estupidez), (0, 0, 0, 0));
    assert_eq!((u.stats.min_hp, u.counters.veneno_fuerte), (u.stats.max_hp, 0));
    let sala = s.w.opts.mapa_duelo;
    assert_eq!(s.w.users[ua as usize].pos.map, sala);
    assert_eq!(s.w.users[ub as usize].pos.map, sala);
    // Muere `b`: gana `a`, los dos vuelven.
    s.w.user_die(ub);
    let m = s.drain(js[0].0);
    assert!(m.dice(&format!("{} venció a {}", p.a, p.b)), "{m:?}");
    assert_ne!(s.w.users[ua as usize].pos.map, sala);
    assert_ne!(s.w.users[ub as usize].pos.map, sala);
    assert_eq!(s.w.users[ua as usize].flags.en_duelo, 0);
    // El tercero pasa solo; final entre `a` y el tercero.
    segundos(&mut s, 3);
    let t = s.w.torneos.actual.clone().unwrap();
    assert_eq!(t.ronda, 2, "{t:?}");
    segundos(&mut s, 13);
    let p2 = s.w.torneos.actual.as_ref().unwrap().pelea.clone().unwrap();
    assert!(p2.en_sala, "{p2:?}");
    // Se termina el tiempo: pasa el que tiene más vida.
    let perdedor = s.w.usuario_conectado(&p2.b);
    s.w.users[perdedor as usize].stats.min_hp = 1;
    let campeon = p2.a.clone();
    let uc = s.w.usuario_conectado(&campeon);
    let oro = s.w.users[uc as usize].stats.gld;
    segundos(&mut s, ao_game::torneos::DURACION_PELEA_S as usize + 2);
    let m = s.drain(js[1].0);
    assert!(m.dice(&format!("¡{campeon} es el campeón del torneo y se lleva 13000 monedas de oro!")), "{m:?}");
    assert_eq!(s.w.users[uc as usize].stats.gld, oro + 13_000);
    assert!(s.w.torneos.actual.is_none());
    assert_ne!(s.w.users[perdedor as usize].pos.map, sala);
}

/// D-648: el que espera rival con /DUELO no frena el torneo, y si el servidor se apaga vuelve la inscripción.
#[test]
fn torneo_con_la_sala_ocupada_y_apagado() {
    let mut s = Srv::nuevo(compat());
    let (cg, g) = s.pj(1, "Gm", true);
    s.w.users[g as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let js: Vec<(i32, i16)> = [(2, "Ana"), (3, "Beto"), (4, "Ciro")].map(|(k, n)| s.pj(k, n, true)).into();
    for &(_, ui) in &js {
        s.w.users[ui as usize].stats.gld = 5_000;
        s.w.users[ui as usize].stats.elv = 25;
    }
    let origen = js.iter().map(|&(_, ui)| s.w.users[ui as usize].pos).collect::<Vec<_>>();
    let sala = s.w.opts.mapa_duelo;
    s.cmd(cg, "TORNEO CREAR 2 1000");
    s.cmd(js[0].0, "PARTICIPAR");
    let m = s.enviar(js[2].0, &ClientPacket::Duelo);
    assert_eq!(s.w.users[js[2].1 as usize].pos.map, sala, "{m:?}");
    s.cmd(js[1].0, "PARTICIPAR");
    if !s.w.torneos.actual.as_ref().unwrap().en_curso {
        s.cmd(cg, "TORNEO EMPEZAR");
    }
    segundos(&mut s, 14);
    assert!(s.w.torneos.actual.as_ref().unwrap().pelea.as_ref().unwrap().en_sala);
    let u = &s.w.users[js[2].1 as usize];
    assert_eq!((u.pos, u.flags.en_duelo), (origen[2], 0));
    assert!(s.drain(js[2].0).dice("La sala de duelos la usa el torneo"));
    for &(_, ui) in &js[..2] {
        assert_eq!((s.w.users[ui as usize].pos.map, s.w.users[ui as usize].stats.gld), (sala, 4_000));
    }
    s.w.gmb_unload_frm_main();
    for (n, p) in [("Ana", origen[0]), ("Beto", origen[1])] {
        let chr = s.w.paths.charfile(n);
        assert_eq!(vb6compat::ini::get_var(&chr, "STATS", "GLD"), "5000", "{n}");
        assert_eq!(vb6compat::ini::get_var(&chr, "INIT", "Position"), format!("{}-{}-{}", p.map, p.x, p.y), "{n}");
    }
}

#[test]
fn torneo_cancelado_o_sin_jugadores() {
    let mut s = Srv::nuevo(compat());
    let (cg, g) = s.pj(1, "Gm", true);
    s.w.users[g as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let (c, ui) = s.pj(2, "Ana", true);
    s.w.users[ui as usize].stats.gld = 500;
    s.cmd(cg, "TORNEO CREAR 2 500");
    s.cmd(c, "PARTICIPAR");
    assert_eq!(s.w.users[ui as usize].stats.gld, 0);
    // Cierra la inscripción con uno solo: se cancela y se devuelve.
    segundos(&mut s, ao_game::torneos::INSCRIPCION_S as usize);
    let m = s.drain(c);
    assert!(m.dice("no se anotaron suficientes jugadores"), "{m:?}");
    assert_eq!(s.w.users[ui as usize].stats.gld, 500);
    // Torneo automático.
    s.w.opts.torneo_cada_minutos = 1;
    segundos(&mut s, 60);
    assert!(s.w.torneos.actual.is_some());
    let m = s.cmd(cg, "TORNEO CANCELAR");
    assert!(m.dice("canceló el torneo"), "{m:?}");
}
