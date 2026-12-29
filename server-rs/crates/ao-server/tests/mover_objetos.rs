//! D-427: acomodar el inventario y la bóveda arrastrando objetos en el cliente nuevo
//! (`PaqueteExtraCliente::MoverObjeto`), sobre los datos reales con `datos-editados/` encima y
//! el cliente nuevo por el socket.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use ao_data::consts::{MAX_BANCOINVENTORY_SLOTS as MAX_BOVEDA, MAX_INVENTORY_SLOTS as MAX_INV};
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::lugar_objeto;
use ao_protocol::{decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtraCliente, ServerPacket};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `vinculos.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-mover-datos-{}", std::process::id()));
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
    pend: std::collections::HashMap<i32, Vec<u8>>,
}

impl Drop for Srv {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.save);
    }
}

#[derive(Default, Debug)]
struct Salida {
    msgs: Vec<String>,
    /// Casillas del inventario que mandó (`ChangeInventorySlot`).
    inv: Vec<u8>,
    /// Casillas de la bóveda que mandó (`ChangeBankSlot`).
    banco: Vec<u8>,
}

impl Salida {
    fn dice(&self, t: &str) -> bool {
        self.msgs.iter().any(|m| m.contains(t))
    }
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        static N: AtomicU32 = AtomicU32::new(0);
        let n = N.fetch_add(1, Ordering::SeqCst);
        let save = std::env::temp_dir().join(format!("coverao-mover-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&save);
        let toml = format!(
            "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
            datos_combinados(),
            save
        );
        let w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
        Srv { w, save, pend: Default::default() }
    }

    fn drain(&mut self, conn: i32) -> Salida {
        let mut out = Salida::default();
        for i in 1..=self.w.last_user {
            self.w.flush_buffer(i);
        }
        for c in self.w.take_outbox() {
            match c {
                NetCmd::Send(k, b) => self.pend.entry(k).or_default().extend(b),
                NetCmd::Close(k) => self.w.closed(k),
            }
        }
        let b = self.pend.remove(&conn).unwrap_or_default();
        let mut i = 0;
        while i < b.len() {
            match decode_server(&b[i..]) {
                DecodedServer::Packet(p, n) => {
                    match p {
                        ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
                        ServerPacket::ChangeInventorySlot { slot, .. } => out.inv.push(slot),
                        ServerPacket::ChangeBankSlot { slot, .. } => out.banco.push(slot),
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(_, n) => i += n,
                otro => panic!("bytes que el cliente no entiende: {otro:?}"),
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

    fn mover(&mut self, conn: i32, lugar: u8, desde: u8, hasta: u8) -> Salida {
        self.w.data(conn, &PaqueteExtraCliente::MoverObjeto { lugar, desde, hasta }.bytes());
        self.drain(conn)
    }

    fn pj(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.11.0.{c1}"));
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
        self.w.accept(c2, &format!("10.11.0.{c2}"));
        self.drain(c2);
        self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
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
        self.w.users[ui as usize].stats.elv = 20;
        self.drain(c2);
        (c2, ui)
    }

    fn salir(&mut self, conn: i32) {
        let ui = self.w.sock_slots[&conn];
        self.w.closed(conn);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain(conn);
    }

    fn reentrar(&mut self, k: i32, nombre: &str) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let c = 100 + k;
        self.w.accept(c, &format!("10.11.1.{k}"));
        self.drain(c);
        self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        self.enviar(c, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta });
        (c, self.w.sock_slots[&c])
    }

    /// Un arma cualquiera de `obj.dat`.
    fn arma(&self) -> i16 {
        (1..=self.w.data.objs.objs.len() as i32)
            .find(|&i| {
                self.w.data.objs.get(i).is_ok_and(|o| o.obj_type == ao_data::consts::obj_type::OT_WEAPON && o.newbie == 0)
            })
            .expect("no hay armas") as i16
    }

    /// Deja al personaje frente a un banquero con la bóveda abierta.
    fn abrir_boveda(&mut self, conn: i32, ui: i16) {
        let w = &mut self.w;
        let ni = (1..=w.last_npc)
            .find(|&i| w.npcs[i as usize].flags.npc_active && w.npcs[i as usize].npc_type == 4)
            .expect("no hay banquero");
        let pos = w.npcs[ni as usize].pos;
        let u = &mut w.users[ui as usize];
        u.pos = pos;
        u.flags.target_npc = ni;
        w.handle_bank_start(ui).unwrap();
        assert!(w.users[ui as usize].flags.comerciando);
        self.drain(conn);
    }
}

/// Personaje con un arma equipada en la casilla 1 y 7 pociones en la 2 (el resto vacío).
fn preparar(s: &mut Srv, ui: i16) -> i16 {
    let arma = s.arma();
    let u = &mut s.w.users[ui as usize];
    u.invent = Default::default();
    u.invent.object[0].obj_index = arma;
    u.invent.object[0].amount = 1;
    u.invent.object[0].equipped = 1;
    u.invent.weapon_eqp_obj_index = arma;
    u.invent.weapon_eqp_slot = 1;
    u.invent.object[1].obj_index = 38;
    u.invent.object[1].amount = 7;
    u.invent.nro_items = 2;
    arma
}

#[test]
fn mover_en_el_inventario_con_lo_equipado_y_se_guarda() {
    let mut s = Srv::nuevo("");
    assert!(s.w.opts.mover_objetos);
    let (c, ui) = s.pj(1, "Acomodador");
    let arma = preparar(&mut s, ui);

    // El arma equipada de la 1 a la 5 (vacía): se mueve y sigue equipada.
    let out = s.mover(c, lugar_objeto::INVENTARIO, 1, 5);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.invent.object[4].obj_index, arma);
    assert_eq!(u.invent.object[4].equipped, 1);
    assert_eq!(u.invent.object[0].obj_index, 0);
    assert_eq!(u.invent.weapon_eqp_slot, 5);
    assert_eq!(u.invent.weapon_eqp_obj_index, arma);
    assert!(out.inv.contains(&1) && out.inv.contains(&5), "{out:?}");

    // Intercambiar con las pociones (2 <-> 5).
    s.mover(c, lugar_objeto::INVENTARIO, 2, 5);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.invent.object[1].obj_index, arma);
    assert_eq!(u.invent.object[4].obj_index, 38);
    assert_eq!(u.invent.object[4].amount, 7);
    assert_eq!(u.invent.weapon_eqp_slot, 2);
    assert_eq!(u.invent.nro_items, 2);

    // Fuera de rango, a la misma casilla o un lugar que no existe: nada.
    let antes = s.w.users[ui as usize].invent.clone();
    for (a, b) in [(0, 3), (3, MAX_INV + 1), (2, 2), (255, 1)] {
        let out = s.mover(c, lugar_objeto::INVENTARIO, a, b);
        assert!(out.inv.is_empty());
    }
    s.mover(c, 7, 2, 5);
    assert_eq!(s.w.users[ui as usize].invent, antes);
    assert!(s.w.users[ui as usize].flags.user_logged, "un pedido inválido no corta la conexión");

    // Se guarda en el charfile y al volver a entrar sigue igual (y equipada). D-439: con el
    // cliente nuevo, lo equipado pasa a su ranura de equipo (la 37, el arma).
    s.salir(c);
    let (_, ui) = s.reentrar(1, "Acomodador");
    let u = &s.w.users[ui as usize];
    assert!(u.flags.user_logged);
    let arma_en = ao_data::consts::ranura_equipo::ARMA as usize;
    assert_eq!(u.invent.object[arma_en - 1].obj_index, arma);
    assert_eq!(u.invent.object[arma_en - 1].equipped, 1);
    assert_eq!(u.invent.weapon_eqp_slot as usize, arma_en);
    assert_eq!(u.invent.object[1].obj_index, 0);
    assert_eq!(u.invent.object[4].obj_index, 38);
    assert_eq!(u.invent.object[4].amount, 7);
}

#[test]
fn no_se_mueve_comerciando_ni_sin_la_opcion() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Comerciante");
    preparar(&mut s, ui);
    let antes = s.w.users[ui as usize].invent.clone();

    // Comerciando con un NPC: no, y se le devuelven las casillas como estaban.
    s.w.users[ui as usize].flags.comerciando = true;
    let out = s.mover(c, lugar_objeto::INVENTARIO, 1, 2);
    assert!(out.dice("mientras comerciás"), "{out:?}");
    assert!(out.inv.contains(&1) && out.inv.contains(&2));
    assert_eq!(s.w.users[ui as usize].invent, antes);
    // Comerciando con un usuario, tampoco.
    s.w.users[ui as usize].com_usu.dest_usu = ui;
    s.mover(c, lugar_objeto::INVENTARIO, 1, 2);
    assert_eq!(s.w.users[ui as usize].invent, antes);
    s.w.users[ui as usize].com_usu.dest_usu = 0;
    s.w.users[ui as usize].flags.comerciando = false;

    // Un cliente nuevo de antes (versión 9) no lo manda: si llegara, se ignora.
    s.w.users[ui as usize].cliente_nuevo_version = 9;
    s.mover(c, lugar_objeto::INVENTARIO, 1, 2);
    assert_eq!(s.w.users[ui as usize].invent, antes);

    // Sin la opción, se ignora.
    let mut s = Srv::nuevo("mover_objetos = false");
    let (c, ui) = s.pj(1, "Comerciante");
    preparar(&mut s, ui);
    let antes = s.w.users[ui as usize].invent.clone();
    let out = s.mover(c, lugar_objeto::INVENTARIO, 1, 2);
    assert!(out.inv.is_empty());
    assert_eq!(s.w.users[ui as usize].invent, antes);
    assert!(s.w.users[ui as usize].flags.user_logged);
}

#[test]
fn acomodar_la_boveda_y_el_inventario_con_la_boveda_abierta() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Banquero");
    preparar(&mut s, ui);
    {
        let b = &mut s.w.users[ui as usize].banco_invent;
        b.object[0].obj_index = 38;
        b.object[0].amount = 100;
        b.object[1].obj_index = 39;
        b.object[1].amount = 3;
        b.nro_items = 2;
    }
    // Sin la bóveda abierta no se acomoda.
    let out = s.mover(c, lugar_objeto::BOVEDA, 1, MAX_BOVEDA);
    assert!(out.banco.is_empty());
    assert_eq!(s.w.users[ui as usize].banco_invent.object[0].obj_index, 38);

    s.abrir_boveda(c, ui);
    let out = s.mover(c, lugar_objeto::BOVEDA, 1, MAX_BOVEDA);
    assert_eq!(out.banco, vec![1, MAX_BOVEDA]);
    let ult = MAX_BOVEDA as usize - 1;
    let b = &s.w.users[ui as usize].banco_invent;
    assert_eq!((b.object[ult].obj_index, b.object[ult].amount), (38, 100));
    assert_eq!(b.object[0].obj_index, 0);
    assert_eq!(b.nro_items, 2);
    s.mover(c, lugar_objeto::BOVEDA, 2, MAX_BOVEDA);
    let b = &s.w.users[ui as usize].banco_invent;
    assert_eq!((b.object[ult].obj_index, b.object[1].obj_index), (39, 38));
    // Fuera de rango: nada.
    assert!(s.mover(c, lugar_objeto::BOVEDA, 0, MAX_BOVEDA + 1).banco.is_empty());

    // Con la bóveda abierta el inventario también se acomoda.
    let out = s.mover(c, lugar_objeto::INVENTARIO, 2, MAX_INV);
    assert!(!out.dice("mientras comerciás"));
    let ultima = MAX_INV as usize - 1;
    assert_eq!(s.w.users[ui as usize].invent.object[ultima].obj_index, 38);

    // Y depositar sigue andando con la casilla nueva.
    s.enviar(c, &ClientPacket::BankDeposit { slot: MAX_INV, amount: 7 });
    assert_eq!(s.w.users[ui as usize].invent.object[ultima].obj_index, 0);

    s.salir(c);
    let (_, ui) = s.reentrar(1, "Banquero");
    let b = &s.w.users[ui as usize].banco_invent;
    let ult = MAX_BOVEDA as usize - 1;
    assert_eq!(b.object[ult].obj_index, 39);
    assert_eq!(b.object[1].obj_index, 38);
    assert_eq!(b.object[1].amount, 107);
}

/// D-602 (P-271): lo que se deposita va a la pestaña de la bóveda que se está mirando.
#[test]
fn se_deposita_en_la_pestania_abierta() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Guardador");
    let una = MAX_BOVEDA as usize;
    s.w.users[ui as usize].banco_invent.max_slots = MAX_BOVEDA * 2;
    s.abrir_boveda(c, ui);
    let cargar = |s: &mut Srv| {
        preparar(s, ui);
        s.w.users[ui as usize].invent.object[1].amount = 30;
    };
    let hay = |s: &Srv, p: usize| -> i32 {
        s.w.users[ui as usize].banco_invent.object[p * una..(p + 1) * una].iter().filter(|o| o.obj_index == 38).map(|o| o.amount as i32).sum()
    };
    cargar(&mut s);
    // Recién abierta, la primera.
    s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    assert_eq!((hay(&s, 0), hay(&s, 1)), (5, 0));
    // Mirando la segunda, ahí, aunque en la primera haya lugar y una pila igual.
    s.mover(c, lugar_objeto::PESTANIA_BOVEDA, 1, 255);
    s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    assert_eq!((hay(&s, 0), hay(&s, 1)), (5, 10));
    // Llena, lo dice y no lo manda a otra.
    for o in &mut s.w.users[ui as usize].banco_invent.object[una..2 * una] {
        (o.obj_index, o.amount) = (39, 1);
    }
    let out = s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    assert!(out.dice("No queda lugar en la Bóveda 2"), "{out:?}");
    assert_eq!((hay(&s, 0), s.w.users[ui as usize].invent.object[1].amount), (5, 15));
    // Todas juntas (la interfaz nueva), como siempre: la primera que sirva.
    s.mover(c, lugar_objeto::PESTANIA_BOVEDA, 255, 255);
    s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    assert_eq!(hay(&s, 0), 10);
    // Una pestaña que no tiene no rompe nada.
    s.mover(c, lugar_objeto::PESTANIA_BOVEDA, 200, 255);
    s.enviar(c, &ClientPacket::BankDeposit { slot: 2, amount: 5 });
    assert_eq!(hay(&s, 0), 15);
}

/// D-606 (P-278): el modo combate y el seguro quedan como se los dejó.
#[test]
fn el_modo_combate_y_el_seguro_quedan_como_los_dejo() {
    let mut s = Srv::nuevo("");
    let (c, ui) = s.pj(1, "Guerrero");
    let modos = |s: &Srv, ui: i16| (s.w.users[ui as usize].flags.modo_combate, s.w.users[ui as usize].flags.seguro);
    // Nace renegado: sin seguro.
    assert_eq!(modos(&s, ui), (false, false));
    s.enviar(c, &ClientPacket::CombatModeToggle);
    s.enviar(c, &ClientPacket::SafeToggle);
    assert_eq!(modos(&s, ui), (true, true));
    s.salir(c);
    s.w.accept(101, "10.11.1.1");
    s.w.data(101, &ao_protocol::hola_cliente_nuevo());
    s.enviar(101, &ClientPacket::ConnectAccount { user_name: "cta1".into(), user_password: "clave".into() });
    let out = s.enviar(101, &ClientPacket::LoginExistingChar { user_name: "Guerrero".into(), cuenta: "cta1".into() });
    let ui = s.w.sock_slots[&101];
    assert_eq!(modos(&s, ui), (true, true));
    assert!(out.dice("Has pasado al modo combate."), "{out:?}");
    // Y de vuelta.
    s.enviar(101, &ClientPacket::CombatModeToggle);
    s.enviar(101, &ClientPacket::SafeToggle);
    assert_eq!(modos(&s, ui), (false, false));
    s.salir(101);
    let (_, ui) = s.reentrar(1, "Guerrero");
    assert_eq!(modos(&s, ui), (false, false));
}
