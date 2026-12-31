//! D-523 (P-126, `pelea_bajos.rs`): pelea y parálisis desde niveles bajos. Quién puede atacar a los
//! de menos de 25, duración por diferencia de nivel, pausa entre parálisis, clases sin maná,
//! Enredar/Soltarse/Traba, boleadoras, poción y experiencia por matar. Por el camino real de
//! paquetes, sobre los datos con `datos-editados/` encima.
#![allow(dead_code)]


use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::ciudades::Faccion;
use ao_data::consts::skill;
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
            std::env::temp_dir().join(format!("coverao-bajos-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-bajos-{}-{n}", std::process::id()));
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

/// Dos personajes de nivel 30 en una plaza de un mapa PK: A (ciudadano) en `p` mirando al este y
/// B (renegado) al lado, en `p.x + 1`.
struct Duelo {
    r: Arc<AtomicU32>,
    ca: i32,
    a: i16,
    cb: i32,
    b: i16,
    p: WorldPos,
}

fn duelo(s: &mut Srv, clase_a: u8, clase_b: u8) -> Duelo {
    let r = reloj(s);
    let (ca, a) = s.pj(1, "Atacante", clase_a, 30);
    let (cb, b) = s.pj(2, "Victima", clase_b, 30);
    s.bando(a, Faccion::Real);
    s.bando(b, Faccion::Caos);
    let p = s.plaza_pk();
    s.llevar(a, p);
    s.llevar(b, WorldPos { x: p.x + 1, ..p });
    s.enviar(ca, &ClientPacket::ChangeHeading { heading: heading::EAST });
    s.paquetes(ca);
    s.paquetes(cb);
    Duelo { r, ca, a, cb, b, p }
}

impl Duelo {
    /// `n` golpes de A (con energía y el intervalo cumplido); vida que perdió B.
    fn golpes(&self, s: &mut Srv, n: u32) -> i32 {
        let antes = s.w.users[self.b as usize].stats.min_hp as i32;
        for _ in 0..n {
            self.r.fetch_add(2000, Ordering::SeqCst);
            let u = &mut s.w.users[self.a as usize];
            u.stats.min_sta = u.stats.max_sta.max(100);
            let v = &mut s.w.users[self.b as usize];
            v.stats.min_hp = v.stats.max_hp.max(antes as i16);
            let hp0 = v.stats.min_hp;
            s.enviar(self.ca, &ClientPacket::Attack);
            let hp1 = s.w.users[self.b as usize].stats.min_hp;
            if hp1 < hp0 {
                s.paquetes(self.cb);
                return antes - hp1 as i32;
            }
        }
        s.paquetes(self.cb);
        0
    }

    /// Lanza el hechizo `hechizo` (número de Hechizos.dat, en el slot 1) a la baldosa `(x, y)`.
    fn lanzar(&self, s: &mut Srv, hechizo: i16, x: i16, y: i16) -> Vec<String> {
        self.lanza(s, self.a, self.ca, hechizo, x, y)
    }

    /// Como [`Duelo::lanzar`] con el usuario `ui` (conexión `c`).
    fn lanza(&self, s: &mut Srv, ui: i16, c: i32, hechizo: i16, x: i16, y: i16) -> Vec<String> {
        self.r.fetch_add(2000, Ordering::SeqCst);
        let u = &mut s.w.users[ui as usize];
        u.stats.user_hechizos[0] = hechizo;
        u.stats.min_man = u.stats.max_man.max(1000);
        u.stats.max_man = u.stats.max_man.max(1000);
        u.stats.min_sta = u.stats.max_sta.max(100);
        u.stats.user_skills[(skill::MAGIA - 1) as usize] = 100;
        s.enviar(c, &ClientPacket::CastSpell { spell: 1 });
        s.enviar(c, &ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::MAGIA })
    }
}

fn cuenta_paralize(v: &[ServerPacket]) -> usize {
    v.iter().filter(|p| matches!(p, ServerPacket::ParalizeOK)).count()
}

/// Como [`duelo`], con el nivel de cada uno.
fn duelo_nivel(s: &mut Srv, clase_a: u8, na: u8, clase_b: u8, nb: u8) -> Duelo {
    let r = reloj(s);
    let (ca, a) = s.pj(1, "Atacante", clase_a, na);
    let (cb, b) = s.pj(2, "Victima", clase_b, nb);
    s.bando(a, Faccion::Real);
    s.bando(b, Faccion::Caos);
    let p = s.plaza_pk();
    s.llevar(a, p);
    s.llevar(b, WorldPos { x: p.x + 1, ..p });
    s.enviar(ca, &ClientPacket::ChangeHeading { heading: heading::EAST });
    s.paquetes(ca);
    s.paquetes(cb);
    Duelo { r, ca, a, cb, b, p }
}

const PARALIZAR: i16 = 9;
const REMOVER: i16 = 10;
const INMOVILIZAR: i16 = 24;
const ENREDAR: i16 = 153;
const SOLTARSE: i16 = 154;
const TRABA: i16 = 155;
const POCION: i16 = 893;
const BOLEADORAS: i16 = 2025;

fn tics(s: &Srv, ui: i16) -> i16 {
    s.w.users[ui as usize].counters.paralisis
}

fn paralizado(s: &Srv, ui: i16) -> bool {
    s.w.users[ui as usize].flags.paralizado == 1
}

/// Termina la parálisis de B y su pausa.
fn suelta(s: &mut Srv, d: &Duelo) {
    s.w.users[d.b as usize].counters.paralisis = 0;
    s.tick(&d.r, d.b, 1);
    assert!(!paralizado(s, d.b));
    d.r.fetch_add(6_000, Ordering::SeqCst); // pasa la pausa
}

// ------------------------------------------------------------------ quién ataca a quién

#[test]
fn a_un_nivel_bajo_solo_lo_ataca_quien_le_lleva_cinco_niveles() {
    for (na, nb, puede) in [(25, 5, false), (11, 5, false), (10, 5, true), (5, 5, true), (30, 24, false), (29, 24, true), (45, 25, true), (5, 25, true)] {
        let mut s = Srv::nuevo("");
        let d = duelo_nivel(&mut s, class::MAGO, na, class::GUERRERO, nb);
        assert_eq!(s.w.puede_atacar(d.a, d.b).unwrap(), puede, "{na} contra {nb}");
        let m = s.drain(d.ca);
        assert_eq!(dice(&m, "sólo lo puede atacar"), !puede, "{m:?}");
        // Los hechizos pasan por el mismo chequeo.
        let hp = s.w.users[d.b as usize].stats.min_hp;
        d.lanzar(&mut s, 6, d.p.x + 1, d.p.y);
        assert_eq!(s.w.users[d.b as usize].stats.min_hp < hp || s.w.users[d.b as usize].flags.muerto == 1, puede, "{na} contra {nb}");
    }
}

#[test]
fn apagado_ataca_cualquiera_como_en_el_vb6() {
    let mut s = Srv::nuevo("pelea_niveles_bajos = false");
    let d = duelo_nivel(&mut s, class::MAGO, 45, class::GUERRERO, 5);
    assert!(s.w.puede_atacar(d.a, d.b).unwrap());
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert_eq!(tics(&s, d.b), s.w.data.server_ini.intervalos.intervalo_paralizado);
}

#[test]
fn el_que_ataca_primero_pierde_la_proteccion_por_cinco_minutos() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::GUERRERO, 40, class::MAGO, 8);
    s.bando(d.a, Faccion::Milicia); // la plaza es de los imperiales
    assert!(!s.w.puede_atacar(d.a, d.b).unwrap());
    let m = d.lanza(&mut s, d.b, d.cb, 6, d.p.x, d.p.y);
    assert!(dice(&m, "Te metiste con Atacante"), "{m:?}");
    assert!(s.w.puede_atacar(d.a, d.b).unwrap());
    d.r.fetch_add(4 * 60_000, Ordering::SeqCst);
    assert!(s.w.puede_atacar(d.a, d.b).unwrap());
    d.r.fetch_add(61_000, Ordering::SeqCst);
    assert!(!s.w.puede_atacar(d.a, d.b).unwrap());
}

#[test]
fn curar_a_uno_que_pelea_es_meterse_en_la_pelea() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::GUERRERO, 40, class::GUERRERO, 40);
    let (cc, c) = s.pj(3, "Curandero", class::CLERIGO, 10);
    s.bando(c, Faccion::Caos);
    s.llevar(c, WorldPos { x: d.p.x + 2, ..d.p });
    // Sin pelea, curar no compromete.
    s.w.users[d.b as usize].stats.min_hp = 10;
    let m = d.lanza(&mut s, c, cc, 3, d.p.x + 1, d.p.y);
    assert!(s.w.users[d.b as usize].stats.min_hp > 10, "{m:?}");
    assert!(!s.w.puede_atacar(d.a, c).unwrap());
    assert!(d.golpes(&mut s, 60) != 0);
    s.w.users[d.b as usize].stats.min_hp = 10;
    let m = d.lanza(&mut s, c, cc, 3, d.p.x + 1, d.p.y);
    assert!(dice(&m, "Te metiste con Atacante"), "{m:?}");
    assert!(s.w.puede_atacar(d.a, c).unwrap());
}

// ------------------------------------------------------------------ duración y pausa

#[test]
fn inmovilizar_dura_segun_la_diferencia_de_nivel() {
    for (na, nb, t) in [(30, 30, 500), (35, 30, 250), (30, 35, 500), (50, 30, 37)] {
        let mut s = Srv::nuevo("");
        let d = duelo_nivel(&mut s, class::MAGO, na, class::MAGO, nb);
        d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
        assert!(paralizado(&s, d.b) && s.w.users[d.b as usize].flags.inmovilizado == 1);
        assert_eq!(tics(&s, d.b), t, "{na} contra {nb}");
    }
}

#[test]
fn paralizar_es_solo_para_criaturas() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 30);
    let m = d.lanzar(&mut s, PARALIZAR, d.p.x + 1, d.p.y);
    assert!(!paralizado(&s, d.b), "{m:?}");
    assert_eq!(s.w.data.spells.get(PARALIZAR as i32).unwrap().target, 2);
}

#[test]
fn cinco_segundos_sin_que_lo_vuelvan_a_paralizar() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 30);
    d.lanzar(&mut s, ENREDAR, d.p.x + 1, d.p.y);
    assert_eq!(tics(&s, d.b), 75); // 3 s
    s.tick(&d.r, d.b, 77);
    assert!(!paralizado(&s, d.b));
    let mana = |s: &Srv| s.w.users[d.a as usize].stats.min_man;
    let m = d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert!(!paralizado(&s, d.b) && dice(&m, "recién se soltó"), "{m:?}");
    assert_eq!(mana(&s), s.w.users[d.a as usize].stats.max_man, "no gasta maná");
    d.r.fetch_add(3_500, Ordering::SeqCst);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert!(paralizado(&s, d.b));
}

#[test]
fn con_remover_paralisis_no_hay_pausa_y_con_soltarse_si() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 24, class::MAGO, 24);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    d.lanza(&mut s, d.b, d.cb, REMOVER, d.p.x + 1, d.p.y);
    assert!(!paralizado(&s, d.b) && !s.w.en_pausa_de_paralisis(d.b));
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert!(paralizado(&s, d.b));
    // Soltarse se lanza solo, sin elegir blanco.
    d.r.fetch_add(2000, Ordering::SeqCst);
    s.w.users[d.b as usize].stats.user_hechizos[0] = SOLTARSE;
    s.w.users[d.b as usize].stats.min_man = 100;
    s.enviar(d.cb, &ClientPacket::CastSpell { spell: 1 });
    let m = s.enviar(d.cb, &ClientPacket::Work { skill: skill::MAGIA });
    assert!(!paralizado(&s, d.b), "{m:?}");
    assert_eq!(s.w.users[d.b as usize].stats.min_man, 40);
    assert!(s.w.en_pausa_de_paralisis(d.b));
}

#[test]
fn soltarse_sirve_hasta_el_24() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 25);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    d.r.fetch_add(2000, Ordering::SeqCst);
    let u = &mut s.w.users[d.b as usize];
    u.stats.user_hechizos[0] = SOLTARSE;
    u.stats.min_man = 100;
    s.enviar(d.cb, &ClientPacket::CastSpell { spell: 1 });
    let m = s.enviar(d.cb, &ClientPacket::Work { skill: skill::MAGIA });
    assert!(paralizado(&s, d.b) && dice(&m, "hasta el nivel 24"), "{m:?}");
}

#[test]
fn a_las_criaturas_se_las_vuelve_a_paralizar_cuando_se_quiera() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 30);
    let n = s.w.spawn_npc(NPC_LOBO, WorldPos { y: d.p.y + 1, ..d.p }, false, false).unwrap();
    assert!(n > 0);
    s.w.npcs[n as usize].flags.afecta_paralisis = 0;
    let p = s.w.npcs[n as usize].pos;
    for _ in 0..3 {
        let m = d.lanzar(&mut s, PARALIZAR, p.x, p.y);
        assert_eq!(s.w.npcs[n as usize].flags.paralizado, 1, "{m:?}");
        assert_eq!(s.w.npcs[n as usize].contadores.paralisis, tics_criatura(&s, 60));
    }
    // D-578: inmovilizar no se suma a la parálisis, ni gasta maná.
    let mana = s.w.users[d.a as usize].stats.min_man;
    for h in [INMOVILIZAR, TRABA] {
        let m = d.lanzar(&mut s, h, p.x, p.y);
        assert!(dice(&m, "Ya está paralizada"), "{m:?}");
    }
    let f = &s.w.npcs[n as usize];
    assert_eq!((f.flags.inmovilizado, f.contadores.paralisis), (0, tics_criatura(&s, 60)));
    assert!(s.w.users[d.a as usize].stats.min_man >= mana, "no gasta maná");
    // Cuando se le pasa, cada hechizo dura lo suyo; y al revés tampoco se suma.
    for (h, seg) in [(TRABA, 40), (ENREDAR, 20), (INMOVILIZAR, 60)] {
        s.w.npcs[n as usize].flags.paralizado = 0;
        s.w.npcs[n as usize].flags.inmovilizado = 0;
        s.w.npcs[n as usize].contadores.paralisis = 0;
        let m = d.lanzar(&mut s, h, p.x, p.y);
        let f = &s.w.npcs[n as usize];
        assert_eq!((f.flags.inmovilizado, f.contadores.paralisis), (1, tics_criatura(&s, seg)), "{h} {m:?}");
        let m = d.lanzar(&mut s, PARALIZAR, p.x, p.y);
        assert!(dice(&m, "Ya está inmovilizada"), "{m:?}");
        assert_eq!(s.w.npcs[n as usize].flags.paralizado, 0);
    }
}

/// Tics de IA para que a una criatura le duren `seg` segundos (D-578).
fn tics_criatura(s: &Srv, seg: i32) -> i16 {
    (seg * 1000 / s.w.data.server_ini.intervalos.timer_ai - 1) as i16
}

#[test]
fn la_paralisis_de_una_criatura_no_pasa_de_un_minuto() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 30);
    let n = s.w.spawn_npc(NPC_LOBO, WorldPos { y: d.p.y + 1, ..d.p }, false, false).unwrap();
    s.w.npcs[n as usize].flags.afecta_paralisis = 0;
    let p = s.w.npcs[n as usize].pos;
    d.lanzar(&mut s, PARALIZAR, p.x, p.y);
    let tic = s.w.data.server_ini.intervalos.timer_ai;
    let mut ms = 0;
    while s.w.npcs[n as usize].flags.paralizado != 0 && ms < 200_000 {
        s.w.efecto_paralisis_npc(n);
        ms += tic;
    }
    assert!((55_000..=60_000).contains(&ms), "{ms} ms");
    // Con la opción en 0, lo del VB6: 500 tics de IA, unos 190 s.
    let mut s = Srv::nuevo("paralisis_criaturas_segundos = 0");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::MAGO, 30);
    let n = s.w.spawn_npc(NPC_LOBO, WorldPos { y: d.p.y + 1, ..d.p }, false, false).unwrap();
    s.w.npcs[n as usize].flags.afecta_paralisis = 0;
    let p = s.w.npcs[n as usize].pos;
    d.lanzar(&mut s, PARALIZAR, p.x, p.y);
    assert_eq!(s.w.npcs[n as usize].contadores.paralisis, 500);
}

const NPC_LOBO: i16 = 545;

// ------------------------------------------------------------------ clases sin maná

#[test]
fn a_las_clases_sin_mana_se_les_corta_si_pierden_de_vista_al_que_la_tiro() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::GUERRERO, 30);
    assert_eq!(s.w.users[d.b as usize].stats.max_man, 0);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    s.tick(&d.r, d.b, 5);
    assert_eq!(tics(&s, d.b), 495);
    s.w.users[d.a as usize].pos.x += 20; // fuera de la pantalla
    s.tick(&d.r, d.b, 1);
    assert_eq!(tics(&s, d.b), 36);
    s.w.users[d.a as usize].pos.x -= 20;
    suelta(&mut s, &d);
    // Si el que la tiró muere, se corta en el acto.
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert!(paralizado(&s, d.b));
    s.w.user_die(d.a);
    s.tick(&d.r, d.b, 2);
    assert!(!paralizado(&s, d.b));
}

#[test]
fn a_las_clases_con_mana_no_se_les_corta() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 30, class::CLERIGO, 30);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    s.w.users[d.a as usize].pos.x += 20;
    s.tick(&d.r, d.b, 5);
    assert_eq!(tics(&s, d.b), 495);
}

// ------------------------------------------------------------------ poción y boleadoras

/// Usa el objeto `oi` que lleva `ui`.
fn usar(s: &mut Srv, d: &Duelo, c: i32, ui: i16, oi: i16) -> Vec<String> {
    d.r.fetch_add(1000, Ordering::SeqCst);
    let inv = &s.w.users[ui as usize].invent;
    let slot = (1..=25u8).find(|&k| inv.object[(k - 1) as usize].obj_index == oi).expect("no lo tiene");
    s.enviar(c, &ClientPacket::UseItem { slot })
}

fn cuantos(s: &Srv, ui: i16, oi: i16) -> i32 {
    s.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
}

#[test]
fn la_pocion_suelta_a_las_clases_sin_mana_una_cada_20_segundos() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::MAGO, 24, class::GUERRERO, 24);
    s.dar(d.b, &[(POCION, 10)]);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    let m = usar(&mut s, &d, d.cb, d.b, POCION);
    assert!(!paralizado(&s, d.b), "{m:?}");
    assert_eq!(cuantos(&s, d.b, POCION), 9);
    d.r.fetch_add(5_000, Ordering::SeqCst);
    d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
    assert!(paralizado(&s, d.b));
    let m = usar(&mut s, &d, d.cb, d.b, POCION);
    assert!(paralizado(&s, d.b) && dice(&m, "Podés tomar otra en"), "{m:?}");
    d.r.fetch_add(12_000, Ordering::SeqCst);
    usar(&mut s, &d, d.cb, d.b, POCION);
    assert!(!paralizado(&s, d.b));
    assert_eq!(cuantos(&s, d.b, POCION), 8);
}

#[test]
fn la_pocion_no_es_para_magos_ni_para_mas_de_24() {
    for (clase, nivel, dicho) in [(class::MAGO, 20, "Tu clase no puede usar"), (class::GUERRERO, 25, "hasta el nivel 24")] {
        let mut s = Srv::nuevo("");
        let d = duelo_nivel(&mut s, class::MAGO, nivel, clase, nivel);
        s.dar(d.b, &[(POCION, 10)]);
        d.lanzar(&mut s, INMOVILIZAR, d.p.x + 1, d.p.y);
        let m = usar(&mut s, &d, d.cb, d.b, POCION);
        assert!(paralizado(&s, d.b) && dice(&m, dicho), "{m:?}");
        assert_eq!(cuantos(&s, d.b, POCION), 10);
    }
}

/// Tira boleadoras de A hasta acertar; devuelve cuántas gastó.
fn tirar(s: &mut Srv, d: &Duelo, x: i16, y: i16) -> i32 {
    let antes = cuantos(s, d.a, BOLEADORAS);
    for _ in 0..30 {
        d.r.fetch_add(10_000, Ordering::SeqCst);
        usar(s, d, d.ca, d.a, BOLEADORAS);
        let m = s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::ARROJADIZAS });
        if dice(&m, "Enredaste") {
            return antes - cuantos(s, d.a, BOLEADORAS);
        }
        assert!(dice(&m, "pasaron de largo"), "{m:?}");
    }
    panic!("30 fallos seguidos");
}

#[test]
fn las_boleadoras_enredan_a_usuarios_y_criaturas() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::GUERRERO, 8, class::GUERRERO, 8);
    s.dar(d.a, &[(BOLEADORAS, 100)]);
    s.w.users[d.a as usize].flags.modo_combate = true;
    assert!(tirar(&mut s, &d, d.p.x + 1, d.p.y) >= 1);
    assert!(paralizado(&s, d.b) && s.w.users[d.b as usize].flags.inmovilizado == 1);
    assert_eq!(tics(&s, d.b), 75);
    // No hay que equiparlas ni sacan el arma.
    assert_eq!(s.w.users[d.a as usize].invent.weapon_eqp_obj_index, 0);
    // Una cada 10 segundos.
    let m = usar(&mut s, &d, d.ca, d.a, BOLEADORAS);
    assert!(dice(&m, "Podés volver a tirar boleadoras"), "{m:?}");
    let n = s.w.spawn_npc(NPC_LOBO, WorldPos { y: d.p.y + 1, ..d.p }, false, false).unwrap();
    s.w.npcs[n as usize].flags.afecta_paralisis = 0;
    let p = s.w.npcs[n as usize].pos;
    tirar(&mut s, &d, p.x, p.y);
    assert_eq!((s.w.npcs[n as usize].flags.inmovilizado, s.w.npcs[n as usize].contadores.paralisis), (1, tics_criatura(&s, 20)));

}

#[test]
fn las_boleadoras_respetan_nivel_clase_y_proteccion() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::GUERRERO, 30, class::MAGO, 8);
    s.dar(d.a, &[(BOLEADORAS, 10)]);
    s.dar(d.b, &[(BOLEADORAS, 10)]);
    s.w.users[d.b as usize].flags.modo_combate = true;
    let m = usar(&mut s, &d, d.cb, d.b, BOLEADORAS);
    assert!(dice(&m, "Tu clase no puede"), "{m:?}");
    usar(&mut s, &d, d.ca, d.a, BOLEADORAS);
    let m = s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: (d.p.x + 1) as u8, y: d.p.y as u8, skill: skill::ARROJADIZAS });
    assert!(dice(&m, "sólo lo puede atacar") && !paralizado(&s, d.b), "{m:?}");
    assert_eq!(cuantos(&s, d.a, BOLEADORAS), 10);
}

// ------------------------------------------------------------------ experiencia y datos

#[test]
fn matar_a_un_rival_da_experiencia_una_vez_cada_seis_horas() {
    let mut s = Srv::nuevo("");
    let d = duelo_nivel(&mut s, class::GUERRERO, 12, class::GUERRERO, 12);
    let elu = s.w.users[d.a as usize].stats.elu;
    let vale = ao_game::pelea_bajos::exp_por_rival(12, elu);
    assert!(vale > 10_000, "{vale}");
    let exp = |s: &Srv| s.w.users[d.a as usize].stats.exp;
    let e0 = exp(&s);
    // Desnudo no paga (sólo lo del VB6: nivel × 2).
    s.w.users[d.b as usize].flags.desnudo = 1;
    s.w.act_stats(d.b, d.a);
    assert_eq!(exp(&s) - e0, 24.0);
    s.w.users[d.b as usize].flags.desnudo = 0;
    s.w.act_stats(d.b, d.a);
    assert_eq!(exp(&s) - e0, 48.0 + vale as f64);
    s.w.act_stats(d.b, d.a);
    assert_eq!(exp(&s) - e0, 72.0 + vale as f64, "la misma víctima no vuelve a pagar");
    s.w.sociales.casa.desfase_s += 6 * 3600 + 1;
    s.w.act_stats(d.b, d.a);
    assert_eq!(exp(&s) - e0, 96.0 + 2.0 * vale as f64);
    // Desde la misma conexión, no.
    s.w.sociales.casa.desfase_s += 6 * 3600 + 1;
    s.w.users[d.b as usize].ip = s.w.users[d.a as usize].ip.clone();
    s.w.act_stats(d.b, d.a);
    assert_eq!(exp(&s) - e0, 120.0 + 2.0 * vale as f64);
}

#[test]
fn lo_nuevo_se_vende_y_se_puede_aprender_a_su_nivel() {
    let s = Srv::nuevo("");
    let d = &s.w.data;
    let npcs = std::fs::read(raiz().join("datos-editados/Dat/NPCs.dat")).unwrap();
    let npcs = String::from_utf8_lossy(&npcs).to_string();
    let vende = |oi: i16| npcs.lines().any(|l| l.starts_with("Obj") && l.contains(&format!("={oi}-")));
    for oi in [POCION, 2022, 2023, 2024, BOLEADORAS, 2026] {
        assert!(vende(oi), "nadie vende {oi}");
    }
    for (h, ms, nivel) in [(ENREDAR, 3000, 0), (TRABA, 6000, 0), (SOLTARSE, 0, 24)] {
        let sp = d.spells.get(h as i32).unwrap();
        assert_eq!((sp.duracion_ms, sp.nivel_maximo), (ms, nivel), "{}", sp.nombre);
    }
}
