//! D-439: inventario 6×6 (36 casillas) y ranuras de equipo fuera del inventario para el
//! cliente nuevo (`[compat] inventario_6x6` y `ranuras_equipo`), sobre los datos reales con
//! `datos-editados/` encima, por el socket como los manda cada cliente.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::OnceLock;

use ao_data::consts::{obj_type as ot, ranura_equipo as rq, FLAGORO_NUEVO, MAX_INVENTORY_SLOTS};
use ao_game::world::{NetCmd, World};
use ao_protocol::extra::lugar_objeto;
use ao_protocol::{
    decode_server, ByteQueue, ClientPacket, DecodedServer, PaqueteExtra, PaqueteExtraCliente, ServerPacket,
};
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima (como `mover_objetos.rs`).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-inv6-datos-{}", std::process::id()));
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
    /// `DisposicionInventario` (casillas, ranuras, flag del oro).
    disp: Option<(u8, bool, u8)>,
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
        let save = std::env::temp_dir().join(format!("coverao-inv6-{}-{n}", std::process::id()));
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
                        _ => {}
                    }
                    i += n;
                }
                DecodedServer::Extra(p, n) => {
                    if let PaqueteExtra::DisposicionInventario { casillas, equipo, flag_oro } = p {
                        out.disp = Some((casillas, equipo, flag_oro));
                    }
                    i += n;
                }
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

    fn equipar(&mut self, conn: i32, slot: u8) -> Salida {
        self.enviar(conn, &ClientPacket::EquipItem { item_slot: slot })
    }

    fn mover(&mut self, conn: i32, desde: u8, hasta: u8) -> Salida {
        self.w.data(conn, &PaqueteExtraCliente::MoverObjeto { lugar: lugar_objeto::INVENTARIO, desde, hasta }.bytes());
        self.drain(conn)
    }

    /// Crea la cuenta `k` y un personaje, y entra con el cliente nuevo.
    fn pj(&mut self, k: i32, nombre: &str) -> (i32, i16, Salida) {
        let r = self.pj_de(k, nombre, 1, 1, 3);
        self.w.users[r.1 as usize].stats.elv = 50;
        r
    }

    fn pj_de(&mut self, k: i32, nombre: &str, race: u8, gender: u8, class: u8) -> (i32, i16, Salida) {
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
        self.w.data(c2, &ao_protocol::hola_cliente_nuevo());
        self.enviar(c2, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        let out = self.enviar(
            c2,
            &ClientPacket::LoginNewChar {
                user_name: nombre.into(),
                account: cuenta,
                race,
                gender,
                class,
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
        (c2, ui, out)
    }

    fn salir(&mut self, conn: i32) {
        let ui = self.w.sock_slots[&conn];
        self.w.closed(conn);
        if self.w.users[ui as usize].flags.user_logged {
            self.w.close_user(ui);
        }
        self.drain(conn);
    }

    /// Vuelve a entrar con el personaje: con el cliente nuevo o con el `.exe` viejo (sin saludo).
    fn reentrar(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16, Salida) {
        static N: AtomicU32 = AtomicU32::new(0);
        let cuenta = format!("cta{k}");
        let c = 1000 + 10 * k + N.fetch_add(1, Ordering::SeqCst) as i32 % 10;
        self.w.accept(c, &format!("10.12.1.{k}"));
        self.drain(c);
        if nuevo {
            self.w.data(c, &ao_protocol::hola_cliente_nuevo());
        }
        self.enviar(c, &ClientPacket::ConnectAccount { user_name: cuenta.clone(), user_password: "clave".into() });
        let out = self.enviar(c, &ClientPacket::LoginExistingChar { user_name: nombre.into(), cuenta });
        let ui = self.w.sock_slots[&c];
        assert!(self.w.users[ui as usize].flags.user_logged, "{:?}", out.msgs);
        (c, ui, out)
    }

    /// Un objeto de `obj.dat` del tipo pedido que este personaje puede equipar (se prueba de
    /// verdad con `EquipItem`) y que se cae al morir.
    fn equipable(&mut self, conn: i32, ui: i16, tipo: i32, sub: Option<u8>) -> i16 {
        self.equipable_menos(conn, ui, tipo, sub, 0)
    }

    fn equipable_menos(&mut self, conn: i32, ui: i16, tipo: i32, sub: Option<u8>, menos: i16) -> i16 {
        let n = self.w.data.objs.objs.len() as i32;
        let candidatos: Vec<i16> = (1..=n)
            .filter(|&i| i != menos as i32)
            .filter(|&i| {
                self.w.data.objs.get(i).is_ok_and(|o| {
                    o.obj_type == tipo
                        && sub.map_or(true, |s| o.sub_tipo == s)
                        && o.newbie == 0
                        && o.real == 0
                        && o.caos == 0
                        && o.no_se_cae == 0
                        && o.herramienta == 0
                })
            })
            .map(|i| i as i16)
            .collect();
        for oi in candidatos {
            vaciar(&mut self.w, ui);
            poner(&mut self.w, ui, 1, oi, 1);
            self.equipar(conn, 1);
            let ok = self.w.users[ui as usize].invent.object.iter().any(|o| o.obj_index == oi && o.equipped == 1);
            vaciar(&mut self.w, ui);
            if ok {
                return oi;
            }
        }
        panic!("no hay un objeto del tipo {tipo} {sub:?} que se pueda equipar");
    }

    fn equipable_de_tipo(&self, tipo: i32) -> i16 {
        let n = self.w.data.objs.objs.len() as i32;
        (1..=n).find(|&i| self.w.data.objs.get(i).is_ok_and(|o| o.obj_type == tipo)).unwrap() as i16
    }

    fn charfile(&self, nombre: &str) -> String {
        let p = self.save.join("Charfile").join(format!("{}.chr", nombre.to_uppercase()));
        String::from_utf8_lossy(&std::fs::read(&p).unwrap_or_else(|e| panic!("{p:?}: {e}"))).into_owned()
    }
}

fn vaciar(w: &mut World, ui: i16) {
    let u = &mut w.users[ui as usize];
    let (max, eq) = (u.invent.max_slots, u.invent.con_equipo);
    u.invent = Default::default();
    u.invent.max_slots = max;
    u.invent.con_equipo = eq;
}

fn poner(w: &mut World, ui: i16, slot: u8, oi: i16, cant: i16) {
    let inv = &mut w.users[ui as usize].invent;
    if inv.object[slot as usize - 1].obj_index == 0 {
        inv.nro_items += 1;
    }
    inv.object[slot as usize - 1].obj_index = oi;
    inv.object[slot as usize - 1].amount = cant;
}

fn en(w: &World, ui: i16, slot: u8) -> (i16, i16, u8) {
    let o = w.users[ui as usize].invent.object[slot as usize - 1];
    (o.obj_index, o.amount, o.equipped)
}

/// Total de cada objeto en todas las casillas físicas.
fn totales(w: &World, ui: i16) -> std::collections::BTreeMap<i16, i32> {
    let mut m = std::collections::BTreeMap::new();
    for o in w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index > 0) {
        *m.entry(o.obj_index).or_insert(0) += o.amount as i32;
    }
    m
}

/// Un objeto común para llenar casillas (que no va en ninguna ranura).
fn relleno(w: &World, k: usize) -> i16 {
    (1..=w.data.objs.objs.len() as i32)
        .filter(|&i| {
            w.data.objs.get(i).is_ok_and(|o| {
                o.obj_type == ot::OT_POCIONES
            })
        })
        .filter(|&i| w.data.objs.get(i).is_ok_and(|o| o.no_se_cae == 0 && o.newbie == 0))
        .nth(k)
        .expect("no hay relleno") as i16
}

#[test]
fn el_cliente_nuevo_tiene_36_casillas_y_ranuras_y_el_viejo_25() {
    let mut s = Srv::nuevo("");
    let (c, ui, out) = s.pj(1, "Seisxseis");
    assert_eq!(out.disp, Some((36, true, FLAGORO_NUEVO)));
    let inv = &s.w.users[ui as usize].invent;
    assert_eq!((inv.max_slots, inv.con_equipo, inv.flag_oro()), (36, true, FLAGORO_NUEVO));
    assert!(inv.valido(36) && inv.valido(rq::RUNA as i32) && !inv.valido(44));

    // Meter objetos: después de la 25 siguen en la 26..36.
    let r = relleno(&s.w, 0);
    vaciar(&mut s.w, ui);
    for k in 1..=30 {
        poner(&mut s.w, ui, k, r, 1);
    }
    let otro = relleno(&s.w, 1);
    assert!(s.w.meter_item_en_inventario(ui, ao_game::inv::Obj { obj_index: otro, amount: 3 }));
    assert_eq!(en(&s.w, ui, 31), (otro, 3, 0));
    // Tirar al piso desde la 31.
    let out = s.enviar(c, &ClientPacket::Drop { slot: 31, amount: 1 });
    assert_eq!(en(&s.w, ui, 31).1, 2, "{:?}", out.msgs);
    s.salir(c);

    // El `.exe` viejo: 25 casillas, sin ranuras, sin el paquete nuevo y nunca una casilla > 25.
    let (c, ui, out) = s.reentrar(1, "Seisxseis", false);
    assert_eq!(out.disp, None);
    assert!(out.inv.iter().all(|&x| x as usize <= MAX_INVENTORY_SLOTS as usize), "{:?}", out.inv);
    let inv = &s.w.users[ui as usize].invent;
    assert_eq!((inv.max_slots, inv.con_equipo, inv.flag_oro()), (25, false, 26));
    assert!(!inv.valido(26) && !inv.valido(rq::ARMA as i32));
    // Lo de la 26..36 queda guardado (no se pierde) y no se puede tocar.
    assert_eq!(totales(&s.w, ui).get(&otro), Some(&2));
    let out = s.enviar(c, &ClientPacket::Drop { slot: 31, amount: 1 });
    assert!(out.inv.is_empty());
    assert_eq!(totales(&s.w, ui).get(&otro), Some(&2));
    // `Drop` con 26 es el oro del VB6.
    s.w.users[ui as usize].stats.gld = 100;
    s.enviar(c, &ClientPacket::Drop { slot: 26, amount: 10 });
    assert_eq!(s.w.users[ui as usize].stats.gld, 90);
    s.salir(c);

    // Y vuelve a verse con el cliente nuevo.
    let (_, ui, _) = s.reentrar(1, "Seisxseis", true);
    assert_eq!(en(&s.w, ui, 31), (otro, 2, 0));
    assert_eq!(s.w.users[ui as usize].stats.gld, 90);
}

#[test]
fn sin_las_opciones_es_el_inventario_del_vb6() {
    let mut s = Srv::nuevo("inventario_6x6 = false\nranuras_equipo = false\n");
    let (c, ui, out) = s.pj(1, "Clasico");
    assert_eq!(out.disp, Some((25, false, 26)));
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    poner(&mut s.w, ui, 3, arma, 1);
    s.equipar(c, 3);
    assert_eq!(en(&s.w, ui, 3), (arma, 1, 1));
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_slot, 3);
    assert_eq!(en(&s.w, ui, rq::ARMA).0, 0);
}

#[test]
fn equipar_cambiar_y_desequipar_cada_ranura() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Equipado");
    for (tipo, sub, r) in [
        (ot::OT_WEAPON, None, rq::ARMA),
        (ot::OT_ARMADURA, Some(0), rq::ARMADURA),
        (ot::OT_ARMADURA, Some(1), rq::CASCO),
        (ot::OT_ARMADURA, Some(2), rq::ESCUDO),
    ] {
        let a = s.equipable(c, ui, tipo, sub);
        // Dos del mismo tipo (el mismo objeto alcanza: son casillas distintas).
        poner(&mut s.w, ui, 4, a, 1);
        poner(&mut s.w, ui, 9, a, 1);
        let out = s.equipar(c, 4);
        assert_eq!(en(&s.w, ui, r), (a, 1, 1), "{tipo} {sub:?}: {:?}", out.msgs);
        assert_eq!(en(&s.w, ui, 4).0, 0, "sale del inventario");
        assert!(out.inv.contains(&4) && out.inv.contains(&r));
        let inv = &s.w.users[ui as usize].invent;
        let eqp = match r {
            rq::ARMA => inv.weapon_eqp_slot,
            rq::ARMADURA => inv.armour_eqp_slot,
            rq::CASCO => inv.casco_eqp_slot,
            _ => inv.escudo_eqp_slot,
        };
        assert_eq!(eqp, r);
        // El segundo reemplaza al primero, que vuelve a la casilla de donde salió el nuevo.
        s.equipar(c, 9);
        assert_eq!(en(&s.w, ui, r), (a, 1, 1));
        assert_eq!(en(&s.w, ui, 9), (a, 1, 0));
        // Desequipar desde la ranura (doble clic): a la primera casilla libre (sin otro igual
        // en el inventario, que si no se apila ahí).
        s.w.users[ui as usize].invent.object[8] = Default::default();
        s.w.users[ui as usize].invent.nro_items -= 1;
        s.equipar(c, r);
        assert_eq!(en(&s.w, ui, r).0, 0);
        assert_eq!(en(&s.w, ui, 1), (a, 1, 0));
        // Arrastrar de vuelta a la ranura lo equipa; arrastrar al inventario lo saca.
        s.mover(c, 1, r);
        assert_eq!(en(&s.w, ui, r), (a, 1, 1));
        s.mover(c, r, 20);
        assert_eq!(en(&s.w, ui, 20), (a, 1, 0));
        assert_eq!(en(&s.w, ui, r).0, 0);
        vaciar(&mut s.w, ui);
    }

    // Barca, montura y runa: sin `Equipped`, sólo de lugar.
    for (tipo, r) in [(ot::OT_BARCOS, rq::BARCA), (ot::OT_MONTURAS, rq::MONTURA)] {
        let n = s.w.data.objs.objs.len() as i32;
        let oi = (1..=n).find(|&i| s.w.data.objs.get(i).is_ok_and(|o| o.obj_type == tipo)).unwrap() as i16;
        poner(&mut s.w, ui, 5, oi, 1);
        s.equipar(c, 5);
        assert_eq!(en(&s.w, ui, r).0, oi, "{tipo}");
        assert_eq!(en(&s.w, ui, 5).0, 0);
        s.mover(c, r, 7);
        assert_eq!(en(&s.w, ui, 7).0, oi);
        // Algo que no va: se rechaza.
        let out = s.mover(c, 7, rq::CASCO);
        assert!(out.dice("Eso no va en la ranura"), "{:?}", out.msgs);
        assert_eq!(en(&s.w, ui, 7).0, oi);
        vaciar(&mut s.w, ui);
    }
    // La runa (OT_RUNA, que el VB6 comparte con OT_MAPAS: se busca una de verdad).
    let n = s.w.data.objs.objs.len() as i32;
    if let Some(runa) =
        (1..=n).find(|&i| s.w.data.objs.get(i).is_ok_and(|o| o.obj_type == ot::OT_RUNA && o.name.contains("Runa")))
    {
        poner(&mut s.w, ui, 2, runa as i16, 1);
        s.mover(c, 2, rq::RUNA);
        assert_eq!(en(&s.w, ui, rq::RUNA).0, runa as i16);
    }
}

/// D-464 (P-99): "hay escudos que defienden mucho menos pero son para 2 manos". Con un arma de dos
/// manos el escudo común se quita solo y no se puede volver a poner; el de dos manos, sí. Con un
/// arma de una mano sirve cualquiera. Al entrar con la combinación vieja, el escudo se quita.
#[test]
fn armas_de_dos_manos_solo_con_escudo_para_dos_manos() {
    const ARCO: i16 = 479; // Arco Compuesto (nivel 6), dos manos
    const HIERRO: i16 = 128; // Escudo de Hierro
    const BROQUEL: i16 = 1909; // Broquel de Roble, para dos manos
    const DAGA: i16 = 15;
    let mut s = Srv::nuevo("");
    for (o, dos) in [(ARCO, 1), (BROQUEL, 1), (HIERRO, 0), (DAGA, 0)] {
        assert_eq!(s.w.data.objs.get(o as i32).unwrap().dos_manos, dos, "{o}");
    }
    let (c, ui, _) = s.pj(1, "Arquero");
    let preparar = |s: &mut Srv, ui: i16| {
        let u = &mut s.w.users[ui as usize];
        u.clase = ao_data::consts::class::CAZADOR as i32;
        u.stats.elv = 20;
        vaciar(&mut s.w, ui);
        for (slot, o) in [(1, ARCO), (2, HIERRO), (3, BROQUEL), (4, DAGA)] {
            poner(&mut s.w, ui, slot, o, 1);
        }
    };
    let puesto = |s: &Srv, ui: i16| {
        let i = &s.w.users[ui as usize].invent;
        (i.weapon_eqp_obj_index, i.escudo_eqp_obj_index)
    };
    preparar(&mut s, ui);
    let antes = totales(&s.w, ui);
    // Escudo común y después el arco: el escudo vuelve al inventario.
    s.equipar(c, 2);
    assert_eq!(puesto(&s, ui), (0, HIERRO));
    let out = s.equipar(c, 1);
    assert!(out.dice("no se puede llevar con un arma de dos manos"), "{:?}", out.msgs);
    assert_eq!(puesto(&s, ui), (ARCO, 0));
    assert_eq!(en(&s.w, ui, rq::ESCUDO).0, 0);
    assert_eq!(s.w.users[ui as usize].ch.shield_anim, 2, "sin escudo en la mano");
    assert_eq!(totales(&s.w, ui), antes, "no se pierde nada");
    // Con el arco puesto, el escudo común no entra (doble clic ni arrastrando) y el broquel sí.
    let hierro = (1..=36).find(|&k| en(&s.w, ui, k).0 == HIERRO).unwrap();
    let out = s.equipar(c, hierro);
    assert!(out.dice("Tu arma es de dos manos"), "{:?}", out.msgs);
    s.mover(c, hierro, rq::ESCUDO);
    assert_eq!(puesto(&s, ui), (ARCO, 0));
    s.equipar(c, 3);
    assert_eq!(puesto(&s, ui), (ARCO, BROQUEL));
    // Una daga sirve con los dos.
    s.equipar(c, 4);
    assert_eq!(puesto(&s, ui), (DAGA, BROQUEL));
    let hierro = (1..=36).find(|&k| en(&s.w, ui, k).0 == HIERRO).unwrap();
    s.equipar(c, hierro);
    assert_eq!(puesto(&s, ui), (DAGA, HIERRO));
    // Con el inventario lleno el arco se equipa igual y el escudo queda guardado sin equipar.
    let arco = (1..=36).find(|&k| en(&s.w, ui, k).0 == ARCO).unwrap();
    let r = relleno(&s.w, 0);
    for k in 1..=36u8 {
        if en(&s.w, ui, k).0 == 0 {
            poner(&mut s.w, ui, k, r, 1);
        }
    }
    let antes = totales(&s.w, ui);
    s.equipar(c, arco);
    assert_eq!(puesto(&s, ui), (ARCO, 0));
    assert_eq!(totales(&s.w, ui), antes, "no se pierde nada");
    assert!(s.w.data.objs.get(en(&s.w, ui, rq::ARMA).0 as i32).is_ok());

    // Un personaje guardado con arco y escudo común (de antes de la regla).
    preparar(&mut s, ui);
    s.w.opts.armas_dos_manos = false;
    s.equipar(c, 2);
    s.equipar(c, 1);
    assert_eq!(puesto(&s, ui), (ARCO, HIERRO), "sin la opción, como el VB6");
    let antes = totales(&s.w, ui);
    s.w.opts.armas_dos_manos = true;
    s.salir(c);
    let (_, ui, out) = s.reentrar(1, "Arquero", true);
    assert_eq!(puesto(&s, ui), (ARCO, 0));
    assert!(out.dice("tu escudo quedó en el inventario"), "{:?}", out.msgs);
    assert_eq!(totales(&s.w, ui), antes);
    assert_eq!(en(&s.w, ui, rq::ESCUDO).0, 0);
}

/// D-605 (P-273): "no quiero que cuando se equipa 1 arma y tengo 2 se guarden las 2 en los slots de equipación, sólo 1".
#[test]
fn en_la_ranura_va_una_sola() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Uno");
    let a = s.equipable(c, ui, ot::OT_WEAPON, None);
    let b = s.equipable_menos(c, ui, ot::OT_WEAPON, None, a);
    // Con la ranura vacía: una puesta y el resto en su casilla.
    poner(&mut s.w, ui, 4, a, 3);
    let antes = totales(&s.w, ui);
    let out = s.equipar(c, 4);
    assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 4)), ((a, 1, 1), (a, 2, 0)), "{:?}", out.msgs);
    // Con la misma ya puesta, queda igual.
    s.equipar(c, 4);
    assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 4)), ((a, 1, 1), (a, 2, 0)));
    s.mover(c, 4, rq::ARMA);
    assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 4)), ((a, 1, 1), (a, 2, 0)));
    assert_eq!(totales(&s.w, ui), antes);
    // Con otra puesta, la otra va a la primera libre.
    vaciar(&mut s.w, ui);
    poner(&mut s.w, ui, 9, b, 1);
    s.equipar(c, 9);
    assert_eq!(en(&s.w, ui, rq::ARMA), (b, 1, 1));
    poner(&mut s.w, ui, 4, a, 3);
    let antes = totales(&s.w, ui);
    s.equipar(c, 4);
    assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 4), en(&s.w, ui, 1)), ((a, 1, 1), (a, 2, 0), (b, 1, 0)));
    assert_eq!(totales(&s.w, ui), antes);
    // D-614 (P-288): si ya había otra igual a la que sale, se juntan, también cuando la que entra es una sola.
    for n in [1, 3] {
        vaciar(&mut s.w, ui);
        poner(&mut s.w, ui, 9, b, 1);
        s.equipar(c, 9);
        poner(&mut s.w, ui, 7, b, 2);
        poner(&mut s.w, ui, 4, a, n);
        let antes = totales(&s.w, ui);
        s.equipar(c, 4);
        assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 7)), ((a, 1, 1), (b, 3, 0)), "{n}");
        assert_eq!(en(&s.w, ui, 4), if n == 1 { (0, 0, 0) } else { (a, n - 1, 0) });
        assert_eq!(totales(&s.w, ui), antes);
        let ocupadas = s.w.users[ui as usize].invent.object.iter().filter(|o| o.obj_index > 0).count();
        assert_eq!(s.w.users[ui as usize].invent.nro_items as usize, ocupadas);
    }
    // Con el inventario lleno no hay dónde dejar la puesta: lo dice y queda todo como estaba.
    let r = relleno(&s.w, 0);
    vaciar(&mut s.w, ui);
    poner(&mut s.w, ui, 9, b, 1);
    s.equipar(c, 9);
    for k in 1..=36 {
        poner(&mut s.w, ui, k, r, 1);
    }
    poner(&mut s.w, ui, 4, a, 3);
    let out = s.equipar(c, 4);
    assert!(out.dice("Hacé un lugar en el inventario"), "{:?}", out.msgs);
    assert_eq!((en(&s.w, ui, rq::ARMA), en(&s.w, ui, 4)), ((b, 1, 1), (a, 3, 0)));
    // Dos juntas de antes de la regla: al entrar, la que sobra vuelve al inventario.
    vaciar(&mut s.w, ui);
    poner(&mut s.w, ui, 9, a, 1);
    s.equipar(c, 9);
    s.w.users[ui as usize].invent.object[rq::ARMA as usize - 1].amount = 2;
    s.w.inventario_al_entrar(ui);
    assert_eq!((en(&s.w, ui, rq::ARMA).1, en(&s.w, ui, 1)), (1, (a, 1, 0)));
}

#[test]
fn desequipar_con_el_inventario_lleno_no_se_puede() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Lleno");
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    poner(&mut s.w, ui, 1, arma, 1);
    s.equipar(c, 1);
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    let r = relleno(&s.w, 0);
    for k in 1..=36 {
        poner(&mut s.w, ui, k, r, 1);
    }
    let out = s.equipar(c, rq::ARMA);
    assert!(out.dice("No tenés lugar en el inventario"), "{:?}", out.msgs);
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    // Pero cambiarla por otra del inventario sí (intercambian lugar).
    poner(&mut s.w, ui, 12, arma, 1);
    s.equipar(c, 12);
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    assert_eq!(en(&s.w, ui, 12), (arma, 1, 0));
}

#[test]
fn al_morir_se_cae_lo_de_las_ranuras_y_lo_oculto() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Muerto");
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    let r = relleno(&s.w, 0);
    poner(&mut s.w, ui, 1, arma, 1);
    s.equipar(c, 1);
    poner(&mut s.w, ui, 30, r, 4);
    // En un lugar inseguro cualquiera del mapa 1.
    s.w.tirar_todos_los_items(ui).unwrap();
    assert_eq!(en(&s.w, ui, rq::ARMA).0, 0, "el arma de la ranura se cae");
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_slot, 0);
    assert_eq!(en(&s.w, ui, 30).0, 0);
    s.salir(c);

    // Con el `.exe` viejo, lo de la 26..36 tampoco queda a salvo.
    let (c, ui, _) = s.reentrar(1, "Muerto", false);
    let _ = c;
    poner(&mut s.w, ui, 33, r, 2);
    s.w.tirar_todos_los_items(ui).unwrap();
    assert_eq!(en(&s.w, ui, 33).0, 0);
}

#[test]
fn se_guarda_compatible_con_el_vb6_y_se_vuelve_a_cargar() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Guardado");
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    let casco = s.equipable(c, ui, ot::OT_ARMADURA, Some(1));
    let r = relleno(&s.w, 0);
    poner(&mut s.w, ui, 1, arma, 1);
    poner(&mut s.w, ui, 2, casco, 1);
    s.equipar(c, 1);
    s.equipar(c, 2);
    poner(&mut s.w, ui, 28, r, 7);
    let antes = totales(&s.w, ui);
    s.salir(c);

    let chr = s.charfile("Guardado");
    assert!(chr.contains("Obj28="), "{chr}");
    assert!(chr.contains("[Equipo]"), "{chr}");
    assert!(chr.contains(&format!("Arma={arma}-1-1")), "{chr}");
    // Para el VB6, los `*EqpSlot` en [Inventory] no apuntan fuera de 1..25.
    let inventory = chr.split("[Inventory]").nth(1).unwrap().split("\n[").next().unwrap();
    for l in inventory.lines() {
        if let Some((k, v)) = l.split_once('=') {
            if k.ends_with("EqpSlot") || k.ends_with("Slot") {
                let n: i32 = v.trim().parse().unwrap_or(0);
                assert!((0..=25).contains(&n), "{l}");
            }
        }
    }

    let (_, ui, _) = s.reentrar(1, "Guardado", true);
    assert_eq!(totales(&s.w, ui), antes);
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    assert_eq!(en(&s.w, ui, rq::CASCO), (casco, 1, 1));
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_slot, rq::ARMA);
    assert_eq!(en(&s.w, ui, 28), (r, 7, 0));
}

#[test]
fn un_charfile_del_formato_viejo_pasa_al_nuevo() {
    let mut s = Srv::nuevo("");
    // Se guarda con las opciones apagadas: el formato de siempre (todo en 1..25).
    let (c, ui, _) = s.pj(1, "Antiguo");
    s.w.opts.ranuras_equipo = false;
    s.w.opts.inventario_6x6 = false;
    s.salir(c);
    let _ = ui;
    let (c, ui, _) = s.reentrar(1, "Antiguo", true);
    assert!(!s.w.users[ui as usize].invent.con_equipo);
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    poner(&mut s.w, ui, 3, arma, 1);
    s.equipar(c, 3);
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_slot, 3);
    s.salir(c);
    let chr = s.charfile("Antiguo");
    let equipo = chr.split("[Equipo]").nth(1).map(|t| t.split("\n[").next().unwrap_or("")).unwrap_or("");
    assert!(!equipo.contains('='), "{chr}");
    assert!(chr.contains("WeaponEqpSlot=3"), "{chr}");

    // Con las opciones prendidas, lo equipado pasa a su ranura al entrar.
    s.w.opts.ranuras_equipo = true;
    s.w.opts.inventario_6x6 = true;
    let (_, ui, out) = s.reentrar(1, "Antiguo", true);
    assert_eq!(out.disp, Some((36, true, FLAGORO_NUEVO)));
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    assert_eq!(en(&s.w, ui, 3).0, 0);
    assert_eq!(s.w.users[ui as usize].invent.weapon_eqp_slot, rq::ARMA);
}

#[test]
fn el_exe_viejo_con_equipo_en_ranuras_y_objetos_en_la_26_a_36() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj(1, "Mixto");
    let arma = s.equipable(c, ui, ot::OT_WEAPON, None);
    let r = relleno(&s.w, 0);
    let r2 = relleno(&s.w, 1);
    // Las 25 casillas del VB6 llenas, más cosas en la 26..36 y el arma en su ranura.
    for k in 1..=25 {
        poner(&mut s.w, ui, k, r, 1);
    }
    poner(&mut s.w, ui, 27, r2, 5);
    poner(&mut s.w, ui, 26, arma, 1);
    s.equipar(c, 26);
    assert_eq!(en(&s.w, ui, rq::ARMA), (arma, 1, 1));
    let antes = totales(&s.w, ui);
    s.salir(c);

    let (c, ui, out) = s.reentrar(1, "Mixto", false);
    assert!(out.inv.iter().all(|&x| x <= 25), "{:?}", out.inv);
    let inv = &s.w.users[ui as usize].invent;
    // El arma sigue equipada, ahora en una de las 25 (cambió de lugar con un objeto sin
    // equipar, que quedó guardado). Nada se perdió.
    let ws = inv.weapon_eqp_slot;
    assert!((1..=25).contains(&ws), "{ws}");
    assert_eq!(en(&s.w, ui, ws), (arma, 1, 1));
    assert_eq!(totales(&s.w, ui), antes);
    // El cliente viejo pide desequipar su casilla: anda como en el VB6.
    s.equipar(c, ws);
    assert_eq!(en(&s.w, ui, ws), (arma, 1, 0));
    s.salir(c);

    // Con el cliente nuevo, todo vuelve a verse.
    let (_, ui, _) = s.reentrar(1, "Mixto", true);
    assert_eq!(totales(&s.w, ui), antes);
}

// ------------------------------------------------------------------ D-556: se ve lo que se lleva puesto

/// El cuerpo, el arma, el casco y el escudo que se ven son los de lo equipado, y nada quedó en una
/// ranura de equipo sin poner.
fn vestido(w: &World, ui: i16, que: &str) {
    let u = &w.users[ui as usize];
    let i = &u.invent;
    let obj = |oi: i16| w.data.objs.get(oi as i32).unwrap();
    for r in [rq::ARMA, rq::ARMADURA, rq::CASCO, rq::ESCUDO] {
        let o = i.object[r as usize - 1];
        assert!(o.obj_index == 0 || o.equipped == 1, "{que}: la ranura {r} tiene {} sin poner", obj(o.obj_index).name);
    }
    assert!(i.armour_eqp_obj_index > 0, "{que}: no tiene ropa");
    assert_eq!((u.ch.body, u.flags.desnudo), (obj(i.armour_eqp_obj_index).ropaje, 0), "{que}: está desnudo");
    let arma = i.weapon_eqp_obj_index.max(i.nudi_eqp_index);
    assert!(arma > 0, "{que}: no tiene arma");
    assert_eq!(u.ch.weapon_anim, obj(arma).weapon_anim, "{que}: no se le ve el arma");
}

#[test]
fn todas_las_razas_empiezan_vestidas_y_siguen_vestidas_al_resucitar_y_al_volver() {
    let mut s = Srv::nuevo("");
    let mut k = 0;
    for raza in 1..=6u8 {
        for genero in 1..=2u8 {
            k += 1;
            // 8 = gladiador (nudillos).
            let clase = [1, 2, 3, 8][k as usize % 4];
            let nombre = format!("Vestido{}", (b'a' + k as u8) as char);
            let que = format!("raza {raza}, género {genero}, clase {clase}");
            let (c, ui, out) = s.pj_de(k, &nombre, raza, genero, clase);
            assert!(s.w.users[ui as usize].flags.user_logged, "{que}: {:?}", out.msgs);
            vestido(&s.w, ui, &format!("{que}, recién creado"));
            // Lo de principiante no se cae: al resucitar lo lleva puesto.
            s.w.user_die(ui);
            assert_eq!(s.w.users[ui as usize].flags.muerto, 1);
            s.w.dar_vida(ui).unwrap();
            vestido(&s.w, ui, &format!("{que}, resucitado"));
            // Uno que ya había quedado desnudo con la ropa en la ranura, antes del arreglo.
            {
                let u = &mut s.w.users[ui as usize];
                u.invent.object[rq::ARMADURA as usize - 1].equipped = 0;
                (u.invent.armour_eqp_obj_index, u.invent.armour_eqp_slot) = (0, 0);
                u.ch.body = ao_game::inv::cuerpo_desnudo(u.genero, u.raza);
                u.flags.desnudo = 1;
            }
            s.salir(c);
            let (c, ui, _) = s.reentrar(k, &nombre, true);
            vestido(&s.w, ui, &format!("{que}, al volver a entrar"));
            s.salir(c);
        }
    }
}

#[test]
fn lo_que_ya_no_puede_usar_vuelve_al_inventario() {
    let mut s = Srv::nuevo("");
    let (c, ui, _) = s.pj_de(1, "Crecido", 1, 1, 3);
    let ropa = s.w.users[ui as usize].invent.armour_eqp_obj_index;
    s.w.user_die(ui);
    // Un cambio de raza mientras estaba muerto: la ropa ya no le sirve.
    s.w.users[ui as usize].raza = ao_data::consts::race::ENANO as i32;
    s.w.dar_vida(ui).unwrap();
    s.drain(c);
    let u = &s.w.users[ui as usize];
    assert_eq!(u.invent.object[rq::ARMADURA as usize - 1].obj_index, 0);
    assert!((1..=u.invent.max_slots).any(|x| u.invent.object[x as usize - 1].obj_index == ropa));
    assert_eq!(u.ch.body, ao_game::inv::cuerpo_desnudo(u.genero, u.raza));
}

#[test]
fn resucitar_navegando_deja_puesta_la_ropa_para_cuando_baje() {
    let mut s = Srv::nuevo("");
    let (_, ui, _) = s.pj_de(1, "Marinero", 1, 1, 3);
    let barca = s.equipable_de_tipo(ot::OT_BARCOS);
    let ropa = s.w.users[ui as usize].invent.armour_eqp_obj_index;
    {
        let u = &mut s.w.users[ui as usize];
        u.invent.object[rq::BARCA as usize - 1].obj_index = barca;
        u.invent.object[rq::BARCA as usize - 1].amount = 1;
        (u.invent.barco_obj_index, u.invent.barco_slot) = (barca, rq::BARCA);
        u.flags.navegando = 1;
    }
    s.w.user_die(ui);
    s.w.dar_vida(ui).unwrap();
    let u = &s.w.users[ui as usize];
    assert_eq!((u.flags.navegando, u.invent.armour_eqp_obj_index, u.flags.desnudo), (1, ropa, 0));
    assert_ne!(u.ch.body, s.w.data.objs.get(ropa as i32).unwrap().ropaje, "se ve el barco");
    assert_eq!(s.w.aspecto_a_pie(ui).unwrap().body, s.w.data.objs.get(ropa as i32).unwrap().ropaje);
}

/// Sin la opción, como el VB6: el orco nace desnudo.
#[test]
fn sin_la_opcion_el_orco_nace_desnudo_como_en_el_vb6() {
    let mut s = Srv::nuevo("vestir_con_equipo = false");
    let (_, ui, _) = s.pj_de(1, "Orquito", 6, 1, 3);
    assert_eq!(s.w.users[ui as usize].ch.body, 248);
}
