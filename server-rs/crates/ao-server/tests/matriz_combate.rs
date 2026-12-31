//! Paso 1.3 de `docs-migracion/PLAN-COMBATE.md`: matriz de enfrentamientos 1 vs 1.
//!
//! Simulador de duelos sobre el mundo real (`Servidor/` con `datos-editados/` encima, como se
//! despliega) que usa **sólo el camino de los paquetes** del cliente: `Walk`, `ChangeHeading`,
//! `Attack`, `CastSpell` + `WorkLeftClick` (Magia), `WorkLeftClick` (Proyectiles), `UseItem`
//! (pociones y pergaminos) y `EquipItem`, con el reloj simulado (`GetTickCount`), los
//! intervalos de `Server.ini` y los timers del servidor (`GameTimer` cada 40 ms y
//! `Auditoria`/`PasarSegundo` cada segundo).
//!
//! - `cargo test -p ao-server --test matriz_combate` corre la prueba rápida (`humo_*`).
//! - La matriz completa (ignorada por defecto, unos minutos en release):
//!   `cargo test --release -p ao-server --test matriz_combate -- --ignored --nocapture matriz_completa`
//!   Variables: `MATRIZ_REPS` (20), `MATRIZ_HILOS` (3), `MATRIZ_NIVELES` ("1,15,30,40,50"),
//!   `MATRIZ_SALIDA` (archivo Markdown con las tablas; por defecto en el directorio temporal),
//!   `MATRIZ_HABILIDADES=1` (aprenden y usan las habilidades de su nivel, D-627),
//!   `MATRIZ_EFECTOS=35` o `doble` (con las pociones de fuerza y agilidad tomadas, D-573),
//!   `MATRIZ_TOPE_S` (300 s de juego por duelo), `MATRIZ_SIN_NUDILLOS=1` (no usa nudillos, D-390).
//! - `catalogo_de_tiendas` (ignorado) lista el equipo y los hechizos elegidos por clase y nivel.
//!
//! Supuestos (también en `docs-migracion/MATRIZ-COMBATE.md`):
//! - Atributos de creación: 40 puntos sobre base 6 (D-079): los cuerpo a cuerpo F18 A18 C18
//!   I10 Car6, los de magia I18 A18 C18 F10 Car6, más el modificador de raza.
//! - Skills de combate (Tácticas, Armas, Artes, Apuñalar, Arrojadizas, Proyectiles, Escudos,
//!   Magia, Resistencia, Meditar) en el tope del nivel (`LevelSkill`), como quien las subió.
//! - Equipo: lo mejor que vende algún comerciante del mundo cargado o que se fabrica (herrería,
//!   carpintería y sastrería: armas, armaduras, cascos y escudos, PLAN-EQUIPAMIENTO) y que el
//!   equipar real (`EquipItem`) le deja usar a esa clase, raza y nivel (sin objetos de facción).
//!   Con `MATRIZ_SOLO_TIENDA=1`, sólo lo que se vende (como antes del paso 2.5).
//! - Hechizos: aprende (con `UseItem`) los pergaminos de daño que se venden y usa el que más
//!   daño hace en 5 lanzamientos con el maná lleno, entre los que su skill de Magia permite.
//! - Pelean en una zona de pelea (trigger 6) para que no cuenten bandos ni ciudades.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use ao_data::consts::{class, heading, level_skill, obj_type as ot, race, skill};
use ao_data::maps::WorldPos;
use ao_game::user::UserObj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;
use vb6compat::rnd::VbRng;

// ------------------------------------------------------------------ mundo

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-matriz-datos-{}", std::process::id()));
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
    /// Con qué porcentaje de vida toman la roja y se curan entre ellos.
    cuidado: (i32, i32),
    w: World,
    save: PathBuf,
    reloj: Arc<AtomicU32>,
    /// Contador para cuentas, nombres y conexiones únicas.
    n: u32,
    cat: Catalogo,
    arena: (WorldPos, WorldPos),
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

/// Lo que se puede comprar: objetos que tiene algún comerciante del mundo cargado.
#[derive(Default, Clone)]
struct Catalogo {
    armas: Vec<i16>,
    /// Nudillos (`ObjType=46`, D-390); `MATRIZ_SIN_NUDILLOS=1` los deja afuera.
    nudillos: Vec<i16>,
    arcos: Vec<i16>,
    flechas: Vec<i16>,
    armaduras: Vec<i16>,
    cascos: Vec<i16>,
    escudos: Vec<i16>,
    anillos: Vec<i16>,
    pergaminos: Vec<i16>,
    roja: i16,
    azul: i16,
}

/// Mensajes del servidor que le importan al simulador.
#[derive(Default)]
struct Paquetes {
    consola: Vec<String>,
    golpes: Vec<i16>,
    fallos: u32,
    bloqueos: u32,
}

impl Srv {
    fn nuevo(id: u32) -> Srv {
        let save = std::env::temp_dir().join(format!(
            "coverao-matriz-{}-{id}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\n{}\n",
            datos_combinados(),
            save,
            // `MATRIZ_COMPAT="criaturas_astutas = false;..."`: para comparar con y sin una opción.
            std::env::var("MATRIZ_COMPAT").unwrap_or_default().replace(';', "\n")
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let mut w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        let r = Arc::new(AtomicU32::new(1_000_000));
        let c = r.clone();
        w.ticks = Box::new(move || c.load(Ordering::SeqCst));
        let cat = catalogo(&w);
        let mut s = Srv {
            w,
            save,
            reloj: r,
            n: 0,
            cat,
            cuidado: (65, 60),
            arena: (WorldPos::default(), WorldPos::default()),
        };
        s.arena = s.preparar_arena();
        s
    }

    fn ahora(&self) -> u32 {
        self.reloj.load(Ordering::SeqCst)
    }

    /// Paquetes que recibió `conn` (los demás se descartan).
    fn drain(&mut self, conns: &[i32]) -> BTreeMap<i32, Paquetes> {
        let mut out: BTreeMap<i32, Paquetes> = BTreeMap::new();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if conns.contains(&k) => {
                    let p = out.entry(k).or_default();
                    let mut r = Reader::new(&b);
                    while let Ok(Some(x)) = ServerPacket::decode(&mut r) {
                        match x {
                            ServerPacket::ConsoleMsg { chat, .. } => p.consola.push(chat),
                            ServerPacket::UserHittedUser { damage, .. } => p.golpes.push(damage),
                            ServerPacket::UserSwing => p.fallos += 1,
                            ServerPacket::BlockedWithShieldOther => p.bloqueos += 1,
                            _ => {}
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
    }

    /// Zona de pelea: dos baldosas libres a 6 de distancia en una fila de 9 libres de un mapa
    /// inseguro, sin NPCs cerca, con el trigger 6 (como las arenas) en un rectángulo 11x5.
    fn preparar_arena(&mut self) -> (WorldPos, WorldPos) {
        let w = &self.w;
        let mut elegido = None;
        'mapas: for m in 1..=w.num_maps() {
            let Ok(info) = w.map_info(m) else { continue };
            if !info.pk || info.magia_sin_efecto > 0 {
                continue;
            }
            for y in 20..=80 {
                for x in 20..=80 {
                    let ok = (-5..=5).all(|dx| {
                        (-2..=2).all(|dy| {
                            w.legal_pos(m, x + dx, y + dy, false, true).unwrap_or(false)
                                && w.tile(m, x + dx, y + dy).map(|t| t.trigger == 0).unwrap_or(false)
                        })
                    });
                    if ok {
                        elegido = Some(WorldPos { map: m, x, y });
                        break 'mapas;
                    }
                }
            }
        }
        let c = elegido.expect("sin lugar para la arena");
        // Sin NPCs en el mapa (ni que caminen hasta la arena).
        for i in 1..=self.w.last_npc {
            let n = &self.w.npcs[i as usize];
            if n.flags.npc_active && n.pos.map == c.map {
                self.w.quitar_npc(i);
            }
        }
        for dx in -5..=5 {
            for dy in -2..=2 {
                self.w.tile_mut(c.map, c.x + dx, c.y + dy).unwrap().trigger = 6;
            }
        }
        (
            WorldPos { x: c.x - 3, ..c },
            WorldPos { x: c.x + 3, ..c },
        )
    }

    /// Personaje nuevo creado como lo crea el cliente y subido a `nivel` con `CheckUserLevel`.
    fn pj(&mut self, clase: u8, raza: u8, nivel: u8) -> (i32, i32, i16) {
        self.n += 1;
        let n = self.n;
        let letras = |mut v: u32| {
            let mut s = String::new();
            for _ in 0..6 {
                s.push((b'a' + (v % 26) as u8) as char);
                v /= 26;
            }
            s
        };
        let cuenta = format!("cta{}", letras(n));
        let nombre = format!("Duelo{}", letras(n));
        let (c1, c2) = (2 * n as i32 + 1000, 2 * n as i32 + 1001);
        let ip = |c: i32| format!("10.{}.{}.{}", (c >> 16) & 255, (c >> 8) & 255, c & 255);
        self.w.accept(c1, &ip(c1));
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
        self.drain(&[]);
        self.w.accept(c2, &ip(c2));
        // `ResetUserSlot` no limpia MaxMAN/MinMAN (VB6 TCP.bas:1308 `ResetBasicUserInfo`) y
        // `ConnectNewUser` no los pone para Paladín, Ladrón, Gladiador, Mercenario y los
        // trabajadores: heredarían el maná del que usó el slot antes. Se arranca de un slot
        // limpio, como el primer personaje del servidor (ver MATRIZ-COMBATE.md).
        if let Some(&slot) = self.w.sock_slots.get(&c2) {
            let st = &mut self.w.users[slot as usize].stats;
            st.max_man = 0;
            st.min_man = 0;
        }
        self.enviar(
            c2,
            &ClientPacket::ConnectAccount {
                user_name: cuenta.clone(),
                user_password: "clave".into(),
            },
        );
        let magico = es_magico(clase);
        let (f, a, co, i) = if magico { (10, 18, 18, 18) } else { (18, 18, 18, 10) };
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.clone(),
                account: cuenta,
                race: raza,
                gender: 1,
                class: clase,
                skills: [0u8; 27],
                homeland: 1,
                fuerza: f,
                agilidad: a,
                carisma: 6,
                constitucion: co,
                inteligencia: i,
                cabeza: 1,
            },
        );
        self.drain(&[]);
        let ui = *self
            .w
            .sock_slots
            .get(&c2)
            .unwrap_or_else(|| panic!("no se creó {nombre} ({clase}/{raza})"));
        assert!(self.w.users[ui as usize].flags.user_logged, "{nombre} no entró");
        while self.w.users[ui as usize].stats.elv < nivel {
            let st = &mut self.w.users[ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(ui);
        }
        let tope = level_skill(nivel).min(100) as u8;
        {
            let u = &mut self.w.users[ui as usize];
            for sk in [
                skill::TACTICAS,
                skill::ARMAS,
                skill::ARTES,
                skill::APUNALAR,
                skill::ARROJADIZAS,
                skill::PROYECTILES,
                skill::DEFENSA_ESCUDOS,
                skill::MAGIA,
                skill::RESISTENCIA,
                skill::MEDITAR,
            ] {
                u.stats.user_skills[(sk - 1) as usize] = tope;
            }
            u.stats.skill_pts = 0;
            // `MATRIZ_EFECTOS=35` o `doble` (D-573): con las pociones de fuerza y agilidad ya tomadas,
            // hasta 35 o hasta el doble de la propia.
            if let Ok(v) = std::env::var("MATRIZ_EFECTOS") {
                for i in [0, 1] {
                    let propia = u.stats.user_atributos[i];
                    u.stats.user_atributos[i] = if v == "doble" { (2 * propia).min(35) } else { 35 };
                }
            }
            u.flags.modo_combate = true;
            u.flags.seguro = false;
        }
        self.drain(&[]);
        (c1, c2, ui)
    }

    /// Desconecta a los dos. Cerrar la conexión deja el cuerpo `IntervaloCerrarConexion`
    /// segundos en el mapa (`CerrarUsuario`): se adelanta la cuenta para que no quede en la
    /// arena (si quedara, al irse borraría de la baldosa al que esté parado ahí).
    fn cerrar(&mut self, c1: i32, c2: i32) {
        let ui = self.w.sock_slots.get(&c2).copied();
        self.w.closed(c2);
        if let Some(ui) = ui {
            for _ in 0..3 {
                if !self.w.users[ui as usize].flags.user_logged {
                    break;
                }
                self.w.users[ui as usize].counters.salir = 1;
                self.w.pasar_segundo();
                self.drain(&[]);
            }
            assert!(!self.w.users[ui as usize].flags.user_logged, "no se desconectó");
        }
        self.w.closed(c1);
        self.drain(&[]);
    }

    /// Vacía el inventario (desequipando lo que tenga puesto).
    fn vaciar(&mut self, ui: i16) {
        for slot in 1..=ao_data::consts::MAX_INVENTORY_SLOTS {
            if self.w.users[ui as usize].invent.object[(slot - 1) as usize].equipped == 1 {
                let _ = self.w.desequipar(ui, slot);
            }
        }
        let inv = &mut self.w.users[ui as usize].invent;
        for o in inv.object.iter_mut() {
            *o = UserObj::default();
        }
        inv.nro_items = 0;
    }

    fn poner(&mut self, ui: i16, slot: u8, obj: i16, amount: i16) {
        let inv = &mut self.w.users[ui as usize].invent;
        inv.object[(slot - 1) as usize] = UserObj {
            obj_index: obj,
            amount,
            equipped: 0,
            prob_tirar: 0,
        };
        inv.nro_items += 1;
    }

    /// Prueba los candidatos de mejor a peor con `EquipItem` en `slot` y deja el primero que
    /// el juego deja equipar.
    fn equipar_mejor(&mut self, conn: i32, ui: i16, slot: u8, candidatos: &[i16]) -> i16 {
        for &oi in candidatos {
            self.poner(ui, slot, oi, 1);
            self.enviar(conn, &ClientPacket::EquipItem { item_slot: slot });
            if self.w.users[ui as usize].invent.object[(slot - 1) as usize].equipped == 1 {
                self.drain(&[]);
                return oi;
            }
            let inv = &mut self.w.users[ui as usize].invent;
            inv.object[(slot - 1) as usize] = UserObj::default();
            inv.nro_items -= 1;
        }
        self.drain(&[]);
        0
    }
}

fn es_magico(clase: u8) -> bool {
    [
        class::MAGO,
        class::CLERIGO,
        class::DRUIDA,
        class::BARDO,
        class::NIGROMANTE,
    ]
    .contains(&clase)
}

fn catalogo(w: &World) -> Catalogo {
    let mut vendidos = BTreeSet::new();
    for i in 1..=w.last_npc {
        let n = &w.npcs[i as usize];
        if n.flags.npc_active && n.comercia == 1 {
            for o in n.invent.object.iter() {
                if o.obj_index > 0 {
                    vendidos.insert(o.obj_index);
                }
            }
        }
    }
    // Paso 2.5 (PLAN-EQUIPAMIENTO): desde nivel 30 lo mejor se fabrica. Sólo armas y
    // ropa (las flechas y pociones fabricadas quedan afuera para no cambiar el resto).
    if std::env::var("MATRIZ_SOLO_TIENDA").map_or(true, |v| v != "1") {
        let d = &w.data;
        for &oi in d.armas_herrero.iter().chain(&d.armaduras_herrero).chain(&d.obj_carpintero).chain(&d.obj_sastre) {
            if let Ok(o) = w.obj(oi) {
                let arma_comun = o.obj_type == ot::OT_WEAPON && (o.sub_tipo == 0 || o.proyectil == 1);
                if (arma_comun && o.max_hit < 1000) || o.obj_type == ot::OT_ARMADURA || o.obj_type == ot::OT_NUDILLOS {
                    vendidos.insert(oi);
                }
            }
        }
    }
    let mut c = Catalogo::default();
    let prom = |a: i16, b: i16| a as i32 + b as i32;
    let mut rojas = Vec::new();
    let mut azules = Vec::new();
    for &oi in &vendidos {
        let Ok(o) = w.obj(oi) else { continue };
        if o.real > 0 || o.caos > 0 || o.milicia > 0 || o.newbie == 1 {
            continue;
        }
        match o.obj_type {
            ot::OT_WEAPON if o.proyectil == 1 => c.arcos.push(oi),
            // Las arrojadizas (shuriken, jabalina...) no pegan con `Attack` (D-165).
            ot::OT_WEAPON if w.opts.arrojadizas && ao_game::arrojadizas::es_arrojadiza(o) => {}
            ot::OT_WEAPON => c.armas.push(oi),
            ot::OT_NUDILLOS => c.nudillos.push(oi),
            ot::OT_FLECHAS => c.flechas.push(oi),
            // En este obj.dat cascos y escudos son `ObjType=3` con `SubTipo` 1 y 2.
            ot::OT_ARMADURA if o.sub_tipo == 1 => c.cascos.push(oi),
            ot::OT_ARMADURA if o.sub_tipo == 2 => c.escudos.push(oi),
            ot::OT_ARMADURA => c.armaduras.push(oi),
            ot::OT_CASCO => c.cascos.push(oi),
            ot::OT_ESCUDO => c.escudos.push(oi),
            ot::OT_ANILLO | ot::OT_ANILLOS
                if o.defensa_magica_max > 0 || o.resistencia_magica > 0 =>
            {
                c.anillos.push(oi)
            }
            ot::OT_PERGAMINOS => c.pergaminos.push(oi),
            ot::OT_POCIONES if o.tipo_pocion == 3 => rojas.push((prom(o.min_modificador, o.max_modificador), oi)),
            ot::OT_POCIONES if o.tipo_pocion == 4 => azules.push((o.valor, oi)),
            _ => {}
        }
    }
    // La roja más barata que cura lo de siempre (la que se compra de a cientos).
    rojas.sort();
    c.roja = rojas.first().map(|x| x.1).unwrap_or(38);
    azules.sort();
    c.azul = azules.first().map(|x| x.1).unwrap_or(37);
    // A igual defensa o golpe, el más barato (antes ganaba el más caro: con los trajes de
    // fiesta a la par de la Armadura de Cuero, el nivel 1 vestía el Traje de Duque).
    let defensa = |oi: &i16| {
        let o = w.obj(*oi).unwrap();
        (
            -(prom(o.min_def, o.max_def) * 10
                + o.resistencia_magica as i32 * 10
                + prom(o.defensa_magica_min, o.defensa_magica_max) * 10),
            o.valor,
        )
    };
    let golpe = |oi: &i16| {
        let o = w.obj(*oi).unwrap();
        (-(prom(o.min_hit, o.max_hit) * 10), o.valor)
    };
    c.armas.sort_by_key(golpe);
    c.nudillos.sort_by_key(golpe);
    c.arcos.sort_by_key(golpe);
    c.flechas.sort_by_key(golpe);
    c.armaduras.sort_by_key(defensa);
    c.cascos.sort_by_key(defensa);
    c.escudos.sort_by_key(defensa);
    c.anillos.sort_by_key(defensa);
    c
}

// ------------------------------------------------------------------ luchadores

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rol {
    /// Camina hasta quedar al lado y pega.
    CuerpoACuerpo,
    /// Pega cuando está al lado y además tira su hechizo cuando el intervalo y el maná dan.
    Hibrido,
    /// Tira el hechizo de daño desde donde está; sin maná camina y pega.
    Mago,
    /// Dispara flechas desde lejos; sin flechas camina y pega.
    Arquero,
}

#[derive(Clone, Debug, Default)]
struct Equipo {
    arma: i16,
    armadura: i16,
    casco: i16,
    escudo: i16,
    anillo: i16,
    flechas: i16,
    /// Slot (1..=35) y número del hechizo de daño elegido.
    hechizo: Option<(u8, i16)>,
    /// Hechizos aprendidos.
    aprendidos: usize,
}

struct Luchador {
    c1: i32,
    conn: i32,
    ui: i16,
    rol: Rol,
    eq: Equipo,
    slot_roja: u8,
    slot_azul: u8,
    slot_flechas: u8,
    costo_hechizo: i16,
    ultimo_paso: u32,
    ultima_pocion: u32,
    /// Hechizo de apoyo de este tick (casilla, baldosa y maná), en lugar del de daño.
    apoyo: Option<(u8, WorldPos, i16)>,
    /// Está saliendo de donde va a caer algo (D-536).
    esquiva: bool,
    st: Medida,
}

/// Lo que se mide de cada luchador en un duelo.
#[derive(Clone, Debug, Default)]
struct Medida {
    golpes_ok: u32,
    golpes_fallados: u32,
    bloqueados: u32,
    dano_golpes: i64,
    dano_hechizos: i64,
    dano_apunalar: i64,
    hechizos_ok: u32,
    hechizos_intentos: u32,
    mana_usado: i64,
    pociones_rojas: u32,
    pociones_azules: u32,
    flechas_gastadas: i64,
    disparos: u32,
    /// Vida perdida (suma de bajadas de MinHP entre ticks).
    vida_perdida: i64,
    /// Golpes con daño 0 o negativo informado.
    dano_no_positivo: u32,
    /// Hechizos de daño que quitaron 0.
    hechizos_cero: u32,
    /// Veces que tuvo que volver a equiparse el arma (lo desarmaron).
    reequipos: u32,
    /// Veces que desarmó al rival.
    desarmes: u32,
    /// Acciones rechazadas por falta de stamina.
    sin_stamina: u32,
    max_golpe: i32,
    max_hechizo: i32,
    /// Mensajes de consola raros (no esperados) con su cantidad.
    raros: BTreeMap<String, u32>,
    /// HP máxima al empezar.
    max_hp: i32,
    max_man: i32,
}

const SLOT_ARMA: u8 = 1;
const SLOT_ARMADURA: u8 = 2;
const SLOT_CASCO: u8 = 3;
const SLOT_ESCUDO: u8 = 4;
const SLOT_ANILLO: u8 = 5;
const SLOT_FLECHAS: u8 = 6;
const SLOT_ROJA: u8 = 7;
const SLOT_AZUL: u8 = 8;
const SLOT_PERGAMINO: u8 = 9;

fn rol_de(clase: u8, eq: &Equipo) -> Rol {
    if eq.flechas > 0 && clase == class::CAZADOR {
        return Rol::Arquero;
    }
    match (clase, eq.hechizo.is_some()) {
        (class::MAGO | class::NIGROMANTE | class::DRUIDA, true) => Rol::Mago,
        (_, true) => Rol::Hibrido,
        _ => Rol::CuerpoACuerpo,
    }
}

impl Srv {
    /// Usa cada pergamino (`UseItem`) y devuelve los que el juego no le dejó aprender.
    fn aprender(&mut self, conn: i32, ui: i16, pergaminos: &[i16]) -> Vec<i16> {
        let mut no = Vec::new();
        for &p in pergaminos {
            // `IntervaloUserPuedeUsar`: 20 usos seguidos antes de tiempo patean.
            self.reloj.fetch_add(200, Ordering::SeqCst);
            self.poner(ui, SLOT_PERGAMINO, p, 1);
            self.enviar(conn, &ClientPacket::UseItem { slot: SLOT_PERGAMINO });
            let inv = &mut self.w.users[ui as usize].invent;
            if inv.object[(SLOT_PERGAMINO - 1) as usize].obj_index != 0 {
                inv.object[(SLOT_PERGAMINO - 1) as usize] = UserObj::default();
                inv.nro_items -= 1;
                no.push(p);
            }
            self.drain(&[]);
        }
        no
    }

    /// Crea, equipa y le enseña los hechizos a un luchador.
    fn luchador(&mut self, clase: u8, raza: u8, nivel: u8) -> Luchador {
        let (c1, conn, ui) = self.pj(clase, raza, nivel);
        self.vaciar(ui);
        let cat = self.cat.clone();
        let mut eq = Equipo::default();
        // D-512: los manuales de caza de su nivel (sólo cuentan contra criaturas).
        if self.w.users[ui as usize].stats.max_man == 0 {
            self.w.users[ui as usize].stats.tecnica_caza = (nivel / 5).min(10);
        }
        // Hechizos: los pergaminos de daño que se venden, con `UseItem` (todos no: con el libro
        // lleno, el 36.º da error 9 en `AgregarHechizo` y patea, como en el VB6).
        if self.w.users[ui as usize].stats.max_man > 0 {
            let w = &self.w;
            let de_dano: Vec<i16> = cat
                .pergaminos
                .iter()
                .copied()
                .filter(|&p| {
                    let h = w.obj(p).unwrap().hechizo_index;
                    w.data.spells.get(h as i32).is_ok_and(|sp| sp.sube_h_p == 2)
                })
                .collect();
            self.aprender(conn, ui, &de_dano);
        }
        if std::env::var("MATRIZ_HABILIDADES").is_ok_and(|v| v == "1") {
            let habilidades: Vec<i16> = cat.pergaminos.iter().copied().filter(|&p| self.habilidad_de(p).is_some()).collect();
            self.aprender(conn, ui, &habilidades);
        }
        let u = &self.w.users[ui as usize];
        let magia = u.stats.user_skills[(skill::MAGIA - 1) as usize] as i16;
        let mut mejor: Option<(i32, u8, i16)> = None;
        for (i, &h) in u.stats.user_hechizos.iter().enumerate() {
            if h <= 0 {
                continue;
            }
            eq.aprendidos += 1;
            let Ok(sp) = self.w.data.spells.get(h as i32) else { continue };
            let a_usuarios = sp.target == 1 || sp.target == 3;
            if sp.sube_h_p != 2
                || !a_usuarios
                || sp.min_skill > magia
                || sp.mana_de(u.clase) > u.stats.max_man
                || sp.sta_requerido > u.stats.max_sta
                || sp.need_anillo > 0
                || sp.metamorfosis == 1
            {
                continue;
            }
            // Daño de los primeros 5 lanzamientos con el maná lleno (un jugador no abre con un
            // hechizo que le vacía el maná de una vez si tiene otro que puede repetir).
            let prom = sp.min_h_p as i32 + sp.max_h_p as i32;
            let veces = (u.stats.max_man as i32 / (sp.mana_de(u.clase) as i32).max(1)).min(5);
            let prom = prom * veces * 1000 + prom;
            if mejor.map_or(true, |(p, _, _)| prom > p) {
                mejor = Some((prom, (i + 1) as u8, h));
            }
        }
        eq.hechizo = mejor.map(|(_, s, h)| (s, h));
        let costo = eq
            .hechizo
            .map(|(_, h)| self.w.data.spells.get(h as i32).unwrap().mana_de(clase as i32))
            .unwrap_or(0);
        // Arco y flechas para el cazador; arma de mano para los demás (el mago, el báculo que
        // más daño mágico le da; el asesino, la mejor que apuñala).
        let mut armas = cat.armas.clone();
        if matches!(clase, class::MAGO | class::DRUIDA | class::NIGROMANTE) {
            // D-500: también Druida y Nigromante pelean con el báculo de más daño mágico
            // (`EfectoMagico=14`, D-251); antes se miraba un campo que ningún objeto tiene y
            // salían a pelear con una espada o con el báculo de la tienda.
            let w = &self.w;
            armas.sort_by_key(|oi| {
                let o = w.obj(*oi).unwrap();
                let dm = if o.efecto_magico == ao_data::objs::efecto_magico::DANO_MAGICO { o.cuanto_aumento as i32 } else { 0 };
                -(dm * 100 + o.min_hit as i32 + o.max_hit as i32)
            });
        } else if clase == class::ASESINO {
            let w = &self.w;
            armas.sort_by_key(|oi| {
                let o = w.obj(*oi).unwrap();
                -((o.apunala as i32) * 10_000 + o.min_hit as i32 + o.max_hit as i32)
            });
        }
        if clase == class::CAZADOR {
            eq.arma = self.equipar_mejor(conn, ui, SLOT_ARMA, &cat.arcos);
            if eq.arma > 0 {
                // `MATRIZ_FLECHA=1084`: con esa flecha en lugar de la que más pega.
                let pedida: Option<i16> = std::env::var("MATRIZ_FLECHA").ok().and_then(|v| v.parse().ok());
                eq.flechas = self.equipar_mejor(conn, ui, SLOT_FLECHAS, &pedida.map_or(cat.flechas.clone(), |f| vec![f]));
                if eq.flechas > 0 {
                    self.w.users[ui as usize].invent.object[(SLOT_FLECHAS - 1) as usize].amount = 500;
                }
            }
        }
        if eq.arma == 0 {
            eq.arma = self.equipar_mejor(conn, ui, SLOT_ARMA, &armas);
        }
        // D-390: pelea con nudillos si el golpe promedio de la fórmula del servidor
        // (`CalcularDaño`: lucha libre = nudillo + 1..3 por `ModDañoWrestling`) le gana al del
        // arma elegida (con `ModDañoArmas`). Sólo cuerpo a cuerpo (no arqueros). Con
        // `MATRIZ_SIN_NUDILLOS=1`, como antes de D-390 (sólo armas).
        if std::env::var("MATRIZ_SIN_NUDILLOS").map_or(true, |v| v != "1") && eq.flechas == 0 {
            let u = &self.w.users[ui as usize];
            let fuerza = u.stats.user_atributos[(ao_data::consts::attr::FUERZA - 1) as usize];
            let usuario = (u.stats.min_hit as i32 + u.stats.max_hit as i32) / 2;
            let m = *self.w.data.balance.mod_clase(clase);
            let prom = |arma: i32, max: i32, modif: f32| {
                ao_game::combate::formula_dano(arma, max, fuerza, usuario, modif).unwrap_or(0)
            };
            let con_arma = if eq.arma > 0 {
                let o = self.w.obj(eq.arma).unwrap();
                prom((o.min_hit as i32 + o.max_hit as i32) / 2, o.max_hit as i32, m.dano_armas as f32)
            } else {
                prom(2, 3, m.dano_wrestling as f32)
            };
            let mut nudis = cat.nudillos.clone();
            let w = &self.w;
            nudis.sort_by_key(|oi| {
                let o = w.obj(*oi).unwrap();
                -prom((o.min_hit as i32 + o.max_hit as i32) / 2 + 2, o.max_hit as i32 + 3, m.dano_wrestling as f32)
            });
            if let Some(&n) = nudis.iter().find(|&&oi| w.obj(oi).unwrap().min_elv as i32 <= w.users[ui as usize].stats.elv as i32) {
                let o = self.w.obj(n).unwrap();
                let con_nudi = prom((o.min_hit as i32 + o.max_hit as i32) / 2 + 2, o.max_hit as i32 + 3, m.dano_wrestling as f32);
                if con_nudi > con_arma {
                    if eq.arma > 0 {
                        let _ = self.w.desequipar(ui, SLOT_ARMA);
                    }
                    let puesto = self.equipar_mejor(conn, ui, SLOT_ARMA, &[n]);
                    if puesto > 0 {
                        eq.arma = puesto;
                    }
                }
            }
        }
        eq.armadura = self.equipar_mejor(conn, ui, SLOT_ARMADURA, &cat.armaduras);
        eq.casco = self.equipar_mejor(conn, ui, SLOT_CASCO, &cat.cascos);
        eq.escudo = self.equipar_mejor(conn, ui, SLOT_ESCUDO, &cat.escudos);
        // D-505: con `MATRIZ_ANILLOS=1`, cada clase pelea con el anillo que más le sirve; con 2,
        // con los accesorios de nivel 35 a 55 (D-509); con 3, sólo el primer equipo los lleva.
        let modo_anillos = std::env::var("MATRIZ_ANILLOS").unwrap_or_default();
        let anillos = if matches!(modo_anillos.as_str(), "2" | "3") {
            if es_magico(clase) { vec![if nivel >= 50 { 2008 } else { 2002 }] } else { vec![if nivel >= 50 { 2007 } else { 2001 }] }
        } else if !modo_anillos.is_empty() {
            let anillo: &[i16] = match clase {
                class::CAZADOR => &[738],
                class::ASESINO | class::LADRON => &[739],
                class::GLADIADOR => &[975],
                class::GUERRERO | class::PALADIN | class::MERCENARIO => &[734],
                _ => &[708],
            };
            anillo.to_vec()
        } else {
            cat.anillos.clone()
        };
        eq.anillo = self.equipar_mejor(conn, ui, SLOT_ANILLO, &anillos);
        let rol = rol_de(clase, &eq);
        let u = &mut self.w.users[ui as usize];
        u.stats.min_hp = u.stats.max_hp;
        u.stats.min_man = u.stats.max_man;
        u.stats.min_sta = u.stats.max_sta;
        u.stats.min_ham = u.stats.max_ham;
        u.stats.min_agu = u.stats.max_agu;
        let st = Medida {
            max_hp: u.stats.max_hp as i32,
            max_man: u.stats.max_man as i32,
            ..Default::default()
        };
        Luchador {
            c1,
            conn,
            ui,
            rol,
            eq,
            slot_roja: SLOT_ROJA,
            slot_azul: SLOT_AZUL,
            slot_flechas: SLOT_FLECHAS,
            costo_hechizo: costo,
            ultimo_paso: 0,
            ultima_pocion: 0,
            apoyo: None,
            esquiva: false,
            st,
        }
    }
}

// ------------------------------------------------------------------ duelo

#[derive(Clone, Debug, Default)]
struct Resultado {
    /// 0 = A, 1 = B, None = nadie murió en el tope.
    ganador: Option<usize>,
    ms: u32,
    m: [Medida; 2],
    eq: [Equipo; 2],
    rol: [Option<Rol>; 2],
}

fn distancia(a: WorldPos, b: WorldPos) -> (i16, i16) {
    (b.x - a.x, b.y - a.y)
}

fn rumbo(dx: i16, dy: i16, eje_x: bool) -> u8 {
    if eje_x {
        if dx > 0 { heading::EAST } else { heading::WEST }
    } else if dy > 0 {
        heading::SOUTH
    } else {
        heading::NORTH
    }
}

const TICK: u32 = 40;
/// El cliente camina una baldosa cada 200 ms (`IntervaloMover`).
const PASO_CLIENTE: u32 = 210;
/// Lo que tarda un jugador en darse cuenta de que le marcaron el piso (ms).
const REACCION: i32 = 500;
/// Pociones cada 250 ms (P-92: lo que dejan `IntervaloPociones` y el cliente nuevo; el `.exe`
/// viejo tomaba una cada 450 ms, `INT_USEITEMU`, Declares.bas:82).
const POCION_CLIENTE: u32 = 250;
/// Pociones de cada color con las que entra al duelo (las que trae un personaje nuevo).
const POCIONES: i16 = 100;

impl Srv {
    /// Lo que hace el cliente de `yo` en este tick.
    /// `LookatTile` mira primero la casilla de abajo: si ahí hay alguien, se clickea la cabeza.
    fn donde_clickear(&self, p: WorldPos) -> u8 {
        let abajo = self.w.tile(p.map, p.x, p.y + 1).is_ok_and(|t| t.npc_index > 0 || t.user_index > 0);
        (p.y - abajo as i16) as u8
    }

    /// ¿Hay algo marcado (hace más de [`REACCION`]) o cayendo en esa baldosa?
    fn en_zona(&self, map: i16, p: (i16, i16)) -> bool {
        let ahora = self.w.tactual();
        self.w.zonas.iter().any(|z| z.map == map && ahora - z.marcada >= REACCION && z.baldosas.contains(&(p.0 as u8, p.1 as u8)))
    }

    /// D-536: si está parado donde cae un ataque, camina hasta la baldosa libre más cercana.
    fn esquivar(&mut self, l: &mut Luchador) {
        let u = &self.w.users[l.ui as usize];
        let p = u.pos;
        l.esquiva = u.flags.paralizado == 0 && u.flags.inmovilizado == 0 && self.en_zona(p.map, (p.x, p.y));
        let t = self.ahora();
        if !l.esquiva || t.wrapping_sub(l.ultimo_paso) < PASO_CLIENTE {
            return;
        }
        // En anchura: (baldosa, primer paso).
        let mut cola = std::collections::VecDeque::from([((p.x, p.y), 0u8)]);
        let mut vistas = vec![(p.x, p.y)];
        while let Some((q, primero)) = cola.pop_front() {
            if primero > 0 && !self.en_zona(p.map, q) {
                self.enviar(l.conn, &ClientPacket::Walk { heading: primero });
                l.ultimo_paso = t;
                return;
            }
            for (h, dx, dy) in [(heading::NORTH, 0, -1), (heading::EAST, 1, 0), (heading::SOUTH, 0, 1), (heading::WEST, -1, 0)] {
                let n = (q.0 + dx, q.1 + dy);
                let libre = self.w.tile(p.map, n.0, n.1).is_ok_and(|t| t.blocked == 0 && t.npc_index == 0 && t.user_index == 0);
                if libre && !vistas.contains(&n) && vistas.len() < 150 {
                    vistas.push(n);
                    cola.push_back((n, if primero > 0 { primero } else { h }));
                }
            }
        }
    }

    /// El hechizo del libro `obj`, si es una habilidad.
    fn habilidad_de(&self, obj: i16) -> Option<i16> {
        let h = self.w.obj(obj).ok()?.hechizo_index;
        self.w.data.spells.get(h as i32).is_ok_and(|s| s.es_habilidad()).then_some(h)
    }

    /// Usa la habilidad que venga al caso, como un jugador atento (`MATRIZ_HABILIDADES=1`): se suelta apenas lo paralizan, se
    /// cura con menos del 60 % de la vida y las demás las usa cuando puede pegar.
    fn usar_habilidades(&mut self, l: &Luchador, a_tiro: bool) {
        let ahora = self.ahora();
        let u = &self.w.users[l.ui as usize];
        let e = &u.habilidades.esperas;
        let listo = |t: u32| ahora.wrapping_sub(t) as i32 >= 0;
        let atado = u.flags.paralizado == 1 || u.flags.inmovilizado == 1;
        let vida = u.stats.min_hp as i32 * 100 / (u.stats.max_hp as i32).max(1);
        let cual = u.stats.user_hechizos.iter().position(|&h| {
            let Ok(s) = self.w.data.spells.get(h as i32) else { return false };
            let a = &s.habilidad;
            if !s.es_habilidad() || e.propias.iter().any(|x| x.0 == h && !listo(x.1)) {
                return false;
            }
            let comun = e.comun.map_or(true, listo);
            if s.remover_paralisis == 1 {
                atado && vida > 45
            } else if a.cura_pct > 0 {
                comun && vida < 60
            } else {
                comun && a_tiro && vida > a.vida_pct + 30
            }
        });
        if let Some(i) = cual {
            self.enviar(l.conn, &ClientPacket::CastSpell { spell: i as u8 + 1 });
            self.enviar(l.conn, &ClientPacket::Work { skill: skill::MAGIA });
        }
    }

    fn actuar(&mut self, l: &mut Luchador, rp: WorldPos, pociones: bool) {
        let t = self.ahora();
        let (mp, hp, max_hp, man) = {
            let u = &self.w.users[l.ui as usize];
            (u.pos, u.stats.min_hp, u.stats.max_hp, u.stats.min_man)
        };
        // Si lo desarmaron (`Desarmar`, Trabajo.bas:1492) vuelve a equiparse, como un jugador.
        for (oi, slot) in [(l.eq.arma, SLOT_ARMA), (l.eq.flechas, SLOT_FLECHAS)] {
            let o = self.w.users[l.ui as usize].invent.object[(slot - 1) as usize];
            if oi > 0 && o.obj_index == oi && o.amount > 0 && o.equipped == 0 {
                self.enviar(l.conn, &ClientPacket::EquipItem { item_slot: slot });
                if slot == SLOT_ARMA {
                    l.st.reequipos += 1;
                }
            }
        }
        if pociones && t.wrapping_sub(l.ultima_pocion) >= POCION_CLIENTE {
            let slot = if (hp as i32) * 100 < max_hp as i32 * self.cuidado.0 {
                Some(l.slot_roja)
            } else if l.eq.hechizo.is_some() && man < l.costo_hechizo.max(1) * 2 {
                Some(l.slot_azul)
            } else {
                None
            };
            if let Some(slot) = slot {
                let antes = self.w.users[l.ui as usize].invent.object[(slot - 1) as usize].amount;
                self.enviar(l.conn, &ClientPacket::UseItem { slot });
                let despues = self.w.users[l.ui as usize].invent.object[(slot - 1) as usize].amount;
                if despues < antes {
                    l.ultima_pocion = t;
                    if slot == l.slot_roja {
                        l.st.pociones_rojas += 1;
                    } else {
                        l.st.pociones_azules += 1;
                    }
                }
            }
        }
        if l.esquiva {
            return;
        }
        let (dx, dy) = distancia(mp, rp);
        let al_lado = dx.abs() + dy.abs() == 1;
        let en_rango = dx.abs() <= 8 && dy.abs() <= 6;
        self.usar_habilidades(l, al_lado || l.rol == Rol::Arquero && en_rango);
        let con_mana = l.apoyo.is_some() || (l.eq.hechizo.is_some() && man >= l.costo_hechizo);
        let flechas = l.eq.flechas > 0
            && self.w.users[l.ui as usize].invent.object[(l.slot_flechas - 1) as usize].amount > 0
            && self.w.users[l.ui as usize].invent.municion_eqp_obj_index > 0;
        let tirar_hechizo = |s: &mut Srv, l: &mut Luchador| {
            let (slot, rp) = match l.apoyo {
                Some((slot, donde, _)) => (slot, donde),
                None => (l.eq.hechizo.unwrap().0, rp),
            };
            let antes = s.w.users[l.ui as usize].counters.timer_lanzar_spell;
            s.enviar(l.conn, &ClientPacket::CastSpell { spell: slot });
            s.enviar(
                l.conn,
                &ClientPacket::WorkLeftClick { x: rp.x as u8, y: s.donde_clickear(rp), skill: skill::MAGIA },
            );
            if s.w.users[l.ui as usize].counters.timer_lanzar_spell != antes {
                l.st.hechizos_intentos += 1;
                if std::env::var("MATRIZ_DEPURAR").is_ok() {
                    let p = s.drain(&[l.conn]);
                    let me = s.w.users[l.ui as usize].pos;
                    for m in p.get(&l.conn).map(|x| x.consola.clone()).unwrap_or_default() {
                        if !m.contains("Nivel") {
                            let t0 = s.w.tile(rp.map, rp.x, rp.y).map(|t| (t.user_index, t.npc_index)).ok();
                            println!("yo {:?} a {:?} (usuario, npc) {t0:?}: {m}", (me.x, me.y), (rp.x, rp.y));
                        }
                    }
                }
            }
        };
        match l.rol {
            Rol::Arquero if flechas => {
                if en_rango {
                    let antes = self.w.users[l.ui as usize].invent.object[(l.slot_flechas - 1) as usize].amount;
                    let ta = self.w.users[l.ui as usize].counters.timer_puede_usar_arco;
                    self.enviar(
                        l.conn,
                        &ClientPacket::WorkLeftClick { x: rp.x as u8, y: self.donde_clickear(rp), skill: skill::PROYECTILES },
                    );
                    let u = &self.w.users[l.ui as usize];
                    let despues = u.invent.object[(l.slot_flechas - 1) as usize].amount;
                    if u.counters.timer_puede_usar_arco != ta {
                        l.st.disparos += 1;
                    }
                    l.st.flechas_gastadas += (antes - despues).max(0) as i64;
                    return;
                }
            }
            Rol::Mago if con_mana && (en_rango || l.apoyo.is_some()) => {
                tirar_hechizo(self, l);
                return;
            }
            _ => {}
        }
        // Cuerpo a cuerpo (y el híbrido, que además tira el hechizo).
        if al_lado {
            let h = rumbo(dx, dy, dx != 0);
            if self.w.users[l.ui as usize].ch.heading != h as i32 {
                self.enviar(l.conn, &ClientPacket::ChangeHeading { heading: h });
            }
            self.enviar(l.conn, &ClientPacket::Attack);
        } else if t.wrapping_sub(l.ultimo_paso) >= PASO_CLIENTE {
            // Se acerca por el eje más largo; si está bloqueado, por el otro.
            let primero = dx.abs() >= dy.abs();
            for eje_x in [primero, !primero] {
                let d = if eje_x { dx } else { dy };
                if d == 0 || (dx.abs() + dy.abs() == 1) {
                    continue;
                }
                let antes = self.w.users[l.ui as usize].pos;
                let va = if eje_x { (antes.x + dx.signum(), antes.y) } else { (antes.x, antes.y + dy.signum()) };
                if self.en_zona(antes.map, va) {
                    continue; // espera a que caiga
                }
                self.enviar(l.conn, &ClientPacket::Walk { heading: rumbo(dx, dy, eje_x) });
                if self.w.users[l.ui as usize].pos != antes {
                    l.ultimo_paso = t;
                    break;
                }
            }
        }
        if con_mana && (l.apoyo.is_some() || l.rol == Rol::Hibrido && en_rango) {
            tirar_hechizo(self, l);
        }
    }

    /// Duelo entre `a` y `b` (ya creados). `semilla` fija el `Rnd` del servidor.
    fn duelo(&mut self, a: &mut Luchador, b: &mut Luchador, semilla: u32, pociones: bool, tope_ms: u32) -> Resultado {
        let (pa, pb) = self.arena;
        self.w.warp_user_char(a.ui, pa.map, pa.x, pa.y, false).unwrap();
        self.w.warp_user_char(b.ui, pb.map, pb.x, pb.y, false).unwrap();
        assert_eq!(self.w.users[a.ui as usize].pos, pa);
        assert_eq!(self.w.users[b.ui as usize].pos, pb);
        for l in [&mut *a, &mut *b] {
            let pos = (l.slot_roja, l.slot_azul);
            let (roja, azul) = (self.cat.roja, self.cat.azul);
            if pociones {
                let cuantas = env_u32("MATRIZ_POCIONES", POCIONES as u32) as i16;
                self.poner(l.ui, pos.0, roja, cuantas);
                self.poner(l.ui, pos.1, azul, cuantas);
            }
            l.ultimo_paso = 0;
            l.ultima_pocion = 0;
        }
        self.w.rng = VbRng::with_seed(semilla);
        // Que no arranquen con los intervalos de haberse equipado.
        self.reloj.fetch_add(5_000, Ordering::SeqCst);
        self.drain(&[]);
        let mut res = Resultado::default();
        let inicio = self.ahora();
        let mut prev_hp = [self.w.users[a.ui as usize].stats.min_hp, self.w.users[b.ui as usize].stats.min_hp];
        let mut prev_man = [self.w.users[a.ui as usize].stats.min_man, self.w.users[b.ui as usize].stats.min_man];
        let mut orden = VbRng::with_seed(semilla ^ 0x5A5A5A);
        let mut ms = 0;
        while ms < tope_ms {
            let t = self.reloj.fetch_add(TICK, Ordering::SeqCst) + TICK;
            ms += TICK;
            self.w.game_timer();
            if (t - inicio) % 1000 < TICK {
                self.w.auditoria_timer();
            }
            // Quién manda primero en el tick, al azar (los dos clientes llegan "a la vez").
            let primero_a = orden.rnd() < 0.5;
            for turno_a in [primero_a, !primero_a] {
                let (yo, rival) = if turno_a { (&mut *a, b.ui) } else { (&mut *b, a.ui) };
                let rp = self.w.users[rival as usize].pos;
                self.actuar(yo, rp, pociones);
            }
            let p = self.drain(&[a.conn, b.conn]);
            for (i, l) in [&mut *a, &mut *b].into_iter().enumerate() {
                if let Some(pq) = p.get(&l.conn) {
                    registrar(&mut l.st, pq);
                }
                let u = &self.w.users[l.ui as usize];
                if u.stats.min_hp < prev_hp[i] {
                    l.st.vida_perdida += (prev_hp[i] - u.stats.min_hp) as i64;
                }
                if u.stats.min_man < prev_man[i] {
                    l.st.mana_usado += (prev_man[i] - u.stats.min_man) as i64;
                }
                prev_hp[i] = u.stats.min_hp;
                prev_man[i] = u.stats.min_man;
            }
            let muerto_a = self.w.users[a.ui as usize].flags.muerto == 1;
            let muerto_b = self.w.users[b.ui as usize].flags.muerto == 1;
            if muerto_a || muerto_b {
                res.ganador = if muerto_a && muerto_b { None } else if muerto_b { Some(0) } else { Some(1) };
                break;
            }
        }
        res.ms = ms;
        res.m = [a.st.clone(), b.st.clone()];
        res.eq = [a.eq.clone(), b.eq.clone()];
        res.rol = [Some(a.rol), Some(b.rol)];
        res
    }

    /// Duelo completo: crea los dos, pelean y se desconectan.
    fn enfrentamiento(&mut self, ca: (u8, u8), cb: (u8, u8), nivel: u8, semilla: u32, pociones: bool, tope_ms: u32) -> Resultado {
        let mut a = self.luchador(ca.0, ca.1, nivel);
        let mut b = self.luchador(cb.0, cb.1, nivel);
        let r = self.duelo(&mut a, &mut b, semilla, pociones, tope_ms);
        self.cerrar(a.c1, a.conn);
        self.cerrar(b.c1, b.conn);
        r
    }
}

/// Mensajes esperados en la consola del atacante (los demás se anotan como raros).
fn esperado(m: &str) -> bool {
    const OK: &[&str] = &[
        "Le has quitado",
        "Has apuñalado",
        "Te ha apuñalado",
        "te ha quitado",
        "Te has curado",
        "Has ganado",
        "Has subido",
        "Tu skill",
        "En ",
        "Has matado",
        "Te ha matado",
        "te ha matado",
        "Has vuelto",
        "Has sanado",
        "porque estas muerto",
        "No has logrado apuñalar",
        "¡¡Debes esperar",
        "Debes esperar",
        "Has sido envenenado",
        "Te has envenenado",
        "Estás envenenado",
        "Has envenenado",
        "Sientes",
        "Te sientes",
        "Has mejorado",
        "Has dejado",
        "Has terminado",
        "Ganaste",
        "Has bebido",
        "Has recuperado",
        "Te has recuperado",
        "estás demasiado",
        "lanzo ",
        "Has lanzado",
        " Nivel ",
        "Estas muerto",
        "Estás muerto",
        "(Dudoso)",
        "Le has causado",
        "te ha curado",
        "Has curado a",
        "restaurado",
        "Tu golpe",
        "Has inmovilizado a",
        "Has paralizado a",
    ];
    OK.iter().any(|k| m.contains(k))
}

fn registrar(st: &mut Medida, p: &Paquetes) {
    for &d in &p.golpes {
        st.golpes_ok += 1;
        st.dano_golpes += d as i64;
        st.max_golpe = st.max_golpe.max(d as i32);
        if d <= 0 {
            st.dano_no_positivo += 1;
        }
    }
    st.golpes_fallados += p.fallos;
    st.bloqueados += p.bloqueos;
    for m in &p.consola {
        if let Some(r) = m.strip_prefix("Le has quitado ") {
            let n: i64 = r.split_whitespace().next().and_then(|x| x.parse().ok()).unwrap_or(0);
            st.hechizos_ok += 1;
            st.dano_hechizos += n;
            st.max_hechizo = st.max_hechizo.max(n as i32);
            if n <= 0 {
                st.hechizos_cero += 1;
            }
        } else if m.contains("Has logrado desarmar") {
            st.desarmes += 1;
        } else if m.contains("muy cansad") {
            st.sin_stamina += 1;
        } else if m.contains("Has apuñalado") {
            let n: i64 = m
                .split_whitespace()
                .filter_map(|x| x.parse().ok())
                .next()
                .unwrap_or(0);
            st.dano_apunalar += n;
        } else if !esperado(m) {
            // Sin números, para agrupar.
            let k: String = m.chars().filter(|c| !c.is_ascii_digit()).take(90).collect();
            *st.raros.entry(k).or_default() += 1;
        }
    }
}

// ------------------------------------------------------------------ agregados e informe

const CLASES_COMBATE: [u8; 12] = [
    class::MAGO,
    class::CLERIGO,
    class::GUERRERO,
    class::ASESINO,
    class::LADRON,
    class::BARDO,
    class::DRUIDA,
    class::GLADIADOR,
    class::PALADIN,
    class::CAZADOR,
    class::MERCENARIO,
    class::NIGROMANTE,
];
const CLASES_TRABAJO: [u8; 6] = [
    class::PESCADOR,
    class::HERRERO,
    class::LENADOR,
    class::MINERO,
    class::CARPINTERO,
    class::SASTRE,
];
const RAZAS: [u8; 6] = [race::HUMANO, race::ELFO, race::DROW, race::GNOMO, race::ENANO, race::ORCO];

fn nombre_clase(c: u8) -> &'static str {
    ao_data::consts::clase_nombre(c)
}

fn nombre_raza(r: u8) -> &'static str {
    match r {
        race::HUMANO => "Humano",
        race::ELFO => "Elfo",
        race::DROW => "Elfo Oscuro",
        race::GNOMO => "Gnomo",
        race::ENANO => "Enano",
        race::ORCO => "Orco",
        _ => "?",
    }
}

fn nombre_obj(w: &World, oi: i16) -> String {
    if oi <= 0 {
        return "—".into();
    }
    w.obj(oi).map(|o| o.name.clone()).unwrap_or_else(|_| format!("#{oi}"))
}

/// Una celda de la matriz: `reps` duelos de A contra B.
#[derive(Clone, Debug, Default)]
struct Celda {
    a: (u8, u8),
    b: (u8, u8),
    nivel: u8,
    pociones: bool,
    duelos: Vec<Resultado>,
}

impl Celda {
    fn victorias_a(&self) -> usize {
        self.duelos.iter().filter(|r| r.ganador == Some(0)).count()
    }
    fn empates(&self) -> usize {
        self.duelos.iter().filter(|r| r.ganador.is_none()).count()
    }
    fn ttk_medio_s(&self) -> Option<f64> {
        let v: Vec<f64> = self.duelos.iter().filter(|r| r.ganador.is_some()).map(|r| r.ms as f64 / 1000.0).collect();
        (!v.is_empty()).then(|| v.iter().sum::<f64>() / v.len() as f64)
    }
    fn ttk_min_s(&self) -> Option<f64> {
        self.duelos.iter().filter(|r| r.ganador.is_some()).map(|r| r.ms as f64 / 1000.0).reduce(f64::min)
    }
    /// Suma de las medidas del lado `i` (0 = A).
    fn suma(&self, i: usize) -> Medida {
        let mut s = Medida::default();
        for r in &self.duelos {
            let m = &r.m[i];
            s.golpes_ok += m.golpes_ok;
            s.golpes_fallados += m.golpes_fallados;
            s.bloqueados += m.bloqueados;
            s.dano_golpes += m.dano_golpes;
            s.dano_hechizos += m.dano_hechizos;
            s.dano_apunalar += m.dano_apunalar;
            s.hechizos_ok += m.hechizos_ok;
            s.hechizos_intentos += m.hechizos_intentos;
            s.mana_usado += m.mana_usado;
            s.pociones_rojas += m.pociones_rojas;
            s.pociones_azules += m.pociones_azules;
            s.flechas_gastadas += m.flechas_gastadas;
            s.disparos += m.disparos;
            s.vida_perdida += m.vida_perdida;
            s.dano_no_positivo += m.dano_no_positivo;
            s.hechizos_cero += m.hechizos_cero;
            s.reequipos += m.reequipos;
            s.desarmes += m.desarmes;
            s.sin_stamina += m.sin_stamina;
            s.max_golpe = s.max_golpe.max(m.max_golpe);
            s.max_hechizo = s.max_hechizo.max(m.max_hechizo);
            s.max_hp = s.max_hp.max(m.max_hp);
            s.max_man = s.max_man.max(m.max_man);
            for (k, v) in &m.raros {
                *s.raros.entry(k.clone()).or_default() += v;
            }
        }
        s
    }
    fn segundos(&self) -> f64 {
        self.duelos.iter().map(|r| r.ms as f64 / 1000.0).sum()
    }
}

fn pct(a: u32, b: u32) -> String {
    if b == 0 { "—".into() } else { format!("{:.0}%", 100.0 * a as f64 / b as f64) }
}

/// Corre `trabajos` en `hilos` mundos en paralelo.
fn correr(trabajos: Vec<Celda>, reps: u32, hilos: usize, tope_ms: u32) -> (Vec<Celda>, Vec<String>) {
    let cola = Arc::new(Mutex::new(trabajos.into_iter().enumerate().collect::<Vec<_>>()));
    let hechas = Arc::new(Mutex::new(Vec::new()));
    let fichas = Arc::new(Mutex::new(BTreeMap::<String, String>::new()));
    let total = cola.lock().unwrap().len();
    let mut hs = Vec::new();
    for h in 0..hilos {
        let cola = cola.clone();
        let hechas = hechas.clone();
        let fichas = fichas.clone();
        hs.push(
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let mut s = Srv::nuevo(h as u32);
                    loop {
                        let Some((i, mut c)) = cola.lock().unwrap().pop() else { break };
                        for rep in 0..reps {
                            let semilla = (i as u32).wrapping_mul(7919).wrapping_add(rep * 104_729 + 17);
                            let r = s.enfrentamiento(c.a, c.b, c.nivel, semilla, c.pociones, tope_ms);
                            if rep == 0 {
                                let mut f = fichas.lock().unwrap();
                                for (lado, eq) in [(c.a, &r.eq[0]), (c.b, &r.eq[1])] {
                                    let clave = format!("{:02}-{:02}-{}", c.nivel, lado.0, lado.1);
                                    f.entry(clave).or_insert_with(|| ficha(&s.w, lado.0, lado.1, c.nivel, eq, &r));
                                }
                            }
                            c.duelos.push(r);
                        }
                        let mut v = hechas.lock().unwrap();
                        v.push(c);
                        if v.len() % 50 == 0 {
                            eprintln!("matriz: {}/{}", v.len(), total);
                        }
                    }
                })
                .unwrap(),
        );
    }
    for h in hs {
        h.join().unwrap();
    }
    let v = std::mem::take(&mut *hechas.lock().unwrap());
    let f = fichas.lock().unwrap().values().cloned().collect();
    (v, f)
}

fn ficha(w: &World, clase: u8, raza: u8, nivel: u8, eq: &Equipo, r: &Resultado) -> String {
    let hechizo = eq
        .hechizo
        .map(|(_, h)| {
            let sp = w.data.spells.get(h as i32).unwrap();
            format!("{} ({}-{}, {} maná)", sp.nombre, sp.min_h_p, sp.max_h_p, sp.mana_requerido)
        })
        .unwrap_or_else(|| "—".into());
    let rol = if r.eq[0].arma == eq.arma && r.eq[0].armadura == eq.armadura { r.rol[0] } else { r.rol[1] };
    let m = if r.eq[0].arma == eq.arma && r.eq[0].armadura == eq.armadura { &r.m[0] } else { &r.m[1] };
    format!(
        "| {nivel} | {} | {} | {:?} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
        nombre_clase(clase),
        nombre_raza(raza),
        rol.unwrap(),
        m.max_hp,
        m.max_man,
        nombre_obj(w, eq.arma),
        nombre_obj(w, eq.flechas),
        nombre_obj(w, eq.armadura),
        nombre_obj(w, eq.casco),
        nombre_obj(w, eq.escudo),
        nombre_obj(w, eq.anillo),
        eq.aprendidos,
        hechizo,
    )
}

#[allow(clippy::format_in_format_args)]
fn informe(celdas: &[Celda], fichas: &[String], niveles: &[u8]) -> String {
    use std::fmt::Write;
    let mut o = String::new();
    let mut por: BTreeMap<(u8, bool, u8, u8), &Celda> = BTreeMap::new();
    for c in celdas {
        if c.a.1 == race::HUMANO && c.b.1 == race::HUMANO {
            por.insert((c.nivel, c.pociones, c.a.0, c.b.0), c);
        }
    }
    let abrev = |c: u8| nombre_clase(c).chars().take(4).collect::<String>();
    for &pociones in &[false, true] {
        for &n in niveles {
            if !por.keys().any(|k| k.0 == n && k.1 == pociones) {
                continue;
            }
            writeln!(o, "\n### Nivel {n}, {} pociones\n", if pociones { "con" } else { "sin" }).unwrap();
            writeln!(o, "% de victorias de la fila contra la columna (empates por tope de tiempo entre paréntesis).\n").unwrap();
            write!(o, "| fila \\ col |").unwrap();
            for &b in &CLASES_COMBATE {
                write!(o, " {} |", abrev(b)).unwrap();
            }
            writeln!(o, " total |").unwrap();
            write!(o, "|---|").unwrap();
            for _ in 0..=CLASES_COMBATE.len() {
                write!(o, "---|").unwrap();
            }
            writeln!(o).unwrap();
            for &a in &CLASES_COMBATE {
                write!(o, "| **{}** |", nombre_clase(a)).unwrap();
                let (mut gan, mut tot) = (0, 0);
                for &b in &CLASES_COMBATE {
                    // Se corre una sola vez cada par (a <= b): la otra mitad es la inversa.
                    let (c, inv) = match (por.get(&(n, pociones, a, b)), por.get(&(n, pociones, b, a))) {
                        (Some(c), _) => (*c, false),
                        (None, Some(c)) => (*c, true),
                        _ => {
                            write!(o, " |").unwrap();
                            continue;
                        }
                    };
                    let d = c.duelos.len();
                    let va = c.victorias_a();
                    let e = c.empates();
                    let v = if inv { d - va - e } else { va };
                    gan += v;
                    tot += d;
                    if e > 0 {
                        write!(o, " {:.0} ({}) |", 100.0 * v as f64 / d as f64, e).unwrap();
                    } else {
                        write!(o, " {:.0} |", 100.0 * v as f64 / d as f64).unwrap();
                    }
                }
                writeln!(o, " {:.0} |", 100.0 * gan as f64 / tot.max(1) as f64).unwrap();
            }
        }
    }
    writeln!(o, "\n## Detalle por enfrentamiento\n").unwrap();
    writeln!(o, "TTK = segundos de juego hasta la muerte (promedio de los duelos con muerte / el más corto). Acierto = golpes o flechas que pegaron / intentos que pasaron el intervalo. DPS = daño hecho por segundo de duelo. Hech = hechizos con daño / intentos que pasaron el intervalo (suma de todos los duelos de la celda). Maná = gastado por duelo (promedio). Desarmes, pociones y sin stamina: suma de los duelos.\n").unwrap();
    writeln!(o, "| nivel | poc | A | B | gana A | emp | TTK s | TTK min | acierto A | acierto B | DPS A | DPS B | hech A | hech B | maná A | maná B | máx golpe A/B | máx hechizo A/B | HP A/B | desarmes A/B | pociones A/B | sin stamina A/B |").unwrap();
    writeln!(o, "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|").unwrap();
    let mut orden: Vec<&Celda> = celdas.iter().collect();
    orden.sort_by_key(|c| (c.pociones, c.nivel, c.a, c.b));
    for c in orden {
        let (a, b) = (c.suma(0), c.suma(1));
        let seg = c.segundos().max(0.001);
        let lado = |x: (u8, u8)| {
            if x.1 == race::HUMANO {
                nombre_clase(x.0).to_string()
            } else {
                format!("{} {}", nombre_clase(x.0), nombre_raza(x.1))
            }
        };
        writeln!(
            o,
            "| {} | {} | {} | {} | {}/{} | {} | {} | {} | {} | {} | {:.1} | {:.1} | {} | {} | {} | {} | {}/{} | {}/{} | {}/{} | {}/{} | {}/{} | {}/{} |",
            c.nivel,
            if c.pociones { "sí" } else { "no" },
            lado(c.a),
            lado(c.b),
            c.victorias_a(),
            c.duelos.len(),
            c.empates(),
            c.ttk_medio_s().map(|x| format!("{x:.1}")).unwrap_or("—".into()),
            c.ttk_min_s().map(|x| format!("{x:.1}")).unwrap_or("—".into()),
            pct(a.golpes_ok, a.golpes_ok + a.golpes_fallados),
            pct(b.golpes_ok, b.golpes_ok + b.golpes_fallados),
            (a.dano_golpes + a.dano_hechizos + a.dano_apunalar) as f64 / seg,
            (b.dano_golpes + b.dano_hechizos + b.dano_apunalar) as f64 / seg,
            format!("{}/{}", a.hechizos_ok, a.hechizos_intentos),
            format!("{}/{}", b.hechizos_ok, b.hechizos_intentos),
            a.mana_usado / c.duelos.len().max(1) as i64,
            b.mana_usado / c.duelos.len().max(1) as i64,
            a.max_golpe,
            b.max_golpe,
            a.max_hechizo,
            b.max_hechizo,
            a.max_hp,
            b.max_hp,
            a.desarmes,
            b.desarmes,
            a.pociones_rojas + a.pociones_azules,
            b.pociones_rojas + b.pociones_azules,
            a.sin_stamina,
            b.sin_stamina,
        )
        .unwrap();
    }
    writeln!(o, "\n## Fichas (equipo y hechizo elegidos)\n").unwrap();
    writeln!(o, "| nivel | clase | raza | rol | HP | maná | arma | flechas | armadura | casco | escudo | anillo | hechizos aprendidos | hechizo de daño |").unwrap();
    writeln!(o, "|---|---|---|---|---|---|---|---|---|---|---|---|---|---|").unwrap();
    for f in fichas {
        writeln!(o, "{f}").unwrap();
    }
    writeln!(o, "\n## Anomalías detectadas automáticamente\n").unwrap();
    for a in anomalias(celdas) {
        writeln!(o, "- {a}").unwrap();
    }
    o
}

fn anomalias(celdas: &[Celda]) -> Vec<String> {
    let mut v = Agrupadas::default();
    let mut raros: BTreeMap<String, u32> = BTreeMap::new();
    let lado = |x: (u8, u8)| format!("{} {}", nombre_clase(x.0), nombre_raza(x.1));
    for c in celdas {
        let p = if c.pociones { "con pociones" } else { "sin pociones" };
        let tag = format!("niv {} {}: {} vs {}", c.nivel, p, lado(c.a), lado(c.b));
        for (i, x) in [(0, c.a), (1, c.b)] {
            let m = c.suma(i);
            let intentos = m.golpes_ok + m.golpes_fallados;
            if intentos >= 20 && m.golpes_ok == 0 {
                v.push(format!("{tag}: {} no acierta ningún golpe en {intentos} intentos", lado(x)));
            }
            if m.dano_no_positivo > 0 {
                v.push(format!("{tag}: {} pegó {} golpes con daño <= 0", lado(x), m.dano_no_positivo));
            }
            if m.hechizos_cero > 0 {
                v.push(format!("{tag}: {} tiró {} hechizos de daño que quitaron 0", lado(x), m.hechizos_cero));
            }
            if m.sin_stamina > 0 {
                v.push(format!("{tag}: {} se quedó sin stamina {} veces", lado(x), m.sin_stamina));
            }
            if m.hechizos_intentos >= 5 && m.hechizos_ok == 0 {
                v.push(format!("{tag}: {} lanza {} hechizos y ninguno hace daño", lado(x), m.hechizos_intentos));
            }
            if m.disparos > 0 && m.flechas_gastadas != m.disparos as i64 {
                v.push(format!("{tag}: {} disparó {} veces y gastó {} flechas", lado(x), m.disparos, m.flechas_gastadas));
            }
            // Daño informado contra vida perdida del rival (la vida perdida incluye veneno).
            let rival = c.suma(1 - i);
            let informado = m.dano_golpes + m.dano_hechizos + m.dano_apunalar;
            if informado > 0 && (rival.vida_perdida as f64) < informado as f64 * 0.5 {
                v.push(format!(
                    "{tag}: {} informó {informado} de daño y el rival perdió sólo {}",
                    lado(x),
                    rival.vida_perdida
                ));
            }
            for (k, n) in &m.raros {
                *raros.entry(format!("{} ({})", k, nombre_clase(x.0))).or_default() += n;
            }
        }
        let d = c.duelos.len();
        if d > 0 {
            if c.a != c.b {
                let va = c.victorias_a();
                let vb = d - va - c.empates();
                if va == 0 && vb > 0 && c.a.0 != c.b.0 {
                    // Se junta por clase abajo.
                }
                let _ = vb;
            }
            if c.empates() * 2 > d {
                v.push(format!("{tag}: {} de {d} duelos sin muerte en el tope de tiempo", c.empates()));
            }
            for r in &c.duelos {
                if r.ganador.is_some() && r.ms < 2000 {
                    v.push(format!("{tag}: muerte en {:.1} s (semilla repetible)", r.ms as f64 / 1000.0));
                    break;
                }
            }
            if let Some(t) = c.ttk_medio_s() {
                if t > 300.0 {
                    v.push(format!("{tag}: TTK medio {t:.0} s"));
                }
            }
            // Un golpe que se lleva toda la vida de un rival del mismo nivel.
            for (i, _) in [(0, c.a), (1, c.b)] {
                let m = c.suma(i);
                let hp_rival = c.suma(1 - i).max_hp;
                if hp_rival > 0 && (m.max_golpe >= hp_rival || m.max_hechizo >= hp_rival) {
                    v.push(format!(
                        "{tag}: {} saca {} de un golpe/hechizo y el rival tiene {hp_rival} de vida (one-shot)",
                        lado(if i == 0 { c.a } else { c.b }),
                        m.max_golpe.max(m.max_hechizo)
                    ));
                }
            }
        }
    }
    // Clases que no ganan nunca en un nivel.
    let mut gan: BTreeMap<(u8, bool, u8), (usize, usize)> = BTreeMap::new();
    for c in celdas {
        let d = c.duelos.len();
        let va = c.victorias_a();
        let vb = d - va - c.empates();
        let e = gan.entry((c.nivel, c.pociones, c.a.0)).or_default();
        e.0 += va;
        e.1 += d;
        let e = gan.entry((c.nivel, c.pociones, c.b.0)).or_default();
        e.0 += vb;
        e.1 += d;
    }
    for ((n, p, cl), (g, t)) in gan {
        if t >= 40 && g == 0 {
            v.push(format!(
                "niv {n} {}: {} no gana ningún duelo ({t} duelos)",
                if p { "con pociones" } else { "sin pociones" },
                nombre_clase(cl)
            ));
        }
    }
    for (k, n) in raros {
        v.push(format!("mensaje no esperado al atacante: «{k}» ×{n}"));
    }
    v.lineas()
}

/// Anomalías agrupadas por tipo (el texto hasta los dos puntos después del enfrentamiento).
#[derive(Default)]
struct Agrupadas(BTreeMap<String, Vec<String>>);

impl Agrupadas {
    fn push(&mut self, s: String) {
        // "niv 30 con pociones: A vs B: texto" → tipo = texto sin números.
        let partes: Vec<&str> = s.splitn(3, ": ").collect();
        let (tipo, caso) = if partes.len() == 3 {
            (partes[2].to_string(), format!("{}: {}", partes[0], partes[1]))
        } else if partes.len() == 2 {
            (partes[1].to_string(), partes[0].to_string())
        } else {
            (s.clone(), String::new())
        };
        let clave: String = tipo
            .split_whitespace()
            .map(|w| if w.chars().any(|c| c.is_ascii_digit()) { "N" } else { w })
            .collect::<Vec<_>>()
            .join(" ");
        self.0.entry(clave).or_default().push(format!("{caso} ({tipo})"));
    }
    fn lineas(self) -> Vec<String> {
        let mut v = Vec::new();
        for (k, casos) in self.0 {
            let n = casos.len();
            let muestra: Vec<String> = casos.into_iter().take(12).collect();
            v.push(format!("**{k}** — {n} casos: {}{}", muestra.join("; "), if n > 12 { "; …" } else { "" }));
        }
        v
    }
}

fn env_u32(k: &str, d: u32) -> u32 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

// ------------------------------------------------------------------ pruebas

/// Prueba rápida (corre con `cargo test`): un guerrero contra un mago y un cazador contra un
/// paladín a nivel 30, por el camino real de los paquetes.
#[test]
fn humo_duelos_por_paquetes() {
    let mut s = Srv::nuevo(900);
    // Guerrero vs Mago.
    let r = s.enfrentamiento((class::GUERRERO, race::HUMANO), (class::MAGO, race::HUMANO), 30, 1234, false, 180_000);
    assert_eq!(r.rol[0], Some(Rol::CuerpoACuerpo));
    assert_eq!(r.rol[1], Some(Rol::Mago), "{:?}", r.eq[1]);
    assert!(r.eq[0].arma > 0 && r.eq[0].armadura > 0, "{:?}", r.eq[0]);
    assert!(r.m[0].golpes_ok + r.m[0].golpes_fallados > 0, "el guerrero no llegó a pegar: {:?}", r.m[0]);
    assert!(r.m[1].hechizos_ok > 0, "el mago no hizo daño con hechizos: {:?}", r.m[1]);
    assert!(r.m[1].mana_usado > 0);
    assert!(r.ganador.is_some(), "nadie murió en 180 s: {r:?}");
    // Daño informado ≈ vida perdida (sin pociones ni veneno, salvo la regeneración).
    // (el golpe que mata informa todo su daño aunque la vida quede en 0).
    let informado = r.m[0].dano_golpes + r.m[0].dano_apunalar - r.m[0].max_golpe as i64;
    assert!(r.m[1].vida_perdida >= informado * 9 / 10, "{} vs {}", r.m[1].vida_perdida, informado);

    // Cazador vs Paladín: las flechas se gastan de a una por disparo.
    let r = s.enfrentamiento((class::CAZADOR, race::HUMANO), (class::PALADIN, race::HUMANO), 30, 99, true, 180_000);
    assert_eq!(r.rol[0], Some(Rol::Arquero), "{:?}", r.eq[0]);
    assert!(r.m[0].disparos > 0);
    assert_eq!(r.m[0].flechas_gastadas, r.m[0].disparos as i64);
}

/// Lista el catálogo de las tiendas y el equipo que se elige por clase y nivel.
#[test]
#[ignore]
fn catalogo_de_tiendas() {
    let mut s = Srv::nuevo(901);
    let w = &s.w;
    let lista = |v: &[i16]| v.iter().map(|&o| format!("{o}:{}", nombre_obj(w, o))).collect::<Vec<_>>().join(", ");
    println!("arena: {:?}", s.arena);
    println!("armas: {}", lista(&s.cat.armas));
    println!("arcos: {}", lista(&s.cat.arcos));
    println!("flechas: {}", lista(&s.cat.flechas));
    println!("armaduras: {}", lista(&s.cat.armaduras));
    println!("cascos: {}", lista(&s.cat.cascos));
    println!("escudos: {}", lista(&s.cat.escudos));
    println!("anillos: {}", lista(&s.cat.anillos));
    println!("pergaminos: {}", lista(&s.cat.pergaminos));
    println!("roja {} azul {}", nombre_obj(w, s.cat.roja), nombre_obj(w, s.cat.azul));
    for &p in &s.cat.pergaminos {
        let h = w.obj(p).unwrap().hechizo_index;
        if let Ok(sp) = w.data.spells.get(h as i32) {
            if sp.sube_h_p == 2 {
                println!("hechizo {h} {} daño {}-{} maná {} sta {} skill {} target {} staff_affected {} pergamino {p} cp {:?}", sp.nombre, sp.min_h_p, sp.max_h_p, sp.mana_requerido, sp.sta_requerido, sp.min_skill, sp.target, sp.staff_affected, w.obj(p).unwrap().clase_prohibida_v09);
            }
        }
    }
    let r = w.obj(s.cat.roja).unwrap();
    println!("roja cura {}-{}", r.min_modificador, r.max_modificador);
    for n in [1u8, 15, 30, 40, 50] {
        for c in CLASES_COMBATE.iter().chain(CLASES_TRABAJO.iter()) {
            let l = s.luchador(*c, race::HUMANO, n);
            let w = &s.w;
            let u = &w.users[l.ui as usize];
            println!(
                "niv {n} {:<11} {:?} hp {} man {} sta {} arma {} | arm {} | casco {} | esc {} | anillo {} | flechas {} | hechizo {:?} ({} aprendidos) fue {} agi {}",
                nombre_clase(*c),
                l.rol,
                u.stats.max_hp,
                u.stats.max_man,
                u.stats.max_sta,
                nombre_obj(w, l.eq.arma),
                nombre_obj(w, l.eq.armadura),
                nombre_obj(w, l.eq.casco),
                nombre_obj(w, l.eq.escudo),
                nombre_obj(w, l.eq.anillo),
                nombre_obj(w, l.eq.flechas),
                l.eq.hechizo.map(|(_, h)| w.data.spells.get(h as i32).unwrap().nombre.clone()),
                l.eq.aprendidos,
                u.stats.user_atributos[0],
                u.stats.user_atributos[1],
            );
            s.cerrar(l.c1, l.conn);
        }
    }
}

/// La matriz completa: 12 clases de combate (humanos) a 5 niveles, con y sin pociones, más un
/// barrido de razas y las clases de trabajo. Escribe las tablas en `MATRIZ_SALIDA`.
#[test]
#[ignore]
fn matriz_completa() {
    let reps = env_u32("MATRIZ_REPS", 20);
    let hilos = env_u32("MATRIZ_HILOS", 3) as usize;
    let tope = env_u32("MATRIZ_TOPE_S", 300) * 1000;
    let niveles: Vec<u8> = std::env::var("MATRIZ_NIVELES")
        .unwrap_or_else(|_| "1,15,30,40,50".into())
        .split(',')
        .filter_map(|x| x.trim().parse().ok())
        .collect();
    // `MATRIZ_SOLO=10`: sólo los duelos de esa clase.
    let solo = env_u32("MATRIZ_SOLO", 0) as u8;
    let mut trabajos = Vec::new();
    for &pociones in &[false, true] {
        for &n in &niveles {
            for (i, &a) in CLASES_COMBATE.iter().enumerate() {
                for &b in &CLASES_COMBATE[i..] {
                    if solo > 0 && ![a, b].contains(&solo) {
                        continue;
                    }
                    trabajos.push(Celda {
                        a: (a, race::HUMANO),
                        b: (b, race::HUMANO),
                        nivel: n,
                        pociones,
                        duelos: vec![],
                    });
                }
            }
        }
    }
    // Razas: cada raza contra la misma clase humana, nivel 40, sin pociones.
    if std::env::var("MATRIZ_SIN_RAZAS").is_err() {
        for &c in &[class::GUERRERO, class::MAGO, class::CAZADOR, class::PALADIN, class::ASESINO, class::CLERIGO] {
            for &r in &RAZAS[1..] {
                trabajos.push(Celda { a: (c, r), b: (c, race::HUMANO), nivel: 40, pociones: false, duelos: vec![] });
            }
        }
        // Trabajadores contra un guerrero y un mago de su nivel (30).
        for &c in &CLASES_TRABAJO {
            for &b in &[class::GUERRERO, class::MAGO] {
                trabajos.push(Celda { a: (c, race::HUMANO), b: (b, race::HUMANO), nivel: 30, pociones: false, duelos: vec![] });
            }
        }
    }
    let t0 = std::time::Instant::now();
    let (celdas, fichas) = correr(trabajos, reps, hilos, tope);
    let mut texto = format!(
        "# Datos crudos de la matriz de combate\n\nGenerado por `crates/ao-server/tests/matriz_combate.rs` ({reps} duelos por celda, tope {} s, {:.0} s reales).\n",
        tope / 1000,
        t0.elapsed().as_secs_f64()
    );
    texto.push_str(&informe(&celdas, &fichas, &niveles));
    let salida = std::env::var("MATRIZ_SALIDA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir().join("matriz-combate.md"));
    std::fs::write(&salida, texto).unwrap();
    println!("matriz escrita en {}", salida.display());
}

// ------------------------------------------------------------------ P-107: todas las clases y razas

/// Las 18 clases con las 6 razas.
fn todas() -> impl Iterator<Item = (u8, u8)> {
    CLASES_COMBATE.iter().chain(CLASES_TRABAJO.iter()).flat_map(|&c| RAZAS.iter().map(move |&r| (c, r)))
}

/// Reparte `v` en `hilos` mundos y junta lo que devuelve `f`.
fn en_paralelo<T: Send + Sync + Clone + 'static, R: Send + 'static>(
    v: Vec<T>,
    hilos: usize,
    id: u32,
    f: impl Fn(&mut Srv, &T) -> R + Send + Sync + 'static,
) -> Vec<R> {
    let n = v.len();
    let cola = Arc::new(Mutex::new(v.into_iter().enumerate().collect::<Vec<_>>()));
    let hechas = Arc::new(Mutex::new((0..n).map(|_| None).collect::<Vec<Option<R>>>()));
    let f = Arc::new(f);
    let hs: Vec<_> = (0..hilos)
        .map(|h| {
            let (cola, hechas, f) = (cola.clone(), hechas.clone(), f.clone());
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn(move || {
                    let mut s = Srv::nuevo(id + h as u32);
                    loop {
                        let Some((i, t)) = cola.lock().unwrap().pop() else { break };
                        let r = f(&mut s, &t);
                        hechas.lock().unwrap()[i] = Some(r);
                    }
                })
                .unwrap()
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
    let v = std::mem::take(&mut *hechas.lock().unwrap());
    v.into_iter().map(|x| x.unwrap()).collect()
}

/// Las 108 combinaciones de clase y raza se crean, suben a 1, 25 y 50, y todo lo que se vende o
/// se fabrica se equipa si (y sólo si) su clase, raza y nivel lo permiten; con lo mejor puesto,
/// el personaje se ve con el cuerpo, el casco, el escudo y el arma de esos objetos.
#[test]
fn todas_las_clases_y_razas_se_visten() {
    let mal: Vec<String> = en_paralelo(todas().collect(), 2, 910, |s, &(clase, raza)| {
        let mut mal = Vec::new();
        for nivel in [1u8, 25, 50] {
            let quien = format!("{} {} nivel {nivel}", nombre_clase(clase), nombre_raza(raza));
            let (c1, conn, ui) = s.pj(clase, raza, nivel);
            let u = &s.w.users[ui as usize];
            if u.stats.max_hp <= 0 || u.stats.max_sta <= 0 || u.stats.max_hit <= 0 || u.ch.body <= 0 || u.ch.head <= 0 {
                mal.push(format!("{quien}: vida {} energía {} golpe {} cuerpo {} cabeza {}", u.stats.max_hp, u.stats.max_sta, u.stats.max_hit, u.ch.body, u.ch.head));
            }
            if es_magico(clase) && u.stats.max_man <= 0 {
                mal.push(format!("{quien}: sin maná"));
            }
            s.vaciar(ui);
            let c = s.cat.clone();
            let bajo = matches!(raza, race::GNOMO | race::ENANO);
            let nombre_v09 = |o: &ao_data::objs::ObjData| o.clase_prohibida_v09.contains(&clase);
            let mut hay = [0usize; 4];
            for (r, lista) in [(0, &c.armaduras), (1, &c.cascos), (2, &c.escudos), (3, &c.armas), (3, &c.arcos), (3, &c.nudillos)] {
                for &oi in lista {
                    let o = s.w.obj(oi).unwrap().clone();
                    let deja = !nombre_v09(&o)
                        && o.min_elv <= nivel
                        && o.mujer != 1
                        && (r != 0 || if o.raza_tipo > 0 { o.raza_tipo == if bajo { 2 } else { 1 } } else { (o.raza_enana == 1) == bajo });
                    let puesto = s.equipar_mejor(conn, ui, 1, &[oi]) == oi;
                    if puesto != deja {
                        mal.push(format!("{quien}: {} (nivel {}) {}", o.name, o.min_elv, if puesto { "lo equipó sin poder" } else { "no lo pudo equipar" }));
                    }
                    hay[r] += puesto as usize;
                    s.vaciar(ui);
                }
            }
            if hay[0] == 0 || hay[3] == 0 {
                mal.push(format!("{quien}: ropa {} cascos {} escudos {} armas {}", hay[0], hay[1], hay[2], hay[3]));
            }
            // Lo mejor de cada lugar, todo junto; el arma antes que el escudo, que con una de
            // dos manos es el mejor para dos manos (D-464).
            let m = s.equipar_mejor(conn, ui, SLOT_ARMA, if clase == class::CAZADOR { &c.arcos } else { &c.armas });
            let (a, h, e) = (
                s.equipar_mejor(conn, ui, SLOT_ARMADURA, &c.armaduras),
                s.equipar_mejor(conn, ui, SLOT_CASCO, &c.cascos),
                s.equipar_mejor(conn, ui, SLOT_ESCUDO, &c.escudos),
            );
            let (w, u) = (&s.w, &s.w.users[ui as usize]);
            let puestos: Vec<i16> = u.invent.object.iter().filter(|o| o.equipped == 1).map(|o| o.obj_index).collect();
            for oi in [a, h, e, m] {
                if oi > 0 && !puestos.contains(&oi) {
                    mal.push(format!("{quien}: {} se le salió al ponerse el resto", nombre_obj(w, oi)));
                }
            }
            if a > 0 && u.ch.body != w.obj(a).unwrap().ropaje {
                mal.push(format!("{quien}: con {} se ve el cuerpo {} y no {}", nombre_obj(w, a), u.ch.body, w.obj(a).unwrap().ropaje));
            }
            if h > 0 && u.ch.casco_anim != w.obj(h).unwrap().casco_anim {
                mal.push(format!("{quien}: con {} se ve el casco {}", nombre_obj(w, h), u.ch.casco_anim));
            }
            if e > 0 && u.ch.shield_anim != w.obj(e).unwrap().shield_anim {
                mal.push(format!("{quien}: con {} se ve el escudo {}", nombre_obj(w, e), u.ch.shield_anim));
            }
            if m > 0 && u.ch.weapon_anim != w.obj(m).unwrap().weapon_anim {
                mal.push(format!("{quien}: con {} se ve el arma {}", nombre_obj(w, m), u.ch.weapon_anim));
            }
            s.cerrar(c1, conn);
        }
        mal
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(mal.is_empty(), "{} fallas:\n{}", mal.len(), mal[..mal.len().min(800)].join("\n"));
}

/// Cada clase, con cada raza, a nivel 50 aprende todos los pergaminos que se venden para ella y
/// tiene maná, energía y magia para lanzar cada uno (una raza con poca inteligencia no se queda
/// con hechizos comprados que nunca puede usar: el juego se lo avisa y no se lo enseña).
#[test]
fn todas_las_clases_y_razas_pueden_lanzar_lo_que_compran() {
    let mal: Vec<String> = en_paralelo(todas().collect(), 2, 920, |s, &(clase, raza)| {
        let mut mal = Vec::new();
        let quien = format!("{} {}", nombre_clase(clase), nombre_raza(raza));
        let (c1, conn, ui) = s.pj(clase, raza, 50);
        s.vaciar(ui);
        if s.w.users[ui as usize].stats.max_man > 0 {
            let suyos: Vec<i16> = s
                .cat
                .pergaminos
                .iter()
                .copied()
                .filter(|&p| !s.w.obj(p).unwrap().clase_prohibida_v09.contains(&clase))
                .collect();
            // Cada uno con el libro vacío: un escalón mejor no deja aprender el anterior (D-432).
            for p in suyos {
                s.w.users[ui as usize].stats.user_hechizos.iter_mut().for_each(|h| *h = 0);
                let avisa = s.w.pergamino_inalcanzable(ui, p).is_some();
                let aprende = s.aprender(conn, ui, &[p]).is_empty();
                if avisa {
                    // D-502: no se lo deja aprender a quien nunca lo va a poder lanzar.
                    if aprende {
                        mal.push(format!("{quien}: aprende {} y nunca lo va a lanzar", nombre_obj(&s.w, p)));
                    }
                    continue;
                }
                if !aprende {
                    mal.push(format!("{quien}: no aprende {}", nombre_obj(&s.w, p)));
                }
                let u = &s.w.users[ui as usize];
                for &h in u.stats.user_hechizos.iter().filter(|&&h| h > 0) {
                    let sp = s.w.data.spells.get(h as i32).unwrap();
                    let mana = sp.mana_de(clase as i32);
                    if mana > u.stats.max_man || sp.sta_requerido > u.stats.max_sta || sp.min_skill > 100 {
                        mal.push(format!(
                            "{quien}: {} pide {} de maná y {} de energía, y tiene {} y {} (magia {})",
                            sp.nombre, mana, sp.sta_requerido, u.stats.max_man, u.stats.max_sta, sp.min_skill
                        ));
                    }
                }
            }
        }
        s.cerrar(c1, conn);
        mal
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(mal.is_empty(), "{} fallas:\n{}", mal.len(), mal[..mal.len().min(800)].join("\n"));
}

/// D-501: el arma con la que nace cada clase está puesta y marcada en el inventario; los
/// nudillos del Gladiador van en su lugar (pegan como nudillos) y siguen puestos al volver a
/// entrar, y nadie hereda los del que usó el slot antes.
#[test]
fn el_arma_inicial_esta_equipada_y_los_nudillos_se_guardan() {
    let mut s = Srv::nuevo(931);
    for &clase in CLASES_COMBATE.iter().chain(CLASES_TRABAJO.iter()) {
        let (c1, conn, ui) = s.pj(clase, race::HUMANO, 1);
        let inv = &s.w.users[ui as usize].invent;
        let quien = nombre_clase(clase);
        let arma = inv.weapon_eqp_obj_index.max(inv.nudi_eqp_index);
        let puestas: Vec<i16> = inv.object.iter().filter(|o| o.equipped != 0).map(|o| o.obj_index).collect();
        assert!(arma > 0 && puestas.contains(&arma), "{quien}: arma {arma}, puestos {puestas:?}");
        assert_eq!(s.w.pega_con_nudillos(ui), clase == class::GLADIADOR, "{quien}");
        s.cerrar(c1, conn);
    }

    let (c1, conn, ui) = s.pj(class::GLADIADOR, race::HUMANO, 1);
    let nudillos = s.w.users[ui as usize].invent.nudi_eqp_index;
    let (nombre, cuenta) = (s.w.users[ui as usize].name.clone(), s.w.users[ui as usize].account.clone());
    s.cerrar(c1, conn);
    // Otro personaje usa el mismo slot: no se lleva los nudillos.
    let (c1, conn, otro) = s.pj(class::GUERRERO, race::HUMANO, 1);
    assert_eq!((otro, s.w.users[otro as usize].invent.nudi_eqp_index), (ui, 0));
    s.cerrar(c1, conn);

    s.w.accept(5, "10.9.9.9");
    s.enviar(5, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
    s.enviar(5, &ClientPacket::LoginExistingChar { user_name: nombre.clone(), cuenta });
    let ui = s.w.sock_slots[&5];
    assert!(s.w.users[ui as usize].flags.user_logged, "{nombre} no volvió a entrar");
    assert_eq!(s.w.users[ui as usize].invent.nudi_eqp_index, nudillos);
    assert!(s.w.pega_con_nudillos(ui), "volvió pegando a mano limpia");
}

/// D-502: comprar un pergamino que pide más maná del que el personaje va a tener nunca primero
/// avisa y no cobra; si insiste (es para otro) se lo vende, pero él no lo aprende.
#[test]
fn avisa_antes_de_vender_un_pergamino_inalcanzable() {
    let mut s = Srv::nuevo(932);
    let (_, conn, ui) = s.pj(class::MAGO, race::ENANO, 30);
    s.vaciar(ui);
    let caro = (1..2000).find(|&i| s.w.obj(i).is_ok_and(|o| o.name.starts_with("Lamento de la Banshee ("))).unwrap();
    let pos = s.w.users[ui as usize].pos;
    let ini = s.w.data.npcs_dat.as_ref().unwrap();
    let vendedor = (1..=800)
        .find(|n| (1..=50).any(|i| ini.get_value(&format!("NPC{n}"), &format!("Obj{i}")).starts_with(&format!("{caro}-"))))
        .expect("alguien lo vende");
    let ni = s.w.spawn_npc(vendedor, WorldPos { x: pos.x + 1, ..pos }, false, false).unwrap();
    let slot = 1 + s.w.npcs[ni as usize].invent.object.iter().position(|o| o.obj_index == caro).unwrap() as i32;
    s.w.users[ui as usize].flags.target_npc = ni;
    s.w.users[ui as usize].stats.gld = 50_000_000;
    let tiene = |s: &Srv| s.w.users[ui as usize].invent.object.iter().any(|o| o.obj_index == caro);

    assert!(s.w.pergamino_inalcanzable(ui, caro).is_some(), "maná {} a futuro", s.w.mana_maximo_futuro(ui));
    s.w.comercio(ao_game::comercio::ModoComercio::Compra, ui, ni, slot, 1).unwrap();
    assert_eq!((tiene(&s), s.w.users[ui as usize].stats.gld), (false, 50_000_000), "avisa y no cobra");
    s.w.comercio(ao_game::comercio::ModoComercio::Compra, ui, ni, slot, 1).unwrap();
    assert!(tiene(&s) && s.w.users[ui as usize].stats.gld < 50_000_000, "la segunda vez se lo vende");
    assert_eq!(s.aprender(conn, ui, &[caro]), [caro], "no lo aprende");

    // A un mago humano se lo vende sin vueltas aunque todavía no le alcance el maná.
    let (_, _, ui) = s.pj(class::MAGO, race::HUMANO, 30);
    assert!(s.w.pergamino_inalcanzable(ui, caro).is_none());
}

// ------------------------------------------------------------------ P-107: en grupo y contra criaturas

/// Hechizos de apoyo que sabe un luchador: `(casilla, maná, mínimo y máximo que cura)`.
#[derive(Clone, Copy, Debug, Default)]
struct Apoyo {
    curar: Option<(u8, i16, i16)>,
    soltar: Option<(u8, i16)>,
    trabar: Option<(u8, i16)>,
    /// El que usa contra criaturas: Paralizar es sólo para ellas (D-523).
    trabar_npc: Option<(u8, i16)>,
}

impl Srv {
    /// D-615: contra criaturas usa su hechizo de caza: el de más daño que puede tirar cinco veces con el maná lleno, aunque a
    /// los jugadores no les haga nada (el de [`Self::luchador`] es el de pelear).
    fn con_hechizo_de_caza(&self, l: &mut Luchador) {
        let u = &self.w.users[l.ui as usize];
        let magia = u.stats.user_skills[(skill::MAGIA - 1) as usize] as i16;
        let mejor = u.stats.user_hechizos.iter().enumerate().filter_map(|(i, &h)| {
            let sp = self.w.data.spells.get(h as i32).ok()?;
            let sirve = sp.sube_h_p == 2 && matches!(sp.target, 2 | 3) && sp.min_skill <= magia && sp.need_anillo == 0 && sp.metamorfosis == 0;
            (sirve && sp.mana_de(u.clase) as i32 * 5 <= u.stats.max_man as i32).then_some((sp.min_h_p + sp.max_h_p, i as u8 + 1, h, sp.mana_de(u.clase)))
        }).max();
        if let Some((_, slot, h, costo)) = mejor {
            l.eq.hechizo = Some((slot, h));
            l.costo_hechizo = costo;
        }
    }

    /// Le enseña al luchador lo que se vende para su clase para curar, soltar y trabar.
    fn aprender_apoyo(&mut self, l: &Luchador) -> Apoyo {
        let ui = l.ui;
        if self.w.users[ui as usize].stats.max_man <= 0 {
            return Apoyo::default();
        }
        let w = &self.w;
        let u = &w.users[ui as usize];
        let magia = u.stats.user_skills[(skill::MAGIA - 1) as usize] as i16;
        let sirve = |p: i16| {
            let o = w.obj(p).unwrap();
            let sp = w.data.spells.get(o.hechizo_index as i32).ok()?;
            (!o.clase_prohibida_v09.contains(&(u.clase as u8))
                && o.min_elv as i32 <= u.stats.elv as i32
                && sp.min_skill <= magia
                && sp.mana_de(u.clase) <= u.stats.max_man / 2
                && matches!(sp.target, 1..=3))
            .then_some((p, o.hechizo_index, sp))
        };
        let v: Vec<_> = self.cat.pergaminos.iter().filter_map(|&p| sirve(p)).collect();
        // La que más cura por segundo entre las que puede repetir.
        let cura = v.iter().filter(|x| x.2.sube_h_p == 1).max_by_key(|x| x.2.max_h_p).map(|x| (x.0, x.1));
        let suelta = v.iter().find(|x| x.2.remover_paralisis == 1 && x.2.auto_lanzar == 0).map(|x| (x.0, x.1));
        // El que más dura (0 = lo de siempre, 20 s) y, entre iguales, el más barato.
        let trabar = |sirve_para: [i16; 2]| {
            v.iter()
                .filter(|x| (x.2.paraliza == 1 || x.2.inmoviliza == 1) && sirve_para.contains(&(x.2.target as i16)))
                .min_by_key(|x| (std::cmp::Reverse(if x.2.duracion_ms == 0 { i32::MAX } else { x.2.duracion_ms }), x.2.mana_requerido))
                .map(|x| (x.0, x.1))
        };
        let (traba, traba_npc) = (trabar([1, 3]), trabar([2, 3]));
        let mut casilla = |x: Option<(i16, i16)>| {
            let (p, h) = x?;
            if !self.w.tiene_hechizo(h, ui) {
                self.aprender(l.conn, ui, &[p]);
            }
            let i = self.w.users[ui as usize].stats.user_hechizos.iter().position(|&y| y == h)?;
            let sp = self.w.data.spells.get(h as i32).unwrap();
            Some((i as u8 + 1, sp.mana_de(self.w.users[ui as usize].clase), sp.max_h_p))
        };
        Apoyo {
            curar: casilla(cura),
            soltar: casilla(suelta).map(|x| (x.0, x.1)),
            trabar: casilla(traba).map(|x| (x.0, x.1)),
            trabar_npc: casilla(traba_npc).map(|x| (x.0, x.1)),
        }
    }

    fn vivo(&self, ui: i16) -> bool {
        let f = &self.w.users[ui as usize].flags;
        f.user_logged && f.muerto == 0
    }

    /// Lo que haría un jugador que cuida a su grupo: soltar al trabado, curar al malherido y
    /// trabar al que viene a pegar; si no hace falta nada, su hechizo de daño.
    fn elegir_apoyo(&self, l: &Luchador, ap: &Apoyo, aliados: &[i16], enemigos: &[i16], trabados: &BTreeMap<i16, u32>) -> Option<(u8, WorldPos, i16)> {
        let w = &self.w;
        let yo = &w.users[l.ui as usize];
        let man = yo.stats.min_man;
        let cerca = |p: WorldPos| (p.x - yo.pos.x).abs() <= 8 && (p.y - yo.pos.y).abs() <= 6;
        let trabado = |ui: i16| w.users[ui as usize].flags.paralizado == 1 || w.users[ui as usize].flags.inmovilizado == 1;
        if let Some((slot, costo)) = ap.soltar.filter(|x| x.1 <= man) {
            if let Some(&a) = aliados.iter().find(|&&a| trabado(a) && cerca(w.users[a as usize].pos)) {
                return Some((slot, w.users[a as usize].pos, costo));
            }
        }
        if let Some((slot, costo, cura)) = ap.curar.filter(|x| x.1 <= man) {
            let herido = aliados
                .iter()
                .map(|&a| (a, &w.users[a as usize]))
                .filter(|(_, u)| (u.stats.min_hp as i32) * 100 < u.stats.max_hp as i32 * self.cuidado.1 && cerca(u.pos))
                .min_by_key(|(_, u)| u.stats.min_hp as i32 * 1000 / u.stats.max_hp.max(1) as i32);
            if let Some((_, u)) = herido.filter(|_| cura >= 20) {
                return Some((slot, u.pos, costo));
            }
        }
        if let Some((slot, costo)) = ap.trabar.filter(|x| x.1 <= man) {
            let t = self.ahora();
            let viene = enemigos.iter().find(|&&e| {
                !es_magico(w.users[e as usize].clase as u8)
                    && !trabado(e)
                    && cerca(w.users[e as usize].pos)
                    && trabados.get(&e).map_or(true, |&u| t.wrapping_sub(u) > 8_000)
            });
            if let Some(&e) = viene {
                return Some((slot, w.users[e as usize].pos, costo));
            }
        }
        None
    }

    /// Pelea de dos equipos con curaciones, parálisis y pociones: quién gana y quiénes quedan.
    fn pelea_en_grupo(&mut self, equipos: &[Vec<(u8, u8)>; 2], nivel: u8, semilla: u32, tope_ms: u32) -> (Option<usize>, u32, [Vec<Medida>; 2]) {
        let mut ls: Vec<(usize, Luchador, Apoyo)> = Vec::new();
        for (lado, eq) in equipos.iter().enumerate() {
            for &(c, r) in eq {
                let l = self.luchador(c, r, nivel);
                let slot = self.w.users[l.ui as usize].invent.anillo_eqp_slot;
                if lado == 1 && slot > 0 && std::env::var("MATRIZ_ANILLOS").is_ok_and(|v| v == "3") {
                    self.w.desequipar(l.ui, slot).unwrap();
                }
                let ap = self.aprender_apoyo(&l);
                ls.push((lado, l, ap));
            }
        }
        let (pa, pb) = self.arena;
        let mut fila = [0i16; 2];
        for (lado, l, _) in &mut ls {
            let p = if *lado == 0 { pa } else { pb };
            let y = p.y - 1 + fila[*lado];
            fila[*lado] += 1;
            self.w.warp_user_char(l.ui, p.map, p.x, y, false).unwrap();
            let u = &mut self.w.users[l.ui as usize];
            u.stats.min_man = u.stats.max_man;
            let (roja, azul) = (self.cat.roja, self.cat.azul);
            self.poner(l.ui, l.slot_roja, roja, POCIONES);
            self.poner(l.ui, l.slot_azul, azul, POCIONES);
        }
        self.w.rng = VbRng::with_seed(semilla);
        self.reloj.fetch_add(5_000, Ordering::SeqCst);
        self.drain(&[]);
        let conns: Vec<i32> = ls.iter().map(|x| x.1.conn).collect();
        let mut orden = VbRng::with_seed(semilla ^ 0x33CC);
        let mut trabados: BTreeMap<i16, u32> = BTreeMap::new();
        let (mut ms, mut gana) = (0, None);
        while ms < tope_ms {
            self.reloj.fetch_add(TICK, Ordering::SeqCst);
            ms += TICK;
            self.w.game_timer();
            if ms % 1000 < TICK {
                self.w.auditoria_timer();
            }
            let vivos: [Vec<i16>; 2] =
                [0, 1].map(|l| ls.iter().filter(|x| x.0 == l && self.vivo(x.1.ui)).map(|x| x.1.ui).collect());
            if vivos[0].is_empty() || vivos[1].is_empty() {
                gana = if !vivos[0].is_empty() { Some(0) } else if !vivos[1].is_empty() { Some(1) } else { None };
                break;
            }
            let desde = (orden.rnd() * ls.len() as f32) as usize;
            for k in 0..ls.len() {
                let i = (desde + k) % ls.len();
                let (lado, l, ap) = &mut ls[i];
                if !self.vivo(l.ui) {
                    continue;
                }
                let (mios, otros) = (&vivos[*lado], &vivos[1 - *lado]);
                let yo = self.w.users[l.ui as usize].pos;
                let blanco = otros
                    .iter()
                    .filter(|&&e| self.vivo(e))
                    .min_by_key(|&&e| {
                        let p = self.w.users[e as usize].pos;
                        (p.x - yo.x).abs() + (p.y - yo.y).abs()
                    })
                    .copied();
                let Some(blanco) = blanco else { continue };
                l.apoyo = self.elegir_apoyo(l, ap, mios, otros, &trabados);
                if let (Some((slot, p, _)), Some((traba, _))) = (l.apoyo, ap.trabar) {
                    if slot == traba {
                        let e = self.w.tile(p.map, p.x, p.y).unwrap().user_index;
                        if self.w.users[e.max(0) as usize].flags.paralizado == 1 {
                            trabados.insert(e, self.ahora());
                        }
                    }
                }
                let rp = self.w.users[blanco as usize].pos;
                self.actuar(l, rp, true);
            }
            let p = self.drain(&conns);
            for (_, l, _) in &mut ls {
                if let Some(pq) = p.get(&l.conn) {
                    registrar(&mut l.st, pq);
                }
            }
        }
        let mut m = [Vec::new(), Vec::new()];
        for (lado, l, _) in &ls {
            m[*lado].push(l.st.clone());
        }
        for (_, l, _) in ls {
            self.cerrar(l.c1, l.conn);
        }
        (gana, ms, m)
    }
}

/// Los dos equipos de una pelea en grupo: (clase, raza) de cada uno.
type Equipos = [Vec<(u8, u8)>; 2];

/// Peleas de 3 contra 3 con clases y razas al azar: cuánto gana el equipo que lleva cada
/// clase y cada raza. `MATRIZ_PELEAS` (240) por nivel, `MATRIZ_HILOS` (2).
#[test]
#[ignore]
fn peleas_en_grupo() {
    let (n, hilos) = (env_u32("MATRIZ_PELEAS", 240), env_u32("MATRIZ_HILOS", 2) as usize);
    for nivel in [25u8, 40, 50] {
        let mut az = VbRng::with_seed(777 + nivel as u32);
        let mut azar = |k: usize| (az.rnd() * k as f32) as usize % k;
        let trabajos: Vec<(Equipos, u32)> = (0..n)
            .map(|i| ([0, 1].map(|_| (0..3).map(|_| (CLASES_COMBATE[azar(12)], RAZAS[azar(6)])).collect()), 1000 + i))
            .collect();
        let copia = trabajos.clone();
        let r = en_paralelo(trabajos, hilos, 940, move |s, (eq, sem)| s.pelea_en_grupo(eq, nivel, *sem, 120_000));
        let mut clase: BTreeMap<&str, [u32; 3]> = BTreeMap::new();
        let mut raza: BTreeMap<&str, [u32; 3]> = BTreeMap::new();
        let mut raros: BTreeMap<String, u32> = BTreeMap::new();
        let (mut ms, mut sin) = (0u64, 0);
        for ((eq, _), (gana, t, m)) in copia.iter().zip(&r) {
            ms += *t as u64;
            sin += gana.is_none() as u32;
            for lado in 0..2 {
                for &(c, r) in &eq[lado] {
                    for e in [clase.entry(nombre_clase(c)).or_default(), raza.entry(nombre_raza(r)).or_default()] {
                        e[0] += 1;
                        e[1] += (*gana == Some(lado)) as u32;
                        e[2] += gana.is_none() as u32;
                    }
                }
                for x in m[lado].iter().flat_map(|m| &m.raros) {
                    *raros.entry(x.0.clone()).or_default() += x.1;
                }
            }
        }
        println!("## Nivel {nivel}: {n} peleas de 3 contra 3, {:.0} s cada una, {sin} sin ganador", ms as f64 / 1000.0 / n as f64);
        let primero = r.iter().filter(|x| x.0 == Some(0)).count() as u32;
        println!("gana el primer equipo: {}", pct(primero, n - sin));
        for t in [clase, raza] {
            let mut v: Vec<_> = t.into_iter().collect();
            v.sort_by_key(|(_, e)| std::cmp::Reverse(e[1] * 1000 / e[0].max(1)));
            println!("{}", v.iter().map(|(k, e)| format!("{k} {} ({})", pct(e[1], e[0] - e[2]), e[0])).collect::<Vec<_>>().join(" · "));
        }
        let mut raros: Vec<_> = raros.into_iter().collect();
        raros.sort_by_key(|x| std::cmp::Reverse(x.1));
        println!("mensajes raros: {:?}", &raros[..raros.len().min(12)]);
    }
}

/// Nivel de una criatura como lo calcula `tools/inventario_mundo.py` (`nivel_npc`).
fn nivel_criatura(vida: f64, golpe: f64) -> i32 {
    const A: [(f64, f64); 8] = [
        (5.0, 1.0), (1320.0, 6.0), (3000.0, 10.0), (58500.0, 20.0),
        (319000.0, 28.0), (1350000.0, 38.0), (4000000.0, 45.0), (8400000.0, 50.0),
    ];
    let lx = (vida.max(1.0) * golpe.max(1.0)).ln();
    let i = (1..7).find(|&i| lx <= A[i].0.ln()).unwrap_or(7);
    let ((x0, y0), (x1, y1)) = ((A[i - 1].0.ln(), A[i - 1].1), (A[i].0.ln(), A[i].1));
    (y0 + (y1 - y0) * (lx - x0) / (x1 - x0)).round().max(1.0) as i32
}

/// Lo que rinde una criatura para un personaje.
#[derive(Clone, Debug, Default)]
struct Caza {
    nombre: String,
    numero: i16,
    /// `GiveGLD` ya multiplicado: lo que deja en oro.
    oro: f64,
    nivel: i32,
    /// La mató sin morir en 60 s (150 s si tiene más de 15.000 de vida).
    gano: bool,
    murio: bool,
    ms: u32,
    exp: f64,
    rojas: u32,
    azules: u32,
    /// Cuánto estuvo sin maná para su hechizo (ms).
    seco: u32,
}

impl Srv {
    /// Una pelea de `l` contra una criatura `c` recién aparecida: la traba si sabe y puede, y
    /// después su golpe o hechizo de daño, con pociones.
    fn cazar(&mut self, l: &mut Luchador, ap: &Apoyo, c: i16, semilla: u32) -> Caza {
        self.recuperar(l.ui);
        self.cazar_como_esta(l, ap, c, semilla)
    }

    fn recuperar(&mut self, ui: i16) {
        let u = &mut self.w.users[ui as usize];
        (u.stats.min_hp, u.stats.min_man, u.stats.min_sta) = (u.stats.max_hp, u.stats.max_man, u.stats.max_sta);
        (u.stats.min_ham, u.stats.min_agu) = (u.stats.max_ham, u.stats.max_agu);
    }

    /// Pasa el tiempo sin pelear (se regenera lo que corresponda).
    fn caminar(&mut self, ms: u32) {
        for t in (0..ms).step_by(TICK as usize) {
            self.reloj.fetch_add(TICK, Ordering::SeqCst);
            self.w.game_timer();
            if t % 1000 < TICK {
                self.w.auditoria_timer();
            }
        }
        self.drain(&[]);
    }

    /// Como [`Self::cazar`], con la vida, el maná y la energía que le hayan quedado.
    fn cazar_como_esta(&mut self, l: &mut Luchador, ap: &Apoyo, c: i16, semilla: u32) -> Caza {
        let (pa, pb) = self.arena;
        self.w.warp_user_char(l.ui, pa.map, pa.x, pa.y, false).unwrap();
        let (roja, azul) = (self.cat.roja, self.cat.azul);
        self.poner(l.ui, l.slot_roja, roja, POCIONES);
        self.poner(l.ui, l.slot_azul, azul, POCIONES);
        // Sin esto el arquero se quedaba sin flechas a mitad de la medición (500 por personaje).
        if l.eq.flechas > 0 {
            self.w.users[l.ui as usize].invent.object[(SLOT_FLECHAS - 1) as usize].amount = 500;
        }
        let ni = self.w.spawn_npc(c, pb, false, false).unwrap();
        let n = &self.w.npcs[ni as usize];
        let exp = self.w.exp_por_desnivel(l.ui, self.w.nivel_que_cuenta(n), n.give_exp).unwrap() as f64;
        let mut r = Caza { nombre: n.name.clone(), numero: c, oro: n.give_gld as f64, exp, ..Default::default() };
        let iv = &self.w.data.server_ini.intervalos;
        let (cada_ai, cada_ataca) = (iv.timer_ai.max(40) as u32, iv.npc_ataca.max(40) as u32);
        self.w.rng = VbRng::with_seed(semilla);
        let antes = (l.st.pociones_rojas, l.st.pociones_azules);
        let limite = if n.stats.max_hp > 15_000 { 150_000 } else { 60_000 };
        while r.ms < limite {
            self.reloj.fetch_add(TICK, Ordering::SeqCst);
            r.ms += TICK;
            self.w.game_timer();
            if r.ms % cada_ai < TICK {
                self.w.timer_ai();
            }
            if r.ms % cada_ataca < TICK {
                self.w.npc_ataca_timer();
            }
            if r.ms % 1000 < TICK {
                self.w.auditoria_timer();
            }
            let n = &self.w.npcs[ni as usize];
            if !n.flags.npc_active || n.numero != c {
                r.gano = true;
                break;
            }
            if !self.vivo(l.ui) {
                r.murio = true;
                break;
            }
            let trabada = n.flags.paralizado == 1 || n.flags.inmovilizado == 1;
            let (rp, man) = (n.pos, self.w.users[l.ui as usize].stats.min_man);
            if man < l.costo_hechizo {
                r.seco += TICK;
            }
            l.apoyo = ap
                .trabar_npc
                .filter(|x| !trabada && n.flags.afecta_paralisis == 0 && x.1 <= man && l.rol == Rol::Mago)
                .map(|(slot, costo)| (slot, rp, costo));
            self.actuar(l, rp, true);
            let p = self.drain(&[l.conn]);
            if let Some(pq) = p.get(&l.conn) {
                registrar(&mut l.st, pq);
            }
        }
        (r.rojas, r.azules) = (l.st.pociones_rojas - antes.0, l.st.pociones_azules - antes.1);
        if self.w.npcs[ni as usize].flags.npc_active {
            self.w.quitar_npc(ni);
        }
        self.drain(&[]);
        r
    }
}

/// Cómo le fue a un grupo contra un jefe.
#[derive(Clone, Debug, Default)]
struct Jefe {
    gano: bool,
    ms: u32,
    /// Vida que le quedó al jefe, en %.
    queda: f64,
    muertos: u32,
    rojas: u32,
    azules: u32,
    /// Vida que le sacó por segundo al que va al frente y al resto (sumados), y el golpe más grande.
    dps_tanque: f64,
    dps_resto: f64,
    golpe_max: i32,
    /// Cuántas veces llamó criaturas (D-535).
    llamadas: u32,
}

impl Srv {
    /// Un grupo contra el jefe `c`: el primero va al frente y los demás se paran detrás, a distancia si
    /// su arma o su magia lo permite. Curan y sueltan a los suyos; nadie revive.
    fn grupo_contra_jefe(&mut self, grupo: &[(u8, u8)], nivel: u8, c: i16, semilla: u32, tope_ms: u32) -> Jefe {
        let mut ls = self.armar_grupo(grupo, nivel);
        let r = self.pelea_del_grupo(&mut ls, c, semilla, tope_ms);
        self.cerrar_grupo(ls);
        r
    }

    fn armar_grupo(&mut self, grupo: &[(u8, u8)], nivel: u8) -> Vec<(Luchador, Apoyo)> {
        grupo
            .iter()
            .map(|&(cl, ra)| {
                let l = self.luchador(cl, ra, nivel);
                let ap = self.aprender_apoyo(&l);
                (l, ap)
            })
            .collect()
    }

    fn cerrar_grupo(&mut self, ls: Vec<(Luchador, Apoyo)>) {
        for (l, _) in ls {
            self.cerrar(l.c1, l.conn);
        }
        self.drain(&[]);
    }

    fn pelea_del_grupo(&mut self, ls: &mut [(Luchador, Apoyo)], c: i16, semilla: u32, tope_ms: u32) -> Jefe {
        for x in ls.iter() {
            self.recuperar(x.0.ui);
        }
        self.reloj.fetch_add(5_000, Ordering::SeqCst);
        self.pelea_del_grupo_como_esta(ls, c, semilla, tope_ms)
    }

    fn pelea_del_grupo_como_esta(&mut self, ls: &mut [(Luchador, Apoyo)], c: i16, semilla: u32, tope_ms: u32) -> Jefe {
        let (pa, pb) = self.arena;
        for (i, (l, _)) in ls.iter_mut().enumerate() {
            let (roja, azul) = (self.cat.roja, self.cat.azul);
            self.poner(l.ui, l.slot_roja, roja, 1000);
            self.poner(l.ui, l.slot_azul, azul, 1000);
            let i = i as i16;
            let (x, y) = if i == 0 { (pb.x - 1, pb.y) } else { (pa.x - i / 3, pa.y - 1 + i % 3) };
            self.w.warp_user_char(l.ui, pa.map, x, y, false).unwrap();
            l.ultima_pocion = 0;
        }
        let pociones = |ls: &[(Luchador, Apoyo)]| {
            ls.iter().fold((0, 0), |t, (l, _)| (t.0 + l.st.pociones_rojas, t.1 + l.st.pociones_azules))
        };
        let tomadas = pociones(ls);
        let ni = self.w.spawn_npc(c, pb, false, false).unwrap();
        if let Ok(v) = std::env::var("JEFES_CAMBIOS") {
            cambiar_jefe(&mut self.w.npcs[ni as usize], &v);
        }
        let max = self.w.npcs[ni as usize].stats.max_hp.max(1) as f64;
        let iv = &self.w.data.server_ini.intervalos;
        let (cada_ai, cada_ataca) = (iv.timer_ai.max(40) as u32, iv.npc_ataca.max(40) as u32);
        self.w.rng = VbRng::with_seed(semilla);
        self.drain(&[]);
        // Contra un jefe nadie espera a estar por la mitad para curarse.
        let antes = std::mem::replace(&mut self.cuidado, (85, 85));
        let conns: Vec<i32> = ls.iter().map(|x| x.0.conn).collect();
        let mut r = Jefe::default();
        let nadie = BTreeMap::new();
        let vida = |s: &Srv, u: i16| s.w.users[u as usize].stats.min_hp as i32;
        let mut vidas: Vec<i32> = ls.iter().map(|x| vida(self, x.0.ui)).collect();
        let mut perdida = [0i64; 2];
        while r.ms < tope_ms {
            self.reloj.fetch_add(TICK, Ordering::SeqCst);
            r.ms += TICK;
            self.w.game_timer();
            if r.ms % cada_ai < TICK {
                self.w.timer_ai();
            }
            if r.ms % cada_ataca < TICK {
                self.w.npc_ataca_timer();
            }
            if r.ms % 1000 < TICK {
                self.w.auditoria_timer();
            }
            if r.ms % 1000 < TICK && r.ms < 90_000 && std::env::var("JEFES_DEPURAR").is_ok() {
                let n = &self.w.npcs[ni as usize];
                let am = n.amenaza.clone();
                let de = |ui: i16| am.iter().find(|a| a.0 == ui).map_or(0, |a| a.1);
                let gente: Vec<String> = ls
                    .iter()
                    .map(|(l, _)| {
                        let u = &self.w.users[l.ui as usize];
                        format!("{} {:?} {}/{} az {} am {}", nombre_clase(u.clase as u8), (u.pos.x, u.pos.y), u.stats.min_hp, u.stats.max_hp, u.stats.min_man, de(l.ui))
                    })
                    .collect();
                let ayudan: Vec<String> = self.w.npcs.iter().filter(|a| a.flags.npc_active && a.maestro_npc == ni)
                    .map(|a| format!("{:?}={}", (a.pos.x, a.pos.y), a.stats.min_hp)).collect();
                println!("{} s: jefe {:?} vida {} | {} | {}", r.ms / 1000, (n.pos.x, n.pos.y), n.stats.min_hp, ayudan.join(" "), gente.join(" | "));
            }
            for (k, x) in ls.iter().enumerate() {
                let baja = vidas[k] - vida(self, x.0.ui);
                perdida[k.min(1)] += baja.max(0) as i64;
                r.golpe_max = r.golpe_max.max(baja);
            }
            let n = &self.w.npcs[ni as usize];
            if !n.flags.npc_active || n.numero != c {
                r.gano = true;
                break;
            }
            // D-535: si las que llamó lo protegen (o lo curan), primero ellas.
            let rp = n.pos;
            let primero_ellas = n.mascotas > 0 && (n.invoca.protege || n.invoca.cura > 0);
            r.llamadas = r.llamadas.max(n.invoca.llamadas as u32);
            let vivos: Vec<i16> = ls.iter().map(|x| x.0.ui).filter(|&u| self.vivo(u)).collect();
            if vivos.is_empty() {
                break;
            }
            for (l, ap) in ls.iter_mut() {
                if self.vivo(l.ui) {
                    l.apoyo = self.elegir_apoyo(l, ap, &vivos, &[], &nadie);
                    let yo = self.w.users[l.ui as usize].pos;
                    let ayudantes = self.w.npcs.iter().filter(|a| primero_ellas && a.flags.npc_active && a.maestro_npc == ni);
                    let cerca = ayudantes.map(|a| a.pos).min_by_key(|p| (p.x - yo.x).abs() + (p.y - yo.y).abs());
                    self.esquivar(l);
                    self.actuar(l, cerca.unwrap_or(rp), true);
                }
            }
            let p = self.drain(&conns);
            for (k, (l, _)) in ls.iter_mut().enumerate() {
                if let Some(pq) = p.get(&l.conn) {
                    registrar(&mut l.st, pq);
                }
                vidas[k] = self.w.users[l.ui as usize].stats.min_hp as i32;
            }
        }
        let seg = r.ms.max(1) as f64 / 1000.0;
        (r.dps_tanque, r.dps_resto) = (perdida[0] as f64 / seg, perdida[1] as f64 / seg);
        let n = &self.w.npcs[ni as usize];
        if !r.gano {
            r.queda = n.stats.min_hp as f64 * 100.0 / max;
        }
        if n.flags.npc_active {
            self.w.quitar_npc(ni);
        }
        self.cuidado = antes;
        // El derrotado no vuelve a la arena en medio de otra pelea (`ReapareceMin`).
        let map = self.arena.0.map;
        self.w.invasiones.guardias.retain(|g| g.map != map);
        r.muertos = ls.iter().filter(|x| !self.vivo(x.0.ui)).count() as u32;
        let t = pociones(ls);
        (r.rojas, r.azules) = (t.0 - tomadas.0, t.1 - tomadas.1);
        self.drain(&[]);
        r
    }
}

/// `JEFES_CAMBIOS="582:MinHIT=350,MaxHIT=430;511:MaxHP=300000"`: prueba valores sin tocar los datos.
fn cambiar_jefe(n: &mut ao_game::npc::Npc, cambios: &str) {
    for c in cambios.split(';').filter_map(|c| c.split_once(':')).filter(|c| c.0.trim().parse() == Ok(n.numero)) {
        for (k, v) in c.1.split(',').filter_map(|x| x.split_once('=')) {
            let v: i32 = v.trim().parse().unwrap();
            match k.trim() {
                "MinHIT" => n.stats.min_hit = v as _,
                "MaxHIT" => n.stats.max_hit = v as _,
                "MaxHP" => (n.stats.max_hp, n.stats.min_hp) = (v as _, v as _),
                "DEF" => n.stats.def = v as _,
                "PoderAtaque" => n.poder_ataque = v as _,
                "PoderEvasion" => n.poder_evasion = v as _,
                "AtacaDoble" => n.flags.ataca_doble = v as _,
                "AfectaParalisis" => n.flags.afecta_paralisis = v as _,
                otro => panic!("no conozco {otro}"),
            }
        }
    }
}

/// Los jefes (`ReapareceMin`) contra grupos armados como los arma la gente: un guerrero al frente, uno
/// o dos clérigos y el resto de daño. `MATRIZ_PELEAS` (2) por caso, `MATRIZ_HILOS` (2), `MATRIZ_TOPE_S`
/// (600), `JEFES=614,547`, `JEFES_NIVEL=50`, `JEFES_HASTA=3` (grupos de hasta 3) y `JEFES_CAMBIOS` (ver [`cambiar_jefe`]).
#[test]
#[ignore]
fn jefes_en_grupo() {
    let (n, hilos) = (env_u32("MATRIZ_PELEAS", 2), env_u32("MATRIZ_HILOS", 2) as usize);
    let (tope, nivel) = (env_u32("MATRIZ_TOPE_S", 600) * 1000, env_u32("JEFES_NIVEL", 50) as u8);
    let g = |c: u8| (c, if es_magico(c) { race::ELFO } else { race::HUMANO });
    let tanque = g(class::GUERRERO);
    let (cle, mago, caza, pal) = (g(class::CLERIGO), g(class::MAGO), g(class::CAZADOR), g(class::PALADIN));
    let grupos: Vec<(&str, Vec<(u8, u8)>)> = vec![
        ("solo (Guerrero)", vec![tanque]),
        ("solo (Mago)", vec![mago]),
        ("2: tanque, clérigo", vec![tanque, cle]),
        ("2: tanque, mago", vec![tanque, mago]),
        ("3: tanque, clérigo, mago", vec![tanque, cle, mago]),
        ("5: tanque, clérigo, 3 de daño", vec![tanque, cle, mago, caza, mago]),
        ("5: tanque, 2 clérigos, 2 de daño", vec![tanque, cle, cle, mago, caza]),
        ("5: sin clérigo", vec![tanque, pal, mago, caza, mago]),
        ("8: tanque, 2 clérigos, 5 de daño", vec![tanque, cle, cle, mago, caza, mago, pal, caza]),
    ];
    let jefes: Vec<i16> = match std::env::var("JEFES") {
        Ok(v) => v.split(',').map(|x| x.trim().parse().unwrap()).collect(),
        Err(_) => vec![570, 582, 542, 511, 590, 626, 614, 547, 597],
    };
    let (desde, hasta) = (env_u32("JEFES_DESDE", 1) as usize, env_u32("JEFES_HASTA", 8) as usize);
    let mut trabajos: Vec<(i16, usize, u32)> = Vec::new();
    for &j in &jefes {
        for k in (0..grupos.len()).filter(|&k| (desde..=hasta).contains(&grupos[k].1.len())) {
            trabajos.extend((0..n).map(|i| (j, k, 7000 + i)));
        }
    }
    let copia = trabajos.clone();
    let gs = grupos.clone();
    let r = en_paralelo(trabajos, hilos, 980, move |s, &(j, k, sem)| {
        let nombre = s.w.data.npcs_dat.as_ref().unwrap().get_value(&format!("NPC{j}"), "Name");
        (nombre, s.grupo_contra_jefe(&gs[k].1, nivel, j, sem, tope))
    });
    for &j in &jefes {
        let nombre = &r[copia.iter().position(|x| x.0 == j).unwrap()].0;
        println!("\n### {nombre} ({j}), grupo de nivel {nivel}\n| Grupo | Gana | Dura (s) | Vida que le queda | Mueren | Rojas | Azules | Vida/s al frente | Vida/s al resto | Golpe mayor | Llamó |\n|---|---|---|---|---|---|---|---|---|---|---|");
        for (k, (nom, gr)) in grupos.iter().enumerate() {
            if !(desde..=hasta).contains(&gr.len()) {
                continue;
            }
            let v: Vec<&Jefe> = copia.iter().zip(&r).filter(|(t, _)| t.0 == j && t.1 == k).map(|(_, x)| &x.1).collect();
            let m = |f: &dyn Fn(&Jefe) -> f64| v.iter().map(|x| f(x)).sum::<f64>() / v.len() as f64;
            println!(
                "| {nom} | {}/{} | {:.0} | {:.0} % | {:.1} de {} | {:.0} | {:.0} | {:.0} | {:.0} | {} | {:.1} |",
                v.iter().filter(|x| x.gano).count(), v.len(), m(&|x| x.ms as f64 / 1000.0), m(&|x| x.queda), m(&|x| x.muertos as f64),
                gr.len(), m(&|x| x.rojas as f64), m(&|x| x.azules as f64), m(&|x| x.dps_tanque), m(&|x| x.dps_resto),
                v.iter().map(|x| x.golpe_max).max().unwrap_or(0), m(&|x| x.llamadas as f64)
            );
        }
    }
}

/// Criaturas que se pueden cazar (tres o más en el mundo, en tierra), con su nivel y lo que dan.
fn cazables(w: &World) -> Vec<(i32, i16, f64, f64)> {
    let mut cuantas: BTreeMap<i16, u32> = BTreeMap::new();
    for n in &w.npcs[1..=w.last_npc as usize] {
        if n.flags.npc_active {
            *cuantas.entry(n.numero).or_default() += 1;
        }
    }
    let ini = w.data.npcs_dat.as_ref().unwrap();
    let num = |n: i16, k: &str| ini.get_value(&format!("NPC{n}"), k).trim().parse::<f64>().unwrap_or(0.0);
    cuantas
        .iter()
        .filter(|&(&n, &k)| {
            k >= 3 && num(n, "HOSTILE") == 1.0 && num(n, "ATTACKABLE") == 1.0 && ![2.0, 8.0].contains(&num(n, "NPCTYPE"))
                && num(n, "GiveEXP") > 0.0 && num(n, "AguaValida") == 0.0
        })
        .map(|(&n, _)| (nivel_criatura(num(n, "MaxHP"), num(n, "MaxHIT")), n, num(n, "GiveEXP"), num(n, "MaxHP")))
        .collect()
}

/// P-149: como [`caza_seguida`], en grupos de 2 a 5 y con criaturas de hasta 25 niveles más. La experiencia
/// es la de todo el grupo; se reparte entre los miembros (`GRUPO_CSV=archivo`, para `tools/economia.py`).
#[test]
#[ignore]
fn grupos_contra_criaturas() {
    let (hilos, dura) = (env_u32("MATRIZ_HILOS", 3) as usize, env_u32("CAZA_MINUTOS", 5) * 60_000);
    let g = |c: u8| (c, if es_magico(c) { race::ELFO } else { race::HUMANO });
    let (tan, cle, mago, caza) = (g(class::GUERRERO), g(class::CLERIGO), g(class::MAGO), g(class::CAZADOR));
    let grupos = [vec![tan, cle], vec![tan, cle, mago], vec![tan, cle, mago, caza], vec![tan, cle, mago, caza, mago]];
    let niveles = [8u8, 12, 16, 20, 25, 30, 35, 40, 45, 50];
    let trabajos: Vec<(u8, usize)> = niveles.iter().flat_map(|&n| (0..grupos.len()).map(move |k| (n, k))).collect();
    let copia = trabajos.clone();
    let r = en_paralelo(trabajos, hilos, 1010, move |s, &(nivel, k)| {
        let n = nivel as i32;
        // Las más débiles no cuentan: se pierde más tiempo en llegar que en matarlas.
        let v: Vec<_> = cazables(&s.w).into_iter().filter(|c| c.0 + 6 >= n && c.0 <= n + 25).collect();
        let mut ls = s.armar_grupo(&grupos[k], nivel);
        let ls_len = ls.len();
        let otro = |s: &mut Srv, ls: &mut Vec<(Luchador, Apoyo)>| {
            s.cerrar_grupo(std::mem::take(ls));
            *ls = s.armar_grupo(&grupos[k], nivel);
        };
        // Lo que se reparte de verdad (D-532): menos si está muy por encima, menos por ir juntos.
        let parte = |w: &World, nv: i32| {
            let grupo = w.data.niveles.as_ref().map_or(1.0, |n| n.factor_grupo(ls_len));
            w.factor_desnivel(nv as f64, nivel) * grupo
        };
        let mut rinden: Vec<(f64, i32, i16, f64)> = Vec::new();
        for (i, (nv, c, exp, _)) in v.into_iter().enumerate() {
            let j = s.pelea_del_grupo(&mut ls, c, 9000 + i as u32, 120_000);
            if j.gano && j.muertos == 0 {
                rinden.push((exp * parte(&s.w, nv) / (j.ms + ENTRE_CRIATURAS) as f64, nv, c, exp));
            }
            if j.muertos > 0 {
                otro(s, &mut ls);
            }
        }
        rinden.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut mejor = Rato::default();
        for &(_, nv, c, _) in rinden.iter().take(4) {
            let (exp, oro) = {
                let ni = s.w.spawn_npc(c, s.arena.1, false, false).unwrap();
                let n = &s.w.npcs[ni as usize];
                let (me, mo) = (s.w.multiplicador_exp(), s.w.multiplicador_oro());
                let r = (n.give_exp as f64 * parte(&s.w, nv) / me, n.give_gld as f64 / mo);
                s.w.quitar_npc(ni);
                r
            };
            let mut t = Rato { npc: c, nivel_npc: nv, ..Default::default() };
            for x in &ls {
                s.recuperar(x.0.ui);
            }
            let mut i = 0;
            while t.ms < dura {
                let j = s.pelea_del_grupo_como_esta(&mut ls, c, 9500 + i, 180_000);
                i += 1;
                t.ms += j.ms;
                t.rojas += j.rojas;
                t.azules += j.azules;
                if j.gano {
                    t.exp += exp;
                    t.oro += oro;
                }
                if j.muertos == 0 {
                    s.caminar(ENTRE_CRIATURAS);
                    t.ms += ENTRE_CRIATURAS;
                } else {
                    // Uno revive al caído si queda alguien en pie; si no, vuelven todos.
                    t.muertes += j.muertos;
                    t.ms += if j.muertos as usize == ls.len() { VOLVER } else { 30_000 };
                    otro(s, &mut ls);
                }
            }
            if t.por_hora() > mejor.por_hora() {
                mejor = t;
            }
        }
        s.cerrar_grupo(ls);
        mejor
    });
    let mut t = String::from("nivel;miembros;npc;nivel_npc;exp;oro;ms;muertes;rojas;azules\n");
    for ((nivel, k), x) in copia.iter().zip(&r) {
        t += &x.csv(*nivel, k + 2);
    }
    match std::env::var("GRUPO_CSV") {
        Ok(f) => std::fs::write(f, t).unwrap(),
        Err(_) => println!("{t}"),
    }
}

/// Cuánto rinde un rato de caza seguida.
#[derive(Clone, Debug, Default)]
struct Rato {
    npc: i16,
    nivel_npc: i32,
    exp: f64,
    oro: f64,
    ms: u32,
    muertes: u32,
    rojas: u32,
    azules: u32,
    seco: u32,
}

/// Lo que se camina de una criatura a la otra (ms).
const ENTRE_CRIATURAS: u32 = 4_000;
/// Lo que cuesta morir: resucitar, volver y reponerse (ms).
const VOLVER: u32 = 240_000;

impl Rato {
    fn por_hora(&self) -> f64 {
        self.exp / (self.ms.max(1) as f64 / 3_600_000.0)
    }
    /// Experiencia y oro van sin los multiplicadores de Server.ini.
    fn csv(&self, nivel: u8, quien: impl std::fmt::Display) -> String {
        format!(
            "{nivel};{quien};{};{};{:.1};{:.1};{};{};{};{}\n",
            self.npc, self.nivel_npc, self.exp, self.oro, self.ms, self.muertes, self.rojas, self.azules
        )
    }
}

/// P-148: cuántas horas lleva de verdad cada nivel. Cada clase prueba todas las criaturas hasta 12 niveles
/// por encima, se queda con las seis que más rinden y caza de cada una `CAZA_MINUTOS` (5) seguidos: la
/// vida y el maná no se recuperan solos entre una y otra, se camina hasta la siguiente y morir cuesta volver.
/// `CAZA_CSV=archivo` escribe la mejor de cada clase para `tools/economia.py`.
#[test]
#[ignore]
fn caza_seguida() {
    let hilos = env_u32("MATRIZ_HILOS", 3) as usize;
    let (arriba, dura) = (env_u32("MATRIZ_ARRIBA", 12) as i32, env_u32("CAZA_MINUTOS", 5) * 60_000);
    let niveles = [1u8, 2, 3, 5, 7, 9, 12, 15, 18, 21, 25, 30, 35, 40, 45, 50];
    // `CAZA_SOLO=2,18`: sólo esas clases. `CAZA_DESDE=15`: desde ese nivel.
    let solo: Vec<u8> = std::env::var("CAZA_SOLO").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
    let desde = env_u32("CAZA_DESDE", 1) as u8;
    let clases: Vec<u8> = CLASES_COMBATE.into_iter().filter(|c| solo.is_empty() || solo.contains(c)).collect();
    let trabajos: Vec<(u8, u8)> = niveles.iter().filter(|&&n| n >= desde).flat_map(|&n| clases.iter().map(move |&c| (n, c))).collect();
    let copia = trabajos.clone();
    let r = en_paralelo(trabajos, hilos, 1040, move |s, &(nivel, clase)| {
        let raza = if es_magico(clase) { race::ELFO } else { race::HUMANO };
        let nuevo = |s: &mut Srv| {
            let mut l = s.luchador(clase, raza, nivel);
            let ap = s.aprender_apoyo(&l);
            s.con_hechizo_de_caza(&mut l);
            (l, ap)
        };
        let (mut l, mut ap) = nuevo(s);
        let otro = |s: &mut Srv, l: &mut Luchador, ap: &mut Apoyo| {
            s.cerrar(l.c1, l.conn);
            (*l, *ap) = nuevo(s);
        };
        let mut v: Vec<(f64, i32, i16)> = Vec::new();
        for (k, (nv, c, ..)) in cazables(&s.w).into_iter().filter(|c| c.0 <= nivel as i32 + arriba && c.0 + 20 >= nivel as i32).enumerate() {
            let x = s.cazar(&mut l, &ap, c, 4000 + k as u32);
            if x.gano {
                // Lo que le va a costar reponerse (una poción cada 250 ms) también es tiempo.
                let st = &s.w.users[l.ui as usize].stats;
                let faltan = (st.max_hp - st.min_hp) as f64 / 30.0 + (st.max_man - st.min_man) as f64 / (st.max_man as f64 * 0.04 + 20.0);
                v.push((x.exp / ((x.ms + ENTRE_CRIATURAS) as f64 + faltan * 250.0), nv, c));
            }
            if !s.vivo(l.ui) {
                otro(s, &mut l, &mut ap);
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut mejor = Rato::default();
        for &(_, nv, c) in v.iter().take(6) {
            let mut t = Rato { npc: c, nivel_npc: nv, ..Default::default() };
            s.recuperar(l.ui);
            let mut k = 0;
            while t.ms < dura {
                let x = s.cazar_como_esta(&mut l, &ap, c, 6000 + k);
                k += 1;
                t.ms += x.ms;
                t.rojas += x.rojas;
                t.azules += x.azules;
                t.seco += x.seco;
                if x.gano {
                    t.exp += x.exp / s.w.multiplicador_exp();
                    t.oro += x.oro / s.w.multiplicador_oro();
                }
                if s.vivo(l.ui) {
                    s.caminar(ENTRE_CRIATURAS);
                    t.ms += ENTRE_CRIATURAS;
                } else {
                    t.muertes += 1;
                    t.ms += VOLVER;
                    otro(s, &mut l, &mut ap);
                    s.recuperar(l.ui);
                }
            }
            if t.por_hora() > mejor.por_hora() {
                mejor = t;
            }
        }
        s.cerrar(l.c1, l.conn);
        mejor
    });
    let mut t = String::from("nivel;clase;npc;nivel_npc;exp;oro;ms;muertes;rojas;azules;seco\n");
    for ((nivel, clase), x) in copia.iter().zip(&r) {
        t += &format!("{};{}\n", x.csv(*nivel, clase).trim_end(), x.seco);
    }
    match std::env::var("CAZA_CSV") {
        Ok(f) => std::fs::write(f, t).unwrap(),
        Err(_) => println!("{t}"),
    }
}

impl Srv {
    /// Le pone esa arma a `l` en lugar de la que eligió.
    fn con_arma(&mut self, l: &mut Luchador, oi: i16) {
        let _ = self.w.desequipar(l.ui, SLOT_ARMA);
        l.eq.arma = self.equipar_mejor(l.conn, l.ui, SLOT_ARMA, &[oi]);
        assert_eq!(l.eq.arma, oi, "no se puede equipar {}", nombre_obj(&self.w, oi));
    }
}

/// D-644: cuánto rinden las reliquias (y, D-663, las armas del Cofre de la Legión) contra lo mejor que se compra o se fabrica a su nivel. Cada una pelea `MATRIZ_REPS` (60) duelos con
/// pociones contra otro igual que lleva esa otra arma, y caza las mismas criaturas. `RELIQUIAS=2091,2092` mide sólo ésas,
/// `RELIQUIAS_CONTRA=2:404,5:403` cambia el arma del otro según la clase, y `RELIQUIAS_SIN_CAZA=1` mide sólo los duelos.
#[test]
#[ignore]
fn reliquias_contra_lo_mejor() {
    let (reps, hilos) = (env_u32("MATRIZ_REPS", 60), env_u32("MATRIZ_HILOS", 3) as usize);
    let solo: Vec<i16> = std::env::var("RELIQUIAS").unwrap_or_default().split(',').filter_map(|x| x.parse().ok()).collect();
    let contra: std::collections::HashMap<u8, i16> =
        std::env::var("RELIQUIAS_CONTRA").unwrap_or_default().split(',').filter_map(|x| x.split_once(':')).filter_map(|(c, o)| Some((c.parse().ok()?, o.parse().ok()?))).collect();
    let sin_caza = std::env::var("RELIQUIAS_SIN_CAZA").is_ok();
    let s = Srv::nuevo(1070);
    let lista: Vec<i16> = (1..=s.w.data.objs.num()).filter(|&i| s.w.obj(i).is_ok_and(|o| o.potenciador.is_some() || o.sin_mercado)).collect();
    let mut trabajos: Vec<(u8, i16, u8)> = Vec::new();
    for &oi in lista.iter().filter(|o| solo.is_empty() || solo.contains(o)) {
        let o = s.w.obj(oi).unwrap();
        trabajos.extend(CLASES_COMBATE.iter().filter(|c| !o.clase_prohibida_v09.contains(c)).map(|&c| (c, oi, o.min_elv)));
    }
    drop(s);
    let copia = trabajos.clone();
    let r = en_paralelo(trabajos, hilos, 1071, move |s, &(clase, oi, nivel)| {
        let raza = if es_magico(clase) { race::ELFO } else { race::HUMANO };
        let (mut gano, mut hubo) = (0, 0);
        for k in 0..reps {
            let (mut a, mut b) = (s.luchador(clase, raza, nivel), s.luchador(clase, raza, nivel));
            // Una vez la tiene el primero y otra el segundo.
            let (con, sin) = if k % 2 == 0 { (&mut a, &mut b) } else { (&mut b, &mut a) };
            s.con_arma(con, oi);
            if let Some(&otra) = contra.get(&clase) {
                s.con_arma(sin, otra);
            }
            let r = s.duelo(&mut a, &mut b, 7000 + k, true, 300_000);
            s.cerrar(a.c1, a.conn);
            s.cerrar(b.c1, b.conn);
            if std::env::var("MATRIZ_DEPURAR").is_ok() {
                let m = [&r.m[k as usize % 2], &r.m[1 - k as usize % 2]].map(|m| (m.dano_hechizos + m.dano_golpes, m.hechizos_ok, m.golpes_ok, m.golpes_fallados, m.pociones_rojas, m.pociones_azules));
                println!("{} {k}: gana {:?} en {} ms; con reliquia {:?}; sin {:?}", nombre_clase(clase), r.ganador.map(|g| g == k as usize % 2), r.ms, m[0], m[1]);
            }
            hubo += r.ganador.is_some() as u32;
            gano += (r.ganador == Some(k as usize % 2)) as u32;
        }
        // Cinco criaturas comunes que mata cómodo.
        let mut bichos: Vec<(i32, i16)> = cazables(&s.w).into_iter().map(|c| (c.0, c.1)).filter(|c| c.0 <= nivel as i32 * 7 / 10).collect();
        bichos.sort_by_key(|c| -c.0);
        bichos.truncate(if sin_caza { 0 } else { 5 });
        let mut mide = |con: Option<i16>| {
            let (mut ms, mut azules, mut mejor) = (0u64, 0u32, 0i16);
            for (k, &(_, c)) in bichos.iter().enumerate() {
                for j in 0..4 {
                    let mut l = s.luchador(clase, raza, nivel);
                    let ap = s.aprender_apoyo(&l);
                    s.con_hechizo_de_caza(&mut l);
                    mejor = l.eq.arma;
                    if let Some(oi) = con {
                        s.con_arma(&mut l, oi);
                    }
                    let x = s.cazar(&mut l, &ap, c, 9000 + (k * 10 + j) as u32);
                    ms += x.ms as u64;
                    azules += x.azules;
                    s.cerrar(l.c1, l.conn);
                }
            }
            (ms, azules, mejor)
        };
        let (sin, con) = (mide(None), mide(Some(oi)));
        (gano, hubo, sin, con, nombre_obj(&s.w, oi).to_string(), nombre_obj(&s.w, sin.2).to_string())
    });
    println!("nivel | clase | reliquia | contra | gana % | matar criaturas, tiempo % | azules sin | con");
    for ((clase, _, nivel), (gano, hubo, sin, con, a, b)) in copia.iter().zip(&r) {
        println!(
            "{nivel} | {} | {a} | {b} | {:.0} | {:.0} | {} | {}",
            nombre_clase(*clase),
            *gano as f64 * 100.0 / (*hubo).max(1) as f64,
            con.0 as f64 * 100.0 / sin.0.max(1) as f64,
            sin.1,
            con.1
        );
    }
}

/// Una onda expansiva de prueba (P-281): cada golpe que le entra a la criatura elegida les saca `por_ciento` a las que
/// tiene pegadas, como mucho una vez cada `cada` ms. No existe en el juego: es para medir cuánto aceleraría el nivel.
#[derive(Clone, Copy, Debug)]
struct Onda {
    por_ciento: i64,
    cada: u32,
}

impl Srv {
    /// Como [`Self::cazar_como_esta`], contra `cuantas` criaturas iguales a la vez.
    fn cazar_manada(&mut self, l: &mut Luchador, ap: &Apoyo, (c, cuantas): (i16, usize), onda: Onda, semilla: u32) -> Caza {
        let (pa, pb) = self.arena;
        self.w.warp_user_char(l.ui, pa.map, pa.x, pa.y, false).unwrap();
        let (roja, azul) = (self.cat.roja, self.cat.azul);
        self.poner(l.ui, l.slot_roja, roja, POCIONES);
        self.poner(l.ui, l.slot_azul, azul, POCIONES);
        let donde = [(0, 0), (-1, 0), (0, 1), (0, -1), (-1, 1), (-1, -1)];
        let mut vivas: Vec<i16> = donde[..cuantas]
            .iter()
            .map(|d| self.w.spawn_npc(c, WorldPos { x: pb.x + d.0, y: pb.y + d.1, ..pb }, false, false).unwrap())
            .collect();
        let n = &self.w.npcs[vivas[0] as usize];
        let (exp, oro) = (self.w.exp_por_desnivel(l.ui, self.w.nivel_que_cuenta(n), n.give_exp).unwrap() as f64, n.give_gld as f64);
        let mut r = Caza { numero: c, ..Default::default() };
        let iv = &self.w.data.server_ini.intervalos;
        let (cada_ai, cada_ataca) = (iv.timer_ai.max(40) as u32, iv.npc_ataca.max(40) as u32);
        self.w.rng = VbRng::with_seed(semilla);
        let antes = (l.st.pociones_rojas, l.st.pociones_azules);
        // Holgado: cortar una pelea larga favorece a las manadas, que tienen más tiempo en total.
        let limite = 600_000;
        let (mut blanco, mut lista) = (vivas[0], 0u32);
        while r.ms < limite {
            self.reloj.fetch_add(TICK, Ordering::SeqCst);
            r.ms += TICK;
            self.w.game_timer();
            if r.ms % cada_ai < TICK {
                self.w.timer_ai();
            }
            if r.ms % cada_ataca < TICK {
                self.w.npc_ataca_timer();
            }
            if r.ms % 1000 < TICK {
                self.w.auditoria_timer();
            }
            if !self.vivo(l.ui) {
                r.murio = true;
                break;
            }
            let me = self.w.users[l.ui as usize].pos;
            let lejos = |w: &World, ni: i16| {
                let p = w.npcs[ni as usize].pos;
                (p.x - me.x).abs() + (p.y - me.y).abs()
            };
            // Sigue con la misma; si no la tiene al lado, la más cercana y, de ésas, la más herida.
            if !vivas.contains(&blanco) || lejos(&self.w, blanco) > 1 {
                blanco = *vivas.iter().min_by_key(|&&ni| (lejos(&self.w, ni).max(1), self.w.npcs[ni as usize].stats.min_hp)).unwrap();
            }
            let n = &self.w.npcs[blanco as usize];
            let trabada = n.flags.paralizado == 1 || n.flags.inmovilizado == 1;
            let (rp, hp, man) = (n.pos, n.stats.min_hp, self.w.users[l.ui as usize].stats.min_man);
            l.apoyo = ap
                .trabar_npc
                .filter(|x| !trabada && n.flags.afecta_paralisis == 0 && x.1 <= man && l.rol == Rol::Mago)
                .map(|(slot, costo)| (slot, rp, costo));
            self.actuar(l, rp, true);
            let p = self.drain(&[l.conn]);
            if let Some(pq) = p.get(&l.conn) {
                registrar(&mut l.st, pq);
            }
            let n = &self.w.npcs[blanco as usize];
            let queda = if n.flags.npc_active && n.numero == c { n.stats.min_hp } else { 0 };
            let saco = (hp as i64 - queda as i64) * onda.por_ciento / 100;
            if saco > 0 && r.ms >= lista {
                lista = r.ms + onda.cada;
                for &ni in vivas.iter().filter(|&&ni| ni != blanco) {
                    let n = &mut self.w.npcs[ni as usize];
                    if n.flags.npc_active && (n.pos.x - rp.x).abs() <= 1 && (n.pos.y - rp.y).abs() <= 1 {
                        n.stats.min_hp -= saco as i32;
                        if n.stats.min_hp <= 0 {
                            self.w.muere_npc(ni, l.ui);
                        }
                    }
                }
            }
            let habia = vivas.len();
            vivas.retain(|&ni| self.w.npcs[ni as usize].flags.npc_active && self.w.npcs[ni as usize].numero == c);
            let cayeron = (habia - vivas.len()) as f64;
            (r.exp, r.oro) = (r.exp + exp * cayeron, r.oro + oro * cayeron);
            if vivas.is_empty() {
                r.gano = true;
                break;
            }
        }
        (r.rojas, r.azules) = (l.st.pociones_rojas - antes.0, l.st.pociones_azules - antes.1);
        for ni in vivas {
            self.w.quitar_npc(ni);
        }
        self.drain(&[]);
        r
    }
}

/// P-281: cuánto aceleraría el nivel un golpe en área. Como [`caza_seguida`], juntando de 1 a 4 criaturas, sin onda y con
/// ondas distintas. Se camina lo mismo por cada criatura. `CAZA_MINUTOS` (5), `ONDA_CSV=archivo`.
#[test]
#[ignore]
fn caza_en_area() {
    let (hilos, dura) = (env_u32("MATRIZ_HILOS", 3) as usize, env_u32("CAZA_MINUTOS", 5) * 60_000);
    let casos: Vec<(usize, Onda)> = [(1, 0, 0), (2, 0, 0), (3, 0, 0), (4, 0, 0), (2, 35, 0), (3, 35, 0), (4, 35, 0), (3, 35, 6000), (4, 35, 6000)]
        .map(|(k, por_ciento, cada)| (k, Onda { por_ciento, cada }))
        .to_vec();
    let clases = [class::GUERRERO, class::GLADIADOR, class::MERCENARIO, class::PALADIN, class::CAZADOR, class::ASESINO, class::MAGO, class::CLERIGO];
    let trabajos: Vec<(u8, u8)> = [12u8, 20, 30, 40, 50].iter().flat_map(|&n| clases.iter().map(move |&c| (n, c))).collect();
    let copia = trabajos.clone();
    let lista = casos.clone();
    let r = en_paralelo(trabajos, hilos, 1070, move |s, &(nivel, clase)| {
        s.w.opts.golpe_en_area = false; // La onda es la de `casos`, no la de las hachas (D-635).
        let raza = if es_magico(clase) { race::ELFO } else { race::HUMANO };
        let mut l = s.luchador(clase, raza, nivel);
        let mut ap = s.aprender_apoyo(&l);
        let otro = |s: &mut Srv, l: &mut Luchador, ap: &mut Apoyo| {
            s.cerrar(l.c1, l.conn);
            *l = s.luchador(clase, raza, nivel);
            *ap = s.aprender_apoyo(l);
        };
        let mut v: Vec<(f64, i32, i16)> = Vec::new();
        for (k, (nv, c, ..)) in cazables(&s.w).into_iter().filter(|c| c.0 <= nivel as i32 + 10 && c.0 + 15 >= nivel as i32).enumerate() {
            let x = s.cazar(&mut l, &ap, c, 4000 + k as u32);
            if x.gano {
                v.push((x.exp / (x.ms + ENTRE_CRIATURAS) as f64, nv, c));
            }
            if !s.vivo(l.ui) {
                otro(s, &mut l, &mut ap);
            }
        }
        v.sort_by(|a, b| b.0.total_cmp(&a.0));
        lista
            .iter()
            .map(|&(cuantas, onda)| {
                let mut mejor = Rato::default();
                for &(_, nv, c) in v.iter().take(8) {
                    let mut t = Rato { npc: c, nivel_npc: nv, ..Default::default() };
                    s.recuperar(l.ui);
                    let mut k = 0;
                    while t.ms < dura {
                        let x = s.cazar_manada(&mut l, &ap, (c, cuantas), onda, 6000 + k);
                        k += 1;
                        t.ms += x.ms;
                        t.rojas += x.rojas;
                        t.azules += x.azules;
                        t.exp += x.exp / s.w.multiplicador_exp();
                        t.oro += x.oro / s.w.multiplicador_oro();
                        if s.vivo(l.ui) {
                            s.caminar(ENTRE_CRIATURAS * cuantas as u32);
                            t.ms += ENTRE_CRIATURAS * cuantas as u32;
                        } else {
                            t.muertes += 1;
                            t.ms += VOLVER;
                            otro(s, &mut l, &mut ap);
                            s.recuperar(l.ui);
                        }
                    }
                    if t.por_hora() > mejor.por_hora() {
                        mejor = t;
                    }
                }
                mejor
            })
            .collect::<Vec<_>>()
    });
    let mut t = String::from("nivel;clase;juntas;por_ciento;cada;npc;nivel_npc;exp;oro;ms;muertes;rojas;azules\n");
    for ((nivel, clase), v) in copia.iter().zip(&r) {
        for ((k, o), x) in casos.iter().zip(v) {
            t += &x.csv(*nivel, format!("{clase};{k};{};{}", o.por_ciento, o.cada));
        }
    }
    match std::env::var("ONDA_CSV") {
        Ok(f) => std::fs::write(f, t).unwrap(),
        Err(_) => println!("{t}"),
    }
}

/// Cada clase de combate, sola y con lo que vende la tienda, prueba las criaturas de los mapas
/// de su nivel hasta 20 niveles menos y se queda con la que más experiencia por minuto le da:
/// muestra si alguna clase no tiene qué cazar en algún tramo. `MATRIZ_HILOS` (2).
#[test]
#[ignore]
fn clases_contra_criaturas() {
    let hilos = env_u32("MATRIZ_HILOS", 2) as usize;
    let niveles = [2u8, 5, 8, 12, 16, 20, 25, 30, 35, 40, 45, 50];
    // Cuántos niveles por encima del suyo se anima.
    let arriba = env_u32("MATRIZ_ARRIBA", 12) as i32;
    let trabajos: Vec<(u8, u8)> = niveles.iter().flat_map(|&n| CLASES_COMBATE.iter().map(move |&c| (n, c))).collect();
    let copia = trabajos.clone();
    let r = en_paralelo(trabajos, hilos, 960, move |s, &(nivel, clase)| {
        let criaturas: Vec<(i32, i16)> = cazables(&s.w)
            .into_iter()
            .map(|c| (c.0, c.1))
            .filter(|&(nv, _)| nv <= nivel as i32 + arriba && nv + 20 >= nivel as i32)
            .collect();
        let raza = if es_magico(clase) { race::ELFO } else { race::HUMANO };
        let mut l = s.luchador(clase, raza, nivel);
        let mut ap = s.aprender_apoyo(&l);
        let elu = s.w.users[l.ui as usize].stats.elu as f64;
        let v: Vec<Caza> = criaturas
            .iter()
            .enumerate()
            .map(|(k, &(nv, c))| {
                if !s.vivo(l.ui) {
                    // Al morir se le cae todo: sigue uno nuevo igual.
                    s.cerrar(l.c1, l.conn);
                    l = s.luchador(clase, raza, nivel);
                    ap = s.aprender_apoyo(&l);
                }
                Caza { nivel: nv, ..s.cazar(&mut l, &ap, c, 4000 + k as u32) }
            })
            .collect();
        s.cerrar(l.c1, l.conn);
        (v, elu)
    });
    // `MATRIZ_CSV=archivo`: todas las peleas, para `tools/economia.py` (D-506).
    if let Ok(f) = std::env::var("MATRIZ_CSV") {
        let mut t = String::from("nivel;clase;npc;nivel_npc;gano;ms;exp;oro;rojas;azules\n");
        for ((nivel, clase), (v, _)) in copia.iter().zip(&r) {
            for x in v {
                t += &format!(
                    "{nivel};{clase};{};{};{};{};{};{};{};{}\n",
                    x.numero, x.nivel, x.gano as u8, x.ms, x.exp, x.oro, x.rojas, x.azules
                );
            }
        }
        std::fs::write(f, t).unwrap();
    }
    for nivel in niveles {
        println!("\n## Nivel {nivel}\n| Clase | Le gana a | Mejor presa | s | Rojas | Azules | Exp/min | Min. para subir | Muere contra |\n|---|---|---|---|---|---|---|---|---|");
        for ((_, c), (v, elu)) in copia.iter().zip(&r).filter(|x| x.0 .0 == nivel) {
            // 3 s entre criatura y criatura.
            let rinde = |x: &Caza| x.exp / ((x.ms + 3_000) as f64 / 60_000.0);
            let mejor = v.iter().filter(|x| x.gano).max_by(|a, b| rinde(a).total_cmp(&rinde(b)));
            let mueren: Vec<String> = v.iter().filter(|x| x.murio).map(|x| format!("{} ({})", x.nombre, x.nivel)).collect();
            let gana = v.iter().filter(|x| x.gano).count();
            let fila = mejor.map_or("| **nadie** | | | | | |".into(), |m| {
                format!(
                    "| {} (nv {}) | {:.0} | {} | {} | {:.0} | {:.0} |",
                    m.nombre, m.nivel, m.ms as f64 / 1000.0, m.rojas, m.azules, rinde(m), elu / rinde(m)
                )
            });
            println!("| {} | {gana} de {} {fila} {} |", nombre_clase(*c), v.len(), mueren.join(", "));
        }
    }
    // Horas cazando sin parar (3 s entre criaturas, sin caminar ni comprar) por tramo.
    let elus: Vec<f64> = {
        let mut s = Srv::nuevo(990);
        let (_, _, ui) = s.pj(class::GUERRERO, race::HUMANO, 1);
        (1..60)
            .map(|_| {
                let st = &mut s.w.users[ui as usize].stats;
                let e = st.elu as f64;
                st.exp = e;
                s.w.check_user_level(ui);
                e
            })
            .collect()
    };
    println!("\n## Horas de caza sin parar\n| Clase | 1 a 20 | 20 a 30 | 30 a 40 | 40 a 50 | Total a 50 | 50 a 60 |\n|---|---|---|---|---|---|---|");
    for &clase in &CLASES_COMBATE {
        let puntos: Vec<(f64, f64)> = copia
            .iter()
            .zip(&r)
            .filter(|x| x.0 .1 == clase)
            .map(|((n, _), (v, _))| {
                let m = v.iter().filter(|x| x.gano).map(|x| x.exp / ((x.ms + 3_000) as f64 / 3_600_000.0)).fold(1.0, f64::max);
                (*n as f64, m)
            })
            .collect();
        let por_hora = |nivel: f64| {
            let i = puntos.iter().position(|p| p.0 >= nivel).unwrap_or(puntos.len() - 1).max(1);
            let ((x0, y0), (x1, y1)) = (puntos[i - 1], puntos[i]);
            y0 + (y1 - y0) * ((nivel - x0) / (x1 - x0)).clamp(0.0, 1.0)
        };
        let h = |a: usize, b: usize| (a..b).map(|n| elus[n - 1] / por_hora(n as f64)).sum::<f64>();
        println!(
            "| {} | {:.1} | {:.1} | {:.1} | {:.1} | **{:.1}** | {:.1} |",
            nombre_clase(clase), h(1, 20), h(20, 30), h(30, 40), h(40, 50), h(1, 50), h(50, 60)
        );
    }
}

/// D-503: con un enemigo pegado al norte, el hechizo al clic en sus pies le pega a él y no a uno
/// mismo (que está justo debajo y el VB6 elige primero); con un fantasma debajo del enemigo,
/// tampoco se va contra el fantasma. Curarse clickeándose la cabeza sigue andando, y sin la
/// opción todo es como en el VB6.
#[test]
fn el_hechizo_va_al_que_se_clickea() {
    for opcion in [true, false] {
        let mut s = Srv::nuevo(933);
        s.w.opts.clic_al_blanco = opcion;
        let mut yo = s.luchador(class::MAGO, race::HUMANO, 30);
        let otro = s.luchador(class::GUERRERO, race::HUMANO, 30);
        let muerto = s.luchador(class::GUERRERO, race::HUMANO, 30);
        let ap = s.aprender_apoyo(&yo);
        let c = s.arena.0;
        let poner = |s: &mut Srv, ui: i16, dx: i16, dy: i16| {
            s.w.warp_user_char(ui, c.map, c.x + dx, c.y + dy, false).unwrap();
            assert_eq!((s.w.users[ui as usize].pos.x, s.w.users[ui as usize].pos.y), (c.x + dx, c.y + dy));
        };
        let tirar = |s: &mut Srv, yo: &mut Luchador, slot: u8, dx: i16, dy: i16| {
            s.reloj.fetch_add(5_000, Ordering::SeqCst);
            let u = &mut s.w.users[yo.ui as usize];
            (u.stats.min_man, u.stats.min_sta) = (u.stats.max_man, u.stats.max_sta);
            s.enviar(yo.conn, &ClientPacket::CastSpell { spell: slot });
            s.enviar(yo.conn, &ClientPacket::WorkLeftClick { x: (c.x + dx) as u8, y: (c.y + dy) as u8, skill: skill::MAGIA });
            s.drain(&[]);
        };
        let vida = |s: &Srv, ui: i16| s.w.users[ui as usize].stats.min_hp;
        // Uno de daño de un solo blanco (los de área le pegan igual al de al lado).
        let dano = 1 + s.w.users[yo.ui as usize]
            .stats
            .user_hechizos
            .iter()
            .position(|&h| h > 0 && s.w.data.spells.get(h as i32).is_ok_and(|p| p.sube_h_p == 2 && p.hechizo_de_area == 0))
            .unwrap() as u8;

        // Yo justo debajo del enemigo.
        poner(&mut s, muerto.ui, 4, 1);
        poner(&mut s, yo.ui, 0, 1);
        poner(&mut s, otro.ui, 0, 0);
        let antes = vida(&s, otro.ui);
        tirar(&mut s, &mut yo, dano, 0, 0);
        assert_eq!(vida(&s, otro.ui) < antes, opcion, "contra el de arriba");

        // Un fantasma justo debajo del enemigo.
        s.w.user_die(muerto.ui);
        poner(&mut s, yo.ui, 3, 0);
        poner(&mut s, muerto.ui, 0, 1);
        let antes = vida(&s, otro.ui);
        tirar(&mut s, &mut yo, dano, 0, 0);
        assert_eq!(vida(&s, otro.ui) < antes, opcion, "con un fantasma debajo");

        // Curarse con el enemigo encima de la cabeza.
        poner(&mut s, muerto.ui, 4, 1);
        poner(&mut s, yo.ui, 0, 1);
        s.w.users[yo.ui as usize].stats.min_hp = 10;
        let (curar, _, _) = ap.curar.expect("el mago cura");
        tirar(&mut s, &mut yo, curar, 0, 0);
        assert!(vida(&s, yo.ui) > 10, "curarse clickeándose la cabeza");
    }
}

// ------------------------------------------------------------------ P-119: pelea en niveles bajos

impl Srv {
    /// Un luchador de `nivel` con el equipo y los hechizos de `equipado` (menor o igual).
    fn luchador_atrasado(&mut self, clase: u8, nivel: u8, equipado: u8) -> Luchador {
        let mut l = self.luchador(clase, race::HUMANO, equipado);
        while self.w.users[l.ui as usize].stats.elv < nivel {
            let st = &mut self.w.users[l.ui as usize].stats;
            st.exp = st.elu as f64;
            self.w.check_user_level(l.ui);
        }
        let u = &mut self.w.users[l.ui as usize];
        let tope = ao_data::consts::level_skill(nivel) as u8;
        for s in u.stats.user_skills.iter_mut().filter(|s| **s > 0) {
            *s = (*s).max(tope);
        }
        (u.stats.min_hp, u.stats.min_man, u.stats.min_sta) = (u.stats.max_hp, u.stats.max_man, u.stats.max_sta);
        l.st.max_hp = u.stats.max_hp as i32;
        self.drain(&[]);
        l
    }
}

/// Cuánto pesan la diferencia de nivel y el equipo atrasado en un duelo de niveles bajos
/// (`docs-migracion/PROPUESTA-PVP-BAJO.md`). `MATRIZ_REPS` (2), `MATRIZ_HILOS` (3),
/// `MATRIZ_POCIONES` (100 rojas y 100 azules cada uno; 0 = sin pociones), `MATRIZ_DIFERENCIAS`
/// (`10,20`: sólo esas diferencias de nivel).
#[test]
#[ignore]
fn niveles_bajos() {
    let (reps, hilos) = (env_u32("MATRIZ_REPS", 2), env_u32("MATRIZ_HILOS", 3) as usize);
    // (nivel del de abajo, nivel del de arriba, equipo del de abajo, clases)
    let mut trabajos: Vec<([u8; 3], u8, u8, u32)> = Vec::new();
    let mut casos = vec![(0u8, 0u8), (1, 0), (2, 0), (3, 0), (5, 0), (10, 0), (0, 3), (0, 6)];
    if let Ok(d) = std::env::var("MATRIZ_DIFERENCIAS") {
        casos = d.split(',').filter_map(|x| x.trim().parse().ok()).map(|x| (x, 0)).collect();
    }
    for base in [5u8, 8, 12, 15, 20] {
        for &(dif, atraso) in casos.iter().filter(|c| c.1 < base) {
            for (i, &a) in CLASES_COMBATE.iter().enumerate() {
                for (j, &b) in CLASES_COMBATE.iter().enumerate() {
                    for r in 0..reps {
                        let sem = base as u32 * 100_003 + (i * 12 + j) as u32 * 7919 + r * 104_729 + 17;
                        trabajos.push(([base, base + dif, base - atraso], a, b, sem));
                    }
                }
            }
        }
    }
    let copia = trabajos.clone();
    let r = en_paralelo(trabajos, hilos, 960, |s, &([n, m, e], a, b, sem)| {
        let mut x = s.luchador_atrasado(a, n, e);
        let mut y = s.luchador_atrasado(b, m, m);
        let pociones = env_u32("MATRIZ_POCIONES", POCIONES as u32) > 0;
        let r = s.duelo(&mut x, &mut y, sem, pociones, 180_000);
        s.cerrar(x.c1, x.conn);
        s.cerrar(y.c1, y.conn);
        (r.ganador, r.ms, x.st.max_hp)
    });
    println!("| de abajo | equipo | de arriba | gana el de arriba | sin ganador | segundos (medio) | vida del de abajo |");
    println!("|---|---|---|---|---|---|---|");
    let mut por_caso: BTreeMap<[u8; 3], (u32, u32, u32, u64, i64)> = BTreeMap::new();
    let mut por_clase: BTreeMap<(u8, &str), (u32, u32)> = BTreeMap::new();
    for ((caso, a, b, _), (g, ms, hp)) in copia.iter().zip(&r) {
        let c = por_caso.entry(*caso).or_default();
        c.0 += 1;
        c.1 += (*g == Some(1)) as u32;
        c.2 += g.is_none() as u32;
        c.3 += *ms as u64;
        c.4 += *hp as i64;
        if caso[0] == caso[1] && caso[0] == caso[2] && a != b {
            for (clase, lado) in [(a, 0), (b, 1)] {
                let e = por_clase.entry((caso[0], nombre_clase(*clase))).or_default();
                e.0 += 1;
                e.1 += (*g == Some(lado)) as u32;
            }
        }
    }
    for ([n, m, e], (t, arriba, nadie, ms, hp)) in &por_caso {
        println!(
            "| {n} | de nivel {e} | {m} | {} | {nadie} de {t} | {:.0} | {} |",
            pct(*arriba, t - nadie),
            *ms as f64 / 1000.0 / *t as f64,
            hp / *t as i64
        );
    }
    for base in [5u8, 8, 12, 15, 20] {
        let mut v: Vec<_> = por_clase.iter().filter(|x| x.0 .0 == base).collect();
        v.sort_by_key(|x| std::cmp::Reverse(x.1 .1 * 1000 / x.1 .0));
        println!("nivel {base}: {}", v.iter().map(|((_, c), (t, g))| format!("{c} {}", pct(*g, *t))).collect::<Vec<_>>().join(" · "));
    }
}
