//! El tutorial guiado (D-562): los pasos de `Dat/Tutorial.dat` uno por uno, adónde lleva la huella desde cada
//! ciudad, que se pueda omitir y retomar, y que ningún premio se cobre dos veces. Sobre los datos reales.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::player_type;
use ao_game::comercio::ModoComercio;
use ao_game::user::User;
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::{fase_tutorial, GuiaTutorial};
use ao_protocol::{decode_server, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `alineacion.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-tutorial-datos-{}", std::process::id()));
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


const MAGO: u8 = 2;
const GUERRERO: u8 = 3;

struct Srv {
    w: World,
    save: PathBuf,
    reloj: Arc<AtomicU32>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    guias: Vec<GuiaTutorial>,
}

impl Srv {
    fn nuevo() -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let save = std::env::temp_dir().join(format!("coverao-tutorial-{}-{}", std::process::id(), N.fetch_add(1, Ordering::SeqCst)));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n",
            datos_combinados(),
            save
        );
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let mut w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        assert!(w.data.tutorial.problemas.is_empty() && w.data.tutorial.pasos.len() > 7, "{:?}", w.data.tutorial.problemas);
        Srv { w, save, reloj }
    }

    fn u(&mut self, c: i32) -> &mut User {
        let ui = self.w.sock_slots[&c];
        &mut self.w.users[ui as usize]
    }

    fn drain(&mut self, conn: i32) -> Salida {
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
            match decode_server(&b[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
                        ServerPacket::ErrorMsg { message } | ServerPacket::ShowMessageBox { message } => out.msgs.push(message),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(p, n) => {
                    if let PaqueteExtra::Tutorial(g) = p {
                        out.guias.push(*g);
                    }
                    i += n;
                }
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ao_protocol::ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    fn cmd(&mut self, conn: i32, texto: &str) -> Salida {
        self.w.data(conn, &PaqueteExtraCliente::Comando { texto: texto.into() }.bytes());
        self.drain(conn)
    }

    fn segundo(&mut self, conn: i32) -> Salida {
        self.reloj.fetch_add(1000, Ordering::SeqCst);
        self.w.pasar_segundo();
        self.drain(conn)
    }

    /// Lo último que se ve del tutorial después de un segundo (o lo de antes si no cambió nada).
    fn guia(&mut self, conn: i32, antes: &GuiaTutorial) -> GuiaTutorial {
        self.segundo(conn).guias.pop().unwrap_or_else(|| antes.clone())
    }

    fn conectar(&mut self, k: i32, nuevo: bool) -> i32 {
        let c = 2 * k;
        self.w.accept(c, &format!("10.7.0.{c}"));
        self.drain(c);
        if nuevo {
            self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: format!("cta{k}"), user_password: "clave".into() });
        c
    }

    fn pj(&mut self, k: i32, clase: u8, raza: u8, ciudad: u8, nuevo: bool) -> i32 {
        let cuenta = format!("cta{k}");
        self.w.accept(2 * k - 1, "10.7.1.1");
        self.enviar(
            2 * k - 1,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        let c = self.conectar(k, nuevo);
        self.enviar(
            c,
            &ClientPacket::LoginNewChar {
                user_name: Self::nombre(k),
                account: cuenta,
                race: raza,
                gender: 1,
                class: clase,
                skills: [0u8; 27],
                homeland: ciudad,
                fuerza: 18,
                agilidad: 18,
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        assert!(self.u(c).flags.user_logged, "{k}");
        c
    }

    /// Un nombre sólo con letras.
    fn nombre(k: i32) -> String {
        format!("Novato{}{}", (b'a' + (k / 26) as u8) as char, (b'a' + (k % 26) as u8) as char)
    }

    fn salir(&mut self, c: i32) {
        let ui = self.w.sock_slots[&c];
        self.w.closed(c);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain(c);
    }

    fn ir(&mut self, c: i32, m: i16, x: i16, y: i16) {
        let ui = self.w.sock_slots[&c];
        self.w.warp_user_char(ui, m, x, y, false).unwrap();
        self.drain(c);
    }

    /// Lo deja al lado de la marca.
    fn ir_a_la_marca(&mut self, c: i32, g: &GuiaTutorial) {
        let (m, x, y) = (g.mapa, g.x as i16, g.y as i16);
        let mut lugares: Vec<(i16, i16)> = (-3..=3).flat_map(|dx| (-3..=3).map(move |dy| (x + dx, y + dy))).collect();
        lugares.sort_by_key(|(a, b)| (a - x).abs() + (b - y).abs());
        let libre = |a: i16, b: i16| self.w.tile(m, a, b).is_ok_and(|t| t.blocked == 0 && t.npc_index == 0 && t.user_index == 0 && t.tile_exit.map == 0) && !self.w.hay_agua(m, a, b);
        let (a, b) = *lugares.iter().find(|(a, b)| libre(*a, *b)).unwrap();
        self.ir(c, m, a, b);
    }

    /// Cruza todas las salidas que marca la huella hasta el mapa donde termina.
    fn seguir(&mut self, c: i32, mut g: GuiaTutorial) -> GuiaTutorial {
        for _ in 0..40 {
            if g.mapa == g.destino && g.criatura {
                return g;
            }
            let t = self.w.tile(g.mapa, g.x as i16, g.y as i16).unwrap().tile_exit;
            // Un árbol.
            if g.mapa == g.destino && t.map == 0 {
                return g;
            }
            assert!(t.map > 0 && self.u(c).pos.map == g.mapa, "la marca no es una salida: {g:?}");
            let paso = g.numero;
            self.ir(c, t.map, t.x, t.y);
            g = self.guia(c, &g);
            if g.numero != paso {
                return g;
            }
        }
        panic!("no llega nunca: {g:?}");
    }

    fn comprar(&mut self, c: i32, oi: i16) {
        let ui = self.w.sock_slots[&c];
        let p = self.u(c).pos;
        let vende = |n: &ao_game::npc::Npc| n.flags.npc_active && n.pos.map == p.map && (n.pos.x - p.x).abs().max((n.pos.y - p.y).abs()) <= 3 && n.invent.object.iter().any(|o| o.obj_index == oi);
        let ni = (1..=self.w.last_npc).find(|&i| vende(&self.w.npcs[i as usize])).expect("no lo vende nadie cerca");
        let slot = self.w.npcs[ni as usize].invent.object.iter().position(|o| o.obj_index == oi).unwrap() as i32 + 1;
        self.u(c).flags.target_npc = ni;
        self.w.comercio(ModoComercio::Compra, ui, ni, slot, 1).unwrap();
    }

    fn slot(&mut self, c: i32, oi: i16) -> u8 {
        self.u(c).invent.object.iter().position(|o| o.obj_index == oi && o.amount > 0).unwrap() as u8 + 1
    }

    fn matar(&mut self, c: i32, ni: i16) {
        let ui = self.w.sock_slots[&c];
        self.w.npcs[ni as usize].flags.exp_count = 0;
        self.w.muere_npc(ni, ui);
    }
}

fn paso(g: &GuiaTutorial, n: u8, titulo: &str) {
    assert!(g.fase == fase_tutorial::PASO && g.numero == n && g.titulo.contains(titulo), "se esperaba {n} «{titulo}»: {g:?}");
    assert!(!g.texto.contains("{objeto}") && !g.texto.contains("{npc}") && !g.texto.contains("{precio}"), "{g:?}");
}

#[test]
fn de_punta_a_punta() {
    let mut s = Srv::nuevo();
    let c = s.pj(1, GUERRERO, 1, 1, true);
    let g = s.guia(c, &GuiaTutorial::default());
    assert!(g.fase == fase_tutorial::BIENVENIDA && !g.texto.is_empty(), "{g:?}");
    // Hasta que contesta no cambia nada, y no se manda lo mismo a cada rato.
    assert!(s.segundo(c).guias.is_empty());
    let g = s.cmd(c, "TUTORIAL EMPEZAR").guias.pop().unwrap();
    paso(&g, 1, "armadura");
    assert!(g.total == 7 && g.obj > 0 && g.mapa == s.u(c).pos.map && g.destino == g.mapa && g.criatura, "{g:?}");
    assert!(g.texto.contains("huella") && g.premio.contains("oro"), "{g:?}");
    s.ir_a_la_marca(c, &g);
    let g = s.guia(c, &g);
    let nombre = s.w.obj(g.obj).unwrap().name.trim().to_string();
    assert!(g.texto.contains(&nombre) && g.texto.contains("Comprar"), "{g:?}");

    // Comprar paga una vez, menos la armadura.
    let (oro, exp) = (s.u(c).stats.gld, s.u(c).stats.exp);
    let oi = g.obj;
    s.comprar(c, oi);
    let pagado = oro - s.u(c).stats.gld;
    assert!(pagado > 0 && pagado <= oro / 3, "{pagado} de {oro}");
    let sal = s.segundo(c);
    let g = sal.guias.last().unwrap().clone();
    paso(&g, 2, "Ponete");
    assert!(g.aviso.contains("Ganaste") && g.obj == oi && g.mapa == 0, "{g:?}");
    assert!(sal.msgs.iter().any(|m| m.contains("ganaste")), "{sal:?}");
    let p1 = s.w.data.tutorial.pasos[0].clone();
    assert_eq!((s.u(c).stats.gld, s.u(c).stats.exp), (oro - pagado + p1.oro, exp + p1.exp as f64));

    // Ponérsela.
    let slot = s.slot(c, oi);
    s.enviar(c, &ClientPacket::EquipItem { item_slot: slot });
    let g = s.guia(c, &g);
    paso(&g, 3, "misión");

    // El que da misiones.
    let g = s.seguir(c, g);
    s.ir_a_la_marca(c, &g);
    let g = s.guia(c, &g);
    assert!(g.texto.contains("doble clic"), "{g:?}");
    let ui = s.w.sock_slots[&c];
    let dan: Vec<i16> = s.w.data.quests.todas().filter(|q| q.nivel_min <= 1 && q.requiere == 0 && q.faccion == 0).map(|q| q.numero).collect();
    let numero_npc = (1..=s.w.last_npc).find(|&i| { let n = &s.w.npcs[i as usize]; n.flags.npc_active && (n.pos.map, n.pos.x, n.pos.y) == (g.mapa, g.x as i16, g.y as i16) }).unwrap();
    s.u(c).flags.target_npc = numero_npc;
    for q in dan {
        s.cmd(c, &format!("QUEST ACEPTAR {q}"));
    }
    assert!(!s.u(c).quests.activas.is_empty());
    let g = s.guia(c, &g);
    paso(&g, 4, "Newbie");
    assert!(!g.criatura, "{g:?}");

    // La huella lleva hasta el dungeon.
    let g = s.seguir(c, g);
    paso(&g, 5, "criaturas");
    assert_eq!((g.hecho, g.meta, s.u(c).pos.map), (0, 5, 37));
    let mut g = g;
    for i in 1..=5 {
        // La marca es una criatura que ataca y está ahí.
        let ni = s.w.tile(g.mapa, g.x as i16, g.y as i16).unwrap().npc_index;
        assert!(ni > 0 && s.w.npcs[ni as usize].hostile == 1 && g.criatura, "{g:?}");
        // Y no una que lo mate de un golpe, como los lobos del mismo piso.
        assert!(s.w.npcs[ni as usize].stats.max_hit as i32 * 3 <= s.u(c).stats.max_hp as i32, "{}", s.w.npcs[ni as usize].name);
        s.matar(c, ni);
        g = s.guia(c, &g);
        if i < 5 {
            assert_eq!((g.numero, g.hecho), (5, i), "{g:?}");
        }
    }
    paso(&g, 6, "poción");
    assert_eq!(g.obj, 38);
    let antes = s.u(c).invent.object.iter().filter(|o| o.obj_index == 38).map(|o| o.amount).sum::<i16>();
    let slot = s.slot(c, 38);
    s.u(c).stats.min_hp = 5;
    s.reloj.fetch_add(2000, Ordering::SeqCst);
    s.enviar(c, &ClientPacket::UseItem { slot });
    let g = s.guia(c, &g);
    paso(&g, 7, "nivel 2");
    assert_eq!(s.u(c).invent.object.iter().filter(|o| o.obj_index == 38).map(|o| o.amount).sum::<i16>(), antes - 1 + 20);

    // A mitad de camino se desconecta: sigue donde estaba.
    s.salir(c);
    let c = s.conectar(1, true);
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: Srv::nombre(1), cuenta: "cta1".into() });
    let g = s.guia(c, &g);
    paso(&g, 7, "nivel 2");

    // Nivel 2 y los puntos repartidos.
    let ui = { let _ = ui; s.w.sock_slots[&c] };
    s.u(c).stats.exp = s.u(c).stats.elu as f64;
    s.w.check_user_level(ui);
    assert!(s.u(c).stats.elv == 2 && s.u(c).stats.skill_pts > 0);
    let g = s.guia(c, &g);
    assert!(g.texto.contains("Estadísticas") && g.mapa == 0, "{g:?}");
    s.u(c).stats.skill_pts = 0;
    let g = s.guia(c, &g);
    assert!(g.fase == fase_tutorial::LISTO && !g.texto.is_empty() && g.aviso.contains("Ganaste"), "{g:?}");
    let g = s.guia(c, &g);
    assert_eq!(g.fase, fase_tutorial::NADA);

    // La tarea del nivel 3 aparece sola.
    s.u(c).stats.elv = 3;
    let g = s.guia(c, &g);
    paso(&g, 8, "Guardá");
    assert_eq!(g.total, 0);

    // Pedirlo de nuevo no paga otra vez lo que ya cobró.
    s.cmd(c, "TUTORIAL OMITIR");
    let g = s.cmd(c, "TUTORIAL").guias.pop().unwrap();
    assert!(g.premio.is_empty(), "{g:?}");
    let (oro, exp) = (s.u(c).stats.gld, s.u(c).stats.exp);
    for _ in 0..5 {
        s.segundo(c);
    }
    assert_eq!((s.u(c).stats.gld, s.u(c).stats.exp), (oro, exp));
}

#[test]
fn se_puede_omitir_y_el_cliente_viejo_no_lo_ve() {
    let mut s = Srv::nuevo();
    let viejo = s.pj(1, GUERRERO, 1, 1, false);
    assert!(s.u(viejo).tutorial.is_none() && s.segundo(viejo).guias.is_empty());
    let c = s.pj(2, MAGO, 1, 1, true);
    s.segundo(c);
    let sal = s.cmd(c, "TUTORIAL OMITIR");
    assert!(sal.guias.last().unwrap().fase == fase_tutorial::NADA && sal.msgs.iter().any(|m| m.contains("/TUTORIAL")), "{sal:?}");
    for _ in 0..3 {
        assert!(s.segundo(c).guias.is_empty());
    }
    // Queda omitido al volver a entrar.
    s.salir(c);
    let c = s.conectar(2, true);
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: Srv::nombre(2), cuenta: "cta2".into() });
    assert!(s.segundo(c).guias.is_empty());
    // Se puede pedir, saltear de a un paso (sin cobrarlo) y morirse en el medio.
    let g = s.cmd(c, "TUTORIAL").guias.pop().unwrap();
    assert_eq!(g.numero, 1);
    let oro = s.u(c).stats.gld;
    let g = s.cmd(c, "TUTORIAL PASO").guias.pop().unwrap();
    assert!(g.numero > 1 && s.u(c).stats.gld == oro, "{g:?}");
    s.u(c).flags.muerto = 1;
    let g = s.guia(c, &g);
    assert!(g.titulo.contains("vida") && g.mapa == s.u(c).pos.map && g.criatura, "{g:?}");
    // Desde el nivel 13 ya no.
    s.cmd(c, "TUTORIAL OMITIR");
    s.u(c).stats.elv = 13;
    let sal = s.cmd(c, "TUTORIAL");
    assert!(sal.guias.is_empty() && sal.msgs.iter().any(|m| m.contains("nivel 12")), "{sal:?}");
    // Un comando cualquiera no rompe nada.
    for t in ["TUTORIAL EMPEZAR", "TUTORIAL PASO", "TUTORIAL xx", "TUTORIAL OMITIR"] {
        s.cmd(c, t);
    }
}

/// Desde las ciudades que se eligen al crear el personaje, con todas las clases y razas: hay ropa para comprar y la
/// huella llega al Newbie Dungeon. Las demás ciudades, con lo que haya.
#[test]
fn desde_todas_las_ciudades() {
    let mut s = Srv::nuevo();
    let ciudades: Vec<(u8, String)> = s.w.data.ciudades.iter().enumerate().map(|(i, c)| (i as u8 + 1, c.nombre.clone())).collect();
    let mut mal = Vec::new();
    let mut k = 1;
    for (h, nombre) in ciudades {
        let inicial = [1, 7, 8].contains(&h);
        let clases: Vec<u8> = if inicial { (1..=10).chain([15, 16]).collect() } else { vec![GUERRERO, MAGO] };
        for clase in clases {
            for raza in if inicial { vec![1 + k as u8 % 3, 4, 6] } else { vec![5] } {
                let c = s.pj(k, clase, raza, h, true);
                k += 1;
                let g = s.cmd(c, "TUTORIAL EMPEZAR").guias.pop().unwrap();
                if inicial && (g.numero != 1 || g.mapa == 0) {
                    mal.push(format!("{nombre}, clase {clase} raza {raza}: no hay qué comprar"));
                }
                let mut g = g;
                while g.numero < 4 {
                    g = s.cmd(c, "TUTORIAL PASO").guias.pop().unwrap();
                }
                if g.mapa == 0 {
                    assert!(!g.texto.contains("huella"), "{g:?}");
                    if inicial {
                        mal.push(format!("{nombre}: no hay camino al Newbie Dungeon"));
                    }
                } else {
                    let g = s.seguir(c, g);
                    assert_eq!(g.numero, 5, "{nombre}: {g:?}");
                }
                s.salir(c);
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Las tareas por nivel tienen adónde ir desde la ciudad.
#[test]
fn las_tareas_por_nivel_tienen_camino() {
    let mut s = Srv::nuevo();
    let c = s.pj(1, GUERRERO, 1, 1, true);
    s.u(c).flags.privilegios = player_type::USER;
    s.cmd(c, "TUTORIAL EMPEZAR");
    let (n, basicos) = (s.w.data.tutorial.pasos.len(), s.w.data.tutorial.basicos);
    for i in basicos..n {
        let p = s.w.data.tutorial.pasos[i].clone();
        s.u(c).stats.elv = p.nivel;
        s.u(c).tutorial.as_mut().unwrap().paso = i as u8 + 1;
        let (m, x, y) = (34, 40, 87);
        s.ir(c, m, x, y);
        let g = s.guia(c, &GuiaTutorial::default());
        assert!(g.numero == i as u8 + 1 && g.mapa == 34, "{g:?}");
        s.seguir(c, g);
    }
}

/// D-618: con qué nace cada clase. Con el cliente nuevo la barca no viene: es el premio de talar.
#[test]
fn con_que_empieza_cada_clase() {
    let mut s = Srv::nuevo();
    for clase in 1..=18u8 {
        let c = s.pj(clase as i32, clase, 1, 1, true);
        let u = s.u(c);
        let cuantos = |oi: i16| u.invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum::<i32>();
        let magia = u.stats.max_man > 0;
        assert_eq!(magia, [1, 2, 4, 6, 7, 9, 18].contains(&clase), "clase {clase}");
        assert_eq!((cuantos(38), cuantos(37), cuantos(36)), if magia { (300, 300, 0) } else { (300, 0, 50) }, "clase {clase}");
        assert_eq!((cuantos(573), cuantos(572), cuantos(879), cuantos(854)), (100, 50, 0, 1), "clase {clase}");
        // El tercero, en algunas clases, es el del familiar.
        assert_eq!(u.stats.user_hechizos[..2] == [2, 1], magia, "clase {clase}");
        assert_eq!(u.stats.max_man, u.stats.min_man, "clase {clase}");
        let llenas = u.invent.object.iter().filter(|o| o.obj_index > 0).count();
        assert_eq!(u.invent.nro_items as usize, llenas, "clase {clase}");
        s.salir(c);
    }
    let c = s.pj(30, 3, 1, 1, false);
    assert!(s.u(c).invent.object.iter().any(|o| o.obj_index == 879), "el .exe viejo no ve la tarea");

    // Un Paladín de antes: sin maná ni hechizos.
    let c = s.conectar(9, true);
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: Srv::nombre(9), cuenta: "cta9".into() });
    s.u(c).stats.elv = 5;
    (s.u(c).stats.max_man, s.u(c).stats.min_man) = (72, 72);
    s.u(c).stats.user_hechizos.fill(0);
    let int = s.u(c).stats.user_atributos[2] as i16;
    s.salir(c);
    let c = s.conectar(9, true);
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: Srv::nombre(9), cuenta: "cta9".into() });
    assert_eq!((s.u(c).stats.max_man, s.u(c).stats.user_hechizos[0]), (50 + 4 * int, 2));
}

/// D-618: la huella lleva a comprar el hacha y después a un árbol donde se puede talar; con las leñas, la barca.
#[test]
fn la_barca_se_gana_talando() {
    let mut s = Srv::nuevo();
    for (k, ciudad) in [1u8, 7, 8].into_iter().enumerate() {
        let c = s.pj(k as i32 + 1, GUERRERO, 1, ciudad, true);
        s.u(c).flags.privilegios = player_type::USER;
        s.cmd(c, "TUTORIAL EMPEZAR");
        s.u(c).stats.elv = 4;
        s.u(c).tutorial.as_mut().unwrap().paso = 9;
        let g = s.guia(c, &GuiaTutorial::default());
        assert!(g.numero == 9 && g.criatura && g.obj == 127 && g.meta == 0 && g.texto.contains("Hacha") && g.premio.contains("Barca"), "{g:?}");
        let g = s.seguir(c, g);
        s.ir_a_la_marca(c, &g);
        s.comprar(c, 127);
        let g = s.guia(c, &g);
        assert!(!g.criatura && g.mapa > 0 && g.texto.contains("árbol") && (g.hecho, g.meta) == (0, 5), "{g:?}");
        let g = s.seguir(c, g);
        s.ir_a_la_marca(c, &g);
        let g = s.guia(c, &g);
        assert!(g.texto.contains("doble clic") && g.obj == 127, "{g:?}");
        let slot = s.slot(c, 127);
        s.enviar(c, &ClientPacket::EquipItem { item_slot: slot });
        let g = s.guia(c, &g);
        assert_eq!(g.obj, 0, "{g:?}");
        let mut intentos = 0;
        while s.u(c).tutorial.as_ref().unwrap().paso == 9 {
            s.reloj.fetch_add(1500, Ordering::SeqCst);
            s.u(c).stats.min_sta = s.u(c).stats.max_sta;
            s.enviar(c, &ClientPacket::WorkLeftClick { x: g.x, y: g.y, skill: ao_data::consts::skill::TALAR });
            s.segundo(c);
            intentos += 1;
            assert!(intentos < 400, "{:?}", s.u(c).tutorial);
        }
        println!("ciudad {ciudad}: {intentos} intentos, árbol en el mapa {}", g.mapa);
        assert_eq!(s.u(c).invent.object.iter().filter(|o| o.obj_index == 879).count(), 1);
        // D-646: con el inventario lleno, el premio queda en el piso.
        {
            let u = s.u(c);
            for (k, o) in u.invent.object.iter_mut().enumerate() {
                if o.obj_index == 0 || o.obj_index == 879 {
                    (o.obj_index, o.amount, o.equipped) = (500 + k as i16, 1, 0);
                }
            }
            let t = u.tutorial.as_mut().unwrap();
            (t.paso, t.hecho, t.cobrado) = (9, 5, 8);
        }
        s.segundo(c);
        let p = s.u(c).pos;
        assert_eq!(s.u(c).tutorial.as_ref().unwrap().paso, 10);
        assert!((-3..=3).any(|dx| (-3..=3).any(|dy| s.w.tile(p.map, p.x + dx, p.y + dy).is_ok_and(|t| t.obj_info.obj_index == 879))));
        s.u(c).invent.object[0].obj_index = 879;
        // Pedirlo de nuevo teniendo la barca: se saltea.
        s.u(c).tutorial.as_mut().unwrap().paso = 9;
        s.segundo(c);
        assert_eq!(s.u(c).tutorial.as_ref().unwrap().paso, 10);
        s.salir(c);
    }
}

/// D-620: la primera arma que se compra es mejor que la de nacimiento, con todas las clases.
#[test]
fn el_arma_de_nacimiento_es_la_peor() {
    let s = Srv::nuevo();
    // Martillo y Espada Larga, báculo y Báculo Óseo, daga y Daga +1, nudillos, arcos y flechas.
    for (nace, compra) in [(574, 2), (1356, 1251), (460, 165), (1354, 1331), (1355, 989), (1357, 480)] {
        let (a, b) = (s.w.obj(nace).unwrap(), s.w.obj(compra).unwrap());
        assert!(a.min_hit <= b.min_hit && a.max_hit < b.max_hit, "{} {}-{} y {} {}-{}", a.name, a.min_hit, a.max_hit, b.name, b.min_hit, b.max_hit);
    }
}
