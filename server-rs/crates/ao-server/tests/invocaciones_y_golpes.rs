//! D-429..D-431: reporte del dueño sobre familiares, invocaciones y golpes de NPCs, sobre los datos
//! reales con `datos-editados/` encima (como se despliega):
//!
//! - El familiar ataca lo que ataca el dueño (antes que a lo que lo ataca a él), no se desvía
//!   a la última criatura que tocó un hechizo de área y no queda "pegado" a un NPC muerto
//!   cuyo índice reusó otro (`[compat] familiar_sigue_objetivo`).
//! - Apocalipsis: con `HechizoDeArea=1` en `Hechizos.dat` pega en área (D-145); sin él, a una
//!   sola criatura. El familiar sigue a la criatura elegida en los dos casos.
//! - Invocaciones con tiempos (`[compat] invocaciones_con_tiempos`): el llamado al familiar
//!   tarda 5 s y las demás invocaciones 3 s (moverse o recibir daño las corta), no se pueden
//!   encadenar, las criaturas invocadas duran 60 s y, si matan una invocación o al familiar,
//!   hay que esperar 15 s para volver a invocar.
//! - Un NPC no pega dos veces seguidas (`[compat] npc_golpe_sin_doble`): entre dos golpes (o
//!   hechizos) del mismo NPC pasa al menos `IntervaloNpcPuedeAtacar`.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::consts::class;
use ao_data::maps::WorldPos;
use ao_game::invocaciones::{DURACION_MAX_MS, ESPERA_TRAS_MUERTE_MS, TIEMPO_FAMILIAR_MS, TIEMPO_INVOCACION_MS};
use ao_game::npc::tipo_ai;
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
        let dst = std::env::temp_dir().join(format!("coverao-invocaciones-datos-{}", std::process::id()));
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
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

const ZOMBIE: i16 = 502;
const APOCALIPSIS: i16 = 25;
const ELEMENTAL_FUEGO: i16 = 26;
const LLAMADO_NATURALEZA: i16 = 17;

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-invocaciones-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\nguardias_defensores = false\nfamiliares = true\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        let reloj = Arc::new(AtomicU32::new(1_000_000));
        let c = reloj.clone();
        w.ticks = Box::new(move || c.load(Ordering::SeqCst));
        Srv { w, save, reloj }
    }

    fn avanzar(&self, ms: u32) {
        self.reloj.fetch_add(ms, Ordering::SeqCst);
    }

    /// Mensajes de consola que recibió la conexión `conn`.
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
                        if let ServerPacket::ConsoleMsg { chat, .. } = p {
                            out.push(chat);
                        }
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn);
    }

    /// Personaje nuevo de clase `clase`, nivel 30, con maná, magia 100 y en modo combate.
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
        while self.w.users[ui as usize].stats.elv < 30 {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        self.cargar(ui);
        self.w.users[ui as usize].stats.user_skills[(ao_data::consts::skill::MAGIA - 1) as usize] = 100;
        self.w.users[ui as usize].flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    /// Vida, maná y energía al máximo.
    fn cargar(&mut self, ui: i16) {
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.min_sta = u.stats.max_sta;
    }

    /// Mapa inseguro con un lugar libre de 9x9 sin triggers (lejos de los bordes).
    fn lugar_inseguro(&self) -> WorldPos {
        for m in 2..=self.w.num_maps() {
            if !self.w.map_info(m).map(|i| i.pk).unwrap_or(false) {
                continue;
            }
            for y in 30..=70 {
                for x in 30..=70 {
                    let libre = (-4..=4).all(|dy| {
                        (-4..=4).all(|dx| {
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

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        self.w.take_outbox();
        assert_eq!(self.w.users[ui as usize].pos, p);
    }

    /// Un zombie quieto (paralizado) y con mucha vida en `p`.
    fn zombie(&mut self, p: WorldPos) -> i16 {
        let z = self.w.spawn_npc(ZOMBIE, p, false, false).unwrap();
        assert!(z > 0 && self.w.npcs[z as usize].pos == p, "el zombie no quedó en {p:?}");
        let n = &mut self.w.npcs[z as usize];
        n.stats.min_hp = 10_000;
        n.stats.max_hp = 10_000;
        n.flags.paralizado = 1;
        n.contadores.paralisis = i16::MAX;
        z
    }

    /// Llama al familiar con el comando y deja pasar el tiempo del llamado.
    fn invocar_familiar(&mut self, ui: i16) -> i16 {
        self.w.familiar_comando(ui, "INVOCAR");
        self.avanzar(TIEMPO_FAMILIAR_MS as u32);
        self.w.familiares_juego();
        let ni = self.w.users[ui as usize].familiar.npc;
        assert!(ni > 0, "no apareció el familiar");
        ni
    }

    /// Le enseña `hechizo` en el slot 1 y lo tira sobre la baldosa `p`.
    fn tirar_a_terreno(&mut self, conn: i32, ui: i16, hechizo: i16, p: WorldPos) -> Vec<String> {
        {
            let u = &mut self.w.users[ui as usize];
            u.stats.user_hechizos[0] = hechizo;
            u.flags.hechizo = 1;
            u.flags.target_user = 0;
            u.flags.target_npc = 0;
            u.flags.target_map = p.map;
            u.flags.target_x = p.x;
            u.flags.target_y = p.y;
        }
        self.w.lanzar_hechizo(1, ui).unwrap();
        self.drain(conn)
    }

    /// Le enseña `hechizo` en el slot 1 y lo tira sobre el NPC `ni`.
    fn tirar_a_npc(&mut self, conn: i32, ui: i16, hechizo: i16, ni: i16) -> Vec<String> {
        {
            let u = &mut self.w.users[ui as usize];
            u.stats.user_hechizos[0] = hechizo;
            u.flags.hechizo = 1;
            u.flags.target_user = 0;
            u.flags.target_npc = ni;
        }
        self.w.lanzar_hechizo(1, ui).unwrap();
        self.drain(conn)
    }

    fn mascotas(&self, ui: i16) -> Vec<i16> {
        self.w.users[ui as usize].mascotas_index.iter().copied().filter(|&m| m > 0).collect()
    }
}

fn dice(v: &[String], t: &str) -> bool {
    v.iter().any(|m| m.contains(t))
}

// ------------------------------------------------------------------ objetivo del familiar

#[test]
fn el_familiar_ataca_lo_que_ataca_el_duenio() {
    for (compat, arreglado) in [("", true), ("familiar_sigue_objetivo = false", false)] {
        let mut s = Srv::nuevo(compat);
        let (_c, ui) = s.pj(1, "Domador", class::DRUIDA);
        let p = s.lugar_inseguro();
        s.llevar(ui, p);
        let ni = s.invocar_familiar(ui);
        // El dueño le pega a `a`; mientras tanto `b` le pega a él.
        let a = s.zombie(WorldPos { x: p.x + 2, ..p });
        let b = s.zombie(WorldPos { x: p.x - 2, ..p });
        s.w.npcs[b as usize].target = ui as i32;
        s.w.users[ui as usize].flags.atacado_por_npc = b;
        s.w.npc_atacado(a, ui).unwrap();
        s.w.familiares_segundo();
        let n = &s.w.npcs[ni as usize];
        assert_eq!(n.movement, tipo_ai::NPC_ATACA_NPC, "compat {compat:?}");
        assert_eq!(n.target_npc, if arreglado { a } else { b } as i32, "compat {compat:?}");
        // Se queda con su objetivo aunque el dueño cambie a otro mientras pelea.
        s.w.users[ui as usize].flags.npc_atacado = b;
        s.w.familiares_segundo();
        assert_eq!(s.w.npcs[ni as usize].target_npc, if arreglado { a } else { b } as i32);
    }
}

#[test]
fn el_familiar_no_persigue_al_que_reaparece_en_el_indice_del_muerto() {
    for (compat, arreglado) in [("", true), ("familiar_sigue_objetivo = false", false)] {
        let mut s = Srv::nuevo(compat);
        let (_c, ui) = s.pj(1, "Cazadora", class::CAZADOR);
        let p = s.lugar_inseguro();
        s.llevar(ui, p);
        let ni = s.invocar_familiar(ui);
        let a = s.zombie(WorldPos { x: p.x + 2, ..p });
        s.w.npc_atacado(a, ui).unwrap();
        s.w.familiares_segundo();
        assert_eq!(s.w.npcs[ni as usize].target_npc, a as i32);
        // Otro jugador (o nadie) la mata; aparece otra criatura en el mismo índice, lejos.
        s.w.users[ui as usize].flags.npc_atacado = 0;
        s.w.muere_npc(a, 0);
        let lejos = WorldPos { x: p.x - 4, y: p.y + 4, ..p };
        let otra = s.zombie(lejos);
        assert_eq!(otra, a, "el índice se reusa");
        s.w.familiares_segundo();
        let n = &s.w.npcs[ni as usize];
        if arreglado {
            assert_eq!((n.movement, n.target_npc), (tipo_ai::SIGUE_AMO, 0));
        } else {
            assert_eq!(n.target_npc, a as i32, "el bug: sigue 'atacando' al índice reusado");
        }
    }
}

#[test]
fn apocalipsis_y_el_objetivo_del_familiar() {
    for (compat, arreglado) in [("", true), ("familiar_sigue_objetivo = false", false)] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.pj(1, "Archimago", class::MAGO);
        let p = s.lugar_inseguro();
        s.llevar(ui, p);
        let ni = s.invocar_familiar(ui);
        // Dos criaturas pegadas: el mago elige `a`; `b` queda al lado (en el área de 4).
        let a = s.zombie(WorldPos { x: p.x + 3, ..p });
        let b = s.zombie(WorldPos { x: p.x + 3, y: p.y + 1, ..p });
        let area = s.w.data.spells.get(APOCALIPSIS as i32).unwrap().hechizo_de_area != 0;
        let v = s.tirar_a_npc(c, ui, APOCALIPSIS, a);
        let heridas: Vec<i16> = [a, b].into_iter().filter(|&z| s.w.npcs[z as usize].stats.min_hp < 10_000).collect();
        // Hechizos.dat: con `HechizoDeArea=1` es de área (D-145) y pega a las dos (es el
        // "le pega a 2 npcs al mismo tiempo" del reporte); sin él, sólo a la elegida.
        if area {
            assert_eq!(heridas, vec![a, b], "{v:?}");
        } else {
            assert_eq!(heridas, vec![a], "{v:?}");
        }
        // El mago atacó a la que eligió: el familiar va contra esa, no contra la última que
        // tocó el área.
        s.w.familiares_segundo();
        let t = s.w.npcs[ni as usize].target_npc;
        if arreglado || !area {
            assert_eq!(s.w.users[ui as usize].flags.npc_atacado, a);
            assert_eq!(t, a as i32, "{v:?}");
        } else {
            assert_eq!(t, b as i32, "el bug: el familiar fue contra la última del área");
        }
    }
}

// ------------------------------------------------------------------ tiempos de invocación

#[test]
fn el_llamado_al_familiar_tarda_5_segundos() {
    for (compat, ms) in [("", TIEMPO_FAMILIAR_MS), ("invocaciones_con_tiempos = false", 3000)] {
        let mut s = Srv::nuevo(compat);
        let (c, ui) = s.pj(1, "Llamador", class::MAGO);
        let p = s.lugar_inseguro();
        s.llevar(ui, p);
        s.w.familiar_comando(ui, "INVOCAR");
        let v = s.drain(c);
        assert!(dice(&v, &format!("({} segundos", ms / 1000)), "{v:?}");
        s.avanzar(ms as u32 - 100);
        s.w.familiares_juego();
        assert_eq!(s.w.users[ui as usize].familiar.npc, 0, "compat {compat:?}: apareció antes");
        s.avanzar(100);
        s.w.familiares_juego();
        assert!(s.w.users[ui as usize].familiar.npc > 0, "compat {compat:?}");
    }
}

#[test]
fn invocar_tarda_3_segundos_y_no_se_encadena() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Conjurador", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let t = WorldPos { x: p.x + 1, ..p };
    let man0 = s.w.users[ui as usize].stats.min_man;
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Invocando"), "{v:?}");
    assert!(s.mascotas(ui).is_empty(), "aparece de una");
    assert_eq!(s.w.users[ui as usize].stats.min_man, man0, "cobra al terminar");
    // Tirarlo de nuevo mientras invoca no apila otra.
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Ya estás invocando"), "{v:?}");
    s.avanzar(TIEMPO_INVOCACION_MS as u32 - 100);
    s.w.invocaciones_juego();
    assert!(s.mascotas(ui).is_empty());
    s.avanzar(100);
    s.w.invocaciones_juego();
    assert_eq!(s.mascotas(ui).len(), 1);
    assert!(s.w.users[ui as usize].stats.min_man < man0, "no cobró el maná");

    // Recibir daño corta la invocación y hay que esperar los 3 s desde que empezó.
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Invocando"), "{v:?}");
    s.avanzar(1000);
    s.w.users[ui as usize].stats.min_hp -= 1;
    s.w.invocaciones_juego();
    assert!(dice(&s.drain(c), "Te golpearon: la invocación se interrumpió."));
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Debes esperar 2 segundos para volver a invocar."), "{v:?}");
    s.avanzar(2000);
    // (la baldosa de antes la ocupa el primer elemental)
    let t = WorldPos { x: p.x - 1, ..p };
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Invocando"), "{v:?}");
    s.avanzar(TIEMPO_INVOCACION_MS as u32);
    s.w.invocaciones_juego();
    let v = s.drain(c);
    assert_eq!(s.mascotas(ui).len(), 2, "{v:?}");

    // Con el máximo de criaturas ni empieza.
    s.cargar(ui);
    let t = WorldPos { x: p.x - 2, y: p.y + 2, ..p };
    let v = s.tirar_a_terreno(c, ui, LLAMADO_NATURALEZA, t);
    assert!(dice(&v, "Invocando"), "{v:?}");
    s.avanzar(TIEMPO_INVOCACION_MS as u32);
    s.w.invocaciones_juego();
    assert_eq!(s.mascotas(ui).len(), 3, "respeta el máximo de mascotas");
    s.avanzar(TIEMPO_INVOCACION_MS as u32);
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "No puedes controlar más criaturas."), "{v:?}");
    assert_eq!(s.mascotas(ui).len(), 3);
}

#[test]
fn sin_la_opcion_invocar_es_instantaneo() {
    let mut s = Srv::nuevo("invocaciones_con_tiempos = false");
    let (c, ui) = s.pj(1, "Antiguo", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let t = WorldPos { x: p.x + 1, ..p };
    for n in 1..=3 {
        s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
        assert_eq!(s.mascotas(ui).len(), n);
    }
}

#[test]
fn las_invocaciones_duran_60_segundos() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Efimero", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, WorldPos { x: p.x + 1, ..p });
    s.avanzar(TIEMPO_INVOCACION_MS as u32);
    s.w.invocaciones_juego();
    let m = s.mascotas(ui);
    assert_eq!(m.len(), 1);
    s.avanzar(DURACION_MAX_MS as u32 - 1000);
    s.w.invocaciones_juego();
    assert_eq!(s.mascotas(ui), m, "se fue antes");
    s.avanzar(1000);
    s.w.invocaciones_juego();
    assert!(s.mascotas(ui).is_empty(), "sigue después de 60 s");
    assert!(!s.w.npcs[m[0] as usize].flags.npc_active);
    assert_eq!(s.w.users[ui as usize].nro_mascotas, 0);
    assert!(dice(&s.drain(c), "se desvanece"));
    // Desvanecerse no es morir: puede invocar de nuevo enseguida.
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, WorldPos { x: p.x + 1, ..p });
    assert!(dice(&v, "Invocando"), "{v:?}");
}

#[test]
fn si_matan_la_invocacion_hay_que_esperar_15_segundos() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Doliente", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let t = WorldPos { x: p.x + 1, ..p };
    s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    s.avanzar(TIEMPO_INVOCACION_MS as u32);
    s.w.invocaciones_juego();
    let m = s.mascotas(ui)[0];
    s.drain(c);
    s.w.muere_npc(m, 0);
    assert!(s.mascotas(ui).is_empty());
    assert!(dice(&s.drain(c), "15 segundos"));
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Debes esperar 15 segundos para volver a invocar."), "{v:?}");
    // También el llamado al familiar.
    s.w.familiar_comando(ui, "INVOCAR");
    assert!(dice(&s.drain(c), "Debes esperar 15 segundos para volver a invocar."));
    assert!(s.w.users[ui as usize].familiar.invocando.is_none());
    s.avanzar(ESPERA_TRAS_MUERTE_MS as u32 - 1000);
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Debes esperar 1 segundos para volver a invocar."), "{v:?}");
    s.avanzar(1000);
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, t);
    assert!(dice(&v, "Invocando"), "{v:?}");
}

#[test]
fn si_matan_al_familiar_hay_que_esperar_15_segundos() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viudo", class::MAGO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let ni = s.invocar_familiar(ui);
    s.w.muere_npc(ni, 0);
    assert!(s.w.users[ui as usize].familiar.muerto);
    s.drain(c);
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, WorldPos { x: p.x + 1, ..p });
    assert!(dice(&v, "Debes esperar 15 segundos para volver a invocar."), "{v:?}");
    s.avanzar(ESPERA_TRAS_MUERTE_MS as u32);
    let v = s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, WorldPos { x: p.x + 1, ..p });
    assert!(dice(&v, "Invocando"), "{v:?}");
}

// ------------------------------------------------------------------ golpes de NPCs

/// Corre la IA (cada `IntervaloNpcAI`) y el timer de ataque (cada `IntervaloNpcPuedeAtacar`)
/// durante `ms`, con un zombie que llega al lado del jugador justo antes de un reinicio del
/// timer de ataque. Devuelve los momentos en que el zombie golpeó.
fn golpes_de_un_zombie(compat: &str, ms: u32) -> (Vec<u32>, u32) {
    let mut s = Srv::nuevo(compat);
    let (_c, ui) = s.pj(1, "Saco", class::GUERRERO);
    let p = s.lugar_inseguro();
    s.llevar(ui, p);
    let iv = &s.w.data.server_ini.intervalos;
    let (ai, ataca) = (iv.timer_ai as u32, iv.npc_ataca as u32);
    assert!(ai > 0 && ataca > ai);
    let z = s.w.spawn_npc(ZOMBIE, WorldPos { x: p.x + 1, ..p }, false, false).unwrap();
    assert!(z > 0);
    s.w.npcs[z as usize].flags.inmovilizado = 1;
    s.w.npcs[z as usize].contadores.paralisis = i16::MAX;
    // Inmovilizado sólo pega hacia donde mira: mira al jugador (al oeste).
    s.w.npcs[z as usize].ch.heading = ao_data::consts::heading::WEST as i32;
    let mut golpes = Vec::new();
    let mut t = 0u32;
    // El timer de ataque arranca en 0; la IA, un tic antes de su primer reinicio (como un
    // NPC que llega al lado del jugador justo antes).
    let mut prox_ai = ataca - ai / 2;
    let mut prox_ataca = 0u32;
    while t <= ms {
        if t == prox_ataca {
            s.w.npc_ataca_timer();
            prox_ataca += ataca;
        }
        if t == prox_ai {
            {
                let u = &mut s.w.users[ui as usize];
                u.stats.min_hp = u.stats.max_hp;
            }
            // Golpeó: gastó el `can_attack` que tenía o (con la opción, que lo habilita dentro
            // de la IA) anotó un ataque nuevo.
            let antes = (s.w.npcs[z as usize].can_attack, s.w.npcs[z as usize].ultimo_ataque);
            s.w.timer_ai();
            let n = &s.w.npcs[z as usize];
            if (antes.0 == 1 && n.can_attack == 0) || n.ultimo_ataque != antes.1 {
                golpes.push(t);
            }
            prox_ai += ai;
        }
        let paso = (prox_ai.min(prox_ataca) - t).max(1);
        s.avanzar(paso);
        t += paso;
        // El zombie no se mueve (inmovilizado): siempre al lado.
        let n = &mut s.w.npcs[z as usize];
        n.flags.inmovilizado = 1;
        n.contadores.paralisis = i16::MAX;
    }
    s.w.take_outbox();
    (golpes, ataca)
}

#[test]
fn un_npc_no_pega_dos_veces_seguidas() {
    let (golpes, ataca) = golpes_de_un_zombie("", 60_000);
    assert!(golpes.len() >= 20, "casi no pegó: {golpes:?}");
    let min = golpes.windows(2).map(|w| w[1] - w[0]).min().unwrap();
    assert!(min >= ataca, "dos golpes a {min} ms (intervalo {ataca}): {golpes:?}");
    // El bug: sin la opción, un golpe justo antes del reinicio del timer y otro en el tic
    // siguiente de la IA.
    let (golpes, ataca) = golpes_de_un_zombie("npc_golpe_sin_doble = false", 60_000);
    let min = golpes.windows(2).map(|w| w[1] - w[0]).min().unwrap();
    assert!(min < ataca, "{golpes:?}");
}

/// D-647: el maná se cobra al terminar de invocar, y ahí se rompe la invisibilidad común (la de los magos, no).
#[test]
fn terminar_de_invocar_rompe_la_invisibilidad_comun() {
    for arcana in [false, true] {
        let mut s = Srv::nuevo("");
        let (c, ui) = s.pj(1, "Conjurador", class::MAGO);
        let p = s.lugar_inseguro();
        s.llevar(ui, p);
        let f = &mut s.w.users[ui as usize].flags;
        (f.invisible, f.invisible_arcana) = (1, arcana);
        s.tirar_a_terreno(c, ui, ELEMENTAL_FUEGO, WorldPos { x: p.x + 1, ..p });
        assert_eq!(s.w.users[ui as usize].flags.invisible, 1, "todavía no lo lanzó");
        s.avanzar(TIEMPO_INVOCACION_MS as u32);
        s.w.invocaciones_juego();
        assert_eq!(s.mascotas(ui).len(), 1);
        assert_eq!(s.w.users[ui as usize].flags.invisible, u8::from(arcana));
    }
}
