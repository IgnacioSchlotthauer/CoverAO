//! D-441: un solo comerciante de cada oficio en cada ciudad principal. Los cuatro vendedores
//! "del Gremio" (NPC 193–196, D-433) se sacaron de los mapas y sus objetos los venden el
//! herrero de armas, el de armaduras, el sastre y el carpintero de cada ciudad; para que entren,
//! un comerciante con más de 25 objetos en NPCs.dat tiene 50 casillas (`[compat] tiendas_de_50`;
//! el cliente VB6 ya mostraba 50). También se sacaron los repetidos del original (2 Banqueros en
//! Rinkel y Nix, 2 Markman y 2 Namatuflê en Rinkel, 2 Sacerdotes en Banderbill, 2 Subastadores
//! y 2 Pescadores en Lindos). Sobre los datos reales con `datos-editados/` encima.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{npc_type, MAX_INVENTORY_SLOTS, MAX_NPC_INVENTORY_SLOTS};
use ao_data::maps::WorldPos;
use ao_game::world::{NetCmd, World};
use ao_protocol::{ByteQueue, ClientPacket, Reader, ServerPacket};
use ao_server::config::Config;

/// Ciudades principales (mapa, nombre).
const CIUDADES: [(i16, &str); 11] = [
    (1, "Ullathorpe"),
    (34, "Nix"),
    (59, "Banderbill"),
    (151, "Arghâl"),
    (20, "Rinkel"),
    (194, "Illiandor"),
    (112, "Nueva Esperanza"),
    (184, "Suramei"),
    (218, "Tiama"),
    (62, "Lindos"),
    (180, "Orac"),
];

/// Los vendedores del Gremio (D-433), ya sin uso.
const GREMIO: [i16; 4] = [193, 194, 195, 196];

/// "Herrero de Armas de Rinkel" (49 objetos desde D-441; antes "Herrero Armas Rinkel", D-451).
const HERRERO_ARMAS_RINKEL: i16 = 20;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos, como el
/// despliegue (los nombres se comparan sin distinguir mayúsculas).
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-tiendas-directo-datos-{}", std::process::id()));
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

fn mundo(compat: &str) -> (World, PathBuf) {
    use std::sync::atomic::{AtomicU32, Ordering};
    static N: AtomicU32 = AtomicU32::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    let save = std::env::temp_dir().join(format!("coverao-tiendas-{}-{n}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n[compat]\nlimite_conexiones_ip = false\ncliente_sin_hogar = false\n{compat}\n",
        datos_combinados(),
        save
    );
    (ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap(), save)
}

/// Mundo con las opciones por defecto (sin la carpeta de guardado).
fn mundo_por_defecto() -> World {
    let (w, save) = mundo("");
    let _ = std::fs::remove_dir_all(save);
    w
}

/// Oficio de un NPC que comercia o atiende (banquero, sacerdote, subastador...): el herrero de armas, el de armaduras, el
/// sastre y el carpintero por su nombre (los del Gremio incluidos); banquero y sacerdote por su
/// tipo; el resto (hechizos de cada clase, subastador, pescador...) por su nombre.
fn oficio(n: &ao_game::npc::Npc) -> Option<String> {
    let t = n.npc_type as i16;
    // Guardias, criaturas y los de adorno (gallos, guardias del vaticano) se repiten a propósito.
    if t == npc_type::GUARDIA_REAL || t == npc_type::GUARDIAS_CAOS || n.attackable != 0 {
        return None;
    }
    if t == npc_type::COMUN && n.comercia != 1 {
        return None;
    }
    if t == npc_type::BANQUERO {
        return Some("banquero".into());
    }
    if t == npc_type::REVIVIDOR {
        return Some("sacerdote".into());
    }
    let nm = n.name.to_lowercase();
    let o = if nm.contains("armadura") || nm.contains("armero") {
        "herrero de armaduras"
    } else if nm.contains("herrero") || nm == "armas" {
        "herrero de armas"
    } else if nm.starts_with("sastre") {
        "sastre"
    } else if nm.contains("carpintero") || nm.contains("arquero") {
        "carpintero"
    } else {
        return Some(n.name.clone());
    };
    Some(o.into())
}

/// Los NPC de una ciudad. Lindos son dos mapas: el carpintero, el minero, el banco y los clanes están
/// del lado del puerto (D-539).
fn activos(w: &World, map: i16) -> impl Iterator<Item = &ao_game::npc::Npc> {
    w.npcs[1..=w.last_npc as usize].iter().filter(move |n| n.flags.npc_active && (n.pos.map == map || (map, n.pos.map) == (62, 64)))
}

#[test]
fn opcion_prendida_por_defecto() {
    assert!(ao_server::config::Compat::default().tiendas_de_50);
    assert!(!ao_game::world::GameOptions::default().tiendas_de_50);
}

#[test]
fn un_comerciante_de_cada_oficio_por_ciudad() {
    let w = &mundo_por_defecto();
    let mut mal = Vec::new();
    for (map, ciudad) in CIUDADES {
        let mut vistos: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for n in activos(w, map) {
            if let Some(o) = oficio(n) {
                vistos.entry(o).or_default().push(format!("{} (NPC {}) en {},{}", n.name, n.numero, n.pos.x, n.pos.y));
            }
        }
        for (o, v) in vistos {
            if v.len() > 1 {
                mal.push(format!("{ciudad}: {} \"{o}\": {}", v.len(), v.join("; ")));
            }
        }
        for o in ["herrero de armas", "herrero de armaduras", "sastre", "carpintero"] {
            if !activos(w, map).any(|n| oficio(n).as_deref() == Some(o)) {
                mal.push(format!("{ciudad}: sin {o}"));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// D-539: a todos los que atienden en una ciudad se llega a pie, sin llaves, hasta donde se les puede
/// comprar (3 pasos y bajo el mismo techo); en cada ciudad hay fragua y yunque, y los nombres son cortos.
/// Antes los magos de Orac, el banco de Lindos y otros estaban detrás de una puerta con llave.
#[test]
fn se_llega_a_todos_los_comerciantes() {
    use ao_data::consts::obj_type::{OT_FRAGUA, OT_PUERTAS, OT_YUNQUE};
    // Las ciudades y sus barrios (`tools/ciudades_orden.py`).
    const MAPAS: [i16; 19] = [1, 34, 59, 60, 61, 151, 156, 184, 194, 62, 63, 64, 180, 20, 99, 112, 218, 770, 815];
    let w = &mundo_por_defecto();
    let mut salidas = Vec::new();
    for map in 1..=w.num_maps() {
        for y in 1..=100 {
            for x in 1..=100 {
                let e = w.tile(map, x, y).unwrap().tile_exit;
                if e.map > 0 && e.map != map {
                    salidas.push((map, e));
                }
            }
        }
    }
    let mut origenes: BTreeMap<i16, std::collections::BTreeSet<i16>> = BTreeMap::new();
    for (map, e) in &salidas {
        origenes.entry(e.map).or_default().insert(*map);
    }
    let mut llegadas: BTreeMap<i16, Vec<(i16, i16)>> = BTreeMap::new();
    for (map, e) in &salidas {
        // Al piso de arriba de una casa sólo se entra desde la ciudad: volver de ahí no es llegar (D-645, Orac).
        let de_adentro = origenes.get(map).is_some_and(|o| o.len() == 1 && o.contains(&e.map));
        if MAPAS.contains(&e.map) && !de_adentro {
            llegadas.entry(e.map).or_default().push((e.x, e.y));
        }
    }
    let mut mal = Vec::new();
    for map in MAPAS {
        let tipo = |x: i16, y: i16| match w.tile(map, x, y).unwrap().obj_info.obj_index {
            o if (1..=100).contains(&x) && o > 0 => w.obj(o).ok(),
            _ => None,
        };
        let abre = |x: i16, y: i16| [x, x + 1].iter().any(|&x| x <= 100 && tipo(x, y).is_some_and(|o| o.obj_type == OT_PUERTAS && o.llave == 0));
        let libre = |x: i16, y: i16| {
            (1..=100).contains(&x)
                && (1..=100).contains(&y)
                && !w.hay_agua(map, x, y)
                && (w.tile(map, x, y).unwrap().blocked == 0 || abre(x, y))
        };
        let mut visto = vec![false; 101 * 101];
        let mut cola = llegadas.remove(&map).unwrap_or_default();
        cola.extend(w.data.ciudades.iter().filter(|c| c.map == map).map(|c| (c.x, c.y)));
        cola.retain(|&(x, y)| libre(x, y));
        while let Some((x, y)) = cola.pop() {
            if !std::mem::replace(&mut visto[y as usize * 101 + x as usize], true) {
                cola.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].into_iter().filter(|&(x, y)| libre(x, y)));
            }
        }
        let techo = |x: i16, y: i16| Some(w.tile(map, x, y).unwrap().trigger).filter(|&t| t >= 20);
        for n in w.npcs[1..=w.last_npc as usize].iter().filter(|n| n.flags.npc_active && n.pos.map == map && oficio(n).is_some()) {
            let p = n.pos;
            let cerca = (p.y - 3..=p.y + 3).flat_map(|y| (p.x - 3..=p.x + 3).map(move |x| (x, y))).any(|(x, y)| {
                (1..=3).contains(&((x - p.x).abs() + (y - p.y).abs()))
                    && (1..=100).contains(&x)
                    && (1..=100).contains(&y)
                    && visto[y as usize * 101 + x as usize]
                    && techo(x, y) == techo(p.x, p.y)
            });
            if !cerca {
                mal.push(format!("mapa {map}: no se llega a {} en {},{}", n.name, p.x, p.y));
            }
            // D-592: y al Proveedor, a pocos pasos de donde se le habla al banquero (en Nix había que entrar por otra casa).
            if n.npc_type == ao_game::compras::NPC_PROVEEDOR {
                let habla = |q: ao_data::maps::WorldPos| {
                    (1..=100i16).flat_map(|y| (1..=100i16).map(move |x| (x, y))).filter(move |&(x, y)| (1..=3).contains(&((x - q.x).abs() + (y - q.y).abs())))
                };
                let pisa = |&(x, y): &(i16, i16)| visto[y as usize * 101 + x as usize] && techo(x, y) == techo(p.x, p.y);
                let mut van: Vec<_> = activos(w, map).filter(|b| b.npc_type as i16 == npc_type::BANQUERO && b.pos.map == map).flat_map(|b| habla(b.pos)).filter(pisa).collect();
                let llega = (0..=12).any(|_| {
                    let ya = van.iter().any(|v| habla(p).any(|h| h == *v));
                    van = van.iter().flat_map(|&(x, y)| [(x, y), (x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]).filter(|c| (1..=100).contains(&c.0) && (1..=100).contains(&c.1)).filter(pisa).collect();
                    van.sort_unstable();
                    van.dedup();
                    ya
                });
                if !llega {
                    mal.push(format!("mapa {map}: el Proveedor está lejos del banquero"));
                }
            }
            if n.comercia == 1 && n.name.chars().count() > 16 {
                mal.push(format!("mapa {map}: nombre largo \"{}\"", n.name));
            }
        }
        if CIUDADES.iter().any(|c| c.0 == map) {
            for t in [OT_FRAGUA, OT_YUNQUE] {
                if !(1..=100).any(|y| (1..=100).any(|x| tipo(x, y).is_some_and(|o| o.obj_type == t))) {
                    mal.push(format!("mapa {map}: falta el objeto de tipo {t} del herrero"));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

#[test]
fn los_del_gremio_no_estan_en_ningun_mapa() {
    let w = &mundo_por_defecto();
    let v: Vec<_> = w.npcs[1..=w.last_npc as usize]
        .iter()
        .filter(|n| n.flags.npc_active && GREMIO.contains(&n.numero))
        .map(|n| format!("NPC {} en {}:{},{}", n.numero, n.pos.map, n.pos.x, n.pos.y))
        .collect();
    assert!(v.is_empty(), "{v:?}");
}

/// Todo lo que vendían los del Gremio se compra en cada ciudad, al mismo comerciante del oficio. Los gorros de
/// mago del Armero, al mercader general (D-568), que vende los báculos.
#[test]
fn lo_del_gremio_se_compra_en_cada_ciudad_en_su_oficio() {
    let w = &mundo_por_defecto();
    let leer = w.data.npcs_dat.as_ref().unwrap();
    let mut mal = Vec::new();
    for g in GREMIO {
        let sec = format!("NPC{g}");
        let nro = vb6compat::strings::val(&leer.get_value(&sec, "NROITEMS")) as i32;
        assert!(nro > 0, "{sec} sin objetos");
        let objs: Vec<i16> = (1..=nro)
            .map(|i| vb6compat::strings::val(&vb6compat::strings::read_field(1, &leer.get_value(&sec, &format!("Obj{i}")), 45)) as i16)
            .collect();
        let oficio_gremio = match g {
            193 => "herrero de armaduras",
            194 => "sastre",
            195 => "herrero de armas",
            _ => "carpintero",
        };
        for (map, ciudad) in CIUDADES {
            let Some(v) = activos(w, map).find(|n| oficio(n).as_deref() == Some(oficio_gremio)) else {
                mal.push(format!("{ciudad}: sin {oficio_gremio}"));
                continue;
            };
            for &oi in &objs {
                let v = match oi {
                    1651..=1656 => activos(w, map).find(|n| n.numero == 80),
                    // Dos escudos que estaban entre las armas (D-595).
                    1657 | 1658 => activos(w, map).find(|n| oficio(n).as_deref() == Some("herrero de armaduras")),
                    _ => Some(v),
                };
                if !v.is_some_and(|v| v.invent.object.iter().any(|o| o.obj_index == oi && o.amount > 0)) {
                    mal.push(format!("{ciudad}: nadie vende {oi} donde tiene que estar"));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Las tiendas grandes tienen 50 casillas; las demás, 25 como el VB6.
#[test]
fn capacidad_de_las_tiendas() {
    let w = &mundo_por_defecto();
    let mut grandes = 0;
    for n in &w.npcs[1..=w.last_npc as usize] {
        if !n.flags.npc_active {
            continue;
        }
        let esperada = if n.invent.nro_items > MAX_INVENTORY_SLOTS as i16 { MAX_NPC_INVENTORY_SLOTS } else { MAX_INVENTORY_SLOTS };
        assert_eq!(n.invent.capacidad, esperada, "{} (NPC {})", n.name, n.numero);
        assert!(n.invent.nro_items <= MAX_NPC_INVENTORY_SLOTS as i16);
        grandes += (esperada == MAX_NPC_INVENTORY_SLOTS) as i32;
    }
    assert!(grandes >= 11 * 4, "sólo {grandes} tiendas grandes");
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

/// Casillas del vendedor que llegaron (`ChangeNPCInventorySlot`): casilla ⇒ objeto.
#[derive(Default)]
struct Salida {
    casillas: BTreeMap<u8, i16>,
    msgs: Vec<String>,
}

impl Srv {
    fn nuevo(compat: &str) -> Srv {
        let (w, save) = mundo(compat);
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
                    while let Ok(Some(p)) = ServerPacket::decode(&mut r) {
                        match p {
                            ServerPacket::ChangeNPCInventorySlot { slot, obj_index, .. } => {
                                out.casillas.insert(slot, obj_index);
                            }
                            ServerPacket::ConsoleMsg { chat, .. } => out.msgs.push(chat),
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

    fn enviar(&mut self, conn: i32, p: &ClientPacket) -> Salida {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        p.encode(&mut q).unwrap();
        self.w.data(conn, q.as_slice());
        self.drain(conn)
    }

    /// Personaje nivel 40 con oro en la conexión `2 * k` (cliente nuevo si `nuevo`).
    fn pj(&mut self, k: i32, nombre: &str, nuevo: bool) -> (i32, i16) {
        let cuenta = format!("cta{k}");
        let (c1, c2) = (2 * k - 1, 2 * k);
        self.w.accept(c1, &format!("10.13.0.{c1}"));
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
        self.w.accept(c2, &format!("10.13.0.{c2}"));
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
        assert!(self.w.users[ui as usize].flags.user_logged, "no entró {nombre}");
        let u = &mut self.w.users[ui as usize];
        u.stats.elv = 40;
        u.stats.gld = 1_000_000;
        self.drain(c2);
        (c2, ui)
    }

    fn npc(&self, numero: i16, map: i16) -> i16 {
        (1..=self.w.last_npc)
            .find(|&i| {
                let n = &self.w.npcs[i as usize];
                n.flags.npc_active && n.numero == numero && n.pos.map == map
            })
            .unwrap_or_else(|| panic!("no está el NPC {numero} en el mapa {map}"))
    }

    /// Se para al lado del NPC, lo elige y abre su ventana de comercio.
    fn abrir_tienda(&mut self, conn: i32, ui: i16, ni: i16) -> Salida {
        let np = self.w.npcs[ni as usize].pos;
        let mut mejor = None;
        for y in np.y - 3..=np.y + 3 {
            for x in np.x - 3..=np.x + 3 {
                if self.w.legal_pos(np.map, x, y, false, true).unwrap_or(false) {
                    let d = (x - np.x).abs() + (y - np.y).abs();
                    if mejor.map_or(true, |(md, _)| d < md) {
                        mejor = Some((d, WorldPos { map: np.map, x, y }));
                    }
                }
            }
        }
        let p = mejor.expect("sin lugar al lado del vendedor").1;
        self.w.warp_user_char(ui, p.map, p.x, p.y, false).unwrap_or_else(|e| panic!("warp a {p:?}: {e:?} (usuario {ui}, logueado {})", self.w.users[ui as usize].flags.user_logged));
        self.w.take_outbox();
        self.w.users[ui as usize].flags.target_npc = ni;
        let s = self.enviar(conn, &ClientPacket::CommerceStart);
        assert!(self.w.users[ui as usize].flags.comerciando);
        s
    }

    fn tiene(&self, ui: i16, oi: i16) -> bool {
        self.w.users[ui as usize].invent.object.iter().any(|o| o.obj_index == oi && o.amount > 0)
    }
}

/// Con los dos clientes: al abrir la tienda grande llegan sus 50 casillas (el VB6 tiene
/// `NPCInventory(1 To 50)`), se compra pasando la 25 y lo que se le vende cae en una casilla
/// libre después de la 25; una tienda chica sigue mandando 25.
#[test]
fn la_tienda_grande_manda_50_casillas_y_vende_pasando_la_25() {
    let mut s = Srv::nuevo("");
    for (k, nombre, nuevo) in [(1, "Tendero Viejo", false), (2, "Tendero Nuevo", true)] {
        let (c, ui) = s.pj(k, nombre, nuevo);
        let ni = s.npc(HERRERO_ARMAS_RINKEL, 20);
        assert_eq!(s.w.npcs[ni as usize].invent.capacidad, 50);
        let abierta = s.abrir_tienda(c, ui, ni);
        assert_eq!(abierta.casillas.len(), 50, "cliente nuevo {nuevo}");
        let nro = s.w.npcs[ni as usize].invent.nro_items as u8;
        assert!(nro > 25);
        // La última casilla con objeto, más allá de la 25.
        let slot = nro;
        let oi = s.w.npcs[ni as usize].invent.object[slot as usize - 1].obj_index;
        assert_eq!(abierta.casillas[&slot], oi);
        assert!(!s.tiene(ui, oi));
        let antes = s.w.npcs[ni as usize].invent.object[slot as usize - 1].amount;
        s.enviar(c, &ClientPacket::CommerceBuy { slot, amount: 1 });
        assert!(s.tiene(ui, oi), "no compró la casilla {slot}");
        assert_eq!(s.w.npcs[ni as usize].invent.object[slot as usize - 1].amount, antes - 1);
        s.enviar(c, &ClientPacket::CommerceEnd);
    }
    // Lo que se le vende y no tiene cae en la primera casilla libre, pasando la 25. El herrero de
    // armas vende 50 cosas (D-500): se le saca la última para que tenga un lugar.
    let (c, ui) = s.pj(3, "Vendedor Ambulante", true);
    let ni = s.npc(HERRERO_ARMAS_RINKEL, 20);
    s.w.npcs[ni as usize].invent.object[49] = Default::default();
    // Un arma común (el herrero compra armas, `TipoItems=2`) que no tenga.
    let manzana = (1..=s.w.data.objs.num())
        .find(|&i| {
            let o = s.w.data.objs.get(i as i32).unwrap();
            o.obj_type == ao_data::consts::obj_type::OT_WEAPON
                && o.newbie == 0
                && o.real == 0
                && o.caos == 0
                && o.milicia == 0
                && o.valor > 0
                && !s.w.npcs[ni as usize].invent.object.iter().any(|x| x.obj_index == i)
        })
        .unwrap();
    let slot_inv = s.w.users[ui as usize].invent.object.iter().position(|o| o.obj_index == 0).unwrap() as u8 + 1;
    s.w.users[ui as usize].invent.object[slot_inv as usize - 1] = ao_game::user::UserObj { obj_index: manzana, amount: 5, ..Default::default() };
    s.abrir_tienda(c, ui, ni);
    let r = s.enviar(c, &ClientPacket::CommerceSell { slot: slot_inv, amount: 5 });
    let k = s.w.npcs[ni as usize].invent.object.iter().position(|o| o.obj_index == manzana).expect("no quedó en el vendedor");
    assert!(k >= 25, "cayó en la casilla {}", k + 1);
    assert_eq!(r.casillas.get(&(k as u8 + 1)), Some(&manzana));
    s.enviar(c, &ClientPacket::CommerceEnd);
    // Una tienda chica (el Minero de Rinkel, 2 objetos) sigue con 25.
    let minero = s.npc(48, 20);
    assert_eq!(s.w.npcs[minero as usize].invent.capacidad, 25);
    let abierta = s.abrir_tienda(c, ui, minero);
    assert_eq!(abierta.casillas.len(), 25);
}

/// Sin la opción, una tienda con más de 25 objetos no carga, como en el VB6 (error 9 en
/// `OpenNPC`): los datos de `datos-editados/` necesitan `tiendas_de_50`.
#[test]
fn sin_la_opcion_la_tienda_grande_no_carga() {
    let s = Srv::nuevo("tiendas_de_50 = false");
    assert!(!(1..=s.w.last_npc).any(|i| {
        let n = &s.w.npcs[i as usize];
        n.flags.npc_active && n.numero == HERRERO_ARMAS_RINKEL
    }));
    for i in 1..=s.w.last_npc {
        assert!(s.w.npcs[i as usize].invent.capacidad <= 25);
    }
}
