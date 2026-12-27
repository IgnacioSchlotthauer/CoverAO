//! Correcciones de `docs-migracion/AUDITORIA-3.md` (D-140..D-150) sobre los datos reales con
//! `datos-editados/` encima (como se despliega): pergaminos, sacerdotes hostiles, instrumentos
//! de bardos y druidas, clases prohibidas de V0.9, susurros a NPC, hechizos de V0.9,
//! resistencia mágica, yunques y fraguas, vendedores de caballos y errores de `NPCs.dat`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::maps::WorldPos;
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
            std::env::temp_dir().join(format!("coverao-auditoria3-datos-{}", std::process::id()));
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

/// Todas las opciones de esta auditoría apagadas (comportamiento del VB6).
const VB6: &str = "sacerdotes_no_hostiles = false\ninstrumentos_v09 = false\nclases_prohibidas_v09 = false\nsusurro_sin_destino = false\nhechizos_v09 = false\nresistencia_magica = false\n";

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save =
            std::env::temp_dir().join(format!("coverao-auditoria3-{}-{n}", std::process::id()));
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

    /// Personaje nuevo de clase `clase` y nivel 30 en la conexión `2 * k`.
    fn pj(&mut self, k: i32, nombre: &str, clase: u8) -> (i32, i16) {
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
        while self.w.users[ui as usize].stats.elv < 30 {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.min_sta = u.stats.max_sta;
        u.stats.user_skills[(ao_data::consts::skill::MAGIA - 1) as usize] = 100;
        u.flags.modo_combate = true;
        self.drain(c2);
        (c2, ui)
    }

    /// Lugar libre de `map` cerca de `cerca`.
    fn libre(&self, map: i16, cerca: (i16, i16), salvo: &[(i16, i16)]) -> WorldPos {
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if salvo.contains(&(x, y)) {
                    continue;
                }
                if self.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    let d = (x - cerca.0).abs() + (y - cerca.1).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin lugar libre").1
    }

    fn llevar(&mut self, ui: i16, p: WorldPos) {
        self.w
            .warp_user_char(ui, p.map, p.x, p.y, false)
            .unwrap_or_else(|e| {
                panic!(
                    "warp {ui} a {p:?} desde {:?}: {e:?}",
                    self.w.users[ui as usize].pos
                )
            });
        self.w.take_outbox();
        assert_eq!(self.w.users[ui as usize].pos, p);
    }

    /// Un 3×3 libre (para hechizos de área) cerca de `cerca`; devuelve el centro.
    fn cuadro_libre(&self, map: i16, cerca: (i16, i16)) -> WorldPos {
        let mut mejor = None;
        for y in 12..=88 {
            for x in 12..=88 {
                let ok = (-1..=1).all(|dy| {
                    (-1..=1).all(|dx| {
                        self.w
                            .legal_pos(map, x + dx, y + dy, false, true)
                            .unwrap_or(false)
                    })
                });
                if ok {
                    let d = (x - cerca.0).abs() + (y - cerca.1).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map, x, y }));
                    }
                }
            }
        }
        mejor.expect("sin 3x3 libre").1
    }

    /// Le enseña `hechizo` en el slot 1 y lo deja seleccionado.
    fn con_hechizo(&mut self, ui: i16, hechizo: i16) {
        let u = &mut self.w.users[ui as usize];
        u.stats.user_hechizos[0] = hechizo;
        u.flags.hechizo = 1;
    }

    fn lanzar_a_usuario(&mut self, conn: i32, ui: i16, tu: i16) -> Vec<String> {
        {
            let f = &mut self.w.users[ui as usize].flags;
            f.target_user = tu;
            f.target_npc = 0;
        }
        self.w.lanzar_hechizo(1, ui).unwrap();
        self.drain(conn)
    }

    fn lanzar_a_npc(&mut self, conn: i32, ui: i16, ni: i16) -> Vec<String> {
        {
            let f = &mut self.w.users[ui as usize].flags;
            f.target_user = 0;
            f.target_npc = ni;
        }
        self.w.lanzar_hechizo(1, ui).unwrap();
        self.drain(conn)
    }
}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}

use ao_data::consts::class;

// ------------------------------------------------------------------ D-140 pergaminos

/// Sin acentos, en minúsculas, sin lo que va entre paréntesis.
fn normal(s: &str) -> String {
    let s = s.split('(').next().unwrap_or("").trim().to_lowercase();
    s.chars()
        .map(|c| match c {
            'á' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' => 'u',
            'ô' => 'o',
            'û' => 'u',
            'â' => 'a',
            _ => c,
        })
        .filter(|c| c.is_alphanumeric() || *c == ' ')
        .collect()
}

#[test]
fn cada_pergamino_ensena_el_hechizo_de_su_nombre() {
    let s = Srv::nuevo("");
    let d = &s.w.data;
    let mut cruzados = Vec::new();
    for i in 1..=d.objs.num() as i32 {
        let o = d.objs.get(i).unwrap();
        if o.obj_type != ao_data::consts::obj_type::OT_PERGAMINOS || o.name.is_empty() {
            continue;
        }
        let h = d.spells.get(o.hechizo_index as i32).unwrap();
        let (a, b) = (normal(&o.name), normal(&h.nombre));
        // Mismo nombre salvo "el/al" ("Intimidar el Espíritu" / "Intimidar al espíritu"),
        // "Leomund"/"Leomundo" y la
        // "Adivinación" de los magos, que es el hechizo "Remover Invisibilidad" (detecta
        // invisibles: es el mismo concepto).
        let parecido = a == b
            || a.replace(" el ", " al ") == b
            || b.starts_with(&a)
            || (i == 1282 && b == "remover invisibilidad");
        if !parecido {
            cruzados.push(format!(
                "{i} {} -> {} {}",
                o.name, o.hechizo_index, h.nombre
            ));
        }
        // Ningún pergamino enseña un hechizo de 10.000 de daño.
        assert!(h.max_h_p < 5000, "{} enseña {}", o.name, h.nombre);
    }
    assert!(cruzados.is_empty(), "{cruzados:#?}");
    let ceguera = d.spells.get(30).unwrap();
    assert_eq!(ceguera.nombre, "Ceguera");
    assert_eq!((ceguera.tipo, ceguera.ceguera, ceguera.sube_h_p), (2, 1, 0));
    let estupidez = d.spells.get(31).unwrap();
    assert_eq!(estupidez.nombre, "Estupidez");
    assert_eq!(
        (estupidez.tipo, estupidez.estupidez, estupidez.sube_h_p),
        (2, 1, 0)
    );
}

#[test]
fn el_pergamino_ceguera_deja_ciego_y_no_mata() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Ciegador", class::MAGO);
    let (_c2, b) = s.pj(2, "Victima", class::GUERRERO);
    // Fuera de la ciudad (mapa sin seguro) para poder atacar.
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
    s.llevar(b, q);
    // De bandos distintos (ciudadano contra republicano) para poder atacarlo.
    let f = &mut s.w.users[b as usize].faccion;
    f.ciudadano = 0;
    f.republicano = 1;
    s.con_hechizo(a, 30);
    let hp = s.w.users[b as usize].stats.min_hp;
    let v = s.lanzar_a_usuario(c1, a, b);
    let t = &s.w.users[b as usize];
    assert_eq!(t.stats.min_hp, hp, "{v:?}");
    assert_eq!(t.flags.ceguera, 1, "{v:?}");
}

// ------------------------------------------------------------------ D-141 sacerdotes hostiles

#[test]
fn curar_con_un_demonio_seleccionado_no_cura() {
    for (compat, cura) in [("", false), (VB6, true)] {
        let mut s = Srv::nuevo(compat);
        let (c1, a) = s.pj(1, "Herido", class::GUERRERO);
        let p = s.libre(5, (50, 50), &[]);
        s.llevar(a, p);
        let q = s.libre(5, (p.x + 3, p.y), &[(p.x, p.y)]);
        let demonio = s.w.spawn_npc(543, q, false, false).unwrap();
        assert_eq!(s.w.npcs[demonio as usize].npc_type, 0, "datos: NpcType=0");
        // Con los datos ya corregidos se prueba la defensa del servidor: el NPC hostil con el
        // tipo de resucitador newbie del VB6.
        s.w.npcs[demonio as usize].npc_type = 9;
        s.w.users[a as usize].stats.min_hp = 10;
        s.w.users[a as usize].flags.target_npc = demonio;
        s.enviar(c1, &ClientPacket::Heal);
        let hp = s.w.users[a as usize].stats.min_hp;
        assert_eq!(
            hp == s.w.users[a as usize].stats.max_hp,
            cura,
            "compat {compat:?}"
        );
    }
}

// ------------------------------------------------------------------ D-142 bardos y druidas

#[test]
fn bardos_y_druidas_resucitan_sin_instrumento() {
    for (compat, clase, revive) in [
        ("", class::BARDO, true),
        ("", class::DRUIDA, true),
        (VB6, class::BARDO, false),
    ] {
        let mut s = Srv::nuevo(compat);
        let (c1, a) = s.pj(1, "Juglar", clase);
        let (_c2, b) = s.pj(2, "Muertito", class::GUERRERO);
        let p = s.libre(5, (50, 50), &[]);
        s.llevar(a, p);
        let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
        s.llevar(b, q);
        s.w.user_die(b);
        s.w.users[b as usize].flags.seguro_resu = false;
        s.drain(c1);
        assert_eq!(s.w.users[b as usize].flags.muerto, 1);
        s.con_hechizo(a, 11);
        let v = s.lanzar_a_usuario(c1, a, b);
        assert_eq!(
            s.w.users[b as usize].flags.resucitando, revive,
            "compat {compat:?} clase {clase}: {v:?}"
        );
        assert_eq!(
            dice(&v, "Necesitas un instrumento mágico"),
            !revive,
            "compat {compat:?}: {v:?}"
        );
    }
}

#[test]
fn el_laud_de_v09_equipado_da_el_bonus() {
    let mut s = Srv::nuevo("");
    let (_c1, a) = s.pj(1, "Laudista", class::BARDO);
    assert!(!s.w.tiene_laud_magico(a));
    assert!(s.w.meter_item_en_inventario(
        a,
        ao_game::inv::Obj {
            obj_index: 469,
            amount: 1
        }
    ));
    // D-342: en el inventario no alcanza; hay que equiparlo en el lugar del anillo.
    assert!(!s.w.tiene_laud_magico(a));
    let slot = (1..=25u8)
        .find(|&i| s.w.users[a as usize].invent.object[(i - 1) as usize].obj_index == 469)
        .unwrap();
    s.w.equipar_inv_item(a, slot);
    assert!(s.w.tiene_laud_magico(a));
    assert!(!s.w.tiene_flauta_magica(a));
}

// ------------------------------------------------------------------ D-143 clases de V0.9

#[test]
fn mercenarios_y_gladiadores_respetan_las_clases_prohibidas() {
    for (compat, prohibido) in [("", true), (VB6, false)] {
        let s = &mut Srv::nuevo(compat);
        let (_c1, merc) = s.pj(1, "Merce", class::MERCENARIO);
        let (_c2, glad) = s.pj(2, "Glad", class::GLADIADOR);
        // Báculo del Deseo: CPn=DRAKKAR (la Túnica de Absorción Mágica RM +5, que se usaba
        // antes, lleva desde D-370 los nombres de `LISTA_CLASES`).
        assert_eq!(
            !s.w.clase_puede_usar_item(merc, 710),
            prohibido,
            "{compat:?}"
        );
        // Gorro Mágico (RM +10): CP11=CAZARECOMPENSAS.
        assert_eq!(
            !s.w.clase_puede_usar_item(glad, 992),
            prohibido,
            "{compat:?}"
        );
        // Un mago sí puede el báculo.
        let (_c3, mago) = s.pj(3, "Magito", class::MAGO);
        assert!(s.w.clase_puede_usar_item(mago, 710));
    }
}

#[test]
fn los_pergaminos_de_clase_son_solo_para_su_clase() {
    let mut s = Srv::nuevo("");
    let (c1, mago) = s.pj(1, "NoClerigo", class::MAGO);
    // "Sanar (Clérigos)" (566, CP=CLERIGO).
    assert!(s.w.meter_item_en_inventario(
        mago,
        ao_game::inv::Obj {
            obj_index: 566,
            amount: 1
        }
    ));
    let slot = (1..=25u8)
        .find(|&i| s.w.users[mago as usize].invent.object[i as usize - 1].obj_index == 566)
        .unwrap();
    s.w.users[mago as usize].counters.timer_usar = 0;
    s.w.use_inv_item(mago, slot).unwrap();
    let v = s.drain(c1);
    assert!(dice(&v, "Tu clase no puede aprender"), "{v:?}");
    assert!(!s.w.users[mago as usize].stats.user_hechizos.contains(&32));
}

// ------------------------------------------------------------------ D-144 susurro a un NPC

#[test]
fn susurrar_a_un_npc_no_desconecta() {
    for (compat, corta) in [("", false), (VB6, true)] {
        let mut s = Srv::nuevo(compat);
        let (c1, a) = s.pj(1, "Susurrador", class::GUERRERO);
        let p = s.libre(5, (50, 50), &[]);
        s.llevar(a, p);
        let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
        let ni = s.w.spawn_npc(502, q, false, false).unwrap();
        let ci = s.w.npcs[ni as usize].ch.char_index;
        let v = s.enviar(
            c1,
            &ClientPacket::Whisper {
                target_char_index: ci,
                chat: "hola".into(),
            },
        );
        assert_eq!(s.cerradas.contains(&c1), corta, "compat {compat:?}: {v:?}");
        if !corta {
            assert!(dice(&v, "Usuario inexistente."), "{v:?}");
        }
    }
}

// ------------------------------------------------------------------ D-145 hechizos de V0.9

#[test]
fn tormenta_de_fuego_pega_en_area() {
    for (compat, area) in [("", true), (VB6, false)] {
        let mut s = Srv::nuevo(compat);
        let (c1, a) = s.pj(1, "Piromano", class::MAGO);
        let c = s.cuadro_libre(5, (50, 50));
        let lejos = s.libre(5, (c.x, c.y + 5), &[]);
        s.llevar(a, lejos);
        let mut zombies = Vec::new();
        for (dx, dy) in [(0, 0), (1, 0), (-1, 1)] {
            let p = WorldPos {
                map: 5,
                x: c.x + dx,
                y: c.y + dy,
            };
            let ni = s.w.spawn_npc(502, p, false, false).unwrap();
            s.w.npcs[ni as usize].movement = 1; // quieto
            zombies.push(ni);
        }
        s.con_hechizo(a, 15);
        let man = s.w.users[a as usize].stats.min_man;
        let v = s.lanzar_a_npc(c1, a, zombies[0]);
        let heridos = zombies
            .iter()
            .filter(|&&z| {
                let n = &s.w.npcs[z as usize];
                !n.flags.npc_active || n.stats.min_hp < n.stats.max_hp
            })
            .count();
        assert_eq!(
            heridos,
            if area { 3 } else { 1 },
            "compat {compat:?}: {v:?}"
        );
        // Cobra el maná una sola vez.
        assert_eq!(
            s.w.users[a as usize].stats.min_man,
            man - s.w.data.spells.get(15).unwrap().mana_requerido
        );
    }
}

#[test]
fn circulo_curativo_cura_a_los_de_alrededor_y_sanar_quita_estados() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Druidita", class::DRUIDA);
    let (_c2, b) = s.pj(2, "Heridouno", class::GUERRERO);
    let (_c3, c) = s.pj(3, "Heridodos", class::GUERRERO);
    let centro = s.cuadro_libre(5, (50, 50));
    s.llevar(b, centro);
    s.llevar(
        c,
        WorldPos {
            x: centro.x + 1,
            ..centro
        },
    );
    let lejos = s.libre(
        5,
        (centro.x, centro.y + 4),
        &[(centro.x, centro.y), (centro.x + 1, centro.y)],
    );
    s.llevar(a, lejos);
    for t in [b, c] {
        s.w.users[t as usize].stats.min_hp = 1;
    }
    s.con_hechizo(a, 75);
    let v = s.lanzar_a_usuario(c1, a, b);
    for t in [b, c] {
        assert!(s.w.users[t as usize].stats.min_hp > 1, "{v:?}");
    }
    // Sanar (32): además de curar quita la ceguera y el veneno.
    s.w.users[b as usize].flags.ceguera = 1;
    s.w.users[b as usize].flags.envenenado = 1;
    s.con_hechizo(a, 32);
    let v = s.lanzar_a_usuario(c1, a, b);
    let f = &s.w.users[b as usize].flags;
    assert_eq!((f.ceguera, f.envenenado), (0, 0), "{v:?}");
}

#[test]
fn metamorfosis_cambia_el_cuerpo_y_vuelve() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Lobito", class::DRUIDA);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    let antes = s.w.users[a as usize].ch;
    s.con_hechizo(a, 40); // Metamorfosis: Lobo (Body=10), sin objetivo: sobre uno mismo
    let v = s.lanzar_a_usuario(c1, a, 0);
    assert_eq!(s.w.users[a as usize].ch.body, 10, "{v:?}");
    assert_eq!(s.w.users[a as usize].flags.metamorfosis, 1);
    // No puede cambiar el equipo transformado.
    assert!(s.w.bloquea_por_metamorfosis(a));
    // Se guarda con el cuerpo de verdad.
    let tope = s.w.data.server_ini.intervalos.intervalo_invisible as i32 * 2;
    for _ in 0..=tope {
        s.w.efecto_metamorfosis(a);
    }
    let u = &s.w.users[a as usize];
    assert_eq!(u.flags.metamorfosis, 0);
    assert_eq!((u.ch.body, u.ch.head), (antes.body, antes.head));
}

#[test]
fn desencantar_quita_la_ceguera_y_la_metamorfosis() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Desencantador", class::DRUIDA);
    let (_c2, b) = s.pj(2, "Encantado", class::DRUIDA);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
    s.llevar(b, q);
    let cuerpo = s.w.users[b as usize].ch.body;
    s.con_hechizo(b, 49); // murciélago
    s.w.lanzar_hechizo(1, b).unwrap();
    assert_eq!(s.w.users[b as usize].flags.metamorfosis, 1);
    s.w.users[b as usize].flags.ceguera = 1;
    s.con_hechizo(a, 22);
    let v = s.lanzar_a_usuario(c1, a, b);
    let u = &s.w.users[b as usize];
    assert_eq!((u.flags.ceguera, u.flags.metamorfosis), (0, 0), "{v:?}");
    assert_eq!(u.ch.body, cuerpo);
}

#[test]
fn resurreccion_revive_con_mana_y_energia() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Clerigazo", class::CLERIGO);
    let (_c2, b) = s.pj(2, "Revivido", class::MAGO);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
    s.llevar(b, q);
    s.w.users[b as usize].stats.max_man = 900;
    s.w.user_die(b);
    s.w.users[b as usize].flags.seguro_resu = false;
    s.con_hechizo(a, 54);
    let v = s.lanzar_a_usuario(c1, a, b);
    let t = &s.w.users[b as usize];
    assert!(t.flags.resucitando, "{v:?}");
    assert_eq!(t.stats.min_man, 900);
    assert!(t.flags.resucitar_completo);
}

// ------------------------------------------------------------------ D-146 resistencia mágica

#[test]
fn la_resistencia_magica_de_los_objetos_resta_dano() {
    for (compat, esperado) in [("", 90), (VB6, 100)] {
        let mut s = Srv::nuevo(compat);
        let (_c1, a) = s.pj(1, "Resistente", class::MAGO);
        // Gorro Mágico (RM +10) como casco.
        s.w.users[a as usize].invent.casco_eqp_obj_index = 992;
        assert_eq!(
            s.w.reducir_dano_magico(a, 100).unwrap(),
            esperado,
            "{compat:?}"
        );
        if compat.is_empty() {
            // Con 99 de Resistencia Mágica, 25 % menos (redondeado para abajo).
            s.w.users[a as usize].stats.user_skills
                [(ao_data::consts::skill::RESISTENCIA - 1) as usize] = 99;
            assert_eq!(s.w.reducir_dano_magico(a, 100).unwrap(), 90 - 22);
        }
    }
}

// ------------------------------------------------------------------ D-147/D-148 mapas

#[test]
fn yunques_fraguas_y_vendedores_de_caballos() {
    let s = Srv::nuevo("");
    for map in [20i16, 151, 770] {
        let mut hay = (false, false);
        for y in 1..=100 {
            for x in 1..=100 {
                let o = s.w.tile(map, x, y).unwrap().obj_info.obj_index;
                if o > 0 {
                    let t = s.w.data.objs.get(o as i32).unwrap().obj_type;
                    hay.0 |= t == ao_data::consts::obj_type::OT_YUNQUE;
                    hay.1 |= t == ao_data::consts::obj_type::OT_FRAGUA;
                }
            }
        }
        assert_eq!(hay, (true, true), "mapa {map}");
    }
    let mut con_caballos: Vec<i16> = (1..s.w.npcs.len())
        .map(|i| &s.w.npcs[i])
        .filter(|n| n.flags.npc_active && n.numero == 147)
        .map(|n| n.pos.map)
        .collect();
    con_caballos.sort();
    // Vendedor de caballos en todas las ciudades principales (REFERENCIA-EXPANSIONES.md); el de Lindos
    // pasó de la abadía (63) al establo de la ciudad (D-539).
    assert_eq!(con_caballos, vec![1, 20, 34, 59, 62, 112, 151, 180, 184, 194, 218]);
}

// ------------------------------------------------------------------ D-149 NPCs.dat

#[test]
fn npcs_dat_sin_hechizos_ni_objetos_inexistentes() {
    let s = Srv::nuevo("");
    let p = datos_combinados().join("Dat/NPCs.dat");
    let ini = vb6compat::ini::IniReader::load(&p).unwrap();
    let nh = s.w.data.spells.spells.len() as i32;
    let no = s.w.data.objs.num() as i32;
    let num = |k: &str| -> i32 {
        let d: String = k
            .trim()
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        d.parse().unwrap_or(0)
    };
    for n in [612, 597, 42, 114, 80, 9] {
        let sec = format!("NPC{n}");
        let lanza = num(&ini.get_value(&sec, "LanzaSpells"));
        for i in 1..=lanza {
            let sp = num(&ini.get_value(&sec, &format!("Sp{i}")));
            assert!(sp >= 1 && sp <= nh, "NPC{n} Sp{i}={sp}");
            assert!(!s.w.data.spells.get(sp).unwrap().nombre.is_empty());
        }
        let items = num(&ini.get_value(&sec, "NROITEMS"));
        for i in 1..=items {
            let o = num(&ini.get_value(&sec, &format!("Obj{i}")));
            assert!(o >= 1 && o <= no, "NPC{n} Obj{i}={o}");
        }
        assert!(
            ini.get_value(&sec, &format!("Obj{}", items + 1)).is_empty(),
            "NPC{n}"
        );
    }
    // El carcelero no es guardia del Caos ni promete /CUANTO.
    assert_eq!(num(&ini.get_value("NPC114", "NpcType")), 0);
    assert!(!ini.get_value("NPC114", "Desc").contains("/CUANTO"));
    // El vendedor general no vende el "Mapa" ni el "Anillo de las Penumbras".
    for i in 1..=num(&ini.get_value("NPC80", "NROITEMS")) {
        let o = num(&ini.get_value("NPC80", &format!("Obj{i}")));
        assert!(![650, 1330].contains(&o));
    }
    // El granjero vende frutas, no la Espada Larga (obj 2).
    assert_eq!(num(&ini.get_value("NPC9", "Obj2")), 22);
}
