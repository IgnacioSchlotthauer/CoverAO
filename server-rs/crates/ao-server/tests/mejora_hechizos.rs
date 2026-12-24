//! D-432 (PLAN-PROGRESION-LENTA) y D-446 (P-70): los escalones de caza (`Reemplaza=` en
//! Hechizos.dat). Un pergamino que se gasta siempre deja su hechizo en el libro y no borra
//! ningún otro (antes el escalón nuevo pisaba al viejo y borraba el resto de la cadena: el dueño
//! compraba hechizos, los usaba y no le aparecían). Un escalón más viejo que uno que ya se sabe
//! no se aprende y el pergamino no se gasta; con los 35 lugares llenos el escalón nuevo ocupa el
//! lugar de uno viejo de su escalera. Con la configuración de producción y los datos como se
//! despliegan (datos-editados/ encima de Servidor/).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{class, obj_type, skill};
use ao_game::user::UserObj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

const DARDO_DE_ESCARCHA: i16 = 103;
const ESFERA_DE_RELAMPAGOS: i16 = 104;
const RAFAGA_IGNEA: i16 = 94;
const COMETA_DE_HIELO: i16 = 106;
const HAZ_ARCANO: i16 = 107;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-mejora-datos-{}", std::process::id()));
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
        let save = std::env::temp_dir().join(format!("coverao-mejora-{}-{n}", std::process::id()));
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

    /// El pergamino que enseña `h`.
    fn pergamino(&self, h: i16) -> i16 {
        (1..=self.w.data.objs.objs.len() as i16)
            .find(|&i| self.w.obj(i).map(|o| o.obj_type == obj_type::OT_PERGAMINOS && o.hechizo_index == h).unwrap_or(false))
            .unwrap_or_else(|| panic!("sin pergamino para el hechizo {h}"))
    }

    /// Pone el pergamino de `h` en el casillero 1 y lo usa; devuelve si el pergamino se gastó.
    fn aprender(&mut self, ui: i16, h: i16) -> bool {
        let p = self.pergamino(h);
        let u = &mut self.w.users[ui as usize];
        if u.invent.object[0].obj_index == 0 {
            u.invent.nro_items += 1;
        }
        u.invent.object[0] = UserObj { obj_index: p, amount: 1, equipped: 0, prob_tirar: 0 };
        u.flags.hambre = 0;
        u.flags.sed = 0;
        // Como si hubiera pasado el intervalo de uso desde el pergamino anterior.
        let t = self.w.tactual();
        self.w.users[ui as usize].counters.timer_usar = t.wrapping_sub(1_000_000);
        self.w.use_inv_item(ui, 1).unwrap();
        self.w.take_outbox();
        self.w.users[ui as usize].invent.object[0].obj_index == 0
    }

    fn lugar(&self, ui: i16, h: i16) -> Option<usize> {
        self.w.users[ui as usize].stats.user_hechizos.iter().position(|&x| x == h)
    }

    fn sabidos(&self, ui: i16) -> usize {
        self.w.users[ui as usize].stats.user_hechizos.iter().filter(|&&x| x > 0).count()
    }
}

#[test]
fn reemplaza_se_lee_de_hechizos_dat() {
    let s = Srv::nuevo("");
    let r = |h: i16| s.w.data.spells.get(h as i32).unwrap().reemplaza.clone();
    assert_eq!(r(ESFERA_DE_RELAMPAGOS), vec![DARDO_DE_ESCARCHA]);
    assert!(r(RAFAGA_IGNEA).contains(&105), "{:?}", r(RAFAGA_IGNEA));
    assert_eq!(r(COMETA_DE_HIELO), vec![RAFAGA_IGNEA]);
    assert!(r(DARDO_DE_ESCARCHA).is_empty());
    // Toda la cadena del mago: el de nivel 38 reemplaza (indirectamente) al de 16.
    let cadena = s.w.reemplazados_por(HAZ_ARCANO);
    for h in [COMETA_DE_HIELO, RAFAGA_IGNEA, 105, ESFERA_DE_RELAMPAGOS, DARDO_DE_ESCARCHA] {
        assert!(cadena.contains(&h), "{h} no está en {cadena:?}");
    }
    assert!(!cadena.contains(&HAZ_ARCANO));
}

/// D-446: cada escalón aprendido queda en el libro (en el primer lugar libre) y no borra al
/// anterior; un escalón más viejo que uno que se sabe no se aprende ni gasta el pergamino.
#[test]
fn subir_de_escalon_no_borra_el_anterior() {
    let mut s = Srv::nuevo("");
    let (_c, m) = s.pj(1, "Escarcha", class::MAGO);
    s.w.users[m as usize].stats.user_skills[(skill::MAGIA - 1) as usize] = 100;
    let antes = s.sabidos(m);
    assert!(s.aprender(m, DARDO_DE_ESCARCHA), "no aprendió el Dardo de escarcha");
    let j = s.lugar(m, DARDO_DE_ESCARCHA).expect("no sabe el Dardo de escarcha");
    assert_eq!(s.sabidos(m), antes + 1);

    // El de nivel 24 va a otro lugar; el de 16 sigue.
    assert!(s.aprender(m, ESFERA_DE_RELAMPAGOS));
    assert!(s.lugar(m, ESFERA_DE_RELAMPAGOS).is_some_and(|k| k != j));
    assert_eq!(s.lugar(m, DARDO_DE_ESCARCHA), Some(j));
    assert_eq!(s.sabidos(m), antes + 2);

    // Ráfaga ígnea y el de 38 también se suman.
    assert!(s.aprender(m, RAFAGA_IGNEA));
    assert!(s.aprender(m, HAZ_ARCANO));
    for h in [DARDO_DE_ESCARCHA, ESFERA_DE_RELAMPAGOS, RAFAGA_IGNEA, HAZ_ARCANO] {
        assert!(s.lugar(m, h).is_some(), "se borró el hechizo {h}");
    }
    assert_eq!(s.sabidos(m), antes + 4);

    // El de 34 es más viejo que el de 38: no se aprende y el pergamino no se gasta.
    assert!(!s.aprender(m, COMETA_DE_HIELO), "gastó el pergamino de un escalón más viejo");
    assert_eq!(s.lugar(m, COMETA_DE_HIELO), None);
    assert_eq!(s.sabidos(m), antes + 4);
}

/// D-446: con los 35 lugares llenos, el escalón nuevo ocupa el lugar del primer escalón viejo
/// de su escalera (sólo ése); sin ninguno, no hay espacio y el pergamino no se gasta.
#[test]
fn con_el_libro_lleno_el_escalon_nuevo_ocupa_el_lugar_de_uno_viejo() {
    let mut s = Srv::nuevo("");
    let (_c, m) = s.pj(1, "Arcano", class::MAGO);
    // Libro lleno con hechizos fuera de las escaleras (1..=35 salvo los de la escalera).
    let relleno: Vec<i16> = (1..=60).filter(|h| ![RAFAGA_IGNEA, 92, 93].contains(h)).take(35).collect();
    s.w.users[m as usize].stats.user_hechizos.copy_from_slice(&relleno);
    s.w.users[m as usize].stats.user_hechizos[10] = DARDO_DE_ESCARCHA;
    s.w.users[m as usize].stats.user_hechizos[20] = RAFAGA_IGNEA;
    assert_eq!(s.sabidos(m), 35);
    assert!(s.aprender(m, COMETA_DE_HIELO));
    // El primero de la cadena que aparece en el libro es el Dardo (lugar 11); Ráfaga queda.
    assert_eq!(s.lugar(m, COMETA_DE_HIELO), Some(10));
    assert_eq!(s.lugar(m, RAFAGA_IGNEA), Some(20));
    assert_eq!(s.lugar(m, DARDO_DE_ESCARCHA), None);
    assert_eq!(s.sabidos(m), 35);
    // Un hechizo sin escalera con el libro lleno: no hay espacio, el pergamino queda.
    assert!(!s.aprender(m, 93), "gastó el pergamino sin lugar en el libro");
    assert_eq!(s.lugar(m, 93), None);
}

/// D-460: olvidar un hechizo hace lugar en el libro; hay que decir el lugar y el hechizo que está
/// ahí, y no se puede con los que ningún pergamino enseña.
#[test]
fn olvidar_un_hechizo_hace_lugar() {
    let mut s = Srv::nuevo("");
    let (_c, m) = s.pj(1, "Olvidadizo", class::MAGO);
    let relleno: Vec<i16> = (1..=60).filter(|h| ![RAFAGA_IGNEA, 92, 93].contains(h)).take(35).collect();
    s.w.users[m as usize].stats.user_hechizos.copy_from_slice(&relleno);
    s.w.users[m as usize].stats.user_hechizos[4] = RAFAGA_IGNEA;
    assert!(!s.aprender(m, 93));
    // Lugar equivocado, vacío o fuera del libro: no saca nada.
    for mal in ["", "x", "0 1", "36 1", "-3 1", "5 93", "99999999 3"] {
        s.w.handle_comando_extra(m, &format!("OLVIDARHECHIZO {mal}")).unwrap();
        assert_eq!(s.sabidos(m), 35, "{mal}");
    }
    s.w.handle_comando_extra(m, &format!("OLVIDARHECHIZO 5 {RAFAGA_IGNEA}")).unwrap();
    assert_eq!((s.sabidos(m), s.lugar(m, RAFAGA_IGNEA)), (34, None));
    // El nuevo ocupa el hueco.
    assert!(s.aprender(m, 93));
    assert_eq!(s.lugar(m, 93), Some(4));
    // "Llamado al familiar" (59) no lo enseña ningún pergamino: se queda.
    let familiar = ao_game::familiares::HECHIZO_FAMILIAR;
    s.w.users[m as usize].stats.user_hechizos[4] = familiar;
    s.w.handle_comando_extra(m, &format!("OLVIDARHECHIZO 5 {familiar}")).unwrap();
    assert_eq!(s.lugar(m, familiar), Some(4));
}

/// Los hechizos sin `Reemplaza` se aprenden como siempre (en el primer lugar libre).
#[test]
fn sin_reemplaza_se_aprende_como_siempre() {
    let mut s = Srv::nuevo("");
    let (_c, m) = s.pj(1, "Comun", class::MAGO);
    let antes = s.sabidos(m);
    assert!(s.aprender(m, 93), "no aprendió Descarga eléctrica");
    assert_eq!(s.sabidos(m), antes + 1);
    assert!(!s.aprender(m, 93), "aprendió dos veces Descarga eléctrica");
}
