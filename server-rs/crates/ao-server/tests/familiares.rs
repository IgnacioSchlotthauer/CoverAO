//! Familiares por clase (D-350, PLAN-COMBATE 2.3): invocación con 3 s de casteo que se corta
//! al moverse o al recibir daño, seguir al dueño, atacar lo que ataca el dueño y lo que se
//! señala con click derecho, experiencia y niveles (550 de vida en el 50), `[FAMILIAR]` del
//! charfile, retirarse al salir, la Veterinaria y el panel del cliente nuevo. Sobre los datos
//! reales con `datos-editados/` encima.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::class;
use ao_data::maps::WorldPos;
use ao_game::familiares::{NIVEL_MAX, NPC_ELEMENTAL_FUEGO, VIDA_NIVEL_MAX};
use ao_game::npc::tipo_ai;
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::estado_familiar;
use ao_protocol::{ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, ServerPacket};
use ao_server::config::Config;
use vb6compat::ini::ProfileFile;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-familiares-datos-{}", std::process::id()));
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
    reloj: Arc<AtomicU32>,
    buzon: std::collections::HashMap<i32, Vec<ServerPacket>>,
    extras: std::collections::HashMap<i32, Vec<PaqueteExtra>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-familiares-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let c = reloj.clone();
        w.ticks = Box::new(move || c.load(Ordering::SeqCst));
        Srv { w, save, reloj, buzon: Default::default(), extras: Default::default() }
    }

    fn avanzar(&self, ms: u32) {
        self.reloj.fetch_add(ms, Ordering::SeqCst);
    }

    fn leer_salida(&mut self) {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => {
                    let mut i = 0;
                    while i < b.len() {
                        match ao_protocol::decode_server(&b[i..]) {
                            DecodedServer::Packet(p, n) => {
                                self.buzon.entry(k).or_default().push(p);
                                i += n;
                            }
                            DecodedServer::Extra(p, n) => {
                                self.extras.entry(k).or_default().push(p);
                                i += n;
                            }
                            _ => break,
                        }
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
    }

    /// Mensajes de consola que recibió `conn`.
    fn drain(&mut self, conn: i32) -> Vec<String> {
        self.leer_salida();
        self.buzon
            .remove(&conn)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| match p {
                ServerPacket::ConsoleMsg { chat, .. } => Some(chat),
                _ => None,
            })
            .collect()
    }

    fn extras(&mut self, conn: i32) -> Vec<PaqueteExtra> {
        self.leer_salida();
        self.extras.remove(&conn).unwrap_or_default()
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
    }

    /// Personaje nuevo de clase `clase` (conexión `2k`).
    fn pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.9.0.{c1}"));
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
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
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
        assert!(self.w.users[ui as usize].flags.user_logged, "no entró {nombre}");
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.min_man = u.stats.max_man;
        self.drain(c2);
        (c2, ui)
    }

    /// Mapa inseguro con un lugar libre de 7x7 sin triggers (lejos de los bordes).
    fn lugar_inseguro(&self) -> WorldPos {
        for m in 2..=self.w.num_maps() {
            if !self.w.map_info(m).map(|i| i.pk).unwrap_or(false) {
                continue;
            }
            for y in 30..=70 {
                for x in 30..=70 {
                    let libre = (-3..=3).all(|dy| {
                        (-3..=3).all(|dx| {
                            self.w.legal_pos(m, x + dx, y + dy, false, true).unwrap_or(false)
                                && self.w.tile(m, x + dx, y + dy).map(|t| t.trigger == 0).unwrap_or(false)
                        })
                    });
                    if libre {
                        return WorldPos { map: m, x, y };
                    }
                }
            }
        }
        panic!("sin mapa inseguro");
    }

    /// Un lugar libre en zona segura (mapa no `Pk` o baldosa con trigger de zona segura).
    fn lugar_seguro(&self) -> WorldPos {
        for m in 1..=self.w.num_maps() {
            let pk = self.w.map_info(m).map(|i| i.pk).unwrap_or(true);
            for y in 20..=80 {
                for x in 20..=80 {
                    let seguro = !pk || self.w.tile(m, x, y).map(|t| t.trigger == ao_data::consts::trigger::ZONASEGURA as i32).unwrap_or(false);
                    if seguro && self.w.legal_pos(m, x, y, false, true).unwrap_or(false) {
                        return WorldPos { map: m, x, y };
                    }
                }
            }
        }
        panic!("sin zona segura");
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        assert_eq!(self.w.users[ui as usize].pos, p);
    }

    /// Invoca con el comando y deja pasar los 3 segundos.
    fn invocar(&mut self, ui: i16) -> i16 {
        self.w.familiar_comando(ui, "INVOCAR");
        self.avanzar(3000);
        self.w.familiares_juego();
        let ni = self.w.users[ui as usize].familiar.npc;
        assert!(ni > 0, "no apareció el familiar");
        ni
    }
}

const COMPAT: &str = "familiares = true\nveterinaria_cura = true";

fn dice(v: &[String], t: &str) -> bool {
    v.iter().any(|m| m.contains(t))
}

#[test]
fn magos_druidas_y_cazadores_reciben_familiar_y_hechizo() {
    let mut s = Srv::nuevo(COMPAT);
    let h = s.w.hechizo_familiar();
    assert_eq!(h, 59, "Llamado al familiar");
    for (k, clase, tipo) in [(1, class::MAGO, NPC_ELEMENTAL_FUEGO), (2, class::DRUIDA, 131), (3, class::CAZADOR, 133)] {
        let (_, ui) = s.pj(k, ["Famuno", "Famdos", "Famtres"][k as usize - 1], clase);
        let f = &s.w.users[ui as usize].familiar;
        assert_eq!((f.tipo, f.nivel, f.muerto), (tipo, 1, false));
        assert!(f.min_hp > 0);
        assert!(s.w.users[ui as usize].stats.user_hechizos.contains(&h));
    }
    let (_, gue) = s.pj(4, "Guerre", class::GUERRERO);
    assert_eq!(s.w.users[gue as usize].familiar.tipo, 0);
    assert!(!s.w.users[gue as usize].stats.user_hechizos.contains(&h));
    // Sin la opción, nada.
    let mut s = Srv::nuevo("familiares = false");
    let (c, ui) = s.pj(1, "Sinfam", class::MAGO);
    assert_eq!(s.w.users[ui as usize].familiar.tipo, 0);
    assert!(!s.w.users[ui as usize].stats.user_hechizos.contains(&h));
    s.w.handle_comando_extra(ui, "FAMILIAR").unwrap();
    assert!(dice(&s.drain(c), "no está habilitado"));
}

#[test]
fn la_invocacion_tarda_3_segundos_y_se_corta() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Invocador", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    // Con el hechizo, como el cliente viejo.
    let slot = s.w.users[ui as usize].stats.user_hechizos.iter().position(|&h| h == 59).unwrap() as i16 + 1;
    s.w.users[ui as usize].flags.target_map = p.map;
    s.w.users[ui as usize].flags.target_x = p.x + 1;
    s.w.users[ui as usize].flags.target_y = p.y;
    s.w.lanzar_hechizo(slot, ui).unwrap();
    assert!(dice(&s.drain(c), "Llamando a tu familiar"));
    assert!(s.w.users[ui as usize].familiar.invocando.is_some());
    s.avanzar(2900);
    s.w.familiares_juego();
    assert_eq!(s.w.users[ui as usize].familiar.npc, 0, "antes de los 3 s no aparece");
    s.avanzar(100);
    s.w.familiares_juego();
    let ni = s.w.users[ui as usize].familiar.npc;
    assert!(ni > 0);
    let n = &s.w.npcs[ni as usize];
    assert_eq!((n.numero, n.maestro_user, n.movement), (NPC_ELEMENTAL_FUEGO, ui, tipo_ai::SIGUE_AMO));
    assert!(dice(&s.drain(c), "acude a tu llamado"));
    // El mismo hechizo lo retira.
    s.w.lanzar_hechizo(slot, ui).unwrap();
    assert_eq!(s.w.users[ui as usize].familiar.npc, 0);
    assert!(!s.w.npcs[ni as usize].flags.npc_active);

    // Moverse corta.
    s.w.familiar_comando(ui, "INVOCAR");
    s.avanzar(1000);
    s.llevar(ui, WorldPos { x: p.x + 1, ..p });
    s.w.familiares_juego();
    assert!(s.w.users[ui as usize].familiar.invocando.is_none());
    assert!(dice(&s.drain(c), "Te moviste"));
    s.avanzar(3000);
    s.w.familiares_juego();
    assert_eq!(s.w.users[ui as usize].familiar.npc, 0);

    // Recibir daño corta.
    s.w.familiar_comando(ui, "INVOCAR");
    s.avanzar(1500);
    s.w.users[ui as usize].stats.min_hp -= 3;
    s.w.familiares_juego();
    assert!(s.w.users[ui as usize].familiar.invocando.is_none());
    assert!(dice(&s.drain(c), "Te golpearon"));

    // En zona segura no se puede.
    let seg = s.lugar_seguro();
    s.llevar(ui, seg);
    s.w.familiar_comando(ui, "INVOCAR");
    assert!(s.w.users[ui as usize].familiar.invocando.is_none());
    assert!(dice(&s.drain(c), "zona segura"));
}

#[test]
fn sigue_al_duenio_y_ataca_lo_que_ataca() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Domador", class::DRUIDA);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    // Sigue al dueño: lo alejamos y corre la IA.
    let lejos = WorldPos { x: p.x + 3, y: p.y + 3, ..p };
    s.llevar(ui, lejos);
    let d0 = (s.w.npcs[ni as usize].pos.x - lejos.x).abs() + (s.w.npcs[ni as usize].pos.y - lejos.y).abs();
    for _ in 0..10 {
        s.w.timer_ai();
    }
    let d1 = (s.w.npcs[ni as usize].pos.x - lejos.x).abs() + (s.w.npcs[ni as usize].pos.y - lejos.y).abs();
    assert!(d1 <= 3 && (d1 < d0 || d0 <= 3), "no lo siguió: {d0} → {d1}");
    // El dueño se teletransporta lejos: lo trae.
    let tele = (10..=90)
        .flat_map(|y| (10..=90).map(move |x| (x, y)))
        .find(|&(x, y)| (x - p.x).abs() + (y - p.y).abs() > 30 && s.w.legal_pos(p.map, x, y, false, true).unwrap_or(false))
        .map(|(x, y)| WorldPos { x, y, ..p })
        .expect("sin lugar lejos");
    s.llevar(ui, tele);
    s.w.familiares_segundo();
    let ni = s.w.users[ui as usize].familiar.npc;
    assert!(ni > 0 && (s.w.npcs[ni as usize].pos.x - s.w.users[ui as usize].pos.x).abs() <= 3);

    // Vuelve al claro.
    s.llevar(ui, lejos);
    s.w.familiares_segundo();
    let ni = s.w.users[ui as usize].familiar.npc;
    // Una criatura hostil que el dueño atacó.
    let zp = WorldPos { x: lejos.x + 2, y: lejos.y, ..lejos };
    let z = s.w.spawn_npc(502, zp, false, false).unwrap();
    assert!(z > 0);
    s.w.npcs[z as usize].stats.min_hp = 100_000;
    s.w.npcs[z as usize].stats.max_hp = 100_000;
    s.w.npcs[z as usize].flags.paralizado = 1;
    s.w.npc_atacado(z, ui).unwrap();
    s.w.familiares_segundo();
    let n = &s.w.npcs[ni as usize];
    assert_eq!((n.movement, n.target_npc), (tipo_ai::NPC_ATACA_NPC, z as i32));
    // Sus golpes le dan experiencia.
    s.w.npcs[ni as usize].poder_ataque = 10_000;
    let exp0 = s.w.users[ui as usize].familiar.exp;
    for _ in 0..20 {
        s.w.npcs[ni as usize].can_attack = 1;
        s.w.npc_ataca_npc(ni, z, false).unwrap();
    }
    let f = &s.w.users[ui as usize].familiar;
    assert!(f.exp > exp0 || f.nivel > 1, "sin experiencia");

    // Click derecho sobre otra criatura lo manda contra ella.
    let zp2 = WorldPos { x: lejos.x - 2, y: lejos.y, ..lejos };
    let z2 = s.w.spawn_npc(502, zp2, false, false).unwrap();
    s.w.npcs[z2 as usize].flags.paralizado = 1;
    s.drain(c);
    s.w.accion(ui, zp2.map, zp2.x, zp2.y).unwrap();
    assert_eq!(s.w.npcs[ni as usize].target_npc, z2 as i32);
    assert!(dice(&s.drain(c), "ataca a"));

    // Si lo atacan a él, sale a defenderlo.
    s.w.follow_amo(ni);
    s.w.users[ui as usize].flags.npc_atacado = 0;
    s.w.npcs[z2 as usize].can_attack = 1;
    s.w.npcs[z2 as usize].target = ui as i32;
    s.w.users[ui as usize].flags.atacado_por_npc = z2;
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[ni as usize].target_npc, z2 as i32);
}

#[test]
fn la_tormenta_del_elemental_de_fuego() {
    let mut s = Srv::nuevo(COMPAT);
    let (_, ui) = s.pj(1, "Piromano", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    let fp = s.w.npcs[ni as usize].pos;
    // Dos criaturas pegadas al elemental.
    let mut zs = Vec::new();
    for (dx, dy) in [(1, 0), (1, 1)] {
        let z = s.w.spawn_npc(502, WorldPos { x: fp.x + dx, y: fp.y + dy, ..fp }, false, false).unwrap();
        s.w.npcs[z as usize].stats.min_hp = 10_000;
        s.w.npcs[z as usize].flags.paralizado = 1;
        zs.push(z);
    }
    let t = zs[0];
    assert!((s.w.npcs[t as usize].pos.x - fp.x).abs() <= 1 && (s.w.npcs[t as usize].pos.y - fp.y).abs() <= 1);
    s.w.npcs[ni as usize].target_npc = t as i32;
    s.w.npcs[ni as usize].movement = tipo_ai::NPC_ATACA_NPC;
    s.w.users[ui as usize].flags.atacado_por_npc = 0;
    s.w.users[ui as usize].flags.npc_atacado = 0;
    s.w.familiares_segundo();
    let hp: Vec<i32> = zs.iter().map(|&z| s.w.npcs[z as usize].stats.min_hp).collect();
    assert!(hp.iter().all(|&h| h < 10_000), "la tormenta no les pegó a todos: {hp:?}");
    // No antes de 6 segundos.
    s.avanzar(5000);
    s.w.familiares_segundo();
    assert_eq!(zs.iter().map(|&z| s.w.npcs[z as usize].stats.min_hp).collect::<Vec<_>>(), hp);
    s.avanzar(1000);
    s.w.familiares_segundo();
    assert!(zs.iter().zip(&hp).all(|(&z, &h)| s.w.npcs[z as usize].stats.min_hp < h));
}

#[test]
fn sube_de_nivel_hasta_550_de_vida() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Entrenador", class::CAZADOR);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    let hp1 = s.w.npcs[ni as usize].stats.max_hp;
    s.w.familiar_sumar_exp(ui, 20);
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 2);
    assert!(s.w.npcs[ni as usize].stats.max_hp > hp1, "el NPC no mejoró");
    assert!(dice(&s.drain(c), "subió al nivel 2"));
    s.w.familiar_sumar_exp(ui, i32::MAX);
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.nivel, f.exp), (NIVEL_MAX, 0));
    assert_eq!(s.w.npcs[ni as usize].stats.max_hp, VIDA_NIVEL_MAX);
    assert_eq!(s.w.info_familiar(ui).max_hp, VIDA_NIVEL_MAX);
}

#[test]
fn se_guarda_en_el_charfile_y_se_retira_al_salir() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Guardado", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    s.w.familiar_comando(ui, "NOMBRE Chispa");
    s.w.familiar_sumar_exp(ui, 20 + 80 + 7);
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 3);
    s.w.npcs[ni as usize].stats.min_hp = 9;
    s.drain(c);
    s.w.close_user(ui);
    assert!(!s.w.npcs[ni as usize].flags.npc_active, "no se retiró al salir");
    let path = s.w.paths.charfile("Guardado");
    let f = ProfileFile::load(&path);
    assert_eq!(f.get("FAMILIAR", "Tipo"), NPC_ELEMENTAL_FUEGO.to_string());
    assert_eq!(f.get("FAMILIAR", "Nombre"), "Chispa");
    assert_eq!(f.get("FAMILIAR", "Nivel"), "3");
    assert_eq!(f.get("FAMILIAR", "Exp"), "7");
    assert_eq!(f.get("FAMILIAR", "MinHP"), "9");
    // El resto del charfile sigue como lo escribe el VB6.
    assert_eq!(f.get("INIT", "Clase"), class::MAGO.to_string());
    // Al volver a entrar lo recupera (retirado: hay que llamarlo de nuevo).
    let u2 = 5i16;
    s.w.users[u2 as usize].name = "Guardado".into();
    s.w.users[u2 as usize].clase = class::MAGO as _;
    s.w.familiar_al_entrar(u2);
    let f = &s.w.users[u2 as usize].familiar;
    assert_eq!((f.nombre.as_str(), f.nivel, f.exp, f.min_hp, f.npc), ("Chispa", 3, 7, 9, 0));
    // El nombre se elige una sola vez.
    assert!(f.nombre_elegido);
}

#[test]
fn la_veterinaria_lo_cura_y_lo_revive() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Cuidador", class::DRUIDA);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    s.drain(c);
    s.w.muere_npc(ni, 0);
    let f = &s.w.users[ui as usize].familiar;
    assert!(f.muerto && f.npc == 0 && f.min_hp == 0);
    assert!(dice(&s.drain(c), "incapacitado"));
    s.w.familiar_comando(ui, "INVOCAR");
    assert!(s.w.users[ui as usize].familiar.invocando.is_none());
    assert!(dice(&s.drain(c), "está muerto"));
    // La Veterinaria (NPC 121) al lado.
    let vp = WorldPos { x: p.x + 1, ..p };
    let vet = s.w.spawn_npc(121, vp, false, false).unwrap();
    let vp = s.w.npcs[vet as usize].pos;
    s.w.accion(ui, vp.map, vp.x, vp.y).unwrap();
    let max = s.w.info_familiar(ui).max_hp;
    let f = &s.w.users[ui as usize].familiar;
    assert!(!f.muerto && f.min_hp == max);
    assert!(dice(&s.drain(c), "resucitado"));
    // Herido: lo cura.
    s.w.users[ui as usize].familiar.min_hp = 1;
    s.w.accion(ui, vp.map, vp.x, vp.y).unwrap();
    assert_eq!(s.w.users[ui as usize].familiar.min_hp, max);
    assert!(dice(&s.drain(c), "curado"));
}

#[test]
fn el_panel_del_cliente_nuevo() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Panel", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    // El cliente viejo no recibe el paquete: /FAMILIAR (si llegara) contesta por consola.
    s.w.familiar_comando(ui, "");
    assert!(s.extras(c).is_empty());
    assert!(dice(&s.drain(c), "nivel 1"));
    s.w.users[ui as usize].cliente_nuevo = true;
    s.w.users[ui as usize].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    s.w.familiar_comando(ui, "");
    let e = s.extras(c);
    let Some(PaqueteExtra::Familiar { abrir: true, info }) = e.last() else { panic!("{e:?}") };
    assert_eq!((info.estado, info.nivel, info.tipo.as_str()), (estado_familiar::RETIRADO, 1, "Elemental de fuego"));
    assert!(info.cuerpo > 0 && info.max_hp > 0 && info.habilidad.contains("Tormenta"));
    // Invocar desde el panel (mismo casteo) actualiza el estado.
    s.w.handle_comando_extra(ui, "FAMILIAR INVOCAR").unwrap();
    s.w.familiares_segundo();
    let e = s.extras(c);
    assert!(e.iter().any(|x| matches!(x, PaqueteExtra::Familiar { info, .. } if info.estado == estado_familiar::INVOCANDO)), "{e:?}");
    s.avanzar(3000);
    s.w.familiares_juego();
    let e = s.extras(c);
    assert!(e.iter().any(|x| matches!(x, PaqueteExtra::Familiar { info, .. } if info.estado == estado_familiar::INVOCADO)), "{e:?}");
    // Sin cambios no se repite.
    s.w.familiares_segundo();
    assert!(s.extras(c).is_empty());
}
