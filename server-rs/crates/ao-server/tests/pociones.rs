//! D-361/D-419/D-457: una poción cada 250 ms (`IntervaloPociones` de `datos-editados/Server.ini`), sobre
//! los datos reales con `datos-editados/` encima.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::class;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-pociones-datos-{}", std::process::id()));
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
    cerradas: Vec<i32>,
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
            std::env::temp_dir().join(format!("coverao-pociones-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\nguardias_defensores = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv {
            w,
            save,
            cerradas: Vec::new(),
        }
    }

    /// Mensajes de consola que recibió la conexión `conn` (y anota las conexiones cerradas).
    fn drain(&mut self, conn: i32) -> Vec<String> {
        let mut out = Vec::new();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        match p {
                            ServerPacket::ConsoleMsg { chat, .. } => out.push(chat),
                            ServerPacket::ErrorMsg { message } => {
                                out.push(format!("ERROR: {message}"))
                            }
                            _ => {}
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
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<String> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje recién creado (nivel 1, skills en 0) de clase `clase` en la conexión `2 * k`.
    fn nuevo_pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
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
        self.drain(c2);
        (c2, ui)
    }

}

impl Srv {
    /// Casilla del inventario de `ui` con el objeto `oi`.
    fn casilla(&self, ui: i16, oi: i16) -> u8 {
        let inv = &self.w.users[ui as usize].invent;
        (1..=25u8)
            .find(|&s| inv.object[(s - 1) as usize].obj_index == oi)
            .unwrap_or_else(|| panic!("no tiene el objeto {oi}"))
    }

    fn dar(&mut self, ui: i16, oi: i16, cant: i16) -> u8 {
        assert!(self.w.meter_item_en_inventario(
            ui,
            ao_game::inv::Obj {
                obj_index: oi,
                amount: cant
            }
        ));
        self.casilla(ui, oi)
    }
}


/// Reloj fijo en `t` ms.
fn reloj(s: &mut Srv, t: u32) {
    s.w.ticks = Box::new(move || t);
}

fn cantidad(s: &Srv, ui: i16, slot: u8) -> i16 {
    s.w.users[ui as usize].invent.object[(slot - 1) as usize].amount
}

#[test]
fn server_ini_trae_250_ms_entre_pociones() {
    let s = Srv::nuevo("");
    assert_eq!(s.w.data.server_ini.intervalos.intervalo_pociones, 250);
    // El resto de los objetos sigue con 125 ms.
    assert_eq!(s.w.data.server_ini.intervalos.intervalo_user_puede_usar, 125);
}

/// Dos pociones a menos de 250 ms: la segunda se ignora (no se gasta ni cura); a los 250 ms
/// anda. Rojas, azules, verdes y amarillas comparten el intervalo.
#[test]
fn dos_pociones_en_menos_de_250_ms() {
    for nuevo in [true, false] {
        let mut s = Srv::nuevo("");
        reloj(&mut s, 50_000_000);
        let (c, u) = s.nuevo_pj(1, "Bebedor", class::GUERRERO);
        s.w.users[u as usize].cliente_nuevo = nuevo;
        let roja = s.casilla(u, 38);
        let azul = s.dar(u, 37, 10);
        let verde = s.dar(u, 39, 10);
        s.w.users[u as usize].stats.min_hp = 1;
        let r0 = cantidad(&s, u, roja);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
        assert_eq!(cantidad(&s, u, roja), r0 - 1);
        let hp = s.w.users[u as usize].stats.min_hp;
        assert!(hp > 1);
        // 140 ms después: pasa el intervalo de usar (125) pero no el de pociones.
        reloj(&mut s, 50_000_140);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
        assert_eq!(cantidad(&s, u, roja), r0 - 1, "nuevo={nuevo}");
        assert_eq!(s.w.users[u as usize].stats.min_hp, hp);
        // Otra poción distinta tampoco.
        let a0 = cantidad(&s, u, azul);
        reloj(&mut s, 50_000_170);
        s.enviar(c, &ClientPacket::UseItem { slot: azul });
        assert_eq!(cantidad(&s, u, azul), a0);
        // A los 250 ms de la primera, sí.
        reloj(&mut s, 50_000_250);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
        assert_eq!(cantidad(&s, u, roja), r0 - 2);
        reloj(&mut s, 50_001_000);
        let v0 = cantidad(&s, u, verde);
        s.enviar(c, &ClientPacket::UseItem { slot: verde });
        assert_eq!(cantidad(&s, u, verde), v0 - 1);
        assert!(!s.cerradas.contains(&c));
    }
}

/// El cliente VB6 con doble clic manda un uso cada 125 ms (`INT_USEITEMDCK`): 10 s tomando
/// pociones así no lo echan (las adelantadas no cuentan para los 20 usos de
/// `IntervaloPermiteUsar`) y toma una cada 250 ms.
#[test]
fn el_cliente_vb6_a_125_ms_no_es_expulsado() {
    let mut s = Srv::nuevo("usar_sin_expulsar = false\n");
    let (c, u) = s.nuevo_pj(1, "Viejo", class::GUERRERO);
    s.w.users[u as usize].cliente_nuevo = false;
    let roja = s.dar(u, 38, 5000);
    let r0 = cantidad(&s, u, roja);
    for i in 0..80u32 {
        reloj(&mut s, 60_000_000 + i * 125);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
    }
    assert!(!s.cerradas.contains(&c));
    assert_eq!(r0 - cantidad(&s, u, roja), 40);
}

/// D-457: el cliente nuevo las manda cada 250 ms, pero la red las junta o las separa: ninguna
/// que salió a tiempo se pierde y, aunque se mande de más, el ritmo no pasa de una cada 250 ms.
#[test]
fn la_demora_de_la_red_no_come_pociones() {
    let mut s = Srv::nuevo("usar_sin_expulsar = true\n");
    let (c, u) = s.nuevo_pj(1, "Laguero", class::GUERRERO);
    s.w.users[u as usize].cliente_nuevo = true;
    let roja = s.dar(u, 38, 5000);
    let r0 = cantidad(&s, u, roja);
    for i in 0..40u32 {
        // Demora de 0 a 50 ms, distinta en cada una.
        reloj(&mut s, 60_000_000 + i * 250 + (i * 37) % 51);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
    }
    assert_eq!(r0 - cantidad(&s, u, roja), 40);
    // Mandando una cada 20 ms durante 10 s no se pasa de 40 (+1 de la tolerancia).
    let r0 = cantidad(&s, u, roja);
    for i in 0..500u32 {
        reloj(&mut s, 61_000_000 + i * 20);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
    }
    let n = r0 - cantidad(&s, u, roja);
    assert!((38..=41).contains(&n), "{n}");
}

/// Sin la clave (`IntervaloPociones` ausente o 0) queda como el VB6: una cada 125 ms.
#[test]
fn sin_intervalo_de_pociones_es_como_el_vb6() {
    let mut s = Srv::nuevo("");
    s.w.data.server_ini.intervalos.intervalo_pociones = 0;
    let (c, u) = s.nuevo_pj(1, "Rapido", class::GUERRERO);
    let roja = s.casilla(u, 38);
    let r0 = cantidad(&s, u, roja);
    for i in 0..4u32 {
        reloj(&mut s, 70_000_000 + i * 130);
        s.enviar(c, &ClientPacket::UseItem { slot: roja });
    }
    assert_eq!(r0 - cantidad(&s, u, roja), 4);
}
