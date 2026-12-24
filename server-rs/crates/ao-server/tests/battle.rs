//! Modo Battlemap (D-482 en adelante) con la configuración que se instala en el VPS
//! (`deploy/battle.toml`) y los datos como se despliegan (datos-editados/ encima de Servidor/).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::{class, race, skill};
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-battle-datos-{}", std::process::id()));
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
                let ya = std::fs::read_dir(dst)
                    .unwrap()
                    .filter_map(|x| x.ok())
                    .find(|x| x.file_name().to_string_lossy().eq_ignore_ascii_case(&n))
                    .map(|x| x.path());
                if p.is_dir() {
                    enlazar(&p, &ya.unwrap_or_else(|| dst.join(&nombre)), reemplazar);
                } else {
                    if let Some(x) = ya {
                        std::fs::remove_file(x).unwrap();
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

fn carpeta(que: &str) -> PathBuf {
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let d = std::env::temp_dir().join(format!("coverao-battle-{que}-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// Un `.toml` de deploy/ con los datos, el guardado y la red de la prueba.
fn config(archivo: &str, save: &Path, cambios: &[(&str, &str)]) -> Config {
    let prod = std::fs::read_to_string(raiz().join("server-rs/deploy").join(archivo)).unwrap();
    let mut toml = format!("data_dir = {:?}\nsave_dir = {save:?}\n", datos_combinados());
    let mut seccion = String::new();
    for l in prod.lines() {
        let t = l.trim();
        if t.starts_with('[') {
            seccion = t.to_string();
        }
        if ["", "[network]", "[log]"].contains(&seccion.as_str()) {
            continue;
        }
        let clave = t.split('=').next().unwrap_or("").trim();
        match cambios.iter().find(|c| c.0 == clave) {
            Some((k, v)) => toml.push_str(&format!("{k} = {v}\n")),
            None => toml.push_str(&format!("{l}\n")),
        }
    }
    toml.push_str("\n[network]\nbind = \"127.0.0.1\"\nport = 0\n");
    Config::from_toml(&toml).unwrap_or_else(|e| panic!("{archivo}: {e}"))
}

struct Srv {
    w: World,
    /// Guardado del battle.
    save: PathBuf,
    /// Guardado del mundo (cuentas y personajes de mentira).
    mundo: PathBuf,
    /// Milisegundos del reloj del juego.
    ms: Arc<AtomicU32>,
    cerradas: Vec<i32>,
    conn: i32,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
        let _ = std::fs::remove_dir_all(&self.mundo);
    }
}

impl Srv {
    fn nuevo() -> Srv {
        Self::con(&[])
    }

    fn con(cambios: &[(&str, &str)]) -> Srv {
        let (save, mundo) = (carpeta("save"), carpeta("mundo"));
        for d in ["Charfile", "Cuentas"] {
            std::fs::create_dir_all(mundo.join(d)).unwrap();
        }
        let m = format!("{mundo:?}");
        let mut c = vec![("mundo", m.as_str()), ("limite_conexiones_ip", "false")];
        c.extend_from_slice(cambios);
        let mut w = ao_server::build_world(&config("battle.toml", &save, &c)).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        let ms = Arc::new(AtomicU32::new(1_000_000));
        let t = ms.clone();
        w.ticks = Box::new(move || t.load(Ordering::SeqCst));
        Srv { w, save, mundo, ms, cerradas: Vec::new(), conn: 0 }
    }

    /// Una cuenta del mundo, como la crea el mundo.
    fn cuenta(&self, nombre: &str, clave: &str) {
        let p = ao_data::paths::DataPaths::new(&self.mundo, &self.mundo);
        assert!(ao_data::accounts::create_account(&p, nombre, clave, "a@example.com", "r", 1).unwrap());
    }

    /// Un personaje del mundo en una cuenta que ya existe.
    fn pj_del_mundo(&self, nombre: &str, cuenta: &str) {
        let p = ao_data::paths::DataPaths::new(&self.mundo, &self.mundo);
        std::fs::write(p.charfile(nombre), "[INIT]\r\nGenero=1\r\n").unwrap();
        ao_data::accounts::add_user_in_account(&p, nombre, &cuenta.to_uppercase()).unwrap();
    }

    /// Conexión nueva desde `ip`, sin saludar.
    fn conectar(&mut self, ip: &str) -> i32 {
        self.conn += 1;
        self.w.accept(self.conn, ip);
        self.leer(self.conn);
        self.conn
    }

    /// Conexión nueva de un cliente nuevo al día.
    fn cliente(&mut self, ip: &str) -> i32 {
        let c = self.conectar(ip);
        self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        c
    }

    /// Lo que recibió la conexión `conn` desde la última lectura (lo de las otras se pierde).
    fn leer(&mut self, conn: i32) -> Leido {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        let mut l = Leido::default();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut b = &b[..];
                    while !b.is_empty() {
                        match ao_protocol::decode_server(b) {
                            DecodedServer::Packet(p, n) => {
                                l.p.push(p);
                                b = &b[n..];
                            }
                            DecodedServer::Extra(p, n) => {
                                l.extra.push(p);
                                b = &b[n..];
                            }
                            otro => panic!("{otro:?}"),
                        }
                    }
                }
                NetCmd::Close(k) => {
                    self.cerradas.push(k);
                    self.w.closed(k);
                }
                _ => {}
            }
        }
        l
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Leido {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.leer(conn)
    }

    fn comando(&mut self, conn: i32, texto: &str) -> Leido {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        PaqueteExtraCliente::Comando { texto: texto.into() }.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.leer(conn)
    }

    fn entrar_cuenta(&mut self, conn: i32, cuenta: &str, clave: &str) -> Leido {
        self.enviar(conn, &ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: clave.into() })
    }

    fn crear(&mut self, conn: i32, nombre: &str, cuenta: &str, clase: u8, raza: u8, genero: u8) -> Leido {
        self.enviar(
            conn,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta.into(),
                race: raza,
                gender: genero,
                class: clase,
                skills: [0; 27],
                homeland: 1,
                // Lo que mande el cliente no cuenta: los atributos son fijos.
                fuerza: 6,
                agilidad: 6,
                carisma: 6,
                constitucion: 6,
                inteligencia: 6,
                cabeza: 1,
            },
        )
    }

    /// Pasan `n` segundos de juego.
    fn segundos(&mut self, n: u32) {
        for _ in 0..n {
            self.ms.fetch_add(1000, Ordering::SeqCst);
            self.w.pasar_segundo();
        }
    }

    /// Corta la conexión y espera a que el personaje se guarde y salga.
    fn salir(&mut self, conn: i32) {
        let ui = self.ui(conn);
        self.w.closed(conn);
        for _ in 0..30 {
            if !self.w.users[ui as usize].flags.user_logged {
                break;
            }
            self.segundos(1);
        }
        assert!(!self.w.users[ui as usize].flags.user_logged);
        self.leer(conn);
    }

    fn ui(&self, conn: i32) -> i16 {
        self.w.sock_slots[&conn]
    }

    /// Cuenta nueva del mundo y su personaje de batalla humano, adentro: `(conexión, UserIndex)`.
    fn pj(&mut self, nombre: &str, clase: u8) -> (i32, i16) {
        let cuenta = format!("cta{nombre}");
        self.cuenta(&cuenta, "clave");
        let c = self.cliente(&format!("10.0.0.{}", self.conn + 1));
        self.entrar_cuenta(c, &cuenta, "clave");
        let l = self.crear(c, nombre, &cuenta, clase, race::HUMANO, 1);
        assert!(l.p.contains(&ServerPacket::Logged), "{nombre} no entró: {l:?}");
        (c, self.ui(c))
    }
}

#[derive(Debug, Default)]
struct Leido {
    p: Vec<ServerPacket>,
    extra: Vec<PaqueteExtra>,
}

impl Leido {
    /// Consola, carteles y errores.
    fn textos(&self) -> Vec<&str> {
        self.p
            .iter()
            .filter_map(|p| match p {
                ServerPacket::ConsoleMsg { chat, .. } => Some(chat.as_str()),
                ServerPacket::ErrorMsg { message } => Some(message.as_str()),
                _ => None,
            })
            .collect()
    }
    fn dice(&self, t: &str) -> bool {
        self.textos().iter().any(|x| x.contains(t))
    }
    fn personajes(&self) -> Vec<&str> {
        self.p
            .iter()
            .filter_map(|p| match p {
                ServerPacket::AddPJ { name_user, .. } => Some(name_user.as_str()),
                _ => None,
            })
            .collect()
    }
}

// ------------------------------------------------------------------ 1.1 segundo proceso

/// El battle arranca con `deploy/battle.toml`: la base con sus NPCs, los dos mapas sin salidas,
/// ninguna criatura en todo el mundo y su carpeta vacía (no copia personajes de los datos).
#[test]
fn arranca_como_segundo_proceso() {
    let s = Srv::nuevo();
    let b = s.w.battle.as_ref().expect("battle prendido");
    let d = b.datos.clone();
    assert_eq!((d.base_mapa, d.coliseo_mapa), (851, 118));
    let vivos: Vec<_> = s.w.npcs.iter().filter(|n| n.flags.npc_active).collect();
    assert_eq!(vivos.len(), d.base_npcs.len(), "sólo los NPCs de la base");
    for (num, x, y) in &d.base_npcs {
        let i = s.w.tile(d.base_mapa, *x, *y).unwrap().npc_index;
        assert!(i > 0, "falta el NPC {num} en {x}-{y}");
        assert_eq!(s.w.npcs[i as usize].numero, *num);
    }
    for m in [d.base_mapa, d.coliseo_mapa] {
        for y in 1..=100 {
            for x in 1..=100 {
                assert_eq!(s.w.tile(m, x, y).unwrap().tile_exit.map, 0, "salida en {m} {x}-{y}");
            }
        }
    }
    assert!(!s.w.map_info(d.base_mapa).unwrap().pk);
    assert!(s.w.map_info(d.coliseo_mapa).unwrap().pk);
    // Se puede estar parado en todos los puntos de aparición, y no quedan encerrados.
    for (x, y) in d.puntos.iter().chain([&(d.base_x, d.base_y)]) {
        let m = if (*x, *y) == (d.base_x, d.base_y) { d.base_mapa } else { d.coliseo_mapa };
        assert!(s.w.legal_pos(m, *x, *y, false, true).unwrap(), "{m} {x}-{y}");
    }
    for c in ["Charfile", "Cuentas"] {
        assert_eq!(std::fs::read_dir(s.save.join(c)).unwrap().count(), 0, "{c} arranca vacía");
    }
}

/// El mundo con su configuración de siempre no sabe nada del battle.
#[test]
fn el_mundo_no_cambia() {
    let save = carpeta("save-mundo");
    let cfg = config("server.toml", &save, &[]);
    assert!(!cfg.battle.activo);
    assert_eq!(cfg.compat.nombres_battle, None);
    let w = ao_server::build_world(&cfg).unwrap();
    assert!(w.battle.is_none() && !w.en_battle());
    // Los NPCs del battle no existen en el mundo.
    let npcs = w.data.npcs_dat.as_ref().unwrap();
    for n in 9001..=9008 {
        let nombre = npcs.get_value(&format!("NPC{n}"), "Name");
        assert!(["", "0"].contains(&nombre.as_str()), "NPC{n}: {nombre}");
    }
    assert_ne!(w.map_info(118).unwrap().name, "Coliseo");
    let _ = std::fs::remove_dir_all(&save);
}

/// `battle.toml` es `server.toml` con lo del mundo apagado: si alguien agrega una opción de
/// combate al mundo y no al battle, este test avisa.
#[test]
fn battle_toml_igual_que_el_mundo() {
    let (a, b) = (carpeta("a"), carpeta("b"));
    let mundo = ao_server::build_world(&config("server.toml", &a, &[])).unwrap();
    let mut esperado = mundo.opts.clone();
    ao_game::battle::apagar_opciones(&mut esperado);
    let m = carpeta("m");
    let battle = ao_server::build_world(&config("battle.toml", &b, &[("mundo", &format!("{m:?}"))])).unwrap();
    let texto = |o: &ao_game::GameOptions| {
        format!("{o:#?}").lines().map(|l| l.trim().to_string()).collect::<Vec<_>>()
    };
    for (e, d) in texto(&esperado).iter().zip(texto(&battle.opts)) {
        // Salas de duelo e intervalo de torneos: sin efecto con duelos y torneos apagados.
        if ["mapa_duelo", "mapa_death", "torneo_cada_minutos"].iter().any(|k| e.starts_with(k)) {
            continue;
        }
        assert_eq!(*e, d, "battle.toml quedó distinto de server.toml");
    }
    for d in [a, b, m] {
        let _ = std::fs::remove_dir_all(d);
    }
}

/// Configuraciones peligrosas: no arranca.
#[test]
fn exige_carpeta_propia() {
    let save = carpeta("propia");
    let igual = format!("{save:?}");
    let e = ao_server::build_world(&config("battle.toml", &save, &[("mundo", &igual)])).err().unwrap();
    assert!(e.to_string().contains("carpeta propia"), "{e}");
    let e = ao_server::build_world(&config("battle.toml", &save, &[("mundo", "\"/no/existe\"")])).err().unwrap();
    assert!(e.to_string().contains("no existe"), "{e}");
    let _ = std::fs::remove_dir_all(&save);
}

// ------------------------------------------------------------------ 1.2 entrada

/// Con la cuenta y la contraseña del mundo se ve el panel del battle, vacío; al servidor del
/// mundo no se le escribe nada.
#[test]
fn se_entra_con_la_cuenta_del_mundo() {
    let mut s = Srv::nuevo();
    s.cuenta("ana", "Clave1");
    s.pj_del_mundo("Anita", "ana");
    let cnt = s.mundo.join("Cuentas/ANA.cnt");
    let antes = std::fs::read(&cnt).unwrap();

    let c = s.cliente("10.0.0.1");
    // El aviso de que es el battle llega con el saludo, antes de la cuenta.
    assert_eq!(s.leer(c).extra, vec![PaqueteExtra::ModoBattle]);
    let l = s.entrar_cuenta(c, "ana", "Clave1");
    assert!(l.p.contains(&ServerPacket::ShowAccount), "{l:?}");
    assert_eq!(l.personajes(), Vec::<&str>::new(), "los del mundo no se ven");

    let l = s.crear(c, "Anita", "ana", class::MAGO, race::ELFO, 2);
    assert!(l.p.contains(&ServerPacket::Logged), "con el nombre de su personaje del mundo: {l:?}");
    s.salir(c);
    let c = s.cliente("10.0.0.1");
    let l = s.entrar_cuenta(c, "ANA", "Clave1");
    assert_eq!(l.personajes(), vec!["Anita"]);
    assert_eq!(std::fs::read(&cnt).unwrap(), antes, "la cuenta del mundo no se toca");
    // La lista propia no guarda la contraseña.
    let propia = std::fs::read_to_string(s.save.join("Cuentas/ANA.cnt")).unwrap();
    assert!(!propia.contains("Clave1"));

    // Contraseña mala, cuenta que no existe y nombres raros.
    for (cuenta, clave, dice) in [
        ("ana", "clave1", "Contraseña incorrecta."),
        ("ana", "", "Contraseña incorrecta."),
        ("ana", ao_data::accounts::MASTER_PASSWORD, "Contraseña incorrecta."),
        ("nadie", "x", "La cuenta no existe."),
        ("../Cuentas/ANA", "Clave1", "La cuenta no existe."),
        ("", "", "La cuenta no existe."),
    ] {
        let c = s.cliente("10.0.0.2");
        let l = s.entrar_cuenta(c, cuenta, clave);
        assert!(l.dice(dice) && !l.p.contains(&ServerPacket::ShowAccount), "{cuenta}: {l:?}");
        assert!(s.cerradas.contains(&c), "{cuenta}");
    }
}

/// El `.exe` de 2015 (que no saluda) y un cliente nuevo sin actualizar no entran, con un mensaje.
#[test]
fn el_cliente_viejo_no_entra() {
    let mut s = Srv::nuevo();
    s.cuenta("ana", "clave");
    let c = s.conectar("10.0.0.1");
    let l = s.entrar_cuenta(c, "ana", "clave");
    assert!(l.dice("cliente nuevo") && !l.p.contains(&ServerPacket::ShowAccount), "{l:?}");
    assert!(s.cerradas.contains(&c));
    let c = s.conectar("10.0.0.2");
    s.w.data(c, &[ao_protocol::ID_HOLA_CLIENTE_NUEVO, 14]);
    let l = s.entrar_cuenta(c, "ana", "clave");
    assert!(l.dice("actualizado") && l.extra.is_empty(), "{l:?}");
    assert!(s.cerradas.contains(&c));
}

/// Las cuentas no se crean ni se recuperan acá; borrar pide la contraseña del mundo.
#[test]
fn cuentas_y_borrar_personaje() {
    let mut s = Srv::nuevo();
    let c = s.cliente("10.0.0.1");
    let l = s.enviar(
        c,
        &ClientPacket::CreateNewAccount {
            user_name: "nueva".into(),
            user_password: "x".into(),
            user_email: "a@b.c".into(),
            user_answer: "r".into(),
            user_question: 1,
        },
    );
    assert!(l.dice("se crean"), "{l:?}");
    assert!(!s.save.join("Cuentas/NUEVA.cnt").exists() && !s.mundo.join("Cuentas/NUEVA.cnt").exists());
    let c = s.cliente("10.0.0.1");
    assert!(s.comando(c, "RECUPERAR nueva").dice("se crean y se recuperan"));

    s.cuenta("ana", "clave");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    s.crear(c, "Anita", "ana", class::GUERRERO, race::HUMANO, 2);
    s.salir(c);
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    assert!(s.comando(c, "BORRARPJ Anita|otra").dice("no es correcta"));
    assert!(s.comando(c, "BORRARPJ Anita|").dice("no es correcta"));
    assert!(s.save.join("Charfile/ANITA.chr").exists());
    s.comando(c, "BORRARPJ Anita|clave");
    assert!(!s.save.join("Charfile/ANITA.chr").exists());
}

/// Una sola sesión de batalla por cuenta y por IP (con la opción).
#[test]
fn una_sesion_por_cuenta_y_por_ip() {
    let mut s = Srv::nuevo();
    for (cuenta, pj, ip) in [("ana", "Anita", "10.0.0.1"), ("ana", "Anota", "10.0.0.1"), ("beto", "Betito", "10.0.0.1")] {
        if pj != "Anota" {
            s.cuenta(cuenta, "clave");
        }
        let c = s.cliente(ip);
        s.entrar_cuenta(c, cuenta, "clave");
        let l = s.crear(c, pj, cuenta, class::GUERRERO, race::HUMANO, 1);
        assert!(l.p.contains(&ServerPacket::Logged), "{l:?}");
        s.salir(c);
    }
    let mut entrar = |cuenta: &str, pj: &str, ip: &str| {
        let c = s.cliente(ip);
        s.entrar_cuenta(c, cuenta, "clave");
        s.enviar(c, &ClientPacket::LoginExistingChar { user_name: pj.into(), cuenta: cuenta.into() })
    };
    assert!(entrar("ana", "Anita", "10.0.0.1").p.contains(&ServerPacket::Logged));
    assert!(entrar("ana", "Anota", "10.0.0.2").dice("de tu cuenta conectado"));
    assert!(entrar("beto", "Betito", "10.0.0.1").dice("desde tu conexión"));
    // El personaje de otro no se puede usar ni sabiendo el nombre.
    assert!(entrar("beto", "Anota", "10.0.0.4").dice("no es de su cuenta"));
    assert!(entrar("beto", "Betito", "10.0.0.3").p.contains(&ServerPacket::Logged));
}

// ------------------------------------------------------------------ 1.3 creación

const CLASES: [u8; 12] = [
    class::MAGO,
    class::CLERIGO,
    class::BARDO,
    class::DRUIDA,
    class::NIGROMANTE,
    class::ASESINO,
    class::LADRON,
    class::GUERRERO,
    class::PALADIN,
    class::GLADIADOR,
    class::CAZADOR,
    class::MERCENARIO,
];
const RAZAS: [u8; 6] = [race::HUMANO, race::ELFO, race::DROW, race::GNOMO, race::ENANO, race::ORCO];

/// Para **cada** clase de pelea × raza × género: nivel máximo, vida, maná y golpe esperados,
/// skills, hechizos y el kit entero puesto con las reglas de siempre.
#[test]
fn creacion_en_todas_las_combinaciones() {
    let mut s = Srv::con(&[("max_personajes", "200")]);
    s.cuenta("ana", "clave");
    let datos = s.w.battle.as_ref().unwrap().datos.clone();
    let letra = |n: usize| (b'a' + n as u8) as char;
    let mut n = 0;
    for clase in CLASES {
        for raza in RAZAS {
            for genero in 1..=2u8 {
                let nombre = format!("Pj{}{}{}", letra(clase as usize), letra(raza as usize), letra(genero as usize));
                let que = format!("clase {clase} raza {raza} género {genero}");
                let c = s.cliente("10.0.0.1");
                s.entrar_cuenta(c, "ana", "clave");
                let l = s.crear(c, &nombre, "ana", clase, raza, genero);
                assert!(l.p.contains(&ServerPacket::Logged), "{que}: {l:?}");
                assert!(!l.p.iter().any(|p| matches!(p, ServerPacket::ErrorMsg { .. })), "{que}: {l:?}");
                let ui = s.ui(c);
                let u = &s.w.users[ui as usize];
                assert_eq!(u.stats.elv, 60, "{que}");
                assert_eq!((u.stats.exp, u.stats.elu, u.stats.skill_pts, u.stats.gld), (0.0, 0, 0, 0), "{que}");
                assert_eq!(u.pos.map, datos.base_mapa, "{que}");
                assert_eq!(u.flags.muerto, 0, "{que}");
                // Atributos: 18 + raza. Vida: 15 + 49 × promedio, sin azar.
                let m = *s.w.data.balance.mod_raza(raza);
                assert_eq!(u.stats.user_atributos[0] as f32, 18.0 + m.fuerza, "{que}");
                assert_eq!(u.stats.user_atributos[4] as f32, 18.0 + m.constitucion, "{que}");
                let prom = ao_game::niveles::promedio_vida(
                    s.w.data.balance.mod_vida[clase as usize - 1],
                    u.stats.user_atributos[4] as i16,
                    16,
                );
                let hp = (15.0 + 49.0 * prom).round() as i16;
                assert_eq!((u.stats.max_hp, u.stats.min_hp), (hp, hp), "{que}");
                assert!((200..=900).contains(&hp), "{que}: vida {hp}");
                assert_eq!(u.stats.min_man, u.stats.max_man, "{que}");
                assert_eq!(u.stats.min_sta, u.stats.max_sta, "{que}");
                // Skills de pelear al 100, oficios en 0.
                for (sk, v) in [(skill::ARMAS, 100), (skill::MAGIA, 100), (skill::DEFENSA_ESCUDOS, 100), (skill::PESCA, 0), (skill::ROBAR, 0), (skill::DOMAR, 0)] {
                    assert_eq!(u.stats.user_skills[sk as usize - 1], v, "{que} skill {sk}");
                }
                // Hechizos: los de su clase, todos.
                let libro: Vec<i16> = u.stats.user_hechizos.iter().copied().filter(|h| *h > 0).collect();
                assert_eq!(libro, datos.hechizos(clase as i32), "{que}");
                if u.stats.max_man > 0 {
                    assert!(!libro.is_empty(), "{que}: con maná y sin hechizos");
                }
                // El kit entero, puesto.
                for o in datos.kit(clase as i32, raza as i32) {
                    let puesto = u.invent.object.iter().any(|x| x.obj_index == *o && x.equipped == 1);
                    assert!(puesto, "{que}: no se puso {o} ({}). Dijo: {:?}", s.w.obj(*o).unwrap().name, l.textos());
                }
                assert!(u.invent.armour_eqp_obj_index > 0 && u.invent.weapon_eqp_obj_index > 0, "{que}");
                assert_eq!(u.flags.desnudo, 0, "{que}");
                // Pociones al tope; flechas sólo a quien las tira.
                let hay = |o: i16| u.invent.object.iter().filter(|x| x.obj_index == o).map(|x| x.amount as i32).sum::<i32>();
                assert_eq!(hay(38), 1000, "{que}");
                assert_eq!(hay(37), if u.stats.max_man > 0 { 1000 } else { 0 }, "{que}");
                let w = s.w.obj(u.invent.weapon_eqp_obj_index).unwrap();
                let tira = w.proyectil != 0 && w.municion != 0;
                assert_eq!(hay(1082), if tira { 1000 } else { 0 }, "{que}");
                assert_eq!(u.invent.municion_eqp_obj_index > 0, tira, "{que}");
                s.salir(c);
                n += 1;
            }
        }
    }
    assert_eq!(n, 144);
}

/// El maná, la energía y el golpe son los que da subir de a un nivel con `CheckUserLevel`, y la
/// vida cae cerca del promedio de verdad.
#[test]
fn los_numeros_son_los_de_subir_de_nivel() {
    let mut s = Srv::nuevo();
    for (i, clase) in CLASES.into_iter().enumerate() {
        let (c, ui) = s.pj(&format!("Sube{}", (b'a' + i as u8) as char), clase);
        let nacido = s.w.users[ui as usize].stats.clone();
        {
            let u = &mut s.w.users[ui as usize];
            let st = &mut u.stats;
            (st.elv, st.elu, st.exp) = (1, 300, 0.0);
            st.max_hp = 15;
            (st.min_hit, st.max_hit) = (1, 2);
            let int = st.user_atributos[2] as i16;
            st.max_man = match clase {
                class::MAGO => int * 3,
                class::CLERIGO | class::DRUIDA | class::BARDO | class::ASESINO | class::NIGROMANTE => 50,
                _ => 0,
            };
            st.max_sta = 47;
        }
        while s.w.users[ui as usize].stats.elv < 60 {
            let st = &mut s.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            s.w.check_user_level(ui);
        }
        let subio = &s.w.users[ui as usize].stats;
        assert_eq!(subio.max_man, nacido.max_man, "clase {clase}: maná");
        assert_eq!((subio.min_hit, subio.max_hit), (nacido.min_hit, nacido.max_hit), "clase {clase}: golpe");
        assert_eq!(subio.max_sta, nacido.max_sta, "clase {clase}: energía");
        let dif = (subio.max_hp - nacido.max_hp).abs();
        assert!(dif <= 35, "clase {clase}: vida {} subiendo, {} al nacer", subio.max_hp, nacido.max_hp);
        s.salir(c);
    }
}

/// Lo que no se puede crear, y el tope de personajes por cuenta.
#[test]
fn creaciones_rechazadas() {
    let mut s = Srv::nuevo();
    s.cuenta("ana", "clave");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    for clase in [class::PESCADOR, class::HERRERO, class::LENADOR, class::MINERO, class::CARPINTERO, class::SASTRE, 0, 99] {
        let l = s.crear(c, "Trabajador", "ana", clase, race::HUMANO, 1);
        assert!(l.dice("clase es de trabajo"), "{clase}: {l:?}");
    }
    assert!(s.crear(c, "Rara", "ana", class::MAGO, 9, 1).dice("raza"));
    assert!(s.crear(c, "Rara", "ana", class::MAGO, 1, 3).dice("género"));
    assert!(s.crear(c, "N0mbre", "ana", class::MAGO, 1, 1).dice("Nombre invalido"));
    for (i, n) in ["Uno", "Dos", "Tres"].iter().enumerate() {
        let c = if i == 0 { c } else { s.cliente("10.0.0.1") };
        s.entrar_cuenta(c, "ana", "clave");
        assert!(s.crear(c, n, "ana", class::MAGO, 1, 1).p.contains(&ServerPacket::Logged), "{n}");
        s.salir(c);
    }
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    assert!(s.crear(c, "Cuatro", "ana", class::MAGO, 1, 1).dice("Ya tenés 3 personajes"));
    assert!(s.crear(c, "Uno", "ana", class::MAGO, 1, 1).dice("Ya existe el personaje"));
}

/// Nombres (D-484): el de un personaje del mundo de otra cuenta no se puede usar en el battle,
/// ni al revés; los del staff sólo los usa su dueño.
#[test]
fn nombres_entre_los_dos_servidores() {
    let mut s = Srv::nuevo();
    for c in ["ana", "beto"] {
        s.cuenta(c, "clave");
    }
    s.pj_del_mundo("Gandalf", "beto");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    assert!(s.crear(c, "gandalf", "ana", class::MAGO, 1, 1).dice("lo usa un personaje del Mundo de otra cuenta"));
    // Un nombre con permisos en Server.ini, que en el mundo todavía no creó nadie.
    let ini = std::fs::read(datos_combinados().join("Server.ini")).unwrap();
    std::fs::write(s.save.join("Server.ini"), String::from_utf8_lossy(&ini).replace("Dios3=", "Dios3=Jefazo")).unwrap();
    assert!(ao_data::server_ini::es_gm(&s.save.join("Server.ini"), ao_data::server_ini::GmList::Dios, "Jefazo"));
    assert!(s.crear(c, "Jefazo", "ana", class::MAGO, 1, 1).dice("reservado"));
    s.pj_del_mundo("Jefazo", "beto");
    assert!(s.crear(c, "Jefazo", "ana", class::MAGO, 1, 1).dice("de otra cuenta"));
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "beto", "clave");
    assert!(s.crear(c, "Jefazo", "beto", class::MAGO, 1, 1).p.contains(&ServerPacket::Logged));

    // Al revés, en el mundo con `[compat] nombres_battle`.
    let save = carpeta("mundo-nombres");
    let mut cfg = config("server.toml", &save, &[("limite_conexiones_ip", "false")]);
    cfg.compat.nombres_battle = Some(s.save.clone());
    let mut w = ao_server::build_world(&cfg).unwrap();
    std::mem::swap(&mut s.w, &mut w);
    let c = s.cliente("10.0.0.3");
    s.enviar(
        c,
        &ClientPacket::CreateNewAccount {
            user_name: "ana".into(),
            user_password: "clave".into(),
            user_email: "a@b.c".into(),
            user_answer: "r".into(),
            user_question: 1,
        },
    );
    let c = s.cliente("10.0.0.3");
    assert!(s.entrar_cuenta(c, "ana", "clave").extra.is_empty(), "el mundo no manda ModoBattle");
    let nuevo = |nombre: &str| ClientPacket::LoginNewChar {
        user_name: nombre.into(),
        account: "ana".into(),
        race: 1,
        gender: 1,
        class: class::MAGO,
        skills: [0; 27],
        homeland: 1,
        fuerza: 18,
        agilidad: 18,
        carisma: 6,
        constitucion: 10,
        inteligencia: 18,
        cabeza: 1,
    };
    assert!(s.enviar(c, &nuevo("Jefazo")).dice("lo usa un personaje del Battle de otra cuenta"));
    // Uno libre, sí, y nace como siempre: nivel 1.
    assert!(s.enviar(c, &nuevo("Cualquiera")).p.contains(&ServerPacket::Logged));
    let ui = s.ui(c);
    assert_eq!(s.w.users[ui as usize].stats.elv, 1);
    let _ = std::fs::remove_dir_all(&save);
}

// ------------------------------------------------------------------ 1.4 base

impl Srv {
    fn mapas(&self) -> (i16, i16) {
        let d = &self.w.battle.as_ref().unwrap().datos;
        (d.base_mapa, d.coliseo_mapa)
    }

    /// `ui` al lado del NPC de la base número `num` y doble clic.
    fn hablar(&mut self, conn: i32, num: i16) -> Leido {
        let ui = self.ui(conn);
        let p = self.w.npcs.iter().find(|n| n.flags.npc_active && n.numero == num).unwrap().pos;
        self.w.warp_user_char(ui, p.map, p.x, p.y + 2, false).unwrap();
        self.leer(conn);
        self.enviar(conn, &ClientPacket::DoubleClick { x: p.x as u8, y: p.y as u8 })
    }

    fn hay(&self, ui: i16, obj: i16) -> i32 {
        self.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
    }
}

/// Se aparece en la base y los NPCs hacen lo suyo: el boticario repone, el banquero abre la
/// bóveda y el sacerdote cura.
#[test]
fn la_base_y_sus_npcs() {
    let mut s = Srv::nuevo();
    let (c, ui) = s.pj("Anita", class::CLERIGO);
    let (base, _) = s.mapas();
    assert_eq!(s.w.users[ui as usize].pos.map, base);
    // Boticario (9005): completa lo que falta, y nunca pasa del tope.
    let slot = (1..=36u8).find(|i| s.w.users[ui as usize].invent.object[*i as usize - 1].obj_index == 38).unwrap();
    s.w.quitar_user_inv_item(ui, slot, 400).unwrap();
    assert_eq!(s.hay(ui, 38), 600);
    assert!(s.hablar(c, 9005).dice("completó las pociones"));
    for (o, n) in [(38, 1000), (37, 1000), (36, 200), (39, 200), (166, 50), (1082, 0)] {
        assert_eq!(s.hay(ui, o), n, "objeto {o}");
    }
    assert!(s.hablar(c, 9005).dice("Ya tenés todas"));
    assert_eq!(s.hay(ui, 38), 1000);
    // Las pociones no se guardan en la bóveda para juntar más del tope.
    let l = s.hablar(c, 9006);
    assert!(l.p.contains(&ServerPacket::BankInit), "{l:?}");
    let l = s.enviar(c, &ClientPacket::BankDeposit { slot, amount: 500 });
    assert!(l.dice("el boticario te las repone"), "{l:?}");
    assert_eq!(s.hay(ui, 38), 1000);
    s.enviar(c, &ClientPacket::BankEnd);
    // Sacerdote.
    s.w.users[ui as usize].stats.min_hp = 10;
    s.hablar(c, 9007);
    let st = &s.w.users[ui as usize].stats;
    assert_eq!(st.min_hp, st.max_hp);
    // Sin hambre ni sed.
    for _ in 0..50_000 {
        s.w.hambre_y_sed(ui, &mut false);
    }
    let st = &s.w.users[ui as usize].stats;
    assert_eq!((st.min_ham, st.min_agu), (100, 100));
    // Partys, sí.
    s.enviar(c, &ClientPacket::PartyCreate);
    assert!(s.w.users[ui as usize].party_index > 0);
    // En la base no se pelea.
    let (_, ub) = s.pj("Betito", class::GUERRERO);
    assert!(!s.w.puede_atacar(ub, ui).unwrap());
}

// ------------------------------------------------------------------ 1.5 coliseo

impl Srv {
    /// Entra al Coliseo hablando con el guía y deja pasar la protección.
    fn al_coliseo(&mut self, conn: i32) {
        let l = self.hablar(conn, 9008);
        assert!(l.dice("Entraste al Coliseo"), "{l:?}");
        self.ms.fetch_add(4000, Ordering::SeqCst);
        let ui = self.ui(conn);
        self.w.users[ui as usize].flags.modo_combate = true;
    }

    /// `a` se pone al lado de `b`, que queda con 1 de vida, y le pega hasta matarlo.
    fn matar(&mut self, a: i32, b: i32) -> Leido {
        let (ua, ub) = (self.ui(a), self.ui(b));
        let p = self.w.users[ub as usize].pos;
        self.w.warp_user_char(ua, p.map, p.x, p.y + 1, false).unwrap();
        let pa = self.w.users[ua as usize].pos;
        assert_eq!((pa.x, pa.y), (p.x, p.y + 1), "sin lugar al lado");
        self.w.users[ub as usize].stats.min_hp = 1;
        self.enviar(a, &ClientPacket::ChangeHeading { heading: 1 });
        let mut l = Leido::default();
        for _ in 0..300 {
            self.ms.fetch_add(2000, Ordering::SeqCst);
            self.w.users[ua as usize].stats.min_sta = 900;
            let mut n = self.enviar(a, &ClientPacket::Attack);
            l.p.append(&mut n.p);
            l.extra.append(&mut n.extra);
            if self.w.users[ub as usize].flags.muerto == 1 {
                return l;
            }
        }
        panic!("no lo mató: {l:?}");
    }

    fn puesto(&self, ui: i16) -> Vec<i16> {
        let mut v: Vec<i16> = self.w.users[ui as usize]
            .invent
            .object
            .iter()
            .filter(|o| o.equipped == 1)
            .map(|o| o.obj_index)
            .collect();
        v.sort_unstable();
        v
    }
}

/// Dos jugadores se matan en el Coliseo sin perder nada: 5 segundos de fantasma y a la base,
/// vivo, entero y con el equipo puesto.
#[test]
fn se_matan_sin_perder_nada() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::CAZADOR);
    let (base, coliseo) = s.mapas();
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    // Aparecen en puntos distintos y alejados.
    let (pa, pb) = (s.w.users[ua as usize].pos, s.w.users[ub as usize].pos);
    assert_eq!((pa.map, pb.map), (coliseo, coliseo));
    assert!((pa.x - pb.x).abs().max((pa.y - pb.y).abs()) >= 30, "{pa:?} {pb:?}");

    let puesto = s.puesto(ub);
    assert_eq!(puesto.len(), 5, "arma, armadura, casco, escudo y flechas");
    let objetos: Vec<(i16, i16)> = {
        let mut v: Vec<_> =
            s.w.users[ub as usize].invent.object.iter().filter(|o| o.obj_index > 0).map(|o| (o.obj_index, o.amount)).collect();
        v.sort_unstable();
        v
    };
    s.w.users[ub as usize].stats.gld = 77;
    s.w.users[ub as usize].flags.envenenado = 1;
    s.matar(ca, cb);
    assert_eq!(s.w.users[ub as usize].flags.muerto, 1);
    // Nada en el piso alrededor.
    for (dx, dy) in (-3..=3).flat_map(|x| (-3..=3).map(move |y| (x, y))) {
        let o = s.w.tile(coliseo, pb.x + dx, pb.y + dy).map(|t| t.obj_info.obj_index).unwrap_or(0);
        assert!(!objetos.iter().any(|x| x.0 == o), "se cayó {o}");
    }
    // Todavía fantasma, sin poder volver antes ni a la base ni al Coliseo.
    s.segundos(4);
    assert_eq!((s.w.users[ub as usize].flags.muerto, s.w.users[ub as usize].pos.map), (1, coliseo));
    assert!(s.comando(cb, "BASE").dice("volvés solo a la base"));
    s.segundos(2);
    let u = &s.w.users[ub as usize];
    assert_eq!((u.flags.muerto, u.pos.map, u.flags.envenenado), (0, base, 0));
    assert_eq!((u.stats.min_hp, u.stats.min_man, u.stats.gld), (u.stats.max_hp, u.stats.max_man, 77));
    assert_eq!(s.puesto(ub), puesto);
    let mut ahora: Vec<_> =
        s.w.users[ub as usize].invent.object.iter().filter(|o| o.obj_index > 0).map(|o| (o.obj_index, o.amount)).collect();
    ahora.sort_unstable();
    assert_eq!(ahora, objetos);
    // El que mató sigue adentro.
    assert_eq!(s.w.users[ua as usize].pos.map, coliseo);

    // Y al salir de fantasma y volver a entrar, también queda entero.
    s.al_coliseo(cb);
    s.matar(ca, cb);
    s.salir(cb);
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "ctabetito", "clave");
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Betito".into(), cuenta: "ctabetito".into() });
    let ub = s.ui(c);
    let u = &s.w.users[ub as usize];
    assert_eq!((u.flags.muerto, u.pos.map, u.stats.min_hp), (0, base, u.stats.max_hp));
    assert_eq!(s.puesto(ub), puesto);
}

/// 3 segundos sin que le puedan pegar, que se cortan si ataca.
#[test]
fn proteccion_al_aparecer() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::MAGO);
    let (cb, ub) = s.pj("Betito", class::GUERRERO);
    s.al_coliseo(ca);
    s.hablar(cb, 9008);
    assert!(!s.w.puede_atacar(ua, ub).unwrap(), "recién aparece");
    assert!(s.leer(ca).dice("está con protección"));
    s.ms.fetch_add(3000, Ordering::SeqCst);
    assert!(s.w.puede_atacar(ua, ub).unwrap(), "ya pasaron los 3 segundos");
    // De nuevo, pero ataca antes.
    s.segundos(11);
    s.comando(cb, "BASE");
    s.hablar(cb, 9008);
    assert!(!s.w.puede_atacar(ua, ub).unwrap());
    s.enviar(cb, &ClientPacket::Attack);
    assert!(s.w.puede_atacar(ua, ub).unwrap(), "atacó: sin protección");
}

/// `/BASE` pide 10 segundos sin combate; `/BATALLA` y la runa de hogar hacen lo mismo que el guía.
#[test]
fn volver_a_la_base() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::GUERRERO);
    let (base, coliseo) = s.mapas();
    assert!(s.comando(ca, "BASE").dice("Ya estás en la base"));
    assert!(s.comando(ca, "BATALLA").dice("Entraste al Coliseo"));
    assert!(s.comando(ca, "BATALLA").dice("Ya estás en el Coliseo"));
    s.al_coliseo(cb);
    s.ms.fetch_add(4000, Ordering::SeqCst);
    s.w.usuario_atacado_por_usuario(ua, ub).unwrap();
    assert!(s.comando(cb, "BASE").dice("Estás en combate"));
    s.segundos(9);
    assert!(s.enviar(cb, &ClientPacket::Hogar).dice("en 1 segundos"));
    assert_eq!(s.w.users[ub as usize].pos.map, coliseo);
    s.segundos(1);
    s.enviar(cb, &ClientPacket::Hogar);
    assert_eq!(s.w.users[ub as usize].pos.map, base);
}

/// No hay forma de salir de los mapas del battle ni de sacar, tirar o pasar objetos.
#[test]
fn no_se_sale_del_battle() {
    let mut s = Srv::nuevo();
    let (c, ui) = s.pj("Anita", class::MAGO);
    let (_, ub) = s.pj("Betito", class::GUERRERO);
    let (base, coliseo) = s.mapas();
    // Ninguna baldosa de los dos mapas lleva a otro lado.
    for m in [base, coliseo] {
        for (x, y) in (1..=100).flat_map(|x| (1..=100).map(move |y| (x, y))) {
            assert_eq!(s.w.tile(m, x, y).unwrap().tile_exit.map, 0, "{m}-{x}-{y}");
        }
    }
    s.al_coliseo(c);
    let objetos = |s: &Srv| -> i32 { s.w.users[ui as usize].invent.object.iter().map(|o| o.amount as i32).sum() };
    let antes = objetos(&s);
    for t in [
        "VIAJAR 1", "SUM Betito", "RETAR Betito 100", "TORNEO", "PARTICIPAR", "QUEST", "CORREO", "CASA", "SUBASTA",
        "SUBASTAR 1 1 100", "TRANSFERIR Betito 10", "FAMILIAR", "CASARSE Betito", "HOGAR", "PORTAL", "DESAFIAR Betito",
        "FMSG hola", "NOEXISTE",
    ] {
        let l = s.comando(c, t);
        assert!(l.dice("no está disponible en el Battle"), "/{t}: {l:?}");
    }
    for p in [
        ClientPacket::Drop { slot: 1, amount: 1 },
        ClientPacket::PickUp,
        ClientPacket::Duelo,
        ClientPacket::Death,
        ClientPacket::UserCommerceOffer { slot: 1, amount: 1 },
        ClientPacket::UserCommerceOk,
        ClientPacket::Gamble { amount: 1 },
        ClientPacket::Enlist,
        ClientPacket::GuildOnline,
        ClientPacket::Work { skill: skill::ROBAR },
        ClientPacket::Work { skill: skill::DOMAR },
        ClientPacket::WorkLeftClick { x: 50, y: 50, skill: skill::TALAR },
        ClientPacket::Beta { arg: 1 },
    ] {
        let l = s.enviar(c, &p);
        assert!(l.dice("no está disponible en el Battle"), "{p:?}: {l:?}");
    }
    assert!(s
        .enviar(c, &ClientPacket::ChangePassword { old_pass: "clave".into(), new_pass: "otra".into() })
        .dice("se cambia en el Mundo"));
    // El comercio con otro jugador empieza con CommerceStart y el otro elegido con el clic.
    let p = s.w.users[ui as usize].pos;
    s.w.warp_user_char(ub, p.map, p.x + 1, p.y, false).unwrap();
    s.w.users[ui as usize].flags.target_npc = 0;
    s.w.users[ui as usize].flags.target_user = ub;
    assert!(s.enviar(c, &ClientPacket::CommerceStart).dice("no está disponible en el Battle"));
    assert!(!s.w.users[ui as usize].flags.comerciando && s.w.users[ui as usize].com_usu.dest_usu == 0);
    assert_eq!(objetos(&s), antes);
    assert_eq!(s.w.users[ui as usize].pos.map, coliseo);
    // Y si algo lo sacara igual, al segundo siguiente está en la base.
    s.w.warp_user_char(ui, 1, 50, 50, false).unwrap();
    s.segundos(1);
    assert_eq!(s.w.users[ui as usize].pos.map, base);
    // Preso, no: cumple la pena donde lo pusieron y después sí.
    s.w.warp_user_char(ui, 1, 50, 50, false).unwrap();
    s.w.users[ui as usize].counters.pena = 3;
    s.segundos(5);
    assert_eq!(s.w.users[ui as usize].pos.map, 1);
    assert!(s.comando(c, "BASE").dice("pena"));
    s.w.users[ui as usize].counters.pena = 0;
    s.segundos(1);
    assert_eq!(s.w.users[ui as usize].pos.map, base);
}
