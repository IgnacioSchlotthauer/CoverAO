//! D-524 (P-131, P-132; `jefes.rs`): los jefes no se paralizan por ningún camino, ven a los
//! invisibles, no los frenan las orbes y van contra el que más daño les hizo. Con la opción
//! apagada, como el VB6. Sobre los datos con `datos-editados/` encima.
#![allow(dead_code)]


use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::ciudades::Faccion;
use ao_data::maps::WorldPos;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-jefes-datos-{}", std::process::id()));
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
                    // Carpeta existente con otro uso de mayúsculas.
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
    /// Paquetes recibidos por conexión que todavía no leyó el test.
    buzon: std::collections::HashMap<i32, Vec<ServerPacket>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save =
            std::env::temp_dir().join(format!("coverao-jefes-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv { w, save, buzon: Default::default() }
    }

    /// Mensajes de consola que recibió la conexión `conn`.
    fn drain(&mut self, conn: i32) -> Vec<String> {
        self.paquetes(conn)
            .into_iter()
            .filter_map(|p| match p {
                ServerPacket::ConsoleMsg { chat, .. } => Some(chat),
                _ => None,
            })
            .collect()
    }

    /// Todos los paquetes que recibió la conexión `conn` desde la última vez.
    fn paquetes(&mut self, conn: i32) -> Vec<ServerPacket> {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        self.buzon.entry(k).or_default().push(p);
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        self.buzon.remove(&conn).unwrap_or_default()
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<String> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nuevo de clase `clase` en la conexión `2 * k` (cuenta en `2 * k - 1`), subido
    /// de nivel con `CheckUserLevel` hasta `nivel` (la vida máxima es la que da el juego).
    fn pj(&mut self, k: i32, nombre: &str, clase: u8, nivel: u8) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.11.0.{c1}"));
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
        self.w.accept(c2, &format!("10.11.0.{c2}"));
        self.drain(c2);
        self.enviar(
            c2,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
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
                // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        while self.w.users[ui as usize].stats.elv < nivel {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    fn bando(&mut self, ui: i16, f: Faccion) {
        let fc = &mut self.w.users[ui as usize].faccion;
        fc.ciudadano = (f == Faccion::Real) as u8;
        fc.republicano = (f == Faccion::Milicia) as u8;
        fc.renegado = (f == Faccion::Caos) as u8;
        fc.armada_real = 0;
        fc.milicia = 0;
        fc.fuerzas_caos = 0;
    }

    /// Lugar libre de `map` lejos de NPCs y del resto.
    fn libre(&self, map: i16, cerca: Option<WorldPos>) -> WorldPos {
        let (cx, cy) = cerca.map(|p| (p.x, p.y)).unwrap_or((50, 50));
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if self.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    let d = (x - cx).abs() + (y - cy).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin lugar libre").1
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        let out = self.w.take_outbox();
        let u = &self.w.users[ui as usize];
        assert_eq!(
            u.pos,
            p,
            "logged {} conn {} closes {:?}",
            u.flags.user_logged,
            u.conn_id,
            out.iter()
                .filter(|c| matches!(c, NetCmd::Close(_)))
                .collect::<Vec<_>>()
        );
    }
}

use ao_data::consts::{class, heading};
use ao_game::inv::Obj;

/// `GetTickCount` controlado por el test.
fn reloj(s: &mut Srv) -> Arc<AtomicU32> {
    let r = Arc::new(AtomicU32::new(1_000_000));
    let c = r.clone();
    s.w.ticks = Box::new(move || c.load(Ordering::SeqCst));
    r
}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}

impl Srv {
    /// Manda `p` por `conn` y devuelve los paquetes que recibió `mira`.
    fn enviar_p(&mut self, conn: i32, p: &ClientPacket, mira: i32) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.paquetes(mira)
    }

    /// Una vuelta de `GameTimer` (40 ms) para `ui`.
    fn tick(&mut self, r: &AtomicU32, ui: i16, n: u32) {
        for _ in 0..n {
            r.fetch_add(40, Ordering::SeqCst);
            self.w.game_timer_user(ui).unwrap();
        }
    }

    fn dar(&mut self, ui: i16, objs: &[(i16, i16)]) {
        let u = &mut self.w.users[ui as usize];
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.weapon_eqp_slot = 0;
        u.invent.municion_eqp_obj_index = 0;
        u.invent.municion_eqp_slot = 0;
        u.invent.armour_eqp_obj_index = 0;
        u.invent.armour_eqp_slot = 0;
        u.invent.escudo_eqp_obj_index = 0;
        u.invent.casco_eqp_obj_index = 0;
        u.invent.anillo_eqp_obj_index = 0;
        for &(oi, cant) in objs {
            assert!(self.w.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: cant }));
        }
    }

    /// Plaza de radio 3 de un mapa inseguro (PK) sin triggers ni magia prohibida.
    fn plaza_pk(&self) -> WorldPos {
        self.plaza_donde(|mi| {
            mi.pk && mi.magia_sin_efecto == 0 && !mi.zona.trim().eq_ignore_ascii_case("DUNGEON")
        }, true)
    }

    /// Plaza de radio 3 sin triggers en el primer mapa que cumpla `cond`.
    fn plaza_donde(&self, cond: impl Fn(&ao_data::maps::MapInfo) -> bool, sin_trigger: bool) -> WorldPos {
        for map in 1..=self.w.data.num_maps {
            let Ok(mi) = self.w.map_info(map) else { continue };
            if !cond(mi) {
                continue;
            }
            let r = if sin_trigger { 3 } else { 1 };
            for y in 15..=85 {
                for x in 15..=85 {
                    let ok = (-r..=r).all(|dy| {
                        (-r..=r).all(|dx| {
                            self.w.legal_pos(map, x + dx, y + dy, false, true).unwrap_or(false)
                                && (!sin_trigger || self.w.tile(map, x + dx, y + dy).map(|t| t.trigger == 0).unwrap_or(false))
                        })
                    });
                    if ok {
                        return WorldPos { map, x, y };
                    }
                }
            }
        }
        panic!("sin mapa con plaza libre");
    }
}

/// Draco (`ReapareceMin=30`, tiene hechizos).
const JEFE: i16 = 547;
/// Criatura común a la que sí se paraliza.
const LOBO: i16 = 545;
const ORBE_INHIBICION: i16 = 651;

/// Un jefe en `p` y un guerrero de nivel 50 pegado a él, al oeste, mirándolo.
struct Escena {
    r: Arc<AtomicU32>,
    c: i32,
    ui: i16,
    jefe: i16,
    p: WorldPos,
}

fn escena(s: &mut Srv, clase: u8, npc: i16) -> Escena {
    let r = reloj(s);
    let (c, ui) = s.pj(1, "Tanque", clase, 50);
    s.bando(ui, Faccion::Real);
    let p = s.plaza_pk();
    // Sin las criaturas del mapa.
    for ni in 1..=s.w.last_npc {
        if s.w.npcs[ni as usize].flags.npc_active && s.w.npcs[ni as usize].pos.map == p.map {
            s.w.quitar_npc(ni);
        }
    }
    let jefe = s.w.spawn_npc(npc, WorldPos { x: p.x + 1, ..p }, false, false).unwrap();
    assert_eq!(s.w.npcs[jefe as usize].pos, WorldPos { x: p.x + 1, ..p });
    s.llevar(ui, p);
    s.w.users[ui as usize].ch.heading = heading::EAST as i32;
    s.drain(c);
    Escena { r, c, ui, jefe, p }
}

fn quieto(s: &Srv, ni: i16) -> bool {
    let f = &s.w.npcs[ni as usize].flags;
    f.paralizado != 0 || f.inmovilizado != 0
}

/// Pega `n` golpes con Artes Marciales en 100 (1 de cada 4 dejaba quieta a la criatura).
fn pegar(s: &mut Srv, e: &Escena, n: u32) {
    s.w.users[e.ui as usize].stats.user_skills = [100; 27];
    for _ in 0..n {
        let ni = e.jefe as usize;
        // Que no se muera de un golpe.
        s.w.npcs[ni].stats.max_hp = 1_000_000;
        s.w.npcs[ni].stats.min_hp = 1_000_000;
        s.w.users[e.ui as usize].stats.min_sta = s.w.users[e.ui as usize].stats.max_sta;
        e.r.fetch_add(3000, Ordering::SeqCst);
        s.w.usuario_ataca_npc(e.ui, e.jefe).unwrap();
        if quieto(s, e.jefe) {
            return;
        }
    }
}

#[test]
fn un_jefe_no_queda_quieto_por_los_golpes() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, JEFE);
    assert!(s.w.es_jefe(e.jefe));
    pegar(&mut s, &e, 80);
    assert!(!quieto(&s, e.jefe));
}

#[test]
fn apagado_los_golpes_lo_dejan_quieto_como_en_el_vb6() {
    let mut s = Srv::nuevo("jefes_para_grupos = false");
    let e = escena(&mut s, class::GUERRERO, JEFE);
    assert!(!s.w.es_jefe(e.jefe));
    pegar(&mut s, &e, 80);
    assert!(quieto(&s, e.jefe));
}

#[test]
fn a_una_criatura_comun_los_golpes_la_siguen_frenando() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, LOBO);
    assert!(!s.w.es_jefe(e.jefe));
    assert!(!s.w.npc_inmune_a_paralisis(e.jefe));
    pegar(&mut s, &e, 80);
    assert!(quieto(&s, e.jefe));
}

#[test]
fn todos_los_que_reaparecen_solos_son_inmunes() {
    let s = Srv::nuevo("");
    let mut n = 0;
    for ni in 1..=s.w.last_npc {
        let x = &s.w.npcs[ni as usize];
        if x.flags.npc_active && x.flags.reaparece_min > 0 {
            assert!(s.w.npc_inmune_a_paralisis(ni), "{}", x.name);
            n += 1;
        }
    }
    assert!(n >= 9, "{n} jefes en el mundo");
}

/// Vida que le saca el jefe a `ui` en `turnos` turnos de IA (curándolo entre uno y otro).
fn dano_en(s: &mut Srv, e: &Escena, ui: i16, turnos: u32) -> i32 {
    let mut total = 0;
    for _ in 0..turnos {
        let u = &mut s.w.users[ui as usize].stats;
        u.min_hp = u.max_hp;
        let antes = u.min_hp as i32;
        s.w.npcs[e.jefe as usize].can_attack = 1;
        e.r.fetch_add(1600, Ordering::SeqCst);
        s.w.npc_ai(e.jefe);
        total += antes - s.w.users[ui as usize].stats.min_hp as i32;
        s.w.users[ui as usize].flags.muerto = 0;
    }
    total
}

#[test]
fn un_jefe_ve_a_los_invisibles() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, JEFE);
    s.w.users[e.ui as usize].flags.invisible = 1;
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(e.ui));
    let ui = e.ui;
    let mut dano = 0;
    for _ in 0..30 {
        s.w.users[ui as usize].flags.invisible = 1;
        dano += dano_en(&mut s, &e, ui, 1);
    }
    assert!(dano > 0);
}

#[test]
fn la_orbe_de_inhibicion_no_frena_los_hechizos_de_un_jefe() {
    // Parado lejos sólo le puede llegar un hechizo.
    let probar = |s: &mut Srv| {
        let e = escena(s, class::GUERRERO, JEFE);
        s.dar(e.ui, &[(ORBE_INHIBICION, 1)]);
        let lejos = WorldPos { x: e.p.x - 2, ..e.p };
        s.llevar(e.ui, lejos);
        let mut dano = 0;
        for _ in 0..40 {
            let ni = e.jefe as usize;
            // Lo deja en su lugar: acá importa el hechizo, no que se acerque.
            s.w.npcs[ni].can_attack = 1;
            s.w.npcs[ni].hechizos_sin_control = 10;
            let u = &mut s.w.users[e.ui as usize];
            u.stats.min_hp = u.stats.max_hp;
            e.r.fetch_add(1600, Ordering::SeqCst);
            s.w.npc_lanza_un_spell(e.jefe, e.ui).unwrap();
            let u = &mut s.w.users[e.ui as usize];
            dano += (u.stats.max_hp - u.stats.min_hp) as i32;
            u.flags.muerto = 0;
        }
        dano
    };
    assert!(probar(&mut Srv::nuevo("")) > 0);
    // Sin la opción alcanza con llevarla, como en el VB6 (AI_NPC.bas:859).
    assert_eq!(probar(&mut Srv::nuevo("jefes_para_grupos = false")), 0);
}

#[test]
fn ataca_al_que_mas_dano_le_hizo_y_el_de_al_lado_pesa_mas() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, JEFE);
    let (_, mago) = s.pj(2, "Maguito", class::MAGO, 50);
    s.bando(mago, Faccion::Real);
    s.llevar(mago, WorldPos { x: e.p.x - 2, ..e.p });
    // Nadie le pegó: el más cercano.
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(e.ui));
    s.w.sumar_amenaza(e.jefe, mago, 1000);
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(mago));
    // El guerrero hace menos daño pero está pegado: lo retiene.
    s.w.sumar_amenaza(e.jefe, e.ui, 400);
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(e.ui));
    s.w.sumar_amenaza(e.jefe, mago, 1000);
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(mago));
    // Un golpe, aunque falle, también suma.
    s.w.amenaza_por_golpe(e.jefe, e.ui);
    s.w.amenaza_por_golpe(e.jefe, e.ui);
    s.w.amenaza_por_golpe(e.jefe, e.ui);
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(e.ui));
    // El que muere deja de contar, y si vuelve empieza de cero.
    s.w.users[e.ui as usize].flags.muerto = 1;
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(mago));
    s.w.users[e.ui as usize].flags.muerto = 0;
    assert_eq!(s.w.objetivo_de_jefe(e.jefe), Some(mago));
    // El mago lejos no recibe golpes: sólo hechizos. El que está al lado y retiene, sí.
    s.w.sumar_amenaza(e.jefe, e.ui, 100_000);
    let ui = e.ui;
    assert!(dano_en(&mut s, &e, ui, 60) > 0);
}

#[test]
fn el_veneno_a_un_jefe_no_saca_un_porcentaje_de_la_vida() {
    let dano = |npc: i16, compat: &str| {
        let mut s = Srv::nuevo(compat);
        let e = escena(&mut s, class::GUERRERO, npc);
        let ni = e.jefe as usize;
        s.w.npcs[ni].flags.envenenado = 5;
        s.w.npcs[ni].contadores.veneno_restante = 30_000;
        let antes = s.w.npcs[ni].stats.min_hp;
        for _ in 0..2000 {
            s.w.efecto_veneno_npc(e.jefe);
        }
        (antes - s.w.npcs[ni].stats.min_hp) as i64
    };
    let (con, sin) = (dano(JEFE, ""), dano(JEFE, "jefes_para_grupos = false"));
    assert!(con * 20 < sin, "con {con}, sin {sin}");
}

/// Los golpes de los jefes dejan pelear a un grupo de nivel 50 (un guerrero tiene unos 490 de
/// vida) y ninguno mata de un golpe.
#[test]
fn ningun_jefe_mata_de_un_golpe() {
    let s = Srv::nuevo("");
    for ni in 1..=s.w.last_npc {
        let x = &s.w.npcs[ni as usize];
        if x.flags.npc_active && x.flags.reaparece_min > 0 {
            assert!(x.stats.max_hit <= 430, "{}: {}", x.name, x.stats.max_hit);
        }
    }
}

/// El oro de un jefe se reparte entre los que lo pelearon y sus compañeros de party, aunque el que
/// cura no haya hecho daño. Uno que pasó y pegó una vez no cobra.
#[test]
fn el_oro_de_un_jefe_se_reparte() {
    let oro = |compat: &str| {
        let mut s = Srv::nuevo(compat);
        let e = escena(&mut s, class::GUERRERO, JEFE);
        let mut otros = Vec::new();
        for (k, (nombre, clase)) in [("Cura", class::CLERIGO), ("Mago", class::MAGO), ("Curioso", class::MAGO)].iter().enumerate() {
            let (_, u) = s.pj(2 + k as i32, nombre, *clase, 50);
            s.bando(u, Faccion::Real);
            s.llevar(u, WorldPos { y: e.p.y + 1 + k as i16, ..e.p });
            otros.push(u);
        }
        let u = &mut s.w.users[e.ui as usize];
        u.stats.user_atributos[3] = 18;
        u.stats.user_skills[16] = 100;
        s.w.crear_party(e.ui).unwrap();
        s.w.users[otros[0] as usize].flags.target_user = e.ui;
        s.w.solicitar_ingreso_a_party(otros[0]).unwrap();
        s.w.handle_party_accept_member(e.ui, "Cura").unwrap();
        assert_eq!(s.w.users[otros[0] as usize].party_index, s.w.users[e.ui as usize].party_index);
        s.w.sumar_amenaza(e.jefe, e.ui, 50_000);
        s.w.sumar_amenaza(e.jefe, otros[1], 60_000);
        s.w.sumar_amenaza(e.jefe, otros[2], 500);
        let todos = [otros[1], e.ui, otros[0], otros[2]];
        let antes = todos.map(|u| s.w.users[u as usize].stats.gld);
        let total = s.w.npcs[e.jefe as usize].give_gld;
        s.w.muere_npc(e.jefe, otros[1]);
        let mut gano = [0; 4];
        for (k, u) in todos.iter().enumerate() {
            gano[k] = s.w.users[*u as usize].stats.gld - antes[k];
        }
        (total, gano)
    };
    let (total, gano) = oro("");
    assert_eq!(gano, [total / 3, total / 3, total / 3, 0]);
    let (total, gano) = oro("jefes_para_grupos = false");
    assert_eq!(gano, [total, 0, 0, 0]);
}
