//! Modo Battlemap (D-482 en adelante) con la configuración que se instala en el VPS
//! (`deploy/battle.toml`) y los datos como se despliegan (datos-editados/ encima de Servidor/).

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::{class, race, skill};
use ao_game::battle::stats::Dato;
use ao_game::world::{NetCmd, World};
use ao_protocol::battle::{FilaRanking, Modo, Periodo, Tabla};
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
        let mut s = Srv { w, save, mundo, ms, cerradas: Vec::new(), conn: 0 };
        // Al mediodía: con la hora de verdad, de 21:50 a 22 la colina reserva el mapa de las batallas
        // por equipos y las que lo usan no arrancan.
        s.reloj(12);
        s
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

    /// Vuelve a entrar con un personaje que ya existe: `(conexión, UserIndex, lo que recibió)`.
    fn volver(&mut self, nombre: &str, cuenta: &str, clave: &str) -> (i32, i16, Leido) {
        let c = self.cliente(&format!("10.0.1.{}", self.conn + 1));
        self.entrar_cuenta(c, cuenta, clave);
        let l = self.enviar(c, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta: cuenta.into() });
        assert!(l.p.contains(&ServerPacket::Logged), "{nombre} no volvió: {l:?}");
        (c, self.ui(c), l)
    }

    fn crear(&mut self, conn: i32, nombre: &str, cuenta: &str, clase: u8, raza: u8, genero: u8) -> Leido {
        self.crear_con(conn, nombre, cuenta, [clase, raza, genero], ao_protocol::atributos::repartir(clase))
    }

    fn crear_con(&mut self, conn: i32, nombre: &str, cuenta: &str, [clase, raza, genero]: [u8; 3], a: [u8; 5]) -> Leido {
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
                fuerza: a[0],
                agilidad: a[1],
                carisma: a[3],
                constitucion: a[4],
                inteligencia: a[2],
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
        // Ya jugó lo suyo: matar a un personaje nuevo paga la mitad (`personaje_nuevo`).
        self.jugador(nombre).registro.total.sumar(Dato::SegConectado, 2 * 3600);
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
    assert_eq!((d.base_mapa, d.coliseo.mapa, d.novatos.mapa), (851, 118, 290));
    let vivos: Vec<_> = s.w.npcs.iter().filter(|n| n.flags.npc_active).collect();
    assert_eq!(vivos.len(), d.base_npcs.len(), "sólo los NPCs de la base");
    for (num, x, y) in &d.base_npcs {
        let i = s.w.tile(d.base_mapa, *x, *y).unwrap().npc_index;
        assert!(i > 0, "falta el NPC {num} en {x}-{y}");
        assert_eq!(s.w.npcs[i as usize].numero, *num);
    }
    for m in [d.base_mapa, d.coliseo.mapa, d.novatos.mapa] {
        for y in 1..=100 {
            for x in 1..=100 {
                assert_eq!(s.w.tile(m, x, y).unwrap().tile_exit.map, 0, "salida en {m} {x}-{y}");
            }
        }
    }
    assert!(!s.w.map_info(d.base_mapa).unwrap().pk);
    assert!(d.arenas().iter().all(|a| s.w.map_info(a.mapa).unwrap().pk));
    // Se puede estar parado en todos los puntos de aparición.
    let puntos = d.arenas().into_iter().flat_map(|a| a.puntos.iter().map(|p| (a.mapa, *p)));
    for (m, (x, y)) in puntos.chain([(d.base_mapa, (d.base_x, d.base_y))]) {
        assert!(s.w.legal_pos(m, x, y, false, true).unwrap(), "{m} {x}-{y}");
    }
    // Y en cada arena se llega caminando de uno a todos los demás.
    for a in d.arenas() {
        let mut visto = std::collections::HashSet::from([a.puntos[0]]);
        let mut cola = vec![a.puntos[0]];
        while let Some((x, y)) = cola.pop() {
            for p in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                if !visto.contains(&p) && s.w.legal_pos(a.mapa, p.0, p.1, false, true).unwrap() {
                    visto.insert(p);
                    cola.push(p);
                }
            }
        }
        assert!(a.puntos.iter().all(|p| visto.contains(p)), "hay puntos encerrados en {}", a.nombre);
        assert!(visto.len() > 1500, "{}: {}", a.nombre, visto.len());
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
    for n in 9001..=9011 {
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
    // Antes, la clave para mandar la contraseña cifrada (D-549).
    let extra = s.leer(c).extra;
    assert!(matches!(extra[..], [PaqueteExtra::ClaveServidor { .. }, PaqueteExtra::ModoBattle]), "{extra:?}");
    let l = s.entrar_cuenta(c, "ana", "Clave1");
    assert!(l.p.contains(&ServerPacket::ShowAccount), "{l:?}");
    assert_eq!(l.personajes(), Vec::<&str>::new(), "los del mundo no se ven");

    let l = s.crear(c, "Anita", "ana", class::MAGO, race::ELFO, 2);
    assert!(l.p.contains(&ServerPacket::Logged), "con el nombre de su personaje del mundo: {l:?}");
    let bienvenida = |p: &ServerPacket| matches!(p, ServerPacket::GuildChat { chat } if chat.starts_with("Bienvenido al Battle de "));
    assert!(l.p.iter().any(bienvenida), "el mensaje de entrada no es el del mundo");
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
        ("ana", "ISNOTHING123456789", "Contraseña incorrecta."),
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
                // Atributos: los repartidos + raza. Vida: 15 + 49 × promedio, sin azar.
                let m = *s.w.data.balance.mod_raza(raza);
                let a = ao_protocol::atributos::repartir(clase);
                assert_eq!(u.stats.user_atributos[0] as f32, a[0] as f32 + m.fuerza, "{que}");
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

/// D-571: cada uno reparte los atributos como quiere, al crear y después en la base.
#[test]
fn los_atributos_se_reparten_a_gusto() {
    let mut s = Srv::nuevo();
    s.cuenta("ana", "clave");
    let m = *s.w.data.balance.mod_raza(race::ENANO);
    let con = |a: [u8; 5]| {
        ao_protocol::atributos::con_raza(&a, &[m.fuerza, m.agilidad, m.inteligencia, m.carisma, m.constitucion].map(|x| x as i32))
    };
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ana", "clave");
    // Un paladín enano sin nada de inteligencia: con el -7 de la raza daría negativo.
    let l = s.crear_con(c, "Libre", "ana", [class::PALADIN, race::ENANO, 1], [18, 18, 6, 10, 18]);
    assert!(l.p.contains(&ServerPacket::Logged), "{l:?}");
    let ui = s.ui(c) as usize;
    assert_eq!(s.w.users[ui].stats.user_atributos, con([18, 18, 6, 10, 18]));
    assert_eq!(s.w.users[ui].stats.user_atributos[2], 1);
    let (vida, mana) = (s.w.users[ui].stats.max_hp, s.w.users[ui].stats.max_man);

    // En la base los cambia, con una poción encima: gana maná y no se queda con el efecto.
    s.w.users[ui].flags.tomo_pocion = true;
    s.w.users[ui].flags.duracion_efecto = 50;
    s.w.users[ui].stats.user_atributos[0] = 35;
    let l = s.comando(c, "ATRIBUTOS 18 10 18 6 18");
    let u = &s.w.users[ui];
    assert_eq!(u.stats.user_atributos, con([18, 10, 18, 6, 18]), "{:?}", l.textos());
    assert_eq!((u.stats.user_atributos_backup, u.flags.tomo_pocion), (u.stats.user_atributos, false));
    assert!(u.stats.max_man > mana && u.stats.max_hp == vida && u.stats.min_man == u.stats.max_man);
    let mana = u.stats.max_man;

    // Lo que no se puede: pasarse, bajar de 6, escribirlo mal o fuera de la base.
    for mal in ["ATRIBUTOS 18 18 18 18 18", "ATRIBUTOS 18 18 5 11 18", "ATRIBUTOS 18 18", "ATRIBUTOS", "ATRIBUTOS a b c d e"] {
        let l = s.comando(c, mal);
        assert!(l.textos().iter().any(|t| t.contains("40 puntos")), "{mal}: {:?}", l.textos());
        assert_eq!(s.w.users[ui].stats.max_man, mana, "{mal}");
    }
    let pos = s.w.users[ui].pos;
    s.w.users[ui].pos.map = s.w.battle.as_ref().unwrap().datos.coliseo.mapa;
    let l = s.comando(c, "ATRIBUTOS 18 18 10 6 18");
    assert!(l.textos().iter().any(|t| t.contains("en la base")), "{:?}", l.textos());
    s.w.users[ui].pos = pos;

    // Al salir y volver a entrar siguen iguales.
    s.salir(c);
    let (c, ui, l) = s.volver("Libre", "ana", "clave");
    assert_eq!(s.w.users[ui as usize].stats.user_atributos, con([18, 10, 18, 6, 18]));
    assert_eq!(s.w.users[ui as usize].stats.max_man, mana);
    assert!(!l.textos().iter().any(|t| t.contains("Ahora los atributos")));

    // Los que nacieron con 18 en todo pasan a los recomendados de su clase, y se les avisa.
    s.w.users[ui as usize].stats.user_atributos = con([18; 5]);
    s.w.users[ui as usize].stats.user_atributos_backup = con([18; 5]);
    s.salir(c);
    let (c, ui, l) = s.volver("Libre", "ana", "clave");
    assert_eq!(s.w.users[ui as usize].stats.user_atributos, con(ao_protocol::atributos::repartir(class::PALADIN)));
    assert!(l.textos().iter().any(|t| t.contains("Ahora los atributos")), "{:?}", l.textos());
    s.salir(c);
}

/// D-570: en el battle se pega y se lanza más seguido que en el mundo.
#[test]
fn el_battle_tiene_su_ritmo() {
    let mut s = Srv::nuevo();
    let (_, ui) = s.pj("Ritmo", class::MAGO);
    let iv = s.w.data.server_ini.intervalos.clone();
    let r = s.w.battle.as_ref().unwrap().datos.ritmo;
    assert!(r[0] < iv.intervalo_user_puede_atacar && r[1] < iv.intervalo_user_puede_castear && r[2] < iv.intervalo_flechas_cazadores);
    assert!((s.w.ms_hechizo(ui) - 1024).abs() <= 1, "{}", s.w.ms_hechizo(ui));
    assert!((1000..=1150).contains(&s.w.ms_golpe(ui)), "{}", s.w.ms_golpe(ui));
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
    let jefe = "Prysthel";
    assert!(ao_data::server_ini::es_gm(&s.w.paths.staff_ini(), ao_data::server_ini::GmList::Dios, jefe));
    assert!(s.crear(c, jefe, "ana", class::MAGO, 1, 1).dice("reservado"));
    s.pj_del_mundo(jefe, "beto");
    assert!(s.crear(c, jefe, "ana", class::MAGO, 1, 1).dice("de otra cuenta"));
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "beto", "clave");
    assert!(s.crear(c, jefe, "beto", class::MAGO, 1, 1).p.contains(&ServerPacket::Logged));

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
    assert!(!s.entrar_cuenta(c, "ana", "clave").extra.contains(&PaqueteExtra::ModoBattle), "el mundo no manda ModoBattle");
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
    assert!(s.enviar(c, &nuevo(jefe)).dice("lo usa un personaje del Battle de otra cuenta"));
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
        (d.base_mapa, d.coliseo.mapa)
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

    /// `a` se pone al lado de `b`, que queda con 1 de vida, y le pega hasta matarlo. `b` se movió
    /// y peleó: no es una víctima pasiva.
    fn matar(&mut self, a: i32, b: i32) -> Leido {
        self.matar_a(a, b, true)
    }

    /// Lo mismo; sin `pelea`, `b` está como la prueba lo haya dejado.
    fn matar_a(&mut self, a: i32, b: i32, pelea: bool) -> Leido {
        let (ua, ub) = (self.ui(a), self.ui(b));
        let p = self.w.users[ub as usize].pos;
        self.w.warp_user_char(ua, p.map, p.x, p.y + 1, false).unwrap();
        let pa = self.w.users[ua as usize].pos;
        assert_eq!((pa.x, pa.y), (p.x, p.y + 1), "sin lugar al lado");
        self.w.users[ub as usize].stats.min_hp = 1;
        self.enviar(a, &ClientPacket::ChangeHeading { heading: 1 });
        let mut l = Leido::default();
        let nb = self.w.users[ub as usize].name.clone();
        for _ in 0..300 {
            self.ms.fetch_add(2000, Ordering::SeqCst);
            self.w.users[ua as usize].stats.min_sta = 900;
            if pelea {
                let t = self.ms.load(Ordering::SeqCst);
                let j = self.jugador(&nb);
                (j.se_movio, j.vida.peleo) = (Some(t), true);
            }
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

/// "Batalle un rato largo y no me apuñalo ninguna" (28/12): con su equipo de entrada, el asesino
/// gnomo apuñala 24 de cada 100 golpes que acierta, contra un jugador.
#[test]
fn el_asesino_gnomo_apunala() {
    let mut s = Srv::nuevo();
    let (cb, ub) = s.pj("Betito", class::GUERRERO);
    s.cuenta("ctagnomo", "clave");
    let ca = s.cliente("10.0.0.9");
    s.entrar_cuenta(ca, "ctagnomo", "clave");
    assert!(s.crear(ca, "Gnomito", "ctagnomo", class::ASESINO, race::GNOMO, 1).p.contains(&ServerPacket::Logged));
    let ua = s.ui(ca);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    let p = s.w.users[ub as usize].pos;
    s.w.warp_user_char(ua, p.map, p.x, p.y + 1, false).unwrap();
    s.enviar(ca, &ClientPacket::ChangeHeading { heading: 1 });
    let (mut golpes, mut punaladas) = (0, 0);
    for _ in 0..3000 {
        s.ms.fetch_add(2000, Ordering::SeqCst);
        s.w.users[ua as usize].stats.min_sta = 900;
        let v = &mut s.w.users[ub as usize].stats;
        v.min_hp = v.max_hp;
        let l = s.enviar(ca, &ClientPacket::Attack);
        golpes += l.p.iter().any(|p| matches!(p, ServerPacket::UserHittedUser { .. })) as u32;
        let salio = l.dice("Has apuñalado a Betito");
        punaladas += salio as u32;
        // D-574: y se ve, con el total en amarillo sobre la cabeza.
        let amarillo = l.p.iter().any(|p| matches!(p, ServerPacket::ChatOverHead { chat, red: 255, green: 255, blue: 0, .. } if chat.starts_with('¡')));
        assert_eq!(amarillo, salio, "{:?}", l.p);
    }
    let t = punaladas as f64 / golpes as f64;
    assert!(golpes > 500 && (0.18..0.30).contains(&t), "{punaladas} de {golpes}: {t}");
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

    // Ni siquiera si el servidor se reinicia mientras es un fantasma.
    s.al_coliseo(c);
    s.matar(ca, c);
    s.salir(c);
    s.w.battle.as_mut().unwrap().jugadores.clear();
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "ctabetito", "clave");
    let l = s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Betito".into(), cuenta: "ctabetito".into() });
    let ub = s.ui(c);
    assert_eq!(s.puesto(ub), puesto, "{l:?}");

    // Un desarme en plena pelea tampoco lo deja sin arma para la próxima.
    s.al_coliseo(c);
    let slot = s.w.users[ub as usize].invent.weapon_eqp_slot;
    s.w.desequipar(ub, slot).unwrap();
    s.matar(ca, c);
    s.segundos(6);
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
        "VIAJAR 1", "SUM Betito", "RETAR Betito 100", "QUEST", "CORREO", "CASA", "SUBASTA",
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
        // Los clanes del Mundo tampoco: los del battle (D-522) son otros.
        ClientPacket::GuildRequestMembership { guild: "Lobos".into(), application: "hola".into() },
        ClientPacket::GuildAcceptNewMember { user_name: "Betito".into() },
        ClientPacket::GuildKickMember { user_name: "Betito".into() },
        ClientPacket::GuildDeclareWar { guild: "Lobos".into() },
        ClientPacket::GuildOpenElections,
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
    assert!(s.enviar(c, &ClientPacket::GuildFundate { clan_type: 1 }).dice("/CLAN FUNDAR"));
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

// ------------------------------------------------------------------ 1.6 monedas

impl Srv {
    fn jugador(&mut self, nombre: &str) -> &mut ao_game::battle::Jugador {
        self.w.battle.as_mut().unwrap().jugador(nombre)
    }

    fn oro(&self, ui: i16) -> i32 {
        self.w.users[ui as usize].stats.gld
    }

    /// `a` mata a `b`, que espera los segundos de fantasma y vuelve al Coliseo.
    fn matar_y_volver(&mut self, a: i32, b: i32) -> Leido {
        let l = self.matar(a, b);
        self.segundos(6);
        self.al_coliseo(b);
        self.ms.fetch_add(20_000, Ordering::SeqCst); // ya no cuenta como recién aparecido
        l
    }

    fn registro(&self, archivo: &str) -> Vec<String> {
        let b = std::fs::read(self.save.join("logs").join(archivo)).unwrap_or_default();
        vb6compat::encoding::decode_text_file(&b).lines().map(str::to_string).collect()
    }
}

/// Matar paga, la misma víctima cada vez menos y desde la 4.ª nada, y queda todo registrado y
/// guardado con el personaje.
#[test]
fn monedas_por_matar() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);

    // La primera: 10 y la primera sangre del día (+15).
    let l = s.matar_y_volver(ca, cb);
    assert_eq!(s.oro(ua), 25);
    assert!(l.dice("Mataste a Betito: 25 monedas (primera sangre)."), "{l:?}");
    assert!(l.dice("Anita se llevó la primera sangre del día"));
    let aviso = PaqueteExtra::BattleAviso {
        asesino: "Anita".into(),
        victima: "Betito".into(),
        monedas: 25,
        motivo: "primera sangre".into(),
    };
    assert!(l.extra.contains(&aviso), "{:?}", l.extra);
    let barra = |monedas, racha, muertes| PaqueteExtra::BattleBarra { monedas, racha, muertes, muertes_recibidas: 0 };
    assert!(l.extra.contains(&barra(25, 1, 1)), "{:?}", l.extra);
    // Nada de la experiencia por matar del mundo.
    assert!(!l.dice("experiencia"));

    // La misma víctima: 50 %, 25 % (con la racha de 3, +5) y nada.
    s.matar_y_volver(ca, cb);
    assert_eq!(s.oro(ua), 30);
    let l = s.matar_y_volver(ca, cb);
    assert_eq!(s.oro(ua), 38);
    assert!(l.dice("Anita lleva 3 muertes seguidas."));
    let l = s.matar_y_volver(ca, cb);
    assert_eq!(s.oro(ua), 38);
    assert!(l.dice("sin monedas (misma víctima)"), "{l:?}");
    let j = s.jugador("Anita");
    assert_eq!((j.total(Dato::Muertes), j.racha, j.total(Dato::RachaMax), j.monedas_dia), (4, 3, 3, 38), "cuenta, pero no suma racha");
    assert_eq!(s.jugador("Betito").total(Dato::Recibidas), 4);

    // Venganza: 10 + 5 (una racha de 3 no alcanza para cobrar por cortarla).
    let l = s.matar(cb, ca);
    assert_eq!(s.oro(ub), 15);
    assert!(l.dice("(venganza)"), "{l:?}");
    assert_eq!((s.jugador("Anita").racha, s.jugador("Anita").total(Dato::Recibidas)), (0, 1));

    // A la media hora la misma víctima vuelve a pagar entero.
    s.segundos(6);
    s.al_coliseo(ca);
    s.ms.fetch_add(31 * 60_000, Ordering::SeqCst);
    s.matar(ca, cb);
    assert_eq!(s.oro(ua), 48);

    // Registros.
    let csv = s.registro("Battle-Muertes.csv");
    assert_eq!(csv.len(), 7, "{csv:#?}");
    assert!(csv[0].starts_with("fecha;asesino;clase;raza;pe;victima"));
    let c: Vec<&str> = csv[1].split(';').collect();
    assert_eq!((c[1], c[2], c[5], c[6], c[10], c[11]), ("Anita", "Guerrero", "Betito", "Mago", "coliseo", "25"));
    assert_eq!(c[12], "muerte 10, primera sangre 15");
    let m = s.registro("Battle-Monedas.log");
    assert_eq!(m.len(), 5, "la que no paga no se anota: {m:#?}");
    assert!(m[0].contains("Anita +25 (quedan 25) mató a Betito (muerte 10, primera sangre 15)"), "{}", m[0]);

    // Se guarda con el personaje y vuelve al arrancar el proceso de nuevo.
    s.salir(ca);
    let chr = vb6compat::ini::ProfileFile::load(&s.save.join("Charfile/ANITA.chr"));
    assert_eq!((chr.get("BATTLE", "Muertes"), chr.get("BATTLE", "Racha"), chr.get("STATS", "GLD")), ("5".into(), "1".into(), "48".into()));
    s.w.battle.as_mut().unwrap().jugadores.clear();
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ctaanita", "clave");
    let l = s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaanita".into() });
    let b = PaqueteExtra::BattleBarra { monedas: 48, racha: 1, muertes: 5, muertes_recibidas: 1 };
    assert!(l.extra.contains(&b), "{:?}", l.extra);
    assert_eq!(s.jugador("Anita").total(Dato::RachaMax), 3);
}

/// Asistencias: el que hizo buena parte del daño y el que curó o le sacó la parálisis al que mató.
#[test]
fn asistencias() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    let (cc, uc) = s.pj("Clerita", class::CLERIGO);
    let (cd, ud) = s.pj("Danito", class::MAGO);
    let (ce, ue) = s.pj("Elenita", class::MAGO);
    for c in [ca, cb, cc, cd, ce] {
        s.al_coliseo(c);
    }
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let ub = s.ui(cb);
    // Daño hace mucho: no cuenta. Daño reciente: Danito el 60 %, Elenita menos del 20 %.
    let dano = |quien: &str, cuanto: i32, cuando: u32| ao_game::battle::Dano { quien: quien.into(), cuanto, cuando };
    let t = s.ms.load(Ordering::SeqCst);
    let _ = ub;
    s.jugador("Betito").danos =
        vec![dano("ELENITA", 5000, t - 60_000), dano("DANITO", 60, t), dano("ELENITA", 10, t), dano("ANITA", 40, t)];
    // Clerita le cura a Anita con el hechizo de verdad: al costado y herida.
    s.w.users[ua as usize].stats.min_hp = 50;
    let sp = (1..=35)
        .find(|i| {
            let h = s.w.users[uc as usize].stats.user_hechizos[*i as usize - 1];
            h > 0 && {
                let x = s.w.data.spells.get(h as i32).unwrap();
                x.sube_h_p == 1 && x.revivir == 0
            }
        })
        .expect("el Clérigo tiene con qué curar");
    let p = s.w.users[ua as usize].pos;
    s.w.warp_user_char(uc, p.map, p.x + 1, p.y, false).unwrap();
    s.w.users[uc as usize].flags.target_user = ua;
    s.enviar(cc, &ClientPacket::LeftClick { x: p.x as u8, y: p.y as u8 });
    s.enviar(cc, &ClientPacket::CastSpell { spell: sp });
    let l = s.enviar(cc, &ClientPacket::WorkLeftClick { x: p.x as u8, y: p.y as u8, skill: skill::MAGIA });
    assert!(s.w.users[ua as usize].stats.min_hp > 50, "no la curó: {l:?}");
    assert_eq!(s.jugador("ANITA").ayudas.len(), 1);
    let curada = s.w.users[ua as usize].stats.min_hp as i32 - 50;
    assert_eq!(s.jugador("Clerita").total(Dato::Curado), curada, "sólo la vida que recuperó");
    // Curar al que uno mismo lastimó no suma.
    s.jugador("ANITA").hirio = "CLERITA".into();
    s.w.users[ua as usize].stats.min_hp = 50;
    s.ms.fetch_add(3_000, Ordering::SeqCst);
    s.w.users[uc as usize].flags.target_user = ua;
    s.enviar(cc, &ClientPacket::CastSpell { spell: sp });
    s.enviar(cc, &ClientPacket::WorkLeftClick { x: p.x as u8, y: p.y as u8, skill: skill::MAGIA });
    assert!(s.w.users[ua as usize].stats.min_hp > 50);
    assert_eq!(s.jugador("Clerita").total(Dato::Curado), curada);

    let t = s.ms.load(Ordering::SeqCst);
    for d in &mut s.jugador("Betito").danos {
        if d.cuando > t - 30_000 {
            d.cuando = t + 2_000; // el golpe de `matar` cae 2 s después
        }
    }
    s.matar(ca, cb);
    assert_eq!(s.oro(ud), 4, "Danito hizo más del 20 %");
    assert_eq!(s.oro(uc), 4, "Clerita curó al que mató");
    assert_eq!(s.oro(ue), 0, "Elenita hizo poco daño");
    assert_eq!((s.jugador("Danito").total(Dato::Asistencias), s.jugador("Clerita").total(Dato::Asistencias), s.jugador("Elenita").total(Dato::Asistencias)), (1, 1, 0));
}

/// Misma IP: ni monedas ni estadísticas, y queda anotado. Con la opción apagada, paga.
#[test]
fn misma_ip() {
    for (control, paga) in [("true", false), ("false", true)] {
        let mut s = Srv::con(&[("un_personaje_por_ip", "false"), ("misma_ip_cuenta", control)]);
        let mut entrar = |cuenta: &str, nombre: &str| {
            s.cuenta(cuenta, "clave");
            let c = s.cliente("10.0.0.9");
            s.entrar_cuenta(c, cuenta, "clave");
            assert!(s.crear(c, nombre, cuenta, class::GUERRERO, race::HUMANO, 1).p.contains(&ServerPacket::Logged));
            c
        };
        let (ca, cb) = (entrar("ana", "Anita"), entrar("beto", "Betito"));
        let ua = s.ui(ca);
        s.al_coliseo(ca);
        s.al_coliseo(cb);
        let l = s.matar(ca, cb);
        assert_eq!(s.oro(ua) > 0, paga);
        assert_eq!(s.jugador("Anita").total(Dato::Muertes), i32::from(paga));
        assert_eq!(s.jugador("Betito").total(Dato::Recibidas), i32::from(paga));
        assert_eq!(l.dice("misma cuenta o conexión"), !paga);
        assert_eq!(s.registro("Battle-Sospechas.log").len(), usize::from(!paga));
    }
}

/// Pasadas las 1.500 del día se cobra el 25 %; el día cambia a las 6 de la mañana.
#[test]
fn tope_del_dia() {
    let mut s = Srv::nuevo();
    let hora = Arc::new(AtomicU32::new(23));
    let h = hora.clone();
    // Una hora corrida desde el 24/12: 23 = las 23 h; 29 = las 5 h del 25; 30 = las 6 h.
    s.w.clock = Box::new(move || {
        let n = h.load(Ordering::SeqCst);
        vb6compat::time::VbDateTime { year: 2026, month: 12, day: 24 + n / 24, hour: n % 24, ..Default::default() }
    });
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let pjs: Vec<i32> = ["Betito", "Carlita", "Danito", "Elenita"].iter().map(|n| s.pj(n, class::MAGO).0).collect();
    s.al_coliseo(ca);
    for c in &pjs {
        s.al_coliseo(*c);
    }
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.matar(ca, pjs[0]);
    assert_eq!(s.oro(ua), 25);
    s.jugador("Anita").monedas_dia = 1500;
    s.jugador("Anita").racha = 5;
    s.matar(ca, pjs[1]);
    assert_eq!(s.oro(ua), 28, "el 25 % de 10");
    hora.store(29, Ordering::SeqCst);
    s.matar(ca, pjs[2]);
    assert_eq!(s.oro(ua), 31, "a las 5 sigue siendo el mismo día");
    hora.store(30, Ordering::SeqCst);
    s.jugador("Anita").racha = 10;
    let l = s.matar(ca, pjs[3]);
    assert_eq!(s.oro(ua), 56, "día nuevo: entero y con primera sangre: {l:?}");
}

/// El veneno de otro jugador es una muerte suya.
#[test]
fn muerte_por_veneno() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let t = s.ms.load(Ordering::SeqCst);
    let j = s.jugador("Betito");
    j.danos = vec![ao_game::battle::Dano { quien: "ANITA".into(), cuanto: 40, cuando: t }];
    j.vida.peleo = true;
    s.w.users[ub as usize].stats.min_hp = 1;
    s.w.users[ub as usize].flags.envenenado = 1;
    for _ in 0..5000 {
        if s.w.users[ub as usize].flags.muerto == 0 {
            s.w.efecto_veneno(ub).unwrap();
        }
    }
    assert_eq!(s.w.users[ub as usize].flags.muerto, 1);
    assert_eq!(s.oro(ua), 25);
    let _ = (ca, cb);
}

// ------------------------------------------------------------------ 2.1 estadísticas

impl Srv {
    /// Reloj de la prueba: horas desde el lunes 21/12/2026 a las 0. Devuelve la perilla.
    fn reloj(&mut self, hora: u32) -> Arc<AtomicU32> {
        let h = Arc::new(AtomicU32::new(hora));
        let t = h.clone();
        self.w.clock = Box::new(move || {
            vb6compat::time::VbDateTime::from_unix(20_808 * 86_400 + t.load(Ordering::SeqCst) as i64 * 3600, 0)
        });
        h
    }

    /// Un dato del personaje por día, semana, temporada y total, leído del charfile.
    fn guardado(&self, nombre: &str, clave: &str) -> [String; 4] {
        let f = vb6compat::ini::ProfileFile::load(&self.save.join(format!("Charfile/{}.chr", nombre.to_uppercase())));
        ["BATTLE_DIA", "BATTLE_SEMANA", "BATTLE_T1", "BATTLE"].map(|s| f.get(s, clave))
    }
}

/// Total, temporada, semana y día: cada cosa suma en los cuatro, el día y la semana empiezan de
/// cero a su hora y todo se guarda con el personaje.
#[test]
fn estadisticas_por_periodo() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12); // lunes al mediodía
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.segundos(10);
    s.matar_y_volver(ca, cb);
    let gano = s.oro(ua);
    hora.store(24 + 12, Ordering::SeqCst); // martes
    s.matar_y_volver(ca, cb);
    let gana2 = s.oro(ua) - gano;
    s.segundos(12);
    let hoy = s.w.battle_fechas();
    let j = s.jugador("Anita");
    let ve = |j: &ao_game::battle::Jugador, d: Dato| Periodo::TODOS.map(|p| j.registro.de(p, hoy).map_or(0, |n| n[d]));
    assert_eq!(ve(j, Dato::Muertes), [1, 2, 2, 2]);
    assert_eq!(ve(j, Dato::RachaMax), [2, 2, 2, 2]);
    assert_eq!(ve(j, Dato::PrimerasSangres), [1, 2, 2, 2]);
    assert_eq!(ve(j, Dato::Ganadas), [gana2 as i64, (gano + gana2) as i64, (gano + gana2) as i64, (gano + gana2) as i64]);
    assert_eq!(ve(j, Dato::DanoHecho), [1, 2, 2, 2], "sólo la vida que de verdad le sacó");
    let pelea = ve(j, Dato::SegPelea);
    assert!(pelea[0] >= 12 && pelea[3] >= 22 && ve(j, Dato::SegConectado)[3] >= pelea[3], "{pelea:?}");
    assert_eq!(j.registro.total.clases[&class::MAGO], [2, 0]);
    let b = s.jugador("Betito");
    assert_eq!(ve(b, Dato::Recibidas), [1, 2, 2, 2]);
    assert_eq!(b.registro.total.clases[&class::GUERRERO], [0, 2]);

    // Se guarda en las cuatro secciones y se vuelve a leer con el proceso reiniciado.
    s.salir(ca);
    assert_eq!(s.guardado("Anita", "Muertes"), ["1", "2", "2", "2"]);
    s.w.battle.as_mut().unwrap().jugadores.clear();
    hora.store(24 * 7 + 7, Ordering::SeqCst); // el lunes siguiente, pasadas las 6
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ctaanita", "clave");
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaanita".into() });
    let hoy = s.w.battle_fechas();
    let ve = |j: &ao_game::battle::Jugador, d: Dato| Periodo::TODOS.map(|p| j.registro.de(p, hoy).map_or(0, |n| n[d]));
    assert_eq!(ve(s.jugador("Anita"), Dato::Muertes), [0, 0, 2, 2]);
}

// ------------------------------------------------------------------ 2.2 ranking

/// La única tabla del ranking que llegó: `(tabla, período, clase, mínimo, filas, propia)`.
type Ranking = (u8, u8, u8, i16, Vec<FilaRanking>, Option<FilaRanking>);
fn ranking(l: &Leido) -> Ranking {
    let v: Vec<Ranking> = l
        .extra
        .iter()
        .filter_map(|p| match p {
            PaqueteExtra::BattleRanking { tabla, periodo, clase, minimo, filas, propia, .. } => {
                Some((*tabla, *periodo, *clase, *minimo, filas.clone(), propia.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(v.len(), 1, "{l:?}");
    v.into_iter().next().unwrap()
}

fn puestos(f: &[FilaRanking]) -> Vec<(u16, &str, i32)> {
    f.iter().map(|f| (f.puesto, f.nombre.as_str(), f.valor)).collect()
}

/// El ranking cambia con cada muerte, se filtra por clase y por período, muestra la fila propia
/// aunque no entre, y al reiniciar el proceso se arma con los personajes guardados.
#[test]
fn ranking_en_el_juego() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12);
    let (ca, _) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    let (cc, uc) = s.pj("Carlita", class::MAGO);
    for c in [ca, cb, cc] {
        s.al_coliseo(c);
    }
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let r = ranking(&s.comando(cc, "RANKING"));
    assert_eq!((r.0, r.1, r.2, r.4.len()), (0, 0, 0, 0), "todavía no mató nadie");
    let propia = r.5.unwrap();
    assert_eq!((propia.puesto, propia.nombre.as_str(), propia.clase), (0, "Carlita", class::MAGO));

    s.matar_y_volver(ca, cb);
    s.matar_y_volver(ca, cc);
    s.matar_y_volver(cb, cc);
    let r = ranking(&s.comando(cc, "RANKING MUERTES DIA"));
    assert_eq!(puestos(&r.4), vec![(1, "Anita", 2), (2, "Betito", 1)]);
    assert_eq!((r.4[1].recibidas, r.4[1].kd()), (1, 100));
    assert_eq!(r.5.as_ref().map(|f| (f.puesto, f.recibidas)), Some((0, 2)));
    let r = ranking(&s.comando(cb, "ranking mago"));
    assert_eq!((r.2, puestos(&r.4)), (class::MAGO, vec![(1, "Betito", 1)]));
    assert_eq!(r.5.unwrap().puesto, 1);

    // K/D: con el mínimo de 50 no entra nadie; con 1, sí.
    let r = ranking(&s.comando(ca, "RANKING KD"));
    assert_eq!((r.1, r.3, r.4.len()), (Periodo::Semana as u8, 50, 0));
    assert_eq!(r.5.map(|f| (f.puesto, f.valor)), Some((0, 200)), "la propia se ve igual");
    let mut d = (*s.w.battle.as_ref().unwrap().datos).clone();
    d.minimo_kd = 1;
    s.w.battle.as_mut().unwrap().datos = Arc::new(d);
    let r = ranking(&s.comando(ca, "RANKING KD TEMPORADA"));
    assert_eq!(puestos(&r.4), vec![(1, "Anita", 200), (2, "Betito", 100)]);
    let r = ranking(&s.comando(ca, "RANKING MONEDAS"));
    assert_eq!(r.4[0].nombre, "Anita");

    // Un GM no aparece, y a él no le va fila propia.
    s.w.users[uc as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.segundos(1);
    s.jugador("Carlita").registro.total.sumar(Dato::Muertes, 99);
    let r = ranking(&s.comando(cc, "RANKING TOTAL"));
    assert_eq!((r.4.len(), r.5), (2, None));

    // El cronista de la base muestra lo mismo.
    s.salir(cb);
    s.salir(cc);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.comando(ca, "BASE");
    let r = ranking(&s.hablar(ca, 9009));
    assert_eq!(puestos(&r.4), vec![(1, "Anita", 2), (2, "Betito", 1)]);
    // /INFO, de uno que no está conectado y de uno que no existe.
    let l = s.enviar(ca, &ClientPacket::RequestCharInfo { target_name: "betito".into() });
    assert!(l.dice("Betito: Mago Humano, poder de equipo 0,00."), "{l:?}");
    assert!(l.dice("Temporada 1: mató 1, murió 1, asistencias 0. K/D 1,00"), "{l:?}");
    assert!(l.dice("A quiénes mató más: Mago 1. Quiénes lo mataron más: Guerrero 1."), "{l:?}");
    let l = s.enviar(ca, &ClientPacket::RequestCharInfo { target_name: "nadie".into() });
    assert!(l.dice("No hay ningún personaje de batalla con ese nombre"));

    // Proceso nuevo con la misma carpeta: el ranking está antes de que entre nadie. Al día
    // siguiente el del día está vacío y el de la semana no.
    s.salir(ca);
    let save = s.save.clone();
    let m = format!("{:?}", s.mundo);
    let mut w = ao_server::build_world(&config("battle.toml", &save, &[("mundo", &m)])).unwrap();
    let b = w.battle.as_mut().unwrap();
    let hoy = s.w.battle_fechas();
    assert_eq!(puestos(&b.tabla(hoy, Tabla::Muertes, Periodo::Dia, 0))[..2], [(1, "Anita", 2), (2, "Betito", 1)]);
    hora.store(36, Ordering::SeqCst);
    let man = s.w.battle_fechas();
    assert!(b.tabla(man, Tabla::Muertes, Periodo::Dia, 0).is_empty());
    assert_eq!(b.tabla(man, Tabla::Muertes, Periodo::Semana, 0).len(), 2);

    // Borrar el personaje lo saca del ranking.
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "ctabetito", "clave");
    s.comando(c, "BORRARPJ Betito|clave");
    assert_eq!(puestos(&s.w.battle.as_ref().unwrap().tabla(man, Tabla::Muertes, Periodo::Semana, 0)), vec![(1, "Anita", 2)]);
}

/// Un cliente de la fase 1 (saludo 15) no tiene la ventana: le va por consola.
#[test]
fn ranking_con_un_cliente_de_antes() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.matar(ca, cb);
    s.w.users[ua as usize].cliente_nuevo_version = 15;
    let l = s.comando(ca, "RANKING");
    assert!(l.extra.is_empty(), "{l:?}");
    assert!(l.dice("Más muertes (Hoy): 1. Anita 1."), "{l:?}");
}

// ------------------------------------------------------------------ integración por la red

/// Un cliente nuevo de mentira, con un socket de verdad.
struct ClienteRed {
    s: tokio::net::TcpStream,
    pendiente: Vec<u8>,
    l: Leido,
}

impl ClienteRed {
    /// Se conecta, entra a la cuenta del mundo y crea su personaje de batalla.
    async fn nuevo(dir: std::net::SocketAddr, cuenta: &str, pj: &str, clase: u8) -> Self {
        let s = ao_server::net::connect(dir).await.unwrap();
        let mut c = ClienteRed { s, pendiente: Vec::new(), l: Leido::default() };
        c.bytes(&ao_protocol::hola_cliente_nuevo()).await;
        c.hasta("ModoBattle", |l| l.extra.contains(&PaqueteExtra::ModoBattle)).await;
        c.enviar(ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "clave".into() }).await;
        c.hasta("el panel de la cuenta", |l| l.p.contains(&ServerPacket::ShowAccount)).await;
        assert!(c.l.personajes().is_empty());
        c.enviar(ClientPacket::LoginNewChar {
            user_name: pj.into(),
            account: cuenta.into(),
            race: race::HUMANO,
            gender: 1,
            class: clase,
            skills: [0; 27],
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            carisma: 18,
            constitucion: 18,
            inteligencia: 18,
            cabeza: 1,
        })
        .await;
        c.hasta("entrar al juego", |l| l.p.contains(&ServerPacket::Logged)).await;
        c.hasta("la base", |l| l.dice("Estás en la base del Battle")).await;
        c.enviar(ClientPacket::CombatModeToggle).await;
        c
    }

    async fn bytes(&mut self, b: &[u8]) {
        use tokio::io::AsyncWriteExt;
        self.s.write_all(b).await.unwrap();
    }

    async fn enviar(&mut self, p: ClientPacket) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.bytes(q.as_slice()).await;
    }

    async fn comando(&mut self, texto: &str) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        PaqueteExtraCliente::Comando { texto: texto.into() }.encode(&mut q).unwrap();
        self.bytes(q.as_slice()).await;
    }

    /// Lee lo que haya en `ms` milisegundos.
    async fn leer(&mut self, ms: u64) {
        use tokio::io::AsyncReadExt;
        let mut buf = [0u8; 16384];
        let espera = std::time::Duration::from_millis(ms);
        if let Ok(r) = tokio::time::timeout(espera, self.s.read(&mut buf)).await {
            let n = r.unwrap();
            assert!(n > 0, "el servidor cortó: {:?}", self.l);
            self.pendiente.extend_from_slice(&buf[..n]);
        }
        loop {
            match ao_protocol::decode_server(&self.pendiente) {
                DecodedServer::Packet(p, n) => {
                    self.l.p.push(p);
                    self.pendiente.drain(..n);
                }
                DecodedServer::Extra(p, n) => {
                    self.l.extra.push(p);
                    self.pendiente.drain(..n);
                }
                DecodedServer::Incomplete => return,
                otro => panic!("{otro:?}"),
            }
        }
    }

    async fn hasta(&mut self, que: &str, f: impl Fn(&Leido) -> bool) {
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while !f(&self.l) {
            assert!(std::time::Instant::now() < fin, "esperando {que}: {:?} {:?}", self.l.extra, self.l.textos());
            self.leer(100).await;
        }
    }

    /// Le pega al que tiene adelante hasta que el servidor avisa que lo mató.
    async fn pelear(&mut self, otro: &mut ClienteRed, mira: u8) {
        self.enviar(ClientPacket::ChangeHeading { heading: mira }).await;
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(60);
        while !self.l.extra.iter().any(|p| matches!(p, PaqueteExtra::BattleAviso { .. })) {
            assert!(std::time::Instant::now() < fin, "no lo mató: {:?}", self.l.textos());
            self.enviar(ClientPacket::Attack).await;
            self.leer(120).await;
            otro.leer(1).await;
        }
    }
}

/// Dos clientes por la red: entran con sus cuentas del mundo, crean su personaje, van al Coliseo
/// y se matan uno al otro. El muerto vuelve a la base y el que mata cobra.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dos_clientes_se_matan_en_el_coliseo() {
    use ao_server::net;
    let mut s = Srv::con(&[("un_personaje_por_ip", "false"), ("misma_ip_cuenta", "false"), ("limite_conexiones_ip", "false")]);
    s.cuenta("ana", "clave");
    s.cuenta("beto", "clave");
    {
        // Dos puntos de aparición pegados, para que no tengan que buscarse, y golpes más seguidos.
        let b = s.w.battle.as_mut().unwrap();
        let mut d = (*b.datos).clone();
        d.coliseo.puntos = vec![(50, 40), (50, 41)];
        b.datos = Arc::new(d);
        s.w.data.server_ini.intervalos.intervalo_user_puede_atacar = 100;
        s.w.ticks = Box::new({
            let t0 = std::time::Instant::now();
            move || t0.elapsed().as_millis() as u32
        });
    }
    let (base, coliseo) = s.mapas();
    let save = s.save.clone();
    let vacio = World::new(ao_data::paths::DataPaths::new(&save, &save), Default::default(), Default::default());
    let mundo = std::mem::replace(&mut s.w, vacio);
    let escucha = net::bind("127.0.0.1:0").await.unwrap();
    let h = net::start(mundo, escucha, net::Timers::default()).unwrap();
    let mut a = ClienteRed::nuevo(h.local_addr, "ana", "Anita", class::GUERRERO).await;
    let mut b = ClienteRed::nuevo(h.local_addr, "beto", "Betito", class::ASESINO).await;
    let mapa = |l: &Leido| {
        l.p.iter().rev().find_map(|p| match p {
            ServerPacket::ChangeMap { map, .. } => Some(*map),
            _ => None,
        })
    };
    // El primero cae en cualquiera de los dos puntos y el segundo en el otro.
    a.comando("BATALLA").await;
    a.hasta("el Coliseo", |l| l.dice("Entraste al Coliseo")).await;
    b.comando("BATALLA").await;
    b.hasta("el Coliseo", |l| l.dice("Entraste al Coliseo")).await;
    assert_eq!((mapa(&a.l), mapa(&b.l)), (Some(coliseo), Some(coliseo)));
    let mut y = [0u8; 2];
    for (i, c) in [&mut a, &mut b].into_iter().enumerate() {
        c.l = Leido::default();
        c.enviar(ClientPacket::RequestPositionUpdate).await;
        c.hasta("la posición", |l| l.p.iter().any(|p| matches!(p, ServerPacket::PosUpdate { .. }))).await;
        for p in &c.l.p {
            if let ServerPacket::PosUpdate { y: v, .. } = p {
                y[i] = *v;
            }
        }
    }
    assert_eq!(y[0].abs_diff(y[1]), 1, "{y:?}");
    // 1 = norte, 3 = sur.
    let (mira_a, mira_b) = if y[0] > y[1] { (1, 3) } else { (3, 1) };

    tokio::time::sleep(std::time::Duration::from_secs(3)).await;
    // Betito también pelea: matar al que ni se defiende no paga.
    b.enviar(ClientPacket::ChangeHeading { heading: mira_b }).await;
    b.enviar(ClientPacket::Attack).await;
    b.leer(300).await;
    a.pelear(&mut b, mira_a).await;
    let aviso = |ase: &str, vic: &str, monedas: i32, motivo: &str| PaqueteExtra::BattleAviso {
        asesino: ase.into(),
        victima: vic.into(),
        monedas,
        motivo: motivo.into(),
    };
    // 5 de base, porque es un personaje nuevo (la mitad si murió antes de los 15 segundos), y 15 de
    // primera sangre.
    b.hasta("la muerte", |l| {
        l.dice("Anita te mató")
            && [18, 20].iter().any(|n| l.extra.contains(&aviso("Anita", "Betito", *n, "primera sangre")))
    })
    .await;
    a.hasta("la barra", |l| {
        l.extra.iter().any(|p| matches!(p, PaqueteExtra::BattleBarra { racha: 1, muertes: 1, monedas, .. } if *monedas > 15))
    })
    .await;
    b.l = Leido::default();
    b.hasta("volver a la base", |l| mapa(l) == Some(base)).await;

    // La revancha: vuelve al Coliseo, al lado de Anita, y la mata.
    b.l = Leido::default();
    b.comando("BATALLA").await;
    b.hasta("el Coliseo", |l| l.dice("Entraste al Coliseo")).await;
    a.l = Leido::default();
    b.pelear(&mut a, mira_b).await;
    // 5 y 5 de venganza (o la mitad de la base si Anita entró hace menos de 15 segundos).
    let vengado = |l: &Leido| [8, 10].iter().any(|n| l.extra.contains(&aviso("Betito", "Anita", *n, "venganza")));
    b.hasta("la venganza", vengado).await;
    a.hasta("la venganza", vengado).await;
    a.l = Leido::default();
    a.hasta("volver a la base", |l| mapa(l) == Some(base)).await;
    // Al apagar se guardan los personajes, con sus monedas.
    h.shutdown().await;
    let chr = |n: &str| vb6compat::ini::ProfileFile::load(&save.join("Charfile").join(n));
    assert!(["8", "10"].contains(&chr("BETITO.chr").get("STATS", "GLD").as_str()));
    assert!(["18", "20"].contains(&chr("ANITA.chr").get("STATS", "GLD").as_str()));
    assert_eq!(chr("ANITA.chr").get("BATTLE", "Recibidas"), "1");
    let csv = std::fs::read(save.join("logs/Battle-Muertes.csv")).unwrap();
    assert_eq!(vb6compat::encoding::decode_text_file(&csv).lines().count(), 3, "la cabecera y dos muertes");
}

// ------------------------------------------------------------------ 2.6 novatos y cabeza con precio

impl Srv {
    /// Le da a `ui` la pieza de más escalón que le sirva: `sub` 0 = cuerpo, `None` = arma.
    fn dar_sacro(&mut self, ui: i16, sub: Option<u8>) -> i16 {
        use ao_data::consts::obj_type as ot;
        let datos = self.w.battle.as_ref().unwrap().datos.clone();
        let o = datos
            .precios
            .keys()
            .copied()
            .filter(|o| {
                let d = self.w.obj(*o).unwrap();
                let va = match sub {
                    Some(t) => d.obj_type == ot::OT_ARMADURA && d.sub_tipo == t && self.w.check_raza_usa_ropa(ui, *o),
                    None => d.obj_type == ot::OT_WEAPON && d.proyectil == 0 && d.dos_manos == 0,
                };
                va && self.w.clase_puede_usar_item(ui, *o)
            })
            .max_by_key(|o| self.w.obj(*o).unwrap().min_elv)
            .expect("hay una pieza que le sirve");
        assert!(self.w.meter_item_en_inventario(ui, ao_data::maps::ObjSlot { obj_index: o, amount: 1 }));
        o
    }

    fn equipar(&mut self, conn: i32, obj: i16) -> Leido {
        let ui = self.ui(conn);
        let i = self.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == obj).unwrap();
        self.ms.fetch_add(2000, Ordering::SeqCst);
        self.enviar(conn, &ClientPacket::EquipItem { item_slot: i as u8 + 1 })
    }
}

/// El Coliseo de novatos: se entra con 1,50 o menos de poder de equipo, adentro no deja pasarse,
/// y lo demás (monedas, muerte, volver) es igual que en el otro.
#[test]
fn coliseo_de_novatos() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    let (base, coliseo) = s.mapas();
    let novatos = s.w.battle.as_ref().unwrap().datos.novatos.mapa;
    let (cuerpo, arma) = (s.dar_sacro(ua, Some(0)), s.dar_sacro(ua, None));
    s.equipar(ca, cuerpo);
    assert_eq!(s.w.battle_poder(ua), 1.0);

    let l = s.comando(ca, "BATALLA NOVATOS");
    assert!(l.dice("Entraste al Coliseo de novatos: todos contra todos. No hay nadie más"), "{l:?}");
    assert_eq!(s.w.users[ua as usize].pos.map, novatos);
    assert!(s.comando(ca, "BATALLA").dice("Ya estás en el Coliseo"));
    // Adentro no se puede pasar del tope, ni con doble clic ni arrastrando a la ranura.
    let l = s.equipar(ca, arma);
    assert!(l.dice("Con eso pasarías de 1,50 de poder de equipo"), "{l:?}");
    assert_ne!(s.w.users[ua as usize].invent.weapon_eqp_obj_index, arma);
    assert_eq!(s.w.battle_poder(ua), 1.0);

    // Otro aparece lejos y entra con el guía; se matan y paga como siempre.
    let l = s.hablar(cb, 9010);
    assert!(l.dice("Hay otro jugador peleando"), "{l:?}");
    let (pa, pb) = (s.w.users[ua as usize].pos, s.w.users[ub as usize].pos);
    assert_eq!(pb.map, novatos);
    assert!((pa.x - pb.x).abs().max((pa.y - pb.y).abs()) >= 25, "{pa:?} {pb:?}");
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.w.users[ua as usize].flags.modo_combate = true;
    s.matar(ca, cb);
    // 10 × 0,9 (un punto de equipo a favor) y la primera sangre.
    assert_eq!(s.oro(ua), 9 + 15);
    let csv = s.registro("Battle-Muertes.csv");
    let c: Vec<&str> = csv[1].split(';').collect();
    assert_eq!((c[9], c[10]), (novatos.to_string().as_str(), "novatos"));
    s.segundos(6);
    assert_eq!((s.w.users[ub as usize].pos.map, s.w.users[ub as usize].flags.muerto), (base, 0));

    // En la base se pone lo que quiera, pero así ya no entra: 2,00.
    s.segundos(11);
    s.comando(ca, "BASE");
    s.equipar(ca, arma);
    assert_eq!(s.w.users[ua as usize].invent.weapon_eqp_obj_index, arma);
    let pe = s.w.battle_poder(ua);
    assert!(pe > 1.5, "{pe}");
    for _ in 0..2 {
        let l = s.hablar(ca, 9010);
        assert!(l.dice(&format!("Tenés {} de poder de equipo", ao_protocol::battle::centesimas((pe * 100.0).round() as i32))), "{l:?}");
        assert_eq!(s.w.users[ua as usize].pos.map, base);
    }
    s.al_coliseo(ca);
    assert_eq!(s.w.users[ua as usize].pos.map, coliseo);
}

/// D-567: el que entra solo se entera de que no hay nadie y de cuándo llega alguien, y siempre puede volver.
#[test]
fn cuantos_hay_en_la_arena() {
    let otros = |l: &Leido| -> Vec<i16> {
        l.extra.iter().filter_map(|p| if let PaqueteExtra::BattleArena { otros } = p { Some(*otros) } else { None }).collect()
    };
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    let (base, _) = s.mapas();
    let l = s.hablar(ca, 9010);
    assert!(l.dice("No hay nadie más"), "{l:?}");
    assert_eq!(otros(&l), [0]);
    // Se dice una sola vez, mientras no cambie.
    s.segundos(3);
    assert!(otros(&s.leer(ca)).is_empty());
    assert_eq!(otros(&s.hablar(cb, 9010)), [1]);
    s.segundos(1);
    assert_eq!(otros(&s.leer(ca)), [1]);
    // Muerto no cuenta, y el que vuelve a la base deja de estar en la arena.
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.w.users[ua as usize].flags.modo_combate = true;
    s.matar(ca, cb);
    s.segundos(1);
    assert_eq!(otros(&s.leer(ca)).last(), Some(&0));
    s.segundos(6);
    assert_eq!((s.w.users[ub as usize].pos.map, otros(&s.leer(cb)).last()), (base, Some(&-1)));
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    assert_eq!(otros(&s.comando(ca, "BASE")), [-1]);
    assert_eq!(s.w.users[ua as usize].pos.map, base);
}

/// Con 10 muertes seguidas la cabeza tiene precio: se avisa, se ve sobre el personaje (también el
/// que llega después) y el que lo mata lo cobra.
#[test]
fn cabeza_con_precio() {
    let marcas = |l: &Leido| -> Vec<(i16, i16)> {
        l.extra
            .iter()
            .filter_map(|p| match p {
                PaqueteExtra::BattleMarca { char_index, monedas } => Some((*char_index, *monedas)),
                _ => None,
            })
            .collect()
    };
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    let (cc, uc) = s.pj("Carlito", class::GUERRERO);
    for c in [ca, cb] {
        s.al_coliseo(c);
    }
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.jugador("Anita").racha = 8;
    let l = s.matar_y_volver(ca, cb);
    assert!(marcas(&l).is_empty(), "con 9 todavía no: {l:?}");
    let l = s.matar(ca, cb);
    let yo = s.w.users[ua as usize].ch.char_index;
    assert_eq!(marcas(&l), [(yo, 20)]);
    assert!(l.dice("Anita lleva 10 muertes seguidas y su cabeza tiene precio: el que lo mate cobra 20 monedas más"), "{l:?}");
    s.segundos(6);

    // El que llega después la ve; un cliente de la versión anterior no recibe el paquete.
    let l = s.hablar(cc, 9008);
    assert!(marcas(&l).is_empty(), "aparece lejos");
    let p = s.w.users[ua as usize].pos;
    for (version, ve) in [(16, false), (17, true)] {
        s.w.warp_user_char(uc, p.map, 20, 20, false).unwrap();
        s.leer(cc);
        s.w.users[uc as usize].cliente_nuevo_version = version;
        s.w.warp_user_char(uc, p.map, p.x, p.y + 1, false).unwrap();
        let l = s.leer(cc);
        assert!(l.p.iter().any(|p| matches!(p, ServerPacket::CharacterCreate { char_index, .. } if *char_index == yo)), "{l:?}");
        assert_eq!(marcas(&l), if ve { vec![(yo, 20)] } else { vec![] });
    }
    // La mata Carlito: 10 + 20, sin marca, y le cuenta la cabeza.
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.w.users[uc as usize].flags.modo_combate = true;
    let antes = s.oro(uc);
    let l = s.matar(cc, ca);
    assert_eq!(s.oro(uc) - antes, 30, "{l:?}");
    assert!(l.dice("cabeza con precio, racha de 10"));
    assert!(l.dice("Carlito cobró la cabeza de Anita, que llevaba 10 muertes seguidas"));
    assert_eq!(marcas(&l), [(yo, 0)]);
    assert_eq!((s.jugador("Carlito").total(Dato::Cabezas), s.jugador("Carlito").total(Dato::RachasCortadas)), (1, 1));
    assert_eq!(s.w.battle_precio(ua), 0);
    let _ = ub;
}

// ------------------------------------------------------------------ 2.4 abuso

/// Matar al que se deja no paga: el que está quieto hace un minuto y el que murió sin haber peleado
/// ni haberse curado. Cuenta para las estadísticas, no suma a la racha y queda anotado.
#[test]
fn victima_pasiva() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    let entra = |s: &mut Srv| {
        s.al_coliseo(cb);
        s.ms.fetch_add(20_000, Ordering::SeqCst);
    };
    entra(&mut s);
    // Se mueve, pero no pelea.
    s.enviar(cb, &ClientPacket::Walk { heading: 1 });
    let l = s.matar_a(ca, cb, false);
    assert!(l.dice("Mataste a Betito: sin monedas (víctima pasiva)"), "{l:?}");
    assert_eq!((s.oro(ua), s.jugador("Anita").total(Dato::Muertes), s.jugador("Anita").racha), (0, 1, 0));
    assert_eq!(s.jugador("Betito").total(Dato::Recibidas), 1);
    s.segundos(6);

    // Le pegó a alguien (aunque errara): paga. Con primera sangre, que la anterior no gastó.
    entra(&mut s);
    assert!(s.w.puede_atacar(ub, ua).unwrap());
    s.enviar(cb, &ClientPacket::Walk { heading: 1 });
    s.matar_a(ca, cb, false);
    assert_eq!(s.oro(ua), 5 + 15, "la 2.ª de la misma víctima, la mitad");
    s.segundos(6);
    assert!(!s.jugador("Betito").vida.peleo, "en la vida siguiente empieza de nuevo");

    // Tomó una poción estando herido: también se defendió.
    entra(&mut s);
    s.w.users[ub as usize].stats.min_hp = 100;
    let roja = s.w.users[ub as usize].invent.object.iter().position(|o| o.obj_index == 38).unwrap() as u8 + 1;
    s.enviar(cb, &ClientPacket::UseItem { slot: roja });
    s.enviar(cb, &ClientPacket::Walk { heading: 1 });
    assert!(s.jugador("Betito").vida.curado);
    s.matar_a(ca, cb, false);
    assert_eq!(s.oro(ua), 20 + 3);
    s.segundos(6);

    // Peleó, pero hace más de un minuto que está quieto.
    let mut s2 = Srv::nuevo();
    let (ca, ua) = s2.pj("Anita", class::GUERRERO);
    let (cb, _) = s2.pj("Betito", class::MAGO);
    s2.al_coliseo(ca);
    s2.al_coliseo(cb);
    s2.jugador("Betito").vida.peleo = true;
    s2.ms.fetch_add(61_000, Ordering::SeqCst);
    s2.matar_a(ca, cb, false);
    assert_eq!(s2.oro(ua), 0);
    let l = s2.registro("Battle-Sospechas.log");
    assert!(l.len() == 1 && l[0].contains("Anita mató a Betito, que no se defendió"), "{l:?}");
}

/// Dos que se turnan para morir casi sin defenderse: a la 7.ª en una hora quedan marcados, no
/// cobran entre ellos por el resto del día y se avisa a los GMs. Sobrevive al reinicio.
#[test]
fn intercambio_de_muertes() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12);
    {
        // Puntos con lugar abajo, donde se para el que pega.
        let b = s.w.battle.as_mut().unwrap();
        let mut d = (*b.datos).clone();
        d.coliseo.puntos = vec![(50, 40), (50, 41)];
        b.datos = Arc::new(d);
    }
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::GUERRERO);
    let (cg, ug) = s.pj("Gema", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let mut dichos = Vec::new();
    for i in 0..7 {
        let (mata, muere) = if i % 2 == 0 { (ca, cb) } else { (cb, ca) };
        let l = s.matar(mata, muere);
        dichos.push(l.dice("sin monedas (intercambio de muertes)"));
        s.segundos(6);
        s.al_coliseo(muere);
        s.ms.fetch_add(20_000, Ordering::SeqCst);
    }
    assert_eq!(dichos, [false, false, false, false, false, false, true]);
    let l = s.registro("Battle-Sospechas.log");
    assert!(l.len() == 1 && l[0].contains("Anita y Betito se mataron 7 veces por turnos"), "{l:?}");
    let _ = (cg, hora.load(Ordering::SeqCst));

    // Con otro sigue cobrando.
    let (cc, _) = s.pj("Carlita", class::MAGO);
    s.al_coliseo(cc);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let antes = s.oro(ua);
    s.matar(ca, cc);
    assert!(s.oro(ua) > antes);

    // Se reinicia el proceso: siguen marcados hoy y se acuerda de a quiénes mató. Mañana ya no.
    s.salir(ca);
    let previas = s.jugador("Anita").victimas.len();
    assert_eq!(previas, 5, "4 a Betito y 1 a Carlita");
    s.w.battle.as_mut().unwrap().jugadores.remove("ANITA");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ctaanita", "clave");
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaanita".into() });
    assert_eq!(s.jugador("Anita").victimas.len(), previas);
    s.al_coliseo(c);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    assert!(s.matar(c, cb).dice("intercambio de muertes"));
    s.segundos(6);
    s.al_coliseo(cb);
    hora.store(36, Ordering::SeqCst);
    s.ms.fetch_add(3_600_000, Ordering::SeqCst);
    assert!(!s.matar(c, cb).dice("sin monedas"), "al otro día vuelve a pagar");
}

/// Las primeras dos horas de un personaje, matarlo paga la mitad.
#[test]
fn personaje_nuevo() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.jugador("Betito").registro.total = Default::default();
    s.jugador("Betito").registro.total.sumar(Dato::SegConectado, 2 * 3600 - 60);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    let l = s.matar_y_volver(ca, cb);
    assert!(l.dice("Mataste a Betito: 20 monedas (personaje nuevo, primera sangre)"), "{l:?}");
    s.segundos(60);
    s.ms.fetch_add(31 * 60_000, Ordering::SeqCst);
    let antes = s.oro(ua);
    s.matar(ca, cb);
    assert_eq!(s.oro(ua) - antes, 10, "ya cumplió las dos horas");
}

/// Tres minutos sin hacer nada en un mapa de pelea y vuelve a la base; en la base no pasa nada.
#[test]
fn ausente() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (base, coliseo) = s.mapas();
    let donde = |s: &Srv| s.w.users[ua as usize].pos.map;
    for vez in 1..=3 {
        s.al_coliseo(ca);
        s.segundos(170);
        // Lo que manda el cliente solo no cuenta; hacer algo, sí.
        s.enviar(ca, &ClientPacket::Ping);
        s.enviar(ca, &ClientPacket::ChangeHeading { heading: 2 });
        s.segundos(179);
        s.enviar(ca, &ClientPacket::Ping);
        assert_eq!(donde(&s), coliseo);
        for _ in 0..3 {
            s.ms.fetch_add(1000, Ordering::SeqCst);
            s.w.pasar_segundo();
        }
        assert_eq!(donde(&s), base, "vez {vez}");
        assert!(s.leer(ca).dice("Estuviste un rato sin hacer nada y volviste a la base"));
        assert_eq!(s.registro("Battle-Sospechas.log").len(), usize::from(vez == 3));
    }
    s.segundos(400);
    assert_eq!(donde(&s), base);
    assert!(!s.leer(ca).dice("sin hacer nada"));
}

/// Con la conexión en `ip_sin_control`, dos personajes de ahí entran a la vez y se pagan; la
/// misma cuenta sigue sin poder.
#[test]
fn conexion_sin_control() {
    let mut s = Srv::con(&[("ip_sin_control", r#"["10.0.0.9"]"#)]);
    let mut entrar = |cuenta: &str, nombre: &str, ip: &str| {
        s.cuenta(cuenta, "clave");
        let c = s.cliente(ip);
        s.entrar_cuenta(c, cuenta, "clave");
        (c, s.crear(c, nombre, cuenta, class::GUERRERO, race::HUMANO, 1).p.contains(&ServerPacket::Logged))
    };
    let ((ca, a), (cb, b)) = (entrar("ana", "Anita", "10.0.0.9"), entrar("beto", "Betito", "10.0.0.9"));
    assert!(a && b);
    assert!(entrar("carla", "Carlita", "10.0.0.8").1);
    assert!(!entrar("dani", "Danito", "10.0.0.8").1, "a las demás conexiones se las controla");
    let ua = s.ui(ca);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.matar(ca, cb);
    assert!(s.oro(ua) > 0);
}

// ------------------------------------------------------------------ 2.5 moderación

/// Un pedido del panel de `/MOD`: tema, título y filas.
fn panel(l: &Leido) -> (u8, String, Vec<Vec<String>>) {
    l.extra
        .iter()
        .find_map(|p| match p {
            PaqueteExtra::BattleGm { tema, titulo, filas } => Some((*tema, titulo.clone(), filas.clone())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("sin BattleGm: {l:?}"))
}

/// Un GM investiga y congela a un abusador con `/BATTLE`, y todo queda anotado.
#[test]
fn un_gm_congela_a_un_abusador() {
    use ao_data::consts::player_type as pt;
    use ao_protocol::battle::tema_gm;
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    let (cg, ug) = s.pj("Gema", class::GUERRERO);
    let (base, coliseo) = s.mapas();
    // Un jugador no puede, ni sabe que existe.
    for t in ["BATTLE INFO Betito", "BATTLE PANEL MONEDAS Anita 500 porque sí"] {
        let l = s.comando(ca, t);
        assert!(l.dice("Eso no está disponible en el Battle.") && l.extra.is_empty(), "{l:?}");
    }
    assert_eq!(s.oro(ua), 0);

    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.matar_y_volver(ca, cb);
    let gano = s.oro(ua);
    assert_eq!(gano, 25);

    // Un consejero mira, pero no toca ni ve la conexión.
    s.w.users[ug as usize].flags.privilegios = pt::CONSEJERO;
    let l = s.comando(cg, "BATTLE INFO anita");
    assert!(l.dice("Monedas: 25 (ganó 25 y gastó 0 en total)") && l.dice("Última hora: mató a BETITO 1"), "{l:?}");
    assert!(!l.dice("Conexión"));
    assert!(s.comando(cg, "BATTLE CONGELAR Anita").dice("Tu rango no alcanza"));
    assert!(s.comando(cg, "BATTLE MONEDAS Anita 500 regalo").dice("Tu rango no alcanza"));
    s.w.users[ug as usize].flags.privilegios = pt::DIOS;
    let (tema, titulo, filas) = panel(&s.comando(cg, "BATTLE PANEL INFO Anita"));
    assert_eq!((tema, titulo.as_str()), (tema_gm::FICHA, "Anita"));
    let v = |k: &str| filas.iter().find(|f| f[0] == k).map(|f| f[1].as_str()).unwrap_or("-");
    assert!(v("Personaje").starts_with("Guerrero Humano, conectado, Coliseo (118-"), "{filas:?}");
    assert!(v("Hoy").starts_with("mató 1, murió 0"), "{filas:?}");
    assert_eq!(v("Conexión"), "10.0.0.1");
    let (tema, _, filas) = panel(&s.comando(cg, "BATTLE PANEL ENTRE betito Anita"));
    assert_eq!((tema, filas.len()), (tema_gm::MUERTES, 1));
    assert_eq!(filas[0][1..4], ["Anita", "Betito", "25"]);

    // Congelada: sigue peleando, pero ni monedas, ni estadísticas, ni ranking, ni racha.
    let l = s.comando(cg, "BATTLE CONGELAR Anita");
    assert!(l.dice("Se congeló a Anita") && !l.dice("disponible"), "{l:?}");
    assert!(s.comando(cg, "BATTLE CONGELAR Anita").dice("El personaje Anita ya estaba congelado"));
    let l = s.matar_y_volver(ca, cb);
    assert!(l.dice("Mataste a Betito: sin monedas (tu personaje está congelado)"), "{l:?}");
    assert!(l.extra.iter().any(|p| matches!(p, PaqueteExtra::BattleAviso { motivo, monedas: 0, .. } if motivo.is_empty())), "{l:?}");
    assert_eq!((s.oro(ua), s.jugador("Anita").total(Dato::Muertes), s.jugador("Anita").racha), (25, 1, 1));
    let hoy = s.w.battle_fechas();
    let en_tabla = |s: &Srv| s.w.battle.as_ref().unwrap().tabla(hoy, Tabla::Muertes, Periodo::Total, 0).iter().any(|f| f.nombre == "Anita");
    assert!(!en_tabla(&s));
    // Sigue congelada aunque salga y se reinicie el proceso, y se la descongela sin estar.
    s.salir(ca);
    s.w.battle.as_mut().unwrap().jugadores.remove("ANITA");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ctaanita", "clave");
    let l = s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaanita".into() });
    assert!(s.jugador("Anita").congelado && l.dice("Un GM congeló tu personaje"), "{l:?}");
    s.salir(c);
    assert!(s.comando(cg, "BATTLE DESCONGELAR Anita").dice("Se descongeló a Anita"));
    assert!(en_tabla(&s));
    assert_eq!(s.guardado("Anita", "Congelado")[3], "0");

    // Monedas a uno que no está y a uno que sí, siempre con motivo.
    assert!(s.comando(cg, "BATTLE MONEDAS Anita 500").dice("El motivo es obligatorio"));
    assert!(s.comando(cg, "BATTLE MONEDAS Anita 100000000 mucho").dice("El motivo es obligatorio"));
    assert!(s.comando(cg, "BATTLE MONEDAS Anita -20 abuso").dice("Anita tiene ahora 5 monedas"));
    let f = vb6compat::ini::ProfileFile::load(&s.save.join("Charfile/ANITA.chr"));
    assert_eq!(f.get("STATS", "GLD"), "5");
    let ub = s.ui(cb);
    assert!(s.comando(cg, "BATTLE MONEDAS Betito 1.500 premio del torneo").dice("Betito tiene ahora 1.500 monedas"));
    assert_eq!(s.oro(ub), 1500);
    // No se saca más de lo que hay, y se dice lo que se sacó.
    assert!(s.comando(cg, "BATTLE MONEDAS Anita -900 abuso").dice("Anita tiene ahora 0 monedas"));
    assert!(s.comando(cg, "BATTLE MONEDAS Anita -900 abuso").dice("No cambió nada: Anita tiene 0 monedas"));
    let m = s.registro("Battle-Monedas.log");
    assert!(m.last().unwrap().ends_with("Anita -5 (quedan 0) GM Gema: abuso"), "{m:?}");
    assert!(m[m.len() - 2].ends_with("Betito +1500 (quedan 1500) GM Gema: premio del torneo"), "{m:?}");

    // Sacarlo de la pelea.
    assert_eq!(s.w.users[ub as usize].pos.map, coliseo);
    assert!(s.comando(cg, "BATTLE SACAR Betito").dice("Betito está en la base"));
    assert_eq!(s.w.users[ub as usize].pos.map, base);
    assert!(s.comando(cg, "BATTLE SACAR Betito").dice("ya está en la base"));
    assert!(s.comando(cg, "BATTLE SACAR Anita").dice("no está conectado"));

    // Borrarle la temporada (la única que hay), también de la semana, el día y el total.
    assert!(s.comando(cg, "BATTLE RESETSTATS Anita 7").dice("La temporada va de 1 a 1"));
    assert!(s.comando(cg, "BATTLE RESETSTATS Anita 1").dice("Se borraron las estadísticas de Anita en la temporada 1"));
    assert_eq!(s.guardado("Anita", "Muertes"), ["0", "0", "0", "0"]);
    assert!(s.jugador("Anita").total(Dato::SegConectado) >= 7200);
    assert!(!en_tabla(&s));

    // Lo que no existe y la ayuda.
    assert!(s.comando(cg, "BATTLE INFO Nadie").dice("No hay ningún personaje de batalla que se llame"));
    assert!(s.comando(cg, "BATTLE").dice("/BATTLE CONGELAR nick"));
    let g = s.registro("Battle-GM.log");
    assert_eq!(g.len(), 7, "{g:?}");
    assert!(g[0].ends_with("Gema congeló a Anita") && g[6].ends_with("Gema le borró las estadísticas de la temporada 1 a Anita"));
}

/// `/DENUNCIAR nick motivo`: tres por hora, avisa a los GMs, queda anotada y se ve en el panel.
#[test]
fn denunciar() {
    use ao_protocol::battle::tema_gm;
    let mut s = Srv::nuevo();
    let (ca, _) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Sir Galad", class::MAGO);
    let (cg, ug) = s.pj("Gema", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let den = |s: &mut Srv, c: i32, t: &str| s.enviar(c, &ClientPacket::Denounce { text: t.into() });
    assert!(den(&mut s, ca, "Nadie hace trampa").dice("No hay ningún personaje con ese nombre"));
    assert!(den(&mut s, ca, "sir galad").dice("Falta el motivo"));
    assert!(den(&mut s, ca, "Anita soy yo").dice("No podés denunciarte"));
    assert!(s.registro("Battle-Denuncias.log").is_empty());
    let l = den(&mut s, ca, "sir galad se deja | matar");
    assert!(l.dice("Tu denuncia contra Sir Galad quedó anotada"), "{l:?}");
    let r = s.registro("Battle-Denuncias.log");
    assert!(r.len() == 1 && r[0].ends_with(" | Anita | Sir Galad | se deja / matar"), "{r:?}");
    // Al GM le llega en el momento.
    for t in ["dos", "tres"] {
        s.w.data(ca, &{
            let mut q = ByteQueue::with_capacity(usize::MAX);
            ClientPacket::Denounce { text: format!("Sir+Galad motivo {t}") }.encode(&mut q).unwrap();
            q.as_slice().to_vec()
        });
        assert!(s.leer(cg).dice(&format!("Battle> Anita denuncia a Sir Galad: motivo {t}")));
    }
    assert!(den(&mut s, ca, "Sir Galad cuatro").dice("Ya hiciste 3 denuncias en la última hora"));
    assert!(den(&mut s, cb, "Anita denuncia porque sí").dice("quedó anotada"), "el tope es de cada uno");
    s.ms.fetch_add(3_600_001, Ordering::SeqCst);
    assert!(den(&mut s, ca, "Sir Galad de nuevo").dice("quedó anotada"));
    let (tema, _, filas) = panel(&s.comando(cg, "BATTLE PANEL DENUNCIAS"));
    assert_eq!((tema, filas.len()), (tema_gm::DENUNCIAS, 5));
    assert_eq!(filas[0][1..], ["Anita", "Sir Galad", "de nuevo"]);
    let (_, _, ficha) = panel(&s.comando(cg, "BATTLE PANEL INFO Sir+Galad"));
    assert_eq!(ficha.iter().filter(|f| f[0] == "Denuncia").count(), 4);
}

/// `/AYUDA` habla del battle y no nombra nada que acá no ande.
#[test]
fn ayuda_del_battle() {
    let mut s = Srv::nuevo();
    let (c, _) = s.pj("Anita", class::GUERRERO);
    let l = s.enviar(c, &ClientPacket::Help);
    assert!(l.dice("/BATALLA te lleva al Coliseo") && l.dice("/DENUNCIAR nick motivo"), "{l:?}");
    let t = l.textos().join("\n");
    for no in ["/FUNDARCLAN", "/QUEST", "/SUBASTA", "/DUELO", "/ENLISTAR", "/TRANSFERIR", "/HOGAR", "/CASAR"] {
        assert!(!t.contains(no), "{no}: {t}");
    }
    // Cada comando que nombra se puede usar.
    for (cmd, p) in [
        ("/CREARPARTY", ClientPacket::PartyCreate),
        ("/ONLINE", ClientPacket::Online),
        ("/GM", ClientPacket::GMRequest),
    ] {
        assert!(t.contains(cmd), "{cmd}");
        assert!(!s.enviar(c, &p).dice("no está disponible"), "{cmd}");
    }
    for cmd in ["RANKING KD SEMANA MAGO", "GLOBAL hola", "AMIGOS", "BATALLA NOVATOS"] {
        assert!(!s.comando(c, cmd).dice("no está disponible"), "{cmd}");
    }
}

// ------------------------------------------------------------------ 1.7 tienda

/// Se compra un Sacro IV con monedas, se lo pone, sube el poder de equipo y se recompra al 25 %.
#[test]
fn comprar_y_recomprar() {
    let mut s = Srv::nuevo();
    let (c, ui) = s.pj("Anita", class::GUERRERO);
    let datos = s.w.battle.as_ref().unwrap().datos.clone();
    assert_eq!(s.w.battle_poder(ui), 0.0);
    // Una armadura de nivel 50 que le sirva a un Guerrero humano.
    let l = s.hablar(c, 9002);
    assert!(l.p.contains(&ServerPacket::CommerceInit), "{l:?}");
    let ofertas: Vec<(u8, i16, f32)> = l
        .p
        .iter()
        .filter_map(|p| match p {
            ServerPacket::ChangeNPCInventorySlot { slot, obj_index, price, .. } if *obj_index > 0 => Some((*slot, *obj_index, *price)),
            _ => None,
        })
        .collect();
    assert_eq!(ofertas.len(), 45);
    for (_, o, precio) in &ofertas {
        assert_eq!(Some(*precio as i32), datos.precio(*o), "el cliente ve el precio en monedas de {o}");
    }
    let (slot, obj, precio) = ofertas
        .iter()
        .copied()
        .find(|(_, o, _)| {
            let d = s.w.obj(*o).unwrap();
            d.min_elv == 50 && s.w.clase_puede_usar_item(ui, *o) && s.w.check_raza_usa_ropa(ui, *o)
        })
        .expect("hay un cuerpo de nivel 50 para el Guerrero");
    let precio = precio as i32;
    assert_eq!(precio, 2800);

    // Sin monedas, no.
    let l = s.enviar(c, &ClientPacket::CommerceBuy { slot, amount: 1 });
    assert!(l.dice("No te alcanzan las monedas"), "{l:?}");
    s.w.users[ui as usize].stats.gld = 3000;
    // Aunque pida 5, compra uno.
    let l = s.enviar(c, &ClientPacket::CommerceBuy { slot, amount: 5 });
    assert!(l.dice("por 2800 monedas"), "{l:?}");
    assert!(l.p.contains(&ServerPacket::TradeOK));
    assert_eq!((s.oro(ui), s.hay(ui, obj)), (200, 1));
    let nombre = s.w.users[ui as usize].name.clone();
    assert_eq!(s.jugador(&nombre).total(Dato::Gastadas), 2800);
    assert!(l.p.iter().any(|p| matches!(p, ServerPacket::ChangeInventorySlot { obj_index, sale_price, .. }
        if *obj_index == obj && *sale_price == 700.0)), "el cliente ve lo que le pagarían");
    // La tienda no se vacía.
    assert!(l.p.iter().any(|p| matches!(p, ServerPacket::ChangeNPCInventorySlot { slot: x, obj_index, amount: 1, .. }
        if *x == slot && *obj_index == obj)));

    // Puesto, vale 4 de 4 en el cuerpo: 1 de promedio.
    let donde = |s: &Srv, o: i16| {
        s.w.users[ui as usize].invent.object.iter().position(|x| x.obj_index == o).unwrap() as u8 + 1
    };
    let d = donde(&s, obj);
    s.enviar(c, &ClientPacket::EquipItem { item_slot: d });
    assert_eq!(s.w.users[ui as usize].invent.armour_eqp_obj_index, obj);
    assert_eq!(s.w.battle_poder(ui), 1.0);
    // Puesto no se vende; sacado, sí, al 25 %.
    s.ms.fetch_add(2000, Ordering::SeqCst);
    let d = donde(&s, obj);
    assert!(s.enviar(c, &ClientPacket::CommerceSell { slot: d, amount: 1 }).dice("lo tenés puesto"));
    s.enviar(c, &ClientPacket::EquipItem { item_slot: d });
    let d = donde(&s, obj);
    let l = s.enviar(c, &ClientPacket::CommerceSell { slot: d, amount: 1 });
    assert!(l.dice("te dio 700 monedas"), "{l:?}");
    assert_eq!((s.oro(ui), s.hay(ui, obj)), (900, 0));

    // El kit y las pociones no se venden.
    for o in [497, 38] {
        let d = donde(&s, o);
        assert!(s.enviar(c, &ClientPacket::CommerceSell { slot: d, amount: 1 }).dice("no compra eso"));
        assert!(s.hay(ui, o) > 0);
    }
    // Lo que no le sirve no se lo venden: una túnica de Mago.
    s.enviar(c, &ClientPacket::CommerceEnd);
    let l = s.hablar(c, 9003);
    let ajeno = l.p.iter().find_map(|p| match p {
        ServerPacket::ChangeNPCInventorySlot { slot, obj_index, .. }
            if *obj_index > 0 && !s.w.clase_puede_usar_item(ui, *obj_index) => Some(*slot),
        _ => None,
    });
    let l = s.enviar(c, &ClientPacket::CommerceBuy { slot: ajeno.unwrap(), amount: 1 });
    assert!(l.dice("no puede usar eso"), "{l:?}");
    assert_eq!(s.oro(ui), 900);

    let m = s.registro("Battle-Monedas.log");
    assert_eq!(m.len(), 2, "{m:#?}");
    assert!(m[0].contains("Anita -2800 (quedan 200) compró ") && m[1].contains("Anita +700 (quedan 900) vendió 1 "));
}

/// Cada pieza de los cuatro intendentes tiene precio y le sirve al menos a una clase de pelea.
#[test]
fn lo_que_se_vende_le_sirve_a_alguien() {
    let mut s = Srv::nuevo();
    let (c, ui) = s.pj("Anita", class::GUERRERO);
    let datos = s.w.battle.as_ref().unwrap().datos.clone();
    let mut total = 0;
    for num in 9001..=9004 {
        let n = s.w.npcs.iter().find(|n| n.flags.npc_active && n.numero == num).unwrap().invent.object;
        for o in n.iter().map(|o| o.obj_index).filter(|o| *o > 0) {
            assert!(datos.precio(o).is_some(), "{o} sin precio");
            assert!(s.w.obj(o).unwrap().min_elv <= 60);
            let alguien = CLASES.iter().any(|c| {
                s.w.users[ui as usize].clase = *c as i32;
                s.w.clase_puede_usar_item(ui, o)
            });
            assert!(alguien, "{o} no le sirve a nadie");
            total += 1;
        }
    }
    assert_eq!(total, datos.precios.len(), "todo lo que tiene precio se vende");

    // Un GM que recarga objetos y NPCs no trae los precios ni los NPCs del mundo.
    s.w.users[ui as usize].clase = class::GUERRERO as i32;
    s.w.users[ui as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.enviar(c, &ClientPacket::ReloadObjects);
    s.enviar(c, &ClientPacket::ReloadNPCs);
    for (o, p) in &datos.precios {
        assert_eq!(s.w.obj(*o).unwrap().valor, *p);
    }
    assert_eq!(s.w.obj(497).unwrap().valor, 0);
    let npcs = s.w.data.npcs_dat.as_ref().unwrap();
    assert_eq!(npcs.get_value("NPC9008", "Name"), "Guía de Batalla");
}

/// D-465: en el battle no corren los rangos de facción, ni aunque el personaje tuviera uno: matar
/// no da méritos y no se ve la insignia de los rangos altos.
#[test]
fn sin_rangos_de_faccion() {
    let mut s = Srv::nuevo();
    assert!(!s.w.opts.rangos_faccion_v2);
    let ((ca, ua), (cb, ub)) = (s.pj("Anita", class::GUERRERO), s.pj("Betito", class::GUERRERO));
    let f = &mut s.w.users[ua as usize].faccion;
    (f.fuerzas_caos, f.rango) = (1, 9);
    s.w.users[ub as usize].faccion.armada_real = 1;
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    let l = s.matar_y_volver(ca, cb);
    assert!(l.dice("Mataste a Betito") && !l.dice("mérito"), "{l:?}");
    assert_eq!(s.w.users[ua as usize].carrera.meritos, 0);
    assert_eq!(s.w.insignia_de(ua), (0, 0));

    // Con la opción prendida, la misma muerte sí los daría: es la opción la que lo corta.
    s.w.opts.rangos_faccion_v2 = true;
    assert_eq!(s.w.insignia_de(ua), (3, 1));
    assert!(s.matar(ca, cb).dice("Ganaste un mérito"));
    assert_eq!(s.w.users[ua as usize].carrera.meritos, 1);
}

/// GET crudo: (estado, cabecera, cuerpo).
async fn pedir(addr: std::net::SocketAddr, ruta: &str) -> (u16, String, String) {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
    let p = format!("GET {ruta} HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n");
    s.write_all(p.as_bytes()).await.unwrap();
    let mut v = Vec::new();
    tokio::time::timeout(std::time::Duration::from_secs(10), s.read_to_end(&mut v)).await.unwrap().unwrap();
    let v = String::from_utf8(v).unwrap();
    let (cab, cuerpo) = v.split_once("\r\n\r\n").unwrap();
    (cab.split(' ').nth(1).unwrap().parse().unwrap(), cab.to_string(), cuerpo.to_string())
}

/// `/ranking` y `/ranking.json` (D-493): lo que se ve, lo que no se puede ver y los topes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pagina_publica_del_ranking() {
    use ao_server::{net, ranking_web};
    let mut s = Srv::nuevo();
    let (ca, _) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.al_coliseo(ca);
    s.al_coliseo(cb);
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.matar(ca, cb);
    // Un nombre que el juego no deja crear, por si algún día se cuela uno, un montón de gente y
    // alguien del staff.
    let base = s.jugador("Anita").clone();
    let mas = |s: &mut Srv, nombre: &str, muertes: i64, staff: bool| {
        let mut j = base.clone();
        j.ficha.nombre = nombre.into();
        j.ficha.staff = staff;
        j.registro.total.sumar(Dato::Muertes, muertes);
        s.w.battle.as_mut().unwrap().jugadores.insert(nombre.to_uppercase(), j);
    };
    mas(&mut s, "<script>alert(1)</script>", 500, false);
    mas(&mut s, "Jefazo", 900, true);
    for i in 0..80 {
        mas(&mut s, &format!("Relleno {i}"), 100 + i, false);
    }
    let cfg = config("battle.toml", &s.save, &[("mundo", &format!("{:?}", s.mundo))]);
    let http = cfg.http_servidor().expect("el battle atiende HTTP por el ranking");
    let sin = config("battle.toml", &s.save, &[("mundo", &format!("{:?}", s.mundo)), ("ranking_web", "false")]);
    assert!(sin.http_servidor().is_none(), "se puede apagar");

    let save = s.save.clone();
    let vacio = World::new(ao_data::paths::DataPaths::new(&save, &save), Default::default(), Default::default());
    let mundo = std::mem::replace(&mut s.w, vacio);
    let escucha = net::bind("127.0.0.1:0").await.unwrap();
    let timers = net::Timers { segundo: std::time::Duration::from_millis(50), ..Default::default() };
    let h = net::start_completo(mundo, escucha, timers, Some(http), None).unwrap();
    let dir = h.local_addr;
    tokio::time::sleep(std::time::Duration::from_millis(400)).await;

    let (st, cab, html) = pedir(dir, "/ranking").await;
    assert_eq!(st, 200, "{cab}");
    assert!(cab.contains("text/html; charset=utf-8") && cab.contains("default-src 'none'"), "{cab}");
    assert!(html.contains(">Anita<") && html.contains("Temporada 1") && !html.contains("Jefazo"));
    let (_, _, html) = pedir(dir, "/ranking?tabla=muertes&periodo=total&clase=%3Cscript%3E").await;
    assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;") && !html.contains("<script"), "{html}");
    assert_eq!(html.matches("<th scope=\"row\">").count(), ranking_web::FILAS);
    assert!(html.len() < 40_000, "{}", html.len());

    let (st, cab, json) = pedir(dir, "/ranking.json?tabla=muertes&periodo=total").await;
    assert!(st == 200 && cab.contains("application/json"), "{cab}");
    let j: serde_json::Value = serde_json::from_str(&json).unwrap();
    let filas = j["filas"].as_array().unwrap();
    assert_eq!((filas.len(), filas[0]["muertes"].as_i64()), (ranking_web::FILAS, Some(501)));
    // Sólo esto de cada personaje: nada de cuenta, conexión ni monedas guardadas.
    let mut claves: Vec<&String> = filas[0].as_object().unwrap().keys().collect();
    claves.sort();
    assert_eq!(
        claves,
        ["asistencias", "clase", "kd", "muertes", "nombre", "poder_equipo", "puesto", "raza", "recibidas", "valor"]
    );
    for t in [&html, &json] {
        let t = t.to_lowercase();
        assert!(!t.contains("ctaanita") && !t.contains("10.0.0.") && !t.contains("127.0.0.1"), "{t}");
    }
    let (_, _, json) = pedir(dir, "/ranking.json?clase=mago&periodo=dia").await;
    let j: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!((j["clase"].as_str(), j["filas"].as_array().map(Vec::len)), (Some("Mago"), Some(0)));

    // Ningún archivo ni otra página; y el que pide demasiado, a esperar.
    for ruta in ["/", "/ranking/", "/estado", "/estado.json", "/../battle.toml", "/version.json"] {
        assert_eq!(pedir(dir, ruta).await.0, 404, "{ruta}");
    }
    let mut ultimo = 0;
    for _ in 0..ranking_web::PEDIDOS {
        ultimo = pedir(dir, "/ranking").await.0;
    }
    assert_eq!(ultimo, 429);
    h.shutdown().await;
}

// ------------------------------------------------------------------ 3.1 y 3.2 arenas y equipos

type Marcador = (u8, u8, [i16; 2], u8, u8, u8, Vec<ao_protocol::battle::FilaMarcador>);

/// El último marcador: modo, fase, puntos, ronda, equipo propio, ganador y filas.
fn marcador(l: &Leido) -> Option<Marcador> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleMarcador { modo, fase, puntos, ronda, propio, ganador, filas, .. } => {
            Some((*modo, *fase, *puntos, *ronda, *propio, *ganador, filas.clone()))
        }
        _ => None,
    })
}

/// La última ventana de colas: abrir, estado, modo y los tres modos.
fn cola(l: &Leido) -> (bool, u8, u8, Vec<ao_protocol::battle::InfoCola>) {
    let c = l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleCola { abrir, estado, modo, modos, .. } => Some((*abrir, *estado, *modo, modos.clone())),
        _ => None,
    });
    c.unwrap_or_else(|| panic!("sin BattleCola: {l:?}"))
}

impl Srv {
    /// Cambia los datos del battle (duraciones, topes).
    fn ajustar(&mut self, f: impl FnOnce(&mut ao_data::battle::BattleDat)) {
        let b = self.w.battle.as_mut().unwrap();
        let mut d = (*b.datos).clone();
        f(&mut d);
        b.datos = Arc::new(d);
    }

    fn elo(&mut self, nombre: &str, m: Modo) -> i32 {
        let hoy = self.w.battle_fechas();
        self.jugador(nombre).registro.elo(hoy, m)
    }

    fn total(&mut self, nombre: &str, d: Dato) -> i64 {
        self.jugador(nombre).registro.total[d]
    }

    /// Los pone en modo combate, a la vista y con el reloj corrido para que puedan pegar.
    fn a_pelear(&mut self, conns: &[i32]) {
        for c in conns {
            let ui = self.ui(*c);
            self.w.users[ui as usize].flags.modo_combate = true;
        }
    }

    /// `a` mata a `b` dentro de una partida, sin moverlo de su lado.
    fn matar_en_partida(&mut self, a: i32, b: i32) -> Leido {
        let (ua, ub) = (self.ui(a), self.ui(b));
        self.a_pelear(&[a]);
        let p = self.w.users[ub as usize].pos;
        self.w.warp_user_char(ua, p.map, p.x, p.y + 1, false).unwrap();
        self.w.users[ub as usize].stats.min_hp = 1;
        self.enviar(a, &ClientPacket::ChangeHeading { heading: 1 });
        let mut l = Leido::default();
        let nb = self.w.users[ub as usize].name.clone();
        for _ in 0..200 {
            self.ms.fetch_add(150, Ordering::SeqCst);
            self.w.users[ua as usize].stats.min_sta = 900;
            // Se movió y peleó: no es una víctima pasiva.
            let t = self.ms.load(Ordering::SeqCst);
            let j = self.jugador(&nb);
            (j.se_movio, j.vida.peleo) = (Some(t), true);
            let mut n = self.enviar(a, &ClientPacket::Attack);
            l.p.append(&mut n.p);
            l.extra.append(&mut n.extra);
            if self.w.users[ub as usize].flags.muerto == 1 {
                return l;
            }
        }
        panic!("no lo mató: {l:?}");
    }
}

/// Las arenas y el mapa de equipos: sin salidas, con la gente parada donde se puede, y en cada sala
/// se llega caminando de un lado al otro.
#[test]
fn salas_de_las_partidas() {
    let s = Srv::nuevo();
    let d = s.w.battle.as_ref().unwrap().datos.clone();
    let mapas: std::collections::BTreeSet<i16> = Modo::TODOS.iter().flat_map(|m| d.lugares(*m)).map(|l| l.mapa).collect();
    for m in &mapas {
        let info = s.w.map_info(*m).unwrap();
        assert!(info.pk, "en {m} se pelea");
        for (x, y) in (1..=100).flat_map(|x| (1..=100).map(move |y| (x, y))) {
            let t = s.w.tile(*m, x, y).unwrap();
            assert_eq!((t.tile_exit.map, t.npc_index), (0, 0), "{m} {x}-{y}");
        }
    }
    assert_eq!(Modo::TODOS.map(|m| d.lugares(m).len()), [9, 9, 1, 1, 1]);
    for m in Modo::TODOS {
        for l in d.lugares(m) {
            let (a, b) = (l.puntos[0][0], l.puntos[1][0]);
            let mut visto = std::collections::HashSet::from([a]);
            let mut faltan = vec![a];
            while let Some((x, y)) = faltan.pop() {
                for p in [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)] {
                    if !visto.contains(&p) && s.w.legal_pos(l.mapa, p.0, p.1, false, true).unwrap() {
                        visto.insert(p);
                        faltan.push(p);
                    }
                }
            }
            assert!(visto.contains(&b), "{} no comunica los dos lados", l.nombre);
            for p in l.puntos.iter().flatten() {
                assert!(visto.contains(p), "{} {p:?}", l.nombre);
            }
        }
    }
    // En los equipos se puede resucitar a un compañero; en las arenas, no.
    let resu = |m: Modo| s.w.map_info(d.lugares(m)[0].mapa).unwrap().resu_sin_efecto;
    assert_eq!(Modo::TODOS.map(resu), [1, 1, 0, 0, 0]);
    // Las dos banderas en su lugar y la colina despejada.
    let l = &d.lugares(Modo::Bandera)[0];
    for ((x, y), obj) in d.estandartes.bases[0].into_iter().zip(d.estandartes.objs) {
        assert_eq!(s.w.tile(l.mapa, x, y).unwrap().obj_info.obj_index, obj);
        assert!(s.w.legal_pos(l.mapa, x, y, false, true).unwrap());
    }
    let (l, [a, b]) = (&d.lugares(Modo::Colina)[0], d.zona.zonas[0]);
    let zona: Vec<(i16, i16)> = (a.0..=b.0).flat_map(|x| (a.1..=b.1).map(move |y| (x, y))).collect();
    let tapadas: Vec<_> = zona.iter().filter(|p| !s.w.legal_pos(l.mapa, p.0, p.1, false, true).unwrap()).collect();
    assert_eq!((zona.len(), tapadas), (72, vec![&(46, 47), &(51, 47)]), "sólo dos columnas");
}

/// Una arena de 1 contra 1 entera: cola, cuenta regresiva, rondas, Elo, monedas y vuelta a la base.
#[test]
fn arena_de_uno() {
    use ao_protocol::battle::{estado_cola, estado_jugador, fase};
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::GUERRERO);
    let (cc, uc) = s.pj("Carlita", class::GUERRERO);
    let (base, _) = s.mapas();
    // El Maestro de Arenas abre la ventana.
    let l = s.hablar(ca, 9011);
    let (abrir, estado, _, modos) = cola(&l);
    assert_eq!((abrir, estado, modos.len()), (true, estado_cola::LIBRE, 5));
    assert_eq!((modos[0].elo, modos[1].elo, modos[2].minimo), (1500, 1500, 8));
    let l = s.comando(ca, "COLA 1v1");
    assert!(l.dice("en la cola de Arena 1 contra 1. Falta un jugador."), "{l:?}");
    assert_eq!((cola(&l).0, cola(&l).1), (false, estado_cola::ESPERANDO));
    assert!(s.comando(ca, "COLA 1V1").dice("Ya estás en esa cola"));
    s.segundos(3);
    assert_eq!(s.w.users[ua as usize].pos.map, base, "solo no arranca");
    s.comando(cb, "COLA 1V1");
    s.segundos(1);
    // Adentro, cada uno en su lado, quietos y sin poder pegarse.
    let (pa, pb) = (s.w.users[ua as usize].pos, s.w.users[ub as usize].pos);
    assert_eq!((pa.map, pb.map), (842, 842));
    assert_eq!(((pa.x - pb.x).abs() + (pa.y - pb.y).abs()), 12, "{pa:?} {pb:?}");
    assert_eq!(s.w.users[ua as usize].flags.paralizado, 1);
    let l = s.leer(ca);
    assert!(l.dice("¡Partida! Arena 1 contra 1, en Arena ") && l.dice("Contra Betito (Guerrero, Elo 1.500)."), "{l:?}");
    let m = marcador(&l).unwrap();
    assert_eq!((m.0, m.1, m.2, m.3, m.6.len()), (0, fase::CUENTA, [0, 0], 1, 2));
    assert!(!s.w.puede_atacar(ua, ub).unwrap());
    assert!(s.leer(ca).dice("esperá la cuenta"));
    assert!(s.comando(ca, "BASE").dice("/ABANDONAR"));
    assert!(s.comando(ca, "COLA 2V2").dice("ya hay una partida en juego"));
    // D-627: ni se suelta con Romper cadenas para arrancar antes.
    s.a_pelear(&[ca]);
    let spell = s.w.users[ua as usize].stats.user_hechizos.iter().position(|&h| h == 156).unwrap() as u8 + 1;
    s.enviar(ca, &ClientPacket::CastSpell { spell });
    assert!(s.enviar(ca, &ClientPacket::Work { skill: ao_data::consts::skill::MAGIA }).dice("Esperá a que empiece"));
    assert_eq!(s.w.users[ua as usize].flags.paralizado, 1);
    s.segundos(5);
    assert_eq!(s.w.users[ua as usize].flags.paralizado, 0);
    let l = s.leer(ca);
    assert!(l.dice("Ronda 1: ¡a pelear!"), "{l:?}");
    // Uno de afuera no se mete.
    let p = s.w.users[ub as usize].pos;
    s.w.warp_user_char(uc, p.map, p.x + 1, p.y, false).unwrap();
    s.a_pelear(&[ca, cb, cc]);
    assert!(!s.w.puede_atacar(uc, ub).unwrap() && !s.w.puede_atacar(ub, uc).unwrap());
    s.segundos(1);
    assert_eq!(s.w.users[uc as usize].pos.map, base, "el que no juega vuelve a la base");

    // Ronda 1 para Anita; los dos aparecen de nuevo, enteros.
    let puesto = s.puesto(ub);
    s.matar_en_partida(ca, cb);
    assert_eq!(s.w.users[ub as usize].flags.muerto, 1);
    s.segundos(1);
    let u = &s.w.users[ub as usize];
    assert_eq!((u.flags.muerto, u.flags.paralizado, u.stats.min_hp), (0, 1, u.stats.max_hp));
    assert_eq!(s.puesto(ub), puesto);
    let l = s.leer(cb);
    assert!(l.dice("Ronda 1 perdida. Van 0 a 1."), "{l:?}");
    let m = marcador(&l).unwrap();
    assert_eq!((m.1, m.3), (fase::CUENTA, 2));
    // Las filas dicen quién va ganando.
    assert_eq!(m.2[m.4 as usize], 0);
    let fila = m.6.iter().find(|f| f.nombre == "Anita").unwrap();
    assert_eq!((fila.muertes, fila.estado), (1, estado_jugador::VIVO));
    // Ronda 2 para Betito y 3 para Anita.
    s.segundos(5);
    s.matar_en_partida(cb, ca);
    s.segundos(6);
    s.segundos(30);
    s.matar_en_partida(ca, cb);
    s.leer(ca);
    s.segundos(1);
    let l = s.leer(ca);
    assert!(l.dice("¡Ganaste la partida 2 a 1! 55 monedas, primera victoria del día. Elo 1.520 (+20)."), "{l:?}");
    assert_eq!(marcador(&l).map(|m| (m.1, m.5 == m.4)), Some((fase::FIN, true)));
    assert!(l.dice("Anita le ganó a Betito en la Arena 1 contra 1, 2 a 1."), "{l:?}");
    assert_eq!((s.oro(ua), s.oro(ub)), (55, 5));
    assert_eq!((s.elo("Anita", Modo::Uno), s.elo("Betito", Modo::Uno)), (1520, 1480));
    // Las muertes de las arenas no van a las tablas del Coliseo.
    for (n, g, p) in [("Anita", 1, 0), ("Betito", 0, 1)] {
        let v = [Dato::Muertes, Dato::Recibidas, Dato::Jugadas1, Dato::Ganadas1, Dato::Perdidas1].map(|d| s.total(n, d));
        assert_eq!(v, [0, 0, 1, g, p], "{n}");
    }
    assert_eq!(s.jugador("Anita").racha, 0);
    s.segundos(7);
    assert_eq!(s.w.users[ua as usize].pos.map, 842, "todavía mirando el resultado");
    s.segundos(1);
    assert_eq!((s.w.users[ua as usize].pos.map, s.w.users[ub as usize].pos.map), (base, base));
    assert!(marcador(&s.leer(ca)).is_some_and(|m| m.6.is_empty()), "se borra el marcador");
    assert!(s.w.battle.as_ref().unwrap().partidas.is_empty());
    let r = s.registro("Battle-Partidas.log");
    assert_eq!(r.len(), 1);
    assert!(r[0].contains("1V1 en Arena ") && r[0].contains("ganó Anita") && r[0].contains("Elo 1500 a 1520"), "{r:?}");
    let r = s.registro("Battle-Muertes.csv");
    assert!(r.len() == 4 && r[1].contains(";842;1v1;0;Arena 1 contra 1"), "{r:?}");
    // La planilla del reporte de balance (D-518): una fila por jugador, con el daño de la partida.
    let r = s.registro("Battle-Partidas.csv");
    assert_eq!((r.len(), r[0].starts_with("fecha;partida;modo;cuenta;")), (3, true), "{r:?}");
    let c: Vec<&str> = r[1].split(';').collect();
    assert_eq!((c.len(), &c[2..6], c[7], c[8]), (15, &["1V1", "1", "Anita", "Guerrero"][..], "0", "G"), "{r:?}");
    assert_eq!((c[9], c[10], c[13]), ("2", "1", "0"), "mató dos veces, cayó una y no curó");
    assert!(c[12].parse::<i64>().unwrap() > 0 && c[14].parse::<i64>().unwrap() > 30, "{r:?}");
    assert!(r[2].contains(";Betito;Guerrero;") && r[2].split(';').nth(8) == Some("P"), "{r:?}");
    let rep = ao_server::balance::reporte(&s.save.join("logs"), 0, false);
    assert_eq!((rep.partidas, rep.muertes, rep.clases[0].uno), (1, 0, [0, 0]), "dos de la misma clase no dicen nada");
    assert!(rep.clases[0].dano_min > 0);

    // Queda guardado con el personaje.
    s.salir(ca);
    assert_eq!(s.guardado("Anita", "Ganadas1v1")[0], "1");
    let f = std::fs::read(s.save.join("Charfile/ANITA.chr")).unwrap();
    assert!(vb6compat::encoding::decode_text_file(&f).contains("Elo1v1=1520"));
}

/// `[BALANCE]` (D-518): los datos vienen en 100 y no cambian nada; con otro número, cambia el daño que
/// hace la clase, el que recibe y lo que cura, y sólo entre jugadores.
#[test]
fn balance_por_clase() {
    let mut s = Srv::nuevo();
    assert!(s.w.battle.as_ref().unwrap().datos.balance.is_empty(), "todas en 100");
    let (_, ua) = s.pj("Anita", class::MAGO);
    let (_, ub) = s.pj("Betito", class::GUERRERO);
    assert_eq!((s.w.dano_pvp_con_ventaja(ua, ub, 200), s.w.battle_cura_por_clase(ua, 200)), (200, 200));
    s.ajustar(|d| d.balance = vec![(class::MAGO, [90, 100, 80]), (class::GUERRERO, [100, 125, 100])]);
    assert_eq!(s.w.dano_pvp_con_ventaja(ua, ub, 200), 144, "200 x 90 / 125");
    assert_eq!(s.w.dano_pvp_con_ventaja(ub, ua, 200), 200);
    assert_eq!(s.w.dano_pvp_con_ventaja(ua, ua, 200), 200);
    assert_eq!((s.w.battle_cura_por_clase(ua, 200), s.w.battle_cura_por_clase(ub, 200)), (160, 200));
}

/// Irse de una arena la da por perdida, sin castigo; el tope de partidas por día con el mismo rival;
/// y una ronda sin tiempo es del que tiene más vida.
#[test]
fn abandonar_y_repetir_rival() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::MAGO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    let (base, _) = s.mapas();
    let empezar = |s: &mut Srv| {
        s.comando(ca, "COLA 1V1");
        s.comando(cb, "COLA 1V1");
        s.segundos(1);
        assert_eq!(s.w.users[ua as usize].pos.map, 842);
    };
    assert!(s.comando(ca, "ABANDONAR").dice("No estás en ninguna partida"));
    // En la cuenta: pierde Elo, y sin haber peleado no hay monedas ni aviso para todos.
    empezar(&mut s);
    let l = s.comando(ca, "ABANDONAR");
    assert!(l.dice("cuenta como perdida.") && !l.dice("No podés anotarte"), "{l:?}");
    assert_eq!((s.w.users[ua as usize].pos.map, s.w.users[ua as usize].flags.paralizado), (base, 0));
    assert!(marcador(&l).unwrap().6.is_empty());
    s.leer(cb);
    s.segundos(1);
    let l = s.leer(cb);
    assert!(l.dice("¡Ganaste la partida 0 a 0! sin monedas, duró muy poco. Elo 1.520 (+20)."), "{l:?}");
    assert!(!l.dice("le ganó a"));
    assert_eq!((s.elo("Anita", Modo::Uno), s.oro(ub)), (1480, 0));
    s.segundos(8);
    // La segunda, por desconexión: queda guardado que la perdió.
    empezar(&mut s);
    s.segundos(6);
    s.salir(ca);
    s.segundos(9);
    assert_eq!(s.w.users[ub as usize].pos.map, base);
    assert_eq!(s.guardado("Anita", "Perdidas1v1")[2], "2");
    let c = s.cliente("10.0.0.1");
    s.entrar_cuenta(c, "ctaanita", "clave");
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaanita".into() });
    let (ca, ua) = (c, s.ui(c));
    let empezar = |s: &mut Srv| {
        s.comando(ca, "COLA 1V1");
        s.comando(cb, "COLA 1V1");
        s.segundos(1);
        assert_eq!(s.w.users[ua as usize].pos.map, 842);
    };
    // La tercera, por tiempo: gana cada ronda el que tiene más vida.
    empezar(&mut s);
    let antes = s.elo("Anita", Modo::Uno);
    for _ in 0..2 {
        s.segundos(6);
        s.w.users[ub as usize].stats.min_hp -= 5;
        s.segundos(181);
    }
    let l = s.leer(ca);
    assert!(l.dice("Se terminó el tiempo") && l.dice("¡Ganaste la partida 2 a 0! 55 monedas"), "{l:?}");
    assert!(s.elo("Anita", Modo::Uno) > antes);
    s.segundos(9);
    // La cuarta del día no cuenta.
    let (ea, eb, oro) = (s.elo("Anita", Modo::Uno), s.elo("Betito", Modo::Uno), s.oro(ua));
    empezar(&mut s);
    assert!(s.leer(ca).dice("no mueve Elo ni paga"));
    s.comando(cb, "ABANDONAR");
    s.segundos(9);
    assert_eq!((s.elo("Anita", Modo::Uno), s.elo("Betito", Modo::Uno), s.oro(ua)), (ea, eb, oro));
    assert_eq!(s.total("Anita", Dato::Jugadas1), 3);
}

/// 2 contra 2: el grupo entra junto, el fuego amigo no existe y la ronda termina cuando caen los dos.
#[test]
fn arena_de_dos() {
    let mut s = Srv::nuevo();
    let pjs = ["Anita", "Betito", "Carlita", "Danito"].map(|n| s.pj(n, class::GUERRERO));
    let c = pjs.map(|p| p.0);
    let u = pjs.map(|p| p.1);
    // Betito y Danito van en grupo.
    s.enviar(c[1], &ClientPacket::PartyCreate);
    let grupo = s.w.users[u[1] as usize].party_index;
    assert!(grupo > 0);
    s.w.users[u[1] as usize].flags.target_user = u[3];
    s.w.users[u[3] as usize].flags.target_user = u[1];
    s.enviar(c[3], &ClientPacket::PartyJoin);
    s.enviar(c[1], &ClientPacket::PartyAcceptMember { user_name: "Danito".into() });
    assert_eq!(s.w.users[u[3] as usize].party_index, grupo, "Danito no entró al grupo");
    let l = s.comando(c[1], "COLA 2V2");
    assert!(l.dice("en la cola de Arena 2 contra 2. Faltan 2 jugadores."), "{l:?}");
    assert_eq!(s.w.battle.as_ref().unwrap().colas.anotados[0].quienes, ["BETITO", "DANITO"]);
    // Si uno sale, salen los dos.
    s.comando(c[3], "COLA SALIR");
    assert!(s.w.battle.as_ref().unwrap().colas.anotados.is_empty());
    for k in [c[1], c[0], c[2]] {
        s.comando(k, "COLA 2V2");
    }
    s.segundos(1);
    let equipo = |s: &Srv, n: &str| s.w.battle.as_ref().unwrap().partidas[0].miembro(n).unwrap().equipo;
    assert!(u.iter().all(|i| s.w.users[*i as usize].pos.map == 843));
    assert_eq!(equipo(&s, "BETITO"), equipo(&s, "DANITO"));
    assert_eq!(equipo(&s, "ANITA"), equipo(&s, "CARLITA"));
    s.segundos(5);
    s.a_pelear(&c);
    s.leer(c[1]);
    assert!(!s.w.puede_atacar(u[1], u[3]).unwrap());
    assert!(s.leer(c[1]).dice("Es de tu equipo"));
    // Cae uno: sigue la ronda, y el caído se queda mirando.
    s.matar_en_partida(c[0], c[1]);
    s.segundos(20);
    assert_eq!((s.w.users[u[1] as usize].flags.muerto, s.w.battle.as_ref().unwrap().partidas[0].ronda), (1, 1));
    // El que queda se va: la ronda y la partida son de los otros.
    s.comando(c[3], "ABANDONAR");
    s.segundos(1);
    // D-645: la partida todavía le anota el resultado a ese nombre.
    if s.w.battle.as_ref().unwrap().partidas.iter().any(|p| p.fase != ao_game::battle::partidas::Fase::Fin) {
        assert!(s.w.battle_en_partida_sin_terminar("Danito"));
        s.w.users[u[3] as usize].stats.gld = 5_000;
        assert!(s.comando(c[3], "CAMBIARNOMBRE Reina Ana").dice("cuando termine la partida"));
    }
    let p = &s.w.battle.as_ref().unwrap().partidas[0];
    assert_eq!((p.puntos.iter().sum::<i32>(), p.ronda), (1, 2), "Betito sigue solo");
    s.segundos(5);
    s.matar_en_partida(c[2], c[1]);
    s.leer(c[0]);
    s.segundos(1);
    let l = s.leer(c[0]);
    assert!(l.dice("¡Ganaste la partida 2 a 0!") && l.dice("Anita y Carlita les ganaron a Betito y Danito"), "{l:?}");
    let e: Vec<i32> = ["Anita", "Carlita", "Betito", "Danito"].map(|n| s.elo(n, Modo::Dos)).into();
    assert_eq!(e, [1520, 1520, 1480, 1480], "el que se fue también pierde");
    assert_eq!(s.elo("Anita", Modo::Uno), 0, "cada modo tiene el suyo");
}

/// Batalla por equipos: 4 contra 4, se reaparece en la base propia, cada muerte es un punto y paga
/// como en el Coliseo, el que abandona no puede anotarse por un rato y gana el que llega a la meta.
#[test]
fn batalla_por_equipos() {
    use ao_protocol::battle::estado_cola;
    let mut s = Srv::nuevo();
    s.ajustar(|d| d.equipos.meta = 3);
    let nombres = ["Anita", "Betito", "Carlita", "Danito", "Elenita", "Fabito", "Gracita", "Hugito"];
    let pjs: Vec<(i32, i16)> = nombres.iter().map(|n| s.pj(n, class::GUERRERO)).collect();
    let (base, coliseo) = s.mapas();
    // Desde el Coliseo también se espera.
    s.al_coliseo(pjs[0].0);
    for (c, _) in &pjs {
        s.comando(*c, "COLA EQUIPOS");
    }
    assert_eq!(s.w.users[pjs[0].1 as usize].pos.map, coliseo);
    s.segundos(29);
    assert!(s.w.battle.as_ref().unwrap().partidas.is_empty(), "espera por si llegan más");
    s.segundos(2);
    let p = s.w.battle.as_ref().unwrap().partidas[0].clone();
    let lado = |e: usize| -> Vec<usize> {
        p.miembros.iter().filter(|m| m.equipo == e).map(|m| nombres.iter().position(|n| m.nombre == *n).unwrap()).collect()
    };
    let (azul, rojo) = (lado(0), lado(1));
    assert_eq!((azul.len(), rojo.len()), (4, 4));
    let (a, b) = (pjs[azul[0]], pjs[rojo[0]]);
    let salida = s.w.users[b.1 as usize].pos;
    assert_eq!(salida.map, 848);
    s.segundos(6);
    s.leer(a.0);
    s.matar_en_partida(a.0, b.0);
    assert!(s.oro(a.1) > 15, "primera sangre de la partida: {}", s.oro(a.1));
    assert_eq!(s.total(nombres[azul[0]], Dato::Muertes), 1);
    s.segundos(1);
    let m = marcador(&s.leer(a.0)).unwrap();
    assert_eq!((m.0, m.2), (2, [1, 0]));
    // Vuelve a los 5 segundos, en su base, con protección y todo puesto.
    s.segundos(5);
    let u = &s.w.users[b.1 as usize];
    assert_eq!((u.flags.muerto, u.pos.map), (0, 848));
    assert!((u.pos.x - salida.x).abs() + (u.pos.y - salida.y).abs() <= 2, "{:?} {salida:?}", u.pos);
    s.a_pelear(&[a.0]);
    assert!(!s.w.puede_atacar(a.1, b.1).unwrap());
    // Uno se va: queda penado y la batalla sigue.
    let x = pjs[rojo[1]];
    let l = s.comando(x.0, "ABANDONAR");
    assert!(l.dice("No podés anotarte en una cola por 15 minutos"), "{l:?}");
    assert_eq!(s.w.users[x.1 as usize].pos.map, base);
    let l = s.comando(x.0, "COLA 1V1");
    assert!(l.dice("por abandonar una partida hay que esperar 15 minutos"), "{l:?}");
    assert_eq!(cola(&l).1, estado_cola::PENADO);
    // Los otros dos puntos.
    s.segundos(60);
    s.matar_en_partida(a.0, b.0);
    s.segundos(12);
    s.matar_en_partida(pjs[azul[1]].0, pjs[rojo[2]].0);
    s.leer(b.0);
    s.segundos(1);
    let l = s.leer(b.0);
    assert!(l.dice("Perdiste la partida 0 a 3. 15 monedas"), "{l:?}");
    assert!(l.dice("el equipo azul ganó la batalla en Bleytta, 3 a 0."), "{l:?}");
    s.segundos(8);
    assert!(pjs.iter().all(|p| s.w.users[p.1 as usize].pos.map == base));
    let v = |s: &mut Srv, i: usize| [Dato::JugadasEq, Dato::GanadasEq, Dato::PerdidasEq].map(|d| s.total(nombres[i], d));
    assert_eq!(v(&mut s, azul[0]), [1, 1, 0]);
    assert_eq!(v(&mut s, rojo[1]), [1, 0, 1], "el que se fue la pierde");
    assert_eq!(s.oro(x.1), 0);
    let hoy = s.w.battle_fechas();
    let t = s.w.battle.as_ref().unwrap().tabla(hoy, Tabla::Equipos, Periodo::Semana, 0);
    assert_eq!((t.len(), t[0].valor), (4, 1), "sólo los que ganaron alguna");
    // Pasada la pena, puede de nuevo.
    s.segundos(15 * 60);
    assert!(s.comando(x.0, "COLA 1V1").dice("Estás en la cola"));
}

/// El que se queda quieto sale de la batalla por equipos; un GM puede sacar a uno y prohibirle las
/// arenas; y el que no actualizó el cliente no se anota.
#[test]
fn ausentes_vetados_y_clientes_viejos() {
    let mut s = Srv::nuevo();
    s.ajustar(|d| (d.equipos.minimo, d.equipos.espera_seg) = (2, 1));
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::GUERRERO);
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    let (base, _) = s.mapas();
    for c in [ca, cb] {
        s.comando(c, "COLA EQUIPOS");
    }
    s.segundos(8);
    assert_eq!(s.w.users[ua as usize].pos.map, 848);
    for _ in 0..19 {
        s.segundos(10);
        s.enviar(cb, &ClientPacket::Attack);
    }
    assert_eq!(s.w.users[ua as usize].pos.map, base);
    let l = s.leer(ca);
    assert_eq!(s.w.battle.as_ref().unwrap().partidas.first().map(|p| p.fase), None, "{l:?}");
    assert_eq!(s.total("Anita", Dato::PerdidasEq), 1);
    assert_eq!(s.total("Betito", Dato::GanadasEq), 1);

    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cg, "COLA 1V1").dice("los GMs no juegan partidas"));
    assert!(s.comando(cg, "BATTLE BANRANKED Betito").dice("Va así"));
    assert!(s.comando(cg, "BATTLE BANRANKED Betito 7").dice("Betito: sin arenas por 7 días."));
    assert!(s.comando(cb, "COLA 1V1").dice("un GM no deja jugar arenas por 7 días"));
    assert!(s.comando(cb, "COLA EQUIPOS").dice("Estás en la cola"), "sólo las arenas");
    s.comando(cb, "COLA SALIR");
    assert_eq!(s.guardado("Betito", "VetoArenas")[3].parse::<i32>().unwrap(), s.jugador("Betito").vetado);
    assert!(s.comando(cg, "BATTLE BANRANKED Betito 0").dice("puede jugar arenas de nuevo"));
    s.comando(cb, "COLA 1V1");
    let (cc, uc) = s.pj("Carlita", class::GUERRERO);
    s.w.users[uc as usize].cliente_nuevo_version = 17;
    assert!(s.comando(cc, "COLA 1V1").dice("se actualiza solo"));
    s.w.users[uc as usize].cliente_nuevo_version = 18;
    s.comando(cc, "COLA 1V1");
    s.segundos(6);
    assert_eq!(s.w.users[uc as usize].pos.map, 842);
    s.comando(cg, "BATTLE SACAR Carlita");
    assert_eq!(s.w.users[uc as usize].pos.map, base);
    s.segundos(1);
    assert!(s.leer(cb).dice("¡Ganaste la partida"));
}

/// Diez minutos sin hacer nada y sale de la cola.
#[test]
fn dormido_en_la_cola() {
    let mut s = Srv::nuevo();
    let (ca, _) = s.pj("Anita", class::GUERRERO);
    s.comando(ca, "COLA 1V1");
    s.segundos(590);
    assert_eq!(s.w.battle.as_ref().unwrap().colas.anotados.len(), 1);
    s.segundos(11);
    let l = s.leer(ca);
    assert!(l.dice("Saliste de la cola de Arena 1 contra 1."), "{l:?}");
    assert!(s.w.battle.as_ref().unwrap().colas.anotados.is_empty());
}

/// Invocar y resucitar, sólo en las batallas por equipos: la criatura pelea para su dueño, los de su
/// equipo no le pueden pegar y se va con la partida.
#[test]
fn criaturas_y_resucitar() {
    let mut s = Srv::nuevo();
    s.w.opts.hechizos_v09 = true;
    s.ajustar(|d| (d.equipos.minimo, d.equipos.maximo, d.equipos.espera_seg) = (4, 4, 1));
    let nombres = ["Anita", "Betito", "Carlita", "Danito"];
    let pjs: Vec<(i32, i16)> = nombres.iter().map(|n| s.pj(n, class::CLERIGO)).collect();
    let slot = |s: &Srv, ui: i16, h: i16| s.w.users[ui as usize].stats.user_hechizos.iter().position(|x| *x == h).unwrap() as u8 + 1;
    let tirar = |s: &mut Srv, c: i32, h: i16, x: i16, y: i16| {
        let ui = s.ui(c);
        s.ms.fetch_add(3_000, Ordering::SeqCst);
        let st = &mut s.w.users[ui as usize].stats;
        (st.min_man, st.min_sta) = (st.max_man, st.max_sta);
        let sp = slot(s, ui, h);
        s.enviar(c, &ClientPacket::LeftClick { x: x as u8, y: y as u8 });
        s.enviar(c, &ClientPacket::CastSpell { spell: sp });
        s.enviar(c, &ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::MAGIA })
    };
    // En el Coliseo no.
    let (c0, u0) = pjs[0];
    s.al_coliseo(c0);
    let p = s.w.users[u0 as usize].pos;
    let l = tirar(&mut s, c0, 28, p.x + 1, p.y);
    assert!(l.dice("sólo se puede en las batallas por equipos"), "{l:?}");
    assert!(s.w.users[u0 as usize].invocacion.pendiente.is_none());

    for (c, _) in &pjs {
        s.comando(*c, "COLA EQUIPOS");
    }
    s.segundos(3);
    let part = s.w.battle.as_ref().unwrap().partidas[0].clone();
    let de = |e: usize| -> Vec<(i32, i16)> {
        part.miembros.iter().filter(|m| m.equipo == e).map(|m| pjs[nombres.iter().position(|n| m.nombre == *n).unwrap()]).collect()
    };
    let (azul, rojo) = (de(0), de(1));
    let ((ca, ua), (cb, ub), (cr, ur)) = (azul[0], azul[1], rojo[0]);
    s.segundos(6);
    // Los tres juntos, en el medio.
    let p = s.w.users[ua as usize].pos;
    for (u, dx) in [(ub, 1), (ur, 2)] {
        s.w.warp_user_char(u, p.map, p.x + dx, p.y, false).unwrap();
    }
    let l = tirar(&mut s, ca, 28, p.x, p.y + 1);
    assert!(l.dice("Invocando"), "{l:?}");
    for _ in 0..40 {
        s.ms.fetch_add(100, Ordering::SeqCst);
        s.w.invocaciones_juego();
    }
    let ni = s.w.users[ua as usize].mascotas_index[0];
    assert!(ni > 0, "{:?}", s.leer(ca));
    assert_eq!((s.w.npcs[ni as usize].numero, s.w.npcs[ni as usize].maestro_user), (94, ua));
    // El compañero no le puede pegar; el rival sí, y sin volverse criminal.
    s.a_pelear(&[ca, cb, cr]);
    assert!(!s.w.puede_atacar_npc(ub, ni).unwrap());
    assert!(s.leer(cb).dice("Es de tu equipo."));
    assert!(!s.w.puede_atacar_npc(ua, ni).unwrap(), "la propia");
    assert!(s.w.puede_atacar_npc(ur, ni).unwrap());
    // La criatura no le hace nada al compañero; el golpe al rival es del dueño.
    for (u, pega) in [(ub, false), (ur, true)] {
        let n = s.w.users[u as usize].name.clone();
        s.jugador(&n).protegido = false;
        s.w.npcs[ni as usize].can_attack = 1;
        s.w.npc_lanza_spell_sobre_user(ni, u, 24).unwrap();
        assert_eq!(s.w.users[u as usize].flags.paralizado == 1, pega);
    }
    let na = s.w.users[ua as usize].name.clone();
    let nr = s.w.users[ur as usize].name.clone();
    s.w.users[ur as usize].stats.min_hp = 1;
    let t = s.ms.load(Ordering::SeqCst);
    let j = s.jugador(&nr);
    (j.se_movio, j.vida.peleo) = (Some(t), true);
    s.w.npc_dano(ni, ur).unwrap();
    assert_eq!(s.w.users[ur as usize].flags.muerto, 1);
    assert_eq!(s.total(&na, Dato::Muertes), 1);
    assert!(s.total(&na, Dato::DanoHecho) >= 1);
    assert!(s.oro(ua) > 0);
    // A un rival no se lo resucita; a un compañero sí, y vuelve con todo puesto y sin hambre.
    let q = s.w.users[ur as usize].pos;
    assert!(tirar(&mut s, ca, 54, q.x, q.y).dice("Sólo podés resucitar a los de tu equipo."));
    let equipo = |s: &Srv| s.w.users[ub as usize].invent.armour_eqp_obj_index;
    let puesta = equipo(&s);
    assert!(puesta > 0);
    s.w.users[ub as usize].stats.min_hp = 0;
    s.w.user_die(ub);
    assert_eq!((s.w.users[ub as usize].flags.muerto, equipo(&s)), (1, 0));
    let q = s.w.users[ub as usize].pos;
    let l = tirar(&mut s, ca, 54, q.x, q.y);
    for _ in 0..200 {
        if s.w.users[ub as usize].flags.muerto == 0 {
            break;
        }
        s.ms.fetch_add(20, Ordering::SeqCst);
        s.w.game_timer_user(ub).unwrap();
    }
    assert_eq!(s.w.users[ub as usize].flags.muerto, 0, "{l:?}");
    assert_eq!(s.w.users[ub as usize].pos, q, "resucitó en el lugar");
    s.segundos(1);
    let u = &s.w.users[ub as usize];
    assert_eq!((u.flags.hambre, u.flags.sed, equipo(&s)), (0, 0, puesta));
    // Al irse, la criatura desaparece.
    assert!(s.w.npcs[ni as usize].flags.npc_active);
    s.comando(ca, "ABANDONAR");
    assert!(!s.w.npcs[ni as usize].flags.npc_active);
    assert_eq!((s.w.users[ua as usize].nro_mascotas, s.w.users[ua as usize].mascotas_index[0]), (0, 0));
}

// ------------------------------------------------------------------ 4.3 eventos

/// El último aviso de eventos: modo, segundos que faltan y mínimo.
fn evento(l: &Leido) -> Option<(u8, i16, u8)> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleEvento { modo, segundos, minimo, .. } => Some((*modo, *segundos, *minimo)),
        _ => None,
    })
}

/// Lo último que se supo del objetivo: dueño de la colina y las banderas.
fn objetivo(l: &Leido) -> Option<(u8, Vec<(u8, String)>)> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleObjetivo { dueno, banderas, .. } => {
            Some((*dueno, banderas.iter().map(|b| (b.estado, b.quien.clone())).collect()))
        }
        _ => None,
    })
}

impl Srv {
    /// El reloj en el lunes 21/12/2026 a esa hora, y desde ahí avanza con los segundos de la prueba.
    fn son_las(&mut self, hora: i64, minuto: i64) {
        let (ms, desde) = (self.ms.clone(), self.ms.load(Ordering::SeqCst));
        let base = 20_808 * 86_400 + hora * 3600 + minuto * 60;
        self.w.clock = Box::new(move || {
            let pasaron = (ms.load(Ordering::SeqCst) - desde) as i64 / 1000;
            vb6compat::time::VbDateTime::from_unix(base + pasaron, 0)
        });
    }

    /// Un GM lanza el evento con esos jugadores, y ya están peleando. Devuelve los dos equipos.
    fn evento_con(&mut self, m: Modo, pjs: &[(i32, i16)]) -> [Vec<(i32, i16)>; 2] {
        let (cg, ug) = self.pj("Gemita", class::GUERRERO);
        self.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
        let l = self.comando(cg, &format!("BATTLE EVENTO {} {} 0", m.clave(), pjs.len()));
        assert!(l.dice("Lanzaste"), "{l:?}");
        for (c, _) in pjs {
            let l = self.comando(*c, &format!("COLA {}", m.clave()));
            assert!(l.dice("Estás en la cola"), "{l:?}");
        }
        self.segundos(1);
        let p = self.w.battle.as_ref().unwrap().partidas[0].clone();
        self.segundos(6);
        [0, 1].map(|e| {
            let de = |ui: i16| p.miembros.iter().any(|m| m.equipo == e && m.nombre == self.w.users[ui as usize].name);
            pjs.iter().copied().filter(|x| de(x.1)).collect()
        })
    }

    fn a(&mut self, ui: i16, x: i16, y: i16) {
        let mapa = self.w.users[ui as usize].pos.map;
        self.w.warp_user_char(ui, mapa, x, y, false).unwrap();
    }

    fn puntos(&self) -> [i32; 2] {
        self.w.battle.as_ref().unwrap().partidas[0].puntos
    }

    fn piso(&self, mapa: i16, p: (i16, i16)) -> i16 {
        self.w.tile(mapa, p.0, p.1).unwrap().obj_info.obj_index
    }
}

/// El horario: se anuncia diez minutos antes, avisa, espera si falta gente, se suspende y sigue con
/// el otro. Fuera de hora no deja anotarse.
#[test]
fn eventos_a_su_hora() {
    use ao_protocol::battle::SIN_EVENTO;
    let mut s = Srv::nuevo();
    s.son_las(18, 49);
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.segundos(1);
    let l = s.comando(ca, "COLA BANDERA");
    let m = "es un evento, se juega a las 19 y a las 22 y la inscripción se abre 10 minutos antes";
    assert!(l.dice(m), "{l:?}");
    s.segundos(60);
    let l = s.leer(ca);
    assert!(l.dice("¡Evento! Batalla por la bandera en 10 minutos, desde 5 contra 5."), "{l:?}");
    let (modo, falta, minimo) = evento(&l).unwrap();
    assert_eq!((modo, minimo), (Modo::Bandera as u8, 10));
    assert!((590..=600).contains(&falta), "{falta}");
    assert!(s.comando(ca, "COLA COLINA").dice("es un evento"), "ese no es el de ahora");
    let l = s.comando(ca, "COLA BANDERA");
    assert!(l.dice("en la cola de Batalla por la bandera. Faltan 9 jugadores. Empieza en 10 minutos."), "{l:?}");
    // El que entra después se entera, y las otras colas siguen.
    let (cc, uc) = s.pj("Carlita", class::GUERRERO);
    s.w.users[uc as usize].cliente_nuevo_version = 19;
    assert!(s.comando(cc, "COLA BANDERA").dice("falta actualizar el juego"));
    s.segundos(299);
    let l = s.leer(cb);
    assert!(l.dice("Batalla por la bandera en 5 minutos. Anotate"), "{l:?}");
    s.segundos(302);
    let l = s.leer(ca);
    assert!(l.dice("Batalla por la bandera: faltan 9 jugadores. Se espera hasta 5 minutos."), "{l:?}");
    // Moverse alcanza para no salir de la cola por dormido.
    s.jugador("Anita").actuo = Some(s.ms.load(Ordering::SeqCst));
    s.segundos(296);
    assert!(s.w.battle.as_ref().unwrap().evento.is_some());
    s.segundos(4);
    let l = s.leer(ca);
    assert!(l.dice("Batalla por la bandera: se suspendió"), "{l:?}");
    assert!(l.dice("ya no estás en la cola"), "{l:?}");
    assert_eq!(evento(&l).unwrap().0, SIN_EVENTO);
    assert!(s.w.battle.as_ref().unwrap().colas.anotados.is_empty());
    assert_eq!(s.w.users[ua as usize].pos.map, s.mapas().0);
    s.segundos(60);
    assert!(s.w.battle.as_ref().unwrap().evento.is_none(), "el de las 19 no se repite");
    s.son_las(21, 55);
    s.segundos(1);
    assert!(s.leer(ca).dice("¡Evento! Batalla por la colina en 5 minutos"));

    // Un GM: uno a la vez, con números posibles, y lo puede suspender.
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    assert!(!s.comando(cg, "BATTLE EVENTO CANCELAR").dice("Suspendiste"), "sin ser GM, no");
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cg, "BATTLE EVENTO BANDERA").dice("Ya hay uno anunciado: Batalla por la colina."));
    assert!(s.comando(cg, "BATTLE EVENTO").dice("Batalla por la colina: empieza en"));
    s.comando(ca, "COLA COLINA");
    s.leer(ca);
    assert!(s.comando(cg, "BATTLE EVENTO CANCELAR").dice("Suspendiste: Batalla por la colina."));
    assert!(s.w.battle.as_ref().unwrap().colas.anotados.is_empty());
    for (mal, porque) in [("BANDERA 3", "de a dos"), ("BANDERA 40", "hasta 20"), ("COLINA 4 90", "de 0 a 60"), ("COSA", "Va así")] {
        let l = s.comando(cg, &format!("BATTLE EVENTO {mal}"));
        assert!(l.dice(porque), "{mal}: {l:?}");
    }
    let (tema, titulo, _) = panel(&s.comando(cg, "BATTLE PANEL EVENTO EQUIPOS 2"));
    assert_eq!((tema, titulo.starts_with("Lanzaste: Batalla por equipos, con 2")), (ao_protocol::battle::tema_gm::AVISO, true), "{titulo}");
    assert!(s.leer(ca).p.is_empty());
    s.comando(cg, "BATTLE EVENTO CANCELAR");
    assert!(s.comando(cg, "BATTLE EVENTO colina 4 2").dice("Lanzaste: Batalla por la colina, con 4 jugadores o más."));
    assert!(s.leer(ca).p.is_empty());
    s.segundos(1);
    assert_eq!(s.w.battle.as_ref().unwrap().evento.as_ref().unwrap().minimo, 4);
}

/// La bandera entera: agarrarla caminando al lado, llevarla a la vista de todos, perderla al morir,
/// recuperarla, no poder anotar sin la propia, anotar, y todo en su lugar al terminar.
#[test]
fn batalla_por_la_bandera() {
    use ao_protocol::battle::bandera;
    let mut s = Srv::nuevo();
    s.w.opts.hechizos_v09 = true;
    s.ajustar(|d| (d.bandera.meta, d.bandera.minimo_seg) = (2, 0));
    let nombres = ["Anita", "Betito", "Carlita", "Danito"];
    let pjs: Vec<(i32, i16)> = nombres.iter().map(|n| s.pj(n, class::GUERRERO)).collect();
    let [azul, rojo] = s.evento_con(Modo::Bandera, &pjs);
    let ((ca, ua), (cb, _), (cr, ur), (_, ur2)) = (azul[0], azul[1], rojo[0], rojo[1]);
    let nombre = |s: &Srv, ui: i16| s.w.users[ui as usize].name.clone();
    let (na, nr) = (nombre(&s, ua), nombre(&s, ur));
    let d = s.w.battle.as_ref().unwrap().datos.clone();
    let (mapa, [base_a, base_r]) = (848, d.estandartes.bases[0]);
    let [obj_a, obj_r] = d.estandartes.objs;
    assert_eq!(s.w.users[ua as usize].pos.map, mapa);
    let l = s.leer(ca);
    assert!(l.dice("Agarrá la bandera del equipo rojo y llevala al lado de la tuya: gana el que junta 2"), "{l:?}");
    assert_eq!(objetivo(&l).unwrap().1, vec![(bandera::EN_SU_BASE, String::new()); 2]);

    // A dos baldosas no alcanza; con un paso más, sí. Al que aparecía se le va la protección.
    s.a(ua, base_r.0 + 2, base_r.1);
    s.segundos(1);
    assert_eq!(s.piso(mapa, base_r), obj_r);
    s.ms.fetch_add(1000, Ordering::SeqCst);
    let ci = s.w.users[ua as usize].ch.char_index;
    s.w.users[ua as usize].flags.invisible = 1;
    let l = s.enviar(ca, &ClientPacket::Walk { heading: 4 });
    assert_eq!(s.w.users[ua as usize].pos.x, base_r.0 + 1);
    assert_eq!(s.piso(mapa, base_r), d.estandartes.vacio, "queda el mástil");
    assert!(l.dice(&format!("{na} agarró la bandera del equipo rojo.")), "{l:?}");
    assert_eq!(objetivo(&l).unwrap().1[1], (bandera::LLEVADA, na.clone()));
    let lleva = l.extra.iter().any(|p| matches!(p, PaqueteExtra::BattleAdorno { char_index, bandera: 2, .. } if *char_index == ci));
    assert!(lleva, "{l:?}");
    // Ni invisible ni oculto.
    assert_eq!(s.w.users[ua as usize].flags.invisible, 0);
    s.w.do_ocultarse(ua);
    assert_eq!(s.w.users[ua as usize].flags.oculto, 0);
    assert!(s.leer(ca).dice("El que lleva la bandera no puede hacerse invisible ni ocultarse."));

    // Cae: la bandera queda ahí y vuelve si la toca uno de su equipo.
    s.a(ua, 40, 45);
    s.jugador(&na).protegido = false;
    s.matar_en_partida(cr, ca);
    let p = s.w.users[ua as usize].pos;
    let en_el_piso = |s: &Srv| match s.w.battle.as_ref().unwrap().partidas[0].banderas[1] {
        ao_game::battle::objetivos::Bandera::Caida { x, y, .. } => Some((x, y)),
        _ => None,
    };
    let q = en_el_piso(&s).expect("en el piso");
    assert!((q.0 - p.x).abs() <= 1 && (q.1 - p.y).abs() <= 1, "{q:?} {p:?}");
    assert_eq!(s.piso(mapa, q), obj_r);
    s.segundos(1);
    let l = s.leer(cr);
    assert!(l.dice(&format!("{nr} recuperó la bandera del equipo rojo.")), "{l:?}");
    assert_eq!((s.piso(mapa, q), s.piso(mapa, base_r)), (0, obj_r));
    assert_eq!(s.total(&nr, Dato::Devueltas), 1);
    assert_eq!(s.puntos(), [0, 0], "acá las muertes no dan puntos");

    // Sin la propia no se anota.
    s.segundos(6);
    assert_eq!(s.w.users[ua as usize].flags.muerto, 0, "reapareció");
    s.a(ua, base_r.0 + 1, base_r.1);
    s.a(ur, base_a.0 + 1, base_a.1);
    s.segundos(1);
    s.a(ur, 60, 60);
    s.a(ua, base_a.0, base_a.1 + 1);
    s.leer(ca);
    s.segundos(3);
    let l = s.leer(ca);
    let t = "la bandera de tu equipo tiene que estar en su lugar";
    assert_eq!(l.textos().iter().filter(|x| x.contains(t)).count(), 1, "una sola vez: {l:?}");
    assert_eq!(s.puntos(), [0, 0]);
    // El rojo se desconecta: la suelta y, sola, vuelve a los 30 segundos. Entonces sí.
    let antes = s.oro(ua);
    s.comando(cr, "ABANDONAR");
    let azul_en_el_piso = matches!(
        s.w.battle.as_ref().unwrap().partidas[0].banderas[0],
        ao_game::battle::objetivos::Bandera::Caida { .. }
    );
    assert!(azul_en_el_piso);
    s.segundos(29);
    assert_eq!(s.puntos(), [0, 0]);
    s.leer(cb);
    s.segundos(2);
    let l = s.leer(cb);
    assert!(l.dice("La bandera del equipo azul volvió a su base."), "{l:?}");
    assert!(l.dice(&format!("¡{na} llevó la bandera del equipo rojo a su base! Van azul 1 y rojo 0.")), "{l:?}");
    assert_eq!((s.puntos(), s.oro(ua) - antes), ([1, 0], 30));
    assert_eq!((s.piso(mapa, base_a), s.piso(mapa, base_r)), (obj_a, obj_r));
    assert_eq!(s.w.battle.as_ref().unwrap().bandera_de(&na.to_uppercase()), 0);

    // La segunda, y gana.
    s.a(ua, base_r.0 + 1, base_r.1);
    s.segundos(1);
    s.a(ua, base_a.0, base_a.1 + 1);
    s.segundos(1);
    let l = s.leer(ca);
    assert!(l.dice("Batalla por la bandera: ganó el equipo azul, 2 a 0."), "{l:?}");
    s.segundos(9);
    assert!(s.w.battle.as_ref().unwrap().partidas.is_empty());
    assert_eq!((s.piso(mapa, base_a), s.piso(mapa, base_r)), (obj_a, obj_r));
    assert_eq!([Dato::Capturas, Dato::GanadasBandera, Dato::JugadasBandera].map(|x| s.total(&na, x)), [2, 1, 1]);
    let n2 = nombre(&s, ur2);
    assert_eq!([Dato::PerdidasBandera, Dato::GanadasBandera].map(|x| s.total(&n2, x)), [1, 0]);
    let l = s.leer(ca);
    assert_eq!(objetivo(&l), Some((ao_protocol::battle::zona::LIBRE, Vec::new())), "se borró");
    let hoy = s.w.battle_fechas();
    let t = s.w.battle.as_ref().unwrap().tabla(hoy, Tabla::Eventos, Periodo::Semana, 0);
    assert_eq!((t.len(), t[0].valor), (2, 1));
}

/// La colina: suma el que está solo, no los dos juntos ni un invisible, y se cobra por el tiempo.
#[test]
fn batalla_por_la_colina() {
    use ao_protocol::battle::zona;
    let mut s = Srv::nuevo();
    s.ajustar(|d| (d.colina.meta, d.colina.minimo_seg, d.colina.presencia_pct) = (10, 0, 0));
    let pjs: Vec<(i32, i16)> = ["Anita", "Betito"].iter().map(|n| s.pj(n, class::GUERRERO)).collect();
    let [azul, rojo] = s.evento_con(Modo::Colina, &pjs);
    let ((ca, ua), (_, ur)) = (azul[0], rojo[0]);
    let na = s.w.users[ua as usize].name.clone();
    assert_eq!(s.w.users[ua as usize].pos.map, 245);
    let l = s.leer(ca);
    assert!(l.dice("es un punto cada 5 segundos, y gana el que llega a 10"), "{l:?}");
    assert_eq!(objetivo(&l).unwrap().0, zona::LIBRE);
    s.segundos(5);
    assert_eq!(s.puntos(), [0, 0], "nadie adentro");
    s.a(ua, 45, 44);
    s.segundos(4);
    assert_eq!(s.puntos(), [0, 0]);
    s.segundos(1);
    assert_eq!(s.puntos(), [1, 0]);
    let l = s.leer(ca);
    assert!(l.dice("El equipo azul tiene la colina."), "{l:?}");
    assert_eq!(objetivo(&l).unwrap().0, 0);
    // Disputada: nadie suma. Afuera por una baldosa no disputa, ni si no se lo ve.
    s.a(ur, 53, 51);
    s.segundos(10);
    assert_eq!((s.puntos(), objetivo(&s.leer(ca)).unwrap().0), ([1, 0], zona::DISPUTADA));
    s.a(ur, 54, 51);
    s.segundos(5);
    assert_eq!(s.puntos(), [2, 0]);
    s.a(ur, 53, 51);
    s.w.users[ur as usize].flags.invisible = 1;
    s.segundos(5);
    assert_eq!(s.puntos(), [3, 0]);
    // Los dos solos y a la vista.
    s.w.users[ur as usize].flags.invisible = 0;
    s.a(ua, 40, 44);
    s.segundos(10);
    assert_eq!(s.puntos(), [3, 2]);
    s.a(ur, 60, 60);
    s.a(ua, 45, 44);
    let antes = s.oro(ua);
    s.segundos(35);
    let l = s.leer(ca);
    assert!(l.dice("Batalla por la colina: ganó el equipo azul, 10 a 2."), "{l:?}");
    // 40 por ganar, 30 por ser la primera del día y uno cada diez segundos de los 50 que la tuvo.
    assert_eq!(s.oro(ua) - antes, 75, "{l:?}");
    assert!(l.dice("5 monedas más por 50 segundos con la colina"), "{l:?}");
    assert_eq!([Dato::SegColina, Dato::GanadasColina].map(|x| s.total(&na, x)), [50, 1]);
    s.segundos(9);
    assert_eq!(s.w.users[ua as usize].pos.map, s.mapas().0);
}

/// Con un evento anunciado en su mapa, la batalla por equipos espera; y con más anotados que lugares,
/// el que queda afuera sale de la cola.
#[test]
fn el_evento_tiene_prioridad() {
    let mut s = Srv::nuevo();
    s.ajustar(|d| {
        (d.equipos.minimo, d.equipos.espera_seg) = (2, 1);
        d.bandera.maximo = 2;
    });
    s.son_las(10, 0);
    let pjs: Vec<(i32, i16)> = ["Anita", "Betito", "Carlita", "Danito", "Elenita"].iter().map(|n| s.pj(n, class::GUERRERO)).collect();
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cg, "BATTLE EVENTO BANDERA 2 1").dice("Lanzaste"));
    for (c, _) in &pjs[..2] {
        let l = s.comando(*c, "COLA EQUIPOS");
        assert!(l.dice("Empieza cuando termine el evento."), "{l:?}");
    }
    for (c, _) in &pjs[2..] {
        s.comando(*c, "COLA BANDERA");
    }
    s.segundos(50);
    assert!(s.w.battle.as_ref().unwrap().partidas.is_empty());
    s.segundos(12);
    let b = s.w.battle.as_ref().unwrap();
    assert_eq!(b.partidas.iter().map(|p| p.modo).collect::<Vec<_>>(), [Modo::Bandera], "la otra espera el mapa");
    assert!(b.evento.is_none());
    assert_eq!(b.colas.anotados.iter().map(|a| a.modo).collect::<Vec<_>>(), [Modo::Equipos; 2]);
    let l = s.leer(pjs[4].0);
    assert!(l.dice("El evento empezó y quedaste afuera"), "{l:?}");
    // Termina y arranca la otra.
    s.comando(pjs[2].0, "ABANDONAR");
    s.segundos(12);
    let b = s.w.battle.as_ref().unwrap();
    assert_eq!(b.partidas.iter().map(|p| p.modo).collect::<Vec<_>>(), [Modo::Equipos]);
}

// ------------------------------------------------------------------ 4.1 temporadas, 4.2 títulos

type Vitrina = (bool, String, i32, Vec<String>, Vec<(String, u8, i32)>);

/// La última vitrina de títulos que llegó: `(abrir, nombre, precio del nombre, temporada, artículos)`.
fn vitrina(l: &Leido) -> Option<Vitrina> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleVitrina { abrir, nombre, cambio_nombre, temporada, articulos } => Some((
            *abrir,
            nombre.clone(),
            *cambio_nombre,
            temporada.clone(),
            articulos.iter().map(|a| (a.nombre.clone(), a.estado, a.precio)).collect(),
        )),
        _ => None,
    })
}

/// El último color de nombre que le llegó de `ci`.
fn color(l: &Leido, ci: i16) -> Option<[u8; 3]> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleAdorno { char_index, rgb, .. } if *char_index == ci => Some(*rgb),
        _ => None,
    })
}

/// La última etiqueta (nombre y título) que le llegó de `ci`.
fn etiqueta(l: &Leido, ci: i16) -> Option<&str> {
    l.p.iter().rev().find_map(|p| match p {
        ServerPacket::UpdateTagAndStatus { char_index, tag, .. } if *char_index == ci => Some(tag.as_str()),
        ServerPacket::CharacterCreate { char_index, name, .. } if *char_index == ci => Some(name.as_str()),
        _ => None,
    })
}

/// La temporada termina sola el lunes a las 6: foto, títulos para los mejores, estadísticas de cero,
/// Elo a mitad de camino; el total, las monedas y el personaje no se tocan.
#[test]
fn termina_la_temporada() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12); // lunes al mediodía
    let desde = s.w.battle_fechas().dia;
    // Con el reloj ya puesto, un proceso nuevo empieza hoy la temporada 1.
    s.w.battle.as_mut().unwrap().temporada = ao_game::battle::temporada::Temporada { numero: 1, desde };
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, ub) = s.pj("Betito", class::MAGO);
    let hoy = s.w.battle_fechas();
    let pone = |s: &mut Srv, n: &str, mato: i64, elo: i32, jugo: i64| {
        let j = s.jugador(n);
        j.registro.sumar(hoy, Dato::Muertes, mato);
        j.registro.sumar(hoy, Dato::jugadas(Modo::Uno), jugo);
        j.registro.poner_elo(hoy, Modo::Uno, elo);
    };
    pone(&mut s, "Anita", 60, 1600, 12);
    pone(&mut s, "Betito", 49, 1700, 12);
    s.w.users[ua as usize].stats.gld = 777;
    let l = s.comando(ca, "TEMPORADA");
    assert!(l.dice("Temporada 1: empezó el") && l.dice("termina en 8 semanas, el lunes"), "{l:?}");

    // Un domingo, ocho semanas después, todavía no. El lunes a las 5:59 tampoco; a las 6, sí.
    hora.store(24 * 55 + 12, Ordering::SeqCst);
    s.segundos(1);
    hora.store(24 * 56 + 5, Ordering::SeqCst);
    s.segundos(1);
    assert_eq!(s.w.battle_fechas().temporada, 1);
    assert!(s.comando(ca, "TEMPORADA").dice("termina mañana"));
    hora.store(24 * 56 + 6, Ordering::SeqCst);
    s.segundos(1);
    let l = s.leer(ca);
    assert!(l.dice("terminó la temporada 1 y empezó la 2"), "{l:?}");
    assert!(l.dice("Gran verdugo T1, Anita (60 muertes). Campeón 1v1 T1, Betito (Elo 1.700)"), "{l:?}");
    assert!(l.dice("¡Ganaste Gran verdugo T1, Subcampeón 1v1 T1, Mejor Guerrero T1!"), "{l:?}");
    let hoy = s.w.battle_fechas();
    assert_eq!(hoy.temporada, 2);
    // Las etiquetas y el color de campeón se ven en el momento.
    let (cia, cib) = (s.w.users[ua as usize].ch.char_index, s.w.users[ub as usize].ch.char_index);
    assert_eq!((etiqueta(&l, cia), color(&l, cia)), (Some("Anita <Gran verdugo T1>"), Some([255, 205, 60])));
    assert_eq!((etiqueta(&l, cib), color(&l, cib)), (Some("Betito <Campeón 1v1 T1>"), Some([255, 205, 60])));
    let a = s.jugador("Anita");
    assert_eq!(Periodo::TODOS.map(|p| a.registro.de(p, hoy).map_or(-1, |n| n[Dato::Muertes])), [0, 0, 0, 60]);
    assert_eq!((a.registro.elo(hoy, Modo::Uno), s.oro(ua)), (1550, 777));
    // Betito no llegó a las 50 muertes: ni verdugo ni mejor mago.
    assert_eq!(s.jugador("Betito").adornos.titulos, ["Campeón 1v1 T1"]);
    let l = s.comando(cb, "TEMPORADA");
    assert!(l.dice("La temporada 1 terminó el") && l.dice("Campeón 1v1 T1: Betito"), "{l:?}");
    assert_eq!(s.registro("Battle-Temporadas.log").len(), 1);

    // Guardado: la que terminó queda en el personaje, la foto y el número nuevo en sus archivos, y un
    // proceso nuevo sigue en la temporada 2.
    let f = vb6compat::ini::ProfileFile::load(&s.save.join("Charfile/ANITA.chr"));
    assert_eq!((f.get("BATTLE_T1", "Muertes"), f.get("BATTLE_T1", "Elo1v1")), ("60".into(), "1600".into()));
    assert_eq!((f.get("BATTLE_T2", "Muertes"), f.get("BATTLE_T2", "Elo1v1")), ("0".into(), "1550".into()));
    let (save, m) = (s.save.clone(), format!("{:?}", s.mundo));
    let w = ao_server::build_world(&config("battle.toml", &save, &[("mundo", &m)])).unwrap();
    let b = w.battle.as_ref().unwrap();
    assert_eq!((b.temporada.numero, b.temporada.desde, b.pasadas.len()), (2, hoy.dia, 1));
    let t = b.pasadas[0].tabla(Tabla::Muertes, Periodo::Temporada, 0);
    assert_eq!(puestos(&t), vec![(1, "Anita", 60), (2, "Betito", 49)]);
    assert_eq!(b.jugadores["ANITA"].adornos.titulo, "Gran verdugo T1");
    assert!(b.pasadas[0].tabla(Tabla::Muertes, Periodo::Total, 0).is_empty(), "sólo la temporada");

    // La página muestra la que terminó.
    let p = ao_server::ranking_web::Pagina::new("Juego");
    p.publicar(b.foto(hoy), &b.pasadas);
    let h = p.html(p.pedido("1v1", "1"));
    assert!(h.contains("Temporada 1, del ") && h.contains("Campeón 1v1 T1</b> Betito") && h.contains("1.700"), "{h}");
    assert!(h.contains("temporada=1") && !h.contains("Se renueva"));
    let h = p.html(p.pedido("1v1", "9"));
    assert!(h.contains("· Temporada 2") && h.contains("Se renueva"), "la que no hay cae en la de ahora");
    let j: serde_json::Value = serde_json::from_slice(&p.json(p.pedido("monedas", "1"))).unwrap();
    assert_eq!((j["tabla"].as_str(), j["temporada"].as_i64(), j["filas"][0]["nombre"].as_str()), (Some("muertes"), Some(1), Some("Anita")));

    // En la temporada 3 los colores de campeón ya no se ven, y los títulos sí.
    s.w.users[ub as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cb, "BATTLE TEMPORADA").dice("Temporada 2: empezó"));
    assert!(s.comando(cb, "BATTLE TEMPORADA CERRAR").dice("escribí /BATTLE TEMPORADA CERRAR 2"));
    assert!(s.comando(cb, "BATTLE TEMPORADA CERRAR 1").dice("escribí /BATTLE TEMPORADA CERRAR 2"));
    let l = s.comando(cb, "BATTLE TEMPORADA CERRAR 2");
    assert!(l.dice("Terminó la temporada 2, con 0 premios. Empezó la 3."), "{l:?}");
    assert_eq!((etiqueta(&l, cia), color(&l, cia)), (Some("Anita <Gran verdugo T1>"), Some([0; 3])));

    // Si después se le descubre una trampa, pierde lo de esa temporada, también en la foto.
    let l = s.comando(cb, "BATTLE RESETSTATS Anita 1");
    assert_eq!(etiqueta(&l, cia), Some("Anita"), "{l:?}");
    assert!(s.jugador("Anita").adornos.titulos.is_empty());
    let b = s.w.battle.as_ref().unwrap();
    assert_eq!(puestos(&b.pasadas[0].tabla(Tabla::Muertes, Periodo::Temporada, 0)), vec![(1, "Betito", 49)]);
    assert!(b.pasadas[0].premios.iter().all(|p| p.nombre == "Betito"));
}

/// Si el proceso se corta en medio del cierre (personajes escritos, número no), al arrancar se cierra
/// otra vez y queda igual que si no se hubiera cortado.
#[test]
fn el_cierre_se_puede_repetir() {
    let mut s = Srv::nuevo();
    let (c, ui) = s.pj("Anita", class::GUERRERO);
    let hoy = s.w.battle_fechas();
    s.jugador("Anita").registro.sumar(hoy, Dato::Muertes, 80);
    s.jugador("Anita").registro.poner_elo(hoy, Modo::Dos, 1400);
    s.w.users[ui as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    s.jugador("Anita").ficha.staff = false;
    let estado = std::fs::read(s.save.join("Battle/Estado.dat")).unwrap();
    s.w.users[ui as usize].flags.privilegios = 0;
    s.salir(c);
    let cerrar = |w: &mut World| {
        let t = w.battle.as_ref().unwrap().temporada;
        let fin = t.fin(8);
        w.clock = Box::new(move || vb6compat::time::VbDateTime::from_unix(fin as i64 * 86_400 + 7 * 3600, 0));
        w.battle_segundo();
    };
    cerrar(&mut s.w);
    let chr = s.save.join("Charfile/ANITA.chr");
    let una = std::fs::read(&chr).unwrap();
    std::fs::write(s.save.join("Battle/Estado.dat"), estado).unwrap();
    let (save, m) = (s.save.clone(), format!("{:?}", s.mundo));
    let mut w = ao_server::build_world(&config("battle.toml", &save, &[("mundo", &m)])).unwrap();
    assert_eq!(w.battle.as_ref().unwrap().temporada.numero, 1);
    cerrar(&mut w);
    let b = w.battle.as_ref().unwrap();
    assert_eq!((b.temporada.numero, b.pasadas.len()), (2, 1));
    let leer = |b: &[u8]| vb6compat::encoding::decode_text_file(b);
    assert_eq!(leer(&std::fs::read(&chr).unwrap()), leer(&una));
    assert_eq!(b.jugadores["ANITA"].adornos.titulos, ["Gran verdugo T1", "Mejor Guerrero T1"]);
}

/// Títulos y colores que se compran, y ponerse y sacarse los que uno tiene.
#[test]
fn titulos_y_colores() {
    use ao_protocol::battle::articulo::*;
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    let cia = s.w.users[ua as usize].ch.char_index;
    let v = vitrina(&s.hablar(ca, 9012)).unwrap();
    assert_eq!((v.0, v.1.as_str(), v.2), (true, "Anita", 3000));
    assert!(v.3[0].starts_with("Temporada 1: empezó el"), "{v:?}");
    assert_eq!((v.4.len(), &v.4[0], &v.4[4]), (9, &("Verdugo".into(), EN_VENTA, 500), &("Celeste".into(), EN_VENTA, 1500)));
    assert!(s.comando(ca, "TITULOS COMPRAR TITULO Verdugo").dice("sale 500 y tenés 0"));
    s.w.users[ua as usize].stats.gld = 2300;
    assert!(s.comando(ca, "TITULOS COMPRAR TITULO Rey").dice("no está a la venta"));
    assert!(s.comando(ca, "TITULO Verdugo").dice("No tenés ese título"));
    let l = s.comando(ca, "TITULOS COMPRAR TITULO cazador de cabezas");
    assert!(l.dice("Compraste el título Cazador de cabezas por 2.000 monedas"), "{l:?}");
    assert_eq!(vitrina(&l).unwrap().4[0], ("Cazador de cabezas".into(), PUESTO, 2000));
    assert_eq!((s.oro(ua), s.jugador("Anita").total(Dato::Gastadas)), (300, 2000));
    assert!(s.comando(ca, "TITULOS COMPRAR TITULO Cazador de cabezas").dice("Ya lo tenés"));
    s.w.users[ua as usize].stats.gld = 1500;
    s.comando(ca, "TITULOS COMPRAR COLOR celeste");
    // El que está al lado lo ve; el que llega después, también; y se guarda.
    s.comando(ca, "TITULO nada");
    let l = {
        let _ = s.leer(cb);
        s.w.data(ca, &{
            let mut q = ByteQueue::with_capacity(usize::MAX);
            PaqueteExtraCliente::Comando { texto: "TITULO cazador de cabezas".into() }.encode(&mut q).unwrap();
            q.as_slice().to_vec()
        });
        s.leer(cb)
    };
    assert_eq!((etiqueta(&l, cia), color(&l, cia)), (Some("Anita <Cazador de cabezas>"), Some([120, 200, 255])));
    let (cc, _) = s.pj("Carlita", class::MAGO);
    s.segundos(1);
    let c = s.w.users[s.ui(cc) as usize].pos;
    s.w.warp_user_char(s.ui(cc), c.map, s.w.users[ua as usize].pos.x + 1, s.w.users[ua as usize].pos.y + 1, false).unwrap();
    let l = s.leer(cc);
    assert_eq!((etiqueta(&l, cia), color(&l, cia)), (Some("Anita <Cazador de cabezas>"), Some([120, 200, 255])), "{l:?}");
    let l = s.comando(ca, "COLOR NADA");
    assert_eq!((l.dice("Te sacaste el color."), color(&l, cia)), (true, Some([0; 3])));
    s.salir(ca);
    assert_eq!(s.guardado("Anita", "Titulo")[3], "Cazador de cabezas");
    assert_eq!((s.guardado("Anita", "Colores")[3].as_str(), s.guardado("Anita", "Color")[3].as_str()), ("Celeste", ""));
    assert_eq!(s.registro("Battle-Monedas.log").len(), 2);
}

/// Cambiar el nombre: se va todo con él (archivo, cuenta, ranking, amigos) y no se puede tomar uno
/// ajeno, ni en una pelea.
#[test]
fn cambiar_el_nombre() {
    let mut s = Srv::nuevo();
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    let (cb, _) = s.pj("Betito", class::MAGO);
    s.cuenta("otra", "clave");
    s.pj_del_mundo("Zoe", "otra");
    let hoy = s.w.battle_fechas();
    s.jugador("Anita").registro.sumar(hoy, Dato::Muertes, 7);
    std::fs::create_dir_all(s.save.join("Amigos")).unwrap();
    std::fs::write(s.save.join("Amigos/ANITA.txt"), "Carlita\r\n").unwrap();
    std::fs::write(s.save.join("Amigos/CARLITA.txt"), "Beto\r\nAnita\r\n").unwrap();
    for (n, dice) in [
        ("", "Sale 3.000 monedas"),
        ("anita", "Ya te llamás así"),
        ("Ani7a", "sólo letras"),
        ("Ñandu", "sólo letras"),
        ("Un Nombre Larguisimo Mas", "hasta 20"),
        ("betito", "Ya existe un personaje"),
        ("Zoe", "personaje del Mundo de otra cuenta"),
        ("Reina Ana", "No te alcanzan las monedas: sale 3.000 y tenés 0"),
    ] {
        let l = s.comando(ca, &format!("CAMBIARNOMBRE {n}"));
        assert!(l.dice(dice), "{n:?}: {l:?}");
    }
    s.w.users[ua as usize].stats.gld = 3100;
    s.al_coliseo(ca);
    assert!(s.comando(ca, "CAMBIARNOMBRE Reina Ana").dice("se cambia en la base"));
    s.ms.fetch_add(20_000, Ordering::SeqCst);
    s.comando(ca, "BASE");
    s.comando(ca, "COLA 1V1");
    assert!(s.comando(ca, "CAMBIARNOMBRE Reina Ana").dice("sin estar en una cola"));
    s.comando(ca, "COLA SALIR");
    let cia = s.w.users[ua as usize].ch.char_index;
    s.w.sociales.mutes.insert("ANITA".into(), i64::MAX);
    let l = s.comando(ca, "CAMBIARNOMBRE Reina Ana");
    assert!(s.w.sociales.mutes.remove("REINA ANA").is_some() && s.w.sociales.mutes.is_empty(), "el silencio sigue al nombre");
    assert!(l.dice("ahora te llamás Reina Ana") && l.dice("Anita ahora se llama Reina Ana"), "{l:?}");
    assert_eq!((etiqueta(&l, cia), vitrina(&l).unwrap().1.as_str(), s.oro(ua)), (Some("Reina Ana"), "Reina Ana", 100));
    let b = s.w.battle.as_ref().unwrap();
    assert!(!b.jugadores.contains_key("ANITA"));
    assert_eq!(puestos(&b.tabla(hoy, Tabla::Muertes, Periodo::Total, 0)), vec![(1, "Reina Ana", 7)]);
    assert!(!s.save.join("Charfile/ANITA.chr").exists());
    let leer = |p: &str| std::fs::read_to_string(s.save.join(p)).unwrap_or_default();
    assert_eq!((leer("Amigos/REINA ANA.txt").trim(), leer("Amigos/CARLITA.txt").trim()), ("Carlita", "Beto\r\nReina Ana"));
    assert!(s.registro("Battle-Nombres.log")[0].ends_with("Anita ahora se llama Reina Ana (3000 monedas)"));
    // Sale y entra con el nombre nuevo; el viejo lo puede usar otro.
    s.salir(ca);
    assert_eq!(s.guardado("Reina Ana", "Muertes")[3], "7");
    let c = s.cliente("10.0.0.1");
    let l = s.entrar_cuenta(c, "ctaanita", "clave");
    assert_eq!(l.personajes(), ["Reina Ana"]);
    let l = s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Reina Ana".into(), cuenta: "ctaanita".into() });
    assert!(l.p.contains(&ServerPacket::Logged), "{l:?}");
    s.salir(cb);
    s.cuenta("nueva", "clave");
    let c = s.cliente("10.0.0.2");
    s.entrar_cuenta(c, "nueva", "clave");
    let l = s.crear(c, "Anita", "nueva", class::MAGO, race::HUMANO, 1);
    assert!(l.p.contains(&ServerPacket::Logged), "{l:?}");
    assert_eq!(s.jugador("Anita").total(Dato::Muertes), 0);
}

// ------------------------------------------------------------------ 5.2 torneos, 5.4 auras

/// El último estado del torneo que recibió.
#[derive(Debug)]
struct VistaTorneo {
    abrir: bool,
    estado: u8,
    propio: u8,
    segundos: i16,
    pozo: i32,
    anotados: Vec<String>,
    cruces: Vec<ao_protocol::battle::CruceTorneo>,
}

fn torneo(l: &Leido) -> Option<VistaTorneo> {
    l.extra.iter().rev().find_map(|p| match p.clone() {
        PaqueteExtra::BattleTorneo { abrir, estado, propio, segundos, pozo, anotados, cruces, .. } => {
            Some(VistaTorneo { abrir, estado, propio, segundos, pozo, anotados, cruces })
        }
        _ => None,
    })
}

impl Srv {
    /// Un GM abre un torneo con esa inscripción y se anotan esos, cada uno con 500 monedas.
    fn torneo_con(&mut self, sale: i32, pjs: &[(i32, i16)]) -> i32 {
        let (cg, ug) = self.pj("Gemita", class::GUERRERO);
        self.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
        let l = self.comando(cg, &format!("BATTLE TORNEO {sale} 16 1"));
        assert!(l.dice("Abriste un torneo"), "{l:?}");
        for (c, u) in pjs {
            self.w.users[*u as usize].stats.gld = 500;
            let l = self.comando(*c, "TORNEO ANOTARME");
            assert!(l.dice("Estás en el torneo"), "{l:?}");
        }
        cg
    }

    /// `a` le gana a `b` la pelea que están jugando, dos rondas a cero.
    fn ganar_la_pelea(&mut self, a: i32, b: i32) {
        for _ in 0..2 {
            self.segundos(6);
            self.matar_en_partida(a, b);
            self.segundos(1);
        }
    }
}

/// Uno entero de cuatro: inscripción, llave, semifinales a la vez, final, pozo y vuelta a la base.
#[test]
fn torneo_entero() {
    use ao_protocol::battle::{estado_torneo, torneo_propio, SIN_RESULTADO};
    let mut s = Srv::nuevo();
    s.son_las(15, 0);
    let pjs: Vec<(i32, i16)> = ["Anita", "Betito", "Carlita", "Dardito"].map(|n| s.pj(n, class::GUERRERO)).to_vec();
    let base = s.mapas().0;
    let l = s.comando(pjs[0].0, "TORNEO ANOTARME");
    assert!(l.dice("Se juega todos los días a las 20 y la inscripción se abre 10 minutos antes"), "{l:?}");
    let v = torneo(&s.comando(pjs[0].0, "TORNEO")).unwrap();
    assert_eq!((v.abrir, v.estado, v.cruces.len()), (true, estado_torneo::NADA, 0));
    s.torneo_con(100, &pjs);
    assert_eq!(pjs.iter().map(|p| s.oro(p.1)).collect::<Vec<_>>(), [400; 4]);
    let v = torneo(&s.comando(pjs[3].0, "TORNEO VER")).unwrap();
    assert_eq!((v.abrir, v.estado, v.propio, v.pozo), (false, estado_torneo::INSCRIPCION, torneo_propio::ADENTRO, 360));
    assert_eq!(v.anotados, ["Anita", "Betito", "Carlita", "Dardito"]);
    assert!((50..=60).contains(&v.segundos), "{}", v.segundos);
    assert!(s.comando(pjs[0].0, "TORNEO ANOTARME").dice("Ya estás anotado"));
    // Se puede esperar en una cola: al empezar, sale.
    s.comando(pjs[0].0, "COLA 2V2");
    s.leer(pjs[0].0);
    s.segundos(60);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("empezó el torneo, con 4 jugadores y 360 monedas para el campeón"), "{l:?}");
    assert!(l.dice("Torneo, semifinal: te toca contra ") && l.dice("Saliste de la cola"), "{l:?}");
    let v = torneo(&l).unwrap();
    assert_eq!((v.estado, v.cruces.len(), v.cruces[0].gano), (estado_torneo::EN_JUEGO, 2, SIN_RESULTADO));
    assert!(s.comando(pjs[0].0, "COLA 1V1").dice("primero hay que terminar el torneo"));
    assert!(s.comando(pjs[0].0, "TORNEO SALIR").dice("El torneo ya empezó"));
    assert!(s.comando(pjs[0].0, "CAMBIARNOMBRE Otronombre").dice("cuando termine el torneo"));
    s.segundos(21);
    assert_eq!(s.w.battle.as_ref().unwrap().partidas.len(), 2, "las dos a la vez");
    let l = s.leer(pjs[0].0);
    assert!(l.dice("Torneo, semifinal: el que gana sigue."), "{l:?}");
    assert!(torneo(&l).unwrap().cruces.iter().all(|c| c.jugando));
    // Gana el primero de cada cruce.
    let quien = |s: &Srv, n: &str| *pjs.iter().find(|p| s.w.users[p.1 as usize].name == n).unwrap();
    let mut finalistas = Vec::new();
    for c in v.cruces {
        let [a, b] = [0, 1].map(|i| quien(&s, &c.nombres[i]));
        finalistas.push((a, b));
    }
    for (a, b) in &finalistas {
        s.w.users[a.1 as usize].stats.gld = 400;
        s.ganar_la_pelea(a.0, b.0);
    }
    let ((a, pa), (b, _)) = (finalistas[0], finalistas[1]);
    // Sin Elo, sin monedas por la partida y sin contar como arena jugada.
    let (na, npa) = (s.w.users[a.1 as usize].name.clone(), s.w.users[pa.1 as usize].name.clone());
    assert_eq!((s.elo(&na, Modo::Uno), s.oro(a.1), s.oro(pa.1)), (0, 400, 400));
    let v = torneo(&s.comando(pa.0, "TORNEO VER")).unwrap();
    assert_eq!(v.propio, torneo_propio::ELIMINADO);
    let l = s.comando(pa.0, "COLA 1V1");
    assert!(!l.dice("terminar el torneo"), "el eliminado puede hacer otra cosa: {l:?}");
    s.comando(pa.0, "COLA SALIR");
    s.segundos(12);
    s.leer(a.0);
    s.segundos(22);
    let l = s.leer(a.0);
    assert!(l.dice("Torneo, final: el que gana es el campeón."), "{l:?}");
    s.ganar_la_pelea(b.0, a.0);
    s.segundos(1);
    let nb = s.w.users[b.1 as usize].name.clone();
    assert_eq!(s.oro(b.1), 760);
    let v = torneo(&s.comando(b.0, "TORNEO VER")).unwrap();
    assert_eq!((v.estado, v.propio, v.cruces.len()), (estado_torneo::TERMINADO, torneo_propio::CAMPEON, 3));
    assert_eq!((v.cruces[2].ronda, v.cruces[2].jugando), (2, false));
    s.segundos(10);
    for p in &pjs {
        assert_eq!(s.w.users[p.1 as usize].pos.map, base);
    }
    let cuenta = |s: &mut Srv, n: &str| [Dato::JugadosTorneo, Dato::GanadosTorneo].map(|d| s.total(n, d));
    assert_eq!((cuenta(&mut s, &nb), cuenta(&mut s, &na), cuenta(&mut s, &npa)), ([1, 1], [1, 0], [1, 0]));
    let r = s.registro("Battle-Torneos.log");
    assert!(r.len() == 1 && r[0].contains(&format!("4 jugadores, pozo 400, ganó {nb}, premio 360")), "{r:?}");
    assert!(s.registro("Battle-Partidas.log")[0].contains(", torneo"));
    // Una inscripción que ya no se devuelve.
    s.salir(b.0);
    assert_eq!(s.guardado(&nb, "Inscripcion")[3], "0");
}

/// El que no aparece pierde, el que se borra o se desconecta antes cobra lo suyo, el que falta
/// monedas no entra, y si no se juntan o lo suspende un GM se devuelve todo.
#[test]
fn torneo_con_faltas() {
    use ao_protocol::battle::{estado_torneo, NINGUNO};
    let mut s = Srv::nuevo();
    s.son_las(15, 0);
    let pjs: Vec<(i32, i16)> = ["Anita", "Betito", "Carlita", "Dardito"].map(|n| s.pj(n, class::GUERRERO)).to_vec();
    let [a, b, c, d] = pjs[..] else { unreachable!() };
    let cg = s.torneo_con(100, &pjs);
    let l = s.comando(b.0, "TORNEO SALIR");
    assert!(l.dice("Cobraste 100 monedas: saliste del torneo y te devuelve la inscripción."), "{l:?}");
    assert_eq!((s.oro(b.1), torneo(&l).unwrap().anotados.len()), (500, 3));
    s.w.users[b.1 as usize].stats.gld = 99;
    assert!(s.comando(b.0, "TORNEO ANOTARME").dice("La inscripción sale 100 monedas y tenés 99."));
    s.segundos(60);
    let l = s.leer(a.0);
    assert!(l.dice("se suspendió el torneo: no se juntaron los que hacen falta."), "{l:?}");
    assert_eq!((s.oro(a.1), s.oro(c.1), s.oro(d.1)), (500, 500, 500));
    assert_eq!(torneo(&l).unwrap().estado, estado_torneo::NADA);
    // Comandos del GM.
    for (mal, porque) in [("x", "Va así"), ("-1", "de 0 a 100.000"), ("5 40", "de 2 a 32"), ("5 4 0", "de 1 a 60")] {
        let l = s.comando(cg, &format!("BATTLE TORNEO {mal}"));
        assert!(l.dice(porque), "{mal}: {l:?}");
    }
    assert!(s.comando(cg, "BATTLE TORNEO CANCELAR").dice("No hay ningún torneo"));
    assert!(s.comando(cg, "BATTLE TORNEO 50 3 1").dice("Abriste un torneo: 50 monedas, 3 cupos"));
    assert!(s.comando(cg, "BATTLE TORNEO").dice("Ya hay un torneo anunciado"));
    assert!(s.comando(cg, "TORNEO ANOTARME").dice("Los GMs no juegan"));
    for p in [a, c, d] {
        s.comando(p.0, "TORNEO ANOTARME");
    }
    s.w.users[b.1 as usize].stats.gld = 500;
    assert!(s.comando(b.0, "TORNEO ANOTARME").dice("El torneo está completo"));
    s.segundos(10);
    assert!(s.comando(cg, "BATTLE TORNEO CANCELAR").dice("Suspendiste"));
    assert_eq!((s.oro(a.1), s.oro(b.1)), (500, 500));

    // Anotado y desconectado antes de empezar: lo tiene al volver.
    assert!(s.comando(cg, "BATTLE TORNEO 100 16 1").dice("Abriste"));
    for p in &pjs {
        s.comando(p.0, "TORNEO ANOTARME");
    }
    s.salir(d.0);
    let g = ["Inscripcion", "PorCobrar"].map(|k| s.guardado("Dardito", k)[3].clone());
    assert_eq!(g, ["0", ""], "cobró antes de salir");
    let guardado = std::fs::read(s.save.join("Charfile/DARDITO.chr")).unwrap();
    assert!(vb6compat::encoding::decode_text_file(&guardado).contains("GLD=500"));
    let (e, _) = s.pj("Elsita", class::GUERRERO);
    let ue = s.ui(e);
    s.w.users[ue as usize].stats.gld = 100;
    assert!(s.comando(e, "TORNEO ANOTARME").dice("Estás en el torneo"));
    s.segundos(60);
    // Dos no están cuando les toca: uno pasa sin jugar y, si faltan los dos, ninguno.
    let v = torneo(&s.leer(a.0)).unwrap();
    assert_eq!(v.cruces.len(), 2);
    let quien = |n: &str| match n {
        "Anita" => a.0,
        "Betito" => b.0,
        "Carlita" => c.0,
        _ => e,
    };
    let [p, q] = [0, 1].map(|i| [0, 1].map(|k| v.cruces[i].nombres[k].clone()));
    for n in [&p[1], &q[0], &q[1]] {
        s.salir(quien(n));
    }
    let seguro = quien(&p[0]);
    s.leer(seguro);
    s.segundos(25);
    let l = s.leer(seguro);
    assert!(l.dice(&format!("{} no está conectado: se lo espera ", p[1])), "{l:?}");
    s.segundos(80);
    let l = s.leer(seguro);
    assert!(l.dice(&format!("{} pasa porque {} no se presentó.", p[0], p[1])), "{l:?}");
    assert!(l.dice("se presentaron."), "{l:?}");
    assert!(l.dice(&format!("¡{} ganó el torneo y se lleva 360 monedas!", p[0])), "{l:?}");
    let v = torneo(&l).unwrap();
    assert_eq!((v.estado, v.cruces[1].gano, v.cruces[2].nombres[1].as_str()), (estado_torneo::TERMINADO, NINGUNO, ""));
}

/// El del horario se anuncia, avisa y no se repite; el premio de uno que no está lo espera; y si el
/// servidor se reinicia por la mitad, al volver cobra la inscripción.
#[test]
fn torneo_a_su_hora_y_cobros() {
    let mut s = Srv::nuevo();
    s.son_las(19, 49);
    let (ca, ua) = s.pj("Anita", class::GUERRERO);
    s.w.users[ua as usize].stats.gld = 500;
    // El evento de las 19 ya pasó.
    s.w.battle.as_mut().unwrap().ultimo_evento = i64::MAX;
    s.segundos(61);
    let l = s.leer(ca);
    assert!(l.dice("¡Torneo de 1 contra 1 en 10 minutos! La inscripción sale 100 monedas"), "{l:?}");
    s.comando(ca, "TORNEO ANOTARME");
    s.segundos(302);
    assert!(s.leer(ca).dice("el torneo empieza en 5 minutos: un anotado y 90 monedas para el campeón"));
    // Queda en su archivo que pagó.
    assert_eq!(s.guardado("Anita", "Inscripcion")[3], "100");
    let archivo = s.save.join("Charfile/ANITA.chr");
    let anotada = std::fs::read(&archivo).unwrap();
    s.segundos(300);
    let l = s.leer(ca);
    assert!(l.dice("se suspendió el torneo") && l.dice("Cobraste 100 monedas"), "{l:?}");
    assert_eq!(s.oro(ua), 500);
    s.segundos(120);
    assert!(s.w.battle.as_ref().unwrap().torneo.is_none(), "el de las 20 no se repite");
    // Lo que se le debe a uno que no está.
    s.salir(ca);
    s.jugador("Anita").por_cobrar = vec![ao_game::battle::cobros::Cobro { monedas: 90, premio: true, motivo: "ganaste el torneo".into() }];
    let vuelve = |s: &mut Srv| {
        let c = s.cliente("10.0.0.1");
        s.entrar_cuenta(c, "ctaAnita", "clave");
        (c, s.enviar(c, &ClientPacket::LoginExistingChar { user_name: "Anita".into(), cuenta: "ctaAnita".into() }))
    };
    let (c, l) = vuelve(&mut s);
    assert!(l.dice("Cobraste 90 monedas: ganaste el torneo."), "{l:?}");
    let u = s.ui(c);
    assert_eq!((s.oro(u), s.jugador("Anita").por_cobrar.len()), (590, 0));
    assert_eq!(s.guardado("Anita", "PorCobrar")[3], "");
    // Se cortó el proceso con ella anotada: el archivo quedó como estaba y el torneo ya no existe.
    s.salir(c);
    std::fs::write(&archivo, anotada).unwrap();
    s.w.battle.as_mut().unwrap().jugadores.clear();
    let (c, l) = vuelve(&mut s);
    assert!(l.dice("Cobraste 100 monedas: el torneo no terminó y te devuelve la inscripción."), "{l:?}");
    let u = s.ui(c);
    assert_eq!(s.oro(u), 500);
    s.salir(c);
    let (c, l) = vuelve(&mut s);
    assert!(!l.dice("Cobraste") && s.oro(s.ui(c)) == 500, "una sola vez: {l:?}");
}

/// El aura de la semana: el lunes a las 6 la llevan los tres que más mataron, hasta el otro lunes; la
/// de la temporada, los tres primeros durante toda la siguiente. Se cambian y se sacan.
#[test]
fn auras_de_los_mejores() {
    use ao_protocol::battle::{articulo, aura};
    let mut s = Srv::nuevo();
    let hora = s.reloj(12); // lunes al mediodía
    let desde = s.w.battle_fechas().dia;
    s.w.battle.as_mut().unwrap().temporada = ao_game::battle::temporada::Temporada { numero: 1, desde };
    let nombres = ["Anita", "Betito", "Carlita", "Dardito", "Elsita"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    let ci = |s: &Srv, i: usize| s.w.users[pjs[i].1 as usize].ch.char_index;
    let ve = |l: &Leido, ci: i16| {
        l.extra.iter().rev().find_map(|p| match p {
            PaqueteExtra::BattleInsignia { char_index, aura, .. } if *char_index == ci => Some(*aura),
            _ => None,
        })
    };
    s.segundos(1); // la primera semana que ve no cierra ninguna
    let hoy = s.w.battle_fechas();
    for (n, m) in nombres.iter().zip([60, 25, 90, 19, 21]) {
        s.jugador(n).registro.sumar(hoy, Dato::Muertes, m);
    }
    // Uno que no está también la gana.
    s.salir(pjs[2].0);
    s.leer(pjs[0].0);
    hora.store(24 * 7 + 5, Ordering::SeqCst);
    s.segundos(1);
    assert!(!s.leer(pjs[0].0).dice("en la semana"), "todavía no son las 6");
    hora.store(24 * 7 + 6, Ordering::SeqCst);
    s.segundos(2);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("los que más mataron en la semana: Carlita (90), Anita (60), Betito (25)."), "{l:?}");
    assert!(l.dice("llevás su aura hasta el lunes"), "{l:?}");
    let ven = [0, 1, 3, 4].map(|i| ve(&l, ci(&s, i)));
    assert_eq!(ven, [Some(aura::SEMANA), Some(aura::SEMANA), Some(0), Some(0)]);
    assert_eq!(s.guardado("Carlita", "AuraSemana")[3], s.w.battle_fechas().semana.to_string());
    assert_eq!(s.registro("Battle-Semanas.log").len(), 1);
    // Se saca y se pone.
    let cia = ci(&s, 0);
    assert_eq!(ve(&s.comando(pjs[0].0, "AURA NADA"), cia), Some(0));
    assert!(s.comando(pjs[0].0, "AURA ORO").dice("No tenés esa aura"));
    let l = s.comando(pjs[0].0, "AURA SEMANA");
    assert!(l.dice("Llevás el aura de la semana.") && ve(&l, cia) == Some(aura::SEMANA), "{l:?}");
    let v = vitrina(&l).unwrap().4;
    assert!(v.contains(&("Aura de la semana".into(), articulo::PUESTO, 0)), "{v:?}");
    // Un cliente de antes no la conoce.
    s.w.users[pjs[0].1 as usize].cliente_nuevo_version = 20;
    let l = s.comando(pjs[0].0, "TITULOS VER");
    assert!(!vitrina(&l).unwrap().4.iter().any(|a| a.0.starts_with("Aura")) && ve(&l, cia).is_none());
    s.w.users[pjs[0].1 as usize].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;

    // A la otra semana nadie llegó: se van.
    hora.store(24 * 14 + 6, Ordering::SeqCst);
    s.segundos(2);
    let l = s.leer(pjs[1].0);
    assert!(!l.dice("en la semana") && ve(&l, cia) == Some(0), "{l:?}");

    // Termina la temporada, un lunes a la misma hora: oro para la primera, y nada para el cuarto.
    hora.store(24 * 56 + 6, Ordering::SeqCst);
    s.segundos(3);
    assert_eq!(s.w.battle_fechas().temporada, 2);
    let l = s.leer(pjs[1].0);
    assert_eq!([0, 1, 3].map(|i| ve(&l, ci(&s, i))), [Some(aura::PLATA), Some(0), Some(0)], "Betito no llegó a 50");
    assert_eq!(s.jugador("Carlita").adornos.aura_temporada, (2, aura::ORO));
    // El que llega después la ve.
    let c = s.cliente("10.0.9.9");
    s.cuenta("ctanueva", "clave");
    s.entrar_cuenta(c, "ctanueva", "clave");
    let l = s.crear(c, "Nuevita", "ctanueva", class::MAGO, race::HUMANO, 1);
    assert_eq!((ve(&l, cia), ve(&l, ci(&s, 1))), (Some(aura::PLATA), None), "sólo de los que tienen");
}

/// Lo último que se supo de la guerra de bandos.
struct VistaBandos {
    abrir: bool,
    propio: u8,
    puede: [bool; 2],
    dias: u8,
    puntos: [i32; 2],
    semanas: [u8; 2],
    miembros: [i16; 2],
    aporte: i32,
    hoy: i32,
    anterior: String,
    mejores: [Vec<(String, i32)>; 2],
}

fn bandos(l: &Leido) -> Option<VistaBandos> {
    l.extra.iter().rev().find_map(|p| match p.clone() {
        PaqueteExtra::BattleBandos { abrir, propio, puede, dias, puntos, semanas, miembros, aporte, hoy, anterior, mejores, .. } => {
            Some(VistaBandos { abrir, propio, puede, dias, puntos, semanas, miembros, aporte, hoy, anterior, mejores })
        }
        _ => None,
    })
}

fn bando_de(l: &Leido, ci: i16) -> Option<u8> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleInsignia { char_index, bando, .. } if *char_index == ci => Some(*bando),
        _ => None,
    })
}

/// La guerra de bandos: elegir, cambiarse, sumar matando a los del otro, cobrar el lunes y el título de
/// la temporada.
#[test]
fn guerra_de_bandos() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12); // lunes al mediodía
    let desde = s.w.battle_fechas().dia;
    s.w.battle.as_mut().unwrap().temporada = ao_game::battle::temporada::Temporada { numero: 1, desde };
    s.segundos(1);
    let nombres = ["Anita", "Betito", "Carlita", "Dardito", "Elsita"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    let cia = s.w.users[pjs[0].1 as usize].ch.char_index;
    let v = bandos(&s.comando(pjs[0].0, "BANDO")).unwrap();
    assert_eq!((v.abrir, v.propio, v.puede, v.dias, v.puntos), (true, 0, [true; 2], 7, [0; 2]));
    assert!(s.comando(pjs[0].0, "BANDO ROJO").dice("/BANDO ALBA o /BANDO OCASO"));
    let l = s.comando(pjs[0].0, "BANDO ALBA");
    assert!(l.dice("Sos del Alba."), "{l:?}");
    let v = bandos(&l).unwrap();
    assert_eq!((v.abrir, v.propio, v.puede, v.miembros), (false, 1, [false, true], [1, 0]));
    assert_eq!(bando_de(&l, cia), Some(1), "se ve al lado del nombre");
    assert_eq!(s.guardado("Anita", "Bando")[3], "1");
    assert!(s.comando(pjs[0].0, "BANDO alba").dice("Ya sos del Alba"));
    // El que ya le lleva tres al otro no recibe más.
    s.comando(pjs[1].0, "BANDO ALBA");
    s.comando(pjs[2].0, "BANDO ALBA");
    let l = s.comando(pjs[3].0, "BANDO ALBA");
    assert!(l.dice("El Alba ya tiene más gente: por ahora sólo se puede entrar al Ocaso."), "{l:?}");
    assert_eq!(bandos(&l).unwrap().puede, [false, true]);
    s.comando(pjs[3].0, "BANDO OCASO");
    // Cambiarse sale, y hay que confirmarlo.
    s.w.users[pjs[2].1 as usize].stats.gld = 999;
    assert!(s.comando(pjs[2].0, "BANDO OCASO").dice("sale 1.000 monedas y lo que aportaste se pierde"));
    assert!(s.comando(pjs[2].0, "BANDO OCASO SI").dice("No te alcanzan las monedas"));
    s.w.users[pjs[2].1 as usize].stats.gld = 1500;
    let hoy = s.w.battle_fechas();
    s.jugador("Carlita").bando.aporte.sumar(hoy, 9, 60);
    let l = s.comando(pjs[2].0, "BANDO OCASO SI");
    assert!(l.dice("Sos del Ocaso."), "{l:?}");
    let v = bandos(&l).unwrap();
    assert_eq!((s.oro(pjs[2].1), v.propio, v.aporte, v.hoy, v.miembros), (500, 2, 0, 9, [2, 2]));

    // Matar a uno del otro suma; a uno del mismo o a uno sin bando, no.
    for (c, _) in &pjs {
        s.al_coliseo(*c);
    }
    assert!(s.matar_y_volver(pjs[0].0, pjs[3].0).dice("Y 1 punto para el Alba."));
    assert!(!s.matar_y_volver(pjs[0].0, pjs[1].0).dice("para el Alba"));
    assert!(!s.matar_y_volver(pjs[0].0, pjs[4].0).dice("para el Alba"));
    assert!(!s.matar_y_volver(pjs[4].0, pjs[0].0).dice("para el"));
    let v = bandos(&s.comando(pjs[0].0, "BANDO VER")).unwrap();
    assert_eq!((v.puntos, v.aporte, v.mejores), ([1, 0], 1, [vec![("Anita".into(), 1)], vec![]]));

    // El lunes: gana el Alba. Cobra la que aportó 20, y el que está desconectado al volver.
    for (n, m) in [("Anita", 25), ("Betito", 19), ("Carlita", 30)] {
        s.jugador(n).bando.aporte.sumar(hoy, m, 100);
    }
    let antes = [0, 1, 2].map(|i| s.oro(pjs[i].1));
    s.leer(pjs[0].0);
    hora.store(24 * 7 + 6, Ordering::SeqCst);
    s.segundos(2);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("guerra de bandos: el Alba ganó la semana, 45 a 30. Cobra uno, 200 monedas."), "{l:?}");
    assert!(l.dice("el Alba ganó la semana de la guerra de bandos"), "{l:?}");
    assert_eq!([0, 1, 2].map(|i| s.oro(pjs[i].1) - antes[i]), [200, 0, 0]);
    let v = bandos(&s.comando(pjs[0].0, "BANDO VER")).unwrap();
    assert_eq!((v.puntos, v.semanas, v.dias), ([0; 2], [1, 0], 7));
    assert_eq!(v.anterior, "La semana pasada ganó el Alba, 45 a 30.");
    // Empatan: cobran los dos, aunque uno se haya ido.
    let hoy = s.w.battle_fechas();
    for n in ["Betito", "Carlita"] {
        s.jugador(n).bando.aporte.sumar(hoy, 22, 60);
    }
    s.salir(pjs[2].0);
    let antes = s.oro(pjs[1].1);
    hora.store(24 * 14 + 6, Ordering::SeqCst);
    s.segundos(2);
    assert!(s.leer(pjs[0].0).dice("la semana terminó empatada en 22. Cobran 2, 100 monedas cada uno."));
    assert_eq!(s.oro(pjs[1].1) - antes, 100);
    assert_eq!(s.registro("Battle-Bandos.log").iter().filter(|l| l.contains(" semana ")).count(), 2);
    // Sin puntos no se cierra nada.
    hora.store(24 * 21 + 6, Ordering::SeqCst);
    s.segundos(2);
    assert!(!s.leer(pjs[0].0).dice("guerra de bandos"));

    // Al arrancar se lee lo guardado.
    let antes = s.w.battle.as_ref().unwrap().guerra.clone();
    s.w.battle.as_mut().unwrap().guerra = Default::default();
    s.w.battle_leer_guerra();
    assert_eq!(s.w.battle.as_ref().unwrap().guerra, antes);

    // Termina la temporada: el título es para los del Alba que aportaron lo suficiente.
    let hoy = s.w.battle_fechas();
    s.jugador("Anita").bando.aporte.sumar(hoy, 60, 60);
    s.leer(pjs[0].0);
    hora.store(24 * 56 + 6, Ordering::SeqCst);
    s.segundos(3);
    assert_eq!(s.w.battle_fechas().temporada, 2);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("el Alba ganó la guerra de bandos de la temporada, 1 semana a 0"), "{l:?}");
    let titulos = |s: &mut Srv, n: &str| s.guardado(n, "Titulos")[3].contains("Héroe del Alba T1");
    assert!(titulos(&mut s, "Anita") && !titulos(&mut s, "Betito"));
    let v = bandos(&s.comando(pjs[0].0, "BANDO VER")).unwrap();
    assert_eq!((v.propio, v.puede, v.semanas), (0, [true; 2], [0; 2]), "se elige otra vez");
}

/// Los sábados a las 21: la cola es sólo para los que tienen bando, cada uno va a su lado y el que gana
/// suma para la semana.
#[test]
fn batalla_de_bandos() {
    let mut s = Srv::nuevo();
    s.son_las(5 * 24 + 20, 49);
    s.ajustar(|d| {
        d.equipos.meta = 1;
        d.bandos.jugadores = 4;
    });
    let nombres = ["Anita", "Betito", "Carlita", "Dardito", "Elsita", "Fabito"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    for (i, (c, _)) in pjs.iter().enumerate().take(5) {
        s.comando(*c, if [1, 3].contains(&i) { "BANDO OCASO" } else { "BANDO ALBA" });
    }
    assert!(s.comando(pjs[0].0, "COLA BANDOS").dice("Todavía no se abrió la inscripción de la batalla de bandos"));
    s.segundos(61);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("¡Evento! Batalla de bandos: el Alba contra el Ocaso, en 10 minutos, desde 2 contra 2. Anotate en Partidas o con /COLA BANDOS."), "{l:?}");
    assert_eq!(evento(&l).unwrap().0, ao_protocol::battle::EVENTO_BANDOS);
    let l = s.comando(pjs[5].0, "COLA EQUIPOS");
    assert!(l.dice("es la batalla de bandos y primero hay que elegir uno con /BANDO"), "{l:?}");
    for (i, t) in [(0, "falta 1 del Alba y 2 del Ocaso"), (1, "falta 1 del Alba y 1 del Ocaso"), (2, "falta 1 del Ocaso"), (4, "falta 1 del Ocaso")] {
        let l = s.comando(pjs[i].0, "COLA BANDOS");
        assert!(l.dice(&format!("Estás en la cola de Batalla de bandos. Todavía {t}. Empieza en 10 minutos.")), "{l:?}");
    }
    // Tres contra uno no alcanza: se espera al que falta. Mientras, se mueven.
    for _ in 0..3 {
        s.segundos(200);
        let ahora = s.ms.load(Ordering::SeqCst);
        nombres.iter().for_each(|n| s.jugador(n).actuo = Some(ahora));
    }
    s.segundos(1);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("Batalla de bandos: falta 1 del Ocaso. Se espera hasta 5 minutos."), "{l:?}");
    s.comando(pjs[3].0, "COLA EQUIPOS");
    s.segundos(1);
    let p = s.w.battle.as_ref().unwrap().partidas[0].clone();
    let lado = |e: usize| p.miembros.iter().filter(|m| m.equipo == e).map(|m| m.nombre.as_str()).collect::<Vec<_>>();
    assert!(p.bandos && s.w.battle.as_ref().unwrap().evento.is_none());
    assert_eq!((lado(0), lado(1)), (vec!["Anita", "Carlita"], vec!["Betito", "Dardito"]), "la que llegó después queda afuera");
    let l = s.leer(pjs[1].0);
    assert!(l.dice("Peleás por el Ocaso, el equipo rojo."), "{l:?}");
    s.segundos(130);
    s.matar_en_partida(pjs[0].0, pjs[1].0);
    s.segundos(1);
    let l = s.leer(pjs[0].0);
    assert!(l.dice("batalla de bandos: ganó el Alba, 1 a 0. Suma 100 puntos para la semana."), "{l:?}");
    assert!(l.dice("8 puntos para el Alba"), "{l:?}");
    let v = bandos(&s.comando(pjs[0].0, "BANDO VER")).unwrap();
    assert_eq!((v.puntos, v.aporte, v.dias), ([117, 0], 9, 2), "100, la muerte y 8 de cada uno");
    // El domingo no hay otra.
    s.son_las(6 * 24 + 20, 55);
    s.segundos(2);
    assert!(s.w.battle.as_ref().unwrap().evento.is_none());
    // Un GM la lanza cuando quiere.
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cg, "BANDO ALBA").dice("Los GMs no eligen bando"));
    assert!(s.comando(cg, "BATTLE EVENTO BANDOS").dice("Lanzaste: Batalla de bandos, con 4 jugadores o más."));
    assert!(s.comando(cg, "BATTLE EVENTO CANCELAR").dice("Suspendiste: Batalla de bandos."));
}

// ------------------------------------------------------------------ 5.3 clanes

/// Lo último que se supo de los clanes.
#[derive(Debug)]
struct VistaClan {
    abrir: bool,
    propio: String,
    rango: u8,
    miembros: Vec<ao_protocol::battle::MiembroClan>,
    pedidos: Vec<String>,
    invitaciones: Vec<String>,
    pedido: String,
    desafio: ao_protocol::battle::DesafioClan,
    tabla: Vec<ao_protocol::battle::FilaClan>,
    logros: Vec<String>,
}

impl VistaClan {
    fn quienes(&self) -> Vec<(&str, u8)> {
        self.miembros.iter().map(|m| (m.nombre.as_str(), m.rango)).collect()
    }
}

fn clan(l: &Leido) -> VistaClan {
    let v = l.extra.iter().rev().find_map(|p| match p.clone() {
        PaqueteExtra::BattleClan { abrir, propio, rango, miembros, pedidos, invitaciones, pedido, desafio, tabla, logros, .. } => {
            Some(VistaClan { abrir, propio, rango, miembros, pedidos, invitaciones, pedido, desafio, tabla, logros })
        }
        _ => None,
    });
    v.unwrap_or_else(|| panic!("no llegó el clan: {l:?}"))
}

fn clan_a_la_vista(l: &Leido, ci: i16) -> Option<String> {
    l.extra.iter().rev().find_map(|p| match p {
        PaqueteExtra::BattleInsignia { char_index, clan, .. } if *char_index == ci => Some(clan.clone()),
        _ => None,
    })
}

/// Fundar un clan, que entre gente invitada o pidiéndolo, los rangos, irse, el chat, los nombres que
/// cambian, los personajes que se borran, los GMs y lo que queda guardado.
#[test]
fn clanes_del_battle() {
    use ao_protocol::battle::rango_clan::*;
    let mut s = Srv::nuevo();
    let nombres = ["Anita", "Betito", "Carlita", "Dardito", "Elsita"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    let c = pjs.map(|p| p.0);
    let ver = |s: &mut Srv, i: usize| clan(&s.comando(c[i], "CLAN VER"));
    let v = clan(&s.comando(c[0], "CLAN"));
    assert_eq!((v.abrir, v.propio.as_str(), v.rango, v.tabla.len()), (true, "", NINGUNO, 0));

    // Fundar.
    s.w.users[pjs[0].1 as usize].stats.gld = 1499;
    assert!(s.comando(c[0], "CLAN FUNDAR Los Halcones").dice("sale 1.500 y tenés 1.499"));
    s.w.users[pjs[0].1 as usize].stats.gld = 1600;
    for malo in ["", "Ab", "Halcones 1", "Los <b>", "Ñandúes"] {
        assert!(s.comando(c[0], &format!("CLAN FUNDAR {malo}")).dice("El nombre del clan lleva sólo letras"), "{malo}");
    }
    let l = s.comando(c[0], "CLAN FUNDAR Los Halcones");
    assert!(l.dice("Fundaste Los Halcones.") && l.dice("Battle> Anita fundó el clan Los Halcones."), "{l:?}");
    assert_eq!(s.oro(pjs[0].1), 100);
    assert_eq!(clan_a_la_vista(&l, s.w.users[pjs[0].1 as usize].ch.char_index).as_deref(), Some("Los Halcones"));
    let v = clan(&l);
    assert_eq!((v.abrir, v.propio.as_str(), v.rango, v.quienes()), (false, "Los Halcones", LIDER, vec![("Anita", LIDER)]));
    assert_eq!((v.tabla[0].nombre.as_str(), v.tabla[0].elo, v.tabla[0].conectados), ("Los Halcones", 1500, 1));
    s.w.users[pjs[1].1 as usize].stats.gld = 5000;
    assert!(s.comando(c[1], "CLAN FUNDAR los halcones").dice("Ya hay un clan con ese nombre"));
    assert_eq!(s.oro(pjs[1].1), 5000);

    // Con invitación, y el que no quiere.
    assert!(s.comando(c[1], "CLAN INVITAR Carlita").dice("No estás en ningún clan"));
    assert!(s.comando(c[0], "CLAN INVITAR Betito").dice("Invitaste a Betito."));
    assert!(s.comando(c[0], "CLAN INVITAR Betito").dice("ya tiene una invitación"));
    assert!(s.comando(c[0], "CLAN INVITAR Nadie").dice("Nadie no está conectado"));
    assert_eq!(ver(&mut s, 1).invitaciones, ["Los Halcones"]);
    let l = s.comando(c[1], "CLAN ENTRAR Los Halcones");
    assert!(l.dice("Betito entró a Los Halcones."), "{l:?}");
    let v = clan(&l);
    assert_eq!((v.rango, v.quienes(), v.invitaciones.len()), (MIEMBRO, vec![("Anita", LIDER), ("Betito", MIEMBRO)], 0));
    s.comando(c[0], "CLAN INVITAR Carlita");
    assert!(s.comando(c[2], "CLAN NOENTRAR Los Halcones").dice("Rechazaste la invitación"));
    assert!(s.comando(c[2], "CLAN NOENTRAR Los Halcones").dice("No tenés ninguna invitación"));

    // Pidiéndolo: lo acepta un oficial aunque el que pidió se haya ido.
    let l = s.comando(c[2], "CLAN ENTRAR los halcones");
    assert!(l.dice("Le pediste entrar a Los Halcones."), "{l:?}");
    assert_eq!(clan(&l).pedido, "Los Halcones");
    assert!(ver(&mut s, 1).pedidos.is_empty(), "un miembro no ve los pedidos");
    assert!(s.comando(c[1], "CLAN ACEPTAR Carlita").dice("Eso lo hacen el líder y los oficiales"));
    assert_eq!(ver(&mut s, 0).pedidos, ["Carlita"]);
    assert!(s.comando(c[1], "CLAN OFICIAL Betito").dice("Eso lo hace sólo el líder"));
    assert!(s.comando(c[0], "CLAN OFICIAL Betito").dice("Betito es oficial del clan"));
    s.salir(c[2]);
    let l = s.comando(c[1], "CLAN ACEPTAR Carlita");
    assert!(l.dice("Carlita entró a Los Halcones."), "{l:?}");
    let v = clan(&l);
    assert_eq!(v.quienes(), [("Anita", LIDER), ("Betito", OFICIAL), ("Carlita", MIEMBRO)]);
    assert_eq!(v.miembros.iter().map(|m| m.conectado).collect::<Vec<_>>(), [true, true, false]);
    // El que pide y al que después invitan entra de una.
    s.comando(c[3], "CLAN ENTRAR Los Halcones");
    assert!(s.comando(c[0], "CLAN INVITAR Dardito").dice("Dardito entró a Los Halcones."));
    s.comando(c[4], "CLAN ENTRAR Los Halcones");
    assert!(s.comando(c[0], "CLAN RECHAZAR Elsita").dice("Rechazaste a Elsita."));

    // Hablar, y quiénes están.
    let l = s.enviar(c[1], &ClientPacket::GuildMessage { chat: "hola".into() });
    assert!(l.p.contains(&ServerPacket::GuildChat { chat: "Betito> hola".into() }), "{l:?}");
    assert!(s.enviar(c[4], &ClientPacket::GuildMessage { chat: "hola".into() }).dice("No estás en ningún clan"));
    assert!(s.enviar(c[1], &ClientPacket::GuildOnline).dice("Conectados de tu clan: Anita, Betito, Dardito."));

    // Echar: sólo a los de menos rango.
    assert!(s.comando(c[1], "CLAN ECHAR Anita").dice("tiene tu mismo rango o más"));
    assert!(s.comando(c[1], "CLAN ECHAR Dardito").dice("Betito sacó del clan a Dardito."));
    assert_eq!(ver(&mut s, 3).propio, "");

    // Con otro nombre sigue siendo del clan.
    s.w.users[pjs[1].1 as usize].stats.gld = 5000;
    let l = s.comando(c[1], "CAMBIARNOMBRE Bruno");
    assert!(l.dice("ahora te llamás Bruno"), "{l:?}");
    assert_eq!(ver(&mut s, 0).quienes(), [("Anita", LIDER), ("Bruno", OFICIAL), ("Carlita", MIEMBRO)]);

    // Ceder el mando, y que el líder se vaya: sigue el oficial.
    s.comando(c[0], "CLAN LIDER Bruno");
    assert_eq!(ver(&mut s, 0).quienes(), [("Bruno", LIDER), ("Anita", OFICIAL), ("Carlita", MIEMBRO)]);
    let l = s.enviar(c[1], &ClientPacket::GuildLeave);
    assert!(l.dice("Saliste de Los Halcones."), "{l:?}");
    assert_eq!(clan(&l).propio, "");
    assert_eq!(ver(&mut s, 0).quienes(), [("Anita", LIDER), ("Carlita", MIEMBRO)]);

    // Queda guardado.
    let antes = s.w.battle.as_ref().unwrap().clanes.lista.clone();
    let leido: ao_game::battle::clanes::Clanes = serde_json::from_slice(&std::fs::read(s.save.join("Battle/clanes.json")).unwrap()).unwrap();
    assert_eq!((leido.lista.len(), &leido.lista), (1, &antes));

    // Un GM lo mira, le cambia el nombre y lo termina.
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    assert!(s.comando(cg, "CLAN FUNDAR Gemas").dice("Los GMs no entran en clanes"));
    assert!(s.comando(cg, "BATTLE CLAN Los+Halcones").dice("2 miembros: Anita (líder), Carlita."));
    assert!(s.comando(cg, "BATTLE CLAN Otros").dice("No hay ningún clan que se llame Otros"));
    assert!(s.comando(cg, "BATTLE CLAN NOMBRE Los+Halcones Los+Buenos").dice("Los Halcones ahora se llama Los Buenos."));
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::CONSEJERO;
    assert!(s.comando(cg, "BATTLE CLAN DISOLVER Los+Buenos").dice("hay que ser Dios"));
    assert_eq!(ver(&mut s, 0).propio, "Los Buenos");
    assert!(s.comando(c[0], "CLAN DISOLVER").dice("Si estás seguro: /CLAN DISOLVER SI"));
    let l = s.comando(c[0], "CLAN DISOLVER SI");
    assert!(l.dice("Anita terminó el clan Los Buenos."), "{l:?}");
    assert_eq!((clan(&l).propio.as_str(), clan(&l).tabla.len()), ("", 0));

    // Al que borra su personaje no lo cuentan más, y sin nadie se termina.
    s.w.users[pjs[4].1 as usize].stats.gld = 1500;
    s.comando(c[4], "CLAN FUNDAR Sola");
    assert_eq!(s.w.battle.as_ref().unwrap().clanes.lista.len(), 1);
    s.salir(c[4]);
    let k = s.cliente("10.0.0.77");
    s.entrar_cuenta(k, "ctaElsita", "clave");
    s.comando(k, "BORRARPJ Elsita|clave");
    assert!(s.w.battle.as_ref().unwrap().clanes.lista.is_empty(), "{:?}", s.w.battle.as_ref().unwrap().clanes.lista);
    assert!(s.registro("Battle-Clanes.log").len() >= 10);
}

/// Los puntos de los clanes: matar a uno de afuera, el tope del día, el que se va, la semana, el líder
/// que no juega más y el título de la temporada.
#[test]
fn puntos_de_los_clanes() {
    let mut s = Srv::nuevo();
    let hora = s.reloj(12); // lunes al mediodía
    let desde = s.w.battle_fechas().dia;
    s.w.battle.as_mut().unwrap().temporada = ao_game::battle::temporada::Temporada { numero: 1, desde };
    s.segundos(1);
    let nombres = ["Anita", "Betito", "Carlita", "Dardito"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    let c = pjs.map(|p| p.0);
    for (i, n) in [(0, "Halcones"), (2, "Lobos")] {
        s.w.users[pjs[i].1 as usize].stats.gld = 1500;
        s.comando(c[i], &format!("CLAN FUNDAR {n}"));
        s.comando(c[i], &format!("CLAN INVITAR {}", nombres[i + 1]));
        assert!(s.comando(c[i + 1], &format!("CLAN ENTRAR {n}")).dice("entró a"));
    }
    for c in c {
        s.al_coliseo(c);
    }
    assert!(s.matar_y_volver(c[0], c[2]).dice("Y 1 punto para tu clan."));
    assert!(!s.matar_y_volver(c[0], c[1]).dice("para tu clan"), "es del mismo");
    let puntos = |s: &mut Srv| {
        let v = clan(&s.comando(c[0], "CLAN VER"));
        v.tabla.iter().map(|f| (f.nombre.clone(), f.semana, f.temporada)).collect::<Vec<_>>()
    };
    assert_eq!(puntos(&mut s), [("Halcones".into(), 1, 1), ("Lobos".into(), 0, 0)]);
    // Con el tope del día no entra más.
    let hoy = s.w.battle_fechas();
    s.jugador("Anita").clan_aporte.sumar(hoy, 100, 60);
    s.ms.fetch_add(3_700_000, Ordering::SeqCst);
    assert!(!s.matar_y_volver(c[0], c[2]).dice("para tu clan"));
    // Lo que sumó queda en el clan aunque se vaya, y en otro arranca de cero pero con el tope gastado.
    s.salir(c[1]);
    s.segundos(1);
    let l = s.comando(c[0], "CLAN SALIR");
    assert!(l.dice("Saliste de Halcones."), "{l:?}");
    assert_eq!(puntos(&mut s)[0], ("Halcones".into(), 1, 1));
    s.comando(c[0], "CLAN ENTRAR Lobos");
    assert!(s.comando(c[2], "CLAN ACEPTAR Anita").dice("Anita entró a Lobos."));
    let j = s.jugador("Anita").clan_aporte.clone();
    let mut otro = j.clone();
    assert_eq!(otro.sumar(hoy, 5, 60), 0, "{j:?}");
    assert_eq!(s.guardado("Anita", "ClanAporte")[3].split(',').take(4).collect::<Vec<_>>(), ["0", "0", "0", "0"]);

    // El lunes se cuenta cuál sumó más.
    s.leer(c[2]);
    hora.store(24 * 7 + 6, Ordering::SeqCst);
    s.segundos(2);
    let l = s.leer(c[2]);
    assert!(l.dice("el clan de la semana es Halcones, con 1 puntos."), "{l:?}");
    assert_eq!(puntos(&mut s)[0], ("Halcones".into(), 0, 1));

    // El líder de los Lobos no juega más: al mes sigue otro.
    let hoy = s.w.battle_fechas();
    s.w.battle.as_mut().unwrap().clanes.lista[1].puntos.sumar(hoy, 90, 1000);
    s.jugador("Dardito").clan_aporte.sumar(hoy, 60, 60);
    s.salir(c[2]);
    for sem in [2, 3, 4, 5] {
        hora.store(24 * 7 * sem + 6, Ordering::SeqCst);
        s.segundos(2);
        s.al_coliseo(c[3]);
        s.segundos(2);
        s.comando(c[3], "BASE");
    }
    hora.store(24 * 7 * 6 + 6, Ordering::SeqCst);
    s.leer(c[3]);
    s.segundos(2);
    let v = clan(&s.comando(c[3], "CLAN VER"));
    assert_eq!(v.rango, ao_protocol::battle::rango_clan::LIDER, "{v:?}");

    // Termina la temporada: gana el que más sumó, y el título es para los que aportaron.
    s.w.battle.as_mut().unwrap().clanes.lista[1].elo = 1700;
    s.leer(c[3]);
    hora.store(24 * 56 + 6, Ordering::SeqCst);
    s.segundos(3);
    assert_eq!(s.w.battle_fechas().temporada, 2);
    let l = s.leer(c[3]);
    assert!(l.dice("el mejor clan de la temporada fue Lobos, con 90 puntos"), "{l:?}");
    // La foto de la temporada los guarda como terminaron, y se ven en la página.
    let pasada = s.w.battle.as_ref().unwrap().pasadas.last().cloned().unwrap();
    assert_eq!(pasada.clanes.iter().map(|c| (c.nombre.as_str(), c.temporada, c.elo)).collect::<Vec<_>>(), [("Lobos", 90, 1700), ("Halcones", 1, 1500)]);
    let hoy = s.w.battle_fechas();
    let b = s.w.battle.as_ref().unwrap();
    let web = ao_server::ranking_web::Pagina::new("Juego");
    web.publicar(b.foto(hoy), &b.pasadas);
    let (ahora, antes) = (web.html(web.pedido("", "")), web.html(web.pedido("", "1")));
    assert!(!ahora.contains("Clanes de la temporada"), "en la nueva todavía no hizo nada ninguno");
    assert!(antes.contains("Clanes de la temporada") && antes.contains("scope=\"row\">Lobos</th>"), "{antes}");
    let j: serde_json::Value = serde_json::from_slice(&web.json(web.pedido("", "1"))).unwrap();
    assert_eq!((j["clanes"][0]["nombre"].as_str(), j["clanes"][0]["temporada"].as_i64()), (Some("Lobos"), Some(90)));
    let titulos = |s: &mut Srv, n: &str| s.guardado(n, "Titulos")[3].contains("Mejor clan T1");
    assert!(titulos(&mut s, "Dardito") && !titulos(&mut s, "Anita"));
    let v = clan(&s.comando(c[3], "CLAN VER"));
    assert_eq!((v.logros, v.tabla.iter().map(|f| (f.temporada, f.elo)).collect::<Vec<_>>()), (vec!["Mejor clan T1".into()], vec![(0, 1600), (0, 1500)]));
}

/// Un desafío de dos contra dos: se propone, se acepta, se anotan, se juega a las muertes que tocan y
/// mueve el Elo de los clanes, hasta dos por día.
#[test]
fn desafio_de_clanes() {
    use ao_protocol::battle::estado_desafio::*;
    let mut s = Srv::nuevo();
    s.ajustar(|d| d.clanes.muertes_por_jugador = 1);
    s.son_las(10, 0);
    let (cg, ug) = s.pj("Gemita", class::GUERRERO);
    s.w.users[ug as usize].flags.privilegios = ao_data::consts::player_type::DIOS;
    let nombres = ["Anita", "Betito", "Carlita", "Dardito", "Elsita"];
    let pjs = nombres.map(|n| s.pj(n, class::GUERRERO));
    let c = pjs.map(|p| p.0);
    let (base, _) = s.mapas();
    for (i, n) in [(0, "Halcones"), (2, "Lobos")] {
        s.w.users[pjs[i].1 as usize].stats.gld = 1500;
        s.comando(c[i], &format!("CLAN FUNDAR {n}"));
        s.comando(c[i], &format!("CLAN INVITAR {}", nombres[i + 1]));
        s.comando(c[i + 1], &format!("CLAN ENTRAR {n}"));
    }
    // Lo que no se puede.
    for (i, que, dice) in [
        (4, "2 Lobos", "No estás en ningún clan"),
        (1, "2 Lobos", "Eso lo hacen el líder y los oficiales"),
        (0, "Lobos", "Va así: /CLAN DESAFIAR 2"),
        (0, "9 Lobos", "Los desafíos son de 2 a 8 por lado"),
        (0, "2 Halcones", "Ése es tu clan"),
        (0, "2 Gatos", "No hay ningún clan con ese nombre"),
        (0, "3 Lobos", "Tu clan no tiene 3 miembros"),
    ] {
        let l = s.comando(c[i], &format!("CLAN DESAFIAR {que}"));
        assert!(l.dice(dice), "{que}: {l:?}");
    }
    // Proponer y rechazar.
    let l = s.comando(c[0], "CLAN DESAFIAR 2 Lobos");
    assert!(l.dice("Anita desafió a Lobos, 2 contra 2."), "{l:?}");
    let d = clan(&l).desafio;
    assert_eq!((d.estado, d.rival.as_str(), d.por_lado, d.segundos), (ESPERAMOS, "Lobos", 2, 300));
    assert_eq!(clan(&s.comando(c[2], "CLAN VER")).desafio.estado, NOS_DESAFIARON);
    assert!(s.comando(c[0], "CLAN DESAFIO SI").dice("Tiene que aceptarlo el otro clan"));
    assert!(s.comando(c[1], "CLAN PELEAR").dice("Todavía no aceptaron"));
    assert!(s.comando(c[2], "CLAN DESAFIO NO").dice("Carlita, de Lobos, no aceptó el desafío."));
    // Nadie contesta.
    s.comando(c[0], "CLAN DESAFIAR 2 Lobos");
    s.leer(c[0]);
    s.segundos(301);
    assert!(s.leer(c[0]).dice("Nadie contestó el desafío a tiempo."));
    // Aceptan, pero falta gente: se vence.
    s.comando(c[0], "CLAN DESAFIAR 2 Lobos");
    assert!(s.comando(c[2], "CLAN DESAFIO SI").dice("¡Hay desafío contra Halcones, 2 contra 2!"));
    assert!(s.comando(c[0], "CLAN PELEAR").dice("Anita pelea por el clan. Falta uno."));
    assert!(s.comando(c[0], "COLA 1V1").dice("primero hay que salir del desafío del clan"));
    s.segundos(301);
    let l = s.leer(c[0]);
    assert!(l.dice("No se anotaron todos los que hacían falta: no hay desafío."), "{l:?}");
    // Ahora sí. El que estaba en una cola sale de ella.
    let armar = |s: &mut Srv| {
        s.comando(c[0], "CLAN DESAFIAR 2 Lobos");
        s.comando(c[2], "CLAN DESAFIO SI");
        for x in &c[..3] {
            s.comando(*x, "CLAN PELEAR");
        }
    };
    s.comando(c[3], "COLA 1V1");
    armar(&mut s);
    let d = clan(&s.comando(c[0], "CLAN VER")).desafio;
    assert_eq!((d.estado, d.anotados, d.anotado), (ANOTANDO, [2, 1], true));
    s.comando(c[1], "CLAN NOPELEAR");
    assert_eq!(clan(&s.comando(c[1], "CLAN VER")).desafio.anotados, [1, 1]);
    s.comando(c[1], "CLAN PELEAR");
    let l = s.comando(c[3], "CLAN PELEAR");
    assert!(l.dice("Saliste de la cola") && l.dice("Dardito pelea por el clan. Ya están todos."), "{l:?}");
    // Con un evento anunciado en el mismo lugar se espera, sin que se venza.
    assert!(s.comando(cg, "BATTLE EVENTO BANDERA 10 30").dice("Lanzaste"));
    s.segundos(400);
    assert!(s.leer(c[0]).dice("empieza cuando se desocupe el lugar"));
    s.comando(cg, "BATTLE EVENTO CANCELAR");
    s.segundos(1);
    let p = s.w.battle.as_ref().unwrap().partidas[0].clone();
    assert_eq!((p.modo, p.meta, p.cuenta, p.miembros.len()), (Modo::Equipos, 2, true, 4));
    let l = s.leer(c[0]);
    assert!(l.dice("Desafío de clanes: Halcones, el equipo azul, contra Lobos. Gana el que llega a 2 muertes"), "{l:?}");
    let d = clan(&s.comando(c[0], "CLAN VER")).desafio;
    assert_eq!((d.estado, d.rival.as_str(), d.anotado), (JUGANDO, "Lobos", true));
    assert!(s.comando(c[0], "CLAN SALIR").dice("Estás jugando un desafío de tu clan"));
    assert!(s.comando(c[0], "CLAN DISOLVER SI").dice("El clan está jugando un desafío"));
    s.segundos(130);
    s.matar_en_partida(c[0], c[2]);
    s.matar_en_partida(c[0], c[3]);
    s.leer(c[0]);
    s.segundos(1);
    let l = s.leer(c[0]);
    assert!(l.dice("desafío de clanes: Halcones le ganó a Lobos, 2 a 0. Elo de los clanes: Halcones 1.516, Lobos 1.484."), "{l:?}");
    assert!(l.dice("8 puntos para tu clan"), "{l:?}");
    s.segundos(10);
    assert!(pjs.iter().all(|p| s.w.users[p.1 as usize].pos.map == base));
    let v = clan(&s.comando(c[0], "CLAN VER"));
    assert_eq!((v.desafio.estado, v.tabla[0].semana), (NINGUNO, 8 + 8 + 2));
    assert_eq!(v.tabla.iter().map(|f| (f.elo, f.ganados, f.perdidos)).collect::<Vec<_>>(), [(1516, 1, 0), (1484, 0, 1)]);
    // El segundo cuenta; el tercero del día, no. Si se van todos los del otro, se gana igual.
    for (cual, elo) in [(2, 1531), (3, 1531)] {
        s.segundos(20 * 60);
        armar(&mut s);
        s.comando(c[3], "CLAN PELEAR");
        s.segundos(1);
        let p = s.w.battle.as_ref().unwrap().partidas.first().cloned().unwrap_or_else(|| panic!("no arrancó el {cual}"));
        assert_eq!(p.cuenta, cual == 2);
        s.segundos(10);
        s.comando(c[2], "ABANDONAR");
        s.comando(c[3], "ABANDONAR");
        s.segundos(12);
        assert_eq!(s.w.battle.as_ref().unwrap().clanes.lista[0].elo, elo, "{cual}");
    }
    let log = s.registro("Battle-Clanes.log");
    assert_eq!(log.iter().filter(|l| l.contains("desafío de clanes:")).count(), 3);
    assert_eq!(log.iter().filter(|l| l.contains("Halcones le ganó a Lobos, que abandonó.")).count(), 2, "{log:?}");
    // Se corta en el medio de la inscripción: queda el lugar libre.
    s.segundos(20 * 60);
    armar(&mut s);
    s.salir(c[1]);
    assert_eq!(clan(&s.comando(c[0], "CLAN VER")).desafio.anotados, [1, 1]);
}
