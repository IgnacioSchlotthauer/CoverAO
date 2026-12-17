//! Paso 2.5 de `docs-migracion/PLAN-COMBATE.md`: equipamiento por clase y nivel
//! (`docs-migracion/PLAN-EQUIPAMIENTO.md`, D-370).
//!
//! - Ninguna ropa sin nivel mínimo supera el tope del tramo 1–9 (trajes y vestidos: def. ≤ 6;
//!   Armadura de Cuero y Túnica de Aprendiz: ≤ 10).
//! - Cada clase tiene una armadura (o túnica) que se compra en cada ciudad principal en cada
//!   tramo de niveles, para altos y (desde nivel 10) para bajos.
//! - Desde nivel 30 lo fabricado supera a lo de tienda y a nivel 50 lo mejor es fabricado.
//! - Las versiones para bajos tienen la misma defensa (±1), nivel y clases que las altas.
//! - D-413/D-433: de 1 a 40 cada clase encuentra en las tiendas algo mejor para cada lugar
//!   (cuerpo, cabeza, escudo, arma; flechas hasta 24) al menos cada 5 niveles (D-413 pedía 6; la
//!   progresión lenta, D-433, pide cambiar de equipo cada 3 a 5); lo de tienda nunca supera al
//!   Sacro del mismo nivel; todo lo que nombran las tablas del plan se compra o se fabrica.
//! - D-433: con lo fabricado (Sacro) la escalera sigue mejorando cada 5 niveles como mucho hasta
//!   el 50, y el Sacro (lo fabricado de nivel 30 o más) no lo vende ningún NPC.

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

/// D-433: enanos y gnomos también cambian de ropa cada 5 niveles como mucho de 1 a 40 con lo
/// que se compra en las ciudades principales (antes la túnica para bajos saltaba 9 → 16 → 23 y
/// la armadura 1 → 8).
#[test]
fn los_bajos_tambien_mejoran_la_ropa_cada_5_niveles_hasta_40() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let mut mal = Vec::new();
    for clase in COMBATE {
        let mut mejor_def = 0;
        let mut niveles = Vec::new();
        for nivel in 1..=40u8 {
            let d = mejor(vend.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, true)));
            if d > mejor_def {
                mejor_def = d;
                niveles.push(nivel);
            }
        }
        let mut antes = 1u8;
        let mut huecos = Vec::new();
        for &n in &niveles {
            if n - antes > 5 {
                huecos.push(format!("{antes}→{n}"));
            }
            antes = n;
        }
        if 40 - antes > 4 {
            huecos.push(format!("{antes}→40"));
        }
        if niveles.first() != Some(&1) || !huecos.is_empty() {
            mal.push(format!("clase {clase}: {niveles:?} huecos {}", huecos.join(", ")));
        }
    }
    assert!(mal.is_empty(), "ropa para bajos con huecos de más de 5 niveles:\n{}", mal.join("\n"));
}

/// Lugar del equipo para la escalera de tienda (D-413).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ranura {
    Cuerpo,
    Cabeza,
    Escudo,
    Arma,
    Flechas,
}

/// Arma principal de la clase: báculos (Mago, Druida, Nigromante), dagas (Asesino, Ladrón,
/// Bardo), arcos (Cazador) o cuerpo a cuerpo (el resto).
#[derive(Clone, Copy, PartialEq)]
enum TipoArma {
    Baculo,
    Daga,
    Arco,
    Melee,
}

fn tipo_arma(clase: u8) -> TipoArma {
    match clase {
        class::MAGO | class::DRUIDA | class::NIGROMANTE => TipoArma::Baculo,
        class::ASESINO | class::LADRON | class::BARDO => TipoArma::Daga,
        class::CAZADOR => TipoArma::Arco,
        _ => TipoArma::Melee,
    }
}

/// Lo que hace mejor a un objeto en su lugar: defensa promedio, o golpe promedio (y el daño
/// mágico de los báculos, que es lo que importa al Mago, por delante).
fn valor(o: &ObjData, r: Ranura) -> f64 {
    match r {
        Ranura::Cuerpo | Ranura::Cabeza | Ranura::Escudo => (o.min_def as f64 + o.max_def as f64) / 2.0,
        Ranura::Arma | Ranura::Flechas => {
            let dm = if o.efecto_magico == ao_data::objs::efecto_magico::DANO_MAGICO { o.cuanto_aumento as f64 } else { 0.0 };
            dm * 100.0 + (o.min_hit as f64 + o.max_hit as f64) / 2.0
        }
    }
}

/// `o` va en ese lugar y la clase lo puede usar (altos; sin facción, newbie ni sexo).
fn sirve(o: &ObjData, clase: u8, r: Ranura) -> bool {
    if faccion(o) || o.newbie != 0 || o.mujer != 0 || o.hombre != 0 {
        return false;
    }
    if o.clase_tipo == 0 && o.clase_prohibida_v09.contains(&clase) {
        return false;
    }
    let armadura = o.obj_type == ot::OT_ARMADURA && o.max_def > 0;
    match r {
        Ranura::Cuerpo => armadura && o.sub_tipo == 0 && o.raza_enana == 0,
        Ranura::Cabeza => armadura && o.sub_tipo == 1,
        Ranura::Escudo => armadura && o.sub_tipo == 2,
        Ranura::Flechas => o.obj_type == ot::OT_FLECHAS && o.max_hit > 0,
        Ranura::Arma => {
            if o.obj_type != ot::OT_WEAPON || o.herramienta != 0 || o.max_hit == 0 || o.max_hit >= 1000 || matches!(o.sub_tipo, 5 | 6) {
                return false;
            }
            let n = o.name.to_lowercase();
            match tipo_arma(clase) {
                TipoArma::Baculo => n.contains("báculo") || n.contains("baculo"),
                TipoArma::Daga => o.apunala == 1,
                TipoArma::Arco => o.proyectil == 1,
                // D-433: los báculos son de los magos (los de daño mágico valen por su +DM, que
                // al guerrero no le sirve) y la Espada Mata Dragones sólo pega a dragones.
                TipoArma::Melee => o.proyectil == 0 && !n.contains("báculo") && !n.contains("baculo") && o.max_hit < 100,
            }
        }
    }
}

/// Lo que se vende en alguna de las ciudades principales.
fn vendidos_en_ciudades(com: &Comerciantes) -> BTreeSet<i16> {
    CIUDADES.iter().flat_map(|&(m, _)| vendidos_en(com, Some(m))).collect()
}

/// Niveles (1..=hasta) en los que la tienda suma algo mejor que lo anterior para esa clase y lugar.
fn mejoras(w: &World, vend: &BTreeSet<i16>, clase: u8, r: Ranura, hasta: u8) -> Vec<(u8, i16, f64)> {
    let objs: Vec<(i16, &ObjData)> = vend.iter().filter_map(|&i| w.obj(i).ok().map(|o| (i, o))).filter(|(_, o)| sirve(o, clase, r)).collect();
    let mut mejor = f64::MIN;
    let mut out = Vec::new();
    for nivel in 1..=hasta {
        let nuevo = objs.iter().filter(|(_, o)| o.min_elv.max(1) == nivel).map(|&(i, o)| (i, valor(o, r))).fold(None::<(i16, f64)>, |a, b| match a {
            Some(x) if x.1 >= b.1 => Some(x),
            _ => Some(b),
        });
        if let Some((i, v)) = nuevo {
            if v > mejor {
                mejor = v;
                out.push((nivel, i, v));
            }
        }
    }
    out
}

/// Lugares que la clase no usa por diseño: el Ladrón no tiene casco que lo acepte y Mago,
/// Ladrón, Bardo y Druida sólo llevan los escudos de madera y tortuga (o ninguno).
fn exenta(clase: u8, r: Ranura) -> bool {
    match r {
        Ranura::Cabeza => clase == class::LADRON,
        Ranura::Escudo => matches!(clase, class::MAGO | class::LADRON | class::BARDO | class::DRUIDA),
        Ranura::Flechas => clase != class::CAZADOR,
        _ => false,
    }
}

/// Pedido del dueño (D-413): "veo muchas cosas hasta level 12-16 y saltan directo al 40"; y
/// D-433 (progresión lenta): "que las armaduras se tengan que cambiar cada 3-5 niveles... estar
/// quizás 10 días con todo lo mismo equipado se volvería súper denso". De 1 a 40 (flechas hasta
/// 24) cada clase de combate tiene en las tiendas de las ciudades principales algo mejor para
/// cada lugar al menos cada 5 niveles: entre dos mejoras hay 5 niveles o menos (la primera hasta
/// el nivel 6 y la última desde el 36), sin contar lo fabricado: quien no fabrica nunca se queda
/// sin una mejora que comprar.
#[test]
fn la_tienda_mejora_cada_5_niveles_hasta_40() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let mut mal = Vec::new();
    for clase in COMBATE {
        for r in [Ranura::Cuerpo, Ranura::Cabeza, Ranura::Escudo, Ranura::Arma, Ranura::Flechas] {
            if exenta(clase, r) {
                continue;
            }
            let hasta = if r == Ranura::Flechas { 24 } else { 40 };
            let m = mejoras(&w, &vend, clase, r, hasta);
            let niveles: Vec<u8> = m.iter().map(|x| x.0).collect();
            let mut huecos = Vec::new();
            let mut antes = 0u8;
            for &n in &niveles {
                if n - antes.max(1) > 5 {
                    huecos.push(format!("{antes}→{n}"));
                }
                antes = n;
            }
            if hasta - antes > 4 {
                huecos.push(format!("{antes}→{hasta}"));
            }
            if !huecos.is_empty() {
                let lista: Vec<String> = m.iter().map(|(n, i, v)| format!("{n}:{i}({v})")).collect();
                mal.push(format!("clase {clase} {r:?}: huecos {} | {}", huecos.join(", "), lista.join(" ")));
            }
        }
    }
    assert!(mal.is_empty(), "escalera de tienda con huecos de más de 5 niveles:\n{}", mal.join("\n"));
}

/// D-433: con lo que se compra en las ciudades y lo que se fabrica (el Sacro, desde 30), cada
/// clase de combate mejora cada lugar al menos cada 5 niveles de 1 a 50: el Sacro sigue la
/// escalera donde la tienda se termina (40) y la mejora hasta el 50. Una pieza fabricada que
/// supera a la tienda de varios niveles no deja un hueco: hace falta otra pieza fabricada a los
/// 5 niveles.
#[test]
fn con_lo_fabricado_mejora_cada_5_niveles_hasta_50() {
    let w = mundo();
    let com = comerciantes(&w);
    let mut todo = vendidos_en_ciudades(&com);
    todo.extend(fabricables(&w));
    let mut mal = Vec::new();
    for clase in COMBATE {
        for r in [Ranura::Cuerpo, Ranura::Cabeza, Ranura::Escudo, Ranura::Arma] {
            if exenta(clase, r) {
                continue;
            }
            let m = mejoras(&w, &todo, clase, r, 50);
            let mut huecos = Vec::new();
            let mut antes = 1u8;
            for &(n, _, _) in &m {
                if n - antes > 5 {
                    huecos.push(format!("{antes}→{n}"));
                }
                antes = n;
            }
            if 50 - antes > 5 {
                huecos.push(format!("{antes}→50"));
            }
            if !huecos.is_empty() {
                let lista: Vec<String> = m.iter().map(|(n, i, v)| format!("{n}:{i}({v})")).collect();
                mal.push(format!("clase {clase} {r:?}: huecos {} | {}", huecos.join(", "), lista.join(" ")));
            }
        }
    }
    assert!(mal.is_empty(), "escalera completa con huecos de más de 5 niveles:\n{}", mal.join("\n"));
}

/// D-433: el equipo nuevo de la progresión lenta (desde el objeto 1615) se compra en una ciudad
/// principal o se fabrica, con nivel mínimo; lo de tienda llega hasta el 40 y lo fabricado
/// arranca en el 30.
#[test]
fn el_equipo_de_la_progresion_lenta_se_compra_o_se_fabrica() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let fab = fabricables(&w);
    let mut mal = Vec::new();
    let mut n = 0;
    for (i, o) in objetos(&w).filter(|(i, _)| *i >= 1615) {
        if !matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA | ot::OT_FLECHAS) {
            continue;
        }
        n += 1;
        let (v, f) = (vend.contains(&i), fab.contains(&i));
        if v == f {
            mal.push(format!("{i} {}: vendido {v}, fabricado {f}", o.name));
        }
        if o.min_elv == 0 || v && o.min_elv > 40 || f && o.min_elv < 30 {
            mal.push(format!("{i} {}: nivel {} (vendido {v})", o.name, o.min_elv));
        }
    }
    assert!(n >= 90, "sólo {n} piezas nuevas");
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// D-433 (regla del dueño): el Sacro (armas y ropa que se fabrican, de nivel 30 o más) es el
/// camino del que fabrica; ningún comerciante de ningún mapa lo vende. Quedan las piezas que ya
/// se vendían antes de la regla: los Pantalones Arabicos Rojos (sastre de Banderbill), la Daga
/// de Plata (herreros) y las dos armaduras de bajos del armero de los enanos.
#[test]
fn el_sacro_no_lo_vende_ningun_npc() {
    const YA_SE_VENDIAN: [i16; 4] = [302, 559, 393, 483];
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let mut mal = Vec::new();
    for i in fabricables(&w) {
        let Ok(o) = w.obj(i) else { continue };
        let equipo = matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA);
        if equipo && o.min_elv >= 30 && vend.contains(&i) && !YA_SE_VENDIAN.contains(&i) {
            mal.push(format!("{i} {} (nivel {}) se vende", o.name, o.min_elv));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Lo de tienda nunca supera al Sacro (lo fabricado de nivel 30 o más que no se vende) que la
/// clase ya puede usar, en cabeza, escudo y arma (el cuerpo lo cubren los tests de arriba).
#[test]
fn la_tienda_nunca_supera_al_sacro_del_mismo_nivel() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let sacro: BTreeSet<i16> = fabricables(&w).into_iter().filter(|i| !vend.contains(i) && w.obj(*i).map(|o| o.min_elv >= 30).unwrap_or(false)).collect();
    let mejor_de = |set: &BTreeSet<i16>, clase: u8, r: Ranura, nivel: u8| {
        set.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| sirve(o, clase, r) && o.min_elv <= nivel).map(|o| valor(o, r)).fold(0.0f64, f64::max)
    };
    let mut mal = Vec::new();
    for clase in COMBATE {
        for r in [Ranura::Cabeza, Ranura::Escudo, Ranura::Arma] {
            for nivel in 30..=50u8 {
                let s = mejor_de(&sacro, clase, r, nivel);
                let t = mejor_de(&vend, clase, r, nivel);
                if s > 0.0 && t >= s {
                    mal.push(format!("clase {clase} {r:?} nivel {nivel}: tienda {t} >= sacro {s}"));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Pedido del dueño: "creaste algunos objetos pero no los veo en ninguna tienda". Cada objeto de
/// la tabla por clase y nivel de PLAN-EQUIPAMIENTO se vende en una ciudad principal o se fabrica
/// con una receta que el taller muestra (skill y materiales cargados); y toda receta de equipo
/// de los talleres se puede ver.
#[test]
fn todo_lo_del_plan_se_compra_o_se_fabrica() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let d = &w.data;
    let receta_visible = |i: i16| -> bool {
        let Ok(o) = w.obj(i) else { return false };
        if o.name.trim().is_empty() {
            return false;
        }
        (d.armaduras_herrero.contains(&i) || d.armas_herrero.contains(&i)) && o.sk_herreria > 0 && o.sk_herreria <= 100
            || d.obj_carpintero.contains(&i) && o.sk_carpinteria > 0 && o.sk_carpinteria <= 100
            || d.obj_sastre.contains(&i) && o.sk_sastreria > 0 && o.sk_sastreria <= 100 && (o.piel_lobo > 0 || o.piel_oso_pardo > 0 || o.piel_oso_polar > 0)
    };
    let mut mal = Vec::new();
    for &i in d.armaduras_herrero.iter().chain(&d.armas_herrero).chain(&d.obj_carpintero).chain(&d.obj_sastre) {
        let equipo = w.obj(i).map(|o| matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA | ot::OT_FLECHAS)).unwrap_or(false);
        if equipo && !receta_visible(i) {
            mal.push(format!("receta {i} no aparece en el taller"));
        }
    }
    let plan = std::fs::read_to_string(raiz().join("docs-migracion/PLAN-EQUIPAMIENTO.md")).unwrap();
    let ini = plan.find("## Tabla por clase y nivel").expect("tabla del plan");
    let fin = plan[ini..].find("### Armaduras de facción").map(|x| ini + x).unwrap_or(plan.len());
    let mut vistos = BTreeSet::new();
    for parte in plan[ini..fin].split('(').skip(1) {
        let num: String = parte.chars().take_while(|c| c.is_ascii_digit()).collect();
        if !num.is_empty() && parte[num.len()..].starts_with(", niv") {
            vistos.insert(num.parse::<i16>().unwrap());
        }
    }
    assert!(vistos.len() >= 50, "sólo {} objetos en la tabla del plan", vistos.len());
    for i in vistos {
        if !vend.contains(&i) && !receta_visible(i) {
            let n = w.obj(i).map(|o| o.name.clone()).unwrap_or_default();
            mal.push(format!("{i} {n}: no se vende en ninguna ciudad principal ni se fabrica"));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// D-434: el set Glacial (los gráficos de la prueba de PixelLab: cuerpo 510 y su versión para
/// bajos 511, arma en la mano 33, íconos 23865 y 23866, efecto 55) es contenido de verdad: la
/// armadura (alta y para bajos) se cose y la espada se forja, ninguna se vende, las dos son de
/// nivel 43 y mejoran a la tienda sin pasar al Sacro siguiente; Cometa de hielo y Lanza de hielo
/// usan el Estallido Glacial.
#[test]
fn el_set_glacial_existe_se_fabrica_y_usa_sus_graficos() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let d = &w.data;
    let buscar = |nombre: &str| -> (i16, &ObjData) {
        let v: Vec<(i16, &ObjData)> = objetos(&w).filter(|(_, o)| o.name.trim() == nombre).collect();
        assert_eq!(v.len(), 1, "{nombre}: {} objetos", v.len());
        v[0]
    };
    let (ia, alta) = buscar("Armadura de Escamas Glaciales");
    let (ib, baja) = buscar("Armadura de Escamas Glaciales (Bajos)");
    let (ie, espada) = buscar("Espada Glacial");
    assert_eq!((ia, ib, ie), (1764, 1765, 1766));
    // Gráficos.
    assert_eq!((alta.ropaje, alta.grh_index, alta.raza_enana), (510, 23865, 0));
    assert_eq!((baja.ropaje, baja.grh_index, baja.raza_enana), (511, 23865, 1));
    assert_eq!((espada.weapon_anim, espada.grh_index, espada.obj_type), (33, 23866, ot::OT_WEAPON));
    // Las listas están en cp1252: alcanza con leer los números.
    // Nadie más usa el arma 33 en la mano (la Espada de Tierra la tenía sin que existiera).
    let con_33: Vec<i16> = objetos(&w).filter(|(_, o)| o.obj_type == ot::OT_WEAPON && o.weapon_anim == 33).map(|(i, _)| i).collect();
    assert_eq!(con_33, vec![ie], "armas con Anim=33");
    let lista = |f: &str| String::from_utf8_lossy(&std::fs::read(raiz().join("cliente-editado").join(f)).unwrap()).into_owned();
    let tiene = |f: &str, n: &str| lista(f).lines().any(|l| l.trim_start().starts_with(&format!("{n}=")));
    assert!(tiene("cuerpos-nuevos.txt", "510") && tiene("cuerpos-nuevos.txt", "511"), "faltan los cuerpos 510/511");
    assert!(tiene("armas-nuevas.txt", "33") && tiene("fxs-nuevos.txt", "55"), "falta el arma 33 o el efecto 55");
    for g in ["23865", "23866"] {
        assert!(tiene("graficos-nuevos.txt", g), "falta el gráfico {g}");
    }
    // Se fabrican (con receta visible), no se venden, tienen descripción y nivel 43.
    assert!(d.obj_sastre.contains(&ia) && d.obj_sastre.contains(&ib), "la armadura no la cose el sastre");
    assert!(d.armas_herrero.contains(&ie), "la espada no la forja el herrero");
    for (i, o) in [(ia, alta), (ib, baja), (ie, espada)] {
        assert!(!vend.contains(&i), "{} se vende", o.name);
        assert_eq!(o.min_elv, 43, "{}", o.name);
        assert!(!o.texto.trim().is_empty(), "{} sin descripción", o.name);
    }
    assert!(alta.sk_sastreria > 0 && alta.sk_sastreria <= 100 && alta.piel_oso_polar > 0);
    assert!(espada.sk_herreria > 0 && espada.sk_herreria <= 100 && espada.ling_h + espada.ling_p + espada.ling_o > 0);
    // Misma defensa y clases en la versión para bajos.
    assert_eq!((alta.min_def, alta.max_def, alta.clase_prohibida_v09), (baja.min_def, baja.max_def, baja.clase_prohibida_v09));
    // La armadura: Asesino y Ladrón (altos y bajos); mejor que la tienda y que el Sacro anterior,
    // peor que lo mejor que se fabrica para el 50.
    let tienda = vendidos_en_ciudades(&com);
    let fab = fabricables(&w);
    for clase in [class::ASESINO, class::LADRON] {
        for (bajo, o) in [(false, alta), (true, baja)] {
            assert!(ropa_para(o, clase, 43, bajo), "clase {clase} bajos={bajo} no la viste");
            let t = mejor(tienda.iter().filter_map(|&i| w.obj(i).ok()).filter(|x| ropa_para(x, clase, 43, bajo)));
            let antes = mejor(fab.iter().filter(|&&i| i != ia && i != ib).filter_map(|&i| w.obj(i).ok()).filter(|x| ropa_para(x, clase, 42, bajo)));
            // El tope es el de los altos (para bajos no hay pieza de 45).
            let despues = mejor(fab.iter().filter(|&&i| i != ia && i != ib).filter_map(|&i| w.obj(i).ok()).filter(|x| ropa_para(x, clase, 50, false)));
            assert!(def(o) > t && def(o) > antes && def(o) < despues, "clase {clase} bajos={bajo}: {} vs tienda {t}, antes {antes}, 50 {despues}", def(o));
        }
    }
    for clase in [class::GUERRERO, class::PALADIN, class::MAGO, class::CLERIGO] {
        assert!(!ropa_para(alta, clase, 50, false), "clase {clase} viste la armadura glacial");
    }
    // La espada: las clases de espada; mejor que la tienda y peor que el Sacro de 45.
    for clase in [class::GUERRERO, class::GLADIADOR, class::PALADIN, class::MERCENARIO] {
        assert!(sirve(espada, clase, Ranura::Arma), "clase {clase} no usa la espada glacial");
        let mejor_arma = |set: &BTreeSet<i16>, nivel: u8| {
            set.iter().filter(|&&i| i != ie).filter_map(|&i| w.obj(i).ok()).filter(|o| sirve(o, clase, Ranura::Arma) && o.min_elv <= nivel).map(|o| valor(o, Ranura::Arma)).fold(0.0f64, f64::max)
        };
        let v = valor(espada, Ranura::Arma);
        let (t, antes, despues) = (mejor_arma(&tienda, 43), mejor_arma(&fab, 42), mejor_arma(&fab, 45));
        assert!(v > t && v > antes && v < despues, "clase {clase}: espada {v} vs tienda {t}, antes {antes}, 45 {despues}");
    }
    for clase in [class::ASESINO, class::LADRON] {
        assert!(espada.clase_prohibida_v09.iter().all(|&c| c != clase), "clase {clase} no puede usar la espada");
    }
    for clase in [class::MAGO, class::CLERIGO, class::CAZADOR, class::NIGROMANTE] {
        assert!(espada.clase_prohibida_v09.contains(&clase), "clase {clase} puede usar la espada");
    }
    // El efecto: Cometa de hielo y Lanza de hielo.
    for nombre in ["Cometa de hielo", "Lanza de hielo"] {
        let sp = d.spells.spells.iter().find(|s| s.nombre.trim() == nombre).unwrap_or_else(|| panic!("falta {nombre}"));
        assert_eq!(sp.fx_grh, 55, "{nombre}");
    }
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

/// D-433: imprime, para cada clase de combate y lugar, los niveles en los que hay una mejora
/// (tienda hasta 40 / tienda + fabricado hasta 50). Sirve para el plan de progresión lenta.
#[test]
#[ignore]
fn imprimir_escaleras() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en_ciudades(&com);
    let mut todo = vend.clone();
    todo.extend(fabricables(&w));
    for clase in COMBATE {
        for r in [Ranura::Cuerpo, Ranura::Cabeza, Ranura::Escudo, Ranura::Arma, Ranura::Flechas] {
            if exenta(clase, r) {
                continue;
            }
            let t: Vec<String> = mejoras(&w, &vend, clase, r, 40).iter().map(|x| x.0.to_string()).collect();
            let f: Vec<String> = mejoras(&w, &todo, clase, r, 50).iter().filter(|x| x.0 > 40 || !vend.contains(&x.1)).map(|x| x.0.to_string()).collect();
            println!("ESC\t{clase}\t{r:?}\t{}\t{}", t.join(" "), f.join(" "));
        }
    }
}
