//! D-426 (`[compat] invisibilidad_arcana`): la invisibilidad arcana de los magos (hechizo 102,
//! pergamino 1614) se lanza sola, dura el doble y no se rompe al lanzar hechizos; la común
//! (hechizo 14) se puede tirar a otros y se rompe al lanzar o al atacar. Con la configuración
//! de producción (deploy/server.toml) y los datos como se despliegan (datos-editados/ encima de
//! Servidor/).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{class, obj_type, skill};
use ao_data::maps::WorldPos;
use ao_game::user::UserObj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

const ARCANA: i16 = 102;
const PERGAMINO_ARCANA: i16 = 1614;
const INVISIBILIDAD: i16 = 14;
const CURAR_GRAVES: i16 = 5;
/// "Hechizos de Mago" en NPCs.dat.
const NPC_HECHIZOS_MAGO: i32 = 47;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-invi-datos-{}", std::process::id()));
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
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    /// Configuración de producción con `compat` agregado a `[compat]`.
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-invi-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let prod = std::fs::read_to_string(raiz().join("server-rs/deploy/server.toml")).unwrap();
        let mut toml = format!("data_dir = {:?}\nsave_dir = {:?}\n", datos_combinados(), save);
        let mut seccion = String::new();
        for l in prod.lines() {
            let t = l.trim();
            if t.starts_with('[') {
                seccion = t.to_string();
            }
            if seccion.is_empty() || seccion == "[network]" || seccion == "[log]" {
                continue;
            }
            if t.starts_with("limite_conexiones_ip") {
                continue;
            }
            toml.push_str(l);
            toml.push('\n');
            if t == "[compat]" {
                toml.push_str("limite_conexiones_ip = false\n");
                toml.push_str(compat);
                toml.push('\n');
            }
        }
        toml.push_str("[network]\nbind = \"127.0.0.1\"\nport = 0\n");
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv { w, save }
    }

    /// Paquetes que recibió la conexión `conn`.
    fn drain(&mut self, conn: i32) -> Vec<ServerPacket> {
        let mut out = Vec::new();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        out.push(p);
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nuevo de clase `clase` y nivel 40 en la conexión `2 * k`, con maná de sobra.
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
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        while self.w.users[ui as usize].stats.elv < 40 {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.min_sta = u.stats.max_sta;
        u.stats.user_skills[(skill::MAGIA - 1) as usize] = 100;
        u.faccion.ciudadano = 1;
        u.faccion.republicano = 0;
        u.faccion.renegado = 0;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    /// Lugar libre del mapa 5 (fuera de las ciudades) cerca de `cerca`.
    fn libre(&self, cerca: (i16, i16), salvo: &[(i16, i16)]) -> WorldPos {
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if salvo.contains(&(x, y)) {
                    continue;
                }
                if self.w.legal_pos(5, x, y, false, true).unwrap_or(false) {
                    let d = (x - cerca.0).abs() + (y - cerca.1).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map: 5, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin lugar libre").1
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        self.w.take_outbox();
    }

    /// Mago y aliado (guerrero) juntos fuera de las ciudades.
    fn mago_y_aliado(&mut self) -> ((i32, i16), (i32, i16)) {
        let (cm, m) = self.pj(1, "Hechicero", class::MAGO);
        let (ca, a) = self.pj(2, "Aliado", class::GUERRERO);
        let pm = self.libre((50, 50), &[]);
        self.llevar(m, pm);
        let pa = self.libre((pm.x + 2, pm.y), &[(pm.x, pm.y)]);
        self.llevar(a, pa);
        ((cm, m), (ca, a))
    }

    /// Le enseña `hechizos` en los casilleros 1, 2...
    fn ensenar(&mut self, ui: i16, hechizos: &[i16]) {
        for (i, &h) in hechizos.iter().enumerate() {
            self.w.users[ui as usize].stats.user_hechizos[i] = h;
        }
    }

    /// Lanza el hechizo del casillero `slot` sobre el usuario `tu` (como el clic de magia).
    fn lanzar_a(&mut self, conn: i32, ui: i16, slot: i16, tu: i16) -> Vec<ServerPacket> {
        {
            let f = &mut self.w.users[ui as usize].flags;
            f.hechizo = slot;
            f.target_user = tu;
            f.target_npc = 0;
        }
        self.w.lanzar_hechizo(slot, ui).unwrap();
        self.drain(conn)
    }

    /// Pasos del timer de usuarios hasta que se le termina la invisibilidad.
    fn pasos_hasta_visible(&mut self, ui: i16) -> i32 {
        let mut n = 0;
        while self.w.users[ui as usize].flags.invisible == 1 {
            self.w.efecto_invisibilidad(ui);
            n += 1;
            assert!(n < 100_000, "la invisibilidad no se termina");
        }
        n
    }
}

fn invisible(s: &Srv, ui: i16) -> bool {
    s.w.users[ui as usize].flags.invisible == 1
}

fn pide_objetivo(v: &[ServerPacket]) -> bool {
    v.iter().any(|p| matches!(p, ServerPacket::WorkRequestTarget { .. }))
}

/// El mago elige la invisibilidad arcana y aprieta "Lanzar" (`CastSpell` + `Work` de magia, lo
/// que mandan el cliente nuevo y el viejo): queda invisible sin hacer clic en ningún objetivo y
/// el servidor no le pide objetivo (el cliente no queda esperando el clic).
#[test]
fn la_arcana_se_lanza_sola_sobre_uno_mismo() {
    let mut s = Srv::nuevo("");
    let ((cm, m), (_ca, a)) = s.mago_y_aliado();
    s.ensenar(m, &[CURAR_GRAVES, ARCANA]);
    // Aunque tenga a otro elegido como objetivo, va sobre él mismo.
    s.w.users[m as usize].flags.target_user = a;
    let man0 = s.w.users[m as usize].stats.min_man;
    s.enviar(cm, &ClientPacket::CastSpell { spell: 2 });
    let v = s.enviar(cm, &ClientPacket::Work { skill: skill::MAGIA });
    assert!(!pide_objetivo(&v), "la arcana no tiene que pedir objetivo: {v:?}");
    assert!(invisible(&s, m), "el mago no quedó invisible");
    assert!(s.w.users[m as usize].flags.invisible_arcana);
    assert!(!invisible(&s, a), "la arcana no se tira a otros");
    let sp = s.w.data.spells.get(ARCANA as i32).unwrap();
    assert_eq!(s.w.users[m as usize].stats.min_man, man0 - sp.mana_requerido);
    assert_eq!(s.w.users[m as usize].flags.hechizo, 0);
    // Un hechizo común sigue pidiendo objetivo.
    s.w.take_outbox();
    s.enviar(cm, &ClientPacket::CastSpell { spell: 1 });
    let v = s.enviar(cm, &ClientPacket::Work { skill: skill::MAGIA });
    assert!(pide_objetivo(&v), "Curar heridas graves tiene que pedir objetivo");
}

/// La arcana dura el doble que la común (`IntervaloInvisible × 2`).
#[test]
fn la_arcana_dura_el_doble_que_la_comun() {
    let mut s = Srv::nuevo("");
    let ((cm, m), _) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD, ARCANA]);
    s.lanzar_a(cm, m, 1, m);
    assert!(invisible(&s, m) && !s.w.users[m as usize].flags.invisible_arcana);
    let comun = s.pasos_hasta_visible(m);
    s.lanzar_a(cm, m, 2, m);
    assert!(invisible(&s, m) && s.w.users[m as usize].flags.invisible_arcana);
    let arcana = s.pasos_hasta_visible(m);
    let iv = s.w.data.server_ini.intervalos.intervalo_invisible as i32;
    assert_eq!(comun, iv + 1);
    assert_eq!(arcana, 2 * iv + 1);
    assert!(!s.w.users[m as usize].flags.invisible_arcana);
}

/// Con la arcana el mago lanza hechizos y sigue invisible; con la común vuelve a ser visible.
#[test]
fn lanzar_rompe_la_comun_y_no_la_arcana() {
    let mut s = Srv::nuevo("");
    let ((cm, m), (_ca, a)) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD, ARCANA, CURAR_GRAVES]);
    s.lanzar_a(cm, m, 2, m);
    assert!(s.w.users[m as usize].flags.invisible_arcana);
    let man0 = s.w.users[m as usize].stats.min_man;
    s.lanzar_a(cm, m, 3, a);
    assert!(s.w.users[m as usize].stats.min_man < man0, "no lanzó Curar heridas graves");
    assert!(invisible(&s, m), "la arcana se rompió al lanzar");

    // Se le termina y se pone la común: lanzar la rompe.
    s.pasos_hasta_visible(m);
    s.lanzar_a(cm, m, 1, m);
    assert!(invisible(&s, m) && !s.w.users[m as usize].flags.invisible_arcana);
    // Volver a tirarse invisibilidad no la rompe.
    s.lanzar_a(cm, m, 1, m);
    assert!(invisible(&s, m));
    let v = s.lanzar_a(cm, m, 3, a);
    assert!(!invisible(&s, m), "la común no se rompió al lanzar");
    let ci = s.w.users[m as usize].ch.char_index;
    assert!(v.iter().any(|p| matches!(
        p,
        ServerPacket::SetInvisible { char_index, invisible: false } if *char_index == ci
    )));
}

/// Sin la opción, como el VB6: lanzar no rompe la invisibilidad común.
#[test]
fn sin_la_opcion_lanzar_no_rompe_la_comun() {
    let mut s = Srv::nuevo("invisibilidad_arcana = false");
    assert!(!s.w.opts.invisibilidad_arcana);
    let ((cm, m), (_ca, a)) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD, CURAR_GRAVES, ARCANA]);
    s.lanzar_a(cm, m, 1, m);
    let man0 = s.w.users[m as usize].stats.min_man;
    s.lanzar_a(cm, m, 2, a);
    assert!(s.w.users[m as usize].stats.min_man < man0);
    assert!(invisible(&s, m), "sin la opción lanzar no rompe la invisibilidad");
    // Y la arcana no es automática: pide objetivo como cualquier hechizo.
    s.enviar(cm, &ClientPacket::CastSpell { spell: 3 });
    let v = s.enviar(cm, &ClientPacket::Work { skill: skill::MAGIA });
    assert!(pide_objetivo(&v));
}

/// La invisibilidad común se le sigue pudiendo tirar a otro jugador.
#[test]
fn la_comun_se_puede_tirar_a_otro() {
    let mut s = Srv::nuevo("");
    let ((cm, m), (_ca, a)) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD]);
    let v = s.lanzar_a(cm, m, 1, a);
    assert!(invisible(&s, a), "el aliado no quedó invisible: {v:?}");
    assert!(!s.w.users[a as usize].flags.invisible_arcana);
    assert!(!invisible(&s, m));
}

/// Golpear rompe la invisibilidad (también la arcana).
#[test]
fn golpear_rompe_la_invisibilidad() {
    let mut s = Srv::nuevo("");
    let ((cm, m), _) = s.mago_y_aliado();
    s.ensenar(m, &[ARCANA]);
    s.lanzar_a(cm, m, 1, m);
    assert!(invisible(&s, m));
    let p = s.w.users[m as usize].pos;
    let q = s.libre((p.x, p.y + 1), &[(p.x, p.y)]);
    let ni = s.w.spawn_npc(502, q, false, false).unwrap();
    s.w.usuario_ataca_npc(m, ni).unwrap();
    assert!(!invisible(&s, m), "golpear no rompió la invisibilidad");
}

/// El pergamino 1614 enseña la arcana, sólo lo aprende el mago y lo vende "Hechizos de Mago".
#[test]
fn el_pergamino_es_solo_de_magos_y_se_vende() {
    let mut s = Srv::nuevo("");
    let o = s.w.obj(PERGAMINO_ARCANA).unwrap().clone();
    assert_eq!(o.obj_type, obj_type::OT_PERGAMINOS);
    assert_eq!(o.hechizo_index, ARCANA);
    let sp = s.w.data.spells.get(ARCANA as i32).unwrap().clone();
    assert_eq!((sp.invisibilidad, sp.invisibilidad_arcana, sp.auto_lanzar), (1, 1, 1));
    let comun = s.w.data.spells.get(INVISIBILIDAD as i32).unwrap().clone();
    assert_eq!((comun.invisibilidad_arcana, comun.auto_lanzar), (0, 0));
    assert!(sp.min_skill > comun.min_skill && sp.mana_requerido > comun.mana_requerido);
    // Todas las clases prohibidas menos el mago, con las dos formas de leerlas.
    for c in 1..=ao_data::consts::NUMCLASES {
        let prohibida = c != class::MAGO;
        assert_eq!(o.clase_prohibida_v09.contains(&c), prohibida, "clase {c} (V0.9)");
        assert_eq!(o.clase_prohibida.contains(&c), prohibida, "clase {c} (VB6)");
    }
    // Lo vende el NPC de Hechizos de Mago, y ese NPC está en algún mapa.
    let ini = s.w.data.npcs_dat.as_ref().unwrap();
    let sec = format!("NPC{NPC_HECHIZOS_MAGO}");
    assert_eq!(ini.get_value(&sec, "Name"), "Magia Mago"); // D-539
    let n: usize = ini.get_value(&sec, "NROITEMS").trim().parse().unwrap();
    assert!(n <= ao_data::consts::MAX_INVENTORY_SLOTS as usize);
    let vende = (1..=n).any(|i| {
        ini.get_value(&sec, &format!("Obj{i}")).split('-').next().unwrap().trim()
            == PERGAMINO_ARCANA.to_string()
    });
    assert!(vende, "Hechizos de Mago no vende el pergamino {PERGAMINO_ARCANA}");
    let en_mapa = (1..=s.w.last_npc)
        .any(|i| s.w.npcs[i as usize].numero == NPC_HECHIZOS_MAGO as i16 && s.w.npcs[i as usize].pos.map > 0);
    assert!(en_mapa, "ningún NPC Hechizos de Mago en los mapas");

    // Usarlo: el clérigo (con maná) no lo aprende; el mago sí.
    let (_cm, m) = s.pj(1, "Hechicero", class::MAGO);
    let (_cc, c) = s.pj(2, "Sacerdote", class::CLERIGO);
    for ui in [m, c] {
        let u = &mut s.w.users[ui as usize];
        u.invent.object[0] = UserObj { obj_index: PERGAMINO_ARCANA, amount: 1, equipped: 0, prob_tirar: 0 };
        u.invent.nro_items += 1;
        u.flags.hambre = 0;
        u.flags.sed = 0;
        s.w.use_inv_item(ui, 1).unwrap();
    }
    s.w.take_outbox();
    let sabe = |s: &Srv, ui: i16| s.w.users[ui as usize].stats.user_hechizos.contains(&ARCANA);
    assert!(sabe(&s, m), "el mago no aprendió la invisibilidad arcana");
    assert!(!sabe(&s, c), "el clérigo aprendió la invisibilidad arcana");
}

// ------------------------------------------------------------------ Anillo de Invisibilidad (D-509)

const ANILLO: i16 = 1997;

fn poner_anillo(s: &mut Srv, ui: i16) {
    let u = &mut s.w.users[ui as usize];
    u.stats.elv = 50;
    u.invent.object[0] = UserObj { obj_index: ANILLO, amount: 1, equipped: 0, prob_tirar: 0 };
    s.w.equipar_inv_item(ui, 1);
    assert_eq!(s.w.users[ui as usize].invent.anillo_eqp_obj_index, ANILLO);
}

fn pasar(s: &mut Srv, ui: i16, pasos: i32) {
    for _ in 0..pasos {
        s.w.efecto_invisibilidad(ui);
    }
}

/// Con el anillo puesto la invisibilidad (común o de poción) no se termina por tiempo; al
/// quitárselo pasado el tiempo normal se vuelve a ser visible enseguida.
#[test]
fn el_anillo_sostiene_la_invisibilidad() {
    let mut s = Srv::nuevo("");
    let ((cm, m), _) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD]);
    poner_anillo(&mut s, m);
    assert!(!invisible(&s, m), "el anillo solo no hace invisible");
    s.lanzar_a(cm, m, 1, m);
    let iv = s.w.data.server_ini.intervalos.intervalo_invisible as i32;
    pasar(&mut s, m, 20 * iv);
    assert!(invisible(&s, m), "se terminó con el anillo puesto");
    s.w.desequipar(m, 1).unwrap();
    pasar(&mut s, m, 1);
    assert!(!invisible(&s, m), "sin el anillo y pasado el tiempo tiene que verse");

    // Ponérselo y sacárselo dentro del tiempo normal no cambia lo que dura.
    s.lanzar_a(cm, m, 1, m);
    pasar(&mut s, m, iv / 2);
    s.w.equipar_inv_item(m, 1);
    s.w.desequipar(m, 1).unwrap();
    assert_eq!(s.pasos_hasta_visible(m), iv - iv / 2 + 1);
}

/// La arcana deja lanzar durante su tiempo; cuando ya la sostiene sólo el anillo, lanzar la rompe.
#[test]
fn el_anillo_no_deja_lanzar_invisible_para_siempre() {
    let mut s = Srv::nuevo("");
    let ((cm, m), (_ca, a)) = s.mago_y_aliado();
    s.ensenar(m, &[ARCANA, CURAR_GRAVES, INVISIBILIDAD]);
    poner_anillo(&mut s, m);
    s.lanzar_a(cm, m, 1, m);
    s.lanzar_a(cm, m, 2, a);
    assert!(invisible(&s, m), "dentro del tiempo de la arcana se puede lanzar");
    let iv = s.w.data.server_ini.intervalos.intervalo_invisible as i32;
    pasar(&mut s, m, 3 * iv);
    assert!(invisible(&s, m) && s.w.invisibilidad_sostenida(m));
    s.lanzar_a(cm, m, 2, a);
    assert!(!invisible(&s, m), "sostenida por el anillo, lanzar la tiene que romper");
    // La común se rompe al lanzar aunque no haya pasado el tiempo.
    s.lanzar_a(cm, m, 3, m);
    s.lanzar_a(cm, m, 2, a);
    assert!(!invisible(&s, m));
}

/// Golpear y trabajar la rompen. Sin el anillo, trabajar no la rompe (como siempre).
#[test]
fn con_el_anillo_golpear_y_trabajar_la_rompen() {
    let mut s = Srv::nuevo("");
    let ((cm, m), _) = s.mago_y_aliado();
    s.ensenar(m, &[INVISIBILIDAD]);
    s.lanzar_a(cm, m, 1, m);
    s.w.do_talar(m);
    assert!(invisible(&s, m), "sin el anillo trabajar no la rompe");
    s.pasos_hasta_visible(m);
    poner_anillo(&mut s, m);
    type Trabajo = fn(&mut World, i16);
    let trabajos: [(&str, Trabajo); 5] = [
        ("talar", |w, u| w.do_talar(u)),
        ("pescar", |w, u| w.do_pescar(u)),
        ("pescar con red", |w, u| w.do_pescar_red(u)),
        ("minar", |w, u| w.do_mineria(u)),
        ("juntar hierbas", |w, u| w.do_botanica(u).unwrap()),
    ];
    for (nombre, f) in trabajos {
        s.lanzar_a(cm, m, 1, m);
        assert!(invisible(&s, m));
        f(&mut s.w, m);
        assert!(!invisible(&s, m), "{nombre} no la rompió");
    }
    s.lanzar_a(cm, m, 1, m);
    let p = s.w.users[m as usize].pos;
    let q = s.libre((p.x, p.y + 1), &[(p.x, p.y)]);
    let ni = s.w.spawn_npc(502, q, false, false).unwrap();
    s.w.usuario_ataca_npc(m, ni).unwrap();
    assert!(!invisible(&s, m), "golpear no la rompió");
}
