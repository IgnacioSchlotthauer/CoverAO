//! Guardias defensores de las ciudades por facción (D-120..D-122) sobre los datos reales con
//! `datos-editados/` encima (como se despliega): detección, persecución con correa, vuelta al
//! puesto, ayuda de los guardias cercanos, hechizos y equilibrio de daño.


use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::ciudades::Faccion;
use ao_data::maps::WorldPos;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-guardias-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-guardias-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        Srv { w, save }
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

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Vec<String> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nuevo de clase `clase` en la conexión `2 * k` (cuenta en `2 * k - 1`), subido
    /// de nivel con `CheckUserLevel` hasta `nivel` (la vida máxima es la que da el juego).
    fn pj(&mut self, k: i32, nombre: &str, clase: u8, nivel: u8) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.8.0.{c1}"));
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
        self.w.accept(c2, &format!("10.8.0.{c2}"));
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
                // D-079: 6..18 y suma <= 70 (reparto de 40 puntos desde 6).
                carisma: 6,
                constitucion: 10,
                inteligencia: 18,
                cabeza: 1,
            },
        );
        let ui = self.w.sock_slots[&c2];
        while self.w.users[ui as usize].stats.elv < nivel {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    fn bando(&mut self, ui: i16, f: Faccion) {
        let fc = &mut self.w.users[ui as usize].faccion;
        fc.ciudadano = (f == Faccion::Real) as u8;
        fc.republicano = (f == Faccion::Milicia) as u8;
        fc.renegado = (f == Faccion::Caos) as u8;
        fc.armada_real = 0;
        fc.milicia = 0;
        fc.fuerzas_caos = 0;
    }

    /// Lugar libre de `map` lejos de NPCs y del resto.
    fn libre(&self, map: i16, cerca: Option<WorldPos>) -> WorldPos {
        let (cx, cy) = cerca.map(|p| (p.x, p.y)).unwrap_or((50, 50));
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if self.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    let d = (x - cx).abs() + (y - cy).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin lugar libre").1
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
        let out = self.w.take_outbox();
        let u = &self.w.users[ui as usize];
        assert_eq!(
            u.pos,
            p,
            "logged {} conn {} closes {:?}",
            u.flags.user_logged,
            u.conn_id,
            out.iter()
                .filter(|c| matches!(c, NetCmd::Close(_)))
                .collect::<Vec<_>>()
        );
    }
}

/// Objetos para los personajes de prueba (obj.dat): Cota de Mallas (15-20), Escudo de Hierro
/// (7), Almete de Hierro (10-15).
const COTA: i16 = 359;
const ESCUDO_HIERRO: i16 = 128;
const ALMETE: i16 = 131;

/// `GetTickCount` controlado por el test.
fn reloj(s: &mut Srv) -> Arc<AtomicU32> {
    let r = Arc::new(AtomicU32::new(1_000_000));
    let c = r.clone();
    s.w.ticks = Box::new(move || c.load(Ordering::SeqCst));
    r
}

impl Srv {
    /// Corre `ms` milisegundos de juego: `TIMER_AI` cada 380 ms y `npcataca` cada 1600 ms
    /// (Server.ini), y el efecto de parálisis de los usuarios cada 40 ms (`GameTimer`).
    fn simular(&mut self, r: &AtomicU32, ms: u32) {
        let mut t = r.load(Ordering::SeqCst);
        for paso in 0..ms / 20 {
            t += 20;
            r.store(t, Ordering::SeqCst);
            if t % 380 == 0 {
                self.w.timer_ai();
            }
            if t % 1600 == 0 {
                self.w.npc_ataca_timer();
            }
            if t % 40 == 0 {
                for ui in 1..=self.w.last_user {
                    let f = &self.w.users[ui as usize].flags;
                    if f.user_logged && f.paralizado == 1 {
                        self.w.efecto_paralisis_user(ui);
                    }
                }
            }
            if paso % 50 == 0 {
                self.w.take_outbox();
            }
        }
        self.w.take_outbox();
    }

    fn equipar(&mut self, ui: i16, armadura: i16, escudo: i16, casco: i16) {
        let inv = &mut self.w.users[ui as usize].invent;
        inv.armour_eqp_obj_index = armadura;
        inv.escudo_eqp_obj_index = escudo;
        inv.casco_eqp_obj_index = casco;
    }

    /// Saca a todos los guardias del mapa (para medir sólo los que pone el test).
    fn sin_guardias(&mut self, map: i16) {
        for i in 1..=self.w.last_npc {
            let n = &self.w.npcs[i as usize];
            if n.flags.npc_active && n.pos.map == map && (n.npc_type == 2 || n.npc_type == 8) {
                self.w.quitar_npc(i);
            }
        }
    }

    /// Centro de una plaza de `map`: un lugar con todas las baldosas a `radio` o menos libres.
    fn plaza(&self, map: i16, radio: i16) -> WorldPos {
        for y in (12 + radio)..=(88 - radio) {
            for x in (12 + radio)..=(88 - radio) {
                let libre = (-radio..=radio).all(|dy| {
                    (-radio..=radio).all(|dx| {
                        self.w
                            .legal_pos(map, x + dx, y + dy, false, true)
                            .unwrap_or(false)
                    })
                });
                if libre {
                    return WorldPos { map, x, y };
                }
            }
        }
        panic!("sin plaza de radio {radio} en el mapa {map}");
    }

    /// Pone `cuantos` guardias número `numero` alrededor de `p` (a 2-3 baldosas).
    fn poner_guardias(&mut self, numero: i16, p: WorldPos, cuantos: usize) -> Vec<i16> {
        let lugares = [(3, 0), (-3, 0), (0, 3), (0, -3), (2, 2)];
        let mut v = Vec::new();
        for &(dx, dy) in lugares.iter().take(cuantos) {
            let q = WorldPos {
                x: p.x + dx,
                y: p.y + dy,
                ..p
            };
            let ni = self.w.spawn_npc(numero, q, false, false).unwrap();
            assert!(ni > 0, "no se pudo poner el guardia {numero} en {q:?}");
            v.push(ni);
        }
        v
    }
}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}

/// Guardia `numero` puesto por el test en la plaza de Banderbill (mapa 59, Sagrada Orden), sin
/// los demás guardias del mapa. Devuelve el guardia y el centro de la plaza (su puesto).
fn guardia_en_plaza(s: &mut Srv, numero: i16) -> (i16, WorldPos) {
    guardia_en_plaza_de(s, numero, 59)
}

/// Como [`guardia_en_plaza`] en el mapa `map`.
fn guardia_en_plaza_de(s: &mut Srv, numero: i16, map: i16) -> (i16, WorldPos) {
    s.sin_guardias(map);
    let c = s.plaza(map, 4);
    let g = s.w.spawn_npc(numero, c, false, false).unwrap();
    assert_eq!(s.w.npcs[g as usize].pos, c);
    (g, c)
}

/// Lugar legal más cercano a `c + (dx, dy)`.
fn cerca(s: &Srv, c: WorldPos, dx: i16, dy: i16) -> WorldPos {
    s.libre(
        c.map,
        Some(WorldPos {
            x: c.x + dx,
            y: c.y + dy,
            ..c
        }),
    )
}

fn dist(a: WorldPos, b: WorldPos) -> i32 {
    (a.x - b.x).abs() as i32 + (a.y - b.y).abs() as i32
}

// ------------------------------------------------------------------ datos

#[test]
fn los_guardias_de_faccion_tiran_hechizos_moderados() {
    let s = Srv::nuevo("");
    let d = s.w.data.defensa_guardias;
    // CiudadesFaccion.dat [DEFENSA].
    assert_eq!((d.rango_x, d.rango_y), (8, 6));
    assert_eq!(d.correa, 14);
    assert_eq!(d.radio_alerta, 10);
    assert_eq!(d.max_guardias, 2);
    assert_eq!(d.intervalo_hechizo, 10000);
    assert_eq!(d.prob_inmovilizar, 20);
    assert_eq!(d.duracion_inmovilizar, 1500);
    assert!(!d.ataca_newbies);
    assert_eq!((d.nivel_desafio, d.dano_minimo_pct), (40, 55));
    let leer = s.w.data.npcs_dat.as_ref().unwrap();
    let g = |n: i16, k: &str| {
        vb6compat::strings::val(&leer.get_value(&format!("NPC{n}"), k)) as i32
    };
    // D-290: guardias de clase (8 por facción) "de nivel 50" (D-270): número, golpe, poder de
    // ataque, vida y hechizos de daño/inmovilizar según la clase.
    let guerrero = ((50, 65), 1600, 6000, vec![24]);
    let paladin = ((40, 55), 1500, 5500, vec![92, 24]);
    let cazador = ((25, 40), 1500, 4500, vec![126, 24]);
    let asesino = ((50, 65), 1700, 4500, vec![24]);
    let mago = ((20, 30), 1100, 3500, vec![127, 24]);
    let clerigo = ((30, 45), 1300, 4500, vec![125, 24]);
    let druida = ((30, 45), 1200, 4000, vec![128, 24]);
    let bardo = ((30, 45), 1300, 4000, vec![92, 24]);
    let tabla = [
        (vec![6, 13, 138], &guerrero),
        (vec![49, 188, 182], &paladin),
        (vec![185, 189, 181], &cazador),
        (vec![186, 190, 183], &asesino),
        (vec![86, 87, 111, 177], &mago),
        (vec![81, 82, 110, 178], &clerigo),
        (vec![83, 84, 85, 191, 184], &druida),
        (vec![187, 192, 179], &bardo),
    ];
    for (nums, (golpe, poder, vida, hechizos)) in tabla {
        for n in nums {
            let sps: Vec<i32> = (1..=g(n, "LanzaSpells")).map(|i| g(n, &format!("Sp{i}"))).collect();
            assert_eq!(&sps, hechizos, "NPC{n}");
            assert_eq!((g(n, "MinHIT"), g(n, "MaxHIT")), *golpe, "NPC{n}");
            assert_eq!(g(n, "PoderAtaque"), *poder, "NPC{n}");
            assert_eq!(g(n, "MaxHP"), *vida, "NPC{n}");
            let t = g(n, "NpcType");
            assert!(t == 2 || t == 8, "NPC{n} NpcType {t}");
            // Vestido para pelear: cuerpo de armadura de facción y arma a la vista.
            assert!(g(n, "Body") > 0 && g(n, "Arma") > 0, "NPC{n}");
        }
    }
    // Ya no hay guardias genéricos: ningún NPC de facción se llama "Guardia de/del ...".
    for n in [6, 49, 13, 138] {
        let nombre = leer.get_value(&format!("NPC{n}"), "Name");
        assert!(!nombre.starts_with("Guardia"), "NPC{n} {nombre}");
    }
    // Castigo de la Guardia 55-70 (daño, D-270; D-290 lo baja de 60-75); los de clase de D-290; Inmovilizar y Paralizar.
    let h = |i: i32| s.w.data.spells.get(i).unwrap().clone();
    assert_eq!((h(125).sube_h_p, h(125).min_h_p, h(125).max_h_p), (2, 55, 70));
    assert_eq!((h(126).sube_h_p, h(126).min_h_p, h(126).max_h_p), (2, 45, 60));
    assert_eq!((h(127).sube_h_p, h(127).min_h_p, h(127).max_h_p), (2, 65, 80));
    assert_eq!((h(128).sube_h_p, h(128).min_h_p, h(128).max_h_p), (2, 60, 75));
    assert_eq!(h(9).paraliza, 1);
    assert_eq!(h(24).inmoviliza, 1);
}

// ------------------------------------------------------------------ antes (VB6)

#[test]
fn sin_la_opcion_los_de_la_milicia_y_el_caos_no_se_mueven() {
    let mut s = Srv::nuevo("guardias_defensores = false");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Intruso", 3, 25);
    s.bando(ui, Faccion::Real);
    // Milicia en Suramei (138, Movement 12) y Caos en Orac (13, Movement 11): el VB6 no los
    // mueve; sólo pegan al que tienen al lado.
    for (numero, map) in [(138, 184), (13, 180)] {
        let (g, gp) = guardia_en_plaza_de(&mut s, numero, map);
        let p = cerca(&s, gp, 4, 0);
        s.llevar(ui, p);
        let hp = s.w.users[ui as usize].stats.min_hp;
        s.simular(&r, 10_000);
        assert_eq!(s.w.npcs[g as usize].pos, gp, "{numero} se movió");
        assert_eq!(s.w.users[ui as usize].stats.min_hp, hp, "{numero} lo lastimó");
        assert!(!s.w.guardia_defensor(g));
    }
    // El de la Sagrada Orden (6, Movement 5) persigue, pero no vuelve a su lugar.
    s.bando(ui, Faccion::Caos);
    let (g, c) = guardia_en_plaza(&mut s, 6);
    s.llevar(ui, cerca(&s, c, 0, 4));
    s.w.users[ui as usize].stats.min_hp = 30000;
    s.simular(&r, 3_000);
    assert_ne!(s.w.npcs[g as usize].pos, c);
    s.llevar(ui, s.libre(37, None));
    s.simular(&r, 20_000);
    assert_ne!(s.w.npcs[g as usize].pos, c, "el VB6 no vuelve al puesto");
}

// ------------------------------------------------------------------ detección y persecución

#[test]
fn descubre_al_intruso_en_su_area_de_vision() {
    let mut s = Srv::nuevo("");
    let (c1, ui) = s.pj(1, "Intruso", 3, 25);
    s.bando(ui, Faccion::Caos);
    let (g, c) = guardia_en_plaza(&mut s, 6);
    for (dx, dy) in [(8, 0), (9, 0), (0, 6), (0, 7), (-8, -6), (5, 5)] {
        let p = cerca(&s, c, dx, dy);
        s.llevar(ui, p);
        s.w.users[ui as usize].counters.aviso_guardias = 0;
        s.drain(c1);
        {
            let n = &mut s.w.npcs[g as usize];
            n.defensa.objetivo = 0;
            n.defensa.volviendo = false;
        }
        s.w.npc_ai(g);
        let ve = (p.x - c.x).abs() <= 8 && (p.y - c.y).abs() <= 6;
        let objetivo = s.w.npcs[g as usize].defensa.objetivo;
        assert_eq!(objetivo == ui, ve, "intruso en {:?} ({dx}, {dy})", (p.x - c.x, p.y - c.y));
        let m = s.drain(c1);
        assert_eq!(dice(&m, "¡Estás invadiendo Banderbill!"), ve, "{m:?}");
        if ve {
            assert!(dice(&m, "La guardia de la Sagrada Orden te descubrió."), "{m:?}");
        }
        // Vuelve al puesto para la próxima prueba.
        s.llevar(ui, s.libre(37, None));
        let gp = s.w.npcs[g as usize].pos;
        if gp != c {
            let n = &mut s.w.npcs[g as usize];
            n.defensa.objetivo = 0;
            s.w.quitar_npc(g);
            let g2 = s.w.spawn_npc(6, c, false, false).unwrap();
            assert_eq!(g2, g);
        }
    }
    // El aviso no se repite antes de 30 s.
    s.llevar(ui, cerca(&s, c, 3, 0));
    s.w.users[ui as usize].counters.aviso_guardias = 0;
    s.drain(c1);
    s.w.npcs[g as usize].defensa.objetivo = 0;
    s.w.npc_ai(g);
    assert!(dice(&s.drain(c1), "¡Estás invadiendo"));
    s.w.npcs[g as usize].defensa.objetivo = 0;
    s.w.npc_ai(g);
    assert!(!dice(&s.drain(c1), "¡Estás invadiendo"));
}

#[test]
fn persigue_dentro_de_la_correa_y_vuelve_al_puesto() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Intruso", 3, 25);
    s.bando(ui, Faccion::Caos);
    s.equipar(ui, COTA, ESCUDO_HIERRO, ALMETE);
    // Un guardia de la Milicia (138, Movement 12: el VB6 no lo movía) en Suramei.
    s.bando(ui, Faccion::Real);
    let map = 184;
    s.sin_guardias(map);
    let c = s.plaza(map, 4);
    let g = s.w.spawn_npc(138, c, false, false).unwrap();
    s.llevar(ui, cerca(&s, c, 0, 4));
    s.w.users[ui as usize].stats.min_hp = 30000;
    s.w.users[ui as usize].stats.max_hp = 30000;
    s.simular(&r, 3_000);
    let gp = s.w.npcs[g as usize].pos;
    let up = s.w.users[ui as usize].pos;
    assert_eq!(dist(gp, up), 1, "lo alcanzó: guardia {gp:?}, intruso {up:?}");
    assert!(s.w.users[ui as usize].stats.min_hp < 30000, "y le pegó");
    assert_eq!(s.w.npcs[g as usize].defensa.puesto, c);
    // El intruso se aleja (fuera de la correa): el guardia vuelve a su puesto.
    let lejos = (10..=90)
        .flat_map(|y| (10..=90).map(move |x| WorldPos { map, x, y }))
        .find(|p| dist(*p, c) > 30 && s.w.legal_pos(map, p.x, p.y, false, true).unwrap())
        .expect("sin lugar lejos");
    s.llevar(ui, lejos);
    s.simular(&r, 400);
    let n = &s.w.npcs[g as usize];
    assert_eq!(n.defensa.objetivo, 0);
    assert!(n.defensa.volviendo || n.pos == c);
    s.simular(&r, 15_000);
    let n = &s.w.npcs[g as usize];
    assert_eq!(n.pos, c, "volvió al puesto");
    assert!(!n.defensa.volviendo);
    // Fuera de la correa (más de 14 baldosas del puesto) no lo persigue aunque lo vea: con el
    // guardia en su puesto todo su área de visión (8 + 6) está dentro de la correa, así que se
    // corre el puesto 10 baldosas al oeste.
    let p = cerca(&s, c, 6, 0);
    assert!(dist(p, c) <= 8);
    s.w.npcs[g as usize].defensa.puesto = WorldPos { x: c.x - 10, ..c };
    s.llevar(ui, p);
    s.w.npc_ai(g);
    assert_eq!(s.w.npcs[g as usize].defensa.objetivo, 0);
    // Con el puesto en su lugar, sí.
    s.w.npcs[g as usize].defensa.puesto = c;
    s.w.npc_ai(g);
    assert_eq!(s.w.npcs[g as usize].defensa.objetivo, ui);
}

#[test]
fn los_guardias_cercanos_se_suman_hasta_el_maximo() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Intruso", 3, 25);
    s.bando(ui, Faccion::Caos);
    let (g0, c) = guardia_en_plaza(&mut s, 6);
    // Cuatro guardias más a 2-3 baldosas (dentro de RadioAlerta = 10).
    let mut gs = vec![g0];
    gs.extend(s.poner_guardias(49, c, 4));
    // Uno lejos: fuera de su área de visión y de RadioAlerta.
    let lejos = s.libre(59, Some(WorldPos { map: 59, x: c.x + 30, y: c.y }));
    assert!(dist(lejos, c) > 20, "{lejos:?}");
    let gl = s.w.spawn_npc(6, lejos, false, false).unwrap();
    s.llevar(ui, cerca(&s, c, 1, 1));
    s.w.users[ui as usize].stats.min_hp = 30000;
    s.w.npc_ai(g0);
    // Dos guardias tras el intruso (MaxGuardias = 2): el que lo vio y el más cercano.
    assert_eq!(s.w.guardias_tras(ui, 59), 2);
    let tras: Vec<i16> = gs
        .iter()
        .copied()
        .filter(|&g| s.w.npcs[g as usize].defensa.objetivo == ui)
        .collect();
    assert_eq!(tras.len(), 2);
    assert!(tras.contains(&g0));
    // Los demás, aunque lo vean, no se suman.
    s.simular(&r, 5_000);
    assert_eq!(s.w.guardias_tras(ui, 59), 2);
    assert_eq!(s.w.npcs[gl as usize].defensa.objetivo, 0);
    assert_eq!(s.w.npcs[gl as usize].pos, lejos);
}

#[test]
fn no_atacan_newbies_muertos_gms_ni_a_los_suyos() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Visitante", 3, 25);
    let (_, nw) = s.pj(2, "Novato", 3, 1);
    assert!(s.w.es_newbie(nw));
    let (g, c) = guardia_en_plaza(&mut s, 6);
    let probar = |s: &mut Srv, quien: i16, que: &str| {
        s.llevar(quien, cerca(s, c, 1, 0));
        s.w.users[quien as usize].stats.min_hp = 100;
        s.w.users[quien as usize].stats.max_hp = 100;
        s.simular(&r, 5_000);
        assert_eq!(s.w.npcs[g as usize].defensa.objetivo, 0, "{que}");
        assert_eq!(s.w.users[quien as usize].stats.min_hp, 100, "{que}");
        s.llevar(quien, s.libre(37, None));
    };
    // Los de la ciudad.
    s.bando(ui, Faccion::Real);
    probar(&mut s, ui, "ciudadano en ciudad de la Sagrada Orden");
    // Newbie enemigo.
    s.bando(nw, Faccion::Caos);
    probar(&mut s, nw, "newbie");
    // GM (no `AdminPerseguible`).
    s.bando(ui, Faccion::Caos);
    {
        let f = &mut s.w.users[ui as usize].flags;
        f.privilegios = 0x4;
        f.admin_perseguible = false;
    }
    probar(&mut s, ui, "GM");
    {
        let f = &mut s.w.users[ui as usize].flags;
        f.privilegios = 0x1;
        f.admin_perseguible = true;
    }
    // Muerto.
    s.llevar(ui, s.libre(37, None));
    s.w.user_die(ui);
    s.w.take_outbox();
    s.llevar(ui, cerca(&s, c, 1, 0));
    s.simular(&r, 5_000);
    assert_eq!(s.w.npcs[g as usize].defensa.objetivo, 0, "muerto");
    // Con AtacaNewbies=1 el newbie sí.
    s.w.data.defensa_guardias.ataca_newbies = true;
    s.llevar(nw, cerca(&s, c, 1, 0));
    s.w.npc_ai(g);
    assert_eq!(s.w.npcs[g as usize].defensa.objetivo, nw);
}

// ------------------------------------------------------------------ hechizos

#[test]
fn hechizos_cada_diez_segundos_e_inmovilizar_corto() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Intruso", 2, 25);
    s.bando(ui, Faccion::Caos);
    s.w.data.defensa_guardias.nivel_desafio = 0;
    let (g, c) = guardia_en_plaza(&mut s, 86);
    s.llevar(ui, cerca(&s, c, 3, 0));
    s.w.users[ui as usize].stats.min_hp = 30000;
    s.w.users[ui as usize].stats.max_hp = 30000;
    {
        // Quieto, para que sólo tire hechizos.
        let n = &mut s.w.npcs[g as usize];
        n.flags.inmovilizado = 1;
        n.contadores.paralisis = i16::MAX;
    }
    s.w.data.defensa_guardias.prob_inmovilizar = 0;
    let mut lanzados: Vec<i32> = Vec::new();
    for _ in 0..300 {
        s.simular(&r, 100);
        let p = s.w.npcs[g as usize].defensa.proximo_hechizo;
        if p != 0 && lanzados.last() != Some(&p) {
            lanzados.push(p);
        }
    }
    // 30 s: 3 hechizos (cada 10 s, pero sólo cuando le toca atacar, cada 1,6 s).
    assert!((3..=4).contains(&lanzados.len()), "{lanzados:?}");
    for w in lanzados.windows(2) {
        assert!(w[1] - w[0] >= 10000, "{lanzados:?}");
    }
    let dano = 30000 - s.w.users[ui as usize].stats.min_hp as i32;
    // Descarga de la Guardia del mago (65-80, D-290) sin casco ni anillo; el mínimo de D-270
    // está apagado para medir el hechizo solo.
    let n = lanzados.len() as i32;
    assert!(dano >= 65 * n && dano <= 80 * n, "{dano} en {n} hechizos");
    // Inmovilizar: siempre (100 %), dura 1,5 s y no los 20 s del VB6.
    s.w.data.defensa_guardias.prob_inmovilizar = 100;
    let mut pasos = 0;
    while s.w.users[ui as usize].flags.inmovilizado == 0 {
        s.simular(&r, 20);
        pasos += 1;
        assert!(pasos < 400, "no lo inmovilizó");
    }
    let u = &s.w.users[ui as usize];
    assert_eq!(u.flags.paralizado, 1);
    assert!(u.counters.paralisis <= 1500 / 40, "{}", u.counters.paralisis);
    s.w.data.defensa_guardias.prob_inmovilizar = 0;
    s.simular(&r, 1_600);
    assert_eq!(s.w.users[ui as usize].flags.paralizado, 0);
}

// ------------------------------------------------------------------ equilibrio

/// Obj.dat: Armadura de Placas Roja (37-42), Escudo Imperial (12), Túnica Arcana (30-35),
/// equipo de tienda de un nivel 40.
const PLACAS_ROJA: i16 = 497;
const ESCUDO_IMPERIAL: i16 = 133;
const TUNICA_ARCANA: i16 = 524;
/// Gorro de Hechicería (17-20).
const GORRO: i16 = 991;

/// Segundos que tarda en morir `ui` (con su vida real) frente a `cuantos` guardias `numero`
/// pegados a él; `None` si sigue vivo a los `max_ms`.
fn muere_en(s: &mut Srv, r: &AtomicU32, ui: i16, numero: i16, cuantos: usize, max_ms: u32) -> Option<f64> {
    let equipo = {
        let inv = &s.w.users[ui as usize].invent;
        (inv.armour_eqp_obj_index, inv.escudo_eqp_obj_index, inv.casco_eqp_obj_index)
    };
    let map = 59;
    s.sin_guardias(map);
    let p = s.plaza(map, 4);
    if s.w.users[ui as usize].flags.muerto == 1 {
        s.w.dar_vida(ui).unwrap();
        let (a, e, c) = equipo;
        s.equipar(ui, a, e, c);
    }
    s.llevar(ui, p);
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.flags.paralizado = 0;
        u.flags.inmovilizado = 0;
    }
    let lugares = [(1, 0), (-1, 0), (0, 1)];
    let mut gs = Vec::new();
    for &(dx, dy) in lugares.iter().take(cuantos) {
        let q = WorldPos { x: p.x + dx, y: p.y + dy, ..p };
        let ni = s.w.spawn_npc(numero, q, false, false).unwrap();
        assert!(ni > 0);
        gs.push(ni);
    }
    let mut t = 0;
    let mut res = None;
    while t < max_ms {
        s.simular(r, 100);
        t += 100;
        if s.w.users[ui as usize].flags.muerto == 1 {
            res = Some(t as f64 / 1000.0);
            break;
        }
    }
    for g in gs {
        s.w.quitar_npc(g);
    }
    if s.w.users[ui as usize].flags.muerto == 1 {
        s.w.dar_vida(ui).unwrap();
    }
    // Equipo de nuevo (morir lo deja en el piso).
    let (a, e, c) = equipo;
    s.equipar(ui, a, e, c);
    s.llevar(ui, s.libre(37, None));
    res
}

#[test]
fn por_debajo_del_nivel_40_un_golpe_y_un_hechizo() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, gue) = s.pj(1, "Guerrero", 3, 39);
    let (_, mag) = s.pj(2, "Mago", 2, 30);
    s.equipar(gue, PLACAS_ROJA, ESCUDO_IMPERIAL, ALMETE);
    s.equipar(mag, TUNICA_ARCANA, 0, GORRO);
    for ui in [gue, mag] {
        s.bando(ui, Faccion::Caos);
    }
    for numero in [6, 49, 185, 186, 86, 81, 83, 187] {
        // Con un solo guardia: el primer golpe que acierta y el primer hechizo (o dos golpes)
        // lo matan, aunque tenga el equipo de tienda.
        let tg = muere_en(&mut s, &r, gue, numero, 1, 15_000);
        let tm = muere_en(&mut s, &r, mag, numero, 1, 15_000);
        println!("guardia {numero}: guerrero 39 muere en {tg:?} s, mago 30 en {tm:?} s");
        assert!(tg.is_some_and(|t| t <= 6.0), "guardia {numero} vs guerrero 39: {tg:?}");
        assert!(tm.is_some_and(|t| t <= 6.0), "guardia {numero} vs mago 30: {tm:?}");
    }
    // Sin el desafío, el guerrero 39 aguanta mucho más.
    s.w.data.defensa_guardias.nivel_desafio = 0;
    let t = muere_en(&mut s, &r, gue, 6, 1, 15_000);
    assert!(t.is_none_or(|t| t > 6.0), "{t:?}");
}

#[test]
fn un_nivel_40_con_equipo_de_tienda_da_pelea() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (_, gue) = s.pj(1, "Guerrero", 3, 40);
    let (_, mag) = s.pj(2, "Mago", 2, 40);
    s.equipar(gue, PLACAS_ROJA, ESCUDO_IMPERIAL, ALMETE);
    s.equipar(mag, TUNICA_ARCANA, 0, GORRO);
    let vida_g = s.w.users[gue as usize].stats.max_hp;
    let vida_m = s.w.users[mag as usize].stats.max_hp;
    for ui in [gue, mag] {
        s.bando(ui, Faccion::Caos);
    }
    for numero in [6, 49, 185, 186, 86, 81, 83, 187] {
        let g1 = muere_en(&mut s, &r, gue, numero, 1, 60_000);
        let g2 = muere_en(&mut s, &r, gue, numero, 2, 60_000);
        let m1 = muere_en(&mut s, &r, mag, numero, 1, 60_000);
        let m2 = muere_en(&mut s, &r, mag, numero, 2, 60_000);
        println!(
            "guardia {numero}: guerrero 40 ({vida_g} vida) 1 guardia {g1:?} s, 2 guardias {g2:?} s; mago 40 ({vida_m} vida) 1 {m1:?} s, 2 {m2:?} s"
        );
        // Sin pociones: el guerrero contra uno solo aguanta más de 15 s y contra dos más de 7 s;
        // el mago (la mitad de vida) más de 6 s y más de 3 s. Con pociones, pelea.
        assert!(g1.is_none_or(|t| t > 15.0), "guardia {numero} x1 vs guerrero: {g1:?}");
        assert!(g2.is_none_or(|t| t > 7.0), "guardia {numero} x2 vs guerrero: {g2:?}");
        assert!(m1.is_none_or(|t| t > 6.0), "guardia {numero} x1 vs mago: {m1:?}");
        // D-290: con dos guardias que abren con un hechizo a la vez, el mago muere en el segundo
        // turno de golpes: se pide que llegue a ese turno. Con D-431 (`npc_golpe_sin_doble`)
        // cada guardia cuenta su intervalo desde su último golpe y no esperan juntos al
        // reinicio global de `npcataca`: los golpes quedan intercalados y el segundo turno
        // llega antes (2,3-2,7 s en vez de 3,0-3,4 s), sin que ninguno pegue más seguido.
        assert!(m2.is_none_or(|t| t >= 2.0), "guardia {numero} x2 vs mago: {m2:?}");
        // Pero no es un paseo: dos guardias lo matan en menos de un minuto si no se cura.
        assert!(g2.is_some() && m2.is_some(), "guardia {numero}: no pega lo suficiente");
    }
}


