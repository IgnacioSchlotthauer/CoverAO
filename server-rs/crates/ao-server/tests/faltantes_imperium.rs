//! Faltantes de `docs-migracion/REFERENCIA-IMPERIUM.md` §6 cerrados en D-260 en adelante, sobre
//! los datos reales con `datos-editados/` encima (como se despliega).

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
            std::env::temp_dir().join(format!("coverao-faltantes-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-faltantes-{}-{n}", std::process::id()));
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
}

fn dice(v: &[String], texto: &str) -> bool {
    v.iter().any(|m| m.contains(texto))
}

use ao_data::consts::class;

/// Dos personajes de nivel 30 juntos fuera de la ciudad (mapa 5): `a` ciudadano imperial y
/// `b` republicano herido.
fn dos_bandos(s: &mut Srv) -> ((i32, i16), (i32, i16)) {
    let (c1, a) = s.pj(1, "Sanador", class::CLERIGO);
    let (c2, b) = s.pj(2, "Herido", class::GUERRERO);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    let q = s.libre(5, (p.x + 2, p.y), &[(p.x, p.y)]);
    s.llevar(b, q);
    {
        let f = &mut s.w.users[a as usize].faccion;
        f.ciudadano = 1;
        f.republicano = 0;
        f.renegado = 0;
    }
    {
        let f = &mut s.w.users[b as usize].faccion;
        f.ciudadano = 0;
        f.republicano = 1;
        f.renegado = 0;
    }
    s.w.users[b as usize].stats.min_hp = 10;
    ((c1, a), (c2, b))
}

// ------------------------------------------------------------- D-260 #6 PuedeAyudar

#[test]
fn no_se_ayuda_a_otro_bando() {
    let mut s = Srv::nuevo("");
    let ((c1, a), (_c2, b)) = dos_bandos(&mut s);
    s.con_hechizo(a, 5); // Curar heridas graves
    let v = s.lanzar_a_usuario(c1, a, b);
    assert!(dice(&v, "No podés ayudar a alguien de otro bando."), "{v:?}");
    assert_eq!(s.w.users[b as usize].stats.min_hp, 10);

    // Del mismo bando sí.
    s.w.users[b as usize].faccion.republicano = 0;
    s.w.users[b as usize].faccion.armada_real = 1;
    let v = s.lanzar_a_usuario(c1, a, b);
    assert!(s.w.users[b as usize].stats.min_hp > 10, "{v:?}");
}

#[test]
fn el_renegado_ayuda_a_cualquiera() {
    let mut s = Srv::nuevo("");
    let ((c1, a), (_c2, b)) = dos_bandos(&mut s);
    {
        let f = &mut s.w.users[a as usize].faccion;
        f.ciudadano = 0;
        f.renegado = 1;
    }
    s.con_hechizo(a, 5);
    let v = s.lanzar_a_usuario(c1, a, b);
    assert!(!dice(&v, "otro bando"), "{v:?}");
    assert!(s.w.users[b as usize].stats.min_hp > 10, "{v:?}");
}

#[test]
fn ayuda_por_bando_apagado() {
    let mut s = Srv::nuevo("ayuda_por_bando = false");
    let ((c1, a), (_c2, b)) = dos_bandos(&mut s);
    s.con_hechizo(a, 5);
    let v = s.lanzar_a_usuario(c1, a, b);
    assert!(!dice(&v, "otro bando"), "{v:?}");
    assert!(s.w.users[b as usize].stats.min_hp > 10, "{v:?}");
}

// ------------------------------------------------- D-261/D-262 hechizos 82, 83 y 6 (fila 15)

/// Un NPC cualquiera del mundo que pega exactamente `golpe`.
fn npc_que_pega(s: &mut Srv, golpe: i16) -> i16 {
    let ni = (1..=s.w.last_npc)
        .find(|&i| s.w.npcs[i as usize].flags.npc_active)
        .expect("sin NPC");
    let st = &mut s.w.npcs[ni as usize].stats;
    st.min_hit = golpe;
    st.max_hit = golpe;
    ni
}

/// Sin armadura, casco ni escudo, y con la vida llena.
fn desnudo(s: &mut Srv, ui: i16) {
    let u = &mut s.w.users[ui as usize];
    u.invent.armour_eqp_obj_index = 0;
    u.invent.casco_eqp_obj_index = 0;
    u.invent.escudo_eqp_obj_index = 0;
    u.stats.min_hp = u.stats.max_hp;
}

#[test]
fn cobijo_de_leomundo_da_defensa_temporal() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Bardito", class::BARDO);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    s.con_hechizo(a, 83);
    let v = s.lanzar_a_usuario(c1, a, a);
    assert!(dice(&v, "Tu defensa aumentó en 40."), "{v:?}");
    assert_eq!(s.w.users[a as usize].flags.def_hechizo, 40);

    desnudo(&mut s, a);
    let ni = npc_que_pega(&mut s, 100);
    let hp = s.w.users[a as usize].stats.min_hp;
    s.w.npc_dano(ni, a).unwrap();
    assert_eq!(hp - s.w.users[a as usize].stats.min_hp, 60);

    // Se termina.
    for _ in 0..1200 {
        s.w.duracion_pociones(a);
    }
    assert_eq!(s.w.users[a as usize].flags.def_hechizo, 0);
    let hp = s.w.users[a as usize].stats.min_hp;
    s.w.npc_dano(ni, a).unwrap();
    assert_eq!(hp - s.w.users[a as usize].stats.min_hp, 100);
}

#[test]
fn intimidar_baja_la_defensa_del_enemigo() {
    let mut s = Srv::nuevo("");
    let ((c1, a), (c2, b)) = dos_bandos(&mut s);
    s.w.users[a as usize].clase = class::BARDO.into();
    s.con_hechizo(a, 82);
    s.lanzar_a_usuario(c1, a, b);
    let v = s.drain(c2);
    assert_eq!(s.w.users[b as usize].flags.def_hechizo, -20, "{v:?}");
    desnudo(&mut s, b);
    let ni = npc_que_pega(&mut s, 50);
    let hp = s.w.users[b as usize].stats.min_hp;
    s.w.npc_dano(ni, b).unwrap();
    assert_eq!(hp - s.w.users[b as usize].stats.min_hp, 70);
}

#[test]
fn hechizo_defensa_apagado() {
    let mut s = Srv::nuevo("hechizo_defensa = false");
    let (c1, a) = s.pj(1, "Bardito", class::BARDO);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    s.con_hechizo(a, 83);
    let v = s.lanzar_a_usuario(c1, a, a);
    assert!(!dice(&v, "Tu defensa"), "{v:?}");
    assert_eq!(s.w.users[a as usize].flags.def_hechizo, 0);
}

#[test]
fn nombres_de_hechizos_y_pergaminos_de_v09() {
    let s = Srv::nuevo("");
    let d = &s.w.data;
    assert_eq!(d.spells.get(6).unwrap().nombre, "Saeta ígnea");
    assert_eq!(d.objs.get(197).unwrap().name, "Saeta Ígnea");
    assert_eq!(d.objs.get(1121).unwrap().name, "Intimidar al Espíritu (Bardos)");
    assert_eq!(d.objs.get(1282).unwrap().name, "Remover Invisibilidad (Mago)");
    for (o, h) in [(197, 6), (1121, 82), (1282, 99)] {
        let a = d.objs.get(o).unwrap().name.split('(').next().unwrap().trim().to_lowercase();
        let b = d.spells.get(h).unwrap().nombre.to_lowercase();
        assert_eq!(a, b, "pergamino {o}");
        assert_eq!(i32::from(d.objs.get(o).unwrap().hechizo_index), h);
    }
    // D-647: los dos que muestran a los invisibles no dicen que les quitan la invisibilidad.
    for h in (1..=d.spells.spells.len() as i32).filter_map(|i| d.spells.get(i).ok()).filter(|h| h.remueve_invisibilidad_parcial == 1) {
        let t = format!("{} {}", h.desc, h.hechizero_msg).to_lowercase();
        assert!(!t.contains("quita") && !t.contains("removido"), "{}: {t}", h.nombre);
    }
    let h82 = d.spells.get(82).unwrap();
    assert_eq!((h82.sube_tipo, h82.min_def, h82.max_def), (1, -20, -20));
    let h83 = d.spells.get(83).unwrap();
    assert_eq!((h83.sube_tipo, h83.min_def, h83.max_def), (3, 40, 40));
}

// --------------------------------------------------------- D-264 #42 montura como V0.9

#[test]
fn montado_no_se_ve_el_arma_y_vuelve_al_bajar() {
    use ao_game::inv::Obj;
    use ao_game::tcp::NINGUN_ARMA;
    const MONTURA: i16 = 1342;
    const DAGA: i16 = 15;
    let mut s = Srv::nuevo("");
    let (_c1, a) = s.pj(1, "Jinete", class::GUERRERO);
    let p = s.libre(5, (50, 50), &[]);
    s.llevar(a, p);
    assert!(s.w.meter_item_en_inventario(a, Obj { obj_index: MONTURA, amount: 1 }));
    let slot = (1..=s.w.users[a as usize].invent.object.len() as i32)
        .find(|&i| s.w.users[a as usize].invent.slot(i).unwrap().obj_index == MONTURA)
        .unwrap() as i16;
    let anim = s.w.obj(DAGA).unwrap().weapon_anim;
    assert!(anim > NINGUN_ARMA);
    {
        let u = &mut s.w.users[a as usize];
        u.stats.user_skills[(ao_data::consts::skill::EQUITACION - 1) as usize] = 100;
        u.invent.weapon_eqp_obj_index = DAGA;
        u.ch.weapon_anim = anim;
    }
    s.w.do_equita(a, MONTURA, slot).unwrap();
    assert_eq!(s.w.users[a as usize].flags.montando, 1);
    assert_eq!(s.w.users[a as usize].ch.weapon_anim, NINGUN_ARMA);
    s.w.do_equita(a, MONTURA, slot).unwrap();
    assert_eq!(s.w.users[a as usize].flags.montando, 0);
    assert_eq!(s.w.users[a as usize].ch.weapon_anim, anim);
}

// ------------------------------------------------- D-265 #27 objetos inalcanzables

/// (NPC, objeto) que se agregaron como botín en `datos-editados/Dat/NPCs.dat`.
const BOTIN: &[(i16, i16)] = &[
    (590, 1081),
    (511, 1081),
    (542, 1081),
    (587, 670),
    (587, 905),
    (614, 670),
    (614, 1149),
    (614, 1147),
    (585, 707),
    (574, 707),
    (613, 708),
    (591, 735),
    (568, 858),
    (615, 734),
    (595, 737),
    (561, 974),
    (593, 975),
    (567, 738),
    (559, 739),
    (578, 976),
    (558, 752),
    (610, 653),
    (512, 868),
    (548, 869),
    (573, 57),
    (611, 651),
    (612, 1143),
    (581, 706),
    (572, 1006),
    (597, 1095),
    (552, 984),
    (575, 1259),
];

/// Números de NPC activos en el mundo, con su mapa.
fn npcs_en_el_mundo(s: &Srv) -> Vec<(i16, i16)> {
    (1..=s.w.last_npc)
        .filter(|&i| s.w.npcs[i as usize].flags.npc_active)
        .map(|i| (s.w.npcs[i as usize].numero, s.w.npcs[i as usize].pos.map))
        .collect()
}

#[test]
fn los_objetos_de_alto_nivel_caen_de_jefes_colocados() {
    let s = Srv::nuevo("");
    let ini = s.w.data.npcs_dat.as_ref().unwrap();
    let vivos = npcs_en_el_mundo(&s);
    for &(n, o) in BOTIN {
        let sec = format!("NPC{n}");
        let k: i32 = ini.get_value(&sec, "NROITEMS").trim().parse().unwrap();
        let tira = (1..=k).any(|i| {
            let v = ini.get_value(&sec, &format!("Obj{i}"));
            let partes: Vec<&str> = v.split('-').map(str::trim).collect();
            partes.len() == 3 && partes[0] == o.to_string() && partes[2].parse::<i32>().unwrap() > 0
        });
        assert!(tira, "el NPC {n} no tira {o}");
        assert!(s.w.obj(o).unwrap().obj_type != 0, "objeto {o} vacío");
        assert!(vivos.iter().any(|&(x, _)| x == n), "el NPC {n} no está en ningún mapa");
    }
}

// ----------------------------------------------------- D-266 #51 NPC sin colocar

#[test]
fn entrenador_y_jefes_sin_colocar_ya_estan_en_el_mundo() {
    let s = Srv::nuevo("");
    let vivos = npcs_en_el_mundo(&s);
    // D-450: el inframundo pasó a 50–60; los Dragones Rojos (35–38) fueron a la Mazmorra de Orac
    // 752 (30–40) y el Asolador 619 (52) a los campos de 51–53.
    for (n, m) in [(60, 59), (520, 752), (618, 831), (620, 831), (619, 764)] {
        assert!(vivos.contains(&(n, m)), "falta el NPC {n} en el mapa {m}");
    }
    let ent = (1..=s.w.last_npc)
        .find(|&i| s.w.npcs[i as usize].flags.npc_active && s.w.npcs[i as usize].numero == 60)
        .unwrap();
    assert_eq!(s.w.npcs[ent as usize].npc_type, 3, "el Entrenador es NpcType 3");
}

// ------------------------------------------- D-263 #50 hechizos sin pergamino

#[test]
fn hechizos_sin_pergamino_estan_justificados() {
    let s = Srv::nuevo("");
    let d = &s.w.data;
    let ini = d.npcs_dat.as_ref().unwrap();
    // Ningún NPC tira un hechizo vacío (103-120 no existen).
    for i in 1..=s.w.last_npc {
        let n = &s.w.npcs[i as usize];
        if !n.flags.npc_active {
            continue;
        }
        let sec = format!("NPC{}", n.numero);
        let k: i32 = ini.get_value(&sec, "LanzaSpells").trim().parse().unwrap_or(0);
        for j in 1..=k {
            let sp: i32 = ini.get_value(&sec, &format!("Sp{j}")).trim().parse().unwrap_or(0);
            let h = d.spells.get(sp).unwrap();
            assert!(!h.nombre.is_empty(), "el NPC {} tira el hechizo vacío {sp}", n.numero);
        }
    }
    // El 8 (pergamino 205) no promete el daño del 97: los números salen de los datos (D-579).
    let h = d.spells.get(8).unwrap();
    assert!((h.min_h_p, h.max_h_p) == (5, 5) && !h.desc.contains(|c: char| c.is_ascii_digit()), "{}", h.desc);
    assert_eq!(d.spells.get(100).unwrap().desc, "Hechizo de NPC.");
    assert_eq!(d.spells.get(101).unwrap().desc, "Hechizo de NPC.");
}

// ------------------------------------------------- D-267 #40 buscados del Cazarecompensas

/// El personaje `ui` frente a un Cazarecompensas del mundo, con 10.000 de oro encima.
fn frente_al_cazarecompensas(s: &mut Srv, ui: i16) {
    let ni = (1..=s.w.last_npc)
        .find(|&i| s.w.npcs[i as usize].flags.npc_active && s.w.npcs[i as usize].numero == 117)
        .expect("sin Cazarecompensas");
    let np = s.w.npcs[ni as usize].pos;
    let p = s.libre(np.map, (np.x, np.y + 1), &[(np.x, np.y)]);
    s.llevar(ui, p);
    let u = &mut s.w.users[ui as usize];
    u.flags.target_npc = ni;
    u.stats.gld = 10_000;
}

fn comando(s: &mut Srv, conn: i32, ui: i16, texto: &str) -> Vec<String> {
    s.w.handle_comando_extra(ui, texto).unwrap();
    s.drain(conn)
}

#[test]
fn recompensa_por_una_cabeza() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Ofertante", class::GUERRERO);
    let (_c2, b) = s.pj(2, "Buscado", class::GUERRERO);
    let (c3, c) = s.pj(3, "Cazador", class::GUERRERO);
    frente_al_cazarecompensas(&mut s, a);

    let v = comando(&mut s, c1, a, "OFRECER Ofertante 5000");
    assert!(dice(&v, "tu propia cabeza"), "{v:?}");
    let v = comando(&mut s, c1, a, "OFRECER Buscado 10");
    assert!(dice(&v, "al menos 1000"), "{v:?}");
    let v = comando(&mut s, c1, a, "OFRECER Nadie Inexistente 5000");
    assert!(dice(&v, "no existe"), "{v:?}");
    let v = comando(&mut s, c1, a, "OFRECER Buscado 5000");
    assert!(dice(&v, "Se ofrecen 5000 monedas de oro por la cabeza de Buscado"), "{v:?}");
    assert_eq!(s.w.users[a as usize].stats.gld, 5_000);
    let v = comando(&mut s, c1, a, "OFRECER buscado 2000");
    assert!(dice(&v, "Se ofrecen 7000"), "{v:?}");
    assert_eq!(s.w.recompensa_por("Buscado"), 7000);
    let v = comando(&mut s, c1, a, "BUSCADOS");
    assert!(dice(&v, "Buscados: Buscado (7000)."), "{v:?}");
    assert!(s.save.join("Buscados.dat").is_file());

    // Matarlo cobra en la bóveda.
    let banco = s.w.users[c as usize].stats.banco;
    s.w.act_stats(b, c);
    let v = s.drain(c3);
    assert!(dice(&v, "Cobraste la recompensa de 7000"), "{v:?}");
    assert_eq!(s.w.users[c as usize].stats.banco, banco + 7000);
    assert_eq!(s.w.recompensa_por("Buscado"), 0);
    assert!(!s.save.join("Buscados.dat").exists());
}

#[test]
fn la_recompensa_no_se_cobra_desde_la_misma_conexion_ni_lejos_del_npc() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Ofertante", class::GUERRERO);
    let (_c2, b) = s.pj(2, "Buscado", class::GUERRERO);
    let (c3, c) = s.pj(3, "Cazador", class::GUERRERO);
    // Sin el NPC al lado.
    s.w.users[a as usize].stats.gld = 10_000;
    let v = comando(&mut s, c1, a, "OFRECER Buscado 5000");
    assert!(dice(&v, "Cazarecompensas"), "{v:?}");
    assert_eq!(s.w.recompensa_por("Buscado"), 0);

    frente_al_cazarecompensas(&mut s, a);
    comando(&mut s, c1, a, "OFRECER Buscado 5000");
    let ip = s.w.users[b as usize].ip.clone();
    s.w.users[c as usize].ip = ip;
    let banco = s.w.users[c as usize].stats.banco;
    s.w.act_stats(b, c);
    let v = s.drain(c3);
    assert!(dice(&v, "misma conexión"), "{v:?}");
    assert_eq!(s.w.users[c as usize].stats.banco, banco);
    assert_eq!(s.w.recompensa_por("Buscado"), 5000);
}

#[test]
fn buscados_apagado() {
    let mut s = Srv::nuevo("buscados = false");
    let (c1, a) = s.pj(1, "Ofertante", class::GUERRERO);
    frente_al_cazarecompensas(&mut s, a);
    let v = comando(&mut s, c1, a, "BUSCADOS");
    assert!(dice(&v, "no está habilitado"), "{v:?}");
}

// --------------------------------------------- D-268 armaduras de facción a la venta

/// Índice del NPC activo número `num`.
fn npc_num(s: &Srv, num: i16) -> i16 {
    (1..=s.w.last_npc)
        .find(|&i| s.w.npcs[i as usize].flags.npc_active && s.w.npcs[i as usize].numero == num)
        .unwrap_or_else(|| panic!("falta el NPC {num}"))
}

/// Cuántos `oi` tiene `ui` en el inventario.
fn cuantos(s: &Srv, ui: i16, oi: i16) -> i32 {
    s.w.users[ui as usize]
        .invent
        .object
        .iter()
        .filter(|o| o.obj_index == oi)
        .map(|o| o.amount as i32)
        .sum()
}

/// `ui` compra 1 del slot `slot` del NPC número `num`.
fn comprar(s: &mut Srv, conn: i32, ui: i16, num: i16, slot: u8) -> Vec<String> {
    let ni = npc_num(s, num);
    {
        let u = &mut s.w.users[ui as usize];
        u.flags.target_npc = ni;
        u.flags.comerciando = true;
        u.stats.gld = 1_000_000;
    }
    s.w.handle_commerce_buy(ui, slot, 1).unwrap();
    s.drain(conn)
}

#[test]
fn armaduras_de_faccion_apenas_mejores_que_las_de_tienda() {
    // D-390 (regla del dueño): la ropa de facción le gana a lo mejor de la tienda y queda
    // por debajo del Sacro III, con las estadísticas del Sacro II: la 1.ª jerarquía entre el
    // Sacro I y el II y la 2.ª a la altura del Sacro II. D-410 (regla del dueño: se consigue
    // después del nivel 40): la 1.ª pide nivel 40 y la 2.ª 43 (antes 35 y 40). Por tipo, en
    // defensa promedio ×2 (mín + máx): tienda máxima pesada 79 (Placas Roja), liviana 74
    // (Armadura de Asesino), túnica 67 (Túnica de Druida); Sacro III pesada 105 (Dragón Azul),
    // liviana 88 (Cuero Endurecido RM +10), túnica 88 (Túnica Dorada, Sacro IV: no hay III).
    use ao_data::consts::class;
    let s = Srv::nuevo("");
    let d = &s.w.data;
    let mut cuantas = 0;
    for i in 1500..=d.objs.num() {
        let o = d.objs.get(i as i32).unwrap();
        // Las armas, cascos y escudos por rango (D-465) tienen su prueba.
        if (o.real == 0 && o.caos == 0 && o.milicia == 0) || o.rango_faccion > 0 {
            continue;
        }
        cuantas += 1;
        assert_eq!(o.no_se_cae, 1, "{i} {} se cae al morir", o.name);
        assert!(o.valor > 0, "{i} sin precio");
        let segunda = o.name.contains("2ª");
        assert_eq!(o.jerarquia, if segunda { 2 } else { 1 }, "{i}");
        assert_eq!(o.min_elv, if segunda { 43 } else { 40 }, "{i} {}", o.name);
        let prohibida = |c: u8| o.clase_prohibida_v09.contains(&c);
        let (tienda, sacro3) = if !prohibida(class::GUERRERO) {
            assert!(prohibida(class::MAGO) && prohibida(class::ASESINO), "{i} {}", o.name);
            (79, 105)
        } else if !prohibida(class::ASESINO) {
            assert!(prohibida(class::MAGO) && !prohibida(class::LADRON), "{i} {}", o.name);
            (74, 88)
        } else {
            assert!(!prohibida(class::MAGO) && !prohibida(class::CLERIGO), "{i} {}", o.name);
            (67, 88)
        };
        let prom = o.min_def as i32 + o.max_def as i32;
        assert!(prom > tienda && prom < sacro3, "{i} {} {prom}", o.name);
    }
    assert_eq!(cuantas, 100, "94 de 1500-1593 y 6 de la Milicia (1597-1602)");
    let vivos = npcs_en_el_mundo(&s);
    for (n, m) in [(621, 34), (622, 34), (623, 180), (624, 180), (625, 194)] {
        assert!(vivos.contains(&(n, m)), "falta el intendente {n} en el mapa {m}");
    }
}

/// D-465: cada ejército tiene 4 armas (rango 4, nivel 40), casco y gorro (rango 7, nivel 45) y dos
/// escudos, uno para dos manos (rango 8, nivel 48). No se caen, los vende sólo su Intendente y al
/// ascender cada clase que pelea recibe lo que puede usar.
#[test]
fn equipo_de_faccion_por_rango() {
    use ao_data::consts::{class, obj_type as ot};
    use ao_game::armaduras_faccion::Ejercito;
    let mut s = Srv::nuevo("");
    let ejercitos = [Ejercito::Armada, Ejercito::Milicia, Ejercito::Caos];
    let intendentes: [&[i16]; 3] = [&[621, 622], &[625], &[623, 624]];
    let mut cuantos = [[0; 5]; 3];
    for i in 1..=s.w.data.objs.num() {
        let o = s.w.data.objs.get(i as i32).unwrap();
        if o.rango_faccion == 0 {
            continue;
        }
        assert_eq!(o.real + o.milicia + o.caos, 1, "{i} {}: es de un solo ejército", o.name);
        let e = if o.real == 1 { 0 } else if o.milicia == 1 { 1 } else { 2 };
        // Subtipo 1 = casco o gorro, 2 = escudo.
        let (nivel, tipo) = match (o.obj_type, o.sub_tipo, o.rango_faccion) {
            (ot::OT_WEAPON, _, 4) => (40, 0),
            (ot::OT_ARMADURA, 1, 7) => (45, 1),
            (ot::OT_ARMADURA, 2, 8) => (48, 2 + o.dos_manos as usize),
            otro => panic!("{i} {}: {otro:?}", o.name),
        };
        assert_eq!((o.min_elv, o.no_se_cae), (nivel, 1), "{i} {}", o.name);
        assert!(o.valor > 0 && !o.texto.trim().is_empty(), "{i} {}", o.name);
        for (k, v) in intendentes.iter().enumerate() {
            let vende = v.iter().any(|&n| {
                let ni = npc_num(&s, n) as usize;
                s.w.npcs[ni].invent.object.iter().any(|x| x.obj_index == i)
            });
            assert_eq!(vende, k == e, "{i} {} en {v:?}", o.name);
        }
        cuantos[e][tipo] += 1;
    }
    assert_eq!(cuantos, [[4, 2, 1, 1, 0]; 3], "armas, cascos y gorros, escudos, escudos para dos manos");
    let (_, a) = s.pj(1, "Soldado", class::GUERRERO);
    for (clase, arma, dos_manos) in [
        (class::MAGO, "báculo", None),
        (class::CLERIGO, "espada", Some(0)),
        (class::GUERRERO, "espada", Some(0)),
        (class::ASESINO, "daga", Some(0)),
        (class::LADRON, "daga", Some(1)),
        (class::BARDO, "daga", Some(1)),
        (class::DRUIDA, "báculo", Some(1)),
        (class::PALADIN, "espada", Some(0)),
        (class::CAZADOR, "arco", Some(1)),
    ] {
        s.w.users[a as usize].clase = clase as i32;
        for e in ejercitos {
            let da = |r: u8| s.w.data.objs.get(s.w.objeto_de_rango(a, e, r) as i32).ok();
            let o = da(4).unwrap_or_else(|| panic!("la clase {clase} no recibe arma"));
            let tipo = if o.proyectil != 0 {
                "arco"
            } else if o.efecto_magico != 0 {
                "báculo"
            } else if o.apunala != 0 {
                "daga"
            } else {
                "espada"
            };
            assert_eq!(tipo, arma, "clase {clase}: {}", o.name);
            assert_eq!(da(7).map(|o| o.sub_tipo), Some(1), "clase {clase}");
            assert_eq!(da(8).map(|o| o.dos_manos), dos_manos, "clase {clase}");
        }
    }
}

#[test]
fn comprar_armadura_de_faccion_pide_ejercito_y_rango() {
    let mut s = Srv::nuevo("rangos_faccion_v2 = false");
    let (c1, a) = s.pj(1, "Soldado", class::GUERRERO);
    // Sin ejército no compra (Armadura de Guerrero Imperial de 1ª, slot 5 del 621).
    let v = comprar(&mut s, c1, a, 621, 5);
    assert!(dice(&v, "Sólo los miembros de la Armada"), "{v:?}");
    assert_eq!(cuantos(&s, a, 1548), 0);

    {
        let f = &mut s.w.users[a as usize].faccion;
        f.ciudadano = 1;
        f.armada_real = 1;
        f.rango = 1;
        f.caos_matados = 20;
    }
    // D-410: la 1.ª jerarquía pide nivel 40 (no se vende algo que no puede vestir).
    s.w.users[a as usize].stats.elv = 39;
    let v = comprar(&mut s, c1, a, 621, 5);
    assert!(dice(&v, "Esta armadura es para el nivel 40 o más"), "{v:?}");
    assert_eq!(cuantos(&s, a, 1548), 0);
    s.w.users[a as usize].stats.elv = 40;
    let v = comprar(&mut s, c1, a, 621, 5);
    assert_eq!(cuantos(&s, a, 1548), 1, "{v:?}");
    assert!(s.w.users[a as usize].stats.gld < 1_000_000);

    // La de 2ª (slot 5 del 622) pide rango 6: faltan 65 - 20 = 45 muertes.
    let v = comprar(&mut s, c1, a, 622, 5);
    assert!(dice(&v, "Te faltan matar 45 enemigos"), "{v:?}");
    assert_eq!(cuantos(&s, a, 1570), 0);
    s.w.users[a as usize].faccion.caos_matados = 70;
    let v = comprar(&mut s, c1, a, 622, 5);
    assert!(dice(&v, "pedile tu recompensa"), "{v:?}");
    s.w.users[a as usize].faccion.rango = 6;
    // Con el rango, la 2.ª todavía pide nivel 43.
    let v = comprar(&mut s, c1, a, 622, 5);
    assert!(dice(&v, "Esta armadura es para el nivel 43 o más"), "{v:?}");
    s.w.users[a as usize].stats.elv = 43;
    let v = comprar(&mut s, c1, a, 622, 5);
    assert_eq!(cuantos(&s, a, 1570), 1, "{v:?}");

    // No se vende a un NPC.
    let slot = (1..=25)
        .find(|&i| s.w.users[a as usize].invent.slot(i).unwrap().obj_index == 1570)
        .unwrap() as u8;
    s.w.handle_commerce_sell(a, slot, 1).unwrap();
    let v = s.drain(c1);
    assert!(dice(&v, "No podés vender tu armadura faccionaria."), "{v:?}");
    assert_eq!(cuantos(&s, a, 1570), 1);

    // Y no se cae al morir.
    s.w.tirar_todos_los_items(a).unwrap();
    assert_eq!(cuantos(&s, a, 1570), 1);
    assert_eq!(cuantos(&s, a, 1548), 1);
}

/// D-465: con los rangos con méritos la 1.ª jerarquía pide el rango 3 y la 2.ª el 6.
#[test]
fn comprar_equipo_de_faccion_por_rango() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Soldado", class::GUERRERO);
    {
        let u = &mut s.w.users[a as usize];
        u.stats.elv = 45;
        u.faccion.ciudadano = 0;
        u.faccion.armada_real = 1;
        u.faccion.rango = 2;
    }
    let v = comprar(&mut s, c1, a, 621, 5);
    assert!(dice(&v, "Esto es para Teniente Real (rango 3) o más: sos Soldado Real (rango 2)"), "{v:?}");
    s.w.users[a as usize].faccion.rango = 5;
    let v = comprar(&mut s, c1, a, 621, 5);
    assert_eq!(cuantos(&s, a, 1548), 1, "{v:?}");
    let v = comprar(&mut s, c1, a, 622, 5);
    assert!(dice(&v, "(rango 6) o más"), "{v:?}");
    s.w.users[a as usize].faccion.rango = 6;
    s.w.users[a as usize].stats.elv = 42;
    let v = comprar(&mut s, c1, a, 622, 5);
    assert!(dice(&v, "Esto es para el nivel 43 o más"), "{v:?}");
    s.w.users[a as usize].stats.elv = 43;
    let v = comprar(&mut s, c1, a, 622, 5);
    assert_eq!(cuantos(&s, a, 1570), 1, "{v:?}");
}

#[test]
fn armaduras_faccion_venta_apagado() {
    let mut s = Srv::nuevo("armaduras_faccion_venta = false");
    let (c1, a) = s.pj(1, "Civil", class::GUERRERO);
    let v = comprar(&mut s, c1, a, 621, 5);
    assert_eq!(cuantos(&s, a, 1548), 1, "{v:?}");
}
