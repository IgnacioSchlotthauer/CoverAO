//! Trabajo continuo (`[compat] trabajo_continuo`, D-540, pedidos P-167 a P-170): la energía dura y se
//! descansa solo, un personaje trabajando por jugador, las cargas grandes y `/TRABAJADORES`, y nada de
//! pesca, tala ni raíces en las ciudades. Y fabricar con lo de la bóveda (D-542, P-174).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::{class, skill};
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::PaqueteExtra;
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

const HIERRO: i16 = 192;
const LINGOTE_ORO: i16 = 388;
/// Minas Thôrdore y un yacimiento de hierro cualquiera.
const MINA: i16 = 205;
const ULLATHORPE: i16 = 1;
/// Lo que espera el macro de trabajo del cliente entre dos intentos.
const INTENTO_MS: u32 = 900;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-continuo-datos-{}", std::process::id()));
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
    reloj: Arc<AtomicU32>,
    /// Lo que mandó el servidor y todavía no se leyó, por conexión.
    pendiente: HashMap<i32, Vec<u8>>,
    /// El último `mandar` trajo un `WorkRequestTarget`: el cliente contesta con el clic.
    pide_objetivo: bool,
    /// Lo último que dijo el servidor que suma la bóveda.
    boveda: Option<Vec<(i16, i32)>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

fn bytes(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).unwrap();
    q.as_slice().to_vec()
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-continuo-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let datos = datos_combinados();
        let toml = format!(
            "data_dir = {datos:?}\nsave_dir = {save:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\n{compat}\n"
        );
        let mut w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let r = reloj.clone();
        w.ticks = Box::new(move || r.load(Ordering::SeqCst));
        Srv { w, save, reloj, pendiente: HashMap::new(), pide_objetivo: false, boveda: None }
    }

    /// Lo que dice la consola de cada conexión después de mandar `b`.
    fn mandar(&mut self, conn: i32, b: &[u8]) -> Vec<String> {
        if !b.is_empty() {
            self.w.data(conn, b);
        }
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, x) => self.pendiente.entry(k).or_default().extend(x),
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        let buf = self.pendiente.remove(&conn).unwrap_or_default();
        self.pide_objetivo = false;
        let (mut out, mut i) = (Vec::new(), 0);
        while i < buf.len() {
            i += match decode_server(&buf[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, .. } => out.push(chat),
                        ServerPacket::WorkRequestTarget { .. } => self.pide_objetivo = true,
                        _ => {}
                    }
                    n
                }
                DecodedServer::Extra(p, n) => {
                    if let PaqueteExtra::MaterialesBoveda { objetos } = p {
                        self.boveda = Some(objetos);
                    }
                    n
                }
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
            };
        }
        out
    }

    fn cmd(&mut self, conn: i32, texto: &str) -> Vec<String> {
        self.mandar(conn, &PaqueteExtraCliente::Comando { texto: texto.into() }.bytes())
    }

    fn crear_cuenta(&mut self, conn: i32, cuenta: &str) {
        self.w.accept(conn, "10.8.0.1");
        self.mandar(
            conn,
            &bytes(&ClientPacket::CreateNewAccount {
                user_name: cuenta.into(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            }),
        );
    }

    /// Un trabajador de nivel alto con 1000 de energía: (conexión, UserIndex).
    fn pj(&mut self, conn: i32, ip: &str, cuenta: &str, nombre: &str) -> (i32, i16) {
        self.w.accept(conn, ip);
        self.mandar(conn, &ao_protocol::hola_cliente_nuevo());
        self.mandar(conn, &bytes(&ClientPacket::ConnectAccount { user_name: cuenta.into(), user_password: "clave".into() }));
        self.mandar(
            conn,
            &bytes(&ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta.into(),
                race: 1,
                gender: 1,
                class: 1,
                skills: [0u8; 27],
                homeland: 1,
                fuerza: 18,
                agilidad: 18,
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            }),
        );
        let ui = self.w.sock_slots[&conn];
        let u = &mut self.w.users[ui as usize];
        u.clase = class::MINERO as i32;
        u.stats.elv = 40;
        (u.stats.max_sta, u.stats.min_sta) = (1000, 1000);
        u.stats.user_skills = [100; 27];
        u.flags.desnudo = 0;
        (conn, ui)
    }

    /// Una vuelta del macro de trabajo del cliente: usa la herramienta y, si el servidor pide dónde, hace
    /// el clic.
    fn vuelta_de_macro(&mut self, conn: i32, slot: u8, (x, y): (i16, i16)) -> Vec<String> {
        let mut m = self.mandar(conn, &bytes(&ClientPacket::UseItem { slot }));
        if self.pide_objetivo {
            m.extend(self.mandar(conn, &bytes(&ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::MINERIA })));
        }
        m
    }

    /// Lo deja en la mina con un yacimiento de hierro elegido, y dice dónde está.
    fn a_la_mina(&mut self, ui: i16) -> (i16, i16) {
        let (x, y) = (20..80)
            .flat_map(|x| (20..80).map(move |y| (x, y)))
            .find(|&(x, y)| {
                let o = self.w.tile(MINA, x, y).unwrap().obj_info.obj_index;
                o > 0 && self.w.obj(o).unwrap().mineral_index == HIERRO
            })
            .expect("no hay hierro");
        let o = self.w.tile(MINA, x, y).unwrap().obj_info.obj_index;
        let (px, py) = (x - 3..x + 3)
            .flat_map(|a| (y - 3..y + 3).map(move |b| (a, b)))
            .find(|&(a, b)| (a - x).abs() + (b - y).abs() <= 2 && self.w.legal_pos(MINA, a, b, false, true).unwrap())
            .expect("no hay lugar");
        self.w.warp_user_char(ui, MINA, px, py, false).unwrap();
        self.w.users[ui as usize].flags.target_obj = o;
        (x, y)
    }

    fn ms(&mut self, ms: u32) {
        self.reloj.fetch_add(ms, Ordering::SeqCst);
    }

    /// Un segundo de los dos relojes del juego para `ui`.
    fn segundo(&mut self, ui: i16) {
        self.ms(1000);
        for _ in 0..25 {
            self.w.game_timer_user(ui).unwrap();
        }
        self.w.pasar_segundo();
    }

    fn sta(&self, ui: i16) -> i16 {
        self.w.users[ui as usize].stats.min_sta
    }

    fn cantidad(&self, ui: i16, obj: i16) -> i32 {
        self.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
    }

    /// Le pone algo en la última casilla libre.
    fn dar(&mut self, ui: i16, obj: i16, cantidad: i16) {
        assert!(self.w.meter_item_en_inventario(ui, ao_game::inv::Obj { amount: cantidad, obj_index: obj }));
    }

    fn en_boveda(&self, ui: i16, obj: i16) -> i32 {
        self.w.users[ui as usize].banco_invent.object.iter().filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
    }

    /// Pone algo en una casilla vacía de la bóveda.
    fn guardar(&mut self, ui: i16, obj: i16, cantidad: i16) {
        let b = &mut self.w.users[ui as usize].banco_invent;
        let o = b.object.iter_mut().find(|o| o.obj_index == 0).unwrap();
        (o.obj_index, o.amount) = (obj, cantidad);
        b.nro_items += 1;
    }

    /// Un herrero parado en `mapa`.
    fn herrero_en(&mut self, conn: i32, nombre: &str, mapa: i16) -> (i32, i16) {
        let cuenta = format!("cta{}", nombre.to_lowercase());
        self.crear_cuenta(conn + 500, &cuenta);
        let (c, ui) = self.pj(conn, &format!("10.8.2.{conn}"), &cuenta, nombre);
        self.w.users[ui as usize].clase = class::HERRERO as i32;
        let (x, y) = (30..70)
            .flat_map(|x| (30..70).map(move |y| (x, y)))
            .find(|&(x, y)| self.w.legal_pos(mapa, x, y, false, true).unwrap())
            .unwrap();
        self.w.warp_user_char(ui, mapa, x, y, false).unwrap();
        self.mandar(c, &[]);
        self.boveda = None;
        (c, ui)
    }

    /// Un arma de herrero que lleva hierro y plata: (objeto, hierro, plata).
    fn arma_de_hierro_y_plata(&self) -> (i16, i16, i16) {
        let a = self.w.data.armas_herrero.iter().find(|&&a| {
            let d = self.w.obj(a).unwrap();
            d.ling_h > 10 && d.ling_p > 0 && d.ling_o == 0 && (1..=100).contains(&d.sk_herreria)
        });
        let d = self.w.obj(*a.unwrap()).unwrap();
        (*a.unwrap(), d.ling_h, d.ling_p)
    }

    /// Un minero trabajando con `cantidad` de `obj` encima.
    fn cargado(&mut self, conn: i32, nombre: &str, obj: i16, cantidad: i16) -> (i32, i16) {
        let cuenta = format!("cta{}", nombre.to_lowercase());
        self.crear_cuenta(conn + 500, &cuenta);
        let (c, ui) = self.pj(conn, &format!("10.8.1.{conn}"), &cuenta, nombre);
        self.a_la_mina(ui);
        self.dar(ui, obj, cantidad);
        self.w.do_mineria(ui);
        (c, ui)
    }
}

#[test]
fn la_barra_dura_veinte_minutos_y_descansa_solo() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (c, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    s.w.users[ui as usize].cliente_nuevo_version = 39; // el del macro
    // Trabaja con el macro hasta quedarse sin energía. El reloj de la energía corre igual.
    let mut intentos = 0;
    while s.sta(ui) > 0 {
        s.w.do_mineria(ui);
        s.ms(INTENTO_MS);
        for _ in 0..22 {
            s.w.game_timer_user(ui).unwrap();
        }
        intentos += 1;
        assert!(intentos < 3000, "la energía no se acaba");
    }
    let minutos = intentos as f32 * INTENTO_MS as f32 / 60_000.0;
    assert!((19.0..=21.0).contains(&minutos), "{minutos} minutos");
    let m = s.mandar(c, &[]);
    assert!(m.iter().any(|m| m.starts_with("Te quedaste sin energía")), "{m:?}");
    // Si el macro sigue prendido, no saca nada mientras descansa y vuelve solo.
    let antes = s.cantidad(ui, HIERRO);
    assert!((5500..6300).contains(&antes), "{antes}");
    let mut segundos = 0;
    while s.w.users[ui as usize].counters.trabajo_descansa {
        s.w.do_mineria(ui);
        s.segundo(ui);
        segundos += 1;
        assert!(segundos < 1000, "no termina de descansar");
    }
    assert!((290..=310).contains(&segundos), "{segundos} segundos");
    assert_eq!((s.cantidad(ui, HIERRO), s.sta(ui)), (antes, 1000));
    for _ in 0..50 {
        s.w.do_mineria(ui);
    }
    assert!(s.cantidad(ui, HIERRO) > antes, "no volvió a trabajar");
    assert!(s.mandar(c, &[]).iter().any(|m| m == "Descansaste y seguís trabajando."));
}

/// Lo mismo con los paquetes del cliente: con la barra en cero `UseItem` no puede cortar con "Estas muy
/// cansado", o el descanso dejaría de contar.
#[test]
fn el_macro_del_cliente_descansa_y_sigue() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (c, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    let veta = s.a_la_mina(ui);
    s.w.users[ui as usize].cliente_nuevo_version = 39; // el del macro
    s.dar(ui, 187, 1);
    let casilla = |s: &Srv| s.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == 187).unwrap() as u8 + 1;
    let slot = casilla(&s);
    s.mandar(c, &bytes(&ClientPacket::EquipItem { item_slot: slot }));
    // Al equiparla pasa a la casilla de equipo.
    let slot = casilla(&s);
    let antes = s.cantidad(ui, HIERRO);
    let mut m = Vec::new();
    for _ in 0..20 {
        m.extend(s.vuelta_de_macro(c, slot, veta));
        s.segundo(ui);
    }
    assert!(s.cantidad(ui, HIERRO) > antes, "{m:?}");
    s.w.users[ui as usize].stats.min_sta = 1;
    let (mut segundos, mut m) = (0, Vec::new());
    while !m.iter().any(|x: &String| x == "Descansaste y seguís trabajando.") {
        m.extend(s.vuelta_de_macro(c, slot, veta));
        s.segundo(ui);
        segundos += 1;
        assert!(segundos < 1000, "{m:?}");
    }
    assert!((295..=310).contains(&segundos), "{segundos} segundos");
    assert!(m.iter().any(|x| x.starts_with("Te quedaste sin energía")) && !m.iter().any(|x| x.contains("cansad")), "{m:?}");
    // Durante el descanso la consola no se llena.
    assert!(m.len() < 12, "{} mensajes: {m:?}", m.len());
    let antes = s.cantidad(ui, HIERRO);
    for _ in 0..20 {
        s.vuelta_de_macro(c, slot, veta);
        s.segundo(ui);
    }
    assert!(s.cantidad(ui, HIERRO) > antes, "no volvió a trabajar");
}

#[test]
fn si_corta_la_energia_vuelve_como_siempre() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (_, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    s.w.users[ui as usize].cliente_nuevo_version = 39; // el del macro
    s.w.users[ui as usize].stats.min_sta = 1;
    for _ in 0..3 {
        s.w.do_mineria(ui);
    }
    assert!(s.w.users[ui as usize].counters.trabajo_descansa);
    // Quieto (sin el macro) 10 segundos y después medio minuto alcanza de sobra.
    for _ in 0..40 {
        s.segundo(ui);
    }
    assert_eq!(s.sta(ui), 1000);
    assert!(!s.w.users[ui as usize].counters.trabajo_descansa);
}

/// D-600 (P-268): antes, dejándose pegar por una criatura mientras minaba, la energía volvía y se minaba sin fin.
#[test]
fn que_le_peguen_no_devuelve_la_energia() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (_, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    s.w.users[ui as usize].stats.min_sta = 500;
    for _ in 0..60 {
        s.w.marcar_combate(ui);
        s.w.do_mineria(ui);
        s.segundo(ui);
    }
    assert!(s.sta(ui) < 500, "{}", s.sta(ui));
    // Tampoco sin energía, mientras insista.
    s.w.users[ui as usize].stats.min_sta = 1;
    for _ in 0..8 {
        s.w.marcar_combate(ui);
        s.w.do_mineria(ui);
        s.segundo(ui);
    }
    assert!(s.sta(ui) < 100, "{}", s.sta(ui));
}

/// D-601 (P-270): 12 de hierro, 24 de plata o 36 de oro por lingote, y con más habilidad sale más seguido.
#[test]
fn doce_veinticuatro_y_treinta_y_seis_por_lingote() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (_, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    let lingotes = [HIERRO, 193, 194].map(|m| s.w.minerales_por_lingote(m));
    assert_eq!(lingotes, [12, 24, 36]);
    s.a_la_mina(ui);
    let mut por_habilidad = Vec::new();
    for sk in [0, 50, 100] {
        s.w.users[ui as usize].stats.user_skills[skill::MINERIA as usize - 1] = sk;
        let antes = s.cantidad(ui, HIERRO);
        for _ in 0..600 {
            s.w.users[ui as usize].stats.min_sta = 1000;
            s.w.users[ui as usize].stats.user_skills[skill::MINERIA as usize - 1] = sk;
            s.w.do_mineria(ui);
        }
        por_habilidad.push(s.cantidad(ui, HIERRO) - antes);
    }
    // D-616: al Minero le salen 7 de cada 10 de entrada, de 1 a 3, y casi todos con 100, de 3 a 6.
    let [a, b, c] = por_habilidad[..] else { unreachable!() };
    assert!((750..950).contains(&a) && b * 10 > a * 17 && c * 10 > b * 13, "{por_habilidad:?}");
}

/// C-289: el cliente nuevo para solo al quedarse sin energía; con el macro del `.exe` viejo, descansa.
#[test]
fn sin_energia_cada_cliente_lo_suyo() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (c, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    for (version, dice) in [(ao_protocol::VERSION_CLIENTE_NUEVO, "hacé otro clic para seguir"), (39, "seguís trabajando solo")] {
        let u = &mut s.w.users[ui as usize];
        u.cliente_nuevo_version = version;
        (u.stats.min_sta, u.counters.trabajo_descansa) = (1, false);
        s.mandar(c, &[]);
        for _ in 0..4 {
            s.w.do_mineria(ui);
        }
        let m = s.mandar(c, &[]);
        assert!(m.iter().any(|m| m.contains(dice)), "{version}: {m:?}");
    }
}

#[test]
fn otra_clase_se_cansa_antes() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "guerrera");
    let (_, ui) = s.pj(1, "10.8.1.1", "guerrera", "Guerrera");
    s.w.users[ui as usize].clase = class::GUERRERO as i32;
    s.a_la_mina(ui);
    let mut intentos = 0;
    while s.sta(ui) > 0 {
        s.w.do_mineria(ui);
        intentos += 1;
    }
    let minutos = intentos as f32 * INTENTO_MS as f32 / 60_000.0;
    assert!((7.5..=8.5).contains(&minutos), "{minutos} minutos");
}

#[test]
fn trabaja_un_solo_personaje_por_jugador() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "una");
    s.crear_cuenta(901, "otra");
    s.crear_cuenta(902, "lejos");
    let (_, a) = s.pj(1, "10.8.1.1", "una", "Primera");
    let (cb, b) = s.pj(2, "10.8.1.2", "una", "Segunda"); // misma cuenta, otra conexión
    let (cc, c) = s.pj(3, "10.8.1.1", "otra", "Tercera"); // otra cuenta, misma conexión
    let (_, d) = s.pj(4, "10.8.1.9", "lejos", "Cuarta"); // otra persona
    for ui in [a, b, c, d] {
        s.a_la_mina(ui);
    }
    let mina = |s: &mut Srv, ui: i16| {
        let antes = s.cantidad(ui, HIERRO);
        for _ in 0..60 {
            s.w.do_mineria(ui);
        }
        s.cantidad(ui, HIERRO) > antes
    };
    assert!(mina(&mut s, a) && mina(&mut s, d));
    assert!(!mina(&mut s, b) && !mina(&mut s, c));
    assert!(s.mandar(cb, &[]).iter().any(|m| m.starts_with("Primera ya está trabajando.")));
    // El aviso no dice quién es el de la otra cuenta.
    assert!(s.mandar(cc, &[]).iter().any(|m| m.starts_with("Ya hay otro personaje trabajando desde tu conexión.")));
    // Fundir también cuenta.
    s.dar(b, HIERRO, 100);
    let slot = s.w.users[b as usize].invent.object.iter().position(|o| o.obj_index == HIERRO).unwrap() as i16 + 1;
    let f = &mut s.w.users[b as usize].flags;
    (f.target_obj_inv_index, f.target_obj_inv_slot) = (HIERRO, slot);
    s.w.fundir_mineral(b).unwrap();
    assert_eq!(s.cantidad(b, HIERRO), 100);
    // Cuando la primera deja de trabajar un minuto, puede la segunda.
    s.ms(61_000);
    assert!(mina(&mut s, b) && !mina(&mut s, a));
    // Con el límite por conexión apagado, sólo vale el de la cuenta.
    s.w.data.trabajo.por_conexion = 0;
    assert!(mina(&mut s, c));
}

#[test]
fn se_corre_la_voz_de_las_cargas_grandes() {
    let mut s = Srv::nuevo("");
    let (ca, a) = s.cargado(1, "Liviana", HIERRO, 900);
    s.mandar(ca, &[]);
    assert_eq!(s.cmd(ca, "TRABAJADORES"), ["Ahora no hay nadie trabajando con una carga grande encima."]);
    // 160 lingotes de oro son 5.760 de mineral; 300, 10.800 y ya se sabe quién es.
    let (_, b) = s.cargado(2, "Mediana", LINGOTE_ORO, 160);
    let (_, c) = s.cargado(3, "Pesada", LINGOTE_ORO, 300);
    s.mandar(ca, &[]);
    let m = s.cmd(ca, "trabajadores");
    assert_eq!(m.len(), 3, "{m:?}");
    assert!(m[1].contains("Pesada en ") && m[1].contains("(mapa 205), más de 10.000 ") && m[1].contains("oro"), "{}", m[1]);
    assert!(!m[2].contains("Mediana") && m[2].contains("(mapa 205), más de 5.000 "), "{}", m[2]);
    // El aviso para todos sale cada 15 minutos, mientras sigan trabajando.
    let mut avisos = Vec::new();
    for seg in 0..2000 {
        s.ms(1000);
        for ui in [a, b, c] {
            let e = &mut s.w.users[ui as usize].stats;
            e.min_sta = e.max_sta;
            s.w.do_mineria(ui);
        }
        s.w.pasar_segundo();
        if s.mandar(ca, &[]).iter().any(|m| m.starts_with("Se corre la voz") && m.contains("Pesada")) {
            avisos.push(seg);
        }
    }
    assert_eq!(avisos, [899, 1799]);
    // El que dejó de trabajar no aparece.
    s.ms(61_000);
    s.mandar(ca, &[]);
    assert_eq!(s.cmd(ca, "TRABAJADORES").len(), 1);
}

#[test]
fn el_que_trabaja_come_y_toma_de_lo_que_lleva() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (c, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    for o in s.w.users[ui as usize].invent.object.iter_mut() {
        (o.obj_index, o.amount) = (0, 0);
    }
    s.w.do_mineria(ui);
    let u = &mut s.w.users[ui as usize];
    (u.stats.min_agu, u.flags.sed) = (0, 1);
    s.mandar(c, &[]);
    s.w.pasar_segundo();
    s.w.pasar_segundo();
    let m = s.mandar(c, &[]);
    assert_eq!(m.iter().filter(|m| m.contains("no llevás nada para tomar")).count(), 1, "{m:?}");
    // Con bebida la toma; con comida, cuando tiene hambre. Lo de newbies no lo puede usar y no cuenta.
    let busca = |s: &Srv, tipo: i32, no: i16| {
        let o = &s.w.data.objs.objs;
        (1..=o.len()).find(|i| *i as i16 != no && o[*i - 1].obj_type == tipo && o[*i - 1].min_sed.max(o[*i - 1].min_ham) > 0).unwrap() as i16
    };
    let (bebida, comida) = (busca(&s, 13, 0), busca(&s, 1, 0));
    let de_newbie = busca(&s, 1, comida);
    s.w.data.objs.objs[de_newbie as usize - 1].newbie = 1;
    s.dar(ui, de_newbie, 5);
    s.w.users[ui as usize].flags.hambre = 1;
    s.w.pasar_segundo();
    assert_eq!((s.cantidad(ui, de_newbie), s.w.users[ui as usize].flags.hambre), (5, 1));
    s.w.users[ui as usize].flags.hambre = 0;
    assert!(!s.mandar(c, &[]).iter().any(|m| m.contains("newbies")));
    s.dar(ui, bebida, 2);
    s.dar(ui, comida, 2);
    s.ms(500);
    s.w.do_mineria(ui);
    s.w.pasar_segundo();
    let u = &s.w.users[ui as usize];
    assert!(u.flags.sed == 0 && u.stats.min_agu > 0);
    assert_eq!((s.cantidad(ui, bebida), s.cantidad(ui, comida)), (1, 2));
    let u = &mut s.w.users[ui as usize];
    (u.stats.min_ham, u.flags.hambre) = (0, 1);
    s.ms(2000);
    s.w.do_mineria(ui);
    s.w.pasar_segundo();
    assert_eq!((s.w.users[ui as usize].flags.hambre, s.cantidad(ui, comida)), (0, 1));
}

#[test]
fn ni_pesca_ni_tala_ni_raices_en_las_ciudades() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "pescadora");
    let (c, ui) = s.pj(1, "10.8.1.1", "pescadora", "Pescadora");
    s.w.warp_user_char(ui, ULLATHORPE, 50, 50, false).unwrap();
    assert!(s.w.map_info(ULLATHORPE).unwrap().pk, "el VB6 la dejaba por esto");
    s.mandar(c, &[]);
    let antes = s.w.users[ui as usize].invent.clone();
    s.w.do_pescar(ui);
    s.w.do_pescar_red(ui);
    s.w.do_talar(ui);
    let m = s.mandar(c, &[]);
    assert_eq!(m.iter().filter(|m| m.contains("en zonas seguras")).count(), 3, "{m:?}");
    assert_eq!(s.w.users[ui as usize].invent, antes);
    assert_eq!(s.sta(ui), 1000);
    // Afuera se puede.
    s.a_la_mina(ui);
    for _ in 0..80 {
        s.w.do_pescar_red(ui);
    }
    assert_ne!(s.w.users[ui as usize].invent, antes);
    // Apagado, como en el VB6: la energía de cada intento y ninguna regla de ciudad.
    let mut s = Srv::nuevo("trabajo_continuo = false");
    s.crear_cuenta(900, "pescadora");
    let (c, ui) = s.pj(1, "10.8.1.1", "pescadora", "Pescadora");
    s.w.warp_user_char(ui, ULLATHORPE, 50, 50, false).unwrap();
    s.w.do_pescar(ui);
    assert_eq!(s.sta(ui), 997);
    assert!(s.cmd(c, "TRABAJADORES").iter().any(|m| m.contains("no está habilitado")));
    assert!(s.w.users[ui as usize].stats.user_skills[skill::PESCA as usize - 1] > 0);
}

const LINGOTE_HIERRO: i16 = 386;
const LINGOTE_PLATA: i16 = 387;

#[test]
fn en_la_ciudad_fabrica_tambien_con_lo_de_la_boveda() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.herrero_en(1, "Herrera", ULLATHORPE);
    let (arma, hierro, plata) = s.arma_de_hierro_y_plata();
    s.dar(ui, LINGOTE_HIERRO, hierro - 4);
    // El hierro está repartido en dos casillas de la bóveda; de plata hay justo para una.
    s.guardar(ui, LINGOTE_HIERRO, 3);
    s.guardar(ui, LINGOTE_HIERRO, 500);
    s.guardar(ui, LINGOTE_PLATA, plata);
    s.w.abrir_oficio_v09(ui, ao_protocol::extra::oficio::SASTRERIA);
    s.mandar(c, &[]);
    assert_eq!(s.boveda.take(), Some(vec![(LINGOTE_HIERRO, 503), (LINGOTE_PLATA, plata as i32)]));

    let m = s.mandar(c, &bytes(&ClientPacket::CraftBlacksmith { item: arma }));
    assert!(m.iter().any(|m| m == "Has construido el arma!."), "{m:?}");
    assert_eq!(s.cantidad(ui, arma), 1);
    // Primero lo de encima y lo que faltaba, de la bóveda.
    assert_eq!((s.cantidad(ui, LINGOTE_HIERRO), s.en_boveda(ui, LINGOTE_HIERRO)), (0, 499));
    assert_eq!(s.en_boveda(ui, LINGOTE_PLATA), 0);
    assert_eq!(s.w.users[ui as usize].banco_invent.nro_items, 1);
    assert_eq!(s.boveda.take(), Some(vec![(LINGOTE_HIERRO, 499)]));

    // Sin plata en ningún lado no construye ni gasta el hierro.
    let m = s.mandar(c, &bytes(&ClientPacket::CraftBlacksmith { item: arma }));
    assert!(m.iter().any(|m| m == "No tenes suficientes lingotes de plata."), "{m:?}");
    assert_eq!((s.cantidad(ui, arma), s.en_boveda(ui, LINGOTE_HIERRO)), (1, 499));

    // Con todo encima, la bóveda no se toca.
    s.dar(ui, LINGOTE_HIERRO, hierro);
    s.dar(ui, LINGOTE_PLATA, plata);
    s.mandar(c, &bytes(&ClientPacket::CraftBlacksmith { item: arma }));
    assert_eq!((s.cantidad(ui, arma), s.en_boveda(ui, LINGOTE_HIERRO)), (2, 499));
}

#[test]
fn la_boveda_no_cuenta_afuera_ni_en_una_ciudad_enemiga() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.herrero_en(1, "Herrero", MINA);
    let (arma, hierro, plata) = s.arma_de_hierro_y_plata();
    s.guardar(ui, LINGOTE_HIERRO, hierro);
    s.guardar(ui, LINGOTE_PLATA, plata);
    let mut ciudades: Vec<i16> = s.w.data.ciudades_faccion.iter().filter(|x| x.1.segura).map(|x| *x.0).collect();
    ciudades.sort();
    let enemiga = ciudades.into_iter().find(|&m| s.w.enemigo_de_ciudad(ui, m).is_some()).expect("no tiene ciudades enemigas");
    for mapa in [MINA, enemiga] {
        s.w.users[ui as usize].pos.map = mapa;
        let m = s.mandar(c, &bytes(&ClientPacket::CraftBlacksmith { item: arma }));
        assert!(m.iter().any(|m| m == "No tenes suficientes lingotes de hierro."), "mapa {mapa}: {m:?}");
        assert_eq!((s.cantidad(ui, arma), s.en_boveda(ui, LINGOTE_HIERRO)), (0, hierro as i32));
        s.w.abrir_oficio_v09(ui, ao_protocol::extra::oficio::SASTRERIA);
        s.mandar(c, &[]);
        assert_eq!(s.boveda.take(), Some(vec![]), "mapa {mapa}");
    }
    s.w.users[ui as usize].pos.map = MINA;
}

/// Con la opción apagada o con un cliente que no muestra la bóveda, cuenta sólo lo de encima.
#[test]
fn sin_la_opcion_o_con_un_cliente_viejo_la_boveda_no_se_toca() {
    for (compat, version) in [("fabricar_con_boveda = false", None), ("", Some(26))] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.herrero_en(1, "Herrero", ULLATHORPE);
        if let Some(v) = version {
            s.w.users[ui as usize].cliente_nuevo_version = v;
        }
        let (arma, hierro, plata) = s.arma_de_hierro_y_plata();
        s.guardar(ui, LINGOTE_HIERRO, hierro);
        s.guardar(ui, LINGOTE_PLATA, plata);
        let m = s.mandar(c, &bytes(&ClientPacket::CraftBlacksmith { item: arma }));
        assert!(m.iter().any(|m| m == "No tenes suficientes lingotes de hierro."), "{m:?}");
        assert_eq!((s.cantidad(ui, arma), s.en_boveda(ui, LINGOTE_HIERRO)), (0, hierro as i32));
    }
}

/// D-647: al que hace otro clic antes de recuperar energía, el intento no le frena la recuperación (quedaba 5 minutos sin sacar nada).
#[test]
fn un_clic_apurado_no_frena_la_energia() {
    let mut s = Srv::nuevo("");
    s.crear_cuenta(900, "minera");
    let (c, ui) = s.pj(1, "10.8.1.1", "minera", "Minera");
    s.a_la_mina(ui);
    s.w.users[ui as usize].stats.min_sta = 1;
    for _ in 0..4 {
        s.w.do_mineria(ui);
    }
    assert_eq!(s.sta(ui), 0);
    let antes = s.cantidad(ui, HIERRO);
    // Aunque lo pida igual, en cero no saca nada y avisa.
    let trabajo = s.w.users[ui as usize].counters.trabajo;
    s.w.do_mineria(ui);
    assert_eq!((s.cantidad(ui, HIERRO), s.w.users[ui as usize].counters.trabajo), (antes, trabajo));
    assert!(s.mandar(c, &[]).iter().any(|m| m.contains("Todavía no recuperaste energía")));
    for _ in 0..60 {
        if s.sta(ui) > 0 {
            s.w.do_mineria(ui);
        }
        s.segundo(ui);
    }
    assert!(s.cantidad(ui, HIERRO) > antes, "energía {}", s.sta(ui));
}
