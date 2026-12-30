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
use ao_game::familiares::{
    tipos_de_clase, NIVEL_MAX, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_TIERRA, NPC_ELY, NPC_FUEGO_FATUO, VIDA_NIVEL_MAX,
};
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
        self.pj_con(k, nombre, clase, &[])
    }

    /// Como [`Srv::pj`], mandando `antes` (bytes crudos: saludo, paquetes extra) justo antes de
    /// `LoginNewChar`.
    fn pj_con(&mut self, k: i32, nombre: &str, clase: u8, antes: &[u8]) -> (i32, i16) {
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
        if !antes.is_empty() {
            self.w.data(c2, antes);
        }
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
        u.stats.elv = 50; // D-513: el familiar no pasa del nivel del dueño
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

/// D-430: estas pruebas son del llamado de 3 s (D-350); el de 5 s está en `invocaciones_y_golpes.rs`.
const COMPAT: &str = "familiares = true\nveterinaria_cura = true\ninvocaciones_con_tiempos = false";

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
    // D-351: las otras clases mágicas eligen entre los tres elementales y la Ely.
    for (k, clase, nombre) in [(5, class::CLERIGO, "Famcle"), (6, class::BARDO, "Fambar"), (7, class::NIGROMANTE, "Famnig")] {
        let (_, ui) = s.pj(k, nombre, clase);
        let f = &s.w.users[ui as usize].familiar;
        assert_eq!((f.tipo, f.tipo_elegido), (NPC_ELEMENTAL_FUEGO, false));
        assert_eq!(tipos_de_clase(clase), &[NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_TIERRA, NPC_ELY]);
    }
    assert_eq!(tipos_de_clase(class::MAGO), &[NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_TIERRA, NPC_ELY, NPC_FUEGO_FATUO]);
    assert!(tipos_de_clase(class::DRUIDA).contains(&NPC_ELY) && tipos_de_clase(class::DRUIDA)[0] == 131);
    assert!(!tipos_de_clase(class::CAZADOR).contains(&NPC_ELY));
    for c in [class::GUERRERO, class::PALADIN, class::ASESINO, class::LADRON, class::GLADIADOR] {
        assert!(tipos_de_clase(c).is_empty());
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
    s.w.familiar_sumar_exp(ui, 100);
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 2);
    assert!(s.w.npcs[ni as usize].stats.max_hp > hp1, "el NPC no mejoró");
    assert!(dice(&s.drain(c), "subió al nivel 2"));
    s.w.familiar_sumar_exp(ui, i32::MAX);
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.nivel, f.exp), (NIVEL_MAX, 0));
    assert_eq!(s.w.npcs[ni as usize].stats.max_hp, VIDA_NIVEL_MAX);
    assert_eq!(s.w.info_familiar(ui).max_hp, VIDA_NIVEL_MAX);
}

/// D-513: el familiar no pasa del nivel de su dueño; junta un nivel de experiencia y sube con el
/// primer golpe después de que sube el dueño.
#[test]
fn no_pasa_del_nivel_del_duenio() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Alumno", class::MAGO);
    s.w.users[ui as usize].stats.elv = 3;
    s.w.familiar_sumar_exp(ui, 1_000_000);
    let f = |s: &Srv| (s.w.users[ui as usize].familiar.nivel, s.w.users[ui as usize].familiar.exp);
    assert_eq!(f(&s), (3, ao_game::familiares::exp_siguiente(3)));
    assert!(dice(&s.drain(c), "no puede pasar tu nivel"));
    s.w.familiar_sumar_exp(ui, 50);
    assert_eq!(f(&s).0, 3);
    assert!(!dice(&s.drain(c), "no puede pasar tu nivel"), "avisa una sola vez");
    s.w.users[ui as usize].stats.elv = 4;
    s.w.familiar_sumar_exp(ui, 10);
    assert_eq!(f(&s), (4, 10));
    // Uno que ya tenía más nivel que su dueño (de antes) lo conserva.
    s.w.users[ui as usize].familiar.nivel = 20;
    s.w.familiar_sumar_exp(ui, 1_000_000);
    assert_eq!(f(&s).0, 20);
}

#[test]
fn se_guarda_en_el_charfile_y_se_retira_al_salir() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Guardado", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    s.w.familiar_comando(ui, "NOMBRE Chispa");
    s.w.familiar_sumar_exp(ui, 100 + 400 + 7);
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

/// Mago con la criatura `tipo` (elegida con el comando) en el nivel `nivel`, invocada en un
/// claro. Devuelve (conexión, usuario, familiar, lugar).
fn con_familiar(s: &mut Srv, k: i32, nombre: &str, tipo_n: &str, nivel: u8) -> (i32, i16, i16, WorldPos) {
    let (c, ui) = s.pj(k, nombre, class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    s.w.familiar_comando(ui, &format!("TIPO {tipo_n}"));
    assert!(s.w.users[ui as usize].familiar.tipo_elegido, "{:?}", s.drain(c));
    s.w.users[ui as usize].familiar.nivel = nivel;
    s.w.users[ui as usize].familiar.min_hp = 100_000;
    let ni = s.invocar(ui);
    s.drain(c);
    (c, ui, ni, p)
}

/// Criatura hostil (Lobo, 502) quieta al lado de `p`, con mucha vida.
fn bicho(s: &mut Srv, p: WorldPos) -> i16 {
    let z = s.w.spawn_npc(502, p, false, false).unwrap();
    assert!(z > 0);
    let n = &mut s.w.npcs[z as usize];
    n.stats.min_hp = 100_000;
    n.stats.max_hp = 100_000;
    z
}

/// D-645: con la mascota de otro valen las reglas de pelear con el dueño: ni en su ciudad, ni a la de alguien del bando, ni a la de uno
/// de nivel bajo; en la sala de duelos, siempre.
#[test]
fn la_mascota_tiene_las_protecciones_del_duenio() {
    let mut s = Srv::nuevo(&format!("{COMPAT}\nalineacion = true"));
    let (_, mago, ni, p) = con_familiar(&mut s, 1, "Mago", "ely", 5);
    let (c, otro) = s.pj(2, "Otro", class::GUERRERO);
    s.llevar(otro, WorldPos { x: p.x + 2, ..p });
    let bando = |s: &mut Srv, ui: i16, imperial: bool, renegado: bool| {
        let f = &mut s.w.users[ui as usize].faccion;
        (f.ciudadano, f.republicano, f.renegado) = (imperial as u8, 0, renegado as u8);
    };
    for u in [mago, otro] {
        s.w.users[u as usize].stats.elv = 50;
        s.w.users[u as usize].flags.modo_combate = true;
        s.w.users[u as usize].flags.seguro = false;
    }
    bando(&mut s, mago, true, false);
    bando(&mut s, otro, true, false);
    s.drain(c);
    assert!(!s.w.puede_atacar_npc(otro, ni).unwrap());
    assert!(dice(&s.drain(c), "alguien de tu bando"));
    // Un renegado, en el campo, sí; a la de uno de nivel 8, no.
    bando(&mut s, otro, false, true);
    assert!(s.w.puede_atacar_npc(otro, ni).unwrap(), "{:?}", s.drain(c));
    s.w.users[mago as usize].stats.elv = 8;
    assert!(!s.w.puede_atacar_npc(otro, ni).unwrap());
    s.w.users[mago as usize].stats.elv = 50;
    // En una sala de duelo, aunque sean del mismo bando.
    bando(&mut s, otro, true, false);
    let donde = [s.w.users[mago as usize].pos, s.w.users[otro as usize].pos];
    for q in donde {
        s.w.tile_mut(q.map, q.x, q.y).unwrap().trigger = 6;
    }
    assert!(s.w.puede_atacar_npc(otro, ni).unwrap());
}

/// D-424: se elige cuál de sus criaturas llamar, las veces que quiera (antes D-351: una sola
/// vez); cada una conserva su progreso.
#[test]
fn elegir_la_criatura_y_se_guarda() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Elector", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    // Sin número: la lista con las descripciones de Expansiones y el nivel de cada una.
    s.w.familiar_comando(ui, "TIPO");
    let m = s.drain(c);
    assert!(dice(&m, "4 Ely (Ely, nivel 1): Te protegerá constantemente") && dice(&m, "2 Elemental de agua (Elemental de agua, nivel 1): Con su cuerpo acuoso paralizará"), "{m:?}");
    assert!(dice(&m, "1 Elemental de fuego (Elemental de fuego, nivel 1) [elegido]"), "{m:?}");
    s.w.familiar_comando(ui, "INFO ely");
    let m = s.drain(c);
    assert!(dice(&m, "Nivel 15: Curar heridas graves") && dice(&m, "Nivel 30: Paralizar"), "{m:?}");
    // Invocado: se retira solo y se elige la Ely, que empieza en nivel 1; el fuego conserva lo suyo.
    s.w.users[ui as usize].familiar.nivel = 7;
    s.w.users[ui as usize].familiar.exp = 33;
    let ni = s.invocar(ui);
    s.drain(c);
    s.w.familiar_comando(ui, "TIPO 4");
    let m = s.drain(c);
    assert!(dice(&m, "se retira a descansar") && dice(&m, "Elegiste: Ely (Ely), nivel 1"), "{m:?}");
    assert!(!s.w.npcs[ni as usize].flags.npc_active, "no se retiró");
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.tipo, f.tipo_elegido, f.nivel, f.exp, f.nombre.as_str(), f.npc), (NPC_ELY, true, 1, 0, "Ely", 0));
    let fuego = f.otros.iter().find(|x| x.tipo == NPC_ELEMENTAL_FUEGO).unwrap();
    assert_eq!((fuego.nivel, fuego.exp), (7, 33));
    // La misma otra vez: nada.
    s.w.familiar_comando(ui, "ELEGIR ely");
    assert!(dice(&s.drain(c), "ya es tu familiar elegido"));
    // Se guarda y se recupera.
    s.w.close_user(ui);
    let f = ProfileFile::load(&s.w.paths.charfile("Elector"));
    assert_eq!((f.get("FAMILIAR", "Tipo"), f.get("FAMILIAR", "TipoElegido")), (NPC_ELY.to_string(), "1".to_string()));
    let u2 = 5i16;
    s.w.users[u2 as usize].name = "Elector".into();
    s.w.users[u2 as usize].clase = class::MAGO as _;
    s.w.familiar_al_entrar(u2);
    let f = &s.w.users[u2 as usize].familiar;
    assert_eq!((f.tipo, f.tipo_elegido, f.nivel), (NPC_ELY, true, 1));
    let fuego = f.otros.iter().find(|x| x.tipo == NPC_ELEMENTAL_FUEGO).unwrap();
    assert_eq!((fuego.nivel, fuego.exp), (7, 33));
}

#[test]
fn las_habilidades_se_aprenden_al_subir_de_nivel() {
    let mut s = Srv::nuevo(COMPAT);
    // Los hechizos de Hechizos.dat que usan hacen lo que dice la habilidad.
    use ao_game::familiares::{habilidades_activas, Efecto};
    let todas: Vec<_> = tipos_de_clase(class::DRUIDA)
        .iter()
        .chain(tipos_de_clase(class::MAGO))
        .flat_map(|&t| (1..=NIVEL_MAX).flat_map(move |n| habilidades_activas(t, n)))
        .collect();
    for h in &todas {
        {
            if h.hechizo == 0 {
                continue;
            }
            let sp = s.w.data.spells.get(h.hechizo as i32).unwrap();
            let ok = match h.efecto {
                Efecto::Dano | Efecto::Tormenta { .. } => sp.sube_h_p == 2 && sp.max_h_p > 0,
                Efecto::Cura { .. } => sp.sube_h_p == 1 && sp.max_h_p > 0,
                Efecto::Paraliza => sp.paraliza == 1 || sp.inmoviliza == 1,
                Efecto::QuitaParalisis => sp.remover_paralisis == 1,
                Efecto::CuraVeneno => sp.cura_veneno == 1,
                _ => false,
            };
            assert!(ok, "{} usa el hechizo {} ({})", h.nombre, h.hechizo, sp.nombre);
        }
    }
    let (c, ui) = s.pj(1, "Aprendiz", class::MAGO);
    s.w.familiar_comando(ui, "TIPO ely");
    s.drain(c);
    // Cada 3 niveles mejora: del 2 al 3, más potencia.
    s.w.users[ui as usize].familiar.nivel = 2;
    s.w.familiar_sumar_exp(ui, 100 * 2 * 2);
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 3);
    let m = s.drain(c);
    assert!(dice(&m, "mejoró: Proyectil mágico: 115% de potencia"), "{m:?}");
    // Del 4 al 5 no hay mejora.
    s.w.familiar_sumar_exp(ui, 100 * 3 * 3);
    assert!(!dice(&s.drain(c), "mejoró"));
    // En el 15 aprende a curar.
    s.w.users[ui as usize].familiar.nivel = 14;
    s.w.familiar_sumar_exp(ui, 100 * 14 * 14);
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 15);
    assert!(dice(&s.drain(c), "aprendió: Curar heridas graves"));
    let i = s.w.info_familiar(ui);
    assert!(
        i.habilidad.contains("Ahora: Misil mágico") && i.habilidad.contains("Curar heridas graves") && i.habilidad.contains("Próxima mejora, en el nivel 18: Curar heridas graves: bajo el 60% de vida"),
        "{}",
        i.habilidad
    );
}

#[test]
fn la_ely_ataca_y_cura_al_duenio_desde_el_15() {
    let mut s = Srv::nuevo(COMPAT);
    // Nivel 14: sólo ataca (Proyectil mágico) a lo que ataca el dueño.
    let (c, ui, ni, p) = con_familiar(&mut s, 1, "Curado", "4", 14);
    let z = bicho(&mut s, WorldPos { x: p.x + 3, ..p });
    s.w.npcs[z as usize].flags.paralizado = 1;
    s.w.npc_atacado(z, ui).unwrap();
    let max = s.w.users[ui as usize].stats.max_hp;
    s.w.users[ui as usize].stats.min_hp = max / 10;
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[ni as usize].target_npc, z as i32);
    assert!(s.w.npcs[z as usize].stats.min_hp < 100_000, "no le lanzó el proyectil");
    assert_eq!(s.w.users[ui as usize].stats.min_hp, max / 10, "en el 14 no cura");
    // Nivel 15: primero cura al dueño.
    s.w.users[ui as usize].familiar.nivel = 15;
    s.avanzar(6000);
    s.drain(c);
    s.w.familiares_segundo();
    assert!(s.w.users[ui as usize].stats.min_hp > max / 10, "no lo curó");
    assert!(dice(&s.drain(c), "te curó"));
    // Sano no lo cura.
    s.w.users[ui as usize].stats.min_hp = max;
    s.avanzar(6000);
    s.w.familiares_segundo();
    assert!(!dice(&s.drain(c), "te curó"));
    // Nivel 40: le quita la parálisis.
    s.w.users[ui as usize].familiar.nivel = 40;
    s.w.users[ui as usize].flags.paralizado = 1;
    s.avanzar(6000);
    s.w.familiares_segundo();
    assert_eq!(s.w.users[ui as usize].flags.paralizado, 0);
    assert!(dice(&s.drain(c), "te quitó la parálisis"));
}

#[test]
fn la_ely_paraliza_al_objetivo_desde_el_30() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui, ni, p) = con_familiar(&mut s, 1, "Paraliza", "ely", 29);
    let z = bicho(&mut s, WorldPos { x: p.x + 3, ..p });
    s.w.npcs[z as usize].flags.afecta_paralisis = 0;
    s.w.npc_atacado(z, ui).unwrap();
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[ni as usize].target_npc, z as i32);
    assert_eq!(s.w.npcs[z as usize].flags.paralizado, 0, "en el 29 no paraliza");
    s.w.users[ui as usize].familiar.nivel = 30;
    s.avanzar(1000);
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[z as usize].flags.paralizado, 1);
    assert!(s.w.npcs[z as usize].contadores.paralisis > 0);
    assert!(dice(&s.drain(c), "paralizó a"));
    // Una criatura inmune no.
    let z2 = bicho(&mut s, WorldPos { x: p.x - 3, ..p });
    s.w.npcs[z2 as usize].flags.afecta_paralisis = 1;
    s.w.follow_amo(ni);
    s.w.users[ui as usize].flags.npc_atacado = 0;
    s.w.npc_atacado(z2, ui).unwrap();
    s.avanzar(30_000);
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[ni as usize].target_npc, z2 as i32);
    assert_eq!(s.w.npcs[z2 as usize].flags.paralizado, 0);
}

#[test]
fn el_elemental_de_agua_paraliza_y_el_de_tierra_inmoviliza() {
    let mut s = Srv::nuevo(COMPAT);
    let (_, ui, _, p) = con_familiar(&mut s, 1, "Acuoso", "agua", 1);
    let z = bicho(&mut s, WorldPos { x: p.x + 3, ..p });
    s.w.npc_atacado(z, ui).unwrap();
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[z as usize].flags.paralizado, 1);
    let (_, ui, _, p) = con_familiar(&mut s, 2, "Terroso", "tierra", 1);
    let z = bicho(&mut s, WorldPos { x: p.x + 3, ..p });
    s.w.npc_atacado(z, ui).unwrap();
    s.w.familiares_segundo();
    let n = &s.w.npcs[z as usize];
    assert_eq!((n.flags.inmovilizado, n.flags.paralizado), (1, 0));
}

#[test]
fn el_elemental_de_tierra_provoca_desde_el_15() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui, ni, p) = con_familiar(&mut s, 1, "Tanque", "tierra", 14);
    let z = bicho(&mut s, WorldPos { x: p.x + 2, ..p });
    let ataca_al_duenio = |s: &mut Srv| {
        let n = &mut s.w.npcs[z as usize];
        n.target = ui as i32;
        n.target_npc = 0;
        n.movement = tipo_ai::NPC_DEFENSA;
        s.w.users[ui as usize].flags.atacado_por_npc = z;
    };
    ataca_al_duenio(&mut s);
    s.w.familiares_segundo();
    assert_eq!(s.w.npcs[z as usize].target, ui as i32, "en el 14 no provoca");
    s.w.users[ui as usize].familiar.nivel = 15;
    s.w.npc_atacado(z, ui).unwrap(); // el dueño le pegó primero
    ataca_al_duenio(&mut s);
    s.avanzar(1000);
    s.drain(c);
    s.w.familiares_segundo();
    let va = |s: &Srv| {
        let n = &s.w.npcs[z as usize];
        (n.target, n.target_npc, n.movement)
    };
    assert_eq!(va(&s), (0, ni as i32, tipo_ai::NPC_ATACA_NPC));
    assert!(dice(&s.drain(c), "provoca a"));
    // D-647: y no vuelve con el dueño al turno siguiente.
    for _ in 0..3 {
        s.w.timer_ai();
    }
    assert_eq!(va(&s).1, ni as i32, "{:?}", va(&s));
    // Defensa extra: +2 en el 14, +5 en el 30 (más la de nivel, 1 cada 5).
    assert_eq!(s.w.stats_familiar(ui).def, 14 / 5 + 2);
    s.w.users[ui as usize].familiar.nivel = 30;
    assert_eq!(s.w.stats_familiar(ui).def, 29 / 5 + 5);
}

#[test]
fn el_panel_muestra_las_criaturas_para_elegir() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Panelista", class::MAGO);
    s.w.users[ui as usize].cliente_nuevo = true;
    s.w.users[ui as usize].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    s.w.familiar_comando(ui, "");
    let e = s.extras(c);
    let Some(PaqueteExtra::FamiliarTipos { puede_elegir: true, actual, opciones }) = e.iter().find(|x| matches!(x, PaqueteExtra::FamiliarTipos { .. })) else { panic!("{e:?}") };
    assert_eq!(*actual, NPC_ELEMENTAL_FUEGO);
    let nombres: Vec<&str> = opciones.iter().map(|o| o.nombre.as_str()).collect();
    assert_eq!(nombres, ["Elemental de fuego", "Elemental de agua", "Elemental de tierra", "Ely", "Fuego fatuo"]);
    let ely = &opciones[3];
    assert!(ely.cuerpo > 0 && ely.desc.contains("conjuros defensivos"));
    let niveles: Vec<u8> = ely.habilidades.iter().map(|h| h.nivel).collect();
    assert_eq!(niveles, ao_game::familiares::mejoras(NPC_ELY).iter().map(|x| x.nivel).collect::<Vec<_>>());
    assert!(niveles.contains(&3) && niveles.contains(&48) && niveles.contains(&50));
    assert_eq!(ely.habilidades[1].nombre, "Proyectil mágico: 115% de potencia");
    // Elegir desde el panel: el estado nuevo llega solo (D-424: se puede volver a elegir).
    s.w.handle_comando_extra(ui, "FAMILIAR TIPO 4").unwrap();
    let e = s.extras(c);
    assert!(e.iter().any(|x| matches!(x, PaqueteExtra::FamiliarTipos { puede_elegir: true, actual, .. } if *actual == NPC_ELY)), "{e:?}");
    assert!(e.iter().any(|x| matches!(x, PaqueteExtra::Familiar { info, .. } if info.tipo == "Ely")), "{e:?}");
    // Un cliente nuevo de la versión 5 recibe sólo el panel de siempre.
    s.w.users[ui as usize].cliente_nuevo_version = 5;
    s.w.familiar_comando(ui, "");
    assert!(s.extras(c).iter().all(|x| matches!(x, PaqueteExtra::Familiar { .. })));
}

/// El daño (y la curación) esperado de cada habilidad nunca baja al subir de nivel, con los
/// hechizos de verdad de `Hechizos.dat`; y a nivel 50 queda por debajo de un jugador.
#[test]
fn el_danio_de_los_familiares_sube_parejo() {
    use ao_game::familiares::{habilidades_activas, Efecto};
    let s = Srv::nuevo(COMPAT);
    let mut tipos: Vec<i16> = (1..=18u8).flat_map(|c| tipos_de_clase(c).iter().copied()).collect();
    tipos.sort();
    tipos.dedup();
    for t in tipos {
        let mut antes: std::collections::HashMap<&str, i32> = Default::default();
        for n in 1..=NIVEL_MAX {
            for h in habilidades_activas(t, n) {
                if !matches!(h.efecto, Efecto::Dano | Efecto::Cura { .. }) {
                    continue;
                }
                let sp = s.w.data.spells.get(h.hechizo as i32).unwrap();
                // Promedio por golpe (x100) y por 10 segundos.
                let prom = (sp.min_h_p as i32 + sp.max_h_p as i32) * h.potencia / 2;
                let por_10s = prom * 10_000 / h.cada_ms;
                let a = antes.entry(h.clave).or_insert(0);
                assert!(por_10s >= *a, "{t} {} en el {n}: el daño por segundo baja ({por_10s} < {a})", h.clave);
                *a = por_10s;
                if n == NIVEL_MAX && matches!(h.efecto, Efecto::Dano) {
                    // Menos de 25 de daño por segundo (un mago de nivel alto hace más).
                    assert!(por_10s < 25_000, "{t} {}: {} por segundo", h.clave, por_10s / 1000);
                }
            }
        }
    }
}

/// C-195: el familiar elegido en la pantalla de crear personaje del cliente nuevo
/// (`FamiliarInicial`, antes de `LoginNewChar`) queda guardado con su nombre y ya elegido.
#[test]
fn el_familiar_elegido_al_crear_se_guarda_con_su_nombre() {
    use ao_protocol::PaqueteExtraCliente;
    let hola = ao_protocol::hola_cliente_nuevo().to_vec();
    let con = |tipo: i16, nombre: &str| {
        let mut b = hola.clone();
        b.extend(PaqueteExtraCliente::FamiliarInicial { tipo, nombre: nombre.into() }.bytes());
        b
    };
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj_con(1, "Creadora", class::MAGO, &con(NPC_ELY, "  Luz   del  Alba "));
    let f = s.w.users[ui as usize].familiar.clone();
    assert_eq!((f.tipo, f.tipo_elegido, f.nombre.as_str(), f.nombre_elegido, f.nivel), (NPC_ELY, true, "Luz del Alba", true, 1));
    let path = s.w.paths.charfile("Creadora");
    let ini = ProfileFile::load(&path);
    assert_eq!(
        (ini.get("FAMILIAR", "Tipo"), ini.get("FAMILIAR", "TipoElegido"), ini.get("FAMILIAR", "Nombre"), ini.get("FAMILIAR", "NombreElegido")),
        (NPC_ELY.to_string(), "1".to_string(), "Luz del Alba".to_string(), "1".to_string())
    );
    // El nombre ya está puesto.
    s.w.familiar_comando(ui, "NOMBRE Otro");
    assert_eq!(s.w.users[ui as usize].familiar.nombre, "Luz del Alba");
    // D-424: en el juego puede elegir otra criatura (con su propio nombre y nivel) y volver.
    s.w.familiar_comando(ui, "TIPO 1");
    assert_eq!((s.w.users[ui as usize].familiar.tipo, s.w.users[ui as usize].familiar.nombre.as_str()), (NPC_ELEMENTAL_FUEGO, "Elemental de fuego"));
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.w.familiar_comando(ui, "ELEGIR ely");
    assert_eq!((s.w.users[ui as usize].familiar.tipo, s.w.users[ui as usize].familiar.nombre.as_str()), (NPC_ELY, "Luz del Alba"));
    s.drain(c);
    // Se guarda al salir y se recupera.
    s.w.close_user(ui);
    let ini = ProfileFile::load(&path);
    assert_eq!((ini.get("FAMILIAR", "Tipo"), ini.get("FAMILIAR", "Nombre")), (NPC_ELY.to_string(), "Luz del Alba".to_string()));

    // Nombre inválido: la criatura queda elegida y el nombre se pone en el juego.
    let (_, ui) = s.pj_con(2, "Creador", class::MAGO, &con(NPC_ELEMENTAL_AGUA, "R2D2"));
    let f = s.w.users[ui as usize].familiar.clone();
    assert_eq!((f.tipo, f.tipo_elegido, f.nombre_elegido), (NPC_ELEMENTAL_AGUA, true, false));
    // Igual al del personaje: tampoco.
    let (_, ui) = s.pj_con(3, "Tocayo", class::MAGO, &con(NPC_ELEMENTAL_TIERRA, "tocayo"));
    assert!(!s.w.users[ui as usize].familiar.nombre_elegido);
    // Una criatura de otra clase (el lobo no es del mago) o una clase sin familiar: se ignora,
    // como si no hubiera elegido.
    let (_, ui) = s.pj_con(4, "Lobero", class::MAGO, &con(tipos_de_clase(class::CAZADOR)[0], "Colmillo"));
    let f = s.w.users[ui as usize].familiar.clone();
    assert_eq!((f.tipo, f.tipo_elegido, f.nombre_elegido), (NPC_ELEMENTAL_FUEGO, false, false));
    let (_, ui) = s.pj_con(5, "Guerrera", class::GUERRERO, &con(NPC_ELY, "Chispa"));
    assert_eq!(s.w.users[ui as usize].familiar.tipo, 0);
    assert!(ProfileFile::load(&s.w.paths.charfile("Guerrera")).get("FAMILIAR", "TipoElegido") != "1");
    // Sin elegir (el cliente viejo): el primero de la clase, sin elegir todavía.
    let (_, ui) = s.pj(6, "Viejo", class::DRUIDA);
    let f = s.w.users[ui as usize].familiar.clone();
    assert_eq!((f.tipo, f.tipo_elegido), (tipos_de_clase(class::DRUIDA)[0], false));
}

/// C-195: `FamiliarInicial` sólo vale de un cliente nuevo con versión 7 o más; de otra
/// conexión es un paquete desconocido y se corta, como el VB6.
#[test]
fn familiar_inicial_de_un_cliente_viejo_corta() {
    use ao_protocol::PaqueteExtraCliente;
    let mut s = Srv::nuevo(COMPAT);
    s.w.accept(1, "10.9.1.1");
    let p = PaqueteExtraCliente::FamiliarInicial { tipo: NPC_ELY, nombre: "Chispa".into() }.bytes();
    s.w.data(1, &p);
    s.leer_salida();
    assert!(!s.w.sock_slots.contains_key(&1), "el VB6 no lo conoce: se corta");
    // Cliente nuevo de versión 6: tampoco.
    s.w.accept(3, "10.9.1.3");
    let mut b = vec![ao_protocol::ID_HOLA_CLIENTE_NUEVO, 6];
    b.extend(&p);
    s.w.data(3, &b);
    s.leer_salida();
    assert!(!s.w.sock_slots.contains_key(&3));
}

/// C-195: `{JUEGO}` del MOTD (`datos-editados/Dat/Motd.ini`) sale con `[INIT] NombreJuego`
/// (sin la clave, "LegionAO").
#[test]
fn el_motd_lleva_el_nombre_del_juego() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Lector", class::GUERRERO);
    assert_eq!(s.w.data.server_ini.nombre_juego, ao_data::server_ini::NOMBRE_JUEGO_DEFECTO);
    let chat = |s: &mut Srv| -> Vec<String> {
        s.leer_salida();
        s.buzon
            .remove(&c)
            .unwrap_or_default()
            .into_iter()
            .filter_map(|p| match p {
                ServerPacket::GuildChat { chat } => Some(chat),
                _ => None,
            })
            .collect()
    };
    s.w.send_motd(ui);
    let m = chat(&mut s);
    assert!(m.iter().any(|l| l.starts_with("Bienvenido a LegionAO.")), "{m:?}");
    assert!(!m.iter().any(|l| l.contains("{JUEGO}") || l.contains("CoverAO")), "{m:?}");
    s.w.data.server_ini.nombre_juego = "OtroAO".into();
    s.w.send_motd(ui);
    assert!(chat(&mut s).iter().any(|l| l.starts_with("Bienvenido a OtroAO.")));
}

/// D-414: el familiar camina detrás del dueño aunque éste se le adelante (dos pasos por tic de
/// IA si quedó a más de 5) y aunque esté oculto, en vez de esperar a "teletransportarse".
#[test]
fn el_familiar_alcanza_al_duenio_caminando() {
    let mut s = Srv::nuevo(COMPAT);
    let (_c, ui) = s.pj(1, "Pastor", class::DRUIDA);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar(ui);
    let d = |s: &Srv| {
        let (a, b) = (s.w.npcs[ni as usize].pos, s.w.users[ui as usize].pos);
        (a.x - b.x).abs() as i32 + (a.y - b.y).abs() as i32
    };
    // El dueño se aleja más de 5 baldosas (sin pasar las 14 del teletransporte), oculto.
    let fpos = s.w.npcs[ni as usize].pos;
    let lejos = (10..=90)
        .flat_map(|y| (10..=90).map(move |x| (x, y)))
        .map(|(x, y)| WorldPos { x, y, ..p })
        .filter(|q| {
            let dd = (q.x - fpos.x).abs() + (q.y - fpos.y).abs();
            (8..=10).contains(&dd) && (q.x == fpos.x || q.y == fpos.y)
        })
        .find(|q| {
            let (dx, dy) = ((q.x - fpos.x).signum(), (q.y - fpos.y).signum());
            let n = (q.x - fpos.x).abs().max((q.y - fpos.y).abs());
            (1..=n).all(|i| s.w.legal_pos(p.map, fpos.x + dx * i, fpos.y + dy * i, false, true).unwrap_or(false))
        })
        .expect("sin camino recto");
    s.llevar(ui, lejos);
    s.w.users[ui as usize].flags.oculto = 1;
    let d0 = d(&s);
    s.avanzar(190);
    s.w.timer_ai();
    assert_eq!(d(&s), d0 - 1, "el segundo paso no va pegado al primero");
    s.avanzar(190);
    s.w.game_timer();
    let d1 = d(&s);
    assert_eq!(s.w.users[ui as usize].familiar.npc, ni);
    assert!(d1 <= d0 - 2, "no dio dos pasos: {d0} → {d1}");
    for _ in 0..6 {
        s.avanzar(190);
        s.w.timer_ai();
        s.avanzar(190);
        s.w.game_timer();
        s.w.familiares_segundo();
    }
    assert_eq!(s.w.users[ui as usize].familiar.npc, ni, "se teletransportó en vez de caminar");
    assert!(d(&s) <= 3, "no llegó: {}", d(&s));
}

// ---------------------------------------------------------------------- D-424: varios familiares

/// Sale del juego (guarda el charfile).
fn salir(s: &mut Srv, c: i32, ui: i16) {
    s.w.closed(c);
    s.w.close_user(ui);
    s.w.take_outbox();
    assert!(!s.w.users[ui as usize].flags.user_logged);
}

/// Vuelve a entrar con `nombre` de la cuenta `cta{k}` (conexión `100 + k`).
fn reentrar(s: &mut Srv, k: i32, nombre: &str) -> (i32, i16) {
    let c = 100 + k;
    s.w.accept(c, &format!("10.9.2.{k}"));
    s.enviar(c, &ClientPacket::ConnectAccount { user_name: format!("cta{k}"), user_password: "clave".into() });
    s.enviar(c, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta: format!("cta{k}") });
    let ui = *s.w.sock_slots.get(&c).unwrap_or_else(|| panic!("no volvió a entrar {nombre}"));
    assert!(s.w.users[ui as usize].flags.user_logged);
    s.drain(c);
    (c, ui)
}

/// (tipo, nivel, exp, vida, muerto, nombre) de cada criatura, ordenado por tipo.
fn progresos(s: &Srv, ui: i16) -> Vec<(i16, u8, i32, i32, bool, String)> {
    let mut v: Vec<_> = s.w.users[ui as usize].familiar.todos().into_iter().map(|p| (p.tipo, p.nivel, p.exp, p.min_hp, p.muerto, p.nombre)).collect();
    v.sort();
    v
}

/// D-424: cada criatura sube de nivel por su cuenta y la experiencia va sólo a la que pelea; la
/// elegida es la que aparece, con su nivel y su vida.
#[test]
fn cada_familiar_sube_de_nivel_por_su_cuenta() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Criador", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    // Tiene las cinco criaturas del mago, todas en nivel 1.
    let todos = progresos(&s, ui);
    assert_eq!(todos.len(), tipos_de_clase(class::MAGO).len());
    assert!(todos.iter().all(|x| x.1 == 1 && x.3 > 0 && !x.4), "{todos:?}");
    // El fuego pelea y sube al 5 (100+400+900+1600 = 3000).
    let ni = s.invocar(ui);
    assert_eq!(s.w.npcs[ni as usize].numero, NPC_ELEMENTAL_FUEGO);
    s.w.familiar_dano_hecho(ni, 3000 + 11);
    assert_eq!((s.w.users[ui as usize].familiar.nivel, s.w.users[ui as usize].familiar.exp), (5, 11));
    let antes = progresos(&s, ui);
    assert!(antes.iter().filter(|x| x.0 != NPC_ELEMENTAL_FUEGO).all(|x| x.1 == 1 && x.2 == 0), "los otros no suben: {antes:?}");
    // Le pegan al fuego y se cambia a la Ely (que se retire hace falta que no lo hayan golpeado recién).
    s.w.npcs[ni as usize].stats.min_hp -= 7;
    s.w.familiares_segundo();
    s.avanzar(6000);
    s.drain(c);
    s.w.familiar_comando(ui, "ELEGIR ely");
    assert!(!s.w.npcs[ni as usize].flags.npc_active, "{:?}", s.drain(c));
    let fuego = s.w.users[ui as usize].familiar.otros.iter().find(|x| x.tipo == NPC_ELEMENTAL_FUEGO).unwrap().clone();
    let max5 = ao_game::familiares::stats_nivel(&s.w.base_familiar(NPC_ELEMENTAL_FUEGO), 5).max_hp;
    assert_eq!((fuego.nivel, fuego.exp, fuego.min_hp), (5, 11, max5 - 7), "el fuego guarda su vida");
    // La Ely aparece con lo suyo: nivel 1 y su vida.
    s.avanzar(1000);
    let ely = s.invocar(ui);
    let st1 = ao_game::familiares::stats_nivel(&s.w.base_familiar(NPC_ELY), 1);
    assert_eq!((s.w.npcs[ely as usize].numero, s.w.npcs[ely as usize].stats.max_hp, s.w.npcs[ely as usize].stats.min_hp), (NPC_ELY, st1.max_hp, st1.max_hp));
    // Su experiencia es sólo de ella.
    s.w.familiar_dano_hecho(ely, 100 + 3);
    let ahora = progresos(&s, ui);
    let de = |v: &[(i16, u8, i32, i32, bool, String)], t: i16| v.iter().find(|x| x.0 == t).unwrap().clone();
    assert_eq!((de(&ahora, NPC_ELY).1, de(&ahora, NPC_ELY).2), (2, 3));
    assert_eq!(de(&ahora, NPC_ELEMENTAL_FUEGO), (NPC_ELEMENTAL_FUEGO, 5, 11, max5 - 7, false, "Elemental de fuego".to_string()));
    // Recién golpeada no se puede cambiar (como retirarla).
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.w.npcs[ely as usize].stats.min_hp -= 1;
    s.w.familiares_segundo();
    s.drain(c);
    s.w.familiar_comando(ui, "ELEGIR 1");
    assert!(dice(&s.drain(c), "No puedes desinvocar"));
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELY);
    // Volver al fuego: aparece en el nivel 5 con la vida que tenía.
    s.avanzar(6000);
    s.w.familiar_comando(ui, "ELEGIR 1");
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELEMENTAL_FUEGO);
    let ni = s.invocar(ui);
    assert_eq!((s.w.npcs[ni as usize].numero, s.w.npcs[ni as usize].stats.max_hp, s.w.npcs[ni as usize].stats.min_hp), (NPC_ELEMENTAL_FUEGO, max5, max5 - 7));
    // El nombre es de la elegida.
    s.w.familiar_comando(ui, "NOMBRE Chispa");
    assert_eq!(s.w.users[ui as usize].familiar.nombre, "Chispa");
    assert_eq!(de(&progresos(&s, ui), NPC_ELY).5, "Ely");
}

/// D-424: entre dos cambios hay que esperar 10 segundos.
#[test]
fn cambiar_de_familiar_tiene_espera() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Indeciso", class::DRUIDA);
    s.w.familiar_comando(ui, "ELEGIR ely");
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELY);
    s.drain(c);
    s.avanzar(4000);
    s.w.familiar_comando(ui, "ELEGIR lobo");
    assert!(dice(&s.drain(c), "esperá 6 segundos"));
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELY);
    s.avanzar(6000);
    s.w.familiar_comando(ui, "ELEGIR lobo");
    assert_eq!(s.w.users[ui as usize].familiar.tipo, 133);
    // Una criatura que no es de la clase: la lista.
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.drain(c);
    s.w.familiar_comando(ui, "ELEGIR fatuo");
    assert!(dice(&s.drain(c), "Elegí cuál llamar"));
    assert_eq!(s.w.users[ui as usize].familiar.tipo, 133);
}

/// D-424: cada familiar guarda su progreso en el charfile: guardar, salir, entrar y cambiar
/// deja a cada uno como estaba. Un charfile de antes (sólo `[FAMILIAR]`) pasa ese familiar al
/// lugar de su criatura.
#[test]
fn cada_familiar_se_guarda_al_salir_y_entrar() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Coleccion", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    // Fuego en el 4 con nombre, Ely en el 3 incapacitada, agua en el 2 herida.
    s.w.familiar_comando(ui, "NOMBRE Chispa");
    s.w.familiar_sumar_exp(ui, 100 + 400 + 900 + 5);
    s.w.familiar_comando(ui, "ELEGIR ely");
    s.w.familiar_sumar_exp(ui, 100 + 400 + 9);
    s.w.users[ui as usize].familiar.muerto = true;
    s.w.users[ui as usize].familiar.min_hp = 0;
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.w.familiar_comando(ui, "ELEGIR agua");
    s.w.familiar_comando(ui, "NOMBRE Ola");
    s.w.familiar_sumar_exp(ui, 100 + 1);
    s.w.users[ui as usize].familiar.min_hp = 2;
    let antes = progresos(&s, ui);
    assert_eq!(antes.iter().map(|x| x.1).collect::<Vec<_>>().iter().sum::<u8>(), 4 + 3 + 2 + 1 + 1);
    s.drain(c);
    salir(&mut s, c, ui);
    let ini = ProfileFile::load(&s.w.paths.charfile("Coleccion"));
    assert_eq!(ini.get("FAMILIAR", "Tipo"), NPC_ELEMENTAL_AGUA.to_string());
    assert!(ini.get("FAMILIARES", &format!("T{NPC_ELEMENTAL_FUEGO}")).ends_with("|Chispa"));
    // Entra: la elegida sigue siendo el agua y cada una tiene lo suyo (retiradas).
    let (c, ui) = reentrar(&mut s, 1, "Coleccion");
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELEMENTAL_AGUA);
    assert_eq!(progresos(&s, ui), antes);
    // Cambiar no toca nada.
    s.w.familiar_comando(ui, "ELEGIR 1");
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.tipo, f.nivel, f.nombre.as_str()), (NPC_ELEMENTAL_FUEGO, 4, "Chispa"));
    assert_eq!(progresos(&s, ui), antes);
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.w.familiar_comando(ui, "ELEGIR ely");
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.tipo, f.nivel, f.muerto), (NPC_ELY, 3, true));
    s.w.familiar_comando(ui, "INVOCAR");
    assert!(dice(&s.drain(c), "está muerto"));
    // La Veterinaria cura a todas.
    let vp = WorldPos { x: p.x + 1, ..p };
    s.llevar(ui, p);
    let vet = s.w.spawn_npc(121, vp, false, false).unwrap();
    let vp = s.w.npcs[vet as usize].pos;
    s.w.accion(ui, vp.map, vp.x, vp.y).unwrap();
    assert!(progresos(&s, ui).iter().all(|x| !x.4 && x.3 > 0), "{:?}", progresos(&s, ui));
    let agua = progresos(&s, ui).into_iter().find(|x| x.0 == NPC_ELEMENTAL_AGUA).unwrap();
    assert_eq!(agua.3, ao_game::familiares::stats_nivel(&s.w.base_familiar(NPC_ELEMENTAL_AGUA), 2).max_hp);
    salir(&mut s, c, ui);

    // Charfile de antes de D-424: sólo `[FAMILIAR]` con la Ely en el 12.
    let path = s.w.paths.charfile("Coleccion");
    let mut ini = ProfileFile::load(&path);
    for t in ao_game::familiares::TODAS_LAS_CRIATURAS {
        ini.set("FAMILIARES", &format!("T{t}"), None);
    }
    for (k, v) in [("Tipo", NPC_ELY.to_string()), ("Nombre", "Vieja".into()), ("NombreElegido", "1".into()), ("Nivel", "12".into()), ("Exp", "40".into()), ("MinHP", "60".into()), ("Muerto", "0".into())] {
        ini.set("FAMILIAR", k, Some(&v));
    }
    ini.save(&path).unwrap();
    let (c, ui) = reentrar(&mut s, 1, "Coleccion");
    let f = &s.w.users[ui as usize].familiar;
    assert_eq!((f.tipo, f.nivel, f.exp, f.min_hp, f.nombre.as_str()), (NPC_ELY, 12, 40, 60, "Vieja"));
    assert!(f.otros.iter().all(|x| x.nivel == 1 && x.exp == 0) && f.otros.len() == 4);
    s.w.familiar_comando(ui, "ELEGIR 1");
    assert_eq!(s.w.users[ui as usize].familiar.nivel, 1);
    salir(&mut s, c, ui);
    let (_, ui) = reentrar(&mut s, 1, "Coleccion");
    let ely = s.w.users[ui as usize].familiar.otros.iter().find(|x| x.tipo == NPC_ELY).unwrap().clone();
    assert_eq!((ely.nivel, ely.exp, ely.min_hp, ely.nombre.as_str()), (12, 40, 60, "Vieja"));
}

/// D-424: el panel del cliente nuevo (saludo 9) recibe todas las criaturas con su progreso y
/// elige con "FAMILIAR ELEGIR n"; los clientes nuevos más viejos no reciben el paquete y el
/// comando (o su alias `TIPO`) funciona igual.
#[test]
fn el_panel_lista_los_familiares_propios() {
    let mut s = Srv::nuevo(COMPAT);
    let (c, ui) = s.pj(1, "Listador", class::CLERIGO);
    s.w.users[ui as usize].cliente_nuevo = true;
    s.w.users[ui as usize].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    s.w.familiar_sumar_exp(ui, 100);
    s.w.familiar_comando(ui, "");
    let e = s.extras(c);
    let Some(PaqueteExtra::FamiliaresPropios { seleccionado, familiares }) = e.iter().find(|x| matches!(x, PaqueteExtra::FamiliaresPropios { .. })) else { panic!("{e:?}") };
    assert_eq!(*seleccionado, NPC_ELEMENTAL_FUEGO);
    assert_eq!(familiares.iter().map(|f| f.tipo).collect::<Vec<_>>(), tipos_de_clase(class::CLERIGO));
    assert_eq!((familiares[0].nivel, familiares[0].estado), (2, estado_familiar::RETIRADO));
    assert!(familiares.iter().all(|f| f.cuerpo > 0 && f.max_hp > 0 && f.min_hp == f.max_hp));
    assert_eq!(familiares[3].nombre, "Ely");
    // Elegir desde el panel: llega la lista nueva (y no se repite si no cambia nada).
    s.w.handle_comando_extra(ui, "FAMILIAR ELEGIR 4").unwrap();
    let e = s.extras(c);
    assert!(e.iter().any(|x| matches!(x, PaqueteExtra::FamiliaresPropios { seleccionado, .. } if *seleccionado == NPC_ELY)), "{e:?}");
    s.w.familiares_segundo();
    assert!(s.extras(c).is_empty());
    // Un cliente nuevo de la versión 8: sin el paquete, pero el comando y el alias andan.
    s.w.users[ui as usize].cliente_nuevo_version = 8;
    s.avanzar(ao_game::familiares::ESPERA_CAMBIO_MS as u32);
    s.w.handle_comando_extra(ui, "FAMILIAR TIPO 2").unwrap();
    assert_eq!(s.w.users[ui as usize].familiar.tipo, NPC_ELEMENTAL_AGUA);
    assert!(s.extras(c).iter().all(|x| !matches!(x, PaqueteExtra::FamiliaresPropios { .. })));
    // Y por consola (sin panel), la lista con el nivel de cada una.
    s.w.users[ui as usize].cliente_nuevo = false;
    s.drain(c);
    s.w.familiar_comando(ui, "LISTA");
    let m = s.drain(c);
    assert!(dice(&m, "1 Elemental de fuego (Elemental de fuego, nivel 2)") && dice(&m, "2 Elemental de agua (Elemental de agua, nivel 1) [elegido]"), "{m:?}");
}

/// D-647: terminada la pelea con otro jugador, la mascota y el familiar vuelven con su dueño; se quedaban parados donde estaban.
#[test]
fn al_terminar_la_pelea_vuelven_con_el_duenio() {
    let mut s = Srv::nuevo(COMPAT);
    let (_, ui, ni, p) = con_familiar(&mut s, 1, "Mago", "ely", 5);
    let (_, rival) = s.pj(2, "Rival", class::GUERRERO);
    s.llevar(rival, WorldPos { x: p.x + 2, ..p });
    let lobo = bicho(&mut s, WorldPos { x: p.x - 1, ..p });
    s.w.npcs[lobo as usize].maestro_user = ui;
    let u = &mut s.w.users[ui as usize];
    (u.mascotas_index[0], u.mascotas_type[0], u.nro_mascotas) = (lobo, 502, 1);
    s.w.follow_amo(lobo);
    s.w.all_mascotas_atacan_user(rival, ui);
    for m in [ni, lobo] {
        assert_eq!((s.w.npcs[m as usize].movement, s.w.npcs[m as usize].flags.attacked_by), (tipo_ai::NPC_DEFENSA, rival));
    }
    s.w.npcs[lobo as usize].target = rival as i32;
    s.w.users[rival as usize].flags.atacado_por_npc = lobo;
    s.w.user_die(rival);
    for _ in 0..3 {
        s.w.timer_ai();
    }
    for m in [ni, lobo] {
        let n = &s.w.npcs[m as usize];
        assert_eq!((n.movement, n.target, n.flags.attacked_by), (tipo_ai::SIGUE_AMO, 0, 0), "{}", n.name);
    }
}

/// D-647: el que entra en el lugar de uno que se fue no hereda la pelea con la mascota de otro.
#[test]
fn la_mascota_no_ataca_al_que_ocupa_el_lugar() {
    let mut s = Srv::nuevo(COMPAT);
    let (_, ui, ni, p) = con_familiar(&mut s, 1, "Mago", "ely", 5);
    let (c, rival) = s.pj(2, "Rival", class::GUERRERO);
    s.llevar(rival, WorldPos { x: p.x + 2, ..p });
    s.w.all_mascotas_atacan_user(rival, ui);
    s.w.npcs[ni as usize].flags.paralizado = 1; // así su turno no la suelta
    salir(&mut s, c, rival);
    let n = &s.w.npcs[ni as usize];
    assert_eq!((n.movement, n.target, n.flags.attacked_by), (tipo_ai::SIGUE_AMO, 0, 0));
}
