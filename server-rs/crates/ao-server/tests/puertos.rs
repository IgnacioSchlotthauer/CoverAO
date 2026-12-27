//! D-451 (P-79, P-51): los puertos y sus piratas sobre los datos reales con `datos-editados/`
//! encima. Cada puerto tiene un pirata (`NpcType = 7`) y un cartel que se lee ("Puerto de X");
//! cada pirata vende un pasaje a cada uno de los otros puertos (todos con todos, Orac incluido),
//! con el nombre "Pase: <origen> a <destino>", y el pasaje deja en una baldosa libre de tierra del
//! puerto de destino, al lado de su pirata (como el arreglo de Rinkel, D-412). El precio de ida
//! y el de vuelta es el mismo.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::obj_type::{OT_CARTELES, OT_PASAJES};
use ao_data::consts::trigger;
use ao_game::npc::Npc;
use ao_game::world::World;
use ao_server::config::Config;

/// Mapa del muelle → ciudad (la del nombre de los pasajes).
const PUERTOS: [(i16, &str); 10] = [
    (34, "Nix"),
    (61, "Banderbill"),
    (150, "Arghâl"),
    (99, "Rinkel"),
    (111, "Nueva Esperanza"),
    (217, "Tiama"),
    (179, "Illiandor"),
    (64, "Lindos"),
    (183, "Suramei"),
    (181, "Orac"),
];

/// El pirata de Orac (D-451).
const PIRATA_ORAC: i16 = 140;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst =
            std::env::temp_dir().join(format!("coverao-puertos-datos-{}", std::process::id()));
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

fn mundo() -> World {
    let save = std::env::temp_dir().join(format!("coverao-puertos-{}", std::process::id()));
    // Las opciones por defecto del despliegue (`tiendas_de_50` y compañía).
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        datos_combinados(),
        save
    );
    let w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
    let _ = std::fs::remove_dir_all(save);
    w
}

fn activos(w: &World) -> impl Iterator<Item = &Npc> {
    w.npcs[1..=w.last_npc as usize]
        .iter()
        .filter(|n| n.flags.npc_active)
}

/// El pirata de cada mapa que tiene uno.
fn piratas(w: &World) -> BTreeMap<i16, Vec<&Npc>> {
    let mut m: BTreeMap<i16, Vec<&Npc>> = BTreeMap::new();
    for n in activos(w).filter(|n| n.npc_type == 7) {
        m.entry(n.pos.map).or_default().push(n);
    }
    m
}

fn ciudad(map: i16) -> Option<&'static str> {
    PUERTOS.iter().find(|p| p.0 == map).map(|p| p.1)
}

/// Objetos que vende un NPC.
fn vende(n: &Npc) -> Vec<i16> {
    n.invent
        .object
        .iter()
        .map(|o| o.obj_index)
        .filter(|&i| i > 0)
        .collect()
}

fn dist(a: (i16, i16), b: (i16, i16)) -> i16 {
    (a.0 - b.0).abs().max((a.1 - b.1).abs())
}

#[test]
fn cada_puerto_tiene_un_pirata_y_un_cartel_que_se_lee() {
    let w = &mundo();
    let p = piratas(w);
    let mapas: BTreeSet<i16> = p.keys().copied().collect();
    let esperados: BTreeSet<i16> = PUERTOS.iter().map(|p| p.0).collect();
    assert_eq!(mapas, esperados, "mapas con pirata");
    let mut mal = Vec::new();
    for (map, c) in PUERTOS {
        let v = &p[&map];
        if v.len() != 1 {
            mal.push(format!("{c} ({map}): {} piratas", v.len()));
            continue;
        }
        let n = v[0];
        // D-539: nombres cortos; el puerto lo dice el cartel.
        if n.name != "Pirata" {
            mal.push(format!("{c} ({map}): el pirata se llama \"{}\"", n.name));
        }
        let buscado = format!("Puerto de {c}.");
        let mut hay = false;
        for y in n.pos.y - 4..=n.pos.y + 4 {
            for x in n.pos.x - 4..=n.pos.x + 4 {
                let oi = w.tile(map, x, y).unwrap().obj_info.obj_index;
                if oi > 0 {
                    let o = w.obj(oi).unwrap();
                    hay |= o.obj_type == OT_CARTELES && o.texto.starts_with(&buscado);
                }
            }
        }
        if !hay {
            mal.push(format!(
                "{c} ({map}): sin cartel \"{buscado}\" al lado del pirata"
            ));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

#[test]
fn el_pirata_de_orac_vende_pasajes() {
    let w = &mundo();
    let n = &piratas(w)[&181][0];
    assert_eq!(n.numero, PIRATA_ORAC);
    let v = vende(n);
    assert_eq!(v.len(), PUERTOS.len() - 1);
    assert!(v
        .iter()
        .all(|&oi| w.obj(oi).unwrap().obj_type == OT_PASAJES));
}

/// Sólo los piratas venden pasajes.
#[test]
fn solo_los_piratas_venden_pasajes() {
    let w = &mundo();
    let v: Vec<String> = activos(w)
        .filter(|n| n.npc_type != 7)
        .filter(|n| {
            vende(n)
                .iter()
                .any(|&oi| w.obj(oi).unwrap().obj_type == OT_PASAJES)
        })
        .map(|n| format!("{} (NPC {}) en {}", n.name, n.numero, n.pos.map))
        .collect();
    assert!(v.is_empty(), "{v:?}");
}

#[test]
fn cada_pasaje_deja_al_lado_del_pirata_del_puerto_de_destino() {
    let w = &mundo();
    let p = piratas(w);
    let mut mal = Vec::new();
    // (origen, destino) → precio, para comparar ida y vuelta.
    let mut precios: BTreeMap<(i16, i16), i32> = BTreeMap::new();
    for (map, origen) in PUERTOS {
        let n = p[&map][0];
        let mut destinos = BTreeSet::new();
        for oi in vende(n) {
            let o = w.obj(oi).unwrap();
            let d = o.hasta_map as i16;
            let (x, y) = (o.hasta_x as i16, o.hasta_y as i16);
            let quien = format!("{origen}: OBJ{oi} \"{}\" → {d} ({x},{y})", o.name);
            if o.obj_type != OT_PASAJES {
                mal.push(format!("{quien}: no es un pasaje"));
                continue;
            }
            let Some(destino) = ciudad(d) else {
                mal.push(format!("{quien}: el destino no es un puerto"));
                continue;
            };
            if d == map {
                mal.push(format!("{quien}: lleva a su propio puerto"));
            }
            if !destinos.insert(d) {
                mal.push(format!("{quien}: destino repetido"));
            }
            if o.name != format!("Pase: {origen} a {destino}") {
                mal.push(format!(
                    "{quien}: el nombre no dice \"{origen} a {destino}\""
                ));
            }
            precios.insert((map, d), o.valor);
            // Una baldosa de tierra libre, sin salida ni objeto, al aire libre.
            let t = w.tile(d, x, y).unwrap();
            if !w.legal_pos(d, x, y, false, true).unwrap() {
                mal.push(format!(
                    "{quien}: la llegada no es una baldosa libre de tierra"
                ));
            }
            if t.trigger as i16 == trigger::BAJOTECHO || t.trigger as i16 == trigger::POSINVALIDA {
                mal.push(format!(
                    "{quien}: la llegada tiene el trigger {}",
                    t.trigger
                ));
            }
            if t.tile_exit.map != 0 || t.obj_info.obj_index != 0 {
                mal.push(format!("{quien}: la llegada tiene una salida o un objeto"));
            }
            if let Some(pd) = p.get(&d).and_then(|v| v.first()) {
                let k = dist((x, y), (pd.pos.x, pd.pos.y));
                if k > 2 {
                    mal.push(format!(
                        "{quien}: la llegada queda a {k} baldosas del pirata"
                    ));
                }
            }
        }
        let todos: BTreeSet<i16> = PUERTOS.iter().map(|p| p.0).filter(|&m| m != map).collect();
        if destinos != todos {
            mal.push(format!(
                "{origen}: no lleva a todos los otros puertos: {destinos:?}"
            ));
        }
    }
    for (&(a, b), &v) in &precios {
        if let Some(&r) = precios.get(&(b, a)) {
            if r != v {
                mal.push(format!("{a} → {b} cuesta {v} y la vuelta {r}"));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}
