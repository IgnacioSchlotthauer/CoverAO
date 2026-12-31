//! D-524 (P-131, P-132; `jefes.rs`): a los jefes no los dejan quietos los golpes, y los hechizos apenas (D-593); ven a los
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

// D-535: jefes que llaman criaturas (`invocadores.rs`).

/// Bruja de Huesos: 3 esqueletos que la protegen; los suelta cada 12 s y llama a los 25 s de quedar sola.
const BRUJA: i16 = 646;
/// Tejedora: 4 crías que la curan, 3 ‰ de su vida por segundo cada una.
const TEJEDORA: i16 = 648;
/// Centurión Maldito: 2 legionarios al bajar a 75, 50 y 25 % de vida.
const CENTURION: i16 = 650;

fn llamadas(s: &Srv, e: &Escena) -> Vec<i16> {
    (1..=s.w.last_npc)
        .filter(|&k| s.w.npcs[k as usize].flags.npc_active && s.w.npcs[k as usize].maestro_npc == e.jefe)
        .collect()
}

/// Pasan `ms` y le toca un turno al jefe; el jugador queda sano y en su lugar.
fn turno(s: &mut Srv, e: &Escena, ms: u32) -> Vec<ServerPacket> {
    e.r.fetch_add(ms, Ordering::SeqCst);
    s.w.npcs[e.jefe as usize].can_attack = 1;
    s.w.npc_ai(e.jefe);
    let st = &mut s.w.users[e.ui as usize].stats;
    st.min_hp = st.max_hp;
    s.paquetes(e.c)
}

fn vida_al(s: &mut Srv, e: &Escena, porciento: i32) -> i32 {
    let st = &mut s.w.npcs[e.jefe as usize].stats;
    st.min_hp = st.max_hp / 100 * porciento;
    st.min_hp
}

fn matar_llamadas(s: &mut Srv, e: &Escena) {
    for k in llamadas(s, e) {
        s.w.muere_npc(k, e.ui);
    }
    assert!(llamadas(s, e).is_empty() && s.w.npcs[e.jefe as usize].mascotas == 0);
}

fn exclama(ps: &[ServerPacket], texto: &str) -> bool {
    ps.iter().any(|p| matches!(p, ServerPacket::ChatOverHead { chat, .. } if chat.contains(texto)))
}

#[test]
fn mientras_le_queden_criaturas_a_la_bruja_no_le_entra_nada() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    s.w.users[e.ui as usize].stats.user_skills = [100; 27];
    let ps = turno(&mut s, &e, 400);
    assert!(exclama(&ps, "huesos"));
    let ellas = llamadas(&s, &e);
    assert_eq!((ellas.len(), s.w.npcs[e.jefe as usize].mascotas), (3, 3));

    let antes = s.w.npcs[e.jefe as usize].stats.min_hp;
    let golpes = |s: &mut Srv| {
        for _ in 0..20 {
            s.w.users[e.ui as usize].stats.min_sta = s.w.users[e.ui as usize].stats.max_sta;
            e.r.fetch_add(3000, Ordering::SeqCst);
            s.w.usuario_ataca_npc(e.ui, e.jefe).unwrap();
        }
        s.drain(e.c)
    };
    assert!(dice(&golpes(&mut s), "no le entra nada"));
    assert_eq!(s.w.npcs[e.jefe as usize].stats.min_hp, antes);
    assert!(!s.w.puede_atacar_npc(e.ui, e.jefe).unwrap(), "tampoco con hechizos ni flechas");
    assert!(s.w.puede_atacar_npc(e.ui, ellas[0]).unwrap());

    // Matarlas no da nada; al quedar sola lo dice y se le puede pegar.
    let (exp, oro) = (s.w.users[e.ui as usize].stats.exp, s.w.users[e.ui as usize].stats.gld);
    matar_llamadas(&mut s, &e);
    let u = &s.w.users[e.ui as usize].stats;
    assert_eq!((u.exp, u.gld), (exp, oro));
    let ps = turno(&mut s, &e, 400);
    assert!(exclama(&ps, "¡No!"));
    golpes(&mut s);
    assert!(s.w.npcs[e.jefe as usize].stats.min_hp < antes);
}

#[test]
fn vuelve_a_llamar_cuando_paso_un_rato_sola_y_al_final_a_una_mas() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    turno(&mut s, &e, 400);
    matar_llamadas(&mut s, &e);
    turno(&mut s, &e, 400);
    turno(&mut s, &e, 24_000);
    assert_eq!(llamadas(&s, &e).len(), 0);
    turno(&mut s, &e, 1_500);
    assert_eq!(llamadas(&s, &e).len(), 3);
    matar_llamadas(&mut s, &e);
    vida_al(&mut s, &e, 20);
    turno(&mut s, &e, 400);
    turno(&mut s, &e, 25_500);
    assert_eq!(llamadas(&s, &e).len(), 4);
}

#[test]
fn les_saca_la_paralisis_de_vez_en_cuando() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    turno(&mut s, &e, 400);
    let ellas = llamadas(&s, &e);
    for &k in &ellas {
        let n = &mut s.w.npcs[k as usize];
        (n.flags.paralizado, n.contadores.paralisis) = (1, 500);
    }
    turno(&mut s, &e, 11_000);
    assert!(ellas.iter().all(|&k| quieto(&s, k)), "todavía no");
    let ps = turno(&mut s, &e, 1_500);
    assert!(exclama(&ps, "inútiles"));
    assert!(!ellas.iter().any(|&k| quieto(&s, k)));
}

#[test]
fn las_crias_curan_a_la_tejedora_y_a_ella_se_le_puede_pegar() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, TEJEDORA);
    turno(&mut s, &e, 400);
    assert_eq!(llamadas(&s, &e).len(), 4);
    assert!(s.w.puede_atacar_npc(e.ui, e.jefe).unwrap());
    let (antes, max) = (vida_al(&mut s, &e, 50), s.w.npcs[e.jefe as usize].stats.max_hp);
    turno(&mut s, &e, 2_100);
    assert_eq!(s.w.npcs[e.jefe as usize].stats.min_hp, antes + max * 3 * 2 * 4 / 1000);
    matar_llamadas(&mut s, &e);
    let antes = s.w.npcs[e.jefe as usize].stats.min_hp;
    turno(&mut s, &e, 2_100);
    assert_eq!(s.w.npcs[e.jefe as usize].stats.min_hp, antes);
}

#[test]
fn el_centurion_llama_al_perder_vida() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, CENTURION);
    for (porciento, cuantas) in [(100, 0), (76, 0), (75, 2), (60, 0), (50, 2), (40, 0), (25, 3), (10, 0)] {
        vida_al(&mut s, &e, porciento);
        turno(&mut s, &e, 60_000);
        assert_eq!(llamadas(&s, &e).len(), cuantas, "con {porciento} %");
        matar_llamadas(&mut s, &e);
        turno(&mut s, &e, 400);
    }
}

#[test]
fn las_que_llamo_se_van_con_el_jefe_y_vuelven_si_se_alejan() {
    let mut s = Srv::nuevo("jefes_que_invocan = true");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    turno(&mut s, &e, 400);
    let k = llamadas(&s, &e)[0] as usize;
    s.w.npcs[k].stats.min_hp = 7;
    // Como si se la hubieran llevado: el jefe la mira desde lejos.
    s.w.npcs[k].pos.x += 30;
    let lejos = s.w.npcs[k].pos;
    s.w.tile_mut(lejos.map, lejos.x, lejos.y).unwrap().npc_index = k as i16;
    s.w.tile_mut(lejos.map, lejos.x - 30, lejos.y).unwrap().npc_index = 0;
    turno(&mut s, &e, 400);
    let ellas = llamadas(&s, &e);
    let jefe = s.w.npcs[e.jefe as usize].pos;
    assert_eq!((ellas.len(), s.w.npcs[e.jefe as usize].mascotas), (3, 3));
    assert!(ellas.iter().all(|&k| (s.w.npcs[k as usize].pos.x - jefe.x).abs() <= 11));
    assert!(ellas.iter().any(|&k| s.w.npcs[k as usize].stats.min_hp == 7), "con la vida que tenía");

    s.w.muere_npc(e.jefe, e.ui);
    assert!(!ellas.iter().any(|&k| s.w.npcs[k as usize].flags.npc_active));
}

#[test]
fn apagado_no_llama_a_nadie() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    for _ in 0..5 {
        turno(&mut s, &e, 60_000);
    }
    assert!(llamadas(&s, &e).is_empty());
    assert!(s.w.puede_atacar_npc(e.ui, e.jefe).unwrap());
}

#[test]
fn las_que_llaman_los_jefes_no_dan_nada() {
    let mut s = Srv::nuevo("");
    let p = s.plaza_pk();
    let mut vistos = 0;
    for n in 500..=700 {
        let ni = s.w.open_npc(n, false).unwrap();
        if ni <= 0 {
            continue;
        }
        let i = s.w.npcs[ni as usize].invoca.clone();
        s.w.npcs[ni as usize].flags.npc_active = false;
        if i.npc == 0 {
            continue;
        }
        vistos += 1;
        assert!(i.cuantos > 0 && i.cada >= 0, "{n}");
        let k = s.w.spawn_npc(i.npc, p, false, false).unwrap();
        let a = &s.w.npcs[k as usize];
        assert!(k > 0 && a.hostile != 0 && a.flags.reaparece_min == 0, "{n}");
        assert_eq!((a.give_exp, a.give_gld, a.invent.nro_items), (0, 0, 0), "{n}");
        s.w.quitar_npc(k);
    }
    assert_eq!(vistos, 7);
}

/// El VB6 tiraba la parálisis de las Artes después del golpe que mata, y le caía a la que naciera en
/// ese lugar de la lista (SistemaCombate.bas:717). A un jefe lo dejaba quieto toda la pelea.
#[test]
fn el_golpe_que_mata_no_deja_quieto_al_que_nace_despues() {
    let mut s = Srv::nuevo("");
    let mut e = escena(&mut s, class::GUERRERO, JEFE);
    s.w.users[e.ui as usize].stats.user_skills = [100; 27];
    for _ in 0..40 {
        for _ in 0..200 {
            s.w.npcs[e.jefe as usize].stats.min_hp = 1;
            s.w.users[e.ui as usize].stats.min_sta = s.w.users[e.ui as usize].stats.max_sta;
            e.r.fetch_add(3000, Ordering::SeqCst);
            s.w.usuario_ataca_npc(e.ui, e.jefe).unwrap();
            if !s.w.npcs[e.jefe as usize].flags.npc_active {
                break;
            }
        }
        let nuevo = s.w.spawn_npc(JEFE, WorldPos { x: e.p.x + 1, ..e.p }, false, false).unwrap();
        assert_eq!(nuevo, e.jefe, "nace en el mismo lugar de la lista");
        assert!(!quieto(&s, nuevo));
        e.jefe = nuevo;
    }
}

// D-536: ataques de los jefes en el piso (`zonas.rs`).

impl Srv {
    /// Pasan `ms` de a 40, como en el servidor, sin que nadie piense.
    fn corre(&mut self, r: &AtomicU32, ms: u32) {
        for _ in 0..ms.div_ceil(40) {
            r.fetch_add(40, Ordering::SeqCst);
            self.w.game_timer();
        }
    }
}

/// El jefe marca su primera zona sobre el jugador.
fn marca(s: &mut Srv, e: &Escena) -> ao_game::zonas::Zona {
    turno(s, e, 400);
    for _ in 0..40 {
        // La Bruja y el Heraldo llaman primero.
        matar_llamadas(s, e);
        turno(s, e, 400);
        if let Some(z) = s.w.zonas.first() {
            return z.clone();
        }
    }
    panic!("no marcó nada");
}

fn sano(s: &mut Srv, ui: i16) -> i32 {
    let st = &mut s.w.users[ui as usize].stats;
    st.min_hp = st.max_hp;
    st.max_hp as i32
}

fn perdio(s: &Srv, ui: i16) -> i32 {
    let st = &s.w.users[ui as usize].stats;
    (st.max_hp - st.min_hp) as i32
}

#[test]
fn la_zona_avisa_y_recien_despues_cae() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, TEJEDORA);
    let z = marca(&mut s, &e);
    let yo = s.w.users[e.ui as usize].pos;
    assert!(z.baldosas.contains(&(yo.x as u8, yo.y as u8)) && !z.cayo);
    assert!(z.baldosas.iter().all(|&(x, y)| s.w.tile(z.map, x as i16, y as i16).unwrap().blocked == 0));
    // Mientras espera, el jefe no pega ni camina.
    let max = sano(&mut s, e.ui);
    let antes = s.w.npcs[e.jefe as usize].pos;
    for _ in 0..3 {
        s.w.npcs[e.jefe as usize].can_attack = 1;
        s.w.npc_ai(e.jefe);
    }
    s.corre(&e.r, 1900);
    assert_eq!((perdio(&s, e.ui), s.w.npcs[e.jefe as usize].pos), (0, antes));
    s.corre(&e.r, 120);
    // Puede haber entrado ya el primer segundo de veneno.
    assert!([max * 8 / 100, max * 8 / 100 + max * 2 / 100].contains(&perdio(&s, e.ui)));
    assert!(s.w.users[e.ui as usize].flags.envenenado > 0);
    // El charco queda 3 s y el veneno sigue hasta curarse.
    s.corre(&e.r, 2_000);
    let va = perdio(&s, e.ui);
    assert!(va >= max * 8 / 100 + max * 2 / 100, "{va} de {max}");
    s.w.users[e.ui as usize].flags.envenenado = 0;
    s.corre(&e.r, 2_000);
    s.w.users[e.ui as usize].flags.envenenado = 0;
    assert!(s.w.zonas.is_empty(), "el charco se fue");
    sano(&mut s, e.ui);
    s.corre(&e.r, 3_000);
    assert_eq!(perdio(&s, e.ui), 0, "curado, no saca más");
}

#[test]
fn el_que_sale_a_tiempo_no_pierde_nada() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, TEJEDORA);
    let z = marca(&mut s, &e);
    sano(&mut s, e.ui);
    let yo = s.w.users[e.ui as usize].pos;
    let afuera = (1..=6)
        .flat_map(|d| [(yo.x - d, yo.y), (yo.x, yo.y - d), (yo.x, yo.y + d)])
        .find(|&(x, y)| !z.baldosas.contains(&(x as u8, y as u8)) && s.w.legal_pos(yo.map, x, y, false, true).unwrap())
        .unwrap();
    s.llevar(e.ui, WorldPos { map: yo.map, x: afuera.0, y: afuera.1 });
    s.w.users[e.ui as usize].flags.envenenado = 0; // D-646: sus golpes también envenenan
    s.corre(&e.r, 4_000);
    assert_eq!(perdio(&s, e.ui), 0);
    assert_eq!(s.w.users[e.ui as usize].flags.envenenado, 0);
}

#[test]
fn al_paralizado_le_hace_la_mitad_y_al_staff_nada() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, CENTURION);
    marca(&mut s, &e);
    let max = sano(&mut s, e.ui);
    let u = &mut s.w.users[e.ui as usize];
    (u.flags.paralizado, u.counters.paralisis) = (1, 5_000);
    s.corre(&e.r, 2_000);
    assert_eq!(perdio(&s, e.ui), max * 5 / 100);

    s.w.users[e.ui as usize].flags.paralizado = 0;
    s.w.users[e.ui as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.w.npcs[e.jefe as usize].zona.ultimo = None;
    marca(&mut s, &e);
    sano(&mut s, e.ui);
    s.corre(&e.r, 2_000);
    assert_eq!(perdio(&s, e.ui), 0);
}

#[test]
fn a_dos_que_estan_juntos_les_cae_una_sola_vez() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, 511); // Dragón Legendario: a los pies de cada uno
    let (_, otro) = s.pj(2, "Otro", class::MAGO, 50);
    s.bando(otro, Faccion::Real);
    s.llevar(otro, WorldPos { x: e.p.x, y: e.p.y + 1, ..e.p });
    // Sin equipo no le aguanta los golpes hasta la primera marca.
    for u in [e.ui, otro] {
        s.w.users[u as usize].stats.max_hp = 20_000;
        sano(&mut s, u);
    }
    let z = marca(&mut s, &e);
    assert_eq!(s.w.zonas.len(), 1);
    assert!([0, 1].iter().all(|d| z.baldosas.contains(&(e.p.x as u8, (e.p.y + d) as u8))));
    assert!((10..=18).contains(&z.baldosas.len()), "{}", z.baldosas.len());
    let max = [e.ui, otro].map(|u| sano(&mut s, u));
    s.corre(&e.r, 1_960);
    assert_eq!([e.ui, otro].map(|u| perdio(&s, u)), max.map(|m| m * 10 / 100));
}

#[test]
fn la_bruja_ciega_un_rato() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, BRUJA);
    marca(&mut s, &e);
    sano(&mut s, e.ui);
    s.paquetes(e.c);
    s.corre(&e.r, 2_120);
    assert!(s.paquetes(e.c).iter().any(|p| matches!(p, ServerPacket::Blind)));
    s.corre(&e.r, 3_000);
    assert_eq!(s.w.users[e.ui as usize].flags.ceguera, 1);
    s.corre(&e.r, 700);
    assert_eq!(s.w.users[e.ui as usize].flags.ceguera, 0);
    assert!(s.paquetes(e.c).iter().any(|p| matches!(p, ServerPacket::BlindNoMore)));
}

#[test]
fn enfurecido_marca_mas_seguido_y_muerto_se_borra_todo() {
    let mut s = Srv::nuevo("jefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, CENTURION);
    let cuanto_tarda = |s: &mut Srv| {
        s.w.zonas.clear();
        (1..100).find(|_| {
            turno(s, &e, 400);
            !s.w.zonas.is_empty()
        })
    };
    marca(&mut s, &e);
    let normal = cuanto_tarda(&mut s).unwrap();
    vida_al(&mut s, &e, 20);
    s.w.zonas.clear();
    let ps = turno(&mut s, &e, 400);
    assert!(exclama(&ps, "¡Por la legión!"));
    turno(&mut s, &e, 400);
    assert_eq!(s.w.zonas.len(), 1, "enseguida tira uno");
    let furioso = cuanto_tarda(&mut s).unwrap();
    assert!((49..=51).contains(&normal) && (33..=35).contains(&furioso), "{normal} y {furioso} turnos de 400 ms");

    // Con el cliente nuevo: la marca viaja y al morir el jefe se borra.
    let u = &mut s.w.users[e.ui as usize];
    (u.cliente_nuevo, u.cliente_nuevo_version) = (true, ao_protocol::VERSION_CLIENTE_NUEVO);
    s.w.take_outbox();
    s.w.zonas.clear();
    s.w.npcs[e.jefe as usize].zona.ultimo = Some(0);
    s.w.npcs[e.jefe as usize].can_attack = 1;
    s.w.npc_ai(e.jefe);
    let z = s.w.zonas[0].clone();
    let espero = |aviso_ms, dura_ms, baldosas| ao_protocol::PaqueteExtra::Zona { id: z.id, tipo: 4, aviso_ms, dura_ms, baldosas }.bytes();
    let mandado = |s: &mut Srv| -> Vec<u8> {
        s.w.flush_buffer(e.ui);
        s.w.take_outbox().into_iter().filter_map(|c| match c { NetCmd::Send(k, b) if k == e.c => Some(b), _ => None }).flatten().collect()
    };
    let tiene = |todo: &[u8], b: &[u8]| todo.windows(b.len()).any(|w| w == b);
    assert!(tiene(&mandado(&mut s), &espero(1800, 0, z.baldosas.clone())));
    s.w.quitar_npc(e.jefe);
    s.corre(&e.r, 40);
    assert!(s.w.zonas.is_empty() && tiene(&mandado(&mut s), &espero(0, 0, vec![])));
}

#[test]
fn apagadas_las_zonas_no_marca() {
    let mut s = Srv::nuevo("jefes_ataques_zona = false\njefes_que_invocan = false");
    let e = escena(&mut s, class::GUERRERO, TEJEDORA);
    for _ in 0..100 {
        turno(&mut s, &e, 400);
    }
    assert!(s.w.zonas.is_empty());
}

// D-537: criaturas comunes que pelean distinto (`astutas.rs`).

const LOBO_INVERNAL: i16 = 580;
const BANDIDO: i16 = 530;
const LA_BRUJA: i16 = 550;
const CHAMAN: i16 = 603;

/// Una criatura en `(dx, dy)` del jugador, pensando desde cero.
fn criatura(s: &mut Srv, e: &Escena, n: i16, dx: i16, dy: i16) -> i16 {
    let yo = s.w.users[e.ui as usize].pos;
    let ni = s.w.spawn_npc(n, WorldPos { x: yo.x + dx, y: yo.y + dy, ..yo }, false, false).unwrap();
    assert!(ni > 0);
    ni
}

fn a_que_distancia(s: &Srv, ni: i16, ui: i16) -> i16 {
    let (a, b) = (s.w.npcs[ni as usize].pos, s.w.users[ui as usize].pos);
    (a.x - b.x).abs().max((a.y - b.y).abs())
}

/// Un jugador solo en un mapa abierto (el jefe de la escena se saca).
fn solo(compat: &str) -> (Srv, Escena) {
    let mut s = Srv::nuevo(compat);
    let e = escena(&mut s, class::GUERRERO, JEFE);
    s.w.quitar_npc(e.jefe);
    // Que no se metan las del mapa.
    let map = s.w.users[e.ui as usize].pos.map;
    for k in 1..=s.w.last_npc {
        if s.w.npcs[k as usize].flags.npc_active && s.w.npcs[k as usize].pos.map == map {
            s.w.quitar_npc(k);
        }
    }
    (s, e)
}

fn piensa(s: &mut Srv, e: &Escena, veces: u32) {
    for _ in 0..veces {
        e.r.fetch_add(380, Ordering::SeqCst);
        sano(s, e.ui);
        s.w.timer_ai();
    }
}

#[test]
fn el_lobo_llama_a_dos_de_los_suyos() {
    for (compat, cuantos) in [("", 2), ("criaturas_astutas = false", 0)] {
        let (mut s, e) = solo(compat);
        let uno = criatura(&mut s, &e, LOBO_INVERNAL, 1, 0);
        let otros: Vec<i16> = (0..4).map(|k| criatura(&mut s, &e, LOBO_INVERNAL, 2, k - 2)).collect();
        let jabali = criatura(&mut s, &e, 557, 0, 2);
        s.w.npc_atacado(uno, e.ui).unwrap();
        let avisados = otros.iter().filter(|&&k| s.w.npcs[k as usize].flags.attacked_by == e.ui).count();
        assert_eq!(avisados, cuantos);
        assert_eq!(s.w.npcs[jabali as usize].flags.attacked_by, 0);
        // Los avisados no llaman a otros.
        for &k in &otros {
            if s.w.npcs[k as usize].flags.attacked_by == e.ui {
                s.w.npc_atacado(k, e.ui).unwrap();
            }
        }
        assert_eq!(otros.iter().filter(|&&k| s.w.npcs[k as usize].flags.attacked_by == e.ui).count(), cuantos);
    }
}

#[test]
fn la_bruja_comun_retrocede() {
    let lejos = |compat: &str| {
        let (mut s, e) = solo(compat);
        let b = criatura(&mut s, &e, LA_BRUJA, 1, 0);
        (0..30).map(|_| { piensa(&mut s, &e, 1); a_que_distancia(&s, b, e.ui) }).max().unwrap()
    };
    assert!(lejos("") >= 3);
    assert_eq!(lejos("criaturas_astutas = false"), 1);
}

#[test]
fn el_bandido_escapa_una_sola_vez() {
    let (mut s, e) = solo("");
    let b = criatura(&mut s, &e, BANDIDO, 1, 0);
    s.w.npc_atacado(b, e.ui).unwrap();
    piensa(&mut s, &e, 3);
    assert_eq!(a_que_distancia(&s, b, e.ui), 1, "sano, pelea");
    s.w.npcs[b as usize].stats.min_hp = s.w.npcs[b as usize].stats.max_hp / 6;
    piensa(&mut s, &e, 3);
    assert!(a_que_distancia(&s, b, e.ui) >= 2, "escapa");
    piensa(&mut s, &e, 8);
    // Se fue de la vista: el jugador lo alcanza.
    let donde = s.w.npcs[b as usize].pos;
    let p = s.libre(donde.map, Some(WorldPos { y: donde.y - 2, ..donde }));
    s.llevar(e.ui, p);
    s.w.npc_atacado(b, e.ui).unwrap();
    piensa(&mut s, &e, 25);
    assert_eq!(a_que_distancia(&s, b, e.ui), 1, "no escapa más");
}

#[test]
fn la_bruja_comun_se_suelta_de_la_paralisis() {
    let cuanto = |compat: &str| {
        let (mut s, e) = solo(compat);
        let b = criatura(&mut s, &e, LA_BRUJA, 3, 0);
        let n = &mut s.w.npcs[b as usize];
        (n.flags.paralizado, n.contadores.paralisis) = (1, 500);
        s.w.avisar_estado_npc(b);
        let (ms, _) = s.w.estado_npc_ms(b);
        s.paquetes(e.c);
        let mut tics = 0;
        while quieto(&s, b) {
            piensa(&mut s, &e, 1);
            tics += 1;
        }
        assert_eq!(ms, tics * 380, "lo que muestra es lo que dura");
        (ms, exclama(&s.paquetes(e.c), "AN HOAX VORP"))
    };
    let (ms, dijo) = cuanto("");
    assert!((20_000..=30_400).contains(&ms) && dijo, "{ms}");
    let (ms, dijo) = cuanto("criaturas_astutas = false");
    assert!(ms > 180_000 && !dijo);
}

#[test]
fn el_chaman_cura_a_la_mas_herida() {
    let (mut s, e) = solo("");
    let c = criatura(&mut s, &e, CHAMAN, 5, 0);
    let (sana, herida) = (criatura(&mut s, &e, LOBO_INVERNAL, 5, 2), criatura(&mut s, &e, LOBO_INVERNAL, 5, -2));
    let max = s.w.npcs[herida as usize].stats.max_hp;
    s.w.npcs[herida as usize].stats.min_hp = max / 4;
    s.w.npcs[sana as usize].stats.min_hp = max * 7 / 10;
    s.w.npcs[c as usize].can_attack = 1;
    s.w.npc_ai(c);
    assert_eq!(s.w.npcs[herida as usize].stats.min_hp, max / 4 + max * 10 / 100);
    assert_eq!(s.w.npcs[sana as usize].stats.min_hp, max * 7 / 10);
    // Recién a los ocho segundos cura de nuevo.
    s.w.npcs[c as usize].can_attack = 1;
    s.w.npc_ai(c);
    assert_eq!(s.w.npcs[herida as usize].stats.min_hp, max / 4 + max * 10 / 100);
}

// ------------------------------------------------------------------ D-593: frenar criaturas y jefes con hechizos

const PARALIZAR: i16 = 9;
const INMOVILIZAR: i16 = 24;
/// Pega y lanza; no guarda distancia.
const YUAN_TI: i16 = 604;

impl Escena {
    /// Le lanza el hechizo a la criatura; lo que dijo la consola y el maná que gastó.
    fn lanzar(&self, s: &mut Srv, hechizo: i16) -> (Vec<String>, i32) {
        self.r.fetch_add(2000, Ordering::SeqCst);
        let u = &mut s.w.users[self.ui as usize];
        (u.stats.user_hechizos[0], u.stats.max_man, u.stats.min_man) = (hechizo, 3000, 3000);
        u.stats.min_sta = u.stats.max_sta;
        u.stats.user_skills = [100; 27];
        let p = s.w.npcs[self.jefe as usize].pos;
        s.enviar(self.c, &ClientPacket::CastSpell { spell: 1 });
        let v = s.enviar(self.c, &ClientPacket::WorkLeftClick { x: p.x as u8, y: p.y as u8, skill: ao_data::consts::skill::MAGIA });
        (v, 3000 - s.w.users[self.ui as usize].stats.min_man as i32)
    }

    /// Pasan `n` turnos de IA: los que le pegó y los que le lanzó.
    fn turnos(&self, s: &mut Srv, n: u32) -> (u32, u32) {
        let (mut golpes, mut hechizos) = (0, 0);
        for _ in 0..n {
            let u = &mut s.w.users[self.ui as usize];
            // Que ningún golpe lo mate: a un muerto no lo atacan.
            (u.stats.max_hp, u.stats.min_hp) = (30_000, 30_000);
            (u.flags.paralizado, u.flags.inmovilizado) = (0, 0);
            self.r.fetch_add(380, Ordering::SeqCst);
            s.w.npc_ataca_timer();
            s.w.timer_ai();
            let v = s.paquetes(self.c);
            let golpe = v.iter().any(|p| matches!(p, ServerPacket::NPCHitUser { .. }));
            let u = &s.w.users[self.ui as usize];
            if golpe {
                golpes += 1;
            } else if u.stats.min_hp < u.stats.max_hp {
                hechizos += 1;
            }
            assert_eq!(s.w.users[self.ui as usize].flags.muerto, 0);
        }
        (golpes, hechizos)
    }
}

#[test]
fn a_un_jefe_se_lo_frena_tres_segundos_por_minuto() {
    // Sin zonas: las termina `game_timer`, que acá no corre.
    let mut s = Srv::nuevo("jefes_ataques_zona = false");
    let e = escena(&mut s, class::MAGO, JEFE);
    // Lo que ataca sin que lo frenen, para comparar.
    let suelto = e.turnos(&mut s, 200);
    let cada = ao_game::jefes::PARALISIS_JEFE_CADA_MS as u32;
    let (_, gasto) = e.lanzar(&mut s, PARALIZAR);
    assert!(quieto(&s, e.jefe) && gasto > 0);
    // Mientras dura no hace nada; a los tres segundos vuelve a pelear.
    assert_eq!(e.turnos(&mut s, 7), (0, 0));
    e.turnos(&mut s, 2);
    assert!(!quieto(&s, e.jefe));
    let (g, h) = e.turnos(&mut s, 120);
    assert!(g + h > 0 && 5 * (g + h) > suelto.0 + suelto.1, "{g} {h}, suelto {suelto:?}");
    // Dentro del minuto resiste, con cualquiera de los dos, y no se gasta maná.
    for h in [PARALIZAR, INMOVILIZAR] {
        let (v, gasto) = e.lanzar(&mut s, h);
        assert!(dice(&v, "Resiste: recién en"), "{v:?}");
        assert_eq!((gasto, quieto(&s, e.jefe)), (0, false));
    }
    e.r.fetch_add(cada, Ordering::SeqCst);
    e.lanzar(&mut s, INMOVILIZAR);
    assert_eq!(s.w.npcs[e.jefe as usize].flags.inmovilizado, 1);
    // Inmovilizado no camina.
    let p = s.w.npcs[e.jefe as usize].pos;
    s.llevar(e.ui, WorldPos { x: e.p.x - 2, ..e.p });
    e.turnos(&mut s, 6);
    assert_eq!(s.w.npcs[e.jefe as usize].pos, p);
}

#[test]
fn apagado_un_jefe_nunca_se_frena() {
    let mut s = Srv::nuevo("jefes_se_paralizan = false");
    let e = escena(&mut s, class::MAGO, JEFE);
    let (v, gasto) = e.lanzar(&mut s, PARALIZAR);
    assert!(dice(&v, "inmune") && gasto == 0 && !quieto(&s, e.jefe), "{v:?}");
}

#[test]
fn la_inmovilizada_lanza_y_pega_al_lado_y_la_paralizada_nada() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::MAGO, YUAN_TI);
    let ni = e.jefe as usize;
    s.w.npcs[ni].stats.max_hp = 1_000_000;
    s.w.npcs[ni].stats.min_hp = 1_000_000;
    let p = s.w.npcs[ni].pos;
    let frenar = |s: &mut Srv, h: i16| {
        s.w.npcs[ni].flags.paralizado = 0;
        s.w.npcs[ni].flags.inmovilizado = 0;
        e.lanzar(s, h);
        assert!(quieto(s, e.jefe));
        s.w.npcs[ni].contadores.paralisis = 10_000;
        s.w.npcs[ni].ch.heading = heading::EAST as i32;
    };
    // Paralizada, ni una cosa ni la otra.
    frenar(&mut s, PARALIZAR);
    assert_eq!(e.turnos(&mut s, 60), (0, 0));
    // Inmovilizada y mirando para el otro lado: al de al lado le pega y le lanza.
    frenar(&mut s, INMOVILIZAR);
    s.w.npcs[ni].flags.lanza_spells = 0;
    let (g, _) = e.turnos(&mut s, 60);
    assert!(g > 5, "{g}");
    s.w.npcs[ni].flags.lanza_spells = 1;
    assert!(e.turnos(&mut s, 60).1 > 0);
    // A tres baldosas, en diagonal: sólo hechizos, y no se mueve.
    s.llevar(e.ui, WorldPos { x: e.p.x - 1, y: e.p.y + 2, ..e.p });
    s.w.npcs[ni].ch.heading = heading::EAST as i32;
    let (g, h) = e.turnos(&mut s, 60);
    assert!(g == 0 && h > 3, "{g} {h}");
    assert_eq!(s.w.npcs[ni].pos, p);
}

#[test]
fn apagado_la_inmovilizada_solo_mira_adelante_como_en_el_vb6() {
    let mut s = Srv::nuevo("inmovilizada_se_defiende = false");
    let e = escena(&mut s, class::MAGO, YUAN_TI);
    e.lanzar(&mut s, INMOVILIZAR);
    let n = &mut s.w.npcs[e.jefe as usize];
    (n.contadores.paralisis, n.ch.heading) = (10_000, heading::EAST as i32);
    assert_eq!(e.turnos(&mut s, 60), (0, 0));
    // Mirándolo, sí.
    s.w.npcs[e.jefe as usize].ch.heading = heading::WEST as i32;
    let (g, h) = e.turnos(&mut s, 60);
    assert!(g + h > 5, "{g} {h}");
}

/// D-646: el jefe que trae un GM sin pedir que vuelva no vuelve; el del mapa, sí.
#[test]
fn el_jefe_que_trajo_un_gm_no_vuelve() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, 582);
    s.w.invasiones.guardias.clear();
    s.w.muere_npc(e.jefe, e.ui);
    assert!(s.w.invasiones.guardias.is_empty());
    // Con respawn (`/RACC`), sí.
    let otro = s.w.spawn_npc(582, e.p, false, true).unwrap();
    s.w.muere_npc(otro, e.ui);
    assert_eq!(s.w.invasiones.guardias.len(), 1);
    s.w.invasiones.guardias.clear();
    let suyo = s.w.npcs.iter().position(|n| n.flags.npc_active && n.numero == 582 && n.orig.map == 201).unwrap() as i16;
    s.w.muere_npc(suyo, e.ui);
    assert_eq!(s.w.invasiones.guardias.len(), 1);
}

/// D-646: desde un barco, en el agua, le tiraban sin que pudiera contestar.
#[test]
fn el_dragon_azul_alcanza_a_los_que_estan_lejos() {
    let mut s = Srv::nuevo("");
    let e = escena(&mut s, class::GUERRERO, 582);
    s.w.opts.jefes_ataques_zona = false;
    s.w.npcs[e.jefe as usize].flags.inmovilizado = 1; // como el que no puede entrar al agua
    let lejos = WorldPos { x: e.p.x - 3, ..e.p };
    s.llevar(e.ui, lejos);
    assert!(dano_en(&mut s, &e, e.ui, 40) > 0);
}

/// D-646: `Veneno` de 1 a 5, y el que muere del golpe no queda envenenado.
#[test]
fn las_criaturas_venenosas_envenenan_al_vivo() {
    let (mut s, e) = solo("");
    for (n, fuerza) in [(504, 1), (628, 2), (510, 3)] {
        let ni = criatura(&mut s, &e, n, 1, 0);
        s.w.npcs[ni as usize].poder_ataque = 10_000;
        let (mut vivo, mut muertes) = (0, 0);
        for k in 0..400 {
            let u = &mut s.w.users[e.ui as usize];
            (u.flags.envenenado, u.flags.muerto) = (0, 0);
            u.stats.min_hp = if k % 2 == 0 { u.stats.max_hp } else { 1 };
            e.r.fetch_add(5000, Ordering::SeqCst);
            s.w.npcs[ni as usize].can_attack = 1;
            s.w.npc_ataca_user(ni, e.ui).unwrap();
            let f = &s.w.users[e.ui as usize].flags;
            if f.muerto != 0 {
                muertes += 1;
                assert_eq!(f.envenenado, 0);
                s.w.users[e.ui as usize].flags.envenenado = 1;
                s.w.dar_vida(e.ui).unwrap();
                assert_eq!(s.w.users[e.ui as usize].flags.envenenado, 0);
                s.llevar(e.ui, e.p);
            } else {
                vivo = vivo.max(f.envenenado);
            }
        }
        assert!(vivo == fuerza && muertes > 50, "{n}: {vivo} {muertes}");
        s.w.quitar_npc(ni);
    }
}

// ---------------------------------------------------------------- D-655 (P-333): cómo caminan

const ESQUELETO: i16 = 503;

fn lugar(s: &Srv, ni: i16) -> (i16, i16) {
    (s.w.npcs[ni as usize].pos.x, s.w.npcs[ni as usize].pos.y)
}

/// Baldosas hasta quedar encima (sin contar diagonales).
fn pasos_hasta(s: &Srv, ni: i16, ui: i16) -> i16 {
    let (a, b) = (s.w.npcs[ni as usize].pos, s.w.users[ui as usize].pos);
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

fn pared(s: &mut Srv, e: &Escena, donde: &[(i16, i16)]) {
    let yo = s.w.users[e.ui as usize].pos;
    for &(dx, dy) in donde {
        s.w.tile_mut(yo.map, yo.x + dx, yo.y + dy).unwrap().blocked = 1;
    }
}

/// Limpia de paredes los alrededores: el mapa de la escena tiene árboles.
fn claro(s: &mut Srv, e: &Escena) {
    let yo = s.w.users[e.ui as usize].pos;
    for y in yo.y - 9..=yo.y + 9 {
        for x in yo.x - 9..=yo.x + 9 {
            let t = s.w.tile_mut(yo.map, x, y).unwrap();
            (t.blocked, t.trigger) = (0, 0);
        }
    }
}

#[test]
fn las_criaturas_se_reparten_alrededor() {
    // Con la baldosa del este ocupada, el VB6 dejaba a todas las demás paradas.
    let al_lado = |compat: &str| {
        let (mut s, e) = solo(compat);
        claro(&mut s, &e);
        let todas: Vec<i16> = [(1, 0), (4, 1), (5, 0), (4, -2)].map(|(x, y)| criatura(&mut s, &e, ESQUELETO, x, y)).to_vec();
        piensa(&mut s, &e, 14);
        todas.iter().filter(|&&k| pasos_hasta(&s, k, e.ui) == 1).count()
    };
    assert_eq!(al_lado(""), 4);
    assert!(al_lado("caminan_bien = false") < 4);
}

#[test]
fn rodean_una_pared_para_llegar() {
    for npc in [ESQUELETO, JEFE, 543] {
        let (mut s, e) = solo("");
        claro(&mut s, &e);
        pared(&mut s, &e, &[(2, -2), (2, -1), (2, 0), (2, 1), (2, 2), (1, 2), (1, -2)]);
        let k = criatura(&mut s, &e, npc, 4, 0);
        let mut turnos = 0;
        while pasos_hasta(&s, k, e.ui) > 1 && turnos < 30 {
            piensa(&mut s, &e, 1);
            turnos += 1;
        }
        // La bruja y los que pelean de lejos no se arriman: ninguno de estos lo es.
        assert!(turnos <= 14, "{npc}: {turnos} turnos");
    }
}

#[test]
fn la_que_no_entra_espera_cerca_y_quieta() {
    let (mut s, e) = solo("");
    claro(&mut s, &e);
    // En un pasillo de una baldosa pasa una sola.
    pared(&mut s, &e, &[(-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (2, 1), (2, -1), (3, 1), (3, -1), (4, 1), (4, -1)]);
    let (una, otra) = (criatura(&mut s, &e, ESQUELETO, 3, 0), criatura(&mut s, &e, ESQUELETO, 5, 0));
    piensa(&mut s, &e, 10);
    assert_eq!((pasos_hasta(&s, una, e.ui), pasos_hasta(&s, otra, e.ui)), (1, 2));
    let antes = lugar(&s, otra);
    piensa(&mut s, &e, 10);
    assert_eq!(lugar(&s, otra), antes, "no da vueltas mientras espera");
}

#[test]
fn pega_o_camina_y_siempre_lo_mira() {
    let (mut s, e) = solo("");
    claro(&mut s, &e);
    let b = criatura(&mut s, &e, LA_BRUJA, 1, 0);
    let (mut pego, mut quieta) = (0, 0);
    for _ in 0..60 {
        let (antes, ultimo) = (lugar(&s, b), s.w.npcs[b as usize].ultimo_ataque);
        piensa(&mut s, &e, 1);
        let n = &s.w.npcs[b as usize];
        let ataco = n.ultimo_ataque != ultimo;
        if lugar(&s, b) != antes {
            assert!(!ataco || pasos_hasta(&s, b, e.ui) > 1, "pegó y caminó en el mismo turno");
        } else {
            let yo = s.w.users[e.ui as usize].pos;
            let (dx, dy) = (yo.x - n.pos.x, yo.y - n.pos.y);
            let bien = match n.ch.heading {
                1 => dy < 0,
                2 => dx > 0,
                3 => dy > 0,
                _ => dx < 0,
            };
            assert!(bien, "de espaldas: mira {} y lo tiene en {dx},{dy}", n.ch.heading);
            quieta += 1;
        }
        pego += ataco as i32;
        s.w.npc_ataca_timer();
    }
    assert!(pego > 3 && quieta > 3, "{pego} {quieta}");
}

#[test]
fn con_la_orbe_de_inhibicion_la_que_pelea_de_lejos_se_acerca() {
    let (mut s, e) = solo("");
    claro(&mut s, &e);
    let b = criatura(&mut s, &e, LA_BRUJA, 4, 0);
    s.dar(e.ui, &[(ORBE_INHIBICION, 1)]);
    piensa(&mut s, &e, 8);
    assert_eq!(pasos_hasta(&s, b, e.ui), 1);
}

/// Dar la vuelta a una pared lo obliga a perderlo de vista: no se lo olvida a mitad de camino. Si es demasiado larga no se va.
#[test]
fn rodea_una_pared_aunque_deje_de_verlo() {
    for (hasta, llega) in [(7, true), (13, false)] {
        let (mut s, e) = solo("");
        claro(&mut s, &e);
        let muro: Vec<(i16, i16)> = (-14..=hasta).map(|dy| (4, dy)).collect();
        pared(&mut s, &e, &muro);
        let k = criatura(&mut s, &e, ESQUELETO, 6, 0);
        s.w.npc_atacado(k, e.ui).unwrap();
        let mut sin_verlo = 0;
        for _ in 0..40 {
            piensa(&mut s, &e, 1);
            let (a, b) = (s.w.npcs[k as usize].pos, s.w.users[e.ui as usize].pos);
            sin_verlo += ((a.x - b.x).abs() > 8 || (a.y - b.y).abs() > 6) as i32;
        }
        assert_eq!((pasos_hasta(&s, k, e.ui) == 1, sin_verlo > 0), (llega, llega), "{:?}", lugar(&s, k));
    }
}

/// La que huye con poca vida se va de la pantalla: no se queda en el borde yendo y viniendo.
#[test]
fn la_que_escapa_se_va_de_la_vista() {
    let (mut s, e) = solo("");
    claro(&mut s, &e);
    let b = criatura(&mut s, &e, BANDIDO, 6, 4);
    s.w.npc_atacado(b, e.ui).unwrap();
    s.w.npcs[b as usize].stats.min_hp = s.w.npcs[b as usize].stats.max_hp / 10;
    let mas = (0..5).map(|_| { piensa(&mut s, &e, 1); a_que_distancia(&s, b, e.ui) }).max().unwrap();
    assert!(mas >= 9, "{mas}");
}

/// Sobre los mapas de verdad: desde donde el jugador se puede alcanzar caminando, la criatura llega, y sin dar vueltas de más.
#[test]
fn en_los_mapas_de_verdad_llegan_siempre() {
    let (mut s, e) = solo("");
    let (map, vuelve) = (s.w.users[e.ui as usize].pos.map, s.w.users[e.ui as usize].pos);
    let mut semilla = 12345u32;
    let mut azar = |n: i16| {
        semilla = semilla.wrapping_mul(1_103_515_245).wrapping_add(12345);
        ((semilla >> 16) % n as u32) as i16
    };
    let (mut casos, mut de_mas) = (0, 0);
    while casos < 300 {
        let yo = WorldPos { map, x: 15 + azar(70), y: 15 + azar(70) };
        let suyo = WorldPos { x: yo.x + azar(15) - 7, y: yo.y + azar(11) - 5, ..yo };
        let libre = |s: &Srv, p: WorldPos| s.w.legal_pos(p.map, p.x, p.y, false, true).unwrap_or(false);
        if (yo.x, yo.y) == (suyo.x, suyo.y) || !libre(&s, yo) || !libre(&s, suyo) {
            continue;
        }
        // El camino más corto que hay, para comparar.
        let mut dist = std::collections::HashMap::from([((yo.x, yo.y), 0)]);
        let mut cola = std::collections::VecDeque::from([(yo.x, yo.y)]);
        while let Some((x, y)) = cola.pop_front() {
            for (a, b) in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                let p = WorldPos { map, x: a, y: b };
                if (a - yo.x).abs() <= 12 && (b - yo.y).abs() <= 12 && !dist.contains_key(&(a, b)) && s.w.legal_pos_npc(map, a, b, false).unwrap_or(false) && libre(&s, p) {
                    dist.insert((a, b), dist[&(x, y)] + 1);
                    cola.push_back((a, b));
                }
            }
        }
        let Some(&corto) = dist.get(&(suyo.x, suyo.y)).filter(|&&d| d <= 16) else { continue };
        s.w.tile_mut(map, vuelve.x, vuelve.y).unwrap().user_index = 0;
        s.w.users[e.ui as usize].pos = yo;
        s.w.tile_mut(yo.map, yo.x, yo.y).unwrap().user_index = e.ui;
        let k = s.w.spawn_npc(ESQUELETO, suyo, false, false).unwrap();
        if lugar(&s, k) == (suyo.x, suyo.y) {
            let mut turnos = 0;
            while pasos_hasta(&s, k, e.ui) > 1 && turnos < 40 {
                piensa(&mut s, &e, 1);
                turnos += 1;
            }
            assert!(turnos < 40, "de {:?} a {:?} no llegó (son {corto} pasos)", (suyo.x, suyo.y), (yo.x, yo.y));
            de_mas += (turnos + 1 - corto).max(0);
            casos += 1;
        }
        s.w.quitar_npc(k);
        s.w.tile_mut(yo.map, yo.x, yo.y).unwrap().user_index = 0;
    }
    assert!(de_mas <= casos / 10, "{de_mas} pasos de más en {casos}");
}
