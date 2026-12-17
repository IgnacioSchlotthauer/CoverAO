//! Paso 2.5 de `docs-migracion/PLAN-COMBATE.md`: equipamiento por clase y nivel
//! (`docs-migracion/PLAN-EQUIPAMIENTO.md`, D-370).
//!
//! - Ninguna ropa sin nivel mínimo supera el tope del tramo 1–9 (trajes y vestidos: def. ≤ 6;
//!   Armadura de Cuero y Túnica de Aprendiz: ≤ 10).
//! - Cada clase tiene una armadura (o túnica) que se compra en cada ciudad principal en cada
//!   tramo de niveles, para altos y (desde nivel 10) para bajos.
//! - Desde nivel 30 lo fabricado supera a lo de tienda y a nivel 50 lo mejor es fabricado.
//! - Las versiones para bajos tienen la misma defensa (±1), nivel y clases que las altas.

use std::collections::{BTreeMap, BTreeSet};

use ao_data::consts::{class, obj_type as ot, NUMCLASES};
use ao_data::objs::ObjData;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_game::world::World;
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-equip-datos-{}", std::process::id()));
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
    let save = std::env::temp_dir().join(format!("coverao-equip-{}", std::process::id()));
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        datos_combinados(),
        save
    );
    let cfg = Config::from_toml(&toml).unwrap();
    let w = ao_server::build_world(&cfg).unwrap();
    assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
    w
}

/// Comerciantes del mundo cargado: número de NPC ⇒ (mapa, nombre del mapa, objetos).
/// Por NPC comerciante: mapas donde está, nombres y objetos que vende.
type Comerciantes = BTreeMap<i16, (BTreeSet<i16>, BTreeSet<String>, BTreeSet<i16>)>;

fn comerciantes(w: &World) -> Comerciantes {
    let mut m: Comerciantes = BTreeMap::new();
    for i in 1..=w.last_npc {
        let n = &w.npcs[i as usize];
        if n.flags.npc_active && n.comercia == 1 {
            let e = m.entry(n.numero).or_default();
            e.0.insert(n.pos.map);
            e.1.insert(w.map_info(n.pos.map).map(|x| x.name.clone()).unwrap_or_default());
            for o in n.invent.object.iter() {
                if o.obj_index > 0 {
                    e.2.insert(o.obj_index);
                }
            }
        }
    }
    m
}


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

/// Clases de combate (las de la matriz).
const COMBATE: [u8; 12] = [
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

fn objetos(w: &World) -> impl Iterator<Item = (i16, &ObjData)> {
    w.data.objs.objs.iter().enumerate().map(|(i, o)| ((i + 1) as i16, o))
}

fn faccion(o: &ObjData) -> bool {
    o.real > 0 || o.caos > 0 || o.milicia > 0
}

fn def(o: &ObjData) -> i32 {
    o.min_def as i32 + o.max_def as i32
}

/// Armadura o túnica (no casco ni escudo) que puede vestir la clase, del tamaño de la raza y sin
/// sexo, a ese nivel (`ClasePuedeUsarItem` con `clases_prohibidas_v09`, `CheckRazaUsaRopa`,
/// nivel mínimo).
fn ropa_para(o: &ObjData, clase: u8, nivel: u8, bajo: bool) -> bool {
    o.obj_type == ot::OT_ARMADURA
        && o.sub_tipo == 0
        && o.max_def > 0
        && !faccion(o)
        && o.newbie == 0
        && o.mujer == 0
        && o.hombre == 0
        && (o.raza_enana == 1) == bajo
        && o.min_elv <= nivel
        && (o.clase_tipo != 0 || !o.clase_prohibida_v09.contains(&clase))
}

fn mejor<'a>(it: impl Iterator<Item = &'a ObjData>) -> i32 {
    it.map(def).max().unwrap_or(0)
}

fn fabricables(w: &World) -> BTreeSet<i16> {
    let d = &w.data;
    d.armaduras_herrero.iter().chain(&d.obj_sastre).chain(&d.armas_herrero).chain(&d.obj_carpintero).copied().collect()
}

fn vendidos_en(com: &Comerciantes, mapa: Option<i16>) -> BTreeSet<i16> {
    com.values()
        .filter(|(mapas, _, _)| mapa.map_or(true, |m| mapas.contains(&m)))
        .flat_map(|(_, _, objs)| objs.iter().copied())
        .collect()
}

#[test]
fn ninguna_ropa_sin_nivel_supera_el_tope_del_nivel_1() {
    let w = mundo();
    // El equipo de nivel 1: Armadura de Cuero (y Mujer, Bajos) y Túnica de Aprendiz.
    const EQUIPO_NIVEL_1: [i16; 4] = [30, 529, 1004, 238];
    let mut mal = Vec::new();
    for (i, o) in objetos(&w) {
        if o.obj_type != ot::OT_ARMADURA || faccion(o) || o.min_elv > 1 {
            continue;
        }
        let tope = match o.sub_tipo {
            0 if EQUIPO_NIVEL_1.contains(&i) => 10,
            0 => 6,
            _ => 2,
        };
        if o.max_def > tope {
            mal.push(format!("{i} {} def {}-{} (tope {tope})", o.name, o.min_def, o.max_def));
        }
    }
    assert!(mal.is_empty(), "ropa sin nivel mínimo por encima del tope:\n{}", mal.join("\n"));
}

#[test]
fn cada_clase_compra_ropa_en_cada_tramo_y_ciudad() {
    let w = mundo();
    let com = comerciantes(&w);
    let mut mal = Vec::new();
    for (mapa, ciudad) in CIUDADES {
        let vend = vendidos_en(&com, Some(mapa));
        assert!(!vend.is_empty(), "{ciudad}: sin comerciantes");
        for clase in 1..=NUMCLASES {
            for (nivel, bajo) in [(1, false), (10, false), (20, false), (10, true), (20, true)] {
                let m = mejor(vend.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, bajo)));
                if m == 0 {
                    mal.push(format!("{ciudad}: clase {clase} nivel {nivel} bajos={bajo}"));
                }
            }
        }
    }
    // En el mundo entero, todos los tramos (lo de tramos anteriores sigue a la venta).
    let vend = vendidos_en(&com, None);
    for clase in 1..=NUMCLASES {
        let mut antes = 0;
        for nivel in [1u8, 10, 20, 30, 40, 50] {
            let m = mejor(vend.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, false)));
            if m == 0 || m < antes {
                mal.push(format!("mundo: clase {clase} nivel {nivel}: {m} (antes {antes})"));
            }
            antes = m;
        }
    }
    assert!(mal.is_empty(), "sin ropa a la venta:\n{}", mal.join("\n"));
}

#[test]
fn desde_nivel_30_lo_fabricado_supera_a_la_tienda_y_a_50_es_lo_maximo() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let fab = fabricables(&w);
    let mut mal = Vec::new();
    for clase in COMBATE {
        for nivel in [30u8, 35, 40, 45, 50] {
            for bajo in [false, true] {
                let tienda = mejor(vend.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, bajo)));
                let hecho = mejor(fab.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, bajo)));
                if hecho <= tienda {
                    mal.push(format!("clase {clase} nivel {nivel} bajos={bajo}: fabricado {hecho} <= tienda {tienda}"));
                }
            }
        }
        // A nivel 50 lo mejor que puede vestir (sin facción ni objetos de GM) se fabrica.
        let todo = mejor(objetos(&w).map(|(_, o)| o).filter(|o| ropa_para(o, clase, 50, false)));
        let hecho = mejor(fab.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, 50, false)));
        if hecho < todo {
            mal.push(format!("clase {clase} nivel 50: lo mejor ({todo}) no se fabrica ({hecho})"));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Regla del dueño (D-371): la tienda se usa de 1 a 40 y lo mejor de la tienda se desbloquea a
/// nivel 40; el sacro barato (lo fabricado de nivel 30) apenas la supera (hasta 20 %, el Druida
/// con Armadura de Pieles es el caso más alto).
#[test]
fn lo_mejor_de_la_tienda_llega_a_40_y_el_sacro_barato_apenas_lo_supera() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let fab = fabricables(&w);
    let mut mal = Vec::new();
    for clase in COMBATE {
        let tienda = |nivel| mejor(vend.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, false)));
        let (t39, t40) = (tienda(39), tienda(40));
        if t40 <= t39 {
            mal.push(format!("clase {clase}: la tienda no mejora a nivel 40 ({t39} -> {t40})"));
        }
        if tienda(50) != t40 {
            mal.push(format!("clase {clase}: la tienda mejora después de 40"));
        }
        let sacro = mejor(fab.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, 30, false)));
        if sacro <= t40 || sacro * 100 > t40 * 120 {
            mal.push(format!("clase {clase}: sacro de nivel 30 {sacro} fuera de (tienda 40 {t40}, +20 %]"));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

#[test]
fn las_versiones_para_bajos_igualan_a_las_altas() {
    let w = mundo();
    let mut por_nombre: BTreeMap<String, Vec<&ObjData>> = BTreeMap::new();
    for (_, o) in objetos(&w) {
        if o.obj_type == ot::OT_ARMADURA {
            por_nombre.entry(o.name.trim().to_string()).or_default().push(o);
        }
    }
    let mut pares = 0;
    let mut mal = Vec::new();
    for (i, o) in objetos(&w) {
        let Some(alto) = o.name.trim().strip_suffix(" (Bajos)") else { continue };
        if o.obj_type != ot::OT_ARMADURA {
            continue;
        }
        for a in por_nombre.get(alto.trim()).into_iter().flatten() {
            pares += 1;
            let igual = (o.min_def - a.min_def).abs() <= 1
                && (o.max_def - a.max_def).abs() <= 1
                && o.min_elv == a.min_elv
                && o.clase_prohibida_v09 == a.clase_prohibida_v09
                && o.raza_enana == 1;
            if !igual {
                mal.push(format!(
                    "{i} {}: def {}-{} niv {} vs {}-{} niv {}",
                    o.name, o.min_def, o.max_def, o.min_elv, a.min_def, a.max_def, a.min_elv
                ));
            }
        }
    }
    assert!(pares >= 20, "sólo {pares} pares alto/bajo");
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Lista los comerciantes del mundo cargado, con sus mapas.
#[test]
#[ignore]
fn listar_comerciantes() {
    let w = mundo();
    for (num, (mapas, nombres, objs)) in comerciantes(&w) {
        let nombre = w.npcs.iter().find(|n| n.numero == num).map(|n| n.name.clone()).unwrap_or_default();
        println!("NPC{num}\t{nombre}\t{mapas:?}\t{nombres:?}\t{}", objs.len());
    }
}
