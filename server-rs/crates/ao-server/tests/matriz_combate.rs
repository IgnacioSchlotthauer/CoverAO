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
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\ncorregir_overflow_criminal = true\n",
            datos_combinados(),
            save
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
    /// Crea, equipa y le enseña los hechizos a un luchador.
    fn luchador(&mut self, clase: u8, raza: u8, nivel: u8) -> Luchador {
        let (c1, conn, ui) = self.pj(clase, raza, nivel);
        self.vaciar(ui);
        let cat = self.cat.clone();
        let mut eq = Equipo::default();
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
            for &p in &de_dano {
                // `IntervaloUserPuedeUsar`: 20 usos seguidos antes de tiempo patean.
                self.reloj.fetch_add(200, Ordering::SeqCst);
                self.poner(ui, SLOT_PERGAMINO, p, 1);
                self.enviar(conn, &ClientPacket::UseItem { slot: SLOT_PERGAMINO });
                let inv = &mut self.w.users[ui as usize].invent;
                if inv.object[(SLOT_PERGAMINO - 1) as usize].obj_index != 0 {
                    inv.object[(SLOT_PERGAMINO - 1) as usize] = UserObj::default();
                    inv.nro_items -= 1;
                }
                self.drain(&[]);
            }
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
                || sp.mana_requerido > u.stats.max_man
                || sp.sta_requerido > u.stats.max_sta
                || sp.need_anillo > 0
                || sp.metamorfosis == 1
            {
                continue;
            }
            // Daño de los primeros 5 lanzamientos con el maná lleno (un jugador no abre con un
            // hechizo que le vacía el maná de una vez si tiene otro que puede repetir).
            let prom = sp.min_h_p as i32 + sp.max_h_p as i32;
            let veces = (u.stats.max_man as i32 / (sp.mana_requerido as i32).max(1)).min(5);
            let prom = prom * veces * 1000 + prom;
            if mejor.map_or(true, |(p, _, _)| prom > p) {
                mejor = Some((prom, (i + 1) as u8, h));
            }
        }
        eq.hechizo = mejor.map(|(_, s, h)| (s, h));
        let costo = eq
            .hechizo
            .map(|(_, h)| self.w.data.spells.get(h as i32).unwrap().mana_requerido)
            .unwrap_or(0);
        // Arco y flechas para el cazador; arma de mano para los demás (el mago, el báculo que
        // más daño mágico le da; el asesino, la mejor que apuñala).
        let mut armas = cat.armas.clone();
        if clase == class::MAGO {
            let w = &self.w;
            armas.sort_by_key(|oi| {
                let o = w.obj(*oi).unwrap();
                -(o.staff_damage_bonus as i32 * 100 + o.dano_magico as i32 * 100 + o.min_hit as i32 + o.max_hit as i32)
            });
        } else if es_magico(clase) {
            let w = &self.w;
            armas.sort_by_key(|oi| {
                let o = w.obj(*oi).unwrap();
                -(o.dano_magico as i32 * 100 + o.min_hit as i32 + o.max_hit as i32)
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
                eq.flechas = self.equipar_mejor(conn, ui, SLOT_FLECHAS, &cat.flechas);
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
        eq.anillo = self.equipar_mejor(conn, ui, SLOT_ANILLO, &cat.anillos);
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
/// El cliente deja usar un objeto con la U cada 450 ms (`INT_USEITEMU`, Declares.bas:82).
const POCION_CLIENTE: u32 = 450;
/// Pociones de cada color con las que entra al duelo (las que trae un personaje nuevo).
const POCIONES: i16 = 100;

impl Srv {
    /// Lo que hace el cliente de `yo` en este tick.
    fn actuar(&mut self, l: &mut Luchador, rival: i16, pociones: bool) {
        let t = self.ahora();
        let (mp, rp, hp, max_hp, man) = {
            let u = &self.w.users[l.ui as usize];
            let r = &self.w.users[rival as usize];
            (u.pos, r.pos, u.stats.min_hp, u.stats.max_hp, u.stats.min_man)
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
            let slot = if (hp as i32) * 100 < max_hp as i32 * 65 {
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
        let (dx, dy) = distancia(mp, rp);
        let al_lado = dx.abs() + dy.abs() == 1;
        let en_rango = dx.abs() <= 8 && dy.abs() <= 6;
        let con_mana = l.eq.hechizo.is_some() && man >= l.costo_hechizo;
        let flechas = l.eq.flechas > 0
            && self.w.users[l.ui as usize].invent.object[(l.slot_flechas - 1) as usize].amount > 0
            && self.w.users[l.ui as usize].invent.municion_eqp_obj_index > 0;
        let tirar_hechizo = |s: &mut Srv, l: &mut Luchador| {
            let (slot, _) = l.eq.hechizo.unwrap();
            let antes = s.w.users[l.ui as usize].counters.timer_lanzar_spell;
            s.enviar(l.conn, &ClientPacket::CastSpell { spell: slot });
            s.enviar(
                l.conn,
                &ClientPacket::WorkLeftClick { x: rp.x as u8, y: rp.y as u8, skill: skill::MAGIA },
            );
            if s.w.users[l.ui as usize].counters.timer_lanzar_spell != antes {
                l.st.hechizos_intentos += 1;
                if std::env::var("MATRIZ_DEPURAR").is_ok() {
                    let p = s.drain(&[l.conn]);
                    let me = s.w.users[l.ui as usize].pos;
                    for m in p.get(&l.conn).map(|x| x.consola.clone()).unwrap_or_default() {
                        if !m.contains("Nivel") {
                            let r = &s.w.users[rival as usize];
                            let t0 = s.w.tile(rp.map, rp.x, rp.y).map(|t| (t.user_index, t.npc_index)).ok();
                            let t1 = s.w.tile(rp.map, rp.x, rp.y + 1).map(|t| (t.user_index, t.npc_index)).ok();
                            println!("yo {:?} rival {:?} ahora {:?} muerto {} clase {} inv {} oc {} tiles {:?} {:?} rival_ui {} : {m}", (me.x, me.y), (rp.x, rp.y), r.pos, r.flags.muerto, r.clase, r.flags.invisible, r.flags.oculto, t0, t1, rival);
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
                        &ClientPacket::WorkLeftClick { x: rp.x as u8, y: rp.y as u8, skill: skill::PROYECTILES },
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
            Rol::Mago if con_mana && en_rango => {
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
                self.enviar(l.conn, &ClientPacket::Walk { heading: rumbo(dx, dy, eje_x) });
                if self.w.users[l.ui as usize].pos != antes {
                    l.ultimo_paso = t;
                    break;
                }
            }
        }
        if l.rol == Rol::Hibrido && con_mana && en_rango {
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
                self.poner(l.ui, pos.0, roja, POCIONES);
                self.poner(l.ui, pos.1, azul, POCIONES);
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
            if orden.rnd() < 0.5 {
                self.actuar(a, b.ui, pociones);
                self.actuar(b, a.ui, pociones);
            } else {
                self.actuar(b, a.ui, pociones);
                self.actuar(a, b.ui, pociones);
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
    let mut trabajos = Vec::new();
    for &pociones in &[false, true] {
        for &n in &niveles {
            for (i, &a) in CLASES_COMBATE.iter().enumerate() {
                for &b in &CLASES_COMBATE[i..] {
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




