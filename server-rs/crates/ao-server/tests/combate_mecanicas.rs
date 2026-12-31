//! Mecánicas de combate (PLAN-COMBATE 1.4, D-330..): dirección y alcance del golpe, flechas,
//! hechizos, estados (parálisis, veneno, invisibilidad, ocultarse, meditar), muerte en medio de
//! una acción, zonas seguras, PK y movimiento durante la pelea. Por el camino real de paquetes
//! (`World::data`) sobre los datos reales con `datos-editados/` encima.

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
            std::env::temp_dir().join(format!("coverao-reportes-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-reportes-{}-{n}", std::process::id()));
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
        self.w.accept(c1, &format!("10.8.0.{c1}"));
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
        self.w.accept(c2, &format!("10.8.0.{c2}"));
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

// ------------------------------------------------------------------ golpe cuerpo a cuerpo

#[test]
fn el_golpe_solo_va_hacia_donde_mira() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    for h in [heading::NORTH, heading::SOUTH, heading::WEST] {
        s.enviar(d.ca, &ClientPacket::ChangeHeading { heading: h });
        assert_eq!(d.golpes(&mut s, 25), 0, "golpe mirando a {h}");
    }
    s.enviar(d.ca, &ClientPacket::ChangeHeading { heading: heading::EAST });
    assert!(d.golpes(&mut s, 40) > 0, "mirando al este nunca le pegó");
}

#[test]
fn no_se_pega_en_diagonal_ni_a_dos_baldosas() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    s.llevar(d.b, WorldPos { x: d.p.x + 1, y: d.p.y + 1, ..d.p });
    for h in [heading::NORTH, heading::EAST, heading::SOUTH, heading::WEST] {
        s.enviar(d.ca, &ClientPacket::ChangeHeading { heading: h });
        assert_eq!(d.golpes(&mut s, 20), 0, "diagonal mirando a {h}");
    }
    s.llevar(d.b, WorldPos { x: d.p.x + 2, ..d.p });
    s.enviar(d.ca, &ClientPacket::ChangeHeading { heading: heading::EAST });
    assert_eq!(d.golpes(&mut s, 20), 0, "a dos baldosas");
}

#[test]
fn muertos_no_pegan_ni_reciben_golpes() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    s.w.user_die(d.b);
    s.paquetes(d.ca);
    s.w.users[d.a as usize].stats.min_sta = 100;
    d.r.fetch_add(2000, Ordering::SeqCst);
    let m = s.enviar(d.ca, &ClientPacket::Attack);
    assert!(dice(&m, "No podés atacar a un espiritu"), "{m:?}");
    s.w.user_die(d.a);
    let m = s.enviar(d.ca, &ClientPacket::Attack);
    assert!(dice(&m, "estas muerto"), "{m:?}");
}

#[test]
fn en_mapa_seguro_no_se_pelea() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    // `Pk=1` en el .dat (sólo el mapa 859 lo trae): el de la plaza pasa a ser seguro.
    s.w.map_info_mut(d.p.map).unwrap().pk = false;
    s.enviar(d.ca, &ClientPacket::ChangeHeading { heading: heading::EAST });
    s.w.users[d.a as usize].stats.min_sta = 100;
    d.r.fetch_add(2000, Ordering::SeqCst);
    let hp = s.w.users[d.b as usize].stats.min_hp;
    let m = s.enviar(d.ca, &ClientPacket::Attack);
    assert!(dice(&m, "zona segura"), "{m:?}");
    assert_eq!(s.w.users[d.b as usize].stats.min_hp, hp);
}

#[test]
fn la_muerte_se_cuenta_una_sola_vez() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    let mut matado = 0;
    for _ in 0..200 {
        d.r.fetch_add(2000, Ordering::SeqCst);
        s.w.users[d.a as usize].stats.min_sta = 100;
        if s.w.users[d.b as usize].flags.muerto == 0 {
            s.w.users[d.b as usize].stats.min_hp = 1;
        }
        let m = s.enviar(d.ca, &ClientPacket::Attack);
        matado += m.iter().filter(|x| x.contains("Has matado a")).count();
    }
    assert_eq!(matado, 1);
    assert_eq!(s.w.users[d.b as usize].flags.muerto, 1);
    assert_eq!(s.w.users[d.b as usize].stats.min_hp, 0);
}

#[test]
fn golpear_saca_de_ocultarse_y_al_golpeado_de_meditar() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::MAGO);
    s.w.users[d.a as usize].flags.oculto = 1;
    s.w.users[d.a as usize].counters.tiempo_oculto = 1000;
    s.w.users[d.b as usize].flags.meditando = true;
    s.w.users[d.a as usize].stats.min_sta = 100;
    d.r.fetch_add(2000, Ordering::SeqCst);
    let m = s.enviar(d.ca, &ClientPacket::Attack);
    assert_eq!(s.w.users[d.a as usize].flags.oculto, 0);
    assert!(dice(&m, "Has vuelto a ser visible"), "{m:?}");
    // Al golpeado (si le pegó) lo saca de meditar; si falló, el VB6 no lo saca.
    d.golpes(&mut s, 40);
    s.w.users[d.b as usize].flags.meditando = true;
    d.golpes(&mut s, 40);
    assert!(!s.w.users[d.b as usize].flags.meditando);
}

// ------------------------------------------------------------------ hechizos

#[test]
fn hechizo_fuera_de_la_pantalla_no_gasta_mana() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    // B lejos en X (fuera de RANGO_VISION_X = 8).
    s.llevar(d.b, WorldPos { x: d.p.x + 3, ..d.p });
    let mana = s.w.users[d.a as usize].stats.max_man.max(1000);
    let m = d.lanzar(&mut s, 6, d.p.x + 12, d.p.y);
    assert_eq!(s.w.users[d.a as usize].stats.min_man, mana, "{m:?}");
    // Sobre B, en pantalla: gasta.
    let hp = s.w.users[d.b as usize].stats.min_hp;
    let m = d.lanzar(&mut s, 6, d.p.x + 3, d.p.y);
    assert!(s.w.users[d.a as usize].stats.min_man < mana, "{m:?}");
    assert!(s.w.users[d.b as usize].stats.min_hp < hp, "{m:?}");
}

#[test]
fn hechizo_a_un_muerto_no_gasta_mana() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    s.w.user_die(d.b);
    let mana = s.w.users[d.a as usize].stats.max_man.max(1000);
    let m = d.lanzar(&mut s, 2, d.p.x + 1, d.p.y);
    assert!(dice(&m, "muerto"), "{m:?}");
    assert_eq!(s.w.users[d.a as usize].stats.min_man, mana);
}

#[test]
fn inmovilizar_avisa_una_vez_y_se_va_con_el_tiempo() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    d.lanzar(&mut s, 24, d.p.x + 1, d.p.y);
    let v = s.paquetes(d.cb);
    assert_eq!(s.w.users[d.b as usize].flags.paralizado, 1);
    assert_eq!(cuenta_paralize(&v), 1);
    // Otra vez paralizado: no cambia nada (el cliente alterna su estado con cada ParalizeOK).
    d.lanzar(&mut s, 24, d.p.x + 1, d.p.y);
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 0);
    // Paralizado no camina; el servidor le confirma la posición.
    let p = s.w.users[d.b as usize].pos;
    let v = s.enviar_p(d.cb, &ClientPacket::Walk { heading: heading::EAST }, d.cb);
    assert_eq!(s.w.users[d.b as usize].pos, p);
    assert!(v.iter().any(|x| matches!(x, ServerPacket::PosUpdate { .. })), "{v:?}");
    // Se va al terminar IntervaloParalizado (ticks de GameTimer).
    let iv = s.w.data.server_ini.intervalos.intervalo_paralizado as u32;
    s.tick(&d.r, d.b, iv + 1);
    assert_eq!(s.w.users[d.b as usize].flags.paralizado, 0);
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 1);
    s.tick(&d.r, d.b, 10);
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 0);
}

#[test]
fn remover_paralisis() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    d.lanzar(&mut s, 24, d.p.x + 1, d.p.y);
    s.paquetes(d.cb);
    // Paralizado se puede lanzar (el VB6 no lo impide): B se la saca solo.
    assert_eq!(s.w.users[d.b as usize].flags.paralizado, 1);
    d.r.fetch_add(2000, Ordering::SeqCst);
    {
        let u = &mut s.w.users[d.b as usize];
        u.stats.user_hechizos[0] = 10;
        u.stats.min_man = 1000;
        u.stats.max_man = 1000;
        u.stats.min_sta = u.stats.max_sta.max(100);
        u.stats.user_skills[(skill::MAGIA - 1) as usize] = 100;
    }
    s.enviar(d.cb, &ClientPacket::CastSpell { spell: 1 });
    let v = s.enviar_p(d.cb, &ClientPacket::WorkLeftClick { x: (d.p.x + 1) as u8, y: d.p.y as u8, skill: skill::MAGIA }, d.cb);
    assert_eq!(s.w.users[d.b as usize].flags.paralizado, 0);
    assert_eq!(cuenta_paralize(&v), 1);
}

// ------------------------------------------------------------------ movimiento

#[test]
fn caminar_a_una_baldosa_ocupada_devuelve_la_posicion() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    d.r.fetch_add(5000, Ordering::SeqCst);
    let v = s.enviar_p(d.ca, &ClientPacket::Walk { heading: heading::EAST }, d.ca);
    assert_eq!(s.w.users[d.a as usize].pos, d.p);
    assert!(v.iter().any(|x| matches!(x, ServerPacket::PosUpdate { .. })), "{v:?}");
}

/// D-285 contra el cliente VB6: `engineBaseSpeed = 0.018` y 8 px por tick ⇒ 32 px en 222 ms a pie;
/// montado `0.022` ⇒ 182 ms. Con jitter de red de ±60 ms no se rechaza ningún paso.
#[test]
fn el_control_de_velocidad_no_frena_al_cliente_vb6() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    s.llevar(d.b, WorldPos { x: d.p.x - 3, y: d.p.y - 3, ..d.p });
    for (montado, paso) in [(false, 222u32), (true, 182u32)] {
        s.w.users[d.a as usize].flags.montando = montado as u8;
        d.r.fetch_add(5000, Ordering::SeqCst);
        let mut rechazos = 0;
        let mut t_red = 0i64;
        for i in 0..120u32 {
            // Ida y vuelta este/oeste.
            let h = if (i / 2) % 2 == 0 { heading::EAST } else { heading::WEST };
            // Jitter: los paquetes llegan con demoras de 0 a 60 ms (sin reordenarse).
            let jitter = ((i * 37) % 61) as i64;
            let llegada = (i as i64) * paso as i64 + jitter;
            let espera = (llegada - t_red).max(0);
            t_red += espera;
            d.r.fetch_add(espera as u32, Ordering::SeqCst);
            let antes = s.w.users[d.a as usize].pos;
            s.enviar(d.ca, &ClientPacket::Walk { heading: h });
            if s.w.users[d.a as usize].pos == antes {
                rechazos += 1;
            }
        }
        assert_eq!(rechazos, 0, "montado={montado}");
    }
}

#[test]
fn caminar_descansando_solo_deja_de_descansar() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    s.llevar(d.b, WorldPos { x: d.p.x - 3, y: d.p.y - 3, ..d.p });
    s.w.users[d.a as usize].flags.descansar = true;
    d.r.fetch_add(5000, Ordering::SeqCst);
    let v = s.enviar_p(d.ca, &ClientPacket::Walk { heading: heading::EAST }, d.ca);
    // Los clientes no mueven al personaje descansando: el servidor tampoco.
    assert_eq!(s.w.users[d.a as usize].pos, d.p);
    assert!(!s.w.users[d.a as usize].flags.descansar);
    assert!(v.iter().any(|x| matches!(x, ServerPacket::RestOK)), "{v:?}");
    s.enviar(d.ca, &ClientPacket::Walk { heading: heading::EAST });
    assert_eq!(s.w.users[d.a as usize].pos.x, d.p.x + 1);
}

#[test]
fn sin_combate_sincronizado_se_camina_descansando_y_paralizado_no_hay_posupdate() {
    let mut s = Srv::nuevo("combate_sincronizado = false");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    s.llevar(d.b, WorldPos { x: d.p.x - 3, y: d.p.y - 3, ..d.p });
    s.w.users[d.a as usize].flags.descansar = true;
    d.r.fetch_add(5000, Ordering::SeqCst);
    s.enviar(d.ca, &ClientPacket::Walk { heading: heading::EAST });
    assert_eq!(s.w.users[d.a as usize].pos.x, d.p.x + 1);
    s.w.users[d.a as usize].flags.paralizado = 1;
    let v = s.enviar_p(d.ca, &ClientPacket::Walk { heading: heading::EAST }, d.ca);
    assert!(!v.iter().any(|x| matches!(x, ServerPacket::PosUpdate { .. })), "{v:?}");
}

#[test]
fn sanar_no_manda_paralize_si_no_estaba_paralizado() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CLERIGO, class::GUERRERO);
    // B se sanó a sí mismo con Sanar: queda la inmovilización vieja de una poción o una muerte.
    s.w.users[d.b as usize].flags.inmovilizado = 1;
    s.w.users[d.b as usize].flags.paralizado = 0;
    s.w.users[d.b as usize].stats.min_hp = 10;
    let m = d.lanza(&mut s, d.b, d.cb, 32, d.p.x + 1, d.p.y);
    assert!(s.w.users[d.b as usize].stats.min_hp > 10, "{m:?}");
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 0);
}

#[test]
fn morir_inmovilizado_saca_la_inmovilizacion() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    d.lanzar(&mut s, 24, d.p.x + 1, d.p.y);
    assert_eq!(s.w.users[d.b as usize].flags.inmovilizado, 1);
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 1);
    s.w.user_die(d.b);
    let f = &s.w.users[d.b as usize].flags;
    assert_eq!((f.paralizado, f.inmovilizado), (0, 0));
    assert_eq!(cuenta_paralize(&s.paquetes(d.cb)), 1);
}

// ------------------------------------------------------------------ flechas

/// Un arco (`Proyectil=1`) y las flechas 480.
fn arco(s: &Srv) -> i16 {
    (1..=s.w.data.objs.num())
        .find(|&i| s.w.obj(i).map(|o| o.proyectil == 1 && o.obj_type == 2).unwrap_or(false))
        .expect("sin arco")
}

#[test]
fn flechas_necesitan_municion_y_se_gastan_aunque_fallen() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CAZADOR, class::GUERRERO);
    let a = arco(&s);
    s.dar(d.a, &[(a, 1)]);
    s.w.equipar_inv_item(d.a, 1);
    assert_eq!(s.w.users[d.a as usize].invent.weapon_eqp_obj_index, a);
    s.paquetes(d.ca);
    let tiro = |s: &mut Srv, x: i16, y: i16| {
        d.r.fetch_add(3000, Ordering::SeqCst);
        s.w.users[d.a as usize].stats.min_sta = 100;
        let v = &mut s.w.users[d.b as usize].stats;
        v.min_hp = v.max_hp;
        s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::PROYECTILES })
    };
    let m = tiro(&mut s, d.p.x + 1, d.p.y);
    assert!(dice(&m, "No tenés municiones."), "{m:?}");
    // Con el melee no se usa el arco.
    s.dar(d.a, &[(a, 1), (480, 5)]);
    s.w.equipar_inv_item(d.a, 1);
    s.w.equipar_inv_item(d.a, 2);
    d.r.fetch_add(3000, Ordering::SeqCst);
    s.w.users[d.a as usize].stats.min_sta = 100;
    let m = s.enviar(d.ca, &ClientPacket::Attack);
    assert!(dice(&m, "No podés usar así esta arma."), "{m:?}");
    // Al lado (el VB6 lo permite), lejos en pantalla y a una baldosa vacía: una flecha cada vez.
    tiro(&mut s, d.p.x + 1, d.p.y);
    assert_eq!(s.w.users[d.a as usize].invent.object[1].amount, 4);
    s.llevar(d.b, WorldPos { x: d.p.x + 2, y: d.p.y + 3, ..d.p });
    tiro(&mut s, d.p.x + 2, d.p.y + 3);
    assert_eq!(s.w.users[d.a as usize].invent.object[1].amount, 3);
    tiro(&mut s, d.p.x - 2, d.p.y);
    assert_eq!(s.w.users[d.a as usize].invent.object[1].amount, 2);
    // El intervalo de flechas: dos tiros seguidos, sólo el primero.
    s.w.users[d.a as usize].stats.min_sta = 100;
    tiro(&mut s, d.p.x + 2, d.p.y + 3);
    s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: (d.p.x + 2) as u8, y: (d.p.y + 3) as u8, skill: skill::PROYECTILES });
    assert_eq!(s.w.users[d.a as usize].invent.object[1].amount, 1);
    // Se acaban: la última se gasta y queda sin municiones equipadas.
    tiro(&mut s, d.p.x + 2, d.p.y + 3);
    assert_eq!(s.w.users[d.a as usize].invent.municion_eqp_obj_index, 0);
}

// ------------------------------------------------------------------ estados

#[test]
fn el_veneno_mata_una_sola_vez() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::GUERRERO);
    {
        let u = &mut s.w.users[d.b as usize];
        u.flags.envenenado = 1;
        u.stats.min_hp = 3;
    }
    let iv = s.w.data.server_ini.intervalos.intervalo_veneno as u32;
    s.tick(&d.r, d.b, (iv + 1) * 6);
    assert_eq!(s.w.users[d.b as usize].flags.muerto, 1);
    assert_eq!(s.w.users[d.b as usize].flags.envenenado, 0);
    assert!(s.w.users[d.b as usize].stats.min_hp <= 0);
    let v = s.paquetes(d.cb);
    let muertes = v
        .iter()
        .filter(|p| matches!(p, ServerPacket::CharacterChange { body, .. } if *body == 8 || *body == 145))
        .count();
    assert!(muertes <= 1, "{muertes}");
}

#[test]
fn invisible_y_oculto_atacando_y_al_morir() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::MAGO);
    // B se hace invisible (Invisibilidad sobre sí mismo).
    let m = d.lanza(&mut s, d.b, d.cb, 14, d.p.x + 1, d.p.y);
    let v = s.paquetes(d.cb);
    assert_eq!(s.w.users[d.b as usize].flags.invisible, 1, "{m:?} {v:?}");
    // A le puede pegar si sabe dónde está (el VB6 no lo impide: el golpe va a la baldosa).
    assert!(d.golpes(&mut s, 40) > 0);
    // Muere: deja de ser invisible.
    for _ in 0..80 {
        if s.w.users[d.b as usize].flags.muerto == 1 {
            break;
        }
        d.r.fetch_add(2000, Ordering::SeqCst);
        s.w.users[d.a as usize].stats.min_sta = 100;
        s.w.users[d.b as usize].stats.min_hp = 1;
        s.enviar(d.ca, &ClientPacket::Attack);
    }
    assert_eq!(s.w.users[d.b as usize].flags.muerto, 1);
    assert_eq!(s.w.users[d.b as usize].flags.invisible, 0);
}

/// P-250: a las criaturas también se las apuñala, tan seguido como a un jugador, y con el doble del golpe de más (el
/// `DoApuñalar` del VB6). Se ve el total en amarillo.
#[test]
fn a_las_criaturas_se_las_apunala() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (c, ui) = s.pj(1, "Sombra", class::ASESINO, 30);
    let p = s.plaza_pk();
    s.llevar(ui, p);
    let ni = s.w.spawn_npc(502, WorldPos { y: p.y - 1, ..p }, false, false).unwrap();
    let daga = (1..=s.w.data.objs.num()).find(|&i| s.w.obj(i).is_ok_and(|o| o.name == "Daga de Plata")).unwrap();
    s.dar(ui, &[(daga, 1)]);
    let slot = s.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == daga).unwrap() as u8 + 1;
    s.enviar(c, &ClientPacket::EquipItem { item_slot: slot });
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_obj_index, daga);
    s.enviar(c, &ClientPacket::ChangeHeading { heading: heading::NORTH });
    let (mut golpes, mut punaladas) = (0, 0);
    for _ in 0..3000 {
        r.fetch_add(2000, Ordering::SeqCst);
        let n = &mut s.w.npcs[ni as usize];
        (n.stats.max_hp, n.stats.min_hp, n.flags.inmovilizado, n.contadores.paralisis) = (30_000, 30_000, 1, 10_000);
        let u = &mut s.w.users[ui as usize];
        (u.stats.min_sta, u.stats.user_skills[ao_data::consts::skill::APUNALAR as usize - 1]) = (900, 100);
        s.w.data(c, &{
            let mut q = ByteQueue::with_capacity(usize::MAX);
            ClientPacket::Attack.encode(&mut q).unwrap();
            q.as_slice().to_vec()
        });
        let v = s.paquetes(c);
        let golpe = v.iter().find_map(|p| if let ServerPacket::UserHitNPC { damage } = p { Some(*damage) } else { None });
        golpes += golpe.is_some() as i32;
        let de_mas = v.iter().find_map(|p| match p {
            ServerPacket::ConsoleMsg { chat, .. } => chat.strip_prefix("Has apuñalado la criatura por ")?.parse::<i32>().ok(),
            _ => None,
        });
        let total = v.iter().find_map(|p| match p {
            ServerPacket::ChatOverHead { chat, red: 255, green: 255, blue: 0, .. } => chat.trim_matches(['¡', '!']).parse::<i32>().ok(),
            _ => None,
        });
        punaladas += de_mas.is_some() as i32;
        assert_eq!(de_mas, golpe.filter(|_| de_mas.is_some()).map(|g| g * 2));
        assert_eq!(total, de_mas.map(|d| d * 3 / 2), "{v:?}");
        if let Some(d) = de_mas {
            assert_eq!(s.w.npcs[ni as usize].stats.min_hp, 30_000 - d * 3 / 2);
        }
    }
    let t = punaladas as f64 / golpes as f64;
    assert!(golpes > 500 && (0.18..0.30).contains(&t), "{punaladas} de {golpes}: {t}");
}

// ------------------------------------------------------------------ guardias

#[test]
fn guardia_inmovilizado_pega_a_los_lados() {
    // VB6: sólo hacia donde mira. D-593: a quien tenga al lado.
    guardia_inmovilizado("inmovilizada_se_defiende = false", 0);
    guardia_inmovilizado("", 1);
}

fn guardia_inmovilizado(compat: &str, de_espaldas: i16) {
    let mut s = Srv::nuevo(compat);
    let r = reloj(&mut s);
    let (c, ui) = s.pj(1, "Intruso", class::GUERRERO, 45);
    s.bando(ui, Faccion::Caos);
    // Banderbill (59, Sagrada Orden) sin sus guardias y con uno puesto por el test.
    for i in 1..=s.w.last_npc {
        let n = &s.w.npcs[i as usize];
        if n.flags.npc_active && n.pos.map == 59 && (n.npc_type == 2 || n.npc_type == 8) {
            s.w.quitar_npc(i);
        }
    }
    let p = (15..=85)
        .flat_map(|y| (15..=85).map(move |x| WorldPos { map: 59, x, y }))
        .find(|q| {
            (-1..=1i16).all(|d| {
                (-1..=1i16).all(|e| s.w.legal_pos(59, q.x + d, q.y + e, false, true).unwrap_or(false))
            })
        })
        .unwrap();
    let g = s.w.spawn_npc(6, p, false, false).unwrap();
    s.llevar(ui, WorldPos { x: p.x + 1, ..p });
    s.paquetes(c);
    let ronda = |s: &mut Srv, mira: u8| -> i16 {
        for _ in 0..12 {
            {
                let n = &mut s.w.npcs[g as usize];
                n.flags.inmovilizado = 1;
                n.flags.paralizado = 0;
                n.contadores.paralisis = 10_000;
                n.flags.lanza_spells = 0;
                n.ch.heading = mira as i32;
            }
            s.w.users[ui as usize].stats.min_hp = s.w.users[ui as usize].stats.max_hp;
            r.fetch_add(1600, Ordering::SeqCst);
            s.w.npc_ataca_timer();
            s.w.timer_ai();
            if s.w.users[ui as usize].stats.min_hp < s.w.users[ui as usize].stats.max_hp {
                return 1;
            }
        }
        0
    };
    assert_eq!(ronda(&mut s, heading::NORTH), de_espaldas, "inmovilizado, mirando al norte, al del este");
    assert_eq!(s.w.users[ui as usize].pos.x, p.x + 1);
    assert_eq!(ronda(&mut s, heading::EAST), 1, "mirando al intruso nunca le pegó");
}

#[test]
fn el_que_se_fue_del_mapa_no_recibe_golpes_ni_hechizos() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::MAGO, class::GUERRERO);
    let hp = s.w.users[d.b as usize].stats.min_hp;
    // B sale por un teleport a otro mapa.
    let otro = s.libre(if d.p.map == 1 { 34 } else { 1 }, None);
    s.llevar(d.b, otro);
    assert_eq!(s.w.tile(d.p.map, d.p.x + 1, d.p.y).unwrap().user_index, 0);
    assert_eq!(d.golpes(&mut s, 5), 0);
    let m = d.lanzar(&mut s, 6, d.p.x + 1, d.p.y);
    assert!(dice(&m, "Target invalido") || m.is_empty(), "{m:?}");
    assert_eq!(s.w.users[d.b as usize].stats.min_hp, hp);
}

// ------------------------------------------------------------------ D-595: armas largas

const LANZA_VIGIA: i16 = 2055;
const ESPADA_LARGA: i16 = 2;

/// Con `arma` en la mano, ¿le pega a B, parado a `lejos` casillas al este?
fn llega(s: &mut Srv, d: &Duelo, arma: i16, lejos: i16) -> bool {
    s.w.users[d.a as usize].invent.weapon_eqp_obj_index = arma;
    s.w.users[d.a as usize].stats.user_skills = [100; 27];
    s.w.users[d.b as usize].stats.user_skills = [0; 27];
    s.llevar(d.b, WorldPos { x: d.p.x + lejos, ..d.p });
    s.w.users[d.b as usize].stats.min_hp = s.w.users[d.b as usize].stats.max_hp;
    s.w.users[d.a as usize].ch.heading = heading::EAST as i32;
    d.golpes(s, 40) > 0
}

#[test]
fn las_armas_largas_las_usan_el_guerrero_y_el_mercenario() {
    let s = Srv::nuevo("");
    let largas: Vec<_> = s.w.data.objs.objs.iter().filter(|o| o.alcance > 1).collect();
    assert_eq!(largas.len(), 11);
    for (k, o) in largas.iter().enumerate() {
        let puede = |c: u8| !o.clase_prohibida_v09.contains(&c);
        assert!(puede(class::GUERRERO) && puede(class::MERCENARIO), "{}", o.name);
        assert!(!ao_game::arrojadizas::es_arrojadiza(o), "{}: con un arma arrojadiza no se pega", o.name); // D-647
        // Las tres del original las conserva quien ya las usaba; las nuevas son sólo de ellos.
        if k >= 3 {
            assert_eq!((1..=18).filter(|&c| puede(c)).count(), 2, "{}", o.name);
            assert_eq!(o.dos_manos, 1, "{}", o.name);
        }
    }
}

#[test]
fn el_guerrero_y_el_mercenario_pegan_a_dos_casillas_con_armas_largas() {
    for clase in [class::GUERRERO, class::MERCENARIO] {
        let mut s = Srv::nuevo("");
        let d = duelo(&mut s, clase, class::CLERIGO);
        assert!(llega(&mut s, &d, LANZA_VIGIA, 1));
        assert!(llega(&mut s, &d, LANZA_VIGIA, 2));
        assert!(!llega(&mut s, &d, LANZA_VIGIA, 3));
        for lanza in [656, 742] {
            assert!(llega(&mut s, &d, lanza, 1) && llega(&mut s, &d, lanza, 2), "{lanza}");
        }
        assert!(llega(&mut s, &d, ESPADA_LARGA, 1));
        assert!(!llega(&mut s, &d, ESPADA_LARGA, 2), "con una espada, sólo al de adelante");
        // Una pared en el medio lo tapa.
        let medio = WorldPos { x: d.p.x + 1, ..d.p };
        s.w.tile_mut(medio.map, medio.x, medio.y).unwrap().blocked = 1;
        assert!(!llega(&mut s, &d, LANZA_VIGIA, 2));
        s.w.tile_mut(medio.map, medio.x, medio.y).unwrap().blocked = 0;
        // Y otro en el medio recibe el golpe.
        let (_, c) = s.pj(3, "Tercero", class::CLERIGO, 30);
        s.bando(c, Faccion::Caos);
        s.llevar(c, medio);
        (s.w.users[c as usize].stats.max_hp, s.w.users[c as usize].stats.min_hp) = (30_000, 30_000);
        assert!(!llega(&mut s, &d, LANZA_VIGIA, 2));
        assert!(s.w.users[c as usize].stats.min_hp < 30_000);
    }
    // Las demás clases, y con la opción apagada, no.
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::PALADIN, class::CLERIGO);
    assert!(!llega(&mut s, &d, LANZA_VIGIA, 2));
    let mut s = Srv::nuevo("armas_largas = false");
    let d = duelo(&mut s, class::GUERRERO, class::CLERIGO);
    assert!(!llega(&mut s, &d, LANZA_VIGIA, 2) && llega(&mut s, &d, LANZA_VIGIA, 1));
}

#[test]
fn con_un_arma_larga_tambien_se_les_llega_a_las_criaturas() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::CLERIGO);
    s.llevar(d.b, WorldPos { x: d.p.x - 2, ..d.p });
    let ni = s.w.spawn_npc(502, WorldPos { x: d.p.x + 2, ..d.p }, false, false).unwrap() as usize;
    assert_eq!(s.w.npcs[ni].pos.x, d.p.x + 2);
    let u = &mut s.w.users[d.a as usize];
    (u.invent.weapon_eqp_obj_index, u.stats.user_skills, u.ch.heading) = (LANZA_VIGIA, [100; 27], heading::EAST as i32);
    let hp = s.w.npcs[ni].stats.min_hp;
    for _ in 0..40 {
        d.r.fetch_add(2000, Ordering::SeqCst);
        s.w.users[d.a as usize].stats.min_sta = 100;
        s.enviar(d.ca, &ClientPacket::Attack);
        if s.w.npcs[ni].stats.min_hp < hp {
            return;
        }
    }
    panic!("no le llegó");
}

// ------------------------------------------------------------------ golpe en área (D-635, D-637)

/// Zombies alrededor del que está pegado a A: el golpeado, los cuatro que lo tocan y uno que no. Todos con mucha vida.
fn zombies(s: &mut Srv, d: &Duelo) -> Vec<usize> {
    s.llevar(d.b, WorldPos { x: d.p.x - 3, ..d.p });
    [(1, 0), (2, 0), (1, 1), (1, -1), (2, 1), (4, 0)]
        .map(|(x, y)| {
            let p = WorldPos { x: d.p.x + x, y: d.p.y + y, ..d.p };
            let ni = s.w.spawn_npc(502, p, false, false).unwrap() as usize;
            assert_eq!(s.w.npcs[ni].pos, p);
            (s.w.npcs[ni].stats.max_hp, s.w.npcs[ni].stats.min_hp) = (1_000_000, 1_000_000);
            ni
        })
        .to_vec()
}

/// Un golpe que acierte con `arma`: lo que perdió cada uno.
fn golpe_a_los_zombies(s: &mut Srv, d: &Duelo, z: &[usize], arma: i16, flecha: i16) -> (Vec<i32>, Vec<String>) {
    let mut dijo = Vec::new();
    for _ in 0..80 {
        d.r.fetch_add(3000, Ordering::SeqCst);
        for &n in z {
            s.w.npcs[n].stats.min_hp = s.w.npcs[n].stats.max_hp;
        }
        let u = &mut s.w.users[d.a as usize];
        (u.invent.weapon_eqp_obj_index, u.stats.user_skills, u.stats.min_sta) = (arma, [100; 27], 100);
        u.ch.heading = heading::EAST as i32;
        let msj = if flecha > 0 {
            // Un clic elige primero al que está una casilla más abajo (la cabeza).
            let u = &mut s.w.users[d.a as usize];
            (u.invent.weapon_eqp_slot, u.invent.municion_eqp_slot, u.invent.municion_eqp_obj_index) = (1, 2, flecha);
            for (k, o) in [(0, arma), (1, flecha)] {
                let c = &mut u.invent.object[k];
                (c.obj_index, c.amount, c.equipped) = (o, 100, 1);
            }
            s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: d.p.x as u8 + 1, y: d.p.y as u8 - 1, skill: skill::PROYECTILES })
        } else {
            s.enviar(d.ca, &ClientPacket::Attack)
        };
        if s.w.npcs[z[0]].stats.min_hp < 1_000_000 {
            return (z.iter().map(|&n| 1_000_000 - s.w.npcs[n].stats.min_hp).collect(), msj);
        }
        dijo = msj;
    }
    panic!("nunca acertó: {dijo:?}");
}

const HACHA: i16 = 1668;
const ARCO: i16 = 1684;
const FLECHA_ELECTRICA: i16 = 1086;

#[test]
fn el_hacha_alcanza_a_las_criaturas_de_al_lado() {
    for clase in [class::GUERRERO, class::MERCENARIO, class::GLADIADOR] {
        let mut s = Srv::nuevo("");
        let d = duelo(&mut s, clase, class::CLERIGO);
        let z = zombies(&mut s, &d);
        let exp = s.w.users[d.a as usize].stats.exp;
        let (v, msj) = golpe_a_los_zombies(&mut s, &d, &z, HACHA, 0);
        // Las tres primeras de las que lo tocan, y nunca más de tres.
        let parte = v[0] * 35 / 100;
        assert_eq!(v[1..].iter().filter(|&&x| x == parte).count(), 3, "{v:?}");
        assert_eq!(v[1..].iter().filter(|&&x| x == 0).count(), 2, "{v:?}");
        assert_eq!(v[5], 0, "no lo toca");
        assert!(dice(&msj, &format!("Zombie, Zombie y Zombie por {parte}.")), "{msj:?}");
        assert!(s.w.users[d.a as usize].stats.exp >= exp);
        // Quedan peleando con él, y la atacada sigue siendo la que eligió.
        assert_eq!(z[1..].iter().filter(|&&n| s.w.npcs[n].flags.attacked_by == d.a).count(), 3);
        assert_eq!(s.w.users[d.a as usize].flags.npc_atacado as usize, z[0]);
    }
}

#[test]
fn el_golpe_en_area_puede_matar_y_no_toca_a_jugadores_ni_jefes_ni_guardias() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::CLERIGO);
    let z = zombies(&mut s, &d);
    // Un jugador en el lugar de uno, un jefe, una mansa y una de otro: ninguno recibe nada.
    s.w.quitar_npc(z[1] as i16);
    s.llevar(d.b, WorldPos { x: d.p.x + 2, ..d.p });
    s.w.npcs[z[2]].flags.reaparece_min = 60;
    s.w.npcs[z[3]].hostile = 0;
    s.w.npcs[z[4]].maestro_user = d.b;
    let hp = s.w.users[d.b as usize].stats.min_hp;
    let (v, _) = golpe_a_los_zombies(&mut s, &d, &[z[0], z[2], z[3], z[4]], HACHA, 0);
    assert_eq!(v[1..], [0, 0, 0]);
    assert_eq!(s.w.users[d.b as usize].stats.min_hp, hp);
    // Una con poca vida muere y le da su experiencia.
    (s.w.npcs[z[4]].maestro_user, s.w.npcs[z[4]].stats.max_hp) = (0, 2);
    let n = &s.w.npcs[z[4]].stats;
    assert!(n.max_hp == 2);
    golpe_a_los_zombies(&mut s, &d, &[z[0], z[4]], HACHA, 0);
    assert!(!s.w.npcs[z[4]].flags.npc_active || s.w.npcs[z[4]].stats.min_hp > 0, "murió y se fue");
}

#[test]
fn sin_hacha_o_con_otra_clase_no_hay_golpe_en_area() {
    let solo = |compat: &str, clase: u8, arma: i16, flecha: i16| {
        let mut s = Srv::nuevo(compat);
        let d = duelo(&mut s, clase, class::CLERIGO);
        let z = zombies(&mut s, &d);
        golpe_a_los_zombies(&mut s, &d, &z, arma, flecha).0[1..].iter().all(|&x| x == 0)
    };
    assert!(solo("", class::GUERRERO, ESPADA_LARGA, 0));
    assert!(solo("", class::PALADIN, HACHA, 0));
    assert!(solo("golpe_en_area = false", class::GUERRERO, HACHA, 0));
    assert!(!solo("", class::CAZADOR, ARCO, FLECHA_ELECTRICA));
    assert!(solo("", class::CAZADOR, ARCO, 480), "la flecha común, a uno solo");
    assert!(solo("", class::GUERRERO, ARCO, FLECHA_ELECTRICA));
}

const FLECHA_ENVENENANTE: i16 = 1083;
const FLECHA_INCENDIARIA: i16 = 1084;
const FLECHA_PARALIZANTE: i16 = 1085;

/// Un cazador con esa flecha y su blanco al lado. El fuego y el veneno se cuentan aparte del golpe.
fn arquero(compat: &str, flecha: i16) -> (Srv, Duelo) {
    let mut s = Srv::nuevo(compat);
    let d = duelo(&mut s, class::CAZADOR, class::CLERIGO);
    let u = &mut s.w.users[d.a as usize];
    (u.invent.weapon_eqp_obj_index, u.invent.weapon_eqp_slot) = (ARCO, 1);
    (u.invent.municion_eqp_obj_index, u.invent.municion_eqp_slot) = (flecha, 2);
    for (k, o) in [(0, ARCO), (1, flecha)] {
        let c = &mut u.invent.object[k];
        (c.obj_index, c.amount, c.equipped) = (o, 10_000, 1);
    }
    (s, d)
}

/// Tira hasta acertarle a B, que queda con la vida que tenía.
fn flechazo(s: &mut Srv, d: &Duelo) -> Vec<String> {
    for _ in 0..80 {
        d.r.fetch_add(3000, Ordering::SeqCst);
        let u = &mut s.w.users[d.a as usize];
        (u.stats.user_skills, u.stats.min_sta) = ([100; 27], 100);
        let v = &mut s.w.users[d.b as usize].stats;
        let antes = std::mem::replace(&mut v.min_hp, 30_000);
        let msj = s.enviar(d.ca, &ClientPacket::WorkLeftClick { x: d.p.x as u8 + 1, y: d.p.y as u8, skill: skill::PROYECTILES });
        let v = &mut s.w.users[d.b as usize].stats;
        let acerto = v.min_hp < 30_000;
        v.min_hp = antes;
        if acerto {
            return msj;
        }
    }
    panic!("nunca acertó");
}

#[test]
fn la_flecha_incendiaria_quema_tres_segundos() {
    let (mut s, d) = arquero("", FLECHA_INCENDIARIA);
    let vida = |s: &Srv| s.w.users[d.b as usize].stats.min_hp;
    s.w.users[d.b as usize].stats.min_hp = 1000;
    let m = flechazo(&mut s, &d);
    assert!(dice(&m, "¡Tu flecha prendió fuego a Victima!"), "{m:?}");
    assert_eq!(vida(&s), 1000, "el fuego empieza al segundo");
    let mut v = Vec::new();
    for _ in 0..5 {
        s.w.pasar_segundo();
        v.push(vida(&s));
    }
    assert_eq!(v, [970, 940, 910, 910, 910]);
    // Otra flecha empieza la cuenta de nuevo, no la suma.
    flechazo(&mut s, &d);
    s.w.pasar_segundo();
    let m = flechazo(&mut s, &d);
    assert!(!dice(&m, "prendió fuego"), "ya se quemaba: {m:?}");
    for _ in 0..5 {
        s.w.pasar_segundo();
    }
    assert_eq!(vida(&s), 910 - 30 - 90);
}

#[test]
fn el_que_muere_quemado_cuenta_para_el_que_tiro() {
    let (mut s, d) = arquero("", FLECHA_INCENDIARIA);
    s.w.users[d.b as usize].stats.min_hp = 40;
    flechazo(&mut s, &d);
    let exp = s.w.users[d.a as usize].stats.exp;
    s.w.pasar_segundo();
    assert_eq!((s.w.users[d.b as usize].stats.min_hp, s.w.users[d.b as usize].flags.muerto), (10, 0));
    s.w.pasar_segundo();
    assert_eq!(s.w.users[d.b as usize].flags.muerto, 1);
    let m = s.drain(d.ca);
    assert!(dice(&m, "Has matado a Victima!") && s.w.users[d.a as usize].stats.exp > exp, "{m:?}");
    // Revive enseguida: ya no se quema.
    s.w.revivir_usuario(d.b);
    s.w.users[d.b as usize].stats.min_hp = 200;
    s.w.pasar_segundo();
    assert_eq!(s.w.users[d.b as usize].stats.min_hp, 200);
}

#[test]
fn el_fuego_se_apaga_si_uno_de_los_dos_ya_no_esta() {
    for caso in 0..4 {
        let (mut s, d) = arquero("", FLECHA_INCENDIARIA);
        s.w.users[d.b as usize].stats.min_hp = 200;
        flechazo(&mut s, &d);
        match caso {
            0 => s.w.user_die(d.a),
            1 => s.w.close_user(d.a),
            2 | 3 => {
                let quien = if caso == 2 { d.a } else { d.b };
                s.w.warp_user_char(quien, 34, 50, 50, false).unwrap();
                assert_ne!(s.w.users[quien as usize].pos.map, d.p.map);
            }
            _ => unreachable!(),
        }
        s.w.pasar_segundo();
        assert_eq!(s.w.users[d.b as usize].stats.min_hp, 200, "caso {caso}");
    }
}

#[test]
fn el_fuego_se_apaga_al_salir_de_la_arena() {
    // Los dos adentro quema; si uno pone un pie afuera, no: la muerte contaría como una de la calle.
    for sale in [None, Some(true), Some(false)] {
        let (mut s, d) = arquero("", FLECHA_INCENDIARIA);
        let t = |s: &mut Srv, x: i16, v: i32| s.w.tile_mut(d.p.map, d.p.x + x, d.p.y).unwrap().trigger = v;
        t(&mut s, 0, 6);
        t(&mut s, 1, 6);
        s.w.users[d.b as usize].stats.min_hp = 200;
        flechazo(&mut s, &d);
        if let Some(el_que_tira) = sale {
            t(&mut s, if el_que_tira { 0 } else { 1 }, 0);
        }
        s.w.pasar_segundo();
        assert_eq!(s.w.users[d.b as usize].stats.min_hp, if sale.is_some() { 200 } else { 170 }, "{sale:?}");
    }
}

#[test]
fn el_fuego_no_delata_al_que_no_se_ve() {
    for escondido in [false, true] {
        let (mut s, d) = arquero("", FLECHA_INCENDIARIA);
        s.w.users[d.b as usize].stats.min_hp = 200;
        flechazo(&mut s, &d);
        s.w.users[d.b as usize].flags.invisible = u8::from(escondido) as _;
        s.drain(d.ca);
        s.w.pasar_segundo();
        let p = s.paquetes(d.ca);
        let marca = p.iter().any(|p| matches!(p, ServerPacket::CharParticleCreate { .. } | ServerPacket::CreateFX { .. }));
        assert_eq!(marca, !escondido, "{p:?}");
        assert_eq!(s.w.users[d.b as usize].stats.min_hp, 170);
    }
}

#[test]
fn el_fuego_en_una_criatura_da_experiencia_y_la_mata() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CAZADOR, class::CLERIGO);
    let z = zombies(&mut s, &d);
    let (_, m) = golpe_a_los_zombies(&mut s, &d, &z[..1], ARCO, FLECHA_INCENDIARIA);
    assert!(dice(&m, "prendió fuego a la criatura"), "{m:?}");
    let n = &mut s.w.npcs[z[0]];
    (n.stats.max_hp, n.stats.min_hp, n.give_exp, n.flags.exp_count) = (100, 50, 1000, 1000);
    let exp = |s: &Srv| s.w.users[d.a as usize].stats.exp;
    let e0 = exp(&s);
    s.w.pasar_segundo();
    assert_eq!(s.w.npcs[z[0]].stats.min_hp, 20);
    let e1 = exp(&s);
    assert!(e1 > e0);
    let nacio = s.w.npcs[z[0]].nacio;
    s.w.pasar_segundo();
    assert!(!s.w.npcs[z[0]].flags.npc_active || s.w.npcs[z[0]].nacio != nacio, "murió");
    assert!(exp(&s) > e1);
    // A la que ocupe su lugar no le pasa nada.
    s.w.npcs[z[0]].stats.min_hp = 77;
    s.w.pasar_segundo();
    assert_eq!(s.w.npcs[z[0]].stats.min_hp, 77);
}

#[test]
fn la_flecha_paralizante_sale_tres_de_cada_diez() {
    // A un jugador lo inmoviliza y respeta la pausa entre dos.
    let (mut s, d) = arquero("", FLECHA_PARALIZANTE);
    s.w.users[d.b as usize].stats.min_hp = 1000;
    let mut veces = 0;
    for _ in 0..400 {
        flechazo(&mut s, &d);
        let u = &mut s.w.users[d.b as usize];
        if u.flags.paralizado == 1 {
            assert_eq!((u.flags.inmovilizado, u.counters.paralisis), (1, 375), "15 s");
            veces += 1;
            (u.flags.paralizado, u.flags.inmovilizado, u.counters.paralisis, u.flags.golpe_paraliza_hasta) = (0, 0, 0, 0);
        }
    }
    assert!((85..=155).contains(&veces), "{veces} de 400");
    // Al que se la sacan antes de tiempo le quedan 2 segundos sin otra, no los que faltaban.
    let ahora = s.w.get_tick_count();
    s.w.users[d.b as usize].flags.golpe_paraliza_hasta = ahora + 17_000;
    s.w.users[d.b as usize].flags.paralizado = 1;
    s.w.pasar_segundo();
    assert_eq!(s.w.users[d.b as usize].flags.golpe_paraliza_hasta, ahora + 17_000);
    s.w.users[d.b as usize].flags.paralizado = 0;
    s.w.pasar_segundo();
    assert_eq!(s.w.users[d.b as usize].flags.golpe_paraliza_hasta, ahora + 2_000);
    s.w.users[d.b as usize].flags.pelea.pausa_hasta = ahora + 10_000_000;
    for _ in 0..40 {
        flechazo(&mut s, &d);
        assert_eq!(s.w.users[d.b as usize].flags.paralizado, 0, "en la pausa no");
    }
}

#[test]
fn la_flecha_paralizante_en_criaturas_jefes_e_inmunes() {
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CAZADOR, class::CLERIGO);
    // La marca que dejan los golpes con Artes marciales no es la de la flecha.
    let z = zombies(&mut s, &d);
    let n = z[0];
    let tirar = |s: &mut Srv, veces: usize| -> Vec<(u8, u8, i16)> {
        let mut v = Vec::new();
        for _ in 0..veces {
            let (_, m) = golpe_a_los_zombies(s, &d, &z[..1], ARCO, FLECHA_PARALIZANTE);
            if dice(&m, "paralizó a la criatura") {
                let c = &s.w.npcs[n];
                v.push((c.flags.paralizado, c.flags.inmovilizado, c.contadores.paralisis));
            }
            let c = &mut s.w.npcs[n];
            (c.flags.paralizado, c.flags.inmovilizado, c.contadores.paralisis, c.flags.golpe_paraliza_hasta) = (0, 0, 0, 0);
        }
        v
    };
    let v = tirar(&mut s, 100);
    let tics = (15_000 / s.w.data.server_ini.intervalos.timer_ai - 1) as i16;
    assert!((10..=45).contains(&v.len()) && v.iter().all(|&x| x == (1, 0, tics)), "{v:?}");
    // A un jefe, 3 segundos y una vez por minuto (el reloj corre 3 s por flecha).
    s.w.npcs[n].flags.reaparece_min = 60;
    let v = tirar(&mut s, 60);
    assert!((1..=4).contains(&v.len()), "{v:?}");
    assert!(v.iter().all(|x| x.2 < tics), "{v:?}");
    s.w.npcs[n].flags.reaparece_min = 0;
    s.w.npcs[n].flags.afecta_paralisis = 1;
    assert_eq!(tirar(&mut s, 60), []);
}

/// D-664: el arma con `Paraliza,15`. 15 de cada 100 golpes, 4 segundos, sin sumarse a la Orbe Acuática, y no a los jefes.
#[test]
fn el_arma_que_paraliza() {
    use ao_data::objs::{efecto_magico, Potenciador};
    const INVIERNO: i16 = 2137;
    const SUPERANILLO: i16 = 700;
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::GUERRERO, class::CLERIGO);
    assert_eq!(s.w.obj(INVIERNO).unwrap().potenciador, Some((Potenciador::Paraliza, 15)));
    let orbe = (1..=s.w.data.objs.num()).find(|&i| s.w.obj(i).is_ok_and(|o| o.efecto_magico == efecto_magico::PARALIZA)).unwrap();
    s.w.users[d.a as usize].invent.weapon_eqp_obj_index = INVIERNO;
    let mil = |s: &mut Srv| {
        let mut veces = 0;
        for _ in 0..1000 {
            s.w.nudillos_paralizan_usuario(d.a, d.b).unwrap();
            let u = &mut s.w.users[d.b as usize];
            if u.flags.paralizado == 1 {
                assert_eq!(u.counters.paralisis, 100, "4 s");
                veces += 1;
                (u.flags.paralizado, u.counters.paralisis, u.flags.golpe_paraliza_hasta) = (0, 0, 0);
            }
        }
        veces
    };
    let n = mil(&mut s);
    assert!((100..=205).contains(&n), "{n} de 1000");
    let m = s.drain(d.ca);
    assert!(dice(&m, "Tu golpe con Invierno Quieto ha paralizado"), "{m:?}");
    // Con la Orbe Acuática sería 20 de cada 100, y durando 10 segundos.
    s.w.users[d.a as usize].invent.anillo_eqp_obj_index = orbe;
    let n = mil(&mut s);
    assert!((100..=205).contains(&n), "{n} de 1000 con la orbe");
    // El anillo antiparálisis y la pausa lo frenan.
    s.w.users[d.b as usize].invent.anillo_eqp_obj_index = SUPERANILLO;
    assert_eq!(mil(&mut s), 0);
    s.w.users[d.b as usize].invent.anillo_eqp_obj_index = 0;
    s.w.users[d.b as usize].flags.pelea.pausa_hasta = s.w.get_tick_count() + 10_000;
    assert_eq!(mil(&mut s), 0);
    // A una criatura, los mismos 4 segundos y 2 de pausa. A un jefe, nada.
    let z = zombies(&mut s, &d)[0];
    let tics = (4000 / s.w.data.server_ini.intervalos.timer_ai) as i16;
    let mut veces = 0;
    for _ in 0..1000 {
        let ahora = s.w.get_tick_count();
        s.w.nudillos_paralizan_npc(d.a, z as i16);
        let c = &mut s.w.npcs[z];
        if c.flags.paralizado == 1 {
            assert_eq!((c.contadores.paralisis, c.flags.golpe_paraliza_hasta - ahora), (tics, 6000));
            veces += 1;
            (c.flags.paralizado, c.contadores.paralisis, c.flags.golpe_paraliza_hasta) = (0, 0, 0);
        }
    }
    assert!((100..=205).contains(&veces), "{veces} de 1000 a la criatura");
    s.w.npcs[z].flags.reaparece_min = 60;
    (0..1000).for_each(|_| s.w.nudillos_paralizan_npc(d.a, z as i16));
    assert_eq!(s.w.npcs[z].flags.paralizado, 0);
}

/// Al jugador la flecha lo clava en el lugar, pero gira, pega y lanza hechizos; a los 15 segundos camina. La criatura
/// no hace nada.
#[test]
fn el_inmovilizado_por_una_flecha_puede_pelear() {
    let (mut s, d) = arquero("", FLECHA_PARALIZANTE);
    s.w.users[d.b as usize].stats.min_hp = 5000;
    let mut m = Vec::new();
    while s.w.users[d.b as usize].flags.paralizado == 0 {
        s.drain(d.cb);
        flechazo(&mut s, &d);
        m = s.drain(d.cb);
    }
    assert!(dice(&m, "Podés girar, pegar y lanzar hechizos."), "{m:?}");
    let donde = s.w.users[d.b as usize].pos;
    for h in [heading::NORTH, heading::SOUTH, heading::EAST, heading::WEST] {
        s.enviar(d.cb, &ClientPacket::ChangeHeading { heading: h });
        assert_eq!(s.w.users[d.b as usize].ch.heading, h as i32, "gira");
        d.r.fetch_add(1000, Ordering::SeqCst);
        s.enviar(d.cb, &ClientPacket::Walk { heading: h });
        assert_eq!(s.w.users[d.b as usize].pos, donde, "no camina");
    }
    // Un hechizo (Curar heridas leves) sobre sí mismo.
    let u = &mut s.w.users[d.b as usize];
    (u.stats.user_hechizos[0], u.stats.min_man, u.stats.max_man, u.stats.min_sta, u.stats.min_hp) = (3, 2000, 2000, 500, 10);
    u.stats.user_skills[(skill::MAGIA - 1) as usize] = 100;
    u.flags.hechizo = 0;
    s.enviar(d.cb, &ClientPacket::CastSpell { spell: 1 });
    d.r.fetch_add(3000, Ordering::SeqCst);
    let m = s.enviar(d.cb, &ClientPacket::WorkLeftClick { x: donde.x as u8, y: donde.y as u8, skill: skill::MAGIA });
    assert!(s.w.users[d.b as usize].stats.min_hp > 10, "se cura: {m:?}");
    assert_eq!(s.w.users[d.b as usize].flags.paralizado, 1);
    // Y le pega a quien tiene al lado (que ahí ya no está protegido por su ciudad).
    s.bando(d.a, Faccion::Milicia);
    s.w.users[d.a as usize].stats.min_hp = 5000;
    s.enviar(d.cb, &ClientPacket::ChangeHeading { heading: heading::WEST });
    let mut m = Vec::new();
    for _ in 0..60 {
        d.r.fetch_add(3000, Ordering::SeqCst);
        s.w.users[d.b as usize].stats.min_sta = 500;
        m = s.enviar(d.cb, &ClientPacket::Attack);
    }
    assert!(s.w.users[d.a as usize].stats.min_hp < 5000, "{m:?}");
}

#[test]
fn la_flecha_envenenante_envenena_siempre() {
    let (mut s, d) = arquero("", FLECHA_ENVENENANTE);
    for _ in 0..15 {
        s.w.users[d.b as usize].flags.envenenado = 0;
        let m = flechazo(&mut s, &d);
        assert_eq!(s.w.users[d.b as usize].flags.envenenado, 2, "{m:?}");
        assert!(dice(&m, "¡Tu flecha envenenó a Victima!"), "{m:?}");
    }
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CAZADOR, class::CLERIGO);
    let z = zombies(&mut s, &d);
    golpe_a_los_zombies(&mut s, &d, &z[..1], ARCO, FLECHA_ENVENENANTE);
    let n = &s.w.npcs[z[0]];
    assert_eq!((n.flags.envenenado, n.contadores.veneno_restante), (2, ao_game::ai_npc::VENENO_NPC_TICS));
}

/// El veneno le saca a la criatura un porcentaje de la vida. El de una flecha tiene tope; el de un hechizo, no.
#[test]
fn el_veneno_de_la_flecha_tiene_tope() {
    let saca = |s: &mut Srv, n: usize| -> i32 {
        let c = &mut s.w.npcs[n];
        c.stats.min_hp = c.stats.max_hp;
        for _ in 0..ao_game::ai_npc::VENENO_NPC_CADA {
            s.w.efecto_veneno_npc(n as i16);
        }
        s.w.npcs[n].stats.max_hp - s.w.npcs[n].stats.min_hp
    };
    let mut s = Srv::nuevo("");
    let d = duelo(&mut s, class::CAZADOR, class::CLERIGO);
    let z = zombies(&mut s, &d);
    golpe_a_los_zombies(&mut s, &d, &z[..1], ARCO, FLECHA_ENVENENANTE);
    s.w.npcs[z[0]].stats.max_hp = 40_000;
    let v = saca(&mut s, z[0]);
    assert!((82..=90).contains(&v), "{v}");
    // Envenenada por un hechizo: la flecha no le agrega fuerza ni le pone tope.
    s.w.npcs[z[0]].contadores.veneno_de_flecha = false;
    s.w.npcs[z[0]].flags.envenenado = 1;
    golpe_a_los_zombies(&mut s, &d, &z[..1], ARCO, FLECHA_ENVENENANTE);
    assert_eq!(s.w.npcs[z[0]].flags.envenenado, 1);
    s.w.npcs[z[0]].stats.max_hp = 40_000;
    let v = saca(&mut s, z[0]);
    assert!((201..=205).contains(&v), "{v}");
}

#[test]
fn con_la_opcion_apagada_o_una_flecha_comun_no_pasa_nada() {
    for (compat, flecha) in [("flechas_con_efecto = false", FLECHA_INCENDIARIA), ("flechas_con_efecto = false", FLECHA_PARALIZANTE), ("", 480)] {
        let (mut s, d) = arquero(compat, flecha);
        s.w.users[d.b as usize].stats.min_hp = 500;
        for _ in 0..30 {
            flechazo(&mut s, &d);
            s.w.pasar_segundo();
        }
        let u = &s.w.users[d.b as usize];
        assert_eq!((u.stats.min_hp, u.flags.paralizado, u.flags.envenenado), (500, 0, 0), "{flecha}");
    }
}

#[test]
fn entre_dos_hechizos_de_area_hay_que_esperar() {
    const TORMENTA: i16 = 15;
    const CORRIENTE: i16 = 23;
    const APOCALIPSIS: i16 = 25;
    for (compat, espera) in [("", true), ("espera_hechizos_area = false", false)] {
        let mut s = Srv::nuevo(compat);
        let d = duelo(&mut s, class::MAGO, class::CLERIGO);
        let z = zombies(&mut s, &d);
        let (x, y) = (d.p.x + 1, d.p.y);
        let u = &mut s.w.users[d.a as usize];
        (u.cliente_nuevo, u.cliente_nuevo_version) = (true, ao_protocol::VERSION_CLIENTE_NUEVO);
        let vida = |s: &Srv| s.w.npcs[z[0]].stats.min_hp;
        d.lanzar(&mut s, TORMENTA, x, y);
        let v1 = vida(&s);
        assert!(v1 < 1_000_000);
        // `lanzar` adelanta 2 s: todavía faltan 3 para otro cualquiera de área, y no cobra maná.
        let m = d.lanzar(&mut s, CORRIENTE, x, y);
        assert_eq!(dice(&m, "Podés lanzar otro hechizo de área en 3 s."), espera, "{m:?}");
        assert_eq!(vida(&s) == v1, espera);
        let u = &s.w.users[d.a as usize].stats;
        assert_eq!(u.min_man == u.max_man, espera);
        // Uno que no es de área sale igual.
        let v2 = vida(&s);
        let m = d.lanzar(&mut s, APOCALIPSIS, x, y - 1);
        assert!(vida(&s) < v2, "{m:?}");
        // Y a los 6 s, el de área también.
        let v3 = vida(&s);
        d.lanzar(&mut s, CORRIENTE, x, y);
        assert!(vida(&s) < v3);
    }
}
