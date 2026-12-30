//! Oficios de CoverAO V0.9 sobre los datos reales con `datos-editados/` encima (como se
//! despliega), por protocolo como los manda el cliente:
//!
//! - D-160: las listas del herrero y del carpintero son válidas (armas, herramientas,
//!   armaduras, cascos, escudos, flechas, arcos, barcos...).
//! - D-161: herramientas reconocidas por la clave `Herramienta=` (`[compat]
//!   herramientas_por_propiedad`).
//! - D-162..D-164: Botánica, Alquimia y Sastrería (`[compat] alquimia_sastreria`).
//! - D-165: armas arrojadizas (`[compat] arrojadizas`).

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{class, skill};
use ao_data::objs::herramienta as h;
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::{oficio, Receta};
use ao_protocol::{ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-oficios-v09-datos-{}", std::process::id()));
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

/// Lo que llega del servidor: paquetes del VB6 y extras del cliente nuevo.
#[derive(Debug)]
enum P {
    S(ServerPacket),
    X(PaqueteExtra),
}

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

const CONN: i32 = 2;

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-oficios-v09-{}-{n}", std::process::id()));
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

    fn drain(&mut self) -> Vec<P> {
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
                                out.push(P::S(p));
                                d = &d[n..];
                            }
                            DecodedServer::Extra(p, n) => {
                                out.push(P::X(p));
                                d = &d[n..];
                            }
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

    fn enviar(&mut self, p: &ClientPacket) -> Vec<P> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(CONN, q.as_slice());
        self.drain()
    }

    fn pj(&mut self) {
        self.w.accept(1, "10.9.2.1");
        self.drain();
        let mut q = ByteQueue::with_capacity(usize::MAX);
        ClientPacket::CreateNewAccount {
            user_name: "oficioscta".into(),
            user_password: "clave".into(),
            user_email: "oficioscta@example.com".into(),
            user_answer: "r".into(),
            user_question: 1,
        }
        .encode(&mut q)
        .unwrap();
        self.w.data(1, q.as_slice());
        self.drain();
        self.w.accept(CONN, "10.9.2.2");
        // Se presenta como el cliente nuevo (saludo de `ao-client`).
        self.w.data(CONN, &ao_protocol::hola_cliente_nuevo());
        self.drain();
        self.enviar(&ClientPacket::ConnectAccount { user_name: "oficioscta".into(), user_password: "clave".into() });
        self.enviar(&ClientPacket::LoginNewChar {
            user_name: "Artesano".into(),
            account: "oficioscta".into(),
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

    /// Vacía el inventario y pone los objetos en las casillas 1, 2, ...
    fn dar(&mut self, objs: &[(i16, i16)]) {
        let ui = self.ui;
        let u = &mut self.w.users[ui as usize];
        u.invent.object.iter_mut().for_each(|o| *o = Default::default());
        u.invent.nro_items = 0;
        u.invent.weapon_eqp_obj_index = 0;
        u.invent.weapon_eqp_slot = 0;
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
        c.timer_puede_usar_arco = t.wrapping_sub(100_000);
        self.w.users[self.ui as usize].stats.min_sta = 1000;
    }

    fn equipar(&mut self, slot: u8) -> Vec<P> {
        self.listo();
        self.enviar(&ClientPacket::EquipItem { item_slot: slot })
    }

    fn usar(&mut self, slot: u8) -> Vec<P> {
        self.listo();
        self.enviar(&ClientPacket::UseItem { slot })
    }

    fn clic_trabajo(&mut self, x: i16, y: i16, sk: u8) -> Vec<P> {
        self.listo();
        self.enviar(&ClientPacket::WorkLeftClick { x: x as u8, y: y as u8, skill: sk })
    }

    fn skill(&mut self, sk: u8, v: u8) {
        self.w.users[self.ui as usize].stats.user_skills[(sk - 1) as usize] = v;
    }

    fn cantidad(&self, oi: i16) -> i32 {
        self.w.users[self.ui as usize].invent.object.iter().filter(|o| o.obj_index == oi).map(|o| o.amount as i32).sum()
    }

    /// Un árbol de un mapa inseguro con una baldosa libre al lado: (mapa, x, y del jugador, x, y
    /// del árbol).
    fn arbol(&self) -> (i16, i16, i16, i16, i16) {
        for m in 1..=self.w.num_maps() {
            // D-540: en las ciudades no se tala ni se juntan raíces.
            if !self.w.map_info(m).unwrap().pk || self.w.ciudad_faccion(m).is_some_and(|c| c.segura) {
                continue;
            }
            for y in 10..90 {
                for x in 10..90 {
                    let oi = self.w.tile(m, x, y).unwrap().obj_info.obj_index;
                    if oi > 0
                        && self.w.tile(m, x, y + 1).unwrap().trigger == 0
                        && self.w.obj(oi).unwrap().obj_type == ao_data::consts::obj_type::OT_ARBOLES
                        && self.w.legal_pos(m, x, y + 1, false, true).unwrap_or(false)
                    {
                        return (m, x, y + 1, x, y);
                    }
                }
            }
        }
        panic!("no hay árboles");
    }
}

fn mensajes(v: &[P]) -> Vec<String> {
    v.iter()
        .filter_map(|p| match p {
            P::S(ServerPacket::ConsoleMsg { chat, .. }) => Some(chat.clone()),
            _ => None,
        })
        .collect()
}

fn dice(v: &[P], texto: &str) -> bool {
    mensajes(v).iter().any(|m| m.contains(texto))
}

fn pide_objetivo(v: &[P]) -> Option<u8> {
    v.iter().find_map(|p| match p {
        P::S(ServerPacket::WorkRequestTarget { skill }) => Some(*skill),
        _ => None,
    })
}

fn recetas(v: &[P]) -> Option<(u8, Vec<Receta>)> {
    v.iter().find_map(|p| match p {
        P::X(PaqueteExtra::RecetasOficio { oficio, recetas }) => Some((*oficio, recetas.clone())),
        _ => None,
    })
}

// ------------------------------------------------------------------ D-160 listas

#[test]
fn listas_de_herreria_y_carpinteria_validas() {
    let s = Srv::nuevo("");
    let d = &s.w.data;
    let o = |i: i16| s.w.obj(i).unwrap();
    let ling = |i: i16| o(i).ling_h + o(i).ling_p + o(i).ling_o;
    for &i in d.armas_herrero.iter().chain(d.armaduras_herrero.iter()) {
        assert!(o(i).sk_herreria > 0 && ling(i) > 0, "herrería {i} {}", o(i).name);
    }
    for &i in &d.obj_carpintero {
        assert!(o(i).sk_carpinteria > 0 && o(i).madera > 0, "carpintería {i} {}", o(i).name);
    }
    for &i in &d.obj_druida {
        assert!(o(i).sk_pociones > 0 && o(i).raices > 0, "alquimia {i} {}", o(i).name);
    }
    for &i in &d.obj_sastre {
        let p = o(i).piel_lobo + o(i).piel_oso_pardo + o(i).piel_oso_polar;
        assert!(o(i).sk_sastreria > 0 && p > 0, "sastrería {i} {}", o(i).name);
    }
    // Herramientas, armas, armaduras, cascos y escudos.
    for i in [15, 127, 187, 198, 389, 885, 887, 1257, 402] {
        assert!(d.armas_herrero.contains(&i), "falta el {i} en ArmasHerrero");
    }
    let sub = |t: u8| d.armaduras_herrero.iter().filter(|&&i| o(i).sub_tipo == t).count();
    assert!(sub(0) >= 30 && sub(1) >= 6 && sub(2) >= 9, "{} {} {}", sub(0), sub(1), sub(2));
    for i in [881, 138, 480, 1086, 478, 474, 475, 476, 469] {
        assert!(d.obj_carpintero.contains(&i), "falta el {i} en ObjCarpintero");
    }
    assert_eq!(d.obj_druida.len(), 7);
    // D-646: lo que prepara el alquimista sirve para algo (la 649 y la 895 no hacían nada al usarlas).
    for &i in &d.obj_druida {
        assert!(![649, 895].contains(&i), "la {i} no hace nada");
    }
    // D-649: las tres flechas de efecto, con su efecto.
    assert_eq!(d.obj_carpintero.len(), 34);
    for i in [1083, 1084, 1085] {
        assert!(d.obj_carpintero.contains(&i) && (o(i).envenena > 0 || o(i).quema > 0 || o(i).paraliza > 0), "{i}");
    }
    assert_eq!(d.obj_sastre.len(), 58); // D-500: + 3 del set Astral; D-301: + 518 Túnica Dorada (Bajos); D-433: + 9 del Sacro intermedio; D-434: + 2 del set Glacial; D-437: + túnica (y bajos) y gorro glaciales; D-442: + 18 de los sets Silvestre, Volcánico, Celestial y Abisal; + 1907 de la auditoría de objetos
}

#[test]
fn el_herrero_fabrica_cascos_y_herramientas() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.skill(skill::HERRERIA, 100);
    s.w.users[ui as usize].clase = class::HERRERO as i32;
    s.w.write_blacksmith(ui, true);
    s.w.write_blacksmith(ui, false);
    let v = s.drain();
    let armas: Vec<i16> = v
        .iter()
        .find_map(|p| match p {
            P::S(ServerPacket::BlacksmithWeapons { items }) => Some(items.iter().map(|i| i.index).collect()),
            _ => None,
        })
        .unwrap();
    let armaduras: Vec<i16> = v
        .iter()
        .find_map(|p| match p {
            P::S(ServerPacket::BlacksmithArmors { items }) => Some(items.iter().map(|i| i.index).collect()),
            _ => None,
        })
        .unwrap();
    assert_eq!(armas.len(), s.w.data.armas_herrero.len());
    assert_eq!(armaduras.len(), s.w.data.armaduras_herrero.len());
    // Fabrica un Casco Vikingo (1079: 650 hierro, 500 plata, 380 oro).
    s.dar(&[(386, 700), (387, 600), (388, 400)]);
    s.listo();
    s.enviar(&ClientPacket::CraftBlacksmith { item: 1079 });
    assert_eq!(s.cantidad(1079), 1);
    assert_eq!(s.cantidad(386), 50);
    // Y el martillo, que ahora tiene receta (D-166).
    s.dar(&[(386, 20)]);
    s.listo();
    s.enviar(&ClientPacket::CraftBlacksmith { item: 389 });
    assert_eq!(s.cantidad(389), 1);
}

// ------------------------------------------------------------------ D-161 herramientas

#[test]
fn herramientas_por_propiedad() {
    let mut s = Srv::nuevo("");
    // En los datos: cada herramienta tiene su clave.
    for (oi, herr) in [(127, h::HACHA), (187, h::PIQUETE), (881, h::CANA), (138, h::RED), (389, h::MARTILLO), (198, h::SERRUCHO), (885, h::TIJERAS), (887, h::OLLA), (886, h::COSTURERO)] {
        assert_eq!(s.w.obj(oi).unwrap().herramienta, herr, "{oi}");
        assert_eq!(s.w.herramienta_de(oi), herr, "{oi}");
    }
    // Un objeto nuevo (la Espada Larga, 2) con `Herramienta=1` tala.
    s.w.data.objs.objs[1].herramienta = h::HACHA;
    s.dar(&[(2, 1)]);
    s.equipar(1);
    assert_eq!(pide_objetivo(&s.usar(1)), Some(skill::TALAR));
    let (m, x, y, ax, ay) = s.arbol();
    s.w.warp_user_char(s.ui, m, x, y, false).unwrap();
    s.drain();
    s.skill(skill::TALAR, 100);
    let mut lena = 0;
    for _ in 0..60 {
        s.clic_trabajo(ax, ay, skill::TALAR);
        lena = s.cantidad(58);
        if lena > 0 {
            break;
        }
    }
    assert!(lena > 0, "la herramienta nueva no taló");

    // Sin la opción, sólo valen los números del VB6.
    s.w.opts.herramientas_por_propiedad = false;
    assert_eq!(s.w.herramienta_de(2), 0);
    assert_eq!(s.w.herramienta_de(127), h::HACHA);
    // El 138 vuelve a ser la `CAÑA_PESCA` del VB6.
    assert_eq!(s.w.herramienta_de(138), h::CANA);
    assert!(pide_objetivo(&s.usar(1)).is_none());
}

// ------------------------------------------------------------------ D-162 botánica

#[test]
fn las_tijeras_juntan_raices() {
    let mut s = Srv::nuevo("");
    s.dar(&[(885, 1)]);
    // Sin equipar avisa.
    assert!(dice(&s.usar(1), "equipártela"));
    s.equipar(1);
    assert_eq!(pide_objetivo(&s.usar(1)), Some(skill::BOTANICA));
    let (m, x, y, ax, ay) = s.arbol();
    s.w.warp_user_char(s.ui, m, x, y, false).unwrap();
    s.drain();
    s.skill(skill::BOTANICA, 100);
    let mut raices = 0;
    let mut v = Vec::new();
    for _ in 0..80 {
        v = s.clic_trabajo(ax, ay, skill::BOTANICA);
        raices = s.cantidad(888);
        if raices > 0 {
            break;
        }
    }
    assert!(raices > 0, "{:?}", mensajes(&v));
    assert!(dice(&v, "Has obtenido raíces"));
    // Lejos del árbol.
    s.w.warp_user_char(s.ui, m, x, y + 3, false).ok();
    s.drain();
    if s.w.users[s.ui as usize].pos.y == y + 3 {
        assert!(dice(&s.clic_trabajo(ax, ay, skill::BOTANICA), "demasiado lejos"));
    }
    // Con otra herramienta.
    s.dar(&[(127, 1)]);
    s.equipar(1);
    assert!(dice(&s.clic_trabajo(ax, ay, skill::BOTANICA), "tijeras"));

    // Sin la opción, las tijeras no hacen nada (VB6).
    let mut s = Srv::nuevo("alquimia_sastreria = false\n");
    s.dar(&[(885, 1)]);
    s.equipar(1);
    assert!(pide_objetivo(&s.usar(1)).is_none());
}

// ------------------------------------------------------------------ D-163 alquimia

#[test]
fn alquimia_con_la_olla() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].clase = class::DRUIDA as i32;
    s.skill(skill::ALQUIMIA, 55);
    s.dar(&[(887, 1), (888, 100)]);
    s.equipar(1);
    let (que, lista) = recetas(&s.usar(1)).expect("no abrió la ventana de alquimia");
    assert_eq!(que, oficio::ALQUIMIA);
    // Druida con 55: Violeta (10) y Azul (50), no la Roja (60).
    let idx: Vec<i16> = lista.iter().map(|r| r.index).collect();
    assert_eq!(idx, vec![890, 894]);
    assert_eq!(lista[0].materiales[0].obj, 888);
    assert_eq!(lista[0].materiales[0].cantidad, 12);
    assert_eq!(lista[0].materiales[0].nombre, "Raíz");
    // Se fabrica con `CraftCarpenter`.
    s.listo();
    let v = s.enviar(&ClientPacket::CraftCarpenter { item: 894 });
    assert!(dice(&v, "Has construido"), "{:?}", mensajes(&v));
    assert_eq!(s.cantidad(894), 1);
    assert_eq!(s.cantidad(888), 100 - 32);
    assert_eq!(s.w.users[ui as usize].stats.min_sta, 1000 - 30);
    // Sin skill suficiente (la Roja pide 60).
    s.listo();
    assert!(dice(&s.enviar(&ClientPacket::CraftCarpenter { item: 891 }), "skill"));
    assert_eq!(s.cantidad(891), 0);
    // Sin raíces.
    s.dar(&[(887, 1), (888, 5)]);
    s.equipar(1);
    s.listo();
    assert!(dice(&s.enviar(&ClientPacket::CraftCarpenter { item: 890 }), "materiales"));
    // Sin la olla equipada.
    s.dar(&[(887, 1), (888, 100)]);
    s.listo();
    assert!(dice(&s.enviar(&ClientPacket::CraftCarpenter { item: 890 }), "olla"));
    assert_eq!(s.cantidad(890), 0);
    // Otra clase divide la skill por 3 en la lista: 55 / 3 = 18 → sólo la Violeta.
    s.w.users[ui as usize].clase = class::GUERRERO as i32;
    s.equipar(1);
    let (_, lista) = recetas(&s.usar(1)).unwrap();
    assert_eq!(lista.iter().map(|r| r.index).collect::<Vec<_>>(), vec![890]);
    // El cliente viejo no recibe el paquete (no lo conoce): se le avisa.
    // (D-439: la olla quedó en su ranura de equipo; se vuelve a equipar para usarla de nuevo
    // desde la casilla 1, como el doble clic.)
    s.dar(&[(887, 1), (888, 100)]);
    s.equipar(1);
    s.w.users[ui as usize].cliente_nuevo = false;
    let v = s.usar(1);
    assert!(recetas(&v).is_none());
    assert!(dice(&v, "cliente nuevo"));
}

// ------------------------------------------------------------------ D-164 sastrería

#[test]
fn sastreria_con_el_costurero() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.w.users[ui as usize].clase = class::SASTRE as i32;
    s.skill(skill::SASTRERIA, 100);
    s.dar(&[(886, 1), (414, 2000), (415, 1000), (1145, 600)]);
    s.equipar(1);
    let (que, lista) = recetas(&s.usar(1)).expect("no abrió la ventana de sastrería");
    assert_eq!(que, oficio::SASTRERIA);
    assert_eq!(lista.len(), 58); // D-500: + 3 del set Astral; D-301; D-433: + 9 del Sacro intermedio; D-434: + 2 del set Glacial; D-437: + 3; D-442: + 18 de los sets temáticos y el 1907
    let tunica = lista.iter().find(|r| r.index == 519).unwrap();
    let mats: Vec<(i16, i16)> = tunica.materiales.iter().map(|m| (m.obj, m.cantidad)).collect();
    // Las pieles por su nombre (V0.9 lee las dos de oso cruzadas).
    // Sacro IV (D-371) con la doceava parte de las pieles (D-541): 125 de lobo, 65 de oso y 50 de lobo invernal.
    assert_eq!(mats, vec![(414, 125), (415, 65), (1145, 50)]);
    s.listo();
    s.enviar(&ClientPacket::CraftCarpenter { item: 519 });
    assert_eq!(s.cantidad(519), 1);
    assert_eq!((s.cantidad(414), s.cantidad(415), s.cantidad(1145)), (1875, 935, 550));
    assert_eq!(s.w.users[ui as usize].stats.min_sta, 1000 - 50);
    // El carpintero sigue igual: la Flecha (480) por la misma vía necesita el serrucho.
    s.listo();
    s.enviar(&ClientPacket::CraftCarpenter { item: 480 });
    assert_eq!(s.cantidad(480), 0);
}

// ------------------------------------------------------------------ D-165 arrojadizas

#[test]
fn armas_arrojadizas_a_distancia() {
    let mut s = Srv::nuevo("");
    let ui = s.ui;
    s.dar(&[(671, 10)]);
    s.equipar(1);
    s.w.users[ui as usize].flags.modo_combate = true;
    assert_eq!(pide_objetivo(&s.usar(1)), Some(skill::ARROJADIZAS));
    // Un lobo a 4 baldosas en un mapa inseguro.
    let (m, x, y, _, _) = s.arbol();
    s.w.warp_user_char(ui, m, x, y, false).unwrap();
    s.drain();
    let mut q = None;
    'b: for dy in -5i16..=5 {
        for dx in -5i16..=5 {
            let (nx, ny) = (x + dx, y + dy);
            if (dx.abs() + dy.abs()) >= 3 && s.w.legal_pos_npc(m, nx, ny, false).unwrap_or(false) && s.w.legal_pos(m, nx, ny, false, true).unwrap_or(false) {
                q = Some(ao_data::maps::WorldPos { map: m, x: nx, y: ny });
                break 'b;
            }
        }
    }
    let q = q.expect("sin lugar para el lobo");
    let lobo = s.w.spawn_npc(545, q, false, false).unwrap();
    let vida = s.w.npcs[lobo as usize].stats.min_hp;
    s.skill(skill::ARROJADIZAS, 100);
    let p = s.w.npcs[lobo as usize].pos;
    let mut v = Vec::new();
    for _ in 0..3 {
        v.extend(s.clic_trabajo(p.x, p.y, skill::ARROJADIZAS));
    }
    assert_eq!(s.cantidad(671), 7, "cada tiro gasta una");
    assert!(s.w.users[ui as usize].invent.weapon_eqp_obj_index == 671, "sigue equipada");
    // Cada tiro es un ataque al lobo (le pega o falla; el daño depende de su defensa).
    let ataques = v.iter().filter(|p| matches!(p, P::S(ServerPacket::UserHitNPC { .. }) | P::S(ServerPacket::UserSwing))).count();
    assert_eq!(ataques, 3, "{v:?}");
    let _ = vida;
    // Cuerpo a cuerpo no se usan.
    s.listo();
    assert!(dice(&s.enviar(&ClientPacket::Attack), "No podés usar así esta arma."));
    // La última se gasta y se desequipa.
    s.dar(&[(671, 1)]);
    s.equipar(1);
    s.clic_trabajo(p.x, p.y, skill::ARROJADIZAS);
    assert_eq!(s.cantidad(671), 0);
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_obj_index, 0);

    // Sin la opción es un arma común (VB6).
    let mut s = Srv::nuevo("arrojadizas = false\n");
    s.dar(&[(671, 10)]);
    s.equipar(1);
    s.w.users[s.ui as usize].flags.modo_combate = true;
    assert!(pide_objetivo(&s.usar(1)).is_none());
}
