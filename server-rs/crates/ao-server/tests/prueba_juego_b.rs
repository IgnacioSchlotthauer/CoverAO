//! Prueba de juego, segunda tanda (D-230..D-236): entrada sin expulsar, avisos de party, misiones
//! de Malvor, mutes persistentes, textos de ayuda, Newbie Dungeon y arma inicial por clase. Sobre
//! los datos reales con `datos-editados/` encima y el cliente nuevo de verdad por el socket.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use ao_data::consts::player_type;
use ao_game::world::{NetCmd, World};
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `vinculos.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-prueba-b-datos-{}", std::process::id()));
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
        let save = std::env::temp_dir().join(format!("coverao-prueba-b-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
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
                        ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
                        ServerPacket::ErrorMsg { message } | ServerPacket::ShowMessageBox { message } => out.msgs.push(message),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(_, n) => i += n,
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            }
        }
        out
    }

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

    fn cmd(&mut self, conn: i32, texto: &str) -> Salida {
        self.w.data(conn, &PaqueteExtraCliente::Comando { texto: texto.into() }.bytes());
        self.drain(conn)
    }

    /// Personaje nuevo de la clase `clase` en la conexión `2 * k`, con el cliente nuevo.
    fn pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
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
        self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
                race: 1,
                gender: 1,
                class: clase,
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
        self.w.users[ui as usize].stats.elv = 20;
        self.drain(c2);
        (c2, ui)
    }

    fn reentrar(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let c = 100 + k;
        self.w.accept(c, &format!("10.9.1.{k}"));
        self.drain(c);
        self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.enviar(c, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta });
        (c, self.w.sock_slots[&c])
    }
}

const GUERRERO: u8 = 3;
const MAGO: u8 = 2;
const CAZADOR: u8 = 10;

/// Bloquea las 8 casillas alrededor del personaje: su 3x3 queda lleno.
fn llenar_3x3(s: &mut Srv, ui: i16) -> ao_data::maps::WorldPos {
    let p = s.w.users[ui as usize].pos;
    for y in p.y - 1..=p.y + 1 {
        for x in p.x - 1..=p.x + 1 {
            if (x, y) != (p.x, p.y) {
                s.w.tile_mut(p.map, x, y).unwrap().blocked = 1;
            }
        }
    }
    p
}

/// D-230: con el 3x3 lleno, el que entra queda en la casilla libre más cercana y el que estaba
/// parado ahí sigue conectado. Sin la opción, el VB6 lo expulsa (R-103).
#[test]
fn entrar_con_el_3x3_lleno_no_expulsa() {
    let mut s = Srv::nuevo("");
    assert!(s.w.opts.entrada_sin_expulsar);
    let (c1, a) = s.pj(1, "Parado", GUERRERO);
    let p = llenar_3x3(&mut s, a);
    let (_, b) = s.pj(2, "Llegando", GUERRERO);
    assert!(s.w.users[a as usize].flags.user_logged, "expulsó al que estaba parado");
    assert!(!s.drain(c1).dice("Alguien se ha conectado"));
    let q = s.w.users[b as usize].pos;
    assert_eq!(q.map, p.map);
    assert_eq!((q.x - p.x).abs().max((q.y - p.y).abs()), 2, "{q:?} no está en el anillo de radio 2 de {p:?}");
    assert_eq!(s.w.tile(q.map, q.x, q.y).unwrap().user_index, b);

    let mut s = Srv::nuevo("entrada_sin_expulsar = false");
    let (_, a) = s.pj(1, "Parado", GUERRERO);
    llenar_3x3(&mut s, a);
    s.pj(2, "Llegando", GUERRERO);
    assert!(!s.w.users[a as usize].flags.user_logged, "el VB6 expulsa al que estaba parado");
}

/// Party con un fundador ciudadano y un republicano: los dos se enteran del motivo (D-231).
#[test]
fn party_entre_facciones_avisa_al_que_pide() {
    let mut s = Srv::nuevo("grupo_simple = false"); // El grupo nuevo (D-584) se prueba en `party.rs`.
    let (cl, lider) = s.pj(1, "Fundador", GUERRERO);
    let (cr, repu) = s.pj(2, "Republicano", GUERRERO);
    {
        let u = &mut s.w.users[lider as usize];
        u.stats.user_atributos[3] = 18;
        u.stats.user_skills[16] = 100;
        u.faccion.ciudadano = 1;
        u.faccion.republicano = 0;
    }
    s.w.crear_party(lider).unwrap();
    let p = s.w.users[lider as usize].pos;
    s.w.users[repu as usize].pos = ao_data::maps::WorldPos { map: p.map, x: p.x + 1, y: p.y };
    {
        let f = &mut s.w.users[repu as usize].faccion;
        f.ciudadano = 0;
        f.renegado = 0;
        f.republicano = 1;
    }
    s.drain(cl);
    s.drain(cr);
    // Al pedir: el bando no sirve ⇒ se le avisa enseguida y no queda la solicitud.
    s.w.users[repu as usize].flags.target_user = lider;
    s.w.solicitar_ingreso_a_party(repu).unwrap();
    let m = s.drain(cr);
    assert!(m.dice("No podés entrar a la party de Fundador: Los miembros republicanos"), "{m:?}");
    assert_eq!(s.w.users[repu as usize].party_solicitud, 0);

    // Pide siendo ciudadano y cambia de bando antes de que lo acepten.
    s.w.users[repu as usize].faccion.republicano = 0;
    s.w.users[repu as usize].faccion.ciudadano = 1;
    s.w.solicitar_ingreso_a_party(repu).unwrap();
    assert!(s.drain(cl).dice("Republicano quiere entrar a tu party"));
    s.drain(cr);
    s.w.users[repu as usize].faccion.ciudadano = 0;
    s.w.users[repu as usize].faccion.republicano = 1;
    s.w.handle_party_accept_member(lider, "Republicano").unwrap();
    assert!(s.drain(cl).dice("Los miembros republicanos no entran"));
    let m = s.drain(cr);
    assert!(m.dice("Fundador no pudo aceptarte en la party: Los miembros republicanos"), "{m:?}");
    assert_eq!(s.w.users[repu as usize].party_index, 0);
}

/// D-232: Malvor (170) está en la Cueva de ladrones (mapa 257) y da tres misiones con criaturas y
/// NPCs que existen en el mundo.
#[test]
fn malvor_da_misiones_en_la_cueva_de_ladrones() {
    let s = Srv::nuevo("");
    let malvor = (1..s.w.npcs.len()).find(|&i| s.w.npcs[i].numero == 170 && s.w.npcs[i].flags.npc_active);
    let malvor = malvor.expect("Malvor no está en ningún mapa");
    assert_eq!(s.w.npcs[malvor].pos.map, 257);
    assert_eq!(s.w.npcs[malvor].npc_type, 13);
    let suyas: Vec<_> = s.w.data.quests.quests.iter().filter(|q| q.npc == 170).collect();
    assert!((2..=3).contains(&suyas.len()), "{}", suyas.len());
    let hay_npc = |n: i16| (1..s.w.npcs.len()).any(|i| s.w.npcs[i].numero == n && s.w.npcs[i].flags.npc_active);
    for q in suyas {
        assert_eq!(q.mapas, vec![257], "{}", q.nombre);
        for &(n, c) in &q.matar {
            assert!(c > 0 && hay_npc(n), "{}: no hay criaturas {n} en el mundo", q.nombre);
        }
        if q.hablar > 0 {
            assert!(hay_npc(q.hablar), "{}: el NPC {} no está en ningún mapa", q.nombre, q.hablar);
        }
        if q.requiere > 0 {
            assert!(s.w.data.quests.get(q.requiere).is_some());
        }
        assert!(q.oro > 0 && q.exp > 0 && !q.texto_fin.is_empty());
    }
}

/// D-233: el mute del chat global sigue al reconectarse y al reiniciar el servidor (se guarda en
/// `MutesGlobal.dat`); los GMs no pueden usar `/TRANSFERIR`.
#[test]
fn mute_global_persistente_y_gm_sin_transferir() {
    let mut s = Srv::nuevo("");
    let (cg, gm) = s.pj(1, "Moderador", GUERRERO);
    let (cj, _) = s.pj(2, "Charlatan", GUERRERO);
    s.w.users[gm as usize].flags.privilegios = player_type::DIOS;
    s.drain(cg);
    assert!(s.cmd(cg, "MUTEGLOBAL Charlatan 30").dice("silenciado del chat global por 30"));
    assert!(s.cmd(cj, "GLOBAL hola").dice("te silenciaron del chat global"));
    s.salir(cj);
    let (cj, _) = s.reentrar(2, "Charlatan");
    assert!(s.cmd(cj, "GLOBAL hola").dice("te silenciaron del chat global"), "el mute no sobrevivió la reconexión");
    // "Reinicio": se pierde lo que estaba en memoria y se vuelve a leer del disco.
    assert!(s.save.join("MutesGlobal.dat").is_file());
    s.w.sociales.mutes.clear();
    s.w.sociales.mutes_cargados = false;
    assert!(s.cmd(cj, "GLOBAL hola").dice("te silenciaron del chat global"), "el mute no sobrevivió el reinicio");
    assert!(s.cmd(cg, "MUTEGLOBAL Charlatan 0").dice("puede volver a usar el chat global"));
    assert!(!s.save.join("MutesGlobal.dat").exists());
    s.w.sociales.mutes_cargados = false;
    assert!(!s.cmd(cj, "GLOBAL hola").dice("silenciaron"));

    s.w.users[gm as usize].stats.banco = 1000;
    let m = s.cmd(cg, "TRANSFERIR Charlatan 100");
    assert!(m.dice("Los administradores no pueden transferir oro."), "{m:?}");
    assert_eq!(s.w.users[gm as usize].stats.banco, 1000);
}

fn leer_cp1252(p: &Path) -> String {
    std::fs::read(p).unwrap().iter().map(|&b| b as char).collect()
}

/// D-234: textos. Sin "click" en los mensajes del servidor, ayuda sin los links viejos y con
/// comandos que existen, y bienvenida que menciona /AYUDA.
#[test]
fn textos_de_ayuda_y_bienvenida() {
    let src = raiz().join("server-rs/crates/ao-game/src");
    let archivos = |d: &Path| std::fs::read_dir(d).unwrap().map(|e| e.unwrap().path()).collect::<Vec<_>>();
    let mut todos = archivos(&src);
    todos.extend(archivos(&src.join("battle")));
    for p in todos.iter().filter(|p| p.is_file()) {
        let t = std::fs::read_to_string(p).unwrap().to_lowercase();
        for mal in ["hace click", "haz click", "hacer click", "hacé click", "clickear"] {
            assert!(!t.contains(mal), "{} dice \"{mal}\"", p.display());
        }
    }
    let ayuda = leer_cp1252(&raiz().join("datos-editados/Dat/Help.dat"));
    for viejo in ["alkon", "argentumonline", "http"] {
        assert!(!ayuda.to_lowercase().contains(viejo), "Help.dat todavía dice {viejo}");
    }
    // Comandos del cliente VB6 (ProtocolCmdParse) y del cliente nuevo (paquete 252).
    const REALES: &[&str] = &[
        "ONLINE", "EST", "MEDITAR", "DESCANSAR", "HORA", "SALIR", "RESUCITAR", "CURAR", "HOGAR", "COMERCIAR", "BOVEDA",
        "DEPOSITAR", "RETIRAR", "BALANCE", "CREARPARTY", "PARTY", "ACCEPTPARTY", "ONLINEPARTY", "PMSG", "SALIRPARTY",
        "FUNDARCLAN", "CMSG", "ONLINECLAN", "SALIRCLAN", "ENLISTAR", "RECOMPENSA", "INFORMACION", "DUELO", "DEATH",
        "SALIRDUELO", "SALIRDEATH", "APOSTAR", "GLOBAL", "FMSG", "AMIGOS", "ADDAMIGO", "AMSG", "QUEST", "PARTICIPAR",
        "RETAR", "CORREO", "TRANSFERIR", "SUBASTA", "SUBASTAR", "OFERTAR", "CASAR", "GM", "DENUNCIAR",
        "TRABAJADORES", "TUTORIAL", "INVITAR",
    ];
    let mut n = 0;
    for (i, _) in ayuda.match_indices('/') {
        let c: String = ayuda[i + 1..].chars().take_while(|c| c.is_ascii_uppercase()).collect();
        assert!(REALES.contains(&c.as_str()), "Help.dat lista /{c}, que no existe");
        n += 1;
    }
    assert!(n >= 20, "Help.dat lista pocos comandos ({n})");
    let s = Srv::nuevo("");
    let motd: Vec<_> = s.w.data.motd.iter().map(|m| m.texto.clone()).collect();
    assert!((2..=3).contains(&motd.len()), "{motd:?}");
    assert!(motd.iter().any(|l| l.contains("/AYUDA")));
    assert!(motd.iter().any(|l| l.contains("/GLOBAL")));
    assert!(motd.iter().all(|l| l.matches('~').count() == 5), "cada línea termina con ~R~G~B~n~c: {motd:?}");
}

/// D-235: el Newbie Dungeon (mapas 37 y 208) es zona segura para todos, como en V0.9.
#[test]
fn newbie_dungeon_es_zona_segura() {
    let mut s = Srv::nuevo("");
    let (_, a) = s.pj(1, "Novatouno", GUERRERO);
    let (_, b) = s.pj(2, "Novatodos", GUERRERO);
    for mapa in [37, 208] {
        for (ui, x) in [(a, 50), (b, 51)] {
            let u = &mut s.w.users[ui as usize];
            u.stats.elv = 5;
            u.pos = ao_data::maps::WorldPos { map: mapa, x, y: 50 };
            u.flags.modo_combate = true;
        }
        assert!(s.w.protegido_en_ciudad(b), "mapa {mapa}");
        assert!(!s.w.puede_atacar(a, b).unwrap(), "mapa {mapa}: se podían matar entre newbies");
    }
}

/// D-236: arma inicial por clase como CoverAO V0.9 (el mago ya no nace con un martillo).
#[test]
fn arma_inicial_por_clase() {
    let mut s = Srv::nuevo("");
    let (_, mago) = s.pj(1, "Magonuevo", MAGO);
    let (_, caza) = s.pj(2, "Cazanuevo", CAZADOR);
    let (_, guer) = s.pj(3, "Guerrero", GUERRERO);
    let inv = |s: &Srv, ui: i16| s.w.users[ui as usize].invent.clone();
    // D-501: nace con el arma puesta y marcada, así que con el cliente nuevo ya está en su
    // casilla de equipo y no ocupa lugar en el inventario.
    for (ui, arma) in [(mago, 1356), (guer, 574), (caza, 1355)] {
        let v = inv(&s, ui);
        assert_eq!(v.weapon_eqp_obj_index, arma);
        let o = &v.object[v.weapon_eqp_slot as usize - 1];
        assert_eq!((o.obj_index, o.equipped), (arma, 1));
    }
    let c = inv(&s, caza);
    assert_eq!((c.object[6].obj_index, c.object[6].amount), (1357, 500));
    assert_eq!((c.municion_eqp_slot, c.municion_eqp_obj_index), (7, 1357));

    let mut s = Srv::nuevo("arma_inicial_por_clase = false");
    let (_, mago) = s.pj(1, "Magonuevo", MAGO);
    assert_eq!(s.w.users[mago as usize].invent.object[2].obj_index, 574);
}
