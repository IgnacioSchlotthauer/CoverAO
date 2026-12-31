//! D-422 (nadie queda en una baldosa bloqueada ni debajo de una criatura) y D-423 (las
//! criaturas tiran sobre todo hechizos de daño y controlan poco). Sobre los datos reales con
//! `datos-editados/` encima.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::{class, player_type};
use ao_data::maps::WorldPos;
use ao_game::hechizos_npc::{clase_hechizo_npc, ClaseHechizoNpc, ObjetivoHechizo, LANZAMIENTOS_ENTRE_CONTROLES};
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, DecodedServer, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-D422-datos-{}", std::process::id()));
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
    _reloj: Arc<AtomicU32>,
    buzon: std::collections::HashMap<i32, Vec<ServerPacket>>,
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
        let save = std::env::temp_dir().join(format!("coverao-D422-{}-{n}", std::process::id()));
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
        Srv { w, save, _reloj: reloj, buzon: Default::default() }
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
                            DecodedServer::Extra(_, n) => i += n,
                            _ => break,
                        }
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
    }

    /// Paquetes que recibió `conn`.
    fn paquetes(&mut self, conn: i32) -> Vec<ServerPacket> {
        self.leer_salida();
        self.buzon.remove(&conn).unwrap_or_default()
    }

    /// Mensajes de consola que recibió `conn`.
    fn drain(&mut self, conn: i32) -> Vec<String> {
        self.paquetes(conn)
            .into_iter()
            .filter_map(|p| match p {
                ServerPacket::ConsoleMsg { chat, .. } => Some(chat),
                _ => None,
            })
            .collect()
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


    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        assert_eq!(self.w.users[ui as usize].pos, p);
    }

    /// Mapa inseguro con un lugar libre de 7x7 sin triggers.
    fn lugar_libre(&self) -> WorldPos {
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

    /// Deja a `ui` sano, sin parálisis y con mucha vida (para que el daño no lo mate).
    fn sanar(&mut self, ui: i16) {
        let u = &mut self.w.users[ui as usize];
        u.stats.max_hp = 30000;
        u.stats.min_hp = 30000;
        u.flags.paralizado = 0;
        u.flags.inmovilizado = 0;
        u.counters.paralisis = 0;
    }
}

/// Sala del Santuario de Éter (mapa 833) donde se perdió el staff: la sala va de x 46 a 55 e
/// y 25 a 28; arriba (y 24 y menos) todo bloqueado.
const SANTUARIO: i16 = 833;

// ---------------------------------------------------------------- D-422

#[test]
fn el_mapa_833_esta_bloqueado_donde_quedo_el_staff() {
    let s = Srv::nuevo("");
    assert!(!s.w.baldosa_caminable(SANTUARIO, 54, 23));
    assert!(!s.w.baldosa_caminable(SANTUARIO, 51, 24));
    assert!(s.w.baldosa_caminable(SANTUARIO, 51, 25));
}

#[test]
fn el_respawn_en_la_posicion_original_no_cae_sobre_un_usuario() {
    for on in [false, true] {
        let mut s = Srv::nuevo(&format!("posiciones_validas = {on}"));
        let (_, ui) = s.pj(1, "Parado", class::GUERRERO);
        let p = s.lugar_libre();
        s.llevar(ui, p);
        // `CrearNPC` con posición original (PosOrig=1, invasiones, respawn tras un error de la IA).
        let ni = s.w.next_open_npc();
        s.w.crear_npc(553, p.map, p).unwrap();
        let n = &s.w.npcs[ni as usize];
        assert!(n.flags.npc_active && n.numero == 553);
        if on {
            assert_ne!(n.pos, p, "la criatura apareció encima del usuario");
            assert!((n.pos.x - p.x).abs() <= 1 && (n.pos.y - p.y).abs() <= 1, "{:?}", n.pos);
            assert_eq!(n.orig, p, "la posición original queda para el próximo respawn");
            assert_eq!(s.w.tile(p.map, p.x, p.y).unwrap().user_index, ui);
            assert_eq!(s.w.tile(p.map, p.x, p.y).unwrap().npc_index, 0);
            assert_eq!(s.w.tile(n.pos.map, n.pos.x, n.pos.y).unwrap().npc_index, ni);
        } else {
            assert_eq!(n.pos, p, "el VB6 la pone encima del usuario");
        }
    }
}

#[test]
fn shift_click_del_staff_sobre_su_cabeza_no_atraviesa_paredes() {
    for on in [false, true] {
        let mut s = Srv::nuevo(&format!("posiciones_validas = {on}"));
        let (c, ui) = s.pj(1, "Gemago", class::MAGO);
        s.w.users[ui as usize].flags.privilegios = player_type::DIOS;
        s.llevar(ui, WorldPos { map: SANTUARIO, x: 51, y: 27 });
        // Shift + click sobre la cabeza del propio personaje (la baldosa de arriba): el cliente
        // manda `WarpChar "YO"` a esa baldosa (como `MainViewPic_Click` del VB6).
        for _ in 0..6 {
            let p = s.w.users[ui as usize].pos;
            s.enviar(c, &ClientPacket::WarpChar { user_name: "YO".into(), map: SANTUARIO, x: p.x as u8, y: (p.y - 1) as u8 });
            let q = s.w.users[ui as usize].pos;
            if on {
                assert!(s.w.baldosa_caminable(q.map, q.x, q.y), "quedó en {q:?}, bloqueada");
            }
        }
        let q = s.w.users[ui as usize].pos;
        if on {
            assert_eq!((q.x, q.y), (51, 25), "se queda en la fila de arriba de la sala");
        } else {
            assert!(q.y <= 23 && !s.w.baldosa_caminable(q.map, q.x, q.y), "el VB6 lo deja en la pared: {q:?}");
        }
    }
}

#[test]
fn ningun_warp_termina_en_una_baldosa_bloqueada() {
    let mut s = Srv::nuevo("posiciones_validas = true");
    let (_, ui) = s.pj(1, "Viajero", class::GUERRERO);
    // `/TELEP` o un portal a la pared: la libre más cercana.
    s.w.warp_user_char(ui, SANTUARIO, 54, 23, false).unwrap();
    let q = s.w.users[ui as usize].pos;
    assert!(s.w.baldosa_caminable(q.map, q.x, q.y), "{q:?}");
    assert_eq!((q.x, q.y), (54, 25));
    assert_eq!(s.w.tile(SANTUARIO, 54, 25).unwrap().user_index, ui);
    // Fuera de los bordes del mapa: adentro.
    s.w.warp_user_char(ui, SANTUARIO, 1, 1, false).unwrap();
    let q = s.w.users[ui as usize].pos;
    assert!(s.w.baldosa_caminable(q.map, q.x, q.y), "{q:?}");
}

/// D-648: a un lugar ocupado por otro jugador se llega al lado, y cada uno queda en su baldosa.
#[test]
fn dos_jugadores_no_quedan_en_la_misma_baldosa() {
    let mut s = Srv::nuevo("posiciones_validas = true");
    let (_, a) = s.pj(1, "Uno", class::GUERRERO);
    let (_, b) = s.pj(2, "Dos", class::GUERRERO);
    let p = s.lugar_libre();
    s.llevar(a, p);
    s.w.warp_user_char(b, p.map, p.x, p.y, true).unwrap();
    let q = s.w.users[b as usize].pos;
    assert!(q != p && q.map == p.map && (q.x - p.x).abs() <= 1 && (q.y - p.y).abs() <= 1, "{p:?} {q:?}");
    assert_eq!((s.w.tile(p.map, p.x, p.y).unwrap().user_index, s.w.tile(q.map, q.x, q.y).unwrap().user_index), (a, b));
    // Volver a donde uno mismo está no lo corre.
    s.llevar(a, p);
    // Sin la opción, encimados como en el VB6.
    s.w.opts.posiciones_validas = false;
    s.w.warp_user_char(b, p.map, p.x, p.y, true).unwrap();
    assert_eq!(s.w.users[b as usize].pos, p);
}

#[test]
fn al_entrar_y_cada_segundo_nadie_queda_en_una_baldosa_bloqueada() {
    let mut s = Srv::nuevo("posiciones_validas = true");
    let (c, ui) = s.pj(1, "Encerrado", class::MAGO);
    s.llevar(ui, WorldPos { map: SANTUARIO, x: 54, y: 25 });
    // Como quedó el staff: en el negro de afuera de la sala (54,23).
    s.w.tile_mut(SANTUARIO, 54, 25).unwrap().user_index = 0;
    s.w.users[ui as usize].pos = WorldPos { map: SANTUARIO, x: 54, y: 23 };
    s.w.tile_mut(SANTUARIO, 54, 23).unwrap().user_index = ui;
    s.drain(c);
    s.w.pasar_segundo();
    let q = s.w.users[ui as usize].pos;
    assert_eq!((q.map, q.x, q.y), (SANTUARIO, 54, 25));
    assert_eq!(s.w.tile(SANTUARIO, 54, 23).unwrap().user_index, 0);
    assert!(s.drain(c).iter().any(|m| m.contains("lugar inválido")));
    // Un segundo más en un lugar válido: nada.
    s.w.pasar_segundo();
    assert_eq!(s.w.users[ui as usize].pos, q);
    assert!(!s.drain(c).iter().any(|m| m.contains("lugar inválido")));
    // Al entrar con la posición guardada en la pared.
    s.w.users[ui as usize].pos = WorldPos { map: SANTUARIO, x: 50, y: 22 };
    s.w.corregir_posicion_al_entrar(ui).unwrap();
    let q = s.w.users[ui as usize].pos;
    assert!(s.w.baldosa_caminable(q.map, q.x, q.y), "{q:?}");
}

#[test]
fn si_una_criatura_quedo_encima_el_usuario_se_corre() {
    let mut s = Srv::nuevo("posiciones_validas = true");
    let (_, ui) = s.pj(1, "Pisado", class::GUERRERO);
    let p = s.lugar_libre();
    s.llevar(ui, p);
    // Sin la opción (como el VB6) la criatura aparece encima.
    s.w.opts.posiciones_validas = false;
    let ni = s.w.next_open_npc();
    s.w.crear_npc(553, p.map, p).unwrap();
    assert_eq!(s.w.npcs[ni as usize].pos, p);
    s.w.opts.posiciones_validas = true;
    s.w.pasar_segundo();
    let q = s.w.users[ui as usize].pos;
    assert_ne!(q, p);
    assert!((q.x - p.x).abs() <= 1 && (q.y - p.y).abs() <= 1, "{q:?}");
    assert_eq!(s.w.tile(q.map, q.x, q.y).unwrap().user_index, ui);
    assert_eq!(s.w.tile(p.map, p.x, p.y).unwrap().npc_index, ni);
    assert_eq!(s.w.tile(p.map, p.x, p.y).unwrap().user_index, 0);
}

// ---------------------------------------------------------------- D-423

/// Criatura `numero` al lado de un Guerrero nuevo con mucha vida.
fn duelo(s: &mut Srv) -> (i32, i16, WorldPos) {
    let (c, ui) = s.pj(1, "Blanco", class::GUERRERO);
    let p = s.lugar_libre();
    s.llevar(ui, p);
    s.sanar(ui);
    (c, ui, p)
}

/// Lanza `n` turnos de hechizo de `ni` sobre `ui` (sanándolo antes de cada uno) y devuelve
/// (daño, control, turnos sin lanzar, índice de cada control).
fn lanzar(s: &mut Srv, ni: i16, ui: i16, n: usize) -> (usize, usize, usize, Vec<usize>) {
    let (mut dano, mut control, mut nada) = (0, 0, 0);
    let mut controles = Vec::new();
    for i in 0..n {
        s.sanar(ui);
        s.w.npcs[ni as usize].can_attack = 1;
        s.w.npc_lanza_un_spell(ni, ui).unwrap();
        let u = &s.w.users[ui as usize];
        if s.w.npcs[ni as usize].can_attack == 1 {
            nada += 1;
        } else if u.flags.paralizado == 1 {
            control += 1;
            controles.push(i);
        } else if u.stats.min_hp < 30000 {
            dano += 1;
        }
    }
    (dano, control, nada, controles)
}

#[test]
fn las_criaturas_tiran_sobre_todo_hechizos_de_dano() {
    // Medusa (553): Descarga eléctrica + Paralizar (D-423; antes sólo Paralizar).
    let mut s = Srv::nuevo("hechizos_npc_variados = true");
    let (_, ui, p) = duelo(&mut s);
    let ni = s.w.spawn_npc(553, WorldPos { map: p.map, x: p.x + 1, y: p.y }, false, false).unwrap();
    assert!(ni > 0);
    let n = 600;
    let (dano, control, nada, controles) = lanzar(&mut s, ni, ui, n);
    assert_eq!(nada, 0);
    assert_eq!(dano + control, n);
    assert!(dano * 10 >= n * 7, "daño {dano} de {n}");
    assert!(control * 4 <= n, "control {control} de {n}");
    assert!(control * 12 >= n, "control {control} de {n}: también tiene que paralizar a veces");
    for w in controles.windows(2) {
        assert!(w[1] - w[0] > LANZAMIENTOS_ENTRE_CONTROLES as usize, "dos controles seguidos: {w:?}");
    }
    // Sin la opción (VB6): la mitad son parálisis.
    let mut s = Srv::nuevo("hechizos_npc_variados = false");
    let (_, ui, p) = duelo(&mut s);
    let ni = s.w.spawn_npc(553, WorldPos { map: p.map, x: p.x + 1, y: p.y }, false, false).unwrap();
    let (_, control, _, _) = lanzar(&mut s, ni, ui, n);
    assert!(control * 3 >= n, "el VB6 paraliza la mitad: {control} de {n}");
}

#[test]
fn nunca_paraliza_a_alguien_ya_paralizado() {
    let mut s = Srv::nuevo("hechizos_npc_variados = true");
    let (c, ui, p) = duelo(&mut s);
    let ni = s.w.spawn_npc(553, WorldPos { map: p.map, x: p.x + 1, y: p.y }, false, false).unwrap();
    s.paquetes(c);
    for _ in 0..200 {
        s.sanar(ui);
        {
            let u = &mut s.w.users[ui as usize];
            u.flags.paralizado = 1;
            u.counters.paralisis = 500;
        }
        s.w.npcs[ni as usize].can_attack = 1;
        s.w.npc_lanza_un_spell(ni, ui).unwrap();
        assert!(s.w.users[ui as usize].stats.min_hp < 30000, "con el usuario paralizado sólo tira daño");
        assert_eq!(s.w.users[ui as usize].counters.paralisis, 500);
    }
    assert!(!s.paquetes(c).iter().any(|p| matches!(p, ServerPacket::ParalizeOK)));
    // Inmovilizado tampoco.
    for _ in 0..50 {
        let o = ObjetivoHechizo { paralizado: true, ..Default::default() };
        let h = s.w.elegir_hechizo_npc(ni, o).unwrap();
        assert_eq!(clase_hechizo_npc(s.w.data.spells.get(h as i32).unwrap()), ClaseHechizoNpc::Dano);
    }
    // Una criatura que sólo paraliza no gasta el turno sobre alguien paralizado: le queda el
    // golpe (`can_attack` sigue en 1).
    {
        let n = &mut s.w.npcs[ni as usize];
        n.spells = vec![9];
        n.flags.lanza_spells = 1;
        n.can_attack = 1;
    }
    s.w.npc_lanza_un_spell(ni, ui).unwrap();
    assert_eq!(s.w.npcs[ni as usize].can_attack, 1);
    // Y sin parálisis la usa.
    s.sanar(ui);
    s.w.npc_lanza_un_spell(ni, ui).unwrap();
    assert_eq!(s.w.users[ui as usize].flags.paralizado, 1);
}

#[test]
fn no_cura_al_enemigo_ni_tira_hechizos_sin_efecto() {
    let mut s = Srv::nuevo("hechizos_npc_variados = true");
    let (_, ui, p) = duelo(&mut s);
    let ni = s.w.spawn_npc(553, WorldPos { map: p.map, x: p.x + 1, y: p.y }, false, false).unwrap();
    // Dark Greco: Señal a tu mascota, Detectar invisibilidad, Implosión, Paralizar.
    {
        let n = &mut s.w.npcs[ni as usize];
        n.spells = vec![61, 62, 34, 9, 5];
        n.flags.lanza_spells = 5;
    }
    let (dano, control, nada, _) = lanzar(&mut s, ni, ui, 300);
    assert_eq!(nada, 0);
    assert_eq!(dano + control, 300);
    assert!(dano > control * 3);
}

#[test]
fn toda_criatura_hostil_con_hechizos_tiene_uno_de_dano() {
    let s = Srv::nuevo("");
    let dat = s.w.data.npcs_dat.as_ref().unwrap();
    let mut sin_dano = Vec::new();
    for num in 1..=2000 {
        let sec = format!("NPC{num}");
        if !dat.key_exists(&sec) || dat.get_value(&sec, "Hostile").trim() != "1" {
            continue;
        }
        let n: i32 = dat.get_value(&sec, "LanzaSpells").trim().parse().unwrap_or(0);
        if n <= 0 {
            continue;
        }
        let tiene_dano = (1..=n).any(|i| {
            let h: i32 = dat.get_value(&sec, &format!("Sp{i}")).trim().parse().unwrap_or(0);
            s.w.data.spells.get(h).map(|sp| clase_hechizo_npc(sp) == ClaseHechizoNpc::Dano).unwrap_or(false)
        });
        if !tiene_dano {
            sin_dano.push(format!("{num} {}", dat.get_value(&sec, "Name")));
        }
    }
    assert!(sin_dano.is_empty(), "criaturas hostiles que sólo controlan: {sin_dano:?}");
}

#[test]
fn al_staff_se_le_muestra_el_hechizo_de_dano() {
    let mut s = Srv::nuevo("hechizos_npc_variados = true");
    let (c, ui, p) = duelo(&mut s);
    s.w.users[ui as usize].flags.privilegios = player_type::DIOS;
    let ni = s.w.spawn_npc(553, WorldPos { map: p.map, x: p.x + 1, y: p.y }, false, false).unwrap();
    {
        let n = &mut s.w.npcs[ni as usize];
        n.spells = vec![93];
        n.flags.lanza_spells = 1;
        n.can_attack = 1;
    }
    s.drain(c);
    s.w.npc_lanza_un_spell(ni, ui).unwrap();
    assert_eq!(s.w.users[ui as usize].stats.min_hp, 30000, "al staff no le saca vida");
    assert!(s.drain(c).iter().any(|m| m.contains("Descarga eléctrica") && m.contains("staff")));
}
