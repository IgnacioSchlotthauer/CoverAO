//! D-438: "Viajar ya" en la ventana del pirata del puerto (`PaqueteExtraCliente::ViajarDirecto`,
//! `[compat] pasaje_viaje_directo`), sobre los datos reales con `datos-editados/` encima y el
//! cliente nuevo por el socket. El pirata de Nix (`Pirata de Nix`, NPC 107 del mapa 34) vende el
//! 597 "Pase: Nix a Rinkel".

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{obj_type, skill};
use ao_data::maps::WorldPos;
use ao_game::comercio::{descuento, precio_compra};
use ao_game::inv::Obj;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, PaqueteExtra, PaqueteExtraCliente, Reader, ServerPacket};
use ao_server::config::Config;

/// "Pase: Nix a Rinkel".
const PASE_NIX: i16 = 597;
/// El `Pirata de Nix` y su mapa.
const PIRATA_NIX: (i16, i16) = (107, 34);

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-viaje-directo-datos-{}", std::process::id()));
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

#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// Llegó `CommerceEnd` (se cerró la ventana).
    fin_comercio: bool,
    /// Se cerró la conexión.
    cerrada: bool,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        use std::sync::atomic::{AtomicU32, Ordering};
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-viaje-directo-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
        Srv { w, save }
    }

    fn drain(&mut self, conn: i32) -> Salida {
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) if k == conn => {
                    let mut r = Reader::new(&b);
                    while r.consumed() < b.len() {
                        // Los del cliente nuevo (el brillo del arma, por ejemplo) van en el medio.
                        if PaqueteExtra::es_extra(b[r.consumed()]) {
                            PaqueteExtra::decode(&mut r).unwrap();
                            continue;
                        }
                        match ServerPacket::decode(&mut r).unwrap() {
                            Some(ServerPacket::ConsoleMsg { chat, .. }) => out.msgs.push(chat),
                            Some(ServerPacket::CommerceEnd) => out.fin_comercio = true,
                            _ => {}
                        }
                    }
                }
                NetCmd::Close(k) => {
                    out.cerrada |= k == conn;
                    self.w.closed(k)
                }
                _ => {}
            }
        }
        out
    }

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    fn viajar_ya(&mut self, conn: i32, slot: u8) -> Salida {
        self.w.data(conn, &PaqueteExtraCliente::ViajarDirecto { slot }.bytes());
        self.drain(conn)
    }

    /// Personaje nivel 20 en la conexión `2 * k`, con el saludo del cliente nuevo si `nuevo`.
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.12.0.{c1}"));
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
        self.w.accept(c2, &format!("10.12.0.{c2}"));
        self.drain(c2);
        if nuevo {
            self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
                race: 1,
                gender: 1,
                class: 3,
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
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 20;
        u.stats.gld = 100_000;
        self.drain(c2);
        (c2, ui)
    }

    /// Lugar libre de `map` más cerca de `cerca`.
    fn libre(&self, map: i16, cerca: WorldPos) -> WorldPos {
        let mut mejor = None;
        for y in 10..=90 {
            for x in 10..=90 {
                if self.w.legal_pos(map, x, y, false, true).unwrap_or(false) {
                    let d = (x - cerca.x).abs() + (y - cerca.y).abs();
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
        self.w.take_outbox();
        assert_eq!(self.w.users[ui as usize].pos, p);
    }

    /// NPC activo número `numero` en `map`.
    fn npc(&self, numero: i16, map: i16) -> i16 {
        (1..self.w.npcs.len())
            .find(|&i| {
                let n = &self.w.npcs[i];
                n.flags.npc_active && n.numero == numero && n.pos.map == map
            })
            .unwrap_or_else(|| panic!("no está el NPC {numero} en el mapa {map}")) as i16
    }

    /// Se para al lado del NPC, lo elige y abre su ventana de comercio.
    fn abrir_tienda(&mut self, conn: i32, ui: i16, ni: i16) {
        let np = self.w.npcs[ni as usize].pos;
        let p = self.libre(np.map, WorldPos { y: np.y + 1, ..np });
        self.llevar(ui, p);
        self.w.users[ui as usize].flags.target_npc = ni;
        self.enviar(conn, &ClientPacket::CommerceStart);
        assert!(self.w.users[ui as usize].flags.comerciando);
    }

    /// Casilla (1..) del vendedor con el objeto `oi`.
    fn casilla_npc(&self, ni: i16, oi: i16) -> u8 {
        let k = self.w.npcs[ni as usize].invent.object.iter().position(|o| o.obj_index == oi && o.amount > 0);
        k.expect("el vendedor no tiene el objeto") as u8 + 1
    }

    /// Lo que cobra la ventana por un pasaje (`Valor / Descuento`, con el skill Comercio).
    fn precio(&self, ui: i16, oi: i16) -> i32 {
        let valor = self.w.data.objs.get(oi as i32).unwrap().valor;
        let sk = self.w.users[ui as usize].stats.user_skills[skill::COMERCIAR as usize - 1];
        precio_compra(valor, descuento(sk), 1).unwrap()
    }

    /// Casilla (1..) del inventario con el objeto `oi`.
    fn casilla_inv(&self, ui: i16, oi: i16) -> Option<u8> {
        let k = self.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == oi && o.amount > 0);
        k.map(|k| k as u8 + 1)
    }

    fn inventario(&self, ui: i16) -> Vec<(i16, i16)> {
        self.w.users[ui as usize].invent.object.iter().map(|o| (o.obj_index, o.amount)).collect()
    }
}

/// Destino del pase.
fn destino(s: &Srv, oi: i16) -> (i16, i16, i16) {
    let o = s.w.data.objs.get(oi as i32).unwrap();
    assert_eq!(o.obj_type, obj_type::OT_PASAJES);
    (o.hasta_map as i16, o.hasta_x as i16, o.hasta_y as i16)
}

fn en_destino(s: &Srv, ui: i16, oi: i16) -> bool {
    let (m, x, y) = destino(s, oi);
    let p = s.w.users[ui as usize].pos;
    // D-422: si la baldosa del pase está ocupada, la libre más cercana.
    p.map == m && (p.x - x).abs() <= 2 && (p.y - y).abs() <= 2
}

#[test]
fn opcion_prendida_por_defecto() {
    assert!(ao_server::config::Compat::default().pasaje_viaje_directo);
    assert!(!ao_game::world::GameOptions::default().pasaje_viaje_directo);
}

#[test]
fn viajar_ya_cobra_el_pasaje_y_lleva_al_destino() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viajero", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.w.users[ui as usize].stats.user_skills[skill::COMERCIAR as usize - 1] = 50;
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let precio = s.precio(ui, PASE_NIX);
    assert!(precio > 0);
    let stock = s.w.npcs[pirata as usize].invent.object[slot as usize - 1].amount;
    let inv = s.inventario(ui);
    let m = s.viajar_ya(c, slot);
    assert!(m.dice("Has viajado por varios días, te sientes exhausto!"), "{m:?}");
    assert!(en_destino(&s, ui, PASE_NIX), "{:?}", s.w.users[ui as usize].pos);
    assert_eq!(s.w.users[ui as usize].pos.map, 99); // D-412: Puerto de Rinkel
    let u = &s.w.users[ui as usize];
    assert_eq!(u.stats.gld, 100_000 - precio, "cobra lo de la ventana, con el descuento");
    assert_eq!(s.inventario(ui), inv, "el pasaje no pasa por el inventario");
    assert!(!u.flags.comerciando && m.fin_comercio, "se cierra la ventana");
    assert_eq!((u.stats.min_ham, u.stats.min_agu, u.flags.hambre, u.flags.sed), (0, 0, 1, 1));
    // El pirata pierde uno, como en la compra (o repone el stock si se le acabó).
    let o = s.w.npcs[pirata as usize].invent.object[slot as usize - 1];
    assert!(o.obj_index == PASE_NIX && (o.amount == stock - 1 || stock == 1), "{o:?}");
}

#[test]
fn viajar_ya_sin_oro_no_viaja() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Pobre", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let precio = s.precio(ui, PASE_NIX);
    s.w.users[ui as usize].stats.gld = precio - 1;
    let antes = s.w.users[ui as usize].pos;
    let m = s.viajar_ya(c, slot);
    assert!(m.dice("No tienes suficiente dinero."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, antes);
    assert_eq!(s.w.users[ui as usize].stats.gld, precio - 1);
    assert!(s.w.users[ui as usize].flags.comerciando);
    // Con el oro justo, viaja.
    s.w.users[ui as usize].stats.gld = precio;
    s.viajar_ya(c, slot);
    assert!(en_destino(&s, ui, PASE_NIX));
    assert_eq!(s.w.users[ui as usize].stats.gld, 0);
}

#[test]
fn viajar_ya_lejos_del_pirata_no_viaja() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Lejano", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let np = s.w.npcs[pirata as usize].pos;
    let lejos = s.libre(np.map, WorldPos { x: np.x + 8, ..np });
    s.llevar(ui, lejos);
    let m = s.viajar_ya(c, slot);
    assert!(m.dice("Estás demasiado lejos del vendedor."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, lejos);
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000);
}

#[test]
fn viajar_ya_solo_con_el_pirata() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Confundido", true);
    // Un vendedor cualquiera de Nix que no es transportador.
    let w = &s.w;
    let vendedor = (1..w.npcs.len())
        .find(|&i| {
            let n = &w.npcs[i];
            n.flags.npc_active && n.pos.map == 34 && n.comercia == 1 && n.npc_type != 7 && n.invent.object[0].obj_index > 0
        })
        .expect("no hay vendedores en Nix") as i16;
    s.abrir_tienda(c, ui, vendedor);
    let antes = s.w.users[ui as usize].pos;
    let inv = s.inventario(ui);
    let m = s.viajar_ya(c, 1);
    assert!(m.dice("Primero debes hacer clic sobre el pirata."), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, antes);
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000);
    assert_eq!(s.inventario(ui), inv);
    // Sin comerciar tampoco (el pirata elegido, pero sin la ventana abierta).
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.enviar(c, &ClientPacket::CommerceEnd);
    let np = s.w.npcs[pirata as usize].pos;
    let p = s.libre(np.map, WorldPos { y: np.y + 1, ..np });
    s.llevar(ui, p);
    s.w.users[ui as usize].flags.target_npc = pirata;
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let m = s.viajar_ya(c, slot);
    assert!(m.dice("No estás comerciando"), "{m:?}");
    assert_eq!(s.w.users[ui as usize].pos, p);
}

#[test]
fn viajar_ya_con_el_inventario_lleno() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Cargado", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    // Todas las casillas ocupadas (las que use la conexión), con objetos distintos del pase.
    let mut oi = 1;
    loop {
        let otro = oi != PASE_NIX && s.w.data.objs.get(oi as i32).is_ok_and(|o| o.obj_type != obj_type::OT_PASAJES);
        if otro && !s.w.meter_item_en_inventario(ui, Obj { obj_index: oi, amount: 1 }) {
            break;
        }
        oi += 1;
        assert!(oi < 2000, "no se llenó el inventario");
    }
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    // Comprar no entra...
    let inv = s.inventario(ui);
    s.enviar(c, &ClientPacket::CommerceBuy { slot, amount: 1 });
    assert_eq!(s.inventario(ui), inv);
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000);
    // ...pero viajar ya, sí.
    let precio = s.precio(ui, PASE_NIX);
    s.viajar_ya(c, slot);
    assert!(en_destino(&s, ui, PASE_NIX));
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000 - precio);
    assert_eq!(s.inventario(ui), inv);
}

#[test]
fn comprar_y_usar_el_pasaje_sigue_igual() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Clasico", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let precio = s.precio(ui, PASE_NIX);
    s.enviar(c, &ClientPacket::CommerceBuy { slot, amount: 1 });
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000 - precio);
    let k = s.casilla_inv(ui, PASE_NIX).expect("el pase quedó en el inventario");
    s.enviar(c, &ClientPacket::CommerceEnd);
    let t = s.w.tactual();
    let cn = &mut s.w.users[ui as usize].counters;
    cn.timer_usar = t.wrapping_sub(100_000);
    cn.timer_golpe_usar = t.wrapping_sub(100_000);
    let m = s.enviar(c, &ClientPacket::UseItem { slot: k });
    assert!(m.dice("Has viajado por varios días, te sientes exhausto!"), "{m:?}");
    assert!(en_destino(&s, ui, PASE_NIX));
    assert!(!s.w.users[ui as usize].invent.object.iter().any(|o| o.obj_index == PASE_NIX));
    // Usarlo lejos del pirata (ya en Rinkel) avisa como siempre.
    assert!(s.w.meter_item_en_inventario(ui, Obj { obj_index: PASE_NIX, amount: 1 }));
    let k = s.casilla_inv(ui, PASE_NIX).unwrap();
    let t = s.w.tactual();
    let cn = &mut s.w.users[ui as usize].counters;
    cn.timer_usar = t.wrapping_sub(100_000);
    cn.timer_golpe_usar = t.wrapping_sub(100_000);
    let m = s.enviar(c, &ClientPacket::UseItem { slot: k });
    assert!(m.dice("Estás demasiado lejos del vendedor."), "{m:?}");
}

#[test]
fn sin_la_opcion_o_con_el_cliente_viejo_no_hay_viajar_ya() {
    // Apagada: el paquete se ignora.
    let mut s = Srv::nuevo("pasaje_viaje_directo = false");
    let (c, ui) = s.pj(1, "Apagado", true);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let antes = s.w.users[ui as usize].pos;
    s.viajar_ya(c, slot);
    assert_eq!(s.w.users[ui as usize].pos, antes);
    assert_eq!(s.w.users[ui as usize].stats.gld, 100_000);
    // El cliente VB6 no lo conoce: de una conexión sin el saludo es un ID desconocido y se
    // corta, como cualquier `ClientPacketID` que no existe.
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Viejo", false);
    let pirata = s.npc(PIRATA_NIX.0, PIRATA_NIX.1);
    s.abrir_tienda(c, ui, pirata);
    let slot = s.casilla_npc(pirata, PASE_NIX);
    let m = s.viajar_ya(c, slot);
    assert!(m.cerrada, "{m:?}");
    assert_ne!(s.w.users[ui as usize].pos.map, 99);
}
