//! Fase 6.1: robustez frente a paquetes arbitrarios. Se loguean personajes reales por el
//! protocolo (sin red: `World::accept`/`World::data`) y se les mandan miles de paquetes con
//! IDs y campos aleatorios, como usuario común y como GM, intercalando los timers del juego.
//! El servidor no debe entrar en pánico nunca.

use std::path::PathBuf;

use ao_data::consts::player_type;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader};
use ao_server::config::Config;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

/// xorshift64*: determinístico para poder reproducir una falla.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

fn bytes_of(p: &ClientPacket) -> Vec<u8> {
    let mut q = ByteQueue::with_capacity(usize::MAX);
    p.encode(&mut q).unwrap();
    q.as_slice().to_vec()
}

/// Paquete con ID y campos aleatorios: se decodifican bytes al azar (sesgados a valores
/// chicos para que los largos de string sean razonables) y se re-codifica el resultado.
fn paquete_al_azar(rng: &mut Rng) -> Option<Vec<u8>> {
    let id = rng.below(248) as u8;
    let mut b = Vec::with_capacity(96);
    for _ in 0..96 {
        let v = if rng.below(10) < 7 {
            rng.below(24) as u8
        } else {
            rng.next() as u8
        };
        b.push(v);
    }
    let mut r = Reader::new(&b);
    match ClientPacket::decode_body(id, &mut r) {
        Ok(Some(p)) => Some(bytes_of(&p)),
        _ => None,
    }
}

struct Fuzz {
    w: World,
    next_conn: i32,
    /// conn → si está jugando.
    conns: Vec<i32>,
    trace: bool,
}

impl Fuzz {
    fn drain(&mut self) {
        for c in self.w.take_outbox() {
            if let NetCmd::Send(_, b) = &c {
                if std::env::var("FUZZ_DEBUG").is_ok() {
                    let mut r = Reader::new(b);
                    while let Ok(Some(p)) = ao_protocol::ServerPacket::decode(&mut r) {
                        match p {
                            ao_protocol::ServerPacket::ErrorMsg { message } => {
                                eprintln!("ErrorMsg: {message}")
                            }
                            ao_protocol::ServerPacket::ShowMessageBox { message } => {
                                eprintln!("MsgBox: {message}")
                            }
                            ao_protocol::ServerPacket::Disconnect => eprintln!("Disconnect pkt"),
                            _ => {}
                        }
                    }
                }
            }
            if let NetCmd::Close(conn) = c {
                if self.trace {
                    eprintln!("  Close({conn}) slot={:?}", self.w.sock_slots.get(&conn));
                }
                self.conns.retain(|&x| x != conn);
                self.w.closed(conn);
            }
        }
    }

    fn conectar(&mut self) -> i32 {
        let conn = self.next_conn;
        self.next_conn += 1;
        // IP distinta por conexión: un `/BANIP` al azar no bloquea a los siguientes.
        let ip = format!(
            "10.{}.{}.{}",
            (conn >> 16) & 255,
            (conn >> 8) & 255,
            conn & 255
        );
        self.w.accept(conn, &ip);
        self.conns.push(conn);
        self.drain();
        conn
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) {
        if self.trace {
            eprintln!(
                "  enviar a {conn} (slot {:?}): {:?}",
                self.w.sock_slots.get(&conn),
                ClientPacket::name_of(p.id())
            );
        }
        let b = bytes_of(p);
        self.w.data(conn, &b);
        self.drain();
    }

    /// Crea cuenta y personaje por protocolo; devuelve la conexión jugando.
    fn nuevo_pj(&mut self, n: u32) -> Option<i32> {
        let cuenta = format!("fuzzcta{n}");
        let c = self.conectar();
        self.enviar(
            c,
            &ClientPacket::CreateNewAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
                user_email: format!("{cuenta}@example.com"),
                user_answer: "r".into(),
                user_question: 1,
            },
        );
        let c = self.conectar();
        self.enviar(
            c,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
        self.enviar(
            c,
            &ClientPacket::LoginNewChar {
                user_name: format!("Fuzz{}", letras(n)),
                account: cuenta,
                race: 1 + (n % 5) as u8,
                gender: 1 + (n % 2) as u8,
                class: 1 + (n % 12) as u8,
                skills: {
                    let mut s = [0u8; 27];
                    s[0] = 5;
                    s[1] = 5;
                    s
                },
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
        let ok = self.conns.contains(&c);
        if std::env::var("FUZZ_DEBUG").is_ok() && !ok {
            eprintln!("LOGIN FALLIDO");
        }
        ok.then_some(c)
    }
}

/// Nombre válido (sólo letras) a partir de un número.
fn letras(mut n: u32) -> String {
    let mut s = String::new();
    loop {
        s.push((b'a' + (n % 26) as u8) as char);
        n /= 26;
        if n == 0 {
            return s;
        }
    }
}

#[test]
fn paquetes_al_azar_no_provocan_panico() {
    let save = std::env::temp_dir().join(format!("coverao-fuzz-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n",
        data_dir(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let mut f = Fuzz {
        w: ao_server::build_world(&cfg).unwrap(),
        next_conn: 1,
        conns: Vec::new(),
        trace: false,
    };
    let seed: u64 = std::env::var("FUZZ_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x00C0_FFEE_1234_5678);
    let iters: u32 = std::env::var("FUZZ_ITERS")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(6000);
    let mut rng = Rng(seed);
    let mut n_pj = 0u32;
    let mut enviados = 0u32;
    for it in 0..iters {
        // Mantener 4 personajes jugando (recrea los que se desconectan).
        let jugando: Vec<i32> = f.conns.clone();
        if jugando.len() < 4 {
            n_pj += 1;
            let antes = f.conns.clone();
            if std::env::var("FUZZ_DEBUG").is_ok() && n_pj % 500 == 0 {
                for &c in &antes {
                    let sl = f.w.sock_slots.get(&c).copied();
                    let info = sl.map(|s| {
                        let u = &f.w.users[s as usize];
                        (
                            u.name.clone(),
                            u.conn_id,
                            u.flags.user_logged,
                            u.flags.privilegios,
                            u.counters.saliendo,
                        )
                    });
                    eprintln!("  conn {c}: slot {sl:?} {info:?}");
                }
            }
            f.trace = std::env::var("FUZZ_DEBUG").is_ok() && n_pj % 500 == 0;
            let r = f.nuevo_pj(n_pj);
            f.trace = false;
            if std::env::var("FUZZ_DEBUG").is_ok() && n_pj % 500 == 0 {
                eprintln!(
                    "PJ {n_pj}: antes={antes:?} despues={:?} r={r:?} last_user={} num_users={}",
                    f.conns, f.w.last_user, f.w.num_users
                );
            }
            if let Some(c) = r {
                // Alejarlo del punto de entrada: quien entra sobre un usuario lo expulsa
                // (ConnectNewUser, "Alguien se ha conectado donde te encontrabas").
                if let Some(&ui) = f.w.sock_slots.get(&c) {
                    let p = f.w.users[ui as usize].pos;
                    for _ in 0..20 {
                        let x = p.x - 8 + rng.below(17) as i16;
                        let y = p.y - 6 + rng.below(13) as i16;
                        if f.w.legal_pos(p.map, x, y, false, true).unwrap_or(false) {
                            let _ = f.w.warp_user_char(ui, p.map, x, y, false);
                            break;
                        }
                    }
                    f.drain();
                }
                // La mitad son GMs, para ejercitar los comandos de administración.
                if n_pj % 2 == 0 {
                    if let Some(&ui) = f.w.sock_slots.get(&c) {
                        f.w.users[ui as usize].flags.privilegios = player_type::DIOS;
                    }
                }
            }
            continue;
        }
        let c = jugando[rng.below(jugando.len() as u64) as usize];
        if let Some(b) = paquete_al_azar(&mut rng) {
            // `/APAGAR` sólo levanta una bandera para el loop de red: se ignora acá.
            let antes = f.conns.len();
            f.w.data(c, &b);
            f.drain();
            if std::env::var("FUZZ_DEBUG").is_ok() && f.conns.len() + 1 < antes {
                eprintln!("CIERRE MASIVO por paquete {}", b[0]);
            }
            if std::env::var("FUZZ_DEBUG").is_ok() && !f.conns.contains(&c) {
                eprintln!("CIERRE por paquete {}", b[0]);
            }
            // Un GM pudo haber restringido el servidor (`/RESTRINGIR`) o pedido el apagado:
            // se deshace para que el test siga creando personajes.
            f.w.data.server_ini.server_solo_gms = 0;
            enviados += 1;
        }
        match it % 50 {
            0 => f.w.game_timer(),
            10 => f.w.auditoria_timer(),
            20 => f.w.timer_ai(),
            30 => f.w.npc_ataca_timer(),
            40 => f.w.fx_timer(),
            _ => {}
        }
        if it % 1000 == 999 {
            f.w.auto_save_timer();
            f.w.piquete_timer();
        }
        let antes = f.conns.len();
        f.drain();
        if std::env::var("FUZZ_DEBUG").is_ok() && f.conns.len() < antes {
            eprintln!("CIERRE en timer it={}", it % 50);
        }
    }
    eprintln!("enviados={enviados} pjs={n_pj}");
    assert!(enviados > iters / 4, "pocos paquetes válidos: {enviados}");
    assert!(n_pj >= 1);
    let _ = std::fs::remove_dir_all(&save);
}
