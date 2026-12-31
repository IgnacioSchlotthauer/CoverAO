//! Reportes de jugadores (D-280..D-285): cooldown golpe/hechizo, guardias matables, invasiones,
//! barca y montura, sobre los datos reales con `datos-editados/` encima.


use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};

use ao_data::ciudades::Faccion;
use ao_data::consts::skill;
use ao_data::maps::WorldPos;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

#[path = "partes/habilidades.rs"]
mod habilidades;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-reportes-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-reportes-{}-{n}", std::process::id()));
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

    /// Saca a todos los guardias del mapa (para medir sólo los que pone el test).
    fn sin_guardias(&mut self, map: i16) {
        for i in 1..=self.w.last_npc {
            let n = &self.w.npcs[i as usize];
            if n.flags.npc_active && n.pos.map == map && (n.npc_type == 2 || n.npc_type == 8) {
                self.w.quitar_npc(i);
            }
        }
    }

    /// Saca a las demás criaturas que atacan: caminan (D-655) y se meten en lo que se mide.
    fn sin_criaturas(&mut self, map: i16) {
        for i in 1..=self.w.last_npc {
            let n = &self.w.npcs[i as usize];
            if n.flags.npc_active && n.pos.map == map && n.flags.old_hostil != 0 {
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

fn dist(a: WorldPos, b: WorldPos) -> i32 {
    (a.x - b.x).abs() as i32 + (a.y - b.y).abs() as i32
}


// ------------------------------------------------------------------ D-280 combo golpe/hechizo

/// Golpes y hechizos que pasan los intervalos en `ms` de juego si el cliente manda un golpe y un
/// hechizo cada 20 ms (lo más rápido que pueda), sin pegarle ni lanzarle a nadie.
fn spam_golpe_hechizo(s: &mut Srv, r: &AtomicU32, conn: i32, ui: i16, ms: u32) -> (u32, u32) {
    let (mut golpes, mut hechizos) = (0, 0);
    let p = s.w.users[ui as usize].pos;
    let mut t = 0;
    while t < ms {
        {
            let u = &mut s.w.users[ui as usize];
            u.stats.min_sta = u.stats.max_sta.max(100);
            u.stats.min_hp = u.stats.max_hp;
        }
        let a = s.w.users[ui as usize].counters.timer_puede_atacar;
        s.enviar(conn, &ClientPacket::Attack);
        if s.w.users[ui as usize].counters.timer_puede_atacar != a {
            golpes += 1;
        }
        let h = s.w.users[ui as usize].counters.timer_lanzar_spell;
        s.enviar(conn, &ClientPacket::WorkLeftClick { x: p.x as u8, y: (p.y + 2) as u8, skill: skill::MAGIA });
        if s.w.users[ui as usize].counters.timer_lanzar_spell != h {
            hechizos += 1;
        }
        r.fetch_add(20, Ordering::SeqCst);
        t += 20;
    }
    (golpes, hechizos)
}

fn puesto_de_combate(s: &mut Srv) -> (Arc<AtomicU32>, i32, i16) {
    let r = reloj(s);
    let (c, ui) = s.pj(1, "Combo", 2, 30);
    let p = s.libre(37, None);
    s.llevar(ui, p);
    s.drain(c);
    (r, c, ui)
}

#[test]
fn golpe_y_hechizo_no_se_saltean_el_intervalo() {
    let mut s = Srv::nuevo("");
    let (r, c, ui) = puesto_de_combate(&mut s);
    // Server.ini (D-457): golpe 1400 ms, hechizo 1300 ms, combos 0 (los 400 ms de V0.9).
    let iv = s.w.data.server_ini.intervalos.clone();
    assert_eq!((iv.intervalo_user_puede_atacar, iv.intervalo_user_puede_castear), (1400, 1300));
    // Es mago: el golpe apenas más lento y el hechizo apenas más rápido.
    assert_eq!((s.w.ms_golpe(ui), s.w.ms_hechizo(ui)), (1436, 1268));
    assert_eq!((iv.intervalo_magia_golpe, iv.intervalo_golpe_magia), (0, 0));
    let (g, h) = spam_golpe_hechizo(&mut s, &r, c, ui, 15_000);
    // 15 s: a lo sumo 15000/1436 + 1 golpes y 15000/1268 + 1 hechizos.
    assert!(g <= 11, "golpes: {g}");
    assert!(h <= 12, "hechizos: {h}");
    // Y no queda trabado: los dos se usan.
    assert!(g >= 5 && h >= 5, "golpes {g}, hechizos {h}");
}

#[test]
fn el_combo_respeta_la_espera_entre_golpe_y_hechizo() {
    let mut s = Srv::nuevo("");
    let (r, c, ui) = puesto_de_combate(&mut s);
    let p = s.w.users[ui as usize].pos;
    let hechizo = |s: &mut Srv| {
        let h = s.w.users[ui as usize].counters.timer_lanzar_spell;
        s.enviar(c, &ClientPacket::WorkLeftClick { x: p.x as u8, y: (p.y + 2) as u8, skill: skill::MAGIA });
        s.w.users[ui as usize].counters.timer_lanzar_spell != h
    };
    let golpe = |s: &mut Srv| {
        s.w.users[ui as usize].stats.min_sta = 100;
        let a = s.w.users[ui as usize].counters.timer_puede_atacar;
        s.enviar(c, &ClientPacket::Attack);
        s.w.users[ui as usize].counters.timer_puede_atacar != a
    };
    assert!(golpe(&mut s));
    // Golpe → hechizo: hace falta el combo (400 ms).
    r.fetch_add(390, Ordering::SeqCst);
    assert!(!hechizo(&mut s), "hechizo antes del combo");
    r.fetch_add(10, Ordering::SeqCst);
    assert!(hechizo(&mut s), "hechizo con el combo");
    // Hechizo → golpe: el combo ya pasó a los 400 ms, pero el golpe no puede saltearse los
    // 1436 ms (mago) desde el golpe anterior (el VB6 lo dejaba pegar ya).
    r.fetch_add(400, Ordering::SeqCst);
    assert!(!golpe(&mut s), "golpe salteando su intervalo");
    r.fetch_add(636, Ordering::SeqCst); // 1436 desde el golpe
    assert!(golpe(&mut s));
    // Golpe → hechizo enseguida: ya pasaron 1268 desde el hechizo, pero no el combo.
    r.fetch_add(300, Ordering::SeqCst);
    assert!(!hechizo(&mut s), "hechizo sin el combo");
    r.fetch_add(100, Ordering::SeqCst);
    assert!(hechizo(&mut s));
    // Hechizo → hechizo: el golpe es viejo, pero faltan los 1268 desde el hechizo.
    r.fetch_add(1000, Ordering::SeqCst);
    assert!(!hechizo(&mut s), "hechizo salteando su intervalo");
    r.fetch_add(400, Ordering::SeqCst);
    assert!(hechizo(&mut s));
}

/// D-457 (P-93): los tiempos cambian apenas por clase (±2,5 %) y el cliente nuevo los recibe al
/// entrar; sin las claves de `Balance.dat` quedan los de `Server.ini` para todos, como el VB6.
#[test]
fn cada_clase_tiene_sus_tiempos() {
    let mut s = Srv::nuevo("");
    let (_, _, ui) = puesto_de_combate(&mut s);
    let (g, h, f) = (1400.0_f64, 1300.0_f64, 1300.0_f64);
    let mut distintos = std::collections::BTreeSet::new();
    for clase in 1..=ao_data::consts::NUMCLASES as i32 {
        s.w.users[ui as usize].clase = clase;
        let t = (s.w.ms_golpe(ui), s.w.ms_hechizo(ui), s.w.ms_flechas(ui));
        for (v, base) in [(t.0, g), (t.1, h), (t.2, f)] {
            assert!((v as f64 - base).abs() <= base * 0.03, "clase {clase}: {t:?}");
        }
        distintos.insert(t);
    }
    assert!(distintos.len() >= 6, "{distintos:?}");
    // Mago el que más rápido lanza; Guerrero el que más rápido pega.
    let de = |s: &mut Srv, c: i32| {
        s.w.users[ui as usize].clase = c;
        (s.w.ms_golpe(ui), s.w.ms_hechizo(ui))
    };
    let (mago, guerrero) = (de(&mut s, 2), de(&mut s, 3));
    assert!(mago.1 < guerrero.1 && guerrero.0 < mago.0, "{mago:?} {guerrero:?}");
    for m in s.w.data.balance.mod_clase.iter_mut() {
        (m.vel_golpe, m.vel_hechizo, m.vel_flechas) = (0.0, 0.0, 0.0);
    }
    assert_eq!(de(&mut s, 2), (1400, 1300));
}

#[test]
fn sin_combo_estricto_se_encadenan_sin_espera() {
    let mut s = Srv::nuevo("combo_estricto = false");
    let (r, c, ui) = puesto_de_combate(&mut s);
    let (g, h) = spam_golpe_hechizo(&mut s, &r, c, ui, 15_000);
    // El exploit del VB6 con los combos en 0: casi un golpe y un hechizo por paquete.
    assert!(g > 100 && h > 100, "golpes {g}, hechizos {h}");
}

// ------------------------------------------------------------------ D-281 guardias matables

/// Pegador de nivel 45 al sur del guardia `numero` de la plaza de `map`, mirando al norte.
fn frente_al_guardia(s: &mut Srv, numero: i16, map: i16, f: Faccion) -> (i32, i16, i16, WorldPos) {
    let (c, ui) = s.pj(1, "Pegador", 3, 45);
    s.bando(ui, f);
    // Como los del mapa: con `ReSpawn` y `PosOrig` (vuelve a su puesto).
    s.sin_guardias(map);
    let gp = s.plaza(map, 4);
    let g = s.w.spawn_npc(numero, gp, false, true).unwrap();
    assert_eq!(s.w.npcs[g as usize].pos, gp);
    s.w.npcs[g as usize].orig = gp;
    s.llevar(ui, WorldPos { y: gp.y + 1, ..gp });
    let u = &mut s.w.users[ui as usize];
    u.ch.heading = ao_data::consts::heading::NORTH as i32;
    u.stats.max_hp = 30000;
    u.stats.min_hp = 30000;
    u.stats.min_sta = 1000;
    // Recién creado es ciudadano: el seguro está puesto.
    assert!(u.flags.seguro);
    s.drain(c);
    (c, ui, g, gp)
}

#[test]
fn el_guardia_enemigo_se_ataca_con_seguro_y_tarda_en_volver() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (c, ui, g, gp) = frente_al_guardia(&mut s, 6, 59, Faccion::Caos);
    s.w.users[ui as usize].stats.user_skills[(skill::ARMAS - 1) as usize] = 100;
    // Sin `/SEG` ni "Eres un Criminal": es un guardia de la facción enemiga.
    s.w.npcs[g as usize].poder_evasion = 0;
    let hp = s.w.npcs[g as usize].stats.min_hp;
    let mut m = Vec::new();
    for _ in 0..10 {
        s.w.users[ui as usize].stats.min_sta = 1000;
        m.extend(s.enviar(c, &ClientPacket::Attack));
        r.fetch_add(1600, Ordering::SeqCst);
    }
    assert!(!dice(&m, "Debes quitar el seguro"), "{m:?}");
    assert!(!dice(&m, "Eres un Criminal"), "{m:?}");
    assert!(s.w.npcs[g as usize].stats.min_hp < hp, "no le sacó vida: {m:?}");
    // Lo mata: aviso al mapa y el puesto queda vacío.
    s.w.npcs[g as usize].stats.min_hp = 1;
    let mut m = Vec::new();
    for _ in 0..20 {
        if !s.w.npcs[g as usize].flags.npc_active || s.w.npcs[g as usize].numero != 6 {
            break;
        }
        s.w.users[ui as usize].stats.min_sta = 1000;
        m.extend(s.enviar(c, &ClientPacket::Attack));
        r.fetch_add(1600, Ordering::SeqCst);
    }
    assert!(dice(&m, "mató a un guardia de Banderbill"), "{m:?}");
    let hay_guardia = |s: &Srv| s.w.tile(gp.map, gp.x, gp.y).unwrap().npc_index > 0;
    assert!(!hay_guardia(&s));
    for _ in 0..(ao_game::invasiones::GUARDIA_REAPARECE_SEG - 1) {
        s.w.pasar_segundo();
    }
    assert!(!hay_guardia(&s), "volvió antes de tiempo");
    s.w.pasar_segundo();
    let n = s.w.tile(gp.map, gp.x, gp.y).unwrap().npc_index;
    assert!(n > 0 && s.w.npcs[n as usize].numero == 6, "no volvió a su puesto");
}

#[test]
fn al_guardia_propio_se_lo_ataca_como_en_el_vb6() {
    let mut s = Srv::nuevo("");
    let (c, _ui, _g, _) = frente_al_guardia(&mut s, 6, 59, Faccion::Real);
    let m = s.enviar(c, &ClientPacket::Attack);
    assert!(dice(&m, "Debes quitar el seguro para poder Atacar Guardias Reales"), "{m:?}");
}

#[test]
fn sin_guardias_matables_hace_falta_el_seguro_y_vuelve_al_instante() {
    let mut s = Srv::nuevo("guardias_matables = false");
    let (c, ui, g, gp) = frente_al_guardia(&mut s, 6, 59, Faccion::Caos);
    let m = s.enviar(c, &ClientPacket::Attack);
    assert!(dice(&m, "Debes quitar el seguro para poder Atacar Guardias Reales"), "{m:?}");
    s.w.npcs[g as usize].stats.min_hp = 0;
    s.w.muere_npc(g, ui);
    let n = s.w.tile(gp.map, gp.x, gp.y).unwrap().npc_index;
    assert!(n > 0, "el VB6 lo hace reaparecer en el acto");
}

#[test]
fn ci_crea_la_montura_1342_como_cualquier_objeto() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Gm", 3, 10);
    s.w.users[ui as usize].flags.privilegios = ao_data::consts::player_type::ADMIN;
    let p = s.libre(1, None);
    s.llevar(ui, p);
    for o in [38i16, 1342] {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        ClientPacket::CreateItem { obj: o }.encode(&mut q).unwrap();
        let mut b = q.as_slice().to_vec();
        b.extend_from_slice(&1i16.to_le_bytes());
        s.w.data(c, &b);
        let m = s.drain(c);
        let mut found = None;
        for y in p.y-3..=p.y+3 { for x in p.x-3..=p.x+3 { if s.w.tile(1,x,y).unwrap().obj_info.obj_index == o { found = Some((x,y)); } } }
        assert!(dice(&m, "FUERON CREADOS"), "{o}: {m:?}");
        assert!(found.is_some(), "/CI {o} no creó nada");
    }
}

// ------------------------------------------------------------------ D-283/D-284 barca

const BARCA: i16 = 474;
const MONTURA: i16 = 1342;
use ao_data::consts::heading::{EAST, NORTH, SOUTH, WEST};

/// Costa: baldosa de tierra libre con dos baldosas de agua libres hacia `heading`.
fn costa(s: &Srv) -> (WorldPos, i32) {
    for map in 1..=s.w.num_maps() {
        if s.w.map_info(map).is_err() {
            continue;
        }
        for y in 12..=88 {
            for x in 12..=88 {
                if !s.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    continue;
                }
                for (h, dx, dy) in [(NORTH, 0, -1), (EAST, 1, 0), (SOUTH, 0, 1), (WEST, -1, 0)] {
                    let agua = |k: i16| {
                        s.w.legal_pos(map, x + dx * k, y + dy * k, true, false).unwrap_or(false)
                    };
                    if agua(1) && agua(2) {
                        return (WorldPos { map, x, y }, h as i32);
                    }
                }
            }
        }
    }
    panic!("sin costa");
}

fn invertir(h: i32) -> i32 {
    ao_game::gamelogic::invert_heading(h)
}

fn dar(s: &mut Srv, ui: i16, slot: usize, obj: i16) {
    let o = &mut s.w.users[ui as usize].invent.object[slot - 1];
    o.obj_index = obj;
    o.amount = 1;
    s.w.users[ui as usize].invent.nro_items += 1;
}

fn caminar(s: &mut Srv, r: &AtomicU32, conn: i32, h: i32) -> Vec<String> {
    r.fetch_add(300, Ordering::SeqCst);
    s.enviar(conn, &ClientPacket::Walk { heading: h as u8 })
}

/// Como [`caminar`] pero devuelve los `NavigateToggle`/`EquitateToggle` recibidos.
fn caminar_t(s: &mut Srv, r: &AtomicU32, conn: i32, h: i32) -> (usize, usize) {
    r.fetch_add(300, Ordering::SeqCst);
    let mut q = ByteQueue::with_capacity(usize::MAX);
    ClientPacket::Walk { heading: h as u8 }.encode(&mut q).unwrap();
    s.w.data(conn, q.as_slice());
    toggles(s, conn)
}

/// Warp a `p` y los toggles recibidos.
fn llevar_t(s: &mut Srv, ui: i16, conn: i32, p: WorldPos) -> (usize, usize) {
    s.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap();
    assert_eq!(s.w.users[ui as usize].pos, p);
    toggles(s, conn)
}

/// Paquetes `NavigateToggle`/`EquitateToggle` que recibió `conn`.
fn toggles(s: &mut Srv, conn: i32) -> (usize, usize) {
    for i in 1..=s.w.last_user {
        s.w.flush_buffer(i);
    }
    let (mut n, mut e) = (0, 0);
    for c in s.w.take_outbox() {
        if let NetCmd::Send(k, b) = c {
            if k == conn {
                let mut r = Reader::new(&b);
                while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                    match p {
                        ServerPacket::NavigateToggle => n += 1,
                        ServerPacket::EquitateToggle => e += 1,
                        _ => {}
                    }
                }
            }
        }
    }
    (n, e)
}

fn marinero(s: &mut Srv, con_barca: bool) -> (Arc<AtomicU32>, i32, i16, WorldPos, i32) {
    let r = reloj(s);
    let (c, ui) = s.pj(1, "Marinero", 3, 30);
    s.w.users[ui as usize].stats.user_skills[(skill::NAVEGACION - 1) as usize] = 100;
    // Con el `.exe` viejo el personaje nuevo trae la barca newbie (879) en el slot 2.
    for o in s.w.users[ui as usize].invent.object.iter_mut() {
        if o.obj_index == 879 {
            *o = Default::default();
        }
    }
    if con_barca {
        dar(s, ui, 5, BARCA);
    }
    let (p, h) = costa(s);
    s.llevar(ui, p);
    s.drain(c);
    (r, c, ui, p, h)
}

#[test]
fn caminar_al_agua_sube_a_la_barca_y_a_tierra_baja() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, p, h) = marinero(&mut s, true);
    let cuerpo = s.w.users[ui as usize].ch.body;
    let t = caminar_t(&mut s, &r, c, h);
    let u = &s.w.users[ui as usize];
    assert_ne!(u.pos, p, "no entró al agua");
    assert!(s.w.hay_agua(u.pos.map, u.pos.x, u.pos.y));
    assert_eq!(u.flags.navegando, 1);
    assert_eq!(u.ch.body, 84, "cuerpo de la barca");
    assert_eq!(t.0, 1);
    assert_eq!(caminar_t(&mut s, &r, c, h).0, 0);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1);
    // De vuelta a tierra: baja solo.
    caminar(&mut s, &r, c, invertir(h));
    let t = caminar_t(&mut s, &r, c, invertir(h));
    let u = &s.w.users[ui as usize];
    assert_eq!(u.pos, p, "no bajó a tierra");
    assert_eq!(u.flags.navegando, 0);
    assert_eq!(u.ch.body, cuerpo);
    assert_eq!(t.0, 1);
}

#[test]
fn sin_barca_o_sin_skill_no_entra_al_agua() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, p, h) = marinero(&mut s, false);
    caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].pos, p);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 0);
    // Con la barca pero sin Navegación (la Barca pide 40).
    dar(&mut s, ui, 5, BARCA);
    s.w.users[ui as usize].stats.user_skills[(skill::NAVEGACION - 1) as usize] = 10;
    let m = caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].pos, p);
    assert!(dice(&m, "No tenés suficientes conocimientos"), "{m:?}");
}

#[test]
fn sin_navegacion_automatica_la_costa_bloquea() {
    let mut s = Srv::nuevo("navegacion_automatica = false");
    let (r, c, ui, p, h) = marinero(&mut s, true);
    caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].pos, p);
}

#[test]
fn llegar_a_tierra_navegando_termina_la_navegacion() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, p, h) = marinero(&mut s, true);
    let cuerpo = s.w.users[ui as usize].ch.body;
    caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1);
    toggles(&mut s, c);
    // El pasaje (o un teleport) lo deja en el muelle: en tierra.
    let muelle = s.libre(1, None);
    let t = llevar_t(&mut s, ui, c, muelle);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.flags.navegando, 0);
    assert_eq!(u.ch.body, cuerpo);
    assert_eq!(u.ch.head, u.orig_char.head);
    assert_eq!(t.0, 1);
    // Y llegar al agua con la barca navega.
    let mut agua = p;
    ao_game::gamelogic::head_to_pos(h, &mut agua);
    let t = llevar_t(&mut s, ui, c, agua);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1);
    assert_eq!(s.w.users[ui as usize].ch.body, 84);
    assert_eq!(t.0, 1);
}

/// D-634: cada embarcación se ve como es, subiendo a mano o caminando, y sin nada en las manos.
#[test]
fn cada_barca_con_su_dibujo() {
    // 474 Barca, 475 Galera, 476 Galeón, 2086 Drakar, 2087 Carabela, 2088 Fragata de Guerra.
    for (opcion, cuerpos) in [("", [84, 85, 86, 630, 631, 632]), ("barcas_propias = false", [84; 6])] {
        for (oi, cuerpo) in [BARCA, 475, 476, 2086, 2087, 2088].into_iter().zip(cuerpos) {
            let mut s = Srv::nuevo(opcion);
            let (r, c, ui, p, h) = marinero(&mut s, false);
            s.w.users[ui as usize].stats.user_skills[(skill::NAVEGACION - 1) as usize] = 100;
            dar(&mut s, ui, 5, oi);
            let a_pie = s.w.users[ui as usize].ch.body;
            caminar(&mut s, &r, c, h);
            let u = &s.w.users[ui as usize];
            assert_eq!((u.flags.navegando, u.ch.body, u.ch.head), (1, cuerpo, 0), "{oi} {opcion}");
            s.llevar(ui, p);
            assert_eq!(s.w.users[ui as usize].ch.body, a_pie);
            // A mano, con el arma equipada.
            let mut agua = p;
            ao_game::gamelogic::head_to_pos(h, &mut agua);
            let u = &mut s.w.users[ui as usize];
            (u.invent.barco_obj_index, u.invent.barco_slot, u.ch.weapon_anim) = (oi, 5, 10);
            let d = s.w.obj(oi).unwrap().clone();
            s.w.do_navega(ui, &d, 5).unwrap();
            let u = &s.w.users[ui as usize];
            assert_eq!((u.flags.navegando, u.ch.body), (1, cuerpo), "{oi} {opcion}");
            assert_eq!(u.ch.weapon_anim, if opcion.is_empty() { ao_game::tcp::NINGUN_ARMA } else { 10 });
        }
    }
}

#[test]
fn sin_barco_consistente_queda_navegando_en_tierra() {
    let mut s = Srv::nuevo("barco_consistente = false");
    let (r, c, ui, _p, h) = marinero(&mut s, true);
    caminar(&mut s, &r, c, h);
    let muelle = s.libre(1, None);
    s.llevar(ui, muelle);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1, "el bug del VB6");
}

#[test]
fn desconectarse_navegando_guarda_el_cuerpo_real() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, p, h) = marinero(&mut s, true);
    let cuerpo = s.w.users[ui as usize].ch.body;
    let cabeza = s.w.users[ui as usize].orig_char.head;
    caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].flags.navegando, 1);
    // Se desconecta navegando (cerrar guarda el personaje).
    s.w.closed(c);
    s.w.close_user(ui);
    s.w.take_outbox();
    let path = s.w.paths.charfile("Marinero");
    let mut f = vb6compat::ini::ProfileFile::load(&path);
    assert_eq!(f.get("FLAGS", "Navegando"), "1");
    // El panel de personajes muestra Body/Head: el cuerpo real, no la barca.
    assert_eq!(f.get("INIT", "Body"), cuerpo.to_string());
    assert_eq!(f.get("INIT", "Head"), cabeza.to_string());
    // Un charfile del VB6 guardado navegando y en tierra: entra a pie.
    f.set("INIT", "Body", Some("84"));
    f.set("FLAGS", "Navegando", Some("1"));
    f.set("INIT", "Position", Some(&format!("{}-{}-{}", p.map, p.x, p.y)));
    f.save(&path).unwrap();
    let c2 = 50;
    s.w.accept(c2, "10.9.0.50");
    s.drain(c2);
    s.enviar(c2, &ClientPacket::ConnectAccount { user_name: "cta1".into(), user_password: "clave".into() });
    s.enviar(c2, &ClientPacket::LoginExistingChar { user_name: "Marinero".into(), cuenta: "cta1".into() });
    let ui = s.w.sock_slots[&c2];
    let u = &s.w.users[ui as usize];
    assert_eq!(u.pos, p);
    assert_eq!(u.flags.navegando, 0);
    assert_eq!(u.ch.body, cuerpo);
    assert_eq!(u.ch.head, cabeza);
    let _ = r;
}

// ------------------------------------------------------------------ D-285/D-286 montura

fn jinete(s: &mut Srv, map: i16) -> (Arc<AtomicU32>, i32, i16, WorldPos) {
    let r = reloj(s);
    let (c, ui) = s.pj(1, "Jinete", 3, 30);
    s.w.users[ui as usize].stats.user_skills[(skill::EQUITACION - 1) as usize] = 100;
    dar(s, ui, 5, MONTURA);
    s.sin_criaturas(map);
    let p = s.plaza(map, 4);
    s.llevar(ui, p);
    s.drain(c);
    (r, c, ui, p)
}

fn montar(s: &mut Srv, ui: i16) {
    let oi = s.w.users[ui as usize].invent.object[4].obj_index;
    s.w.do_equita(ui, oi, 5).unwrap();
    assert_eq!(s.w.users[ui as usize].flags.montando, 1);
}

/// Pasos aceptados de `n` pedidos cada `ms` (ida y vuelta por la plaza).
fn pasos(s: &mut Srv, r: &AtomicU32, c: i32, ui: i16, n: usize, ms: u32) -> usize {
    let mut ok = 0;
    for i in 0..n {
        r.fetch_add(ms, Ordering::SeqCst);
        let antes = s.w.users[ui as usize].pos;
        let h = if (i / 3) % 2 == 0 { EAST } else { WEST };
        s.enviar(c, &ClientPacket::Walk { heading: h });
        if s.w.users[ui as usize].pos != antes {
            ok += 1;
        }
    }
    ok
}

#[test]
fn montado_se_camina_mas_rapido_y_el_speedhack_se_frena() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, _) = jinete(&mut s, 1);
    r.fetch_add(5000, Ordering::SeqCst);
    // A pie, al ritmo del cliente (222 ms): todos.
    assert_eq!(pasos(&mut s, &r, c, ui, 60, 222), 60);
    // A pie, al ritmo de montado (185 ms, +20 %): se frena (sólo la ráfaga y el promedio).
    r.fetch_add(5000, Ordering::SeqCst);
    let a_pie = pasos(&mut s, &r, c, ui, 120, 185);
    assert!(a_pie < 120, "a pie {a_pie}");
    // Montado a 185 ms: todos (se acepta un 10 % más rápido).
    montar(&mut s, ui);
    r.fetch_add(5000, Ordering::SeqCst);
    assert_eq!(pasos(&mut s, &r, c, ui, 120, 185), 120);
    // Speedhack (100 ms) montado: sólo la ráfaga y el promedio permitido.
    r.fetch_add(5000, Ordering::SeqCst);
    let hack = pasos(&mut s, &r, c, ui, 60, 100);
    assert!(hack < 50, "speedhack {hack}");
}

/// D-657: cada nivel de montura corre lo suyo. El servidor acepta el paso del cliente y no uno un 25 % más rápido.
#[test]
fn cada_nivel_de_montura_corre_lo_suyo() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, plaza) = jinete(&mut s, 1);
    // Común, reforzada y de guerra (Corcel de Batalla).
    for (oi, velocidad) in [(MONTURA, 120), (1346, 125), (2080, 130)] {
        // Los pasos que no se aceptan lo corren del centro.
        s.llevar(ui, plaza);
        s.w.users[ui as usize].stats.elv = 50;
        dar(&mut s, ui, 5, oi);
        montar(&mut s, ui);
        assert_eq!(ao_protocol::cuerpos::velocidad(s.w.users[ui as usize].ch.body, 0), velocidad);
        let justo = (32.0 / (8.0 * 0.018) / (velocidad as f64 / 100.0)) as u32;
        r.fetch_add(5000, Ordering::SeqCst);
        assert_eq!(pasos(&mut s, &r, c, ui, 200, justo), 200, "{velocidad}");
        r.fetch_add(5000, Ordering::SeqCst);
        let rapido = pasos(&mut s, &r, c, ui, 200, justo * 8 / 10);
        assert!(rapido < 195, "{velocidad}: {rapido}");
        s.w.desmontar(ui).unwrap();
    }
}

/// D-658: los huargos son de los orcos, de cualquier clase. A quien ya tenía uno y es de otra raza se le cambia por la montura
/// del mismo precio, sin duplicar ni perder nada.
#[test]
fn los_huargos_son_de_los_orcos() {
    use ao_data::consts::{class, race};
    let mut s = Srv::nuevo("");
    let (_, c, ui, _) = jinete(&mut s, 1);
    let u = ui as usize;
    s.w.users[u].stats.elv = 50;
    let probar = |s: &mut Srv, raza: u8, clase: u8, oi: i16| {
        s.w.users[u].raza = raza as i32;
        s.w.users[u].clase = clase as i32;
        dar(s, ui, 5, oi);
        s.w.users[u].counters.timer_usar = 0;
        s.drain(c);
        s.w.use_inv_item(ui, 5).unwrap();
        let i = &s.w.users[u].invent;
        // Con las ranuras de equipo puede haber quedado en la de la montura.
        let queda: Vec<(i16, i16)> = i.object.iter().filter(|o| o.obj_index > 0 && s.w.obj(o.obj_index).unwrap().obj_type == 44).map(|o| (o.obj_index, o.amount)).collect();
        let montado = s.w.users[u].flags.montando;
        if montado == 1 {
            assert_eq!(s.w.users[u].ch.body, s.w.obj(queda[0].0).unwrap().ropaje);
            s.w.desmontar(ui).unwrap();
        }
        for o in s.w.users[u].invent.object.iter_mut().filter(|o| (1342..=1351).contains(&o.obj_index)) {
            *o = Default::default();
        }
        (queda, montado)
    };
    for clase in [class::MAGO, class::GUERRERO, class::CLERIGO] {
        assert_eq!(probar(&mut s, race::ORCO, clase, 1344), (vec![(1344, 1)], 1));
        assert_eq!(probar(&mut s, race::ORCO, clase, 1349), (vec![(1349, 1)], 1));
        // El orco también anda a caballo.
        assert_eq!(probar(&mut s, race::ORCO, clase, 1342), (vec![(1342, 1)], 1));
        assert_eq!(probar(&mut s, race::HUMANO, clase, 1344), (vec![(1342, 1)], 1));
        assert_eq!(probar(&mut s, race::ELFO, clase, 1349), (vec![(1346, 1)], 1));
        assert_eq!(probar(&mut s, race::ENANO, clase, 1344), (vec![(1343, 1)], 1));
        assert_eq!(probar(&mut s, race::GNOMO, clase, 1349), (vec![(1348, 1)], 1));
    }
    // Quien sale montado en un huargo que ya no es suyo entra arriba de la otra.
    s.w.users[u].raza = race::HUMANO as i32;
    dar(&mut s, ui, 5, 1349);
    let cuerpo = s.w.obj(1349).unwrap().ropaje;
    let x = &mut s.w.users[u];
    (x.flags.montando, x.invent.montura_obj_index, x.invent.montura_slot, x.ch.body) = (1, 1349, 5, cuerpo);
    s.w.montura_de_su_raza_al_entrar(ui).unwrap();
    let nuevo = s.w.obj(1346).unwrap().ropaje;
    let x = &s.w.users[u];
    assert_eq!((x.flags.montando, x.invent.montura_obj_index, x.invent.object[4].obj_index, x.ch.body), (1, 1346, 1346, nuevo));

    // Quien da en un comercio la montura en la que va se baja, y el que quedó guardado montado en nada, también.
    assert!(s.w.quitar_objetos(1346, 1, ui).unwrap());
    let a_pie = |s: &Srv| (s.w.users[u].flags.montando, s.w.users[u].invent.montura_slot, s.w.users[u].ch.body != nuevo);
    assert_eq!(a_pie(&s), (0, 0, true));
    let x = &mut s.w.users[u];
    (x.flags.montando, x.invent.montura_obj_index, x.invent.montura_slot, x.ch.body) = (1, 0, 5, nuevo);
    s.w.montura_de_su_raza_al_entrar(ui).unwrap();
    assert_eq!(a_pie(&s), (0, 0, true));
}

/// D-659: las que dejan los jefes no tienen precio. El establo las pagaría 0 y las revendería gratis.
#[test]
fn el_establo_no_compra_las_monturas_de_los_jefes() {
    let mut s = Srv::nuevo("");
    let (_, c, ui, _) = jinete(&mut s, 1);
    let establo = (1..=s.w.last_npc).find(|&n| s.w.npcs[n as usize].numero == 147).expect("un establo");
    for (oi, queda) in [(1351, 1), (2121, 1), (2122, 1), (2123, 1), (MONTURA, 0)] {
        dar(&mut s, ui, 5, oi);
        let f = &mut s.w.users[ui as usize].flags;
        (f.target_npc, f.comerciando) = (establo, true);
        let m = s.enviar(c, &ClientPacket::CommerceSell { slot: 5, amount: 1 });
        assert_eq!((cuantos(&s, ui, oi), dice(&m, "Eso no lo compro")), (queda, queda == 1), "{oi} {m:?}");
        s.w.users[ui as usize].invent.object[4] = Default::default();
    }
}

#[test]
fn sin_control_de_velocidad_no_se_frena() {
    let mut s = Srv::nuevo("control_velocidad = false");
    let (r, c, ui, _) = jinete(&mut s, 1);
    assert_eq!(pasos(&mut s, &r, c, ui, 30, 50), 30);
}

// ------------------------------------------------------------------ D-417 /VELOCIDAD del staff

/// Mensajes de consola y si llegó un `VelocidadStaff` (y con qué valor) a la conexión `conn`.
fn drain_extra(s: &mut Srv, conn: i32) -> (Vec<String>, Option<i16>) {
    let mut msgs = Vec::new();
    let mut vel = None;
    for i in 1..=s.w.last_user {
        s.w.flush_buffer(i);
    }
    for c in s.w.take_outbox() {
        if let NetCmd::Send(k, b) = c {
            if k != conn {
                continue;
            }
            let mut off = 0;
            while off < b.len() {
                let mut r = Reader::new(&b[off..]);
                if let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                    if let ServerPacket::ConsoleMsg { chat, .. } = p {
                        msgs.push(chat);
                    }
                    off += r.consumed();
                    continue;
                }
                let mut r = Reader::new(&b[off..]);
                match ao_protocol::PaqueteExtra::decode(&mut r) {
                    Ok(Some(ao_protocol::PaqueteExtra::VelocidadStaff { centesimas })) => vel = Some(centesimas),
                    Ok(Some(_)) => {}
                    _ => break,
                }
                off += r.consumed();
            }
        }
    }
    (msgs, vel)
}

#[test]
fn velocidad_staff_solo_para_gms() {
    use ao_data::consts::player_type;
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (cg, gm) = s.pj(1, "Staffer", 3, 30);
    let (cu, us) = s.pj(2, "Comun", 3, 30);
    s.w.users[gm as usize].flags.privilegios = player_type::CONSEJERO;
    for ui in [gm, us] {
        s.w.users[ui as usize].cliente_nuevo = true;
        s.w.users[ui as usize].cliente_nuevo_version = ao_protocol::VERSION_CLIENTE_NUEVO;
    }
    let p = s.plaza(1, 4);
    s.llevar(gm, p);
    s.llevar(us, WorldPos { y: p.y + 3, ..p });
    drain_extra(&mut s, cg);
    drain_extra(&mut s, cu);

    // Un usuario común no puede: ni para él ni para el GM.
    s.w.handle_comando_extra(us, "VELOCIDAD 3").unwrap();
    let (m, v) = drain_extra(&mut s, cu);
    assert!(dice(&m, "Comando desconocido"), "{m:?}");
    assert_eq!(v, None);
    assert_eq!(s.w.velocidad_staff(us), 100);
    s.w.handle_comando_extra(us, "VELOCIDAD Staffer 3").unwrap();
    assert_eq!(s.w.velocidad_staff(gm), 100);

    // Fuera de rango o mal escrito: no cambia.
    for malo in ["VELOCIDAD 5", "VELOCIDAD 0.1", "VELOCIDAD rapido"] {
        s.w.handle_comando_extra(gm, malo).unwrap();
        let (m, v) = drain_extra(&mut s, cg);
        assert!(dice(&m, "Velocidad incorrecta"), "{malo}: {m:?}");
        assert_eq!(v, None);
    }
    // El GM no le puede dar velocidad a un usuario común (`/MOD Comun VELOCIDAD 3`).
    s.w.handle_comando_extra(gm, "VELOCIDAD Comun 3").unwrap();
    let (m, _) = drain_extra(&mut s, cg);
    assert!(dice(&m, "miembro del staff"), "{m:?}");
    assert_eq!(s.w.velocidad_staff(us), 100);
    assert_eq!(drain_extra(&mut s, cu).1, None);

    // El GM sí: le llega el multiplicador al cliente nuevo.
    s.w.handle_comando_extra(gm, "VELOCIDAD 3").unwrap();
    let (m, v) = drain_extra(&mut s, cg);
    assert_eq!(v, Some(300), "{m:?}");
    assert_eq!(s.w.velocidad_staff(gm), 300);
    s.w.handle_comando_extra(gm, "VELOCIDAD Staffer 2,5").unwrap();
    assert_eq!(drain_extra(&mut s, cg).1, Some(250));

    // A x2,5 el cliente camina una baldosa cada ~89 ms: al GM se le aceptan todos los pasos...
    r.fetch_add(5000, Ordering::SeqCst);
    assert_eq!(pasos(&mut s, &r, cg, gm, 60, 89), 60);
    // ...y a un usuario común al mismo ritmo, no (sólo la ráfaga y el promedio).
    r.fetch_add(5000, Ordering::SeqCst);
    let comun = pasos(&mut s, &r, cu, us, 60, 89);
    assert!(comun < 40, "usuario común a x2,5: {comun}");

    // Al salir se vuelve a x1 (`CloseSocket` → `ResetUserFlags`).
    s.w.close_socket(gm, true);
    assert_eq!(s.w.users[gm as usize].flags.velocidad_staff, 0);
    assert_eq!(s.w.velocidad_staff(gm), 100);
}

/// Baldosa libre sin techo con una techada libre al lado, en el mapa `map`.
fn puerta(s: &Srv, map: i16) -> (WorldPos, i32) {
    for y in 12..=88 {
        for x in 12..=88 {
            let libre = |x, y| s.w.legal_pos(map, x, y, false, true).unwrap_or(false);
            let trig = |x, y| s.w.tile(map, x, y).unwrap().trigger;
            if !libre(x, y) || trig(x, y) >= 20 {
                continue;
            }
            for (h, dx, dy) in [(NORTH, 0, -1), (EAST, 1, 0), (SOUTH, 0, 1), (WEST, -1, 0)] {
                if libre(x + dx, y + dy) && trig(x + dx, y + dy) >= 20 {
                    return (WorldPos { map, x, y }, h as i32);
                }
            }
        }
    }
    panic!("sin casas en {map}");
}

#[test]
fn montado_bajo_techo_o_en_dungeon_se_baja() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, _) = jinete(&mut s, 1);
    let (p, h) = puerta(&s, 1);
    s.llevar(ui, p);
    montar(&mut s, ui);
    toggles(&mut s, c);
    let m = caminar(&mut s, &r, c, h);
    assert_ne!(s.w.users[ui as usize].pos, p, "no entró");
    assert_eq!(s.w.users[ui as usize].flags.montando, 0);
    assert!(dice(&m, "bajo techo"), "{m:?}");
    // A un dungeon (Zona=DUNGEON) por un teleport.
    s.llevar(ui, p);
    montar(&mut s, ui);
    toggles(&mut s, c);
    let d = s.libre(37, None);
    let t = llevar_t(&mut s, ui, c, d);
    assert_eq!(s.w.users[ui as usize].flags.montando, 0);
    assert_eq!(t.1, 1);
}

/// D-660: "recién en el 1er tile entrando al lugar tiene que bajarse". Llegar hasta la puerta, abierta, cerrada o una pared, no baja.
#[test]
fn montado_se_baja_recien_adentro() {
    let mut s = Srv::nuevo("");
    let (r, c, ui, _) = jinete(&mut s, 1);
    let (p, h) = puerta(&s, 1);
    let (dx, dy) = match h {
        x if x == NORTH as i32 => (0, -1),
        x if x == EAST as i32 => (1, 0),
        x if x == SOUTH as i32 => (0, 1),
        _ => (-1, 0),
    };
    let atras = WorldPos { map: p.map, x: p.x - dx, y: p.y - dy };
    if !s.w.legal_pos(1, atras.x, atras.y, false, true).unwrap_or(false) || s.w.tile(1, atras.x, atras.y).unwrap().trigger >= 20 {
        panic!("la puerta de prueba no tiene una baldosa libre detrás");
    }
    s.llevar(ui, atras);
    montar(&mut s, ui);
    toggles(&mut s, c);
    let m = caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].pos, p, "quedó afuera, frente a la puerta");
    assert!(s.w.users[ui as usize].flags.montando == 1 && m.is_empty(), "{m:?}");
    // Cerrada no se entra, y sigue montado aunque empuje.
    s.w.tile_mut(p.map, p.x + dx, p.y + dy).unwrap().blocked = 1;
    for _ in 0..3 {
        caminar(&mut s, &r, c, h);
    }
    assert_eq!((s.w.users[ui as usize].pos, s.w.users[ui as usize].flags.montando), (p, 1));
    s.w.tile_mut(p.map, p.x + dx, p.y + dy).unwrap().blocked = 0;
    let m = caminar(&mut s, &r, c, h);
    assert_eq!((s.w.users[ui as usize].pos != p, s.w.users[ui as usize].flags.montando), (true, 0));
    assert!(dice(&m, "bajo techo"), "{m:?}");
}

#[test]
fn sin_desmontar_automatico_sigue_montado() {
    let mut s = Srv::nuevo("desmontar_automatico = false");
    let (r, c, ui, _) = jinete(&mut s, 1);
    let (p, h) = puerta(&s, 1);
    s.llevar(ui, p);
    montar(&mut s, ui);
    caminar(&mut s, &r, c, h);
    assert_eq!(s.w.users[ui as usize].flags.montando, 1);
}

// ------------------------------------------------------------------ D-282 invasiones

fn horda_viva(s: &Srv) -> Vec<i16> {
    s.w.invasiones.invasion.as_ref().map(|i| i.horda.iter().map(|&(h, _)| h).collect()).unwrap_or_default()
}

#[test]
fn invasion_con_aviso_horda_y_victoria() {
    let mut s = Srv::nuevo("invasiones = true");
    let (c, ui) = s.pj(1, "Defensor", 3, 35);
    assert!(s.w.mapas_invadibles().contains(&59));
    assert!(!s.w.mapas_invadibles().contains(&37), "un dungeon no se invade");
    assert!(s.w.iniciar_invasion(59));
    assert!(!s.w.iniciar_invasion(184), "una sola a la vez");
    assert!(dice(&s.drain(c), "¡Una horda de orcos marcha hacia Banderbill!"));
    for _ in 0..ao_game::invasiones::INVASION_AVISO_SEG {
        s.w.pasar_segundo();
    }
    let m = s.drain(c);
    assert!(dice(&m, "invade Banderbill (mapa 59)"), "{m:?}");
    let horda = horda_viva(&s);
    let total: usize = ao_game::invasiones::HORDA.iter().map(|h| h.1).sum();
    assert_eq!(horda.len(), total);
    for &h in &horda {
        let n = &s.w.npcs[h as usize];
        assert!(n.flags.npc_active && n.pos.map == 59 && n.hostile == 1, "{}", n.name);
    }
    // El jugador mata a todos menos uno; al último lo mata otro (sin usuario).
    for &h in &horda[..horda.len() - 1] {
        s.w.npcs[h as usize].stats.min_hp = 0;
        s.w.muere_npc(h, ui);
    }
    s.w.muere_npc(*horda.last().unwrap(), 0);
    s.w.pasar_segundo();
    let m = s.drain(c);
    assert!(dice(&m, &format!("¡Banderbill resistió la invasión! El mejor defensor fue Defensor, con {} orcos.", total - 1)), "{m:?}");
    assert!(s.w.invasiones.invasion.is_none());
    // Los orcos de la horda no reaparecen.
    assert!(horda.iter().all(|&h| !s.w.npcs[h as usize].flags.npc_active));
}

#[test]
fn la_horda_se_retira_si_nadie_la_mata() {
    let mut s = Srv::nuevo("invasiones = true");
    let (c, ui) = s.pj(1, "Miron", 3, 35);
    assert!(s.w.iniciar_invasion(184));
    for _ in 0..ao_game::invasiones::INVASION_AVISO_SEG {
        s.w.pasar_segundo();
    }
    let horda = horda_viva(&s);
    assert!(!horda.is_empty());
    s.drain(c);
    let mut m = Vec::new();
    for i in 0..ao_game::invasiones::INVASION_DURA_MIN * 60 {
        s.w.users[ui as usize].counters.idle_count = 0;
        s.w.pasar_segundo();
        if i % 30 == 0 {
            m.extend(s.drain(c));
        }
    }
    m.extend(s.drain(c));
    assert!(s.w.users[ui as usize].flags.user_logged, "{m:?}");
    assert!(dice(&m, "La horda de orcos se retiró de Suramei."), "{m:?} {:?}", s.w.invasiones.invasion.as_ref().map(|i| (i.resta, i.horda.len())));
    assert!(horda.iter().all(|&h| !s.w.npcs[h as usize].flags.npc_active));
}

#[test]
fn los_guardias_pelean_contra_la_horda() {
    let mut s = Srv::nuevo("invasiones = true");
    let r = reloj(&mut s);
    let (_, ui) = s.pj(1, "Lejos", 3, 35);
    // La IA sólo corre en mapas con usuarios: un ciudadano lejos, en el mismo mapa.
    s.bando(ui, Faccion::Real);
    let (g, gp) = guardia_en_plaza(&mut s, 6);
    let lejos = (10..=90)
        .flat_map(|y| (10..=90).map(move |x| WorldPos { map: 59, x, y }))
        .filter(|p| s.w.legal_pos(59, p.x, p.y, false, true).unwrap())
        .max_by_key(|p| dist(*p, gp))
        .unwrap();
    s.llevar(ui, lejos);
    assert!(s.w.iniciar_invasion(59));
    for _ in 0..ao_game::invasiones::INVASION_AVISO_SEG {
        s.w.pasar_segundo();
    }
    // Saca la horda y pone un orco a 4 baldosas del guardia.
    for h in horda_viva(&s) {
        s.w.quitar_npc(h);
    }
    let orco = s.w.spawn_npc(522, WorldPos { x: gp.x + 4, ..gp }, false, false).unwrap();
    s.w.invasiones.invasion.as_mut().unwrap().horda = vec![(orco, 522)];
    let hp = s.w.npcs[orco as usize].stats.min_hp;
    s.simular(&r, 20_000);
    let n = &s.w.npcs[orco as usize];
    assert!(!n.flags.npc_active || n.numero != 522 || n.stats.min_hp < hp, "el guardia no lo atacó: guardia {:?} orco {:?} {} {}", s.w.npcs[g as usize].pos, n.pos, n.stats.min_hp, s.w.guardia_defensor(g));
    assert!(s.w.npcs[g as usize].flags.npc_active);
}

#[test]
fn sin_invasiones_no_hay_invasion_automatica() {
    let mut s = Srv::nuevo("invasiones = false");
    s.pj(1, "Nadie", 3, 35);
    s.w.invasiones.proxima = 2;
    for _ in 0..5 {
        s.w.pasar_segundo();
    }
    assert!(s.w.invasiones.invasion.is_none());
    // Por defecto también está apagado (D-289).
    let mut s = Srv::nuevo("");
    s.pj(1, "Otro", 3, 35);
    s.w.invasiones.proxima = 2;
    for _ in 0..5 {
        s.w.pasar_segundo();
    }
    assert!(s.w.invasiones.invasion.is_none());
    // Con la opción, cuando vence la cuenta empieza una.
    let mut s = Srv::nuevo("invasiones = true");
    s.pj(1, "Alguien", 3, 35);
    s.w.invasiones.proxima = 2;
    for _ in 0..3 {
        s.w.pasar_segundo();
    }
    assert!(s.w.invasiones.invasion.is_some());
}

/// Movement=12 (Milicia) y 11 (Caos) no existen en `TipoAI` (AI_NPC.bas:32): en el VB6 caen
/// en el `Case Else` del `Select Case Movement` y quedan quietos pegando al adyacente. Acá,
/// en una ciudad por facción, los toma la IA de defensa (D-120) por su NpcType: el Guardia de
/// la Milicia y sus variantes 177-184 defienden Suramei y se los puede matar.
#[test]
fn los_guardias_de_la_milicia_defienden_y_se_los_mata() {
    // (El NPC180 no está en NPCs.dat.)
    for numero in [138, 177, 178, 179, 181, 182, 183, 184] {
        let mut s = Srv::nuevo("");
        let r = reloj(&mut s);
        let (c, ui, g, gp) = frente_al_guardia(&mut s, numero, 184, Faccion::Caos);
        assert_eq!(s.w.npcs[g as usize].movement, 12, "NPC{numero}");
        assert!(s.w.guardia_defensor(g), "NPC{numero} no defiende Suramei");
        // Defiende: al renegado de al lado lo ataca.
        s.simular(&r, 3000);
        let u = &s.w.users[ui as usize];
        assert!(u.stats.min_hp < u.stats.max_hp, "NPC{numero} no atacó al intruso");
        // Matable: sin seguro de por medio, y aviso al mapa.
        s.w.npcs[g as usize].poder_evasion = 0;
        s.w.npcs[g as usize].stats.min_hp = 1;
        s.w.users[ui as usize].stats.user_skills[(skill::ARMAS - 1) as usize] = 100;
        s.drain(c);
        let mut m = Vec::new();
        for _ in 0..20 {
            if s.w.tile(gp.map, gp.x, gp.y).unwrap().npc_index != g {
                break;
            }
            s.w.users[ui as usize].stats.min_sta = 1000;
            s.w.users[ui as usize].stats.min_hp = 30000;
            m.extend(s.enviar(c, &ClientPacket::Attack));
            r.fetch_add(1600, Ordering::SeqCst);
        }
        assert!(dice(&m, "mató a un guardia de Suramei"), "NPC{numero}: {m:?}");
    }
}

/// D-619: al agarrar oro el chat lo dice en dorado y en negrita, con la cantidad.
#[test]
fn agarrar_oro_se_avisa_en_dorado() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Dorado", 3, 1);
    let p = s.w.users[ui as usize].pos;
    s.w.tile_mut(p.map, p.x, p.y).unwrap().obj_info = ao_game::inv::Obj { obj_index: 12, amount: 1250 };
    let antes = s.w.users[ui as usize].stats.gld;
    s.drain(c);
    s.w.get_obj(ui).unwrap();
    let m = s.drain(c);
    assert_eq!(s.w.users[ui as usize].stats.gld, antes + 1250);
    assert!(m.iter().any(|m| m == "¡Agarraste 1.250 monedas de oro!~255~215~0~1~0"), "{m:?}");
}

// ------------------------------------------------------------------ D-621 a quién ataca

const LOBO: i16 = 501;

/// Un lobo en una plaza y dos guerreros: Ana a su izquierda y Beto a su derecha, los dos pegados a él.
fn lobo_entre_dos(compat: &str) -> (Srv, Arc<AtomicU32>, i16, [i16; 2], WorldPos) {
    let mut s = Srv::nuevo(compat);
    let r = reloj(&mut s);
    let (_, ana) = s.pj(1, "Ana", 3, 30);
    let (_, beto) = s.pj(2, "Beto", 3, 30);
    let c = s.plaza(1, 4);
    s.sin_guardias(1);
    s.sin_criaturas(1);
    s.llevar(ana, WorldPos { x: c.x - 1, ..c });
    s.llevar(beto, WorldPos { x: c.x + 1, ..c });
    let ni = s.w.spawn_npc(LOBO, c, false, false).unwrap();
    for ui in [ana, beto] {
        s.w.users[ui as usize].flags.admin_perseguible = true;
    }
    (s, r, ni, [ana, beto], c)
}

/// Cuánta vida le sacó la criatura a cada uno en `ms`, sin dejar que se muera nadie.
fn dano_a(s: &mut Srv, r: &AtomicU32, quienes: [i16; 2], ms: u32) -> [i32; 2] {
    let mut total = [0; 2];
    for _ in 0..ms / 400 {
        for ui in quienes {
            let u = &mut s.w.users[ui as usize];
            u.stats.min_hp = u.stats.max_hp;
        }
        s.simular(r, 400);
        for (k, ui) in quienes.iter().enumerate() {
            let st = &s.w.users[*ui as usize].stats;
            total[k] += (st.max_hp - st.min_hp) as i32;
        }
    }
    total
}

#[test]
fn la_criatura_va_contra_el_primero_que_le_pego() {
    for primero in [0, 1] {
        let (mut s, r, ni, los_dos, c) = lobo_entre_dos("");
        let (uno, otro) = (los_dos[primero], los_dos[1 - primero]);
        s.w.npcs[ni as usize].stats.max_hp = 30_000;
        s.w.npcs[ni as usize].stats.min_hp = 30_000;
        s.w.npc_atacado(ni, uno).unwrap();
        // El segundo le pega más y después: sigue con el primero.
        let mut dano = [0; 2];
        for _ in 0..10 {
            s.w.npc_atacado(ni, otro).unwrap();
            let d = dano_a(&mut s, &r, [uno, otro], 4_000);
            dano = [dano[0] + d[0], dano[1] + d[1]];
        }
        assert!(dano[0] > 0 && dano[1] == 0, "primero {primero}: {dano:?}");
        // Se hace invisible: pasa al otro aunque el primero siga al lado, y no vuelve cuando reaparece.
        s.w.users[uno as usize].flags.invisible = 1;
        let d = dano_a(&mut s, &r, [uno, otro], 20_000);
        assert!(d[0] == 0 && d[1] > 0, "invisible: {d:?}");
        s.w.users[uno as usize].flags.invisible = 0;
        s.w.npc_atacado(ni, uno).unwrap();
        let d = dano_a(&mut s, &r, [uno, otro], 20_000);
        assert!(d[0] == 0 && d[1] > 0, "de vuelta: {d:?}");
        // El que tiene el foco se va lejos: vuelve al que queda.
        s.llevar(otro, s.libre(1, Some(WorldPos { x: 90, y: 90, ..c })));
        let d = dano_a(&mut s, &r, [uno, otro], 20_000);
        assert!(d[0] > 0 && d[1] == 0, "lejos: {d:?}");
    }
}

#[test]
fn la_criatura_que_nadie_ataco_no_cambia_de_presa() {
    let (mut s, r, ni, [ana, beto], c) = lobo_entre_dos("");
    // Ana lejos pero a la vista; Beto pegado: va contra Beto, y si Beto se aleja lo sigue a él.
    s.llevar(ana, WorldPos { x: c.x - 4, ..c });
    let d = dano_a(&mut s, &r, [ana, beto], 12_000);
    assert!(d[0] == 0 && d[1] > 0, "{d:?}");
    assert_eq!(s.w.npcs[ni as usize].target, beto as i32);
    // Si no queda nadie a la vista, vuelve a lo suyo.
    s.w.users[ana as usize].flags.invisible = 1;
    s.w.users[beto as usize].flags.invisible = 1;
    let d = dano_a(&mut s, &r, [ana, beto], 12_000);
    assert_eq!(d, [0, 0]);
    assert_eq!(s.w.npcs[ni as usize].target, 0);
}

#[test]
fn inmovilizada_le_pega_al_que_tenga_al_lado() {
    let (mut s, r, ni, [ana, beto], c) = lobo_entre_dos("");
    s.w.npc_atacado(ni, ana).unwrap();
    s.llevar(ana, WorldPos { x: c.x - 4, ..c });
    let n = &mut s.w.npcs[ni as usize];
    n.flags.inmovilizado = 1;
    n.contadores.paralisis = 30_000;
    let d = dano_a(&mut s, &r, [ana, beto], 20_000);
    assert!(d[0] == 0 && d[1] > 0, "{d:?}");
    assert_eq!(s.w.npcs[ni as usize].pos, c);
    // Se suelta: sigue yendo contra Ana, que le pegó primero.
    s.w.npcs[ni as usize].flags.inmovilizado = 0;
    let d = dano_a(&mut s, &r, [ana, beto], 20_000);
    assert!(d[0] > 0, "{d:?}");
    assert_eq!(s.w.npcs[ni as usize].target, ana as i32);
}

// ------------------------------------------------------------------ D-622 el oro de las criaturas

fn oro_en_el_piso(s: &World, map: i16) -> i64 {
    let mut total = 0;
    for y in 1..=100 {
        for x in 1..=100 {
            let o = s.tile(map, x, y).unwrap().obj_info;
            if o.obj_index == 12 {
                total += o.amount as i64;
            }
        }
    }
    total
}

#[test]
fn el_oro_de_la_criatura_va_al_bolsillo_y_se_reparte_en_el_grupo() {
    let matar = |compat: &str, grupo: bool, lejos: bool| {
        let (mut s, _, ni, [ana, beto], c) = lobo_entre_dos(compat);
        if grupo {
            let u = &mut s.w.users[ana as usize];
            u.stats.user_atributos[3] = 18;
            u.stats.user_skills[16] = 100;
            s.w.crear_party(ana).unwrap();
            s.w.users[beto as usize].flags.target_user = ana;
            s.w.solicitar_ingreso_a_party(beto).unwrap();
            s.w.handle_party_accept_member(ana, "Beto").unwrap();
            assert!(s.w.users[beto as usize].party_index > 0);
        }
        if lejos {
            s.llevar(beto, s.libre(1, Some(WorldPos { x: 90, y: 90, ..c })));
        }
        let antes = [ana, beto].map(|u| s.w.users[u as usize].stats.gld);
        let piso = oro_en_el_piso(&s.w, 1);
        s.w.npcs[ni as usize].give_gld = 1001;
        s.drain(2);
        s.w.muere_npc(ni, ana);
        let m = s.drain(2);
        let gano = [0, 1].map(|k| s.w.users[[ana, beto][k] as usize].stats.gld - antes[k]);
        (gano, oro_en_el_piso(&s.w, 1) - piso, m)
    };
    let (gano, piso, m) = matar("", false, false);
    assert_eq!((gano, piso), ([1001, 0], 0));
    assert!(dice(&m, "¡Ganaste 1.001 monedas de oro!"), "{m:?}");
    let (gano, piso, m) = matar("", true, false);
    assert_eq!((gano, piso), ([500, 500], 0));
    assert!(dice(&m, "¡Ganaste 500 monedas de oro, tu parte entre 2!"), "{m:?}");
    // El que está lejos no cobra, como con la experiencia.
    let (gano, piso, _) = matar("", true, true);
    assert_eq!((gano, piso), ([1001, 0], 0));
    // Como el VB6: al piso.
    let (gano, piso, _) = matar("oro_al_bolsillo = false", true, false);
    assert_eq!((gano, piso), ([0, 0], 1001));
}

// ------------------------------------------------------------------ D-641 cofres de pociones

const COFRE: i16 = 2089;

fn cuantos(s: &Srv, ui: i16, obj: i16) -> i32 {
    s.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index == obj).map(|o| o.amount as i32).sum()
}

#[test]
fn el_cofre_de_pociones_se_abre_segun_la_clase() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (mut menos, mut mas) = (i32::MAX, 0);
    for (k, nombre, clase, trae) in [(1, "Mago", 2, vec![37, 38]), (2, "Guerrero", 3, vec![38, 36, 39])] {
        let (c, ui) = s.pj(k, nombre, clase, 30);
        for _ in 0..60 {
            s.w.users[ui as usize].invent.object.fill(Default::default());
            s.w.users[ui as usize].invent.nro_items = 0;
            assert!(s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: COFRE, amount: 2 }));
            r.fetch_add(2_000, Ordering::SeqCst);
            s.drain(c);
            // El doble clic manda los dos, como en el VB6.
            s.enviar(c, &ClientPacket::EquipItem { item_slot: 1 });
            let m = s.enviar(c, &ClientPacket::UseItem { slot: 1 });
            assert!(dice(&m, "El cofre traía"), "{nombre}: {m:?}");
            assert_eq!(cuantos(&s, ui, COFRE), 1);
            let hay: Vec<i32> = trae.iter().map(|&o| cuantos(&s, ui, o)).collect();
            let total: i32 = hay.iter().sum();
            assert!((100..=500).contains(&total) && hay.iter().all(|&h| h > 0) && hay[0] > total / 2, "{nombre}: {hay:?}");
            assert_eq!((36..=39).map(|o| cuantos(&s, ui, o)).sum::<i32>(), total, "trae algo que no es de {nombre}");
            (menos, mas) = (menos.min(total), mas.max(total));
        }
        // Sin lugar no se gasta; con la casilla del último cofre libre, a veces alcanza.
        let lleno = |s: &mut Srv, cofres: i16, libres: usize| {
            let u = &mut s.w.users[ui as usize];
            let max = u.invent.max_slots as usize;
            for i in 0..max {
                u.invent.object[i] = Default::default();
                if i < max - libres {
                    u.invent.object[i].obj_index = 100 + i as i16;
                    u.invent.object[i].amount = 1;
                }
            }
            u.invent.object[0].obj_index = COFRE;
            u.invent.object[0].amount = cofres;
            r.fetch_add(2_000, Ordering::SeqCst);
            s.drain(c);
            let m = s.enviar(c, &ClientPacket::UseItem { slot: 1 });
            (cuantos(s, ui, COFRE), m)
        };
        let (queda, m) = lleno(&mut s, 1, 0);
        assert!(queda == 1 && dice(&m, "No tenés lugar"), "{m:?}");
        assert_eq!(lleno(&mut s, 2, trae.len() - 1).0, 2);
        assert_eq!(lleno(&mut s, 1, trae.len() - 1).0, 0);
        assert_eq!(lleno(&mut s, 2, trae.len()).0, 1);
        // Muerto no se abre.
        s.w.users[ui as usize].flags.muerto = 1;
        assert_eq!(lleno(&mut s, 2, 5).0, 2);
    }
    assert!(menos < 160 && mas > 440, "de {menos} a {mas}");
}

#[test]
fn en_grupo_cada_uno_tiene_su_cofre() {
    let caza = |grupo: bool, lejos: bool| {
        let (mut s, _, ni, [ana, beto], c) = lobo_entre_dos("");
        if grupo {
            let u = &mut s.w.users[ana as usize];
            u.stats.user_atributos[3] = 18;
            u.stats.user_skills[16] = 100;
            s.w.crear_party(ana).unwrap();
            s.w.users[beto as usize].flags.target_user = ana;
            s.w.solicitar_ingreso_a_party(beto).unwrap();
            s.w.handle_party_accept_member(ana, "Beto").unwrap();
        }
        if lejos {
            s.llevar(beto, s.libre(1, Some(WorldPos { x: 90, y: 90, ..c })));
        }
        let mut npc = s.w.npcs[ni as usize].clone();
        npc.flags.reaparece_min = 1; // sin la rebaja por diferencia de nivel
        npc.give_exp = (s.w.elu_nivel(30) as f64 / ao_game::pelea_bajos::horas_de_nivel(30) / 4.0) as i32; // la mitad de las veces
        for _ in 0..1_000 {
            s.w.npc_cofre(&npc, ana).unwrap();
            s.w.flush_buffer(ana);
            s.w.flush_buffer(beto);
            s.w.take_outbox();
        }
        [ana, beto].map(|u| cuantos(&s, u, COFRE))
    };
    let [a, b] = caza(false, false);
    assert!((420..=580).contains(&a) && b == 0, "{a} {b}");
    let [a, b] = caza(true, false);
    assert!((180..=320).contains(&a) && (180..=320).contains(&b), "{a} {b}");
    let [a, b] = caza(true, true);
    assert!((420..=580).contains(&a) && b == 0, "{a} {b}");
}

/// Llevar personajes de nivel 1 al lado no multiplica los cofres: cada uno sortea con la parte de la experiencia que cobra.
#[test]
fn llevar_uno_de_nivel_bajo_no_da_mas_cofres() {
    let (mut s, _, ni, [ana, beto], _) = lobo_entre_dos("");
    let u = &mut s.w.users[ana as usize];
    u.stats.user_atributos[3] = 18;
    u.stats.user_skills[16] = 100;
    s.w.crear_party(ana).unwrap();
    s.w.users[beto as usize].flags.target_user = ana;
    s.w.solicitar_ingreso_a_party(beto).unwrap();
    s.w.handle_party_accept_member(ana, "Beto").unwrap();
    (s.w.users[ana as usize].stats.elv, s.w.users[beto as usize].stats.elv) = (50, 1);
    let mut npc = s.w.npcs[ni as usize].clone();
    npc.flags.reaparece_min = 1;
    npc.give_exp = (s.w.elu_nivel(50) as f64 / ao_game::pelea_bajos::horas_de_nivel(50) / 4.0) as i32; // la mitad de las veces para el de 50
    for _ in 0..1_000 {
        s.w.npc_cofre(&npc, ana).unwrap();
        s.w.flush_buffer(ana);
        s.w.flush_buffer(beto);
        s.w.take_outbox();
    }
    // Sin la cuenta por nivel, al de 1 le tocaban todas las veces.
    let [a, b] = [ana, beto].map(|u| cuantos(&s, u, COFRE));
    assert!((420..=580).contains(&a) && b < 100, "{a} {b}");
}

// ------------------------------------------------------------------ D-644 las reliquias

const COFRE_RELIQUIAS: i16 = 2090;

/// Las 12 clases que pelean.
const DE_PELEA: [u8; 12] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 17, 18];

#[test]
fn el_cofre_de_reliquias_trae_un_arma_para_quien_lo_abre() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (c, ui) = s.pj(1, "Ana", 3, 30);
    let lista = s.w.obj(COFRE_RELIQUIAS).unwrap().reliquias.clone();
    assert_eq!(lista.len(), 28);
    let abrir = |s: &mut Srv, clase: u8, nivel: u8, cofres: i16| {
        let u = &mut s.w.users[ui as usize];
        (u.clase, u.stats.elv) = (clase as i32, nivel);
        u.invent.object.fill(Default::default());
        u.invent.object[0] = ao_game::user::UserObj { obj_index: COFRE_RELIQUIAS, amount: cofres, ..Default::default() };
        r.fetch_add(2_000, Ordering::SeqCst);
        s.drain(c);
        let m = s.enviar(c, &ClientPacket::UseItem { slot: 1 });
        let hay: Vec<i16> = lista.iter().copied().filter(|&o| cuantos(s, ui, o) > 0).collect();
        (cuantos(s, ui, COFRE_RELIQUIAS), hay, m)
    };
    for clase in DE_PELEA {
        let (queda, hay, m) = abrir(&mut s, clase, 29, 1);
        assert!(queda == 1 && hay.is_empty() && dice(&m, "Todavía no"), "clase {clase}: {m:?}");
        for (nivel, pide) in [(30, 30), (39, 30), (40, 40), (50, 50), (60, 50)] {
            let mut salieron = std::collections::BTreeSet::new();
            for _ in 0..40 {
                let (queda, hay, m) = abrir(&mut s, clase, nivel, 2);
                assert!(queda == 1 && hay.len() == 1, "clase {clase}, nivel {nivel}: {hay:?} {m:?}");
                salieron.insert(hay[0]);
            }
            for &oi in &salieron {
                let o = s.w.obj(oi).unwrap();
                assert!(o.min_elv == pide && s.w.clase_puede_usar_item(ui, oi) && o.potenciador.is_some(), "clase {clase}, nivel {nivel}: {}", o.name);
            }
            // Las que le pueden tocar salen todas.
            assert_eq!(salieron.into_iter().collect::<Vec<_>>(), s.w.reliquias_para(ui, &lista).unwrap(), "clase {clase}, nivel {nivel}");
        }
    }
    // Un trabajador no lo gasta, y tampoco el que no tiene lugar.
    let (queda, hay, m) = abrir(&mut s, 13, 50, 1);
    assert!(queda == 1 && hay.is_empty() && dice(&m, "para tu clase"), "{m:?}");
    let max = s.w.users[ui as usize].invent.max_slots as usize;
    let u = &mut s.w.users[ui as usize];
    u.clase = 3;
    for i in 0..max {
        u.invent.object[i] = ao_game::user::UserObj { obj_index: 100 + i as i16, amount: 1, ..Default::default() };
    }
    u.invent.object[0] = ao_game::user::UserObj { obj_index: COFRE_RELIQUIAS, amount: 2, ..Default::default() };
    r.fetch_add(2_000, Ordering::SeqCst);
    let m = s.enviar(c, &ClientPacket::UseItem { slot: 1 });
    assert!(cuantos(&s, ui, COFRE_RELIQUIAS) == 2 && dice(&m, "No tenés lugar"), "{m:?}");
    // Con una de las que le pueden tocar encima tampoco: si no, insistiría hasta que saliera ésa.
    let mias = s.w.reliquias_para(ui, &lista).unwrap();
    s.w.users[ui as usize].invent.object[1] = ao_game::user::UserObj { obj_index: mias[0], amount: 1, ..Default::default() };
    for _ in 0..12 {
        r.fetch_add(2_000, Ordering::SeqCst);
        s.enviar(c, &ClientPacket::UseItem { slot: 1 });
    }
    assert_eq!((cuantos(&s, ui, COFRE_RELIQUIAS), cuantos(&s, ui, mias[0])), (2, 1));
    // Mientras se comercia con otro no se abre: lo que trae caería en la casilla ofrecida.
    s.w.users[ui as usize].invent.object[2] = Default::default();
    s.w.users[ui as usize].com_usu.objeto = 1;
    r.fetch_add(2_000, Ordering::SeqCst);
    let m = s.enviar(c, &ClientPacket::UseItem { slot: 1 });
    assert!(cuantos(&s, ui, COFRE_RELIQUIAS) == 2 && dice(&m, "mientras comerciás"), "{m:?}");
    s.w.users[ui as usize].com_usu.objeto = 0;
    // El General compra de todo, pero esto lo pagaría 0.
    let general = (1..=s.w.last_npc).find(|&n| s.w.npcs[n as usize].numero == 80).expect("un General");
    let u = &mut s.w.users[ui as usize];
    (u.flags.target_npc, u.flags.comerciando) = (general, true);
    let m = s.enviar(c, &ClientPacket::CommerceSell { slot: 1, amount: 1 });
    assert!(cuantos(&s, ui, COFRE_RELIQUIAS) == 2 && dice(&m, "Eso no lo compro"), "{m:?}");
    // Tampoco las armas que salen de un cofre: se las daba por 1.433 de oro y las revendía a cualquiera por 4.300 (D-664).
    let oro = s.w.users[ui as usize].stats.gld;
    for oi in [mias[0], 2124, 2128, 2136] {
        s.w.users[ui as usize].invent.object[4] = ao_game::user::UserObj { obj_index: oi, amount: 1, ..Default::default() };
        let antes = cuantos(&s, ui, oi);
        let m = s.enviar(c, &ClientPacket::CommerceSell { slot: 5, amount: 1 });
        assert!(cuantos(&s, ui, oi) == antes && s.w.users[ui as usize].stats.gld == oro && dice(&m, "Eso no lo compro"), "{oi} {m:?}");
    }
    // Nadie las vende ni las tira, y no se fabrican.
    let d = &s.w.data;
    for oi in lista.iter().copied().chain([COFRE_RELIQUIAS]) {
        assert!(!s.w.npcs.iter().any(|n| n.invent.object.iter().any(|o| o.obj_index == oi)), "{oi} lo tiene un NPC");
        assert!(![&d.armas_herrero, &d.armaduras_herrero, &d.obj_carpintero, &d.obj_sastre].iter().any(|l| l.contains(&oi)), "{oi} se fabrica");
    }
}

impl Srv {
    /// Le pone en la mano una reliquia (o nada, con 0) y dice cuál quedó.
    fn empuniar(&mut self, c: i32, ui: i16, oi: i16) {
        let puesta = self.w.users[ui as usize].invent.object.iter().position(|o| o.equipped == 1);
        if let Some(i) = puesta {
            self.w.desequipar(ui, i as u8 + 1).unwrap();
        }
        self.w.users[ui as usize].invent.object.fill(Default::default());
        if oi > 0 {
            self.w.users[ui as usize].invent.object[0] = ao_game::user::UserObj { obj_index: oi, amount: 1, ..Default::default() };
            let m = self.enviar(c, &ClientPacket::EquipItem { item_slot: 1 });
            let i = &self.w.users[ui as usize].invent;
            assert!([i.weapon_eqp_obj_index, i.nudi_eqp_index].contains(&oi), "no se equipó {oi}: {m:?}");
        }
    }
}

#[test]
fn cada_potenciador_hace_lo_suyo() {
    use ao_data::objs::Potenciador as P;
    let mut s = Srv::nuevo("caza_por_clase = false");
    let _r = reloj(&mut s);
    let [(cg, gue), (cm, mago), (cc, caz)] = [(1, "Gue", 3), (2, "Mago", 2), (3, "Caza", 10)].map(|(k, n, c)| s.pj(k, n, c, 50));
    let ritmo = |s: &Srv, ui: i16| [s.w.ms_golpe(ui), s.w.ms_hechizo(ui), s.w.ms_flechas(ui)];
    // Velocidad: cada arma acelera lo suyo y nada más, y al guardarla se termina.
    for (c, ui, oi, cual) in [(cg, gue, 2094, 0), (cm, mago, 2106, 1), (cc, caz, 2103, 2)] {
        s.empuniar(c, ui, 0);
        let sin = ritmo(&s, ui);
        s.empuniar(c, ui, oi);
        let (con, (_, p)) = (ritmo(&s, ui), s.w.obj(oi).unwrap().potenciador.unwrap());
        for k in 0..3 {
            let espera = if k == cual { (sin[k] as f64 * 100.0 / (100 + p) as f64).round() as i32 } else { sin[k] };
            assert!((con[k] - espera).abs() <= 1, "{oi}, {k}: de {} a {}", sin[k], con[k]);
        }
        // Es lo que sabe el cliente.
        assert_ne!(s.w.users[ui as usize].velocidad_enviada, (1.0, 1.0, 1.0));
        s.empuniar(c, ui, 0);
        assert_eq!((ritmo(&s, ui), s.w.users[ui as usize].velocidad_enviada), (sin, (1.0, 1.0, 1.0)));
    }
    // Ahorra maná.
    let sp = s.w.data.spells.get(25).unwrap().clone();
    let sin = s.w.mana_que_gasta(mago, &sp);
    s.empuniar(cm, mago, 2107);
    let p = s.w.obj(2107).unwrap().potenciador.unwrap().1;
    assert_eq!(s.w.mana_que_gasta(mago, &sp) as i32, sin as i32 * (100 - p) / 100);
    // Cazadora: a las criaturas sí; a los jefes y a las mascotas, no.
    let ni = (1..=s.w.last_npc).find(|&i| { let n = &s.w.npcs[i as usize]; n.flags.npc_active && n.hostile == 1 && n.attackable == 1 && n.flags.reaparece_min == 0 }).unwrap();
    s.empuniar(cc, caz, 2102);
    let p = s.w.obj(2102).unwrap().potenciador.unwrap().1;
    assert!((s.w.factor_contra_criatura(caz, ni) - (100 + p) as f64 / 100.0).abs() < 1e-9);
    assert_eq!(s.w.factor_contra_criatura(caz, 0), 1.0);
    s.w.npcs[ni as usize].maestro_user = gue;
    assert_eq!(s.w.factor_contra_criatura(caz, ni), 1.0);
    (s.w.npcs[ni as usize].maestro_user, s.w.npcs[ni as usize].flags.reaparece_min) = (0, 60);
    assert_eq!(s.w.factor_contra_criatura(caz, ni), 1.0);
    s.w.npcs[ni as usize].flags.reaparece_min = 0;
    // Robo de vida: de criaturas y de jugadores, no de los jefes.
    let golpe = |s: &mut Srv, a: i16, npc: i16, victima: i16, semilla: u32| -> (i32, i32) {
        s.w.rng = vb6compat::rnd::VbRng::with_seed(semilla);
        s.w.users[a as usize].stats.min_hp = 10;
        if npc > 0 {
            let st = &mut s.w.npcs[npc as usize].stats;
            (st.max_hp, st.min_hp, st.def) = (30_000, 30_000, 100);
            s.w.user_dano_npc(a, npc).unwrap();
            (30_000 - s.w.npcs[npc as usize].stats.min_hp, s.w.users[a as usize].stats.min_hp as i32 - 10)
        } else {
            let st = &mut s.w.users[victima as usize].stats;
            (st.max_hp, st.min_hp) = (5_000, 5_000);
            s.w.user_dano_user(a, victima).unwrap();
            (5_000 - s.w.users[victima as usize].stats.min_hp as i32, s.w.users[a as usize].stats.min_hp as i32 - 10)
        }
    };
    s.empuniar(cg, gue, 2092);
    let p = s.w.obj(2092).unwrap().potenciador.unwrap().1;
    for (npc, victima) in [(ni, 0), (0, mago)] {
        let (dano, cura) = golpe(&mut s, gue, npc, victima, 7);
        assert!(dano > 20 && cura == (dano * p + 99) / 100, "le sacó {dano} y se curó {cura}");
    }
    s.w.npcs[ni as usize].flags.reaparece_min = 60;
    assert_eq!(golpe(&mut s, gue, ni, 0, 7).1, 0, "robó vida a un jefe");
    s.w.npcs[ni as usize].flags.reaparece_min = 0;
    // La puñalada cuenta como daño.
    let (ce, ase) = s.pj(4, "Ase", 4, 50);
    s.empuniar(ce, ase, 2100);
    let p = s.w.obj(2100).unwrap().potenciador.unwrap().1;
    let mut apunalo = 0;
    for semilla in 1..200 {
        for (npc, victima) in [(ni, 0), (0, mago)] {
            s.w.rng = vb6compat::rnd::VbRng::with_seed(semilla);
            s.w.users[ase as usize].stats.user_skills.fill(100);
            s.w.users[ase as usize].stats.min_hp = 10;
            s.w.users[mago as usize].stats.min_hp = 5_000;
            s.w.npcs[ni as usize].stats.min_hp = 30_000;
            s.w.do_apunalar(ase, npc, victima, 50).unwrap();
            let dano = 35_000 - s.w.npcs[ni as usize].stats.min_hp - s.w.users[mago as usize].stats.min_hp as i32;
            assert_eq!(s.w.users[ase as usize].stats.min_hp as i32 - 10, (dano * p + 99) / 100 * (dano > 0) as i32);
            apunalo += (dano > 0) as i32;
        }
    }
    assert!(apunalo > 20, "{apunalo}");
    s.w.npcs[ni as usize].flags.reaparece_min = 0;
    // Perfora: el mismo golpe, con y sin, contra 100 de defensa y contra alguien con armadura.
    s.empuniar(cg, gue, 2093);
    let puesto = s.w.data.objs.objs[2092].potenciador;
    assert!(matches!(puesto, Some((P::Perfora, _))));
    let p = puesto.unwrap().1;
    let armadura = (1..=s.w.data.objs.num()).find(|&i| { let o = s.w.obj(i).unwrap(); o.obj_type == 3 && o.sub_tipo == 0 && o.min_def == o.max_def && o.min_def >= 40 });
    if let Some(oi) = armadura {
        s.w.users[mago as usize].invent.armour_eqp_obj_index = oi;
    }
    let mut mas_a_jugadores = 0;
    for semilla in 1..60 {
        let con = [golpe(&mut s, gue, ni, 0, semilla).0, golpe(&mut s, gue, 0, mago, semilla).0];
        s.w.data.objs.objs[2092].potenciador = None;
        let sin = [golpe(&mut s, gue, ni, 0, semilla).0, golpe(&mut s, gue, 0, mago, semilla).0];
        s.w.data.objs.objs[2092].potenciador = puesto;
        assert_eq!(con[0] - sin[0], if sin[0] > 0 { p } else { con[0] }, "semilla {semilla}: {sin:?} {con:?}");
        assert!(con[1] >= sin[1]);
        mas_a_jugadores += con[1] - sin[1];
    }
    assert!(armadura.is_none() || mas_a_jugadores > 0);
}

// ------------------------------------------------------------------ D-623 el sacerdote

#[test]
fn el_sacerdote_cura_con_efecto_y_cada_diez_segundos() {
    let mut s = Srv::nuevo("");
    let r = reloj(&mut s);
    let (c, ui) = s.pj(1, "Herido", 3, 30);
    let sac = s.w.sacerdote_de(WorldPos { map: 1, x: 50, y: 50 }).unwrap();
    let p = s.libre(1, Some(sac));
    s.llevar(ui, p);
    let ni = s.w.tile(sac.map, sac.x, sac.y).unwrap().npc_index;
    let curar = |s: &mut Srv, vida: i16| {
        s.w.users[ui as usize].stats.min_hp = vida;
        s.w.accion_npc(ui, ni).unwrap();
        let fx = s.efectos(c);
        (s.w.users[ui as usize].stats.min_hp, fx)
    };
    let max = s.w.users[ui as usize].stats.max_hp;
    let (vida, (m, efectos)) = curar(&mut s, 5);
    assert_eq!(vida, max);
    assert!(dice(&m, "curado") && efectos > 0, "{m:?} {efectos}");
    // Enseguida no.
    r.fetch_add(3_000, Ordering::SeqCst);
    let (vida, (m, efectos)) = curar(&mut s, 5);
    assert_eq!((vida, efectos), (5, 0));
    assert!(dice(&m, "en 7 s."), "{m:?}");
    r.fetch_add(7_000, Ordering::SeqCst);
    assert_eq!(curar(&mut s, 5).0, max);
    // Sin heridas no gasta el turno.
    r.fetch_add(10_000, Ordering::SeqCst);
    let (_, (m, _)) = curar(&mut s, max);
    assert!(dice(&m, "ninguna herida"), "{m:?}");
    assert_eq!(curar(&mut s, 5).0, max);
}

impl Srv {
    /// Mensajes y cantidad de efectos (FX o conjuros) que recibió la conexión.
    fn efectos(&mut self, conn: i32) -> (Vec<String>, usize) {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        let (mut m, mut fx) = (Vec::new(), 0);
        for c in self.w.take_outbox() {
            let NetCmd::Send(k, b) = c else { continue };
            if k != conn {
                continue;
            }
            let mut r = Reader::new(&b);
            while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                match p {
                    ServerPacket::ConsoleMsg { chat, .. } => m.push(chat),
                    ServerPacket::CreateFX { .. } => fx += 1,
                    _ => {}
                }
            }
        }
        (m, fx)
    }
}

// ------------------------------------------------------------------ D-624 portales y P-306 misiones

#[test]
fn el_clic_en_un_portal_dice_a_donde_lleva() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viajero", 3, 5);
    // Newbie Dungeon: el portal a Nix está en 47, 74.
    let p = s.libre(37, Some(WorldPos { map: 37, x: 49, y: 72 }));
    s.llevar(ui, p);
    for y in [74, 73] {
        s.drain(c);
        s.w.look_at_tile(ui, 37, 47, y).unwrap();
        let m = s.drain(c);
        assert!(m.iter().any(|m| m == "Este portal lleva a Nix."), "{y}: {m:?}");
        assert!(!dice(&m, "Teleport"), "{m:?}");
    }
    s.w.look_at_tile(ui, 37, 47, 71).unwrap();
    assert!(!dice(&s.drain(c), "lleva"));
    // Al apuntar un golpe o un hechizo no molesta.
    s.w.look_at_tile_con(ui, 37, 47, 74, ao_game::gamelogic::Mira::Ataque).unwrap();
    assert!(!dice(&s.drain(c), "lleva a"));
}

#[test]
fn las_misiones_dicen_donde_esta_cada_uno() {
    let s = Srv::nuevo("");
    assert_eq!(s.w.donde_esta_npc(151, &[]), "Markman (Ullathorpe 53, 28)");
    assert_eq!(s.w.donde_esta_npc(151, &[20]), "Markman (Rinkel 21, 51)");
}

// ------------------------------------------------------------------ D-625 los mercaderes reponen

#[test]
fn al_mercader_no_se_le_acaba_lo_que_vende() {
    const CARPINTERO: i16 = 44;
    // La flecha no es `Crucial`: en el VB6 la casilla queda vacía. El escudo sí: vuelve a los 100 de NPCs.dat.
    const FLECHA: i16 = 480;
    const TORTUGA: i16 = 404;
    let casos = [("", FLECHA, 9999), ("", TORTUGA, 9999), ("mercaderes_reponen = false", FLECHA, 0), ("mercaderes_reponen = false", TORTUGA, 100)];
    for (compat, objeto, queda) in casos {
        let mut s = Srv::nuevo(compat);
        let ni = (1..=s.w.last_npc).find(|&i| s.w.npcs[i as usize].numero == CARPINTERO && s.w.npcs[i as usize].pos.map == 34).unwrap();
        let slot = s.w.npcs[ni as usize].invent.object.iter().position(|o| o.obj_index == objeto).unwrap();
        let hay = s.w.npcs[ni as usize].invent.object[slot].amount;
        assert!(hay > 1);
        s.w.quitar_npc_inv_item(ni, slot as u8 + 1, hay - 1).unwrap();
        assert_eq!(s.w.npcs[ni as usize].invent.object[slot].amount, 1);
        s.w.quitar_npc_inv_item(ni, slot as u8 + 1, 1).unwrap();
        let o = s.w.npcs[ni as usize].invent.object[slot];
        assert_eq!((o.amount, o.obj_index), (queda, if queda > 0 { objeto } else { 0 }), "{compat}");
        // Lo que le vendió un jugador (no está en su lista) se termina.
        let n = &mut s.w.npcs[ni as usize];
        (n.invent.object[slot].obj_index, n.invent.object[slot].amount) = (2, 3);
        s.w.quitar_npc_inv_item(ni, slot as u8 + 1, 3).unwrap();
        assert_eq!(s.w.npcs[ni as usize].invent.object[slot].amount, 0);
    }
}
