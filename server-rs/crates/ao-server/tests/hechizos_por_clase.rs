//! Cada hechizo que puede aprender cada clase (por los pergaminos de obj.dat y sus clases
//! prohibidas), lanzado sobre un jugador y sobre una criatura con la configuración de producción
//! (deploy/server.toml) y los datos como se despliegan (datos-editados/ encima de Servidor/).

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
            std::env::temp_dir().join(format!("coverao-hxc-datos-{}", std::process::id()));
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
            std::env::temp_dir().join(format!("coverao-hxc-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        // La configuración de producción (deploy/server.toml) con datos, guardado y red locales.
        let prod = std::fs::read_to_string(raiz().join("server-rs/deploy/server.toml")).unwrap();
        let mut toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n",
            datos_combinados(),
            save
        );
        let mut seccion = String::new();
        for l in prod.lines() {
            let t = l.trim();
            if t.starts_with('[') {
                seccion = t.to_string();
            }
            if seccion.is_empty() || seccion == "[network]" || seccion == "[log]" {
                continue;
            }
            toml.push_str(l);
            toml.push('\n');
            if t == "[compat]" {
                // Las conexiones de prueba salen todas de la misma máquina.
                toml.push_str("limite_conexiones_ip = false\n");
                toml.push_str(compat);
                toml.push('\n');
            }
        }
        let toml = toml
            .lines()
            .filter(|l| !l.trim_start().starts_with("limite_conexiones_ip = true"))
            .collect::<Vec<_>>()
            .join("\n")
            + "\n[network]\nbind = \"127.0.0.1\"\nport = 0\n";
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

use ao_data::consts::{class, obj_type};

const NOMBRES: [&str; 18] = [
    "Clérigo", "Mago", "Guerrero", "Asesino", "Ladrón", "Bardo", "Druida", "Gladiador", "Paladín",
    "Cazador", "Pescador", "Herrero", "Leñador", "Minero", "Carpintero", "Sastre", "Mercenario",
    "Nigromante",
];

/// Estado de un jugador que un hechizo puede cambiar.
#[derive(Clone, Debug, PartialEq)]
struct EstadoUser {
    hp: i16,
    man: i16,
    sta: i16,
    ham: i16,
    sed: i16,
    atr: Vec<u8>,
    muerto: u8,
    resucitando: bool,
    veneno: u8,
    paral: u8,
    inmov: u8,
    estup: u8,
    ceg: u8,
    invis: u8,
    maldicion: u8,
    bendicion: u8,
    def: i16,
    body: i16,
}

fn estado_user(s: &Srv, ui: i16) -> EstadoUser {
    let u = &s.w.users[ui as usize];
    EstadoUser {
        hp: u.stats.min_hp,
        man: u.stats.min_man,
        sta: u.stats.min_sta,
        ham: u.stats.min_ham,
        sed: u.stats.min_agu,
        atr: u.stats.user_atributos.to_vec(),
        muerto: u.flags.muerto,
        resucitando: u.flags.resucitando,
        veneno: u.flags.envenenado,
        paral: u.flags.paralizado,
        inmov: u.flags.inmovilizado,
        estup: u.flags.estupidez,
        ceg: u.flags.ceguera,
        invis: u.flags.invisible,
        maldicion: u.flags.maldicion,
        bendicion: u.flags.bendicion,
        def: u.flags.def_hechizo,
        body: u.ch.body,
    }
}

/// Qué tiene que pasar en el objetivo. `None` = el hechizo no tiene un efecto que se pueda medir
/// así (se exige sólo que se lance sin error y gaste maná).
fn esperado_user(h: &ao_data::spells::Hechizo, a: &EstadoUser, d: &EstadoUser) -> Option<Result<(), String>> {
    let mut checks: Vec<(bool, String)> = Vec::new();
    let mut c = |ok: bool, que: &str| checks.push((ok, que.to_string()));
    if h.revivir == 1 {
        // Resucitar arranca la espera de 5 s (`DoResucitar`) y después revive.
        c(a.muerto == 1 && (d.muerto == 0 || d.resucitando), "revivir");
    }
    match h.sube_h_p {
        1 if h.revivir == 0 => c(d.hp > a.hp, "curar vida"),
        2 => c(d.hp < a.hp, "dañar vida"),
        _ => {}
    }
    match h.sube_mana {
        1 => c(d.man > a.man, "subir maná"),
        2 => c(d.man < a.man, "bajar maná"),
        _ => {}
    }
    match h.sube_sta {
        1 => c(d.sta > a.sta, "subir energía"),
        2 => c(d.sta < a.sta, "bajar energía"),
        _ => {}
    }
    match h.sube_ham {
        1 => c(d.ham > a.ham, "subir hambre"),
        2 => c(d.ham < a.ham, "bajar hambre"),
        _ => {}
    }
    match h.sube_sed {
        1 => c(d.sed > a.sed, "subir sed"),
        2 => c(d.sed < a.sed, "bajar sed"),
        _ => {}
    }
    let ag = (ao_data::consts::attr::AGILIDAD - 1) as usize;
    let fu = (ao_data::consts::attr::FUERZA - 1) as usize;
    match h.sube_agilidad {
        1 => c(d.atr[ag] > a.atr[ag], "subir agilidad"),
        2 => c(d.atr[ag] < a.atr[ag], "bajar agilidad"),
        _ => {}
    }
    match h.sube_fuerza {
        1 => c(d.atr[fu] > a.atr[fu], "subir fuerza"),
        2 => c(d.atr[fu] < a.atr[fu], "bajar fuerza"),
        _ => {}
    }
    if h.invisibilidad == 1 {
        c(d.invis == 1, "invisibilidad");
    }
    if h.paraliza == 1 {
        c(d.paral == 1, "paralizar");
    }
    if h.inmoviliza == 1 {
        c(d.inmov == 1 || d.paral == 1, "inmovilizar");
    }
    if h.remover_paralisis == 1 {
        c(a.paral == 1 && d.paral == 0 && d.inmov == 0, "remover parálisis");
    }
    if h.envenena != 0 {
        c(d.veneno != 0, "envenenar");
    }
    if h.cura_veneno == 1 {
        c(a.veneno == 1 && d.veneno == 0, "curar veneno");
    }
    if h.ceguera == 1 {
        c(d.ceg == 1, "cegar");
    }
    if h.estupidez == 1 {
        c(d.estup == 1, "estupidez");
    }
    if h.remover_estupidez == 1 {
        c(a.estup == 1 && d.estup == 0, "remover estupidez");
    }
    if h.maldicion == 1 {
        c(d.maldicion == 1, "maldición");
    }
    if h.remover_maldicion == 1 {
        c(a.maldicion == 1 && d.maldicion == 0, "remover maldición");
    }
    if h.bendicion == 1 {
        c(d.bendicion == 1, "bendición");
    }
    if h.sube_tipo != 0 || h.min_def != 0 {
        if h.min_def > 0 {
            c(d.def > a.def, "subir defensa");
        } else if h.min_def < 0 {
            c(d.def < a.def, "bajar defensa");
        }
    }
    if h.metamorfosis == 1 {
        c(d.body != a.body, "metamorfosis");
    }
    if h.desencantar == 1 {
        c(
            d.paral == 0 && d.veneno == 0 && d.ceg == 0 && d.estup == 0,
            "desencantar",
        );
    }
    if checks.is_empty() {
        return None;
    }
    let mal: Vec<String> = checks.into_iter().filter(|(ok, _)| !ok).map(|(_, q)| q).collect();
    Some(if mal.is_empty() { Ok(()) } else { Err(format!("no hizo: {}", mal.join(", "))) })
}

fn es_ofensivo(h: &ao_data::spells::Hechizo) -> bool {
    h.sube_h_p == 2
        || h.paraliza == 1
        || h.inmoviliza == 1
        || h.envenena != 0
        || h.ceguera == 1
        || h.estupidez == 1
        || h.maldicion == 1
        || h.sube_agilidad == 2
        || h.sube_fuerza == 2
        || h.sube_mana == 2
        || h.sube_sta == 2
        || h.min_def < 0
}

/// Deja al jugador sano y sin estados, en su lugar.
fn sanar(s: &mut Srv, ui: i16, p: WorldPos) {
    s.w.users[ui as usize].flags.resucitando = false;
    if s.w.users[ui as usize].flags.muerto == 1 {
        s.w.dar_vida(ui).unwrap();
    }
    {
        let u = &mut s.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.min_sta = u.stats.max_sta;
        u.stats.min_ham = 50;
        u.stats.min_agu = 50;
        u.stats.user_atributos = u.stats.user_atributos_backup;
        let f = &mut u.flags;
        f.envenenado = 0;
        f.paralizado = 0;
        f.inmovilizado = 0;
        f.estupidez = 0;
        f.ceguera = 0;
        f.invisible = 0;
        f.maldicion = 0;
        f.bendicion = 0;
        f.def_hechizo = 0;
        f.oculto = 0;
        f.metamorfosis = 0;
        u.counters.paralisis = 0;
    }
    if s.w.users[ui as usize].pos != p {
        s.llevar(ui, p);
    }
    s.w.take_outbox();
}

/// Hechizos que el dato deja sin efecto en el servidor (se informan aparte, no se prueban):
/// 79 Resucitar familiar (`ResucitaFamiliar`, el servidor no lo lee). D-446 (P-43): 90
/// Prevención del mal y 91 Arma mágica ya hacen algo (agilidad y defensa; fuerza) y se prueban.
const SIN_EFECTO: [i16; 1] = [79];

/// El hechizo cobró: maná o energía (el Proyectil mágico no pide maná).
fn gasto(s: &Srv, man0: i16, sta0: i16) -> bool {
    let st = &s.w.users[s_lanzador(s) as usize].stats;
    st.min_man < man0 || st.min_sta < sta0
}

fn s_lanzador(s: &Srv) -> i16 {
    (1..s.w.users.len() as i16).find(|&i| s.w.users[i as usize].name == "Lanzador").unwrap()
}

/// Una baldosa caminable sin objeto, salida, usuario ni NPC, cerca de `p`.
fn vacia(s: &Srv, p: WorldPos) -> WorldPos {
    for r in 2..10i16 {
        for dy in -r..=r {
            for dx in -r..=r {
                let (x, y) = (p.x + dx, p.y + dy);
                if !s.w.in_map_bounds(p.map, x, y) {
                    continue;
                }
                let t = s.w.tile(p.map, x, y).unwrap();
                if t.blocked == 0
                    && t.obj_info.obj_index == 0
                    && t.tile_exit.map == 0
                    && t.user_index == 0
                    && t.npc_index == 0
                    && s.w.baldosa_para_portal(p.map, x, y)
                {
                    return WorldPos { map: p.map, x, y };
                }
            }
        }
    }
    panic!("no hay baldosa vacía cerca de {p:?}");
}

#[derive(Debug)]
struct Fila {
    clase: &'static str,
    hechizo: i16,
    nombre: String,
    objetivo: &'static str,
    resultado: Result<(), String>,
}

#[test]
fn todos_los_hechizos_de_cada_clase() {
    // Las invocaciones al instante: el casteo de 3 s (D-430) se prueba en
    // `invocaciones_y_golpes.rs`.
    let mut s = Srv::nuevo("");
    s.w.opts.invocaciones_con_tiempos = false;
    s.w.opts.espera_hechizos_area = false; // Los prueba uno atrás del otro (D-637).
    // Lanzador ciudadano, aliado ciudadano y enemigo republicano, juntos fuera de las ciudades.
    let (c1, a) = s.pj(1, "Lanzador", class::MAGO);
    let (_c2, b) = s.pj(2, "Aliado", class::GUERRERO);
    let (_c3, e) = s.pj(3, "Enemigo", class::GUERRERO);
    let pa = s.libre(5, (50, 50), &[]);
    s.llevar(a, pa);
    let pb = s.libre(5, (pa.x + 2, pa.y), &[(pa.x, pa.y)]);
    s.llevar(b, pb);
    let pe = s.libre(5, (pa.x - 2, pa.y), &[(pa.x, pa.y), (pb.x, pb.y)]);
    s.llevar(e, pe);
    for (ui, ciu) in [(a, true), (b, true), (e, false)] {
        let f = &mut s.w.users[ui as usize].faccion;
        f.ciudadano = ciu as u8;
        f.republicano = (!ciu) as u8;
        f.renegado = 0;
    }
    for ui in [a, b, e] {
        let u = &mut s.w.users[ui as usize];
        u.stats.user_atributos_backup = u.stats.user_atributos;
        u.stats.max_hp = 30000;
    }
    // El mejor báculo y el mejor anillo, por si el hechizo los pide.
    let objs = &s.w.data.objs;
    let n = objs.num() as i32;
    let mejor = |f: &dyn Fn(&ao_data::objs::ObjData) -> i16| -> i16 {
        (1..=n)
            .filter_map(|i| objs.get(i).ok().map(|o| (i, f(o))))
            .max_by_key(|&(_, v)| v)
            .map(|(i, _)| i as i16)
            .unwrap_or(0)
    };
    let baculo = mejor(&|o| if o.obj_type == obj_type::OT_WEAPON { o.staff_power } else { 0 });
    let anillo = mejor(&|o| o.anillo_power);
    // hechizo -> pergaminos que lo enseñan
    let pergaminos: Vec<(i16, i16)> = (1..=n)
        .filter_map(|i| {
            let o = objs.get(i).ok()?;
            (o.obj_type == obj_type::OT_PERGAMINOS && o.hechizo_index > 0)
                .then_some((i as i16, o.hechizo_index))
        })
        .collect();

    let mut filas: Vec<Fila> = Vec::new();
    for clase in 1..=18u8 {
        s.w.users[a as usize].clase = clase as i32;
        let mut aprende: Vec<i16> = pergaminos
            .iter()
            .filter(|(oi, _)| s.w.clase_puede_usar_item(a, *oi))
            .map(|&(_, h)| h)
            // Las habilidades (D-627) no van contra nadie: `partes/habilidades.rs`.
            .filter(|&h| !s.w.data.spells.get(h as i32).unwrap().es_habilidad())
            .collect();
        aprende.sort();
        aprende.dedup();
        for h in aprende {
            let sp = s.w.data.spells.get(h as i32).unwrap().clone();
            let objetivos: Vec<&'static str> = match sp.target {
                1 => vec!["jugador"],
                2 => vec!["criatura"],
                3 => vec!["jugador", "criatura"],
                _ => vec!["terreno"],
            };
            for obj in objetivos {
                for ui in [a, b, e] {
                    let p = [pa, pb, pe][[a, b, e].iter().position(|&x| x == ui).unwrap()];
                    sanar(&mut s, ui, p);
                }
                {
                    let inv = &mut s.w.users[a as usize].invent;
                    inv.weapon_eqp_obj_index = if sp.need_staff > 0 { baculo } else { 0 };
                    inv.anillo_eqp_obj_index = if sp.need_anillo > 0 { anillo } else { 0 };
                }
                s.con_hechizo(a, h);
                let man0 = s.w.users[a as usize].stats.min_man;
                let sta0 = s.w.users[a as usize].stats.min_sta;
                if SIN_EFECTO.contains(&h) {
                    continue;
                }
                let ofensivo = es_ofensivo(&sp);
                let resultado: Result<(), String> = match obj {
                    "jugador" => {
                        // Lo de ayuda al aliado, lo de ataque al enemigo; sobre sí mismo si es
                        // de los que se lanzan a uno mismo (metamorfosis, área).
                        let t = if ofensivo { e } else { b };
                        // Soltarse (D-523) va sobre uno mismo y sirve hasta cierto nivel.
                        let t = if sp.auto_lanzar == 1 { a } else { t };
                        let nivel = s.w.users[a as usize].stats.elv;
                        if sp.nivel_maximo > 0 {
                            s.w.users[a as usize].stats.elv = sp.nivel_maximo as _;
                        }
                        {
                            let u = &mut s.w.users[t as usize];
                            if sp.sube_h_p == 1 {
                                u.stats.min_hp = 100;
                            }
                            if sp.remover_paralisis == 1 {
                                u.flags.paralizado = 1;
                                u.counters.paralisis = 500;
                            }
                            if sp.cura_veneno == 1 {
                                u.flags.envenenado = 1;
                            }
                            if sp.remover_estupidez == 1 {
                                u.flags.estupidez = 1;
                            }
                            if sp.remover_maldicion == 1 {
                                u.flags.maldicion = 1;
                            }
                            if sp.desencantar == 1 {
                                u.flags.envenenado = 1;
                                u.flags.ceguera = 1;
                            }
                            if sp.sube_mana == 1 {
                                u.stats.min_man = 10;
                            }
                            if sp.sube_sta == 1 {
                                u.stats.min_sta = 1;
                            }
                        }
                        if sp.revivir == 1 {
                            s.w.users[t as usize].flags.seguro_resu = false;
                            s.w.users[t as usize].stats.min_hp = 0;
                            s.w.user_die(t);
                            s.w.take_outbox();
                            // Al morir se activa el seguro de resurrección; el aliado lo saca.
                            s.w.users[t as usize].flags.seguro_resu = false;
                        }
                        // D-426: los `AutoLanzar` (Invisibilidad arcana) van sobre uno mismo.
                        let t = if sp.metamorfosis == 1 || sp.auto_lanzar == 1 { a } else { t };
                        let antes = estado_user(&s, t);
                        let v = s.lanzar_a_usuario(c1, a, t);
                        s.w.users[a as usize].stats.elv = nivel;
                        let despues = estado_user(&s, t);
                        match esperado_user(&sp, &antes, &despues) {
                            Some(Ok(())) => Ok(()),
                            Some(Err(m)) => Err(format!("{m}; antes {antes:?} después {despues:?}; mensajes: {v:?}")),
                            None => {
                                if gasto(&s, man0, sta0) {
                                    Ok(())
                                } else {
                                    Err(format!("no se lanzó; mensajes: {v:?}"))
                                }
                            }
                        }
                    }
                    "criatura" => {
                        let q = s.libre(5, (pa.x, pa.y + 2), &[(pa.x, pa.y), (pb.x, pb.y), (pe.x, pe.y)]);
                        let ni = s.w.spawn_npc(522, q, false, false).unwrap();
                        {
                            let nn = &mut s.w.npcs[ni as usize];
                            nn.stats.max_hp = 30000;
                            nn.stats.min_hp = if sp.sube_h_p == 1 { 100 } else { 30000 };
                            if sp.remover_paralisis == 1 {
                                // Sólo se le saca la parálisis a la mascota propia.
                                nn.maestro_user = a;
                                nn.flags.inmovilizado = 1;
                                nn.flags.paralizado = 1;
                                nn.contadores.paralisis = 500;
                            }
                        }
                        {
                            let f = &mut s.w.users[a as usize].flags;
                            f.target_user = 0;
                            f.target_npc = ni;
                        }
                        let n0 = s.w.npcs[ni as usize].clone();
                        let r = s.w.lanzar_hechizo(1, a);
                        let v = s.drain(c1);
                        let n1 = s.w.npcs[ni as usize].clone();
                        let res = match r {
                            Err(err) => Err(format!("error {err:?}; mensajes: {v:?}")),
                            Ok(()) => {
                                let mut mal = Vec::new();
                                if sp.sube_h_p == 2 && !(n1.stats.min_hp < n0.stats.min_hp || !n1.flags.npc_active) {
                                    mal.push("dañar");
                                }
                                if sp.sube_h_p == 1 && n1.stats.min_hp <= n0.stats.min_hp {
                                    mal.push("curar");
                                }
                                if sp.paraliza == 1 && n1.flags.paralizado == 0 {
                                    mal.push("paralizar");
                                }
                                if sp.inmoviliza == 1 && n1.flags.inmovilizado == 0 && n1.flags.paralizado == 0 {
                                    mal.push("inmovilizar");
                                }
                                if sp.envenena != 0 && n1.flags.envenenado == 0 {
                                    mal.push("envenenar");
                                }
                                if sp.remover_paralisis == 1 && (n1.flags.paralizado != 0 || n1.flags.inmovilizado != 0) {
                                    mal.push("remover parálisis");
                                }
                                if mal.is_empty() && !gasto(&s, man0, sta0) {
                                    mal.push("no se lanzó (no gastó maná ni energía)");
                                }
                                if mal.is_empty() {
                                    Ok(())
                                } else {
                                    Err(format!("no hizo: {}; mensajes: {v:?}", mal.join(", ")))
                                }
                            }
                        };
                        if s.w.npcs[ni as usize].flags.npc_active {
                            s.w.quitar_npc(ni);
                        }
                        res
                    }
                    _ => {
                        // Terreno: los de área sobre el enemigo; invocar, materializar y portales
                        // en una baldosa vacía (sin objeto ni salida) al lado del lanzador.
                        let q = if s.w.es_hechizo_de_area(&sp) { pe } else { vacia(&s, pa) };
                        {
                            let f = &mut s.w.users[a as usize].flags;
                            f.target_user = 0;
                            f.target_npc = 0;
                            f.target_map = q.map;
                            f.target_x = q.x;
                            f.target_y = q.y;
                        }
                        let activos = |s: &Srv| (1..s.w.npcs.len()).filter(|&i| s.w.npcs[i].flags.npc_active).count();
                        let k0 = activos(&s);
                        let r = s.w.lanzar_hechizo(1, a);
                        let v = s.drain(c1);
                        let k1 = activos(&s);
                        let res = match r {
                            Err(err) => Err(format!("error {err:?}; mensajes: {v:?}")),
                            Ok(()) if sp.invoca == 1 && k1 <= k0 => Err(format!("no invocó; mensajes: {v:?}")),
                            Ok(()) if !gasto(&s, man0, sta0) => {
                                Err(format!("no se lanzó (no gastó maná ni energía); mensajes: {v:?}"))
                            }
                            Ok(()) => Ok(()),
                        };
                        // Fuera las mascotas, los objetos y el portal para la próxima prueba.
                        if s.w.tile(q.map, q.x, q.y).unwrap().obj_info.obj_index != 0 {
                            s.w.erase_obj(10000, q.map, q.x, q.y).unwrap();
                        }
                        s.w.portales.clear();
                        for i in 1..s.w.npcs.len() {
                            if s.w.npcs[i].flags.npc_active && s.w.npcs[i].maestro_user == a {
                                s.w.quitar_npc(i as i16);
                            }
                        }
                        let _ = dice(&v, "");
                        res
                    }
                };
                filas.push(Fila {
                    clase: NOMBRES[(clase - 1) as usize],
                    hechizo: h,
                    nombre: sp.nombre.clone(),
                    objetivo: obj,
                    resultado,
                });
            }
        }
    }
    // Informe.
    let mut txt = String::new();
    let mut por_clase: std::collections::BTreeMap<&str, (usize, usize)> = Default::default();
    for f in &filas {
        let e = por_clase.entry(f.clase).or_default();
        e.0 += 1;
        if f.resultado.is_ok() {
            e.1 += 1;
        }
    }
    for (c, (t, ok)) in &por_clase {
        txt += &format!("{c}: {ok}/{t} bien\n");
    }
    let malas: Vec<&Fila> = filas.iter().filter(|f| f.resultado.is_err()).collect();
    for f in &malas {
        txt += &format!(
            "MAL {} — {} ({}) sobre {}: {}\n",
            f.clase,
            f.nombre,
            f.hechizo,
            f.objetivo,
            f.resultado.as_ref().unwrap_err()
        );
    }
    println!("{txt}");
    let _ = std::fs::write(std::env::temp_dir().join("coverao-hechizos-por-clase.txt"), &txt);
    assert!(malas.is_empty(), "{} pruebas fallaron:\n{txt}", malas.len());
}

/// Cada hechizo que tiene alguna criatura en `NPCs.dat` (`SpN=`), tirado por una criatura sobre
/// un jugador y sobre otra criatura, con el efecto que pide el dato.
#[test]
fn los_hechizos_de_las_criaturas() {
    let mut s = Srv::nuevo("");
    let (c1, a) = s.pj(1, "Victima", class::GUERRERO);
    let pa = s.libre(5, (50, 50), &[]);
    s.llevar(a, pa);
    {
        let u = &mut s.w.users[a as usize];
        u.stats.max_hp = 30000;
        u.stats.user_atributos_backup = u.stats.user_atributos;
    }
    // Los que no tienen efecto contra un objetivo (se informan aparte): 61 Señal a tu mascota y
    // 62 Detectar invisibilidad (el servidor no los aplica en criaturas).
    let sin_efecto = [61i16, 62];
    let mut usados: Vec<i16> = Vec::new();
    let dat = s.w.data.npcs_dat.as_ref().unwrap();
    for i in 1..=1000 {
        let sec = format!("NPC{i}");
        for k in 1..=10 {
            let h = vb6compat::strings::val(&dat.get_value(&sec, &format!("Sp{k}"))) as i16;
            if h > 0 && !usados.contains(&h) {
                usados.push(h);
            }
        }
    }
    usados.sort();
    assert!(usados.len() > 15, "hechizos de criaturas: {usados:?}");
    let mut mal = Vec::new();
    for h in usados {
        if sin_efecto.contains(&h) {
            continue;
        }
        let sp = s.w.data.spells.get(h as i32).unwrap().clone();
        // Sobre el jugador.
        sanar(&mut s, a, pa);
        if sp.sube_h_p == 1 {
            s.w.users[a as usize].stats.min_hp = 100;
        }
        let q = s.libre(5, (pa.x + 2, pa.y), &[(pa.x, pa.y)]);
        let ni = s.w.spawn_npc(522, q, false, false).unwrap();
        s.w.npcs[ni as usize].can_attack = 1;
        let antes = estado_user(&s, a);
        s.w.npc_lanza_spell_sobre_user(ni, a, h).unwrap();
        let v = s.drain(c1);
        let despues = estado_user(&s, a);
        // Con mucha vida no muere; el daño de criatura no pasa por las comprobaciones de ataque.
        if let Some(Err(m)) = esperado_user(&sp, &antes, &despues) {
            mal.push(format!("{} ({h}) sobre jugador: {m}; mensajes: {v:?}", sp.nombre));
        }
        // Sobre otra criatura: sólo los de daño y parálisis (`NpcLanzaSpellSobreNpc`).
        if sp.sube_h_p == 2 || sp.paraliza == 1 || sp.inmoviliza == 1 {
            let q2 = s.libre(5, (pa.x - 2, pa.y), &[(pa.x, pa.y), (q.x, q.y)]);
            let n2 = s.w.spawn_npc(522, q2, false, false).unwrap();
            {
                let n = &mut s.w.npcs[n2 as usize];
                n.stats.max_hp = 30000;
                n.stats.min_hp = 30000;
            }
            s.w.npcs[ni as usize].can_attack = 1;
            s.w.npc_lanza_spell_sobre_npc(ni, n2, h).unwrap();
            let n = &s.w.npcs[n2 as usize];
            if sp.sube_h_p == 2 && n.stats.min_hp >= 30000 {
                mal.push(format!("{} ({h}) sobre criatura: no dañó", sp.nombre));
            }
            if (sp.paraliza == 1 || sp.inmoviliza == 1) && n.flags.paralizado == 0 && n.flags.inmovilizado == 0 {
                mal.push(format!("{} ({h}) sobre criatura: no paralizó", sp.nombre));
            }
            s.w.quitar_npc(n2);
        }
        s.w.quitar_npc(ni);
    }
    assert!(mal.is_empty(), "{} fallas:\n{}", mal.len(), mal.join("\n"));
}

/// D-291: el veneno de los hechizos pega en las criaturas (antes sólo quedaba la marca), se
/// termina solo y no mata; en los jugadores la fuerza del veneno multiplica el daño.
#[test]
fn el_veneno_pega_en_criaturas_y_tiene_fuerza() {
    let mut s = Srv::nuevo("");
    let p = s.libre(5, (50, 50), &[]);
    let ni = s.w.spawn_npc(522, p, false, false).unwrap();
    {
        let n = &mut s.w.npcs[ni as usize];
        n.stats.max_hp = 1000;
        n.stats.min_hp = 1000;
        n.flags.envenenado = 5; // Veneno crítico
        n.contadores.veneno_restante = ao_game::ai_npc::VENENO_NPC_TICS;
    }
    for _ in 0..ao_game::ai_npc::VENENO_NPC_TICS + 2 {
        s.w.efecto_veneno_npc(ni);
    }
    let n = &s.w.npcs[ni as usize];
    // 10 golpes de 5..25 + 25 (2,5 % de 1000): entre 300 y 500 de daño.
    assert!((500..=700).contains(&n.stats.min_hp), "vida tras el veneno: {}", n.stats.min_hp);
    assert_eq!(n.flags.envenenado, 0, "el veneno se termina solo");
    // No mata.
    let n = &mut s.w.npcs[ni as usize];
    n.stats.min_hp = 3;
    n.flags.envenenado = 5;
    n.contadores.veneno_restante = ao_game::ai_npc::VENENO_NPC_TICS;
    for _ in 0..40 {
        s.w.efecto_veneno_npc(ni);
    }
    assert_eq!(s.w.npcs[ni as usize].stats.min_hp, 1);
    assert!(s.w.npcs[ni as usize].flags.npc_active);
}
