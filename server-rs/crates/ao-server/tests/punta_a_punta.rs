//! Pruebas de punta a punta de los trabajos y sistemas de todos los días, sobre los datos reales
//! con `datos-editados/` encima (como se despliega) y por protocolo, como los manda el cliente:
//! pescar (caña y red), talar, minar, navegar, montar, banco y repartir skills libres (D-253),
//! y lo pendiente de AUDITORIA-3: Portal planar (D-250), `EfectoMagico` (D-251), montar y navegar
//! como V0.9 (D-252).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{heading, obj_type as ot, ranura_equipo as rq, skill};
use ao_game::inv::Obj;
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
        let dst = std::env::temp_dir().join(format!("coverao-punta-datos-{}", std::process::id()));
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

const CONN: i32 = 2;

const CANA: i16 = 881;
const RED: i16 = 138;
const PESCADO: i16 = 139;
const HACHA: i16 = 127;
const LENA: i16 = 58;
const PIQUETE: i16 = 187;
const HIERRO_CRUDO: i16 = 192;
const BARCA: i16 = 474;
const MONTURA_ALTOS: i16 = 1342;
const MANZANA: i16 = 1;

struct Srv {
    w: World,
    ui: i16,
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
        let save = std::env::temp_dir().join(format!("coverao-punta-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\nguardias_defensores = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let cfg = Config::from_toml(&toml).unwrap();
        let w = ao_server::build_world(&cfg).unwrap();
        assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
        let mut s = Srv { w, ui: 0, save };
        s.pj();
        s
    }

    fn drain(&mut self) -> Vec<ServerPacket> {
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        let mut out = Vec::new();
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == CONN => {
                    let mut d = &b[..];
                    loop {
                        match ao_protocol::decode_server(d) {
                            DecodedServer::Packet(p, n) => {
                                out.push(p);
                                d = &d[n..];
                            }
                            DecodedServer::Extra(_, n) => d = &d[n..],
                            _ => break,
                        }
                    }
                }
                NetCmd::Close(k) => self.w.closed(k),
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, p: &ClientPacket) -> Vec<ServerPacket> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(CONN, q.as_slice());
        self.drain()
    }

    fn pj(&mut self) {
        self.w.accept(1, "10.9.3.1");
        self.drain();
        let mut q = ByteQueue::with_capacity(usize::MAX);
        ClientPacket::CreateNewAccount {
            user_name: "puntacta".into(),
            user_password: "clave".into(),
            user_email: "puntacta@example.com".into(),
            user_answer: "r".into(),
            user_question: 1,
        }
        .encode(&mut q)
        .unwrap();
        self.w.data(1, q.as_slice());
        self.drain();
        self.w.accept(CONN, "10.9.3.2");
        self.w.data(CONN, &ao_protocol::hola_cliente_nuevo());
        self.drain();
        self.enviar(&ClientPacket::ConnectAccount { user_name: "puntacta".into(), user_password: "clave".into() });
        self.enviar(&ClientPacket::LoginNewChar {
            user_name: "Andariego".into(),
            account: "puntacta".into(),
            race: 1,
            gender: 1,
            class: 1,
            skills: [0u8; 27],
            homeland: 1,
            fuerza: 18,
            agilidad: 18,
            carisma: 6,
            constitucion: 10,
            inteligencia: 18,
            cabeza: 1,
        });
        self.ui = self.w.sock_slots[&CONN];
        let u = &mut self.w.users[self.ui as usize];
        u.stats.elv = 10;
        u.stats.max_sta = 1000;
        u.stats.min_sta = 1000;
        self.drain();
    }

    fn u(&self) -> &ao_game::user::User {
        &self.w.users[self.ui as usize]
    }

    /// Vacía el inventario y pone los objetos en las casillas 1, 2, ...
    fn dar(&mut self, objs: &[(i16, i16)]) {
        let ui = self.ui;
        let u = &mut self.w.users[ui as usize];
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.weapon_eqp_slot = 0;
        u.invent.armour_eqp_obj_index = 0;
        u.invent.armour_eqp_slot = 0;
        for &(oi, cant) in objs {
            assert!(self.w.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: cant }));
        }
    }

    fn listo(&mut self) {
        let t = self.w.tactual();
        let c = &mut self.w.users[self.ui as usize].counters;
        c.timer_usar = t.wrapping_sub(100_000);
        c.timer_golpe_usar = t.wrapping_sub(100_000);
        c.timer_puede_trabajar = t.wrapping_sub(100_000);
        c.timer_puede_atacar = t.wrapping_sub(100_000);
        c.timer_lanzar_spell = t.wrapping_sub(100_000);
        self.w.users[self.ui as usize].stats.min_sta = 1000;
    }

    fn equipar(&mut self, slot: u8) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::EquipItem { item_slot: slot })
    }

    fn usar(&mut self, slot: u8) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::UseItem { slot })
    }

    fn clic_trabajo(&mut self, x: i16, y: i16, sk: u8) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: sk })
    }

    fn caminar(&mut self, h: u8) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::Walk { heading: h })
    }

    fn ir(&mut self, m: i16, x: i16, y: i16) {
        self.w.warp_user_char(self.ui, m, x, y, false).unwrap();
        self.drain();
    }

    fn skill(&mut self, sk: u8, v: u8) {
        self.w.users[self.ui as usize].stats.user_skills[(sk - 1) as usize] = v;
    }

    fn cantidad(&self, oi: i16) -> i32 {
        self.u().invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
    }

    fn pos(&self) -> (i16, i16, i16) {
        let p = self.u().pos;
        (p.map, p.x, p.y)
    }

    /// Recorre las baldosas de los mapas inseguros (no dungeon) buscando una que cumpla `f`.
    fn buscar(&self, f: impl Fn(&World, i16, i16, i16) -> bool) -> (i16, i16, i16) {
        self.buscar_en(false, f)
    }

    /// Como [`Srv::buscar`]; con `dungeons` también en los dungeons.
    fn buscar_en(&self, dungeons: bool, f: impl Fn(&World, i16, i16, i16) -> bool) -> (i16, i16, i16) {
        for m in 1..=self.w.num_maps() {
            let info = self.w.map_info(m).unwrap();
            if !info.pk || (!dungeons && info.zona.trim().eq_ignore_ascii_case("DUNGEON")) {
                continue;
            }
            for y in 10..90 {
                for x in 10..90 {
                    if f(&self.w, m, x, y) {
                        return (m, x, y);
                    }
                }
            }
        }
        panic!("no se encontró la baldosa");
    }
}

fn tierra(w: &World, m: i16, x: i16, y: i16) -> bool {
    w.legal_pos(m, x, y, false, true).unwrap_or(false) && w.tile(m, x, y).unwrap().trigger == 0
}

fn agua(w: &World, m: i16, x: i16, y: i16) -> bool {
    w.legal_pos(m, x, y, true, false).unwrap_or(false) && w.tile(m, x, y).unwrap().trigger == 0
}

fn mensajes(v: &[ServerPacket]) -> Vec<String> {
    v.iter()
        .filter_map(|p| match p {
            ServerPacket::ConsoleMsg { chat, .. } => Some(chat.clone()),
            _ => None,
        })
        .collect()
}

fn dice(v: &[ServerPacket], texto: &str) -> bool {
    mensajes(v).iter().any(|m| m.contains(texto))
}

fn pide_objetivo(v: &[ServerPacket]) -> Option<u8> {
    v.iter().find_map(|p| match p {
        ServerPacket::WorkRequestTarget { skill } => Some(*skill),
        _ => None,
    })
}

fn hay(v: &[ServerPacket], f: impl Fn(&ServerPacket) -> bool) -> bool {
    v.iter().any(f)
}

// ------------------------------------------------------------------ pescar, talar, minar

/// Tierra con agua dos baldosas al sur: (mapa, x, y de tierra, y del agua).
fn orilla(s: &Srv) -> (i16, i16, i16, i16) {
    let (m, x, y) = s.buscar(|w, m, x, y| tierra(w, m, x, y) && w.hay_agua(m, x, y + 2));
    (m, x, y, y + 2)
}

fn pescar_con(herramienta: i16) {
    let mut s = Srv::nuevo("");
    let (m, x, y, ya) = orilla(&s);
    s.ir(m, x, y);
    s.skill(skill::PESCA, 100);
    s.dar(&[(herramienta, 1)]);
    s.equipar(1);
    assert_eq!(s.u().invent.weapon_eqp_obj_index, herramienta);
    let v = s.usar(1);
    assert_eq!(pide_objetivo(&v), Some(skill::PESCA), "{:?}", mensajes(&v));
    let mut pesco = false;
    for _ in 0..20 {
        let v = s.clic_trabajo(x, ya, skill::PESCA);
        assert!(!dice(&v, "No hay agua"), "{:?}", mensajes(&v));
        if s.cantidad(PESCADO) > 0 {
            pesco = true;
            break;
        }
    }
    assert!(pesco, "no pescó con {herramienta}");
    // En tierra no se pesca.
    let antes = s.cantidad(PESCADO);
    let v = s.clic_trabajo(x, y, skill::PESCA);
    assert_eq!(s.cantidad(PESCADO), antes, "{:?}", mensajes(&v));
}

#[test]
fn pescar_con_cana() {
    pescar_con(CANA);
}

#[test]
fn pescar_con_red() {
    pescar_con(RED);
}

#[test]
fn talar_arboles() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = s.buscar(|w, m, x, y| {
        let oi = w.tile(m, x, y).unwrap().obj_info.obj_index;
        // D-540: en las ciudades no se tala.
        let ciudad = w.ciudad_faccion(m).is_some_and(|c| c.segura);
        oi > 0 && !ciudad && w.obj(oi).unwrap().obj_type == ot::OT_ARBOLES && tierra(w, m, x, y + 1)
    });
    s.ir(m, x, y + 1);
    s.skill(skill::TALAR, 100);
    s.dar(&[(HACHA, 1)]);
    s.equipar(1);
    assert_eq!(pide_objetivo(&s.usar(1)), Some(skill::TALAR));
    let mut talo = false;
    for _ in 0..20 {
        let v = s.clic_trabajo(x, y, skill::TALAR);
        assert!(!dice(&v, "No hay ningún árbol"), "{:?}", mensajes(&v));
        if s.cantidad(LENA) > 0 {
            talo = true;
            break;
        }
    }
    assert!(talo, "no taló");
    // Sin árbol no da leña.
    let antes = s.cantidad(LENA);
    s.clic_trabajo(x, y + 1, skill::TALAR);
    assert_eq!(s.cantidad(LENA), antes);
}

#[test]
fn minar_yacimientos() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = s.buscar_en(true, |w, m, x, y| {
        let oi = w.tile(m, x, y).unwrap().obj_info.obj_index;
        oi > 0 && w.obj(oi).unwrap().mineral_index == HIERRO_CRUDO && tierra(w, m, x + 1, y)
    });
    s.ir(m, x + 1, y);
    s.skill(skill::MINERIA, 100);
    s.dar(&[(PIQUETE, 1)]);
    s.equipar(1);
    assert_eq!(pide_objetivo(&s.usar(1)), Some(skill::MINERIA));
    let mut mino = false;
    for _ in 0..40 {
        let v = s.clic_trabajo(x, y, skill::MINERIA);
        assert!(!dice(&v, "no hay ningún yacimiento"), "{:?}", mensajes(&v));
        if s.cantidad(HIERRO_CRUDO) > 0 {
            mino = true;
            break;
        }
    }
    assert!(mino, "no minó");
}

// ------------------------------------------------------------------ navegar

/// Tierra con agua navegable al este y, siguiendo al este, agua sin tierra alrededor.
fn costa(s: &Srv) -> (i16, i16, i16) {
    s.buscar(|w, m, x, y| {
        tierra(w, m, x, y)
            && agua(w, m, x + 1, y)
            && (x + 2..=x + 4).all(|xx| agua(w, m, xx, y))
            && [(x + 3, y - 1), (x + 3, y + 1), (x + 4, y)].iter().all(|&(a, b)| w.hay_agua(m, a, b))
    })
}

#[test]
fn navegar_sube_y_baja_solo_en_la_costa() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = costa(&s);
    s.skill(skill::NAVEGACION, 100);
    s.dar(&[(BARCA, 1)]);

    // Lejos del agua no sube.
    let (mt, xt, yt) = s.buscar(|w, m, x, y| {
        tierra(w, m, x, y) && (-1..=1).all(|d| !w.hay_agua(m, x + d, y) && !w.hay_agua(m, x, y + d))
    });
    s.ir(mt, xt, yt);
    let v = s.usar(1);
    assert!(dice(&v, "aproximarte al agua"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.navegando, 0);
    // D-439: con las ranuras de equipo, usar la barca la pasó a su ranura; se usa desde ahí.
    assert_eq!(s.u().invent.object[rq::BARCA as usize - 1].obj_index, BARCA);

    // En la costa sube.
    s.ir(m, x, y);
    let v = s.usar(rq::BARCA);
    assert!(hay(&v, |p| matches!(p, ServerPacket::NavigateToggle)), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.navegando, 1);
    assert_eq!(s.u().invent.barco_obj_index, BARCA);
    // Navegando no se camina por tierra: al agua sí.
    s.caminar(heading::EAST);
    assert_eq!(s.pos(), (m, x + 1, y));
    s.caminar(heading::EAST);
    s.caminar(heading::EAST);
    assert_eq!(s.pos(), (m, x + 3, y));

    // Mar adentro no se baja.
    let v = s.usar(rq::BARCA);
    assert!(dice(&v, "acercarte a la costa"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.navegando, 1);

    // Vuelve a la costa, baja y camina a tierra.
    s.caminar(heading::WEST);
    s.caminar(heading::WEST);
    assert_eq!(s.pos(), (m, x + 1, y));
    let v = s.usar(rq::BARCA);
    assert!(hay(&v, |p| matches!(p, ServerPacket::NavigateToggle)), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.navegando, 0);
    s.caminar(heading::WEST);
    assert_eq!(s.pos(), (m, x, y));
    // A pie no se entra al agua.
    s.caminar(heading::EAST);
    assert_eq!(s.pos(), (m, x, y));
}

#[test]
fn navegar_pide_skill() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = costa(&s);
    s.ir(m, x, y);
    s.skill(skill::NAVEGACION, 10);
    s.dar(&[(BARCA, 1)]);
    let v = s.usar(1);
    assert!(dice(&v, "puntos en navegacion"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.navegando, 0);
}

/// Como V0.9 (`DoNavega`): subir al barco montado baja de la montura; navegando no se monta.
#[test]
fn barco_y_montura() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = costa(&s);
    s.ir(m, x, y);
    s.skill(skill::NAVEGACION, 100);
    s.skill(skill::EQUITACION, 100);
    s.dar(&[(MONTURA_ALTOS, 1), (BARCA, 1)]);
    s.usar(1);
    assert_eq!(s.u().flags.montando, 1);
    let v = s.usar(2);
    assert_eq!(s.u().flags.navegando, 1, "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0, "sigue montado en el barco");
    assert_eq!(s.u().invent.montura_obj_index, 0);
    assert!(hay(&v, |p| matches!(p, ServerPacket::EquitateToggle)));
    // D-439: la montura quedó en su ranura.
    let v = s.usar(rq::MONTURA);
    assert!(dice(&v, "No puedes montar mientras navegas"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0);
}

// ------------------------------------------------------------------ montar

#[test]
fn montar_y_desmontar() {
    let mut s = Srv::nuevo("");
    let (m, x, y) = s.buscar(|w, m, x, y| tierra(w, m, x, y) && tierra(w, m, x + 1, y));
    s.ir(m, x, y);
    s.dar(&[(MONTURA_ALTOS, 1)]);

    // Sin skill no monta.
    s.skill(skill::EQUITACION, 0);
    let v = s.usar(1);
    assert!(dice(&v, "puntos en equitación"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0);
    // D-439: con las ranuras de equipo, la montura pasó a su ranura; se usa desde ahí.
    assert_eq!(s.u().invent.object[rq::MONTURA as usize - 1].obj_index, MONTURA_ALTOS);

    s.skill(skill::EQUITACION, 100);
    let v = s.usar(rq::MONTURA);
    assert!(hay(&v, |p| matches!(p, ServerPacket::EquitateToggle)), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 1);
    assert_eq!(s.u().invent.montura_obj_index, MONTURA_ALTOS);
    assert_eq!(s.u().ch.body, s.w.obj(MONTURA_ALTOS).unwrap().ropaje);
    // Montado camina.
    s.caminar(heading::EAST);
    assert_eq!(s.pos(), (m, x + 1, y));

    let v = s.usar(rq::MONTURA);
    assert!(hay(&v, |p| matches!(p, ServerPacket::EquitateToggle)), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0);
    assert_eq!(s.u().invent.montura_obj_index, 0);
    assert_ne!(s.u().ch.body, s.w.obj(MONTURA_ALTOS).unwrap().ropaje);

    // Muerto no monta.
    s.w.users[s.ui as usize].flags.muerto = 1;
    let v = s.usar(rq::MONTURA);
    assert!(dice(&v, "Los muertos no dominan"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0);
}

/// Como V0.9 (`DoEquita`): en un dungeon no se monta.
#[test]
fn no_se_monta_en_dungeon() {
    let mut s = Srv::nuevo("");
    let mut lugar = None;
    'f: for m in 1..=s.w.num_maps() {
        let info = s.w.map_info(m).unwrap();
        if !info.zona.trim().eq_ignore_ascii_case("DUNGEON") {
            continue;
        }
        for y in 10..90 {
            for x in 10..90 {
                if tierra(&s.w, m, x, y) {
                    lugar = Some((m, x, y));
                    break 'f;
                }
            }
        }
    }
    let (m, x, y) = lugar.expect("no hay dungeons");
    s.ir(m, x, y);
    s.skill(skill::EQUITACION, 100);
    s.dar(&[(MONTURA_ALTOS, 1)]);
    let v = s.usar(1);
    assert!(dice(&v, "No puedes montar aquí"), "{:?}", mensajes(&v));
    assert_eq!(s.u().flags.montando, 0);
}

// ------------------------------------------------------------------ banco

#[test]
fn banco_depositar_y_retirar() {
    let mut s = Srv::nuevo("");
    let ni = (1..=s.w.last_npc)
        .find(|&i| {
            let n = &s.w.npcs[i as usize];
            n.flags.npc_active && n.npc_type == 4
        })
        .expect("no hay banquero");
    let np = s.w.npcs[ni as usize].pos;
    let (m, x, y) = (|| {
        for dy in -2i16..=2 {
            for dx in -2i16..=2 {
                if s.w.legal_pos(np.map, np.x + dx, np.y + dy, false, true).unwrap_or(false) {
                    return (np.map, np.x + dx, np.y + dy);
                }
            }
        }
        panic!("el banquero no tiene lugar al lado");
    })();
    s.ir(m, x, y);
    s.dar(&[(MANZANA, 10)]);
    s.w.users[s.ui as usize].stats.gld = 5_000;

    // Sin banquero elegido no abre.
    let v = s.enviar(&ClientPacket::BankStart);
    assert!(!hay(&v, |p| matches!(p, ServerPacket::BankInit)));

    s.enviar(&ClientPacket::LeftClick { x: np.x as u8, y: np.y as u8 });
    assert_eq!(s.u().flags.target_npc, ni);
    let v = s.enviar(&ClientPacket::BankStart);
    assert!(hay(&v, |p| matches!(p, ServerPacket::BankInit)), "{:?}", mensajes(&v));

    let v = s.enviar(&ClientPacket::BankDeposit { slot: 1, amount: 4 });
    assert!(hay(&v, |p| matches!(p, ServerPacket::ChangeBankSlot { .. })), "{:?}", mensajes(&v));
    assert_eq!(s.cantidad(MANZANA), 6);
    assert_eq!(s.u().banco_invent.object[0].obj_index, MANZANA);
    assert_eq!(s.u().banco_invent.object[0].amount, 4);

    s.enviar(&ClientPacket::BankExtractItem { slot: 1, amount: 3 });
    assert_eq!(s.cantidad(MANZANA), 9);
    assert_eq!(s.u().banco_invent.object[0].amount, 1);

    // Oro: no más del que hay.
    s.enviar(&ClientPacket::BankDepositGold { amount: 9_000 });
    assert_eq!((s.u().stats.gld, s.u().stats.banco), (5_000, 0));
    s.enviar(&ClientPacket::BankDepositGold { amount: 2_000 });
    assert_eq!((s.u().stats.gld, s.u().stats.banco), (3_000, 2_000));
    s.enviar(&ClientPacket::BankExtractGold { amount: 2_500 });
    assert_eq!((s.u().stats.gld, s.u().stats.banco), (3_000, 2_000));
    s.enviar(&ClientPacket::BankExtractGold { amount: 500 });
    assert_eq!((s.u().stats.gld, s.u().stats.banco), (3_500, 1_500));

    let v = s.enviar(&ClientPacket::BankEnd);
    assert!(!s.u().flags.comerciando, "{:?}", mensajes(&v));

    // Lo depositado sigue al volver a entrar.
    s.w.close_socket(s.ui, true);
    s.drain();
    s.w.closed(CONN);
    s.w.accept(CONN, "10.9.3.2");
    s.w.data(CONN, &ao_protocol::hola_cliente_nuevo());
    s.drain();
    s.enviar(&ClientPacket::ConnectAccount { user_name: "puntacta".into(), user_password: "clave".into() });
    s.enviar(&ClientPacket::LoginExistingChar { user_name: "Andariego".into(), cuenta: "puntacta".into() });
    s.ui = s.w.sock_slots[&CONN];
    assert!(s.u().flags.user_logged);
    assert_eq!(s.u().stats.banco, 1_500);
    assert_eq!(s.u().banco_invent.object[0].obj_index, MANZANA);
    assert_eq!(s.u().banco_invent.object[0].amount, 1);
}

// ------------------------------------------------------------------ skills libres

#[test]
fn asignar_skills_libres() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].stats.skill_pts = 10;
    s.w.users[ui as usize].stats.elv = 40;
    s.skill(skill::MAGIA, 98);
    let mut p = [0u8; 27];
    p[(skill::PESCA - 1) as usize] = 5;
    p[(skill::MAGIA - 1) as usize] = 4; // 98 + 4: se recorta a 100 y devuelve 2.
    s.enviar(&ClientPacket::ModifySkills { points: p });
    let u = s.u();
    assert_eq!(u.stats.user_skills[(skill::PESCA - 1) as usize], 5);
    assert_eq!(u.stats.user_skills[(skill::MAGIA - 1) as usize], 100);
    assert_eq!(u.stats.skill_pts, 3);

    // Más de los que tiene: no asigna nada (el VB6 además corta la conexión).
    let mut p = [0u8; 27];
    p[(skill::TALAR - 1) as usize] = 4;
    s.enviar(&ClientPacket::ModifySkills { points: p });
    assert_eq!(s.w.users[ui as usize].stats.user_skills[(skill::TALAR - 1) as usize], 0);
}

/// D-552: los puntos libres respetan el tope del nivel, menos en los oficios; lo que sobra vuelve y el
/// que ya lo pasaba no pierde nada. Con la opción apagada, hasta 100 como el VB6.
#[test]
fn asignar_skills_hasta_el_tope_del_nivel() {
    let i = |k: u8| (k - 1) as usize;
    for (opcion, armas, vuelven) in [("", 20, 25), ("skills_tope_nivel = false\n", 45, 0)] {
        let mut s = Srv::nuevo(opcion);
        let ui = s.ui as usize;
        s.w.users[ui].stats.elv = 8;
        s.w.users[ui].stats.skill_pts = 100;
        s.skill(skill::ARMAS, 15);
        s.skill(skill::TACTICAS, 60);
        let mut p = [0u8; 27];
        (p[i(skill::ARMAS)], p[i(skill::MINERIA)]) = (30, 40);
        let v = s.enviar(&ClientPacket::ModifySkills { points: p });
        let st = &s.u().stats;
        assert_eq!([skill::ARMAS, skill::MINERIA, skill::TACTICAS].map(|k| st.user_skills[i(k)]), [armas, 40, 60]);
        assert_eq!(st.skill_pts, 30 + vuelven);
        assert_eq!(dice(&v, "Volvieron 25 puntos"), vuelven > 0, "{:?}", mensajes(&v));
    }
}

/// D-552: con el VB6 un mago necesitaba 80, 110 y 130 de Navegación; ahora todos los barcos se alcanzan.
#[test]
fn los_barcos_se_pueden_usar() {
    let pide = |opcion: &str, clase: u8| {
        let s = Srv::nuevo(opcion);
        [474, 475, 476].map(|o| s.w.navegacion_que_pide(clase as i32, s.w.data.objs.get(o).unwrap()))
    };
    use ao_data::consts::class;
    assert_eq!(pide("", class::MAGO), [40, 55, 65]);
    assert_eq!(pide("", class::MERCENARIO), [30, 41, 48]);
    assert_eq!(pide("navegacion_alcanzable = false\n", class::MAGO), [80, 110, 130]);
    assert_eq!(pide("navegacion_alcanzable = false\n", class::PESCADOR), [40, 55, 65]);
}

/// Fiel al VB6 (`montar_navegar_v09 = false`): la montura no pide skill, se sigue montado en el
/// barco y en un dungeon se monta.
#[test]
fn montar_y_navegar_como_el_vb6() {
    let mut s = Srv::nuevo("montar_navegar_v09 = false\n");
    let (m, x, y) = costa(&s);
    s.ir(m, x, y);
    s.skill(skill::NAVEGACION, 100);
    s.skill(skill::EQUITACION, 0);
    s.dar(&[(MONTURA_ALTOS, 1), (BARCA, 1)]);
    s.usar(1);
    assert_eq!(s.u().flags.montando, 1, "el VB6 no lee MinSkill de las monturas");
    s.usar(2);
    assert_eq!(s.u().flags.navegando, 1);
    assert_eq!(s.u().flags.montando, 1);
}

// ------------------------------------------------------------------ D-250 Portal planar

const HECHIZO_PORTAL: i16 = 53;
const OBJ_PORTAL: i16 = 672;

impl Srv {
    /// Deja al personaje listo para lanzar el hechizo `h` desde la casilla 1.
    fn mago(&mut self, h: i16) {
        let u = &mut self.w.users[self.ui as usize];
        u.stats.user_hechizos[0] = h;
        u.stats.max_man = 5000;
        u.stats.min_man = 5000;
        u.stats.elv = 40;
        u.flags.modo_combate = true;
        u.flags.hambre = 0;
        u.flags.sed = 0;
        self.skill(skill::MAGIA, 100);
    }

    fn lanzar_en(&mut self, x: i16, y: i16) -> Vec<ServerPacket> {
        self.listo();
        self.enviar(&ClientPacket::CastSpell { spell: 1 });
        self.listo();
        self.enviar(&ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: skill::MAGIA })
    }
}

#[test]
fn portal_planar_lleva_a_intermundia() {
    let mut s = Srv::nuevo("");
    let sp = s.w.data.spells.get(HECHIZO_PORTAL as i32).unwrap().clone();
    assert_eq!((sp.tipo, sp.teleport_map, sp.teleport_x, sp.teleport_y), (5, 49, 50, 50));
    assert!(s.w.legal_pos(49, 50, 50, false, true).unwrap(), "Intermundia (49,50,50) no es pisable");
    s.mago(HECHIZO_PORTAL);

    // En zona segura no se puede.
    let (ms, xs, ys) = (1..=s.w.num_maps())
        .find_map(|m| {
            (20..80).find_map(|y| {
                (20..80).find_map(|x| {
                    let ok = |x| {
                        s.w.legal_pos(m, x, y, false, true).unwrap_or(false) && s.w.tile(m, x, y).unwrap().trigger == 4
                    };
                    (ok(x) && ok(x + 1)).then_some((m, x, y))
                })
            })
        })
        .unwrap();
    s.ir(ms, xs, ys);
    let v = s.lanzar_en(xs + 1, ys);
    assert!(dice(&v, "No puedes crear un portal"), "{:?}", mensajes(&v));
    assert_eq!(s.u().stats.min_man, 5000);

    let (m, x, y) = s.buscar(|w, m, x, y| tierra(w, m, x, y) && tierra(w, m, x + 1, y) && tierra(w, m, x + 2, y));
    s.ir(m, x, y);
    let v = s.lanzar_en(x + 1, y);
    assert_eq!(s.u().stats.min_man, 5000 - 2100, "{:?}", mensajes(&v));
    assert_eq!(s.w.portales.len(), 1);
    // Uno a la vez.
    let v = s.lanzar_en(x + 2, y);
    assert!(dice(&v, "Debes esperar"), "{:?}", mensajes(&v));
    assert_eq!(s.w.portales.len(), 1);

    for _ in 0..4 {
        s.w.pasar_segundo();
    }
    assert_eq!(s.w.tile(m, x + 1, y).unwrap().tile_exit.map, 0, "abre antes de los 5 s");
    s.w.pasar_segundo();
    let t = s.w.tile(m, x + 1, y).unwrap();
    assert_eq!((t.tile_exit.map, t.tile_exit.x, t.tile_exit.y), (49, 50, 50));
    assert_eq!(t.obj_info.obj_index, OBJ_PORTAL);
    s.drain();

    // Pisarlo lleva a Intermundia.
    s.caminar(heading::EAST);
    s.w.game_timer_user(s.ui).unwrap(); // las salidas se revisan en el GameTimer, como el VB6
    assert_eq!(s.pos(), (49, 50, 50));

    // A los 15 s se cierra.
    for _ in 5..15 {
        s.w.pasar_segundo();
    }
    let t = s.w.tile(m, x + 1, y).unwrap();
    assert_eq!(t.tile_exit.map, 0);
    assert_eq!(t.obj_info.obj_index, 0);
    assert!(s.w.portales.is_empty());
}

#[test]
fn portal_planar_se_cancela_si_el_mago_se_va() {
    let mut s = Srv::nuevo("");
    s.mago(HECHIZO_PORTAL);
    let (m, x, y) = s.buscar(|w, m, x, y| tierra(w, m, x, y) && tierra(w, m, x + 1, y));
    s.ir(m, x, y);
    s.lanzar_en(x + 1, y);
    assert_eq!(s.w.portales.len(), 1);
    // Se va del mapa antes de que abra.
    let (m2, x2, y2) = s.buscar(|w, m2, x, y| m2 != m && tierra(w, m2, x, y));
    s.ir(m2, x2, y2);
    for _ in 0..5 {
        s.w.pasar_segundo();
    }
    assert!(s.w.portales.is_empty());
    assert_eq!(s.w.tile(m, x + 1, y).unwrap().tile_exit.map, 0);
}

/// Fiel al VB6 (`portal_planar = false`): el `Tipo=5` no hace nada y no cobra.
#[test]
fn portal_planar_apagado() {
    let mut s = Srv::nuevo("portal_planar = false\n");
    s.mago(HECHIZO_PORTAL);
    let (m, x, y) = s.buscar(|w, m, x, y| tierra(w, m, x, y) && tierra(w, m, x + 1, y));
    s.ir(m, x, y);
    s.lanzar_en(x + 1, y);
    assert_eq!(s.u().stats.min_man, 5000);
    assert!(s.w.portales.is_empty());
}

// ------------------------------------------------------------------ D-251 EfectoMagico

const ANILLO_GUERRERO_20: i16 = 734; // EfectoMagico=3, QueSkill=2 (D-505), CuantoAumento=20
const BOTAS_CELERIDAD: i16 = 752; // EfectoMagico=2, QueAtributo=2, CuantoAumento=10
const BRAZALETE_OGRO: i16 = 707; // EfectoMagico=6, CuantoAumento=30
const BACULO_HECHICERO: i16 = 1181; // EfectoMagico=14, CuantoAumento=10
const AMULETO_SILENCIO: i16 = 755; // EfectoMagico=16

#[test]
fn anillos_suman_skill_y_atributo() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].stats.elv = 40;
    let d = s.w.obj(ANILLO_GUERRERO_20).unwrap().clone();
    assert_eq!((d.efecto_magico, d.que_skill, d.cuanto_aumento), (3, 2, 20));
    let sk = |s: &Srv| s.u().stats.user_skills[(skill::ARMAS - 1) as usize];

    // Skill.
    s.skill(skill::ARMAS, 30);
    s.dar(&[(ANILLO_GUERRERO_20, 1), (BOTAS_CELERIDAD, 1)]);
    s.equipar(1);
    assert_eq!(s.u().invent.anillo_eqp_obj_index, ANILLO_GUERRERO_20);
    assert_eq!(sk(&s), 50);
    s.equipar(1); // de nuevo: lo quita
    assert_eq!(s.u().invent.anillo_eqp_obj_index, 0);
    assert_eq!(sk(&s), 30);

    // Repartir skills con el anillo puesto: el tope de 100 no cuenta el bonus.
    s.skill(skill::ARMAS, 95);
    s.equipar(1);
    assert_eq!(sk(&s), 115);
    s.w.users[ui as usize].stats.skill_pts = 10;
    let mut p = [0u8; 27];
    p[(skill::ARMAS - 1) as usize] = 10;
    s.enviar(&ClientPacket::ModifySkills { points: p });
    assert_eq!(sk(&s), 120);
    assert_eq!(s.u().stats.skill_pts, 5);
    s.equipar(1);
    assert_eq!(sk(&s), 100);

    // Atributo (Agilidad), también en la copia que restauran las pociones.
    let ag = s.u().stats.user_atributos[1];
    let bk = s.u().stats.user_atributos_backup[1];
    let v = s.equipar(2);
    assert_eq!(s.u().invent.anillo_eqp_obj_index, BOTAS_CELERIDAD, "{:?}", mensajes(&v));
    assert_eq!(s.u().stats.user_atributos[1], ag + 10);
    assert_eq!(s.u().stats.user_atributos_backup[1], bk + 10);
    assert!(hay(&v, |p| matches!(p, ServerPacket::Agilidad { .. })));
    // Cambiar de anillo saca el bonus del anterior.
    s.equipar(1);
    assert_eq!(s.u().stats.user_atributos[1], ag);
    assert_eq!(sk(&s), 120);
    s.equipar(1);

    // Al morir se desequipa y se va el bonus.
    s.equipar(2);
    s.w.users[ui as usize].stats.min_hp = 0;
    s.w.user_die(ui);
    assert_eq!(s.u().stats.user_atributos[1], ag);
}

#[test]
fn efectos_magicos_de_combate() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].stats.elv = 40;
    s.w.users[ui as usize].clase = ao_data::consts::class::MAGO as i32;
    s.dar(&[(BRAZALETE_OGRO, 1), (BACULO_HECHICERO, 1), (AMULETO_SILENCIO, 1)]);
    let ni = (1..=s.w.last_npc).find(|&i| s.w.npcs[i as usize].flags.npc_active).unwrap();
    assert_eq!(s.w.golpe_magico_vs_npc(ui, ni), 0);
    s.equipar(1);
    assert_eq!(s.w.golpe_magico_vs_npc(ui, ni), 30);
    assert_eq!(s.w.golpe_magico_vs_npc(ui, 0), 0, "sólo contra NPC");
    assert_eq!(s.w.dano_magico_arma(ui), 0);
    let v = s.equipar(2);
    assert_eq!(s.u().invent.weapon_eqp_obj_index, BACULO_HECHICERO, "{:?}", mensajes(&v));
    assert_eq!(s.w.dano_magico_arma(ui), 10);
    assert!(!s.w.anillo_de_silencio(ui));
    s.equipar(3);
    assert!(s.w.anillo_de_silencio(ui));
}

/// Fiel al VB6 (`efecto_magico = false`): los anillos no suman nada.
#[test]
fn efecto_magico_apagado() {
    let mut s = Srv::nuevo("efecto_magico = false\n");
    s.w.users[s.ui as usize].stats.elv = 40;
    s.skill(skill::ARMAS, 30);
    s.w.users[s.ui as usize].clase = ao_data::consts::class::MAGO as i32;
    s.dar(&[(ANILLO_GUERRERO_20, 1), (BACULO_HECHICERO, 1)]);
    s.equipar(1);
    assert_eq!(s.u().stats.user_skills[(skill::ARMAS - 1) as usize], 30);
    s.equipar(2);
    assert_eq!(s.w.dano_magico_arma(s.ui), 0);
}

// ------------------------------------------------------------------ D-505 efectos de los anillos

/// Cada anillo de skill sube la skill de su nombre (traían la numeración vieja de Argentum).
#[test]
fn cada_anillo_de_skill_sube_la_de_su_nombre() {
    let s = Srv::nuevo("");
    for (oi, sk) in [
        (653, skill::MAGIA),
        (734, skill::ARMAS),
        (858, skill::ARMAS),
        (735, skill::OCULTARSE),
        (737, skill::MUSICA),
        (738, skill::PROYECTILES),
        (739, skill::APUNALAR),
        (974, skill::ROBAR),
        (975, skill::ARTES),
    ] {
        let o = s.w.obj(oi).unwrap();
        assert_eq!((o.efecto_magico, o.que_skill), (3, sk), "{oi} {}", o.name);
    }
}

/// Todo anillo mágico lo tira alguna criatura que está en un mapa y que se puede matar cerca del
/// nivel que pide.
#[test]
fn los_anillos_caen_de_criaturas_de_su_nivel() {
    let s = Srv::nuevo("");
    let mut mejor: std::collections::BTreeMap<i16, i32> = Default::default();
    for ni in 1..=s.w.last_npc {
        let n = &s.w.npcs[ni as usize];
        if !n.flags.npc_active || n.hostile != 1 || n.attackable != 1 {
            continue;
        }
        for o in n.invent.object.iter().filter(|o| o.obj_index > 0) {
            let v = mejor.entry(o.obj_index).or_insert(i32::MAX);
            *v = (*v).min(n.stats.max_hp);
        }
    }
    for (i, o) in s.w.data.objs.objs.iter().enumerate() {
        // El carro de minería (12) es de los trabajadores y se consigue aparte.
        if o.obj_type != ot::OT_ANILLO || matches!(o.efecto_magico, 0 | 12) || o.min_elv == 0 {
            continue;
        }
        let vida = mejor.get(&(i as i16 + 1)).copied().unwrap_or(i32::MAX);
        let tope = match o.min_elv {
            0..=14 => 450,
            15..=20 => 1200,
            21..=30 => 4000,
            // D-509: de nivel 35 en adelante ya son de criaturas fuertes y de jefes.
            31..=40 => 16_000,
            // D-581: el Dragón Verde, que entre cinco se mata en dos minutos.
            41..=54 => 90_000,
            _ => 350_000,
        };
        if o.efecto_magico == ao_data::objs::efecto_magico::SOSTIENE_INVISIBILIDAD {
            continue; // sólo lo tira el Señor de la Oscuridad (su prueba está más abajo)
        }
        assert!(vida <= tope, "{} (nivel {}): la criatura más fácil que lo tira tiene {vida} de vida", o.name, o.min_elv);
    }
}

/// D-507: los tres escudos de los dragones (nadie los daba) caen de criaturas que están en el
/// mapa, con ícono distinto cada uno, y no defienden más que el mejor que se fabrica (1002).
#[test]
fn los_dragones_tiran_sus_escudos() {
    let s = Srv::nuevo("");
    let objs = &s.w.data.objs.objs;
    let tope = objs[1002 - 1].max_def;
    let mut iconos = std::collections::BTreeSet::new();
    for oi in [652i16, 654, 736] {
        let o = &objs[oi as usize - 1];
        let tiran = (1..=s.w.last_npc as usize)
            .filter(|&ni| s.w.npcs[ni].flags.npc_active)
            .filter(|&ni| s.w.npcs[ni].invent.object.iter().any(|x| x.obj_index == oi && x.prob_tirar > 0))
            .count();
        assert!(tiran > 0, "nadie tira {}", o.name);
        assert!(o.max_def <= tope, "{}: {} > {tope}", o.name, o.max_def);
        assert!(o.valor < 100_000, "{} se vende por una fortuna: {}", o.name, o.valor);
        assert!(iconos.insert(o.grh_index), "{} repite ícono", o.name);
    }
}

fn poner_anillo(s: &mut Srv, oi: i16) {
    s.w.users[s.ui as usize].stats.elv = 50;
    s.dar(&[(oi, 1)]);
    let v = s.equipar(1);
    assert_eq!(s.u().invent.anillo_eqp_obj_index, oi, "{:?}", mensajes(&v));
}

#[test]
fn anillo_de_regeneracion_y_quinta_esencia() {
    let tics = |s: &mut Srv| {
        let ui = s.ui;
        let u = &mut s.w.users[ui as usize];
        u.stats.max_hp = 500;
        u.stats.min_hp = 100;
        u.counters.hp_counter = 0;
        let mut e = false;
        let mut n = 0;
        while !e {
            s.w.sanar(ui, &mut e, 100).unwrap();
            n += 1;
        }
        n
    };
    let mana = |s: &mut Srv| {
        let ui = s.ui;
        let u = &mut s.w.users[ui as usize];
        u.stats.max_man = 2000;
        u.stats.min_man = 0;
        u.flags.meditando = true;
        for _ in 0..200 {
            let t = s.w.tactual();
            s.w.users[ui as usize].counters.intervalo_meditar = t.wrapping_sub(1000);
            s.w.do_meditar(ui).unwrap();
            if s.u().stats.min_man > 0 {
                break;
            }
        }
        s.u().stats.min_man as i32
    };
    let mut s = Srv::nuevo("");
    let (t0, m0) = (tics(&mut s), mana(&mut s));
    poner_anillo(&mut s, 670);
    assert_eq!((t0, tics(&mut s)), (101, 61));
    poner_anillo(&mut s, 706);
    let m1 = mana(&mut s);
    assert!(m0 > 0 && m1 == m0 + m0 * 40 / 100, "{m0} {m1}");
    // Apagado, como V0.9: nada.
    let mut s = Srv::nuevo("efectos_anillos = false\n");
    poner_anillo(&mut s, 670);
    assert_eq!(tics(&mut s), 101);
}

#[test]
fn orbes_de_veneno_fuego_y_agua() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    let ni = (1..=s.w.last_npc)
        .find(|&i| {
            let n = &s.w.npcs[i as usize];
            n.flags.npc_active && n.hostile == 1 && n.flags.afecta_paralisis == 0
        })
        .unwrap();
    let veces = |s: &mut Srv, f: &dyn Fn(&mut World)| (0..4000).filter(|_| {
        s.w.npcs[ni as usize].flags.envenenado = 0;
        s.w.npcs[ni as usize].flags.paralizado = 0;
        s.w.npcs[ni as usize].flags.golpe_paraliza_hasta = 0;
        f(&mut s.w);
        let n = &s.w.npcs[ni as usize].flags;
        n.envenenado > 0 || n.paralizado > 0
    }).count();
    assert_eq!(veces(&mut s, &|w| w.anillo_envenena_npc(ui, ni)), 0, "sin orbe");
    poner_anillo(&mut s, 57);
    let n = veces(&mut s, &|w| w.anillo_envenena_npc(ui, ni));
    assert!((320..=480).contains(&n), "10 %: {n} de 4000");
    assert!(s.w.npcs[ni as usize].contadores.veneno_restante > 0);
    poner_anillo(&mut s, 869);
    let n = veces(&mut s, &|w| w.nudillos_paralizan_npc(ui, ni));
    assert!((140..=265).contains(&n), "5 %: {n} de 4000");
    assert_eq!(s.w.fuego_del_anillo(ui), 0);
    poner_anillo(&mut s, 868);
    let n = (0..4000).filter(|_| s.w.fuego_del_anillo(ui) == 40).count();
    assert!((510..=690).contains(&n), "15 %: {n} de 4000");
}

#[test]
fn anillo_de_defensa_magica_y_experto() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.skill(skill::RESISTENCIA, 0);
    let antes = s.w.reducir_dano_magico(ui, 200).unwrap();
    poner_anillo(&mut s, 708);
    s.skill(skill::RESISTENCIA, 0);
    assert_eq!((antes, s.w.reducir_dano_magico(ui, 200).unwrap()), (200, 180));

    // Experto: 20 % más seguido.
    let subidas = |s: &mut Srv| {
        s.w.users[ui as usize].flags.hambre = 0;
        s.w.users[ui as usize].flags.sed = 0;
        (0..60_000)
            .filter(|_| {
                s.skill(skill::TALAR, 10);
                s.w.subir_skill(ui, skill::TALAR).unwrap();
                s.u().stats.user_skills[(skill::TALAR - 1) as usize] > 10
            })
            .count()
    };
    let sin = subidas(&mut s);
    poner_anillo(&mut s, 1149);
    let con = subidas(&mut s);
    let mas = con as f64 / sin as f64;
    assert!((1.08..1.35).contains(&mas), "{sin} → {con}");
}

/// Con el anillo puesto la skill sigue subiendo (el bono no cuenta para el tope del nivel) y el
/// tope de las pociones de agilidad no lo duplica.
#[test]
fn el_bono_no_frena_la_skill_ni_sube_el_tope_de_las_pociones() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.skill(skill::ARMAS, 95);
    poner_anillo(&mut s, ANILLO_GUERRERO_20);
    s.w.users[ui as usize].flags.hambre = 0;
    s.w.users[ui as usize].flags.sed = 0;
    for _ in 0..20_000 {
        s.w.subir_skill(ui, skill::ARMAS).unwrap();
    }
    assert_eq!(s.u().stats.user_skills[(skill::ARMAS - 1) as usize], 120, "100 propios + 20 del anillo");
    assert_eq!(s.w.skill_efectiva(ui, skill::ARMAS), 100, "en la pelea cuenta hasta 100");
    s.equipar(1);

    let propia = s.u().stats.user_atributos_backup[1];
    s.w.users[ui as usize].stats.user_atributos_backup[1] = 16;
    s.w.users[ui as usize].stats.user_atributos[1] = 16;
    assert!(propia > 0);
    poner_anillo(&mut s, BOTAS_CELERIDAD);
    assert_eq!(s.w.tope_atributo(ui, 1, 26), 32, "2 × 16, sin contar el +10");
    assert_eq!(s.w.tope_atributo(ui, 0, 18), 2 * s.u().stats.user_atributos_backup[0] as i32);
}

/// Un personaje guardado con el anillo puesto antes de D-505 tenía sumada otra skill: al entrar
/// se le saca y se le pone la buena; guardado de nuevo ya no se toca.
#[test]
fn el_anillo_puesto_se_corrige_al_entrar() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.skill(skill::ARMAS, 60);
    s.skill(skill::ARROJADIZAS, 30);
    poner_anillo(&mut s, ANILLO_GUERRERO_20);
    let sk = |s: &Srv, k: u8| s.u().stats.user_skills[(k - 1) as usize];
    assert_eq!((sk(&s, skill::ARMAS), sk(&s, skill::ARROJADIZAS)), (80, 30));
    // Como lo dejaba la versión de antes: +20 en la 5 (Armas Arrojadizas).
    s.skill(skill::ARMAS, 60);
    s.skill(skill::ARROJADIZAS, 50);
    s.w.users[ui as usize].invent.anillo_bonus = (0, 0, 0);
    s.w.anillo_al_cargar(ui, None);
    assert_eq!((sk(&s, skill::ARMAS), sk(&s, skill::ARROJADIZAS)), (80, 30));
    let b = s.u().invent.anillo_bonus;
    assert_eq!(b, (3, skill::ARMAS, 20));
    s.w.anillo_al_cargar(ui, Some(b));
    assert_eq!((sk(&s, skill::ARMAS), sk(&s, skill::ARROJADIZAS)), (80, 30));
    s.equipar(1);
    assert_eq!((sk(&s, skill::ARMAS), sk(&s, skill::ARROJADIZAS)), (60, 30));
}

// ------------------------------------------------------------------ accesorios 35-55 y jefes (D-509)

/// Vida y maná: suman mientras están puestos, no curan al ponerlos y sobreviven a volver a entrar.
#[test]
fn colgantes_de_vida_y_mana() {
    let mut s = Srv::nuevo("");
    let ui = s.ui as usize;
    {
        let u = &mut s.w.users[ui];
        u.stats.elv = 55;
        (u.stats.max_hp, u.stats.min_hp) = (600, 600);
        (u.stats.max_man, u.stats.min_man) = (1500, 1500);
    }
    let vida = |s: &Srv| (s.u().stats.min_hp, s.u().stats.max_hp);
    let mana = |s: &Srv| (s.u().stats.min_man, s.u().stats.max_man);
    s.dar(&[(2009, 1), (2010, 1)]); // Corazón de Titán y Lágrima del Abismo
    s.equipar(1);
    assert_eq!(vida(&s), (600, 630));
    s.w.users[ui].stats.min_hp = 630;
    // Cambiarlo por el otro saca uno y pone el otro.
    let v = s.equipar(2);
    assert_eq!((vida(&s), mana(&s)), ((600, 600), (1500, 1650)), "{:?}", mensajes(&v));
    s.equipar(1);
    assert_eq!((vida(&s), mana(&s)), ((600, 630), (1500, 1500)));

    // Vuelve a entrar con el colgante puesto: ni se suma otra vez ni se pierde.
    s.w.close_socket(s.ui, true);
    s.drain();
    s.w.closed(CONN);
    s.w.accept(CONN, "10.9.3.2");
    s.w.data(CONN, &ao_protocol::hola_cliente_nuevo());
    s.drain();
    s.enviar(&ClientPacket::ConnectAccount { user_name: "puntacta".into(), user_password: "clave".into() });
    s.enviar(&ClientPacket::LoginExistingChar { user_name: "Andariego".into(), cuenta: "puntacta".into() });
    s.ui = s.w.sock_slots[&CONN];
    assert!(s.u().flags.user_logged);
    assert_eq!(s.u().invent.anillo_eqp_obj_index, 2009);
    assert_eq!(s.u().stats.max_hp, 630);
    let slot = s.u().invent.anillo_eqp_slot;
    s.equipar(slot);
    assert_eq!(s.u().stats.max_hp, 600);

    // A quien no tiene maná no le da.
    let ui = s.ui as usize;
    (s.w.users[ui].stats.max_man, s.w.users[ui].stats.min_man) = (0, 0);
    s.dar(&[(2010, 1)]);
    s.w.users[ui].invent.anillo_eqp_obj_index = 0;
    s.w.users[ui].invent.anillo_eqp_slot = 0;
    s.equipar(1);
    assert_eq!(mana(&s), (0, 0));
}

/// Defensa, golpe y daño de hechizos: con los mismos dados, la diferencia es la del anillo.
#[test]
fn anillos_de_defensa_y_golpe() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    let golpe = |s: &mut Srv| {
        let dados = s.w.rng.clone();
        let v: Vec<i32> = (0..50).map(|_| s.w.calcular_dano(ui, 0).unwrap()).collect();
        s.w.rng = dados;
        v
    };
    let (m, x, y) = s.buscar(tierra);
    s.ir(m, x, y);
    let ni = s.w.spawn_npc(502, ao_data::maps::WorldPos { map: m, x: x + 1, y }, false, false).unwrap();
    let recibido = |s: &mut Srv| {
        let dados = s.w.rng.clone();
        let v: Vec<i16> = (0..50)
            .map(|_| {
                (s.w.npcs[ni as usize].stats.min_hit, s.w.npcs[ni as usize].stats.max_hit) = (90, 110);
                (s.w.users[ui as usize].stats.max_hp, s.w.users[ui as usize].stats.min_hp) = (500, 500);
                s.w.npc_dano(ni, ui).unwrap();
                500 - s.u().stats.min_hp
            })
            .collect();
        s.w.rng = dados;
        s.drain();
        v
    };
    s.w.users[ui as usize].stats.elv = 55;
    s.dar(&[(2007, 1), (2006, 1)]); // Sello del Verdugo (+4) y Anillo de Escamas (5)
    let (g0, r0) = (golpe(&mut s), recibido(&mut s));
    s.equipar(1);
    let g1 = golpe(&mut s);
    s.equipar(2);
    let r1 = recibido(&mut s);
    assert!(g0.iter().zip(&g1).all(|(a, b)| b - a == 4), "{g0:?} {g1:?}");
    assert!(r0.iter().zip(&r1).all(|(a, b)| a - b == 5), "{r0:?} {r1:?}");
    // El daño de los hechizos y la opción apagada.
    s.dar(&[(2008, 1)]);
    s.w.users[ui as usize].invent.anillo_eqp_obj_index = 0;
    s.w.users[ui as usize].invent.anillo_eqp_slot = 0;
    s.equipar(1);
    use ao_data::objs::efecto_magico as em;
    assert_eq!(s.w.suma_del_anillo(ui, em::PODER_MAGICO), 5);
    s.w.opts.efectos_anillos = false;
    assert_eq!(s.w.suma_del_anillo(ui, em::PODER_MAGICO), 0);
}

/// El Señor de la Oscuridad está en Umbral Negro, es el único que tira el Anillo de Invisibilidad,
/// y como los otros jefes vuelve a su lugar a los minutos de `ReapareceMin`, avisando a todos.
#[test]
fn los_jefes_vuelven_a_los_minutos() {
    let mut s = Srv::nuevo("");
    let tiran: Vec<i16> = s.w.npcs.iter().filter(|n| n.flags.npc_active && n.invent.object.iter().any(|o| o.obj_index == 1997)).map(|n| n.numero).collect();
    assert_eq!(tiran, [626]);
    let jefes = [(570, 48), (614, 833), (547, 828), (582, 201), (511, 760), (542, 211), (597, 826), (590, 250), (626, 746)];
    for (n, m) in jefes {
        let j = s.w.npcs.iter().find(|x| x.flags.npc_active && x.numero == n && x.pos.map == m);
        assert!(j.is_some_and(|j| j.flags.reaparece_min >= 20), "jefe {n} en {m}");
    }
    let vivo = |s: &Srv| (1..=s.w.last_npc).find(|&i| s.w.npcs[i as usize].flags.npc_active && s.w.npcs[i as usize].numero == 626);
    let ni = vivo(&s).unwrap();
    let pos = s.w.npcs[ni as usize].pos;
    let ui = s.ui;
    s.w.muere_npc(ni, ui);
    assert!(vivo(&s).is_none(), "volvió enseguida");
    let min = 30;
    for _ in 0..min * 60 - 1 {
        s.w.invasiones_segundo();
    }
    assert!(vivo(&s).is_none(), "volvió antes de tiempo");
    s.drain();
    s.w.invasiones_segundo();
    let v = s.drain();
    let ni = vivo(&s).expect("no volvió");
    assert_eq!(s.w.npcs[ni as usize].pos, pos);
    assert!(dice(&v, "¡Señor de la Oscuridad volvió a aparecer en Umbral Negro!"), "{:?}", mensajes(&v));
}

/// Con un anillo común puesto sólo el ladrón paraliza al golpear (`DoHandInmo`, Trabajo.bas:1463);
/// con la opción apagada lo hace cualquiera, como el VB6.
#[test]
fn el_anillo_no_hace_ladron_a_cualquiera() {
    use ao_data::consts::class;
    let paraliza = |compat: &str, clase: u8| {
        let mut s = Srv::nuevo(compat);
        let ui = s.ui;
        s.w.users[ui as usize].stats.elv = 50;
        s.dar(&[(2001, 1)]); // Anillo de la Furia
        s.equipar(1);
        assert_eq!(s.u().invent.anillo_eqp_obj_index, 2001);
        s.w.users[ui as usize].clase = clase as _;
        (0..200)
            .filter(|_| {
                s.w.users[ui as usize].flags.paralizado = 0;
                s.w.do_hand_inmo(ui, ui).unwrap();
                s.u().flags.paralizado == 1
            })
            .count()
    };
    assert_eq!(paraliza("", class::GUERRERO), 0);
    assert!(paraliza("", class::LADRON) > 20);
    assert!(paraliza("efectos_anillos = false\n", class::GUERRERO) > 20);
}

// ------------------------------------------------------------------ caza (D-511, D-512)

const MANUAL_1: i16 = 2012;
const MAESTRO_DE_CAZA: i16 = 31;

/// Los diez manuales: en orden, cada uno para su nivel, sólo las clases de combate sin magia, y
/// los vende el Maestro de Caza de las cuatro ciudades con tiendas de hechizos por clase.
#[test]
fn los_manuales_de_caza_se_aprenden_en_orden() {
    use ao_data::consts::class;
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].clase = class::GUERRERO as i32;
    s.w.users[ui as usize].stats.elv = 9;
    for n in 0..10i16 {
        let o = s.w.obj(MANUAL_1 + n).unwrap();
        assert_eq!((o.tecnica_caza as i16, o.min_elv as i16), (n + 1, 5 * (n + 1)), "{}", o.name);
    }
    s.dar(&[(MANUAL_1 + 1, 1), (MANUAL_1, 2)]);
    // Nivel 9: el segundo es de nivel 10.
    let v = s.usar(1);
    assert!(mensajes(&v).iter().any(|m| m.contains("nivel 10")), "{:?}", mensajes(&v));
    s.w.users[ui as usize].stats.elv = 10;
    // Falta el primero.
    let v = s.usar(1);
    assert!(mensajes(&v).iter().any(|m| m.contains("Primero tenés que aprender el Manual del Rastreador")), "{:?}", mensajes(&v));
    assert_eq!((s.u().stats.tecnica_caza, s.cantidad(MANUAL_1 + 1)), (0, 1));
    let v = s.usar(2);
    assert!(mensajes(&v).iter().any(|m| m.contains("2 % más de daño")), "{:?}", mensajes(&v));
    assert_eq!((s.u().stats.tecnica_caza, s.cantidad(MANUAL_1)), (1, 1));
    // El que ya sabe no se gasta.
    let v = s.usar(2);
    assert!(mensajes(&v).iter().any(|m| m.contains("Ya aprendiste")), "{:?}", mensajes(&v));
    assert_eq!(s.cantidad(MANUAL_1), 1);
    s.usar(1);
    assert_eq!((s.u().stats.tecnica_caza, s.cantidad(MANUAL_1 + 1)), (2, 0));
    // Las clases que no los usan.
    for c in 1..=18i32 {
        s.w.users[ui as usize].clase = c;
        let puede = [class::GUERRERO, class::LADRON, class::GLADIADOR, class::CAZADOR, class::MERCENARIO].contains(&(c as u8));
        assert_eq!(s.w.manual_no_sirve(ui, MANUAL_1 + 2).is_none(), puede, "clase {c}");
    }
    let mut mapas: Vec<i16> = s.w.npcs[1..=s.w.last_npc as usize]
        .iter()
        .filter(|n| n.flags.npc_active && n.numero == MAESTRO_DE_CAZA)
        .map(|n| {
            let v: Vec<i16> = n.invent.object.iter().map(|o| o.obj_index).filter(|&o| o > 0).collect();
            assert_eq!(v[..10], (MANUAL_1..MANUAL_1 + 10).collect::<Vec<_>>());
            assert_eq!(v.len(), 26, "y los 16 pergaminos de habilidades (D-627)");
            n.pos.map
        })
        .collect();
    mapas.sort();
    assert_eq!(mapas, [20, 59, 180, 184]);
}

/// El ajuste de la clase y los manuales valen contra criaturas y no contra jugadores ni contra
/// las mascotas de otro; se guardan en `[Caza]` del charfile.
#[test]
fn el_dano_por_clase_es_solo_contra_criaturas() {
    use ao_data::consts::class;
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].clase = class::LADRON as i32;
    s.w.users[ui as usize].stats.elv = 50;
    s.w.users[ui as usize].stats.min_hit = 100;
    s.w.users[ui as usize].stats.max_hit = 100;
    let ni = (1..=s.w.last_npc).find(|&i| s.w.npcs[i as usize].flags.npc_active && s.w.npcs[i as usize].hostile == 1).unwrap();
    let base = s.w.data.balance.mod_clase(class::LADRON).dano_criaturas;
    assert!(base > 1.5, "el Ladrón es el que más ajuste necesita: {base}");
    assert_eq!(s.w.factor_contra_criatura(ui, ni), base);
    s.w.users[ui as usize].stats.tecnica_caza = 10;
    assert!((s.w.factor_contra_criatura(ui, ni) - base * 1.2).abs() < 1e-9);
    assert_eq!(s.w.factor_contra_criatura(ui, 0), 1.0);
    let prom = |s: &mut Srv, ni: i16| (0..2000).map(|_| s.w.calcular_dano(ui, ni).unwrap() as f64).sum::<f64>() / 2000.0;
    let (criatura, jugador) = (prom(&mut s, ni), prom(&mut s, 0));
    assert!((criatura / jugador / (base * 1.2) - 1.0).abs() < 0.05, "{criatura} {jugador}");
    let duenio = s.w.npcs[ni as usize].maestro_user;
    s.w.npcs[ni as usize].maestro_user = 2;
    assert_eq!(s.w.factor_contra_criatura(ui, ni), 1.0);
    s.w.npcs[ni as usize].maestro_user = duenio;
    s.w.opts.caza_por_clase = false;
    assert_eq!(s.w.factor_contra_criatura(ui, ni), 1.0);
}

#[test]
fn la_tecnica_de_caza_se_guarda() {
    use ao_data::charfile::{CharFile, SaveExtra};
    let mut f = vb6compat::ini::ProfileFile::parse("");
    let mut c = CharFile { clase: 3, elv: 20, tecnica_caza: 4, ..Default::default() };
    c.save_to(&mut f, false, &SaveExtra::default());
    assert_eq!(f.get_opt("Caza", "Tecnica").as_deref(), Some("4"));
    c.tecnica_caza = 0;
    c.save_to(&mut f, true, &SaveExtra::default());
    assert_eq!(f.get_opt("Caza", "Tecnica"), None);
}
