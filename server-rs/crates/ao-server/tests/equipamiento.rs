//! Paso 2.5 de `docs-migracion/PLAN-COMBATE.md`: equipamiento por clase y nivel
//! (`docs-migracion/PLAN-EQUIPAMIENTO.md`, D-370).
//!
//! - Ninguna ropa sin nivel mínimo supera el tope del tramo 1–9 (trajes y vestidos: def. ≤ 6;
//!   Armadura de Cuero y Túnica de Aprendiz: ≤ 10).
//! - Cada clase tiene una armadura (o túnica) que se compra en cada ciudad principal en cada
//!   tramo de niveles, para altos y (desde nivel 10) para bajos.
//! - Desde nivel 30 lo fabricado supera a lo de tienda y a nivel 50 lo mejor es fabricado.
//! - Las versiones para bajos tienen la misma defensa, nivel y clases que las altas, y en cada nivel lo
//!   mejor que consiguen unos y otros defiende igual (D-568).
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
    // El equipo de nivel 1: Armadura de Cuero (y Mujer, Bajos) y Túnica de Aprendiz (y Bajos, D-562).
    const EQUIPO_NIVEL_1: [i16; 5] = [30, 529, 1004, 238, 2038];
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
            let igual = (o.min_def, o.max_def, o.resistencia_magica, o.no_se_cae) == (a.min_def, a.max_def, a.resistencia_magica, a.no_se_cae)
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

/// D-568 (P-212): a nivel 40 los altos compraban la Armadura de Placas Roja (37/42) y los bajos, que no la
/// tenían, se quedaban con la de nivel 38 (36/41). Pasaba lo mismo en otros ocho escalones de la tienda y
/// en dos de la herrería.
#[test]
fn altos_y_bajos_defienden_igual_en_cada_nivel() {
    let w = mundo();
    let com = comerciantes(&w);
    let tienda = vendidos_en_ciudades(&com);
    let todo: BTreeSet<i16> = tienda.union(&fabricables(&w)).copied().collect();
    let mut mal = Vec::new();
    for (de_donde, cuales) in [("tienda", &tienda), ("tienda y oficios", &todo)] {
        for clase in 1..=18u8 {
            for nivel in 1..=50u8 {
                let lo_mejor = |bajo| {
                    let puede = cuales.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| ropa_para(o, clase, nivel, bajo));
                    puede.max_by_key(|o| (def(o), o.min_def, o.resistencia_magica)).map(|o| (o.min_def, o.max_def, o.resistencia_magica))
                };
                let (alto, bajo) = (lo_mejor(false), lo_mejor(true));
                if alto != bajo {
                    mal.push(format!("{de_donde}, clase {clase} nivel {nivel}: altos {alto:?}, bajos {bajo:?}"));
                }
            }
        }
    }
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

/// Del 483 en adelante los cuerpos son de `cliente-editado/`; los de antes, del juego original.
const PRIMER_CUERPO_PROPIO: i16 = 483;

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
            // D-440: las armas cazadoras (`MataFamilia=`) son una herramienta para su familia
            // de criaturas, no un escalón: contra lo demás pegan menos que las de su nivel.
            o.mata_familia == 0 && match tipo_arma(clase) {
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

/// `o` es un escalón de la progresión de la clase en ese lugar: lo puede usar y sirve con su arma.
/// D-464: el Cazador pelea con arco (dos manos), así que su escudo es para dos manos (puede usar
/// los demás, pero no con el arco).
fn escalon(o: &ObjData, clase: u8, r: Ranura) -> bool {
    sirve(o, clase, r) && !(matches!(r, Ranura::Escudo) && clase == class::CAZADOR && o.dos_manos == 0)
}

/// Lo que se vende en alguna de las ciudades principales.
fn vendidos_en_ciudades(com: &Comerciantes) -> BTreeSet<i16> {
    CIUDADES.iter().flat_map(|&(m, _)| vendidos_en(com, Some(m))).collect()
}

/// Niveles (1..=hasta) en los que la tienda suma algo mejor que lo anterior para esa clase y lugar.
fn mejoras(w: &World, vend: &BTreeSet<i16>, clase: u8, r: Ranura, hasta: u8) -> Vec<(u8, i16, f64)> {
    let objs: Vec<(i16, &ObjData)> = vend.iter().filter_map(|&i| w.obj(i).ok().map(|o| (i, o))).filter(|(_, o)| escalon(o, clase, r)).collect();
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

/// Lugares que la clase no usa por diseño: el Mago no lleva escudo.
fn exenta(clase: u8, r: Ranura) -> bool {
    match r {
        // D-440: el Ladrón usa los gorros y Bardo, Druida y Ladrón los escudos livianos de
        // madera (1909-1918); el Mago sigue sin escudo.
        Ranura::Cabeza => false,
        Ranura::Escudo => clase == class::MAGO,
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

/// D-464 (P-99): todos los arcos y ballestas son de dos manos, y los escudos para dos manos
/// defienden "mucho menos" que los comunes: desde el nivel 9, el mejor de cada nivel no pasa del
/// 75 % de la defensa del mejor escudo común.
#[test]
fn escudos_para_dos_manos_defienden_mucho_menos() {
    let w = mundo();
    let mut dos = Vec::new();
    let mut una = Vec::new();
    for i in 1..=w.data.objs.num() {
        let o = w.obj(i).unwrap();
        if o.obj_type == ot::OT_WEAPON && o.proyectil == 1 && o.municion == 1 {
            assert_eq!(o.dos_manos, 1, "{i} {}", o.name);
        }
        if o.obj_type == ot::OT_ARMADURA && o.sub_tipo == 2 && o.max_def > 0 && !faccion(o) {
            let v = (o.min_elv, valor(o, Ranura::Escudo));
            if o.dos_manos == 1 { dos.push(v) } else { una.push(v) }
        }
    }
    let mejor = |l: &[(u8, f64)], n: u8| l.iter().filter(|x| x.0 <= n).map(|x| x.1).fold(0.0, f64::max);
    for n in 9..=50 {
        let (d, u) = (mejor(&dos, n), mejor(&una, n));
        assert!(d > 0.0 && d <= u * 0.75, "nivel {n}: dos manos {d}, una mano {u}");
    }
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
        // Lo de facción (D-465) se gana con el rango.
        if !matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA | ot::OT_FLECHAS) || faccion(o) {
            continue;
        }
        n += 1;
        let (v, f) = (vend.contains(&i), fab.contains(&i));
        // D-440: las armas cazadoras nuevas se ganan en una misión (trofeos de su familia).
        if !v && !f && o.mata_familia > 0 && premios_de_misiones(&w).contains(&i) {
            continue;
        }
        // D-644, D-664: las del Cofre de Reliquias y las del Cofre de la Legión salen sólo de ahí.
        let legion = w.data.cofre_legion.as_ref().is_some_and(|c| c.armas.contains(&i) || c.legendarias.contains(&i));
        if legion || objetos(&w).any(|(_, c)| c.reliquias.contains(&i)) {
            if v || f || o.min_elv < 30 {
                mal.push(format!("{i} {}: reliquia de nivel {}, vendida {v}, fabricada {f}", o.name, o.min_elv));
            }
            continue;
        }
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

/// Objetos que dan las misiones de `Quests.dat`.
fn premios_de_misiones(w: &World) -> BTreeSet<i16> {
    w.data.quests.quests.iter().flat_map(|q| q.premio_objs.iter().map(|x| x.0)).collect()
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
        set.iter().filter_map(|&i| w.obj(i).ok()).filter(|o| escalon(o, clase, r) && o.min_elv <= nivel).map(|o| valor(o, r)).fold(0.0f64, f64::max)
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

/// D-437: el resto del Set Glacial (pedido del dueño: "un solo objeto no es un set"): placas
/// (cuerpos 512/513), túnica (514/515), yelmo (casco 44), gorro (casco 45), escudo (escudo 33),
/// báculo (arma 34) y arco (arma 35), con sus íconos de PixelLab. Todo existe con sus gráficos
/// registrados en `cliente-editado/`, se fabrica en su taller y no se vende, es de nivel 43, las
/// versiones para bajos son gemelas de las altas y cada pieza mejora a la tienda y al Sacro
/// anterior de cada clase que la usa sin llegar al Sacro siguiente. El Gorro de Hechicería
/// (Adepto/Avanzado/Experto) deja el ícono 1231 (un cuadrado azul) por el 24090.
#[test]
fn el_set_glacial_completo_existe_se_fabrica_y_usa_sus_graficos() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let tienda = vendidos_en_ciudades(&com);
    let fab = fabricables(&w);
    let d = &w.data;
    let buscar = |nombre: &str| -> (i16, &ObjData) {
        let v: Vec<(i16, &ObjData)> = objetos(&w).filter(|(_, o)| o.name.trim() == nombre).collect();
        assert_eq!(v.len(), 1, "{nombre}: {} objetos", v.len());
        v[0]
    };
    let set: Vec<(i16, &ObjData)> = [
        "Armadura de Placas Glaciales",
        "Armadura de Placas Glaciales (Bajos)",
        "Túnica Glacial",
        "Túnica Glacial (Bajos)",
        "Yelmo Glacial",
        "Gorro Glacial",
        "Escudo Glacial",
        "Báculo Glacial (DM +11)",
        "Arco Glacial",
    ]
    .iter()
    .map(|n| buscar(n))
    .collect();
    let ids: Vec<i16> = set.iter().map(|x| x.0).collect();
    assert_eq!(ids, (1767..=1775).collect::<Vec<i16>>());
    let o = |i: i16| set[(i - 1767) as usize].1;
    let glacial = |i: i16| (1764..=1775).contains(&i);

    // Gráficos: cuerpo / casco / escudo / arma e ícono, registrados en las listas del parche.
    let lista = |f: &str| String::from_utf8_lossy(&std::fs::read(raiz().join("cliente-editado").join(f)).unwrap_or_default()).into_owned();
    let tiene = |f: &str, n: i32| lista(f).lines().any(|l| l.trim_start().starts_with(&format!("{n}=")));
    // Las de los bajos son las mismas de los altos (D-599).
    for (i, ropaje, enano) in [(1767, 512, 0), (1768, 587, 1), (1769, 514, 0), (1770, 588, 1)] {
        assert_eq!((o(i).ropaje, o(i).raza_enana), (ropaje, enano), "{}", o(i).name);
        assert!(tiene("cuerpos-nuevos.txt", ropaje as i32), "falta el cuerpo {ropaje}");
    }
    assert_eq!((o(1771).casco_anim, o(1772).casco_anim), (44, 45));
    assert!(tiene("cascos-nuevos.txt", 44) && tiene("cascos-nuevos.txt", 45), "faltan los cascos 44/45");
    assert_eq!(o(1773).shield_anim, 33);
    assert!(tiene("escudos-nuevos.txt", 33), "falta el escudo 33");
    assert_eq!((o(1774).weapon_anim, o(1775).weapon_anim), (34, 35));
    assert!(tiene("armas-nuevas.txt", 34) && tiene("armas-nuevas.txt", 35), "faltan las armas 34/35");
    for (i, g) in [(1767, 24083), (1768, 24083), (1769, 24084), (1770, 24084), (1771, 24085), (1772, 24086), (1773, 24087), (1774, 24088), (1775, 24089)] {
        assert_eq!(o(i).grh_index as i32, g, "{}", o(i).name);
        assert!(tiene("graficos-nuevos.txt", g), "falta el ícono {g}");
    }
    // Nadie más usa esos gráficos en el cuerpo, la cabeza o la mano.
    for (i, x) in objetos(&w).filter(|(i, _)| !glacial(*i)) {
        let cuerpo = x.obj_type == ot::OT_ARMADURA && x.sub_tipo == 0 && (512..=515).contains(&x.ropaje);
        let casco = x.obj_type == ot::OT_ARMADURA && x.sub_tipo == 1 && (44..=45).contains(&x.casco_anim);
        let escudo = x.obj_type == ot::OT_ARMADURA && x.sub_tipo == 2 && x.shield_anim == 33;
        let arma = x.obj_type == ot::OT_WEAPON && (34..=35).contains(&x.weapon_anim);
        assert!(!(cuerpo || casco || escudo || arma), "{i} {} usa un gráfico del set Glacial", x.name);
    }
    // El Gorro de Hechicería ya no es el cuadrado azul 1231 (la auditoría de íconos puede darle
    // a cada rango del gorro un ícono propio; el del Adepto sigue siendo el 24090).
    assert_eq!(w.obj(1240).unwrap().grh_index, 24090);
    for i in [1606, 1655] {
        assert_ne!(w.obj(i).unwrap().grh_index, 1231, "{i}");
    }
    assert!(tiene("graficos-nuevos.txt", 24090));

    // Se fabrican en su taller (con receta visible), no se venden, nivel 43 y descripción.
    for i in [1767, 1768, 1771, 1773] {
        assert!(d.armaduras_herrero.contains(&i) && o(i).sk_herreria > 0 && o(i).sk_herreria <= 100, "{}", o(i).name);
    }
    assert!(d.armas_herrero.contains(&1774) && o(1774).sk_herreria > 0 && o(1774).ling_h > 0);
    for i in [1769, 1770, 1772] {
        assert!(d.obj_sastre.contains(&i) && o(i).sk_sastreria > 0 && o(i).piel_oso_polar > 0, "{}", o(i).name);
    }
    assert!(d.obj_carpintero.contains(&1775) && o(1775).sk_carpinteria > 0 && o(1775).madera > 0);
    for &(i, x) in &set {
        assert!(!vend.contains(&i), "{} se vende", x.name);
        assert_eq!(x.min_elv, 43, "{}", x.name);
        assert!(!x.texto.trim().is_empty(), "{} sin descripción", x.name);
    }
    // Las versiones para bajos son gemelas: misma defensa, receta, clases e ícono.
    for (alta, baja) in [(1767, 1768), (1769, 1770)] {
        let (a, b) = (o(alta), o(baja));
        assert_eq!((a.min_def, a.max_def, a.grh_index, &a.clase_prohibida_v09), (b.min_def, b.max_def, b.grh_index, &b.clase_prohibida_v09));
        assert_eq!((a.ling_h, a.ling_p, a.ling_o, a.piel_lobo, a.piel_oso_pardo, a.piel_oso_polar), (b.ling_h, b.ling_p, b.ling_o, b.piel_lobo, b.piel_oso_pardo, b.piel_oso_polar));
    }

    // Lo mejor de un conjunto para la clase en un lugar a un nivel (sin el set Glacial). El
    // cuerpo distingue altos y bajos.
    let mejor_de = |conj: &BTreeSet<i16>, clase: u8, r: Ranura, nivel: u8, bajo: bool| -> f64 {
        conj.iter()
            .filter(|&&i| !glacial(i))
            .filter_map(|&i| w.obj(i).ok())
            .filter(|x| match r {
                Ranura::Cuerpo => ropa_para(x, clase, nivel, bajo),
                _ => sirve(x, clase, r) && x.min_elv <= nivel,
            })
            .map(|x| valor(x, r))
            .fold(0.0f64, f64::max)
    };
    // El Sacro siguiente: la primera mejora fabricada después del 43.
    let siguiente = |clase: u8, r: Ranura, bajo: bool| -> f64 {
        let antes = mejor_de(&fab, clase, r, 43, bajo);
        (44..=50u8).map(|n| mejor_de(&fab, clase, r, n, bajo)).find(|&v| v > antes).unwrap_or(f64::MAX)
    };
    let pieza = |i: i16, r: Ranura, clases: &[u8], bajo: bool| {
        let x = o(i);
        for &clase in clases {
            let usa = match r {
                Ranura::Cuerpo => ropa_para(x, clase, 43, bajo),
                _ => sirve(x, clase, r),
            };
            assert!(usa, "clase {clase} no usa {}", x.name);
            let v = valor(x, r);
            let (t, antes, despues) = (mejor_de(&tienda, clase, r, 43, bajo), mejor_de(&fab, clase, r, 42, bajo), siguiente(clase, r, bajo));
            assert!(v > t && v > antes && v < despues, "clase {clase} {}: {v} vs tienda {t}, Sacro anterior {antes}, siguiente {despues}", x.name);
        }
    };
    let pesadas = [class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CAZADOR];
    pieza(1767, Ranura::Cuerpo, &pesadas, false);
    pieza(1768, Ranura::Cuerpo, &pesadas, true);
    pieza(1769, Ranura::Cuerpo, &[class::MAGO, class::NIGROMANTE, class::BARDO], false);
    pieza(1770, Ranura::Cuerpo, &[class::MAGO, class::NIGROMANTE, class::BARDO], true);
    let con_casco = [class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CAZADOR, class::CLERIGO];
    pieza(1771, Ranura::Cabeza, &con_casco, false);
    pieza(1772, Ranura::Cabeza, &[class::MAGO, class::DRUIDA, class::BARDO], false);
    // El gorro es para las clases de gorro (el Clérigo también lo puede usar, aunque su mejora
    // al 43 es el yelmo) y no para las de casco.
    assert!(sirve(o(1772), class::CLERIGO, Ranura::Cabeza), "el clérigo no usa el gorro glacial");
    for clase in [class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CAZADOR, class::ASESINO, class::LADRON] {
        assert!(!sirve(o(1772), clase, Ranura::Cabeza), "clase {clase} usa el gorro glacial");
    }
    pieza(1773, Ranura::Escudo, &con_casco, false);
    pieza(1774, Ranura::Arma, &[class::MAGO, class::DRUIDA, class::NIGROMANTE], false);
    pieza(1775, Ranura::Arma, &[class::CAZADOR], false);
    // Quien la puede vestir sin que sea su mejora (Druida y Clérigo con la túnica) tampoco pasa
    // al Sacro siguiente.
    for clase in [class::DRUIDA, class::CLERIGO] {
        assert!(def(o(1769)) as f64 / 2.0 < siguiente(clase, Ranura::Cuerpo, false), "clase {clase}");
    }
    // Y las clases que no corresponden no las usan.
    for clase in [class::CLERIGO, class::MAGO, class::ASESINO, class::LADRON] {
        assert!(!ropa_para(o(1767), clase, 50, false), "clase {clase} viste las placas glaciales");
    }
    for clase in [class::GUERRERO, class::PALADIN, class::ASESINO] {
        assert!(!ropa_para(o(1769), clase, 50, false), "clase {clase} viste la túnica glacial");
    }
    for clase in [class::ASESINO, class::LADRON, class::MAGO] {
        assert!(!sirve(o(1771), clase, Ranura::Cabeza) && !sirve(o(1773), clase, Ranura::Escudo), "clase {clase}");
    }
    for clase in [class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CLERIGO] {
        assert!(o(1775).clase_prohibida_v09.contains(&clase), "clase {clase} puede usar el arco glacial");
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

/// Para diseñar un set temático: a cada nivel, por clase y lugar (y bajos), lo mejor de la
/// tienda y de lo fabricado hasta el nivel anterior, y la próxima mejora fabricada.
#[test]
#[ignore]
fn imprimir_cotas_de_los_sets() {
    let w = mundo();
    let com = comerciantes(&w);
    let tienda = vendidos_en_ciudades(&com);
    let fab = fabricables(&w);
    let mejor_de = |conj: &BTreeSet<i16>, clase: u8, r: Ranura, nivel: u8, bajo: bool| -> f64 {
        conj.iter()
            .filter_map(|&i| w.obj(i).ok())
            .filter(|x| match r {
                Ranura::Cuerpo => ropa_para(x, clase, nivel, bajo),
                _ => sirve(x, clase, r) && x.min_elv <= nivel,
            })
            .map(|x| valor(x, r))
            .fold(0.0f64, f64::max)
    };
    let niveles: Vec<u8> = std::env::var("NIVELES").unwrap_or_else(|_| "32 37 48".into()).split_whitespace().map(|n| n.parse().unwrap()).collect();
    for &nivel in &niveles {
        for clase in COMBATE {
            for (r, bajo) in [(Ranura::Cuerpo, false), (Ranura::Cuerpo, true), (Ranura::Cabeza, false), (Ranura::Escudo, false), (Ranura::Arma, false)] {
                let antes = mejor_de(&tienda, clase, r, nivel, bajo).max(mejor_de(&fab, clase, r, nivel, bajo));
                let base = antes;
                let sig = (nivel + 1..=50u8).map(|n| (n, mejor_de(&fab, clase, r, n, bajo))).find(|&(_, v)| v > base);
                println!("COTA\t{nivel}\t{clase}\t{r:?}\t{bajo}\t{antes}\t{}", sig.map_or("-".into(), |(n, v)| format!("{v}@{n}")));
            }
        }
    }
}

/// Una pieza de un set temático: objeto, lugar, clases para las que es una mejora y si es la
/// versión para bajos (su gemela alta es el objeto anterior).
type PiezaSet = (i16, Ranura, &'static [u8], bool);

const PESADAS: &[u8] = &[class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CAZADOR];
const CON_TUNICA: &[u8] = &[class::MAGO, class::NIGROMANTE, class::BARDO];
const LIGERAS: &[u8] = &[class::ASESINO, class::LADRON];
const CON_CASCO: &[u8] = &[class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CAZADOR, class::CLERIGO];
const CON_GORRO: &[u8] = &[class::MAGO, class::DRUIDA, class::BARDO];
const CON_ESPADA: &[u8] = &[class::GUERRERO, class::PALADIN, class::GLADIADOR, class::MERCENARIO, class::CLERIGO];
const CON_BACULO: &[u8] = &[class::MAGO, class::DRUIDA, class::NIGROMANTE];
const CON_DAGA: &[u8] = &[class::ASESINO, class::LADRON, class::BARDO];
const CON_ARCO: &[u8] = &[class::CAZADOR];
const CON_CORAZA: &[u8] = &[class::CLERIGO, class::NIGROMANTE];
const CON_GORRO_ASTRAL: &[u8] = &[class::MAGO, class::DRUIDA, class::BARDO, class::LADRON];
const CON_RODELA: &[u8] = &[class::BARDO, class::DRUIDA, class::LADRON];

/// D-442: los sets temáticos que siguieron al Glacial (pedido del dueño: "no fabriques solo el
/// set glacial, hacé varios"): nombre, nivel de cada pieza y piezas.
const SETS_TEMATICOS: &[(&str, &[(u8, PiezaSet)])] = &[(
    "Silvestre",
    &[
        (31, (1776, Ranura::Cuerpo, PESADAS, false)),
        (31, (1777, Ranura::Cuerpo, PESADAS, true)),
        (31, (1778, Ranura::Cuerpo, CON_TUNICA, false)),
        (31, (1779, Ranura::Cuerpo, CON_TUNICA, true)),
        (31, (1780, Ranura::Cuerpo, LIGERAS, false)),
        (31, (1781, Ranura::Cuerpo, LIGERAS, true)),
        (31, (1782, Ranura::Cabeza, CON_CASCO, false)),
        (31, (1783, Ranura::Cabeza, CON_GORRO, false)),
        (31, (1784, Ranura::Escudo, CON_CASCO, false)),
        (31, (1785, Ranura::Arma, CON_ESPADA, false)),
        (31, (1786, Ranura::Arma, CON_BACULO, false)),
        (31, (1787, Ranura::Arma, CON_ARCO, false)),
    ],
), (
    "Volcánico",
    &[
        (38, (1788, Ranura::Cuerpo, PESADAS, false)),
        (38, (1789, Ranura::Cuerpo, PESADAS, true)),
        (38, (1790, Ranura::Cuerpo, CON_TUNICA, false)),
        (38, (1791, Ranura::Cuerpo, CON_TUNICA, true)),
        (38, (1792, Ranura::Cuerpo, LIGERAS, false)),
        (38, (1793, Ranura::Cuerpo, LIGERAS, true)),
        (38, (1794, Ranura::Cabeza, CON_CASCO, false)),
        (38, (1795, Ranura::Cabeza, CON_GORRO, false)),
        (38, (1796, Ranura::Escudo, CON_CASCO, false)),
        (38, (1797, Ranura::Arma, CON_BACULO, false)),
        (36, (1798, Ranura::Arma, CON_ARCO, false)),
    ]), (
    "Celestial",
    &[
        (40, (1799, Ranura::Cuerpo, PESADAS, false)),
        (40, (1800, Ranura::Cuerpo, PESADAS, true)),
        (41, (1801, Ranura::Cuerpo, CON_TUNICA, false)),
        (41, (1802, Ranura::Cuerpo, CON_TUNICA, true)),
        (41, (1803, Ranura::Cuerpo, LIGERAS, false)),
        (41, (1804, Ranura::Cuerpo, LIGERAS, true)),
        (42, (1805, Ranura::Cabeza, CON_CASCO, false)),
        (41, (1806, Ranura::Cabeza, CON_GORRO, false)),
        (41, (1807, Ranura::Escudo, CON_CASCO, false)),
        (41, (1808, Ranura::Arma, CON_ESPADA, false)),
        (41, (1809, Ranura::Arma, CON_BACULO, false)),
        (41, (1810, Ranura::Arma, CON_ARCO, false)),
        (41, (1811, Ranura::Arma, CON_DAGA, false)),
    ],
), (
    "Abisal",
    &[
        (46, (1812, Ranura::Cuerpo, PESADAS, false)),
        (46, (1813, Ranura::Cuerpo, PESADAS, true)),
        (46, (1814, Ranura::Cuerpo, LIGERAS, false)),
        (46, (1815, Ranura::Cuerpo, LIGERAS, true)),
        (46, (1816, Ranura::Cabeza, CON_CASCO, false)),
        (46, (1817, Ranura::Cabeza, CON_GORRO, false)),
        (46, (1818, Ranura::Arma, CON_ESPADA, false)),
        (46, (1819, Ranura::Arma, CON_BACULO, false)),
        (46, (1820, Ranura::Arma, CON_ARCO, false)),
        (46, (1821, Ranura::Arma, CON_DAGA, false)),
    ],
), (
    // D-500 (P-106): lo que le faltaba al nivel 50 de cada clase.
    "Astral",
    &[
        (50, (1980, Ranura::Cuerpo, CON_DAGA, false)),
        (50, (1981, Ranura::Cuerpo, CON_DAGA, true)),
        (50, (1982, Ranura::Cuerpo, CON_CORAZA, false)),
        (50, (1983, Ranura::Cuerpo, CON_CORAZA, true)),
        (50, (1984, Ranura::Cabeza, CON_GORRO_ASTRAL, false)),
        (50, (1985, Ranura::Cabeza, &[class::NIGROMANTE], false)),
        (50, (1986, Ranura::Escudo, &[class::NIGROMANTE], false)),
        (50, (1987, Ranura::Escudo, CON_RODELA, false)),
        (50, (1988, Ranura::Arma, CON_ESPADA, false)),
        (50, (1989, Ranura::Arma, CON_BACULO, false)),
        (50, (1990, Ranura::Arma, CON_ARCO, false)),
        (50, (1991, Ranura::Arma, CON_DAGA, false)),
    ],
)];

/// D-442: cada pieza de cada set temático existe con un nombre único y su ícono propio (que no
/// usa ningún otro objeto), con su cuerpo / casco / escudo / arma registrados en
/// `cliente-editado/` y de nadie más; se fabrica en su taller, no se vende, tiene descripción y el
/// nivel del set; las versiones para bajos son gemelas de las altas; y para cada clase que la usa
/// es mejor que la tienda y que todo lo fabricado hasta su nivel, sin llegar a la próxima mejora
/// fabricada.
#[test]
fn los_sets_tematicos_existen_se_fabrican_y_mejoran_la_escalera() {
    let w = mundo();
    let com = comerciantes(&w);
    let vend = vendidos_en(&com, None);
    let tienda = vendidos_en_ciudades(&com);
    let fab = fabricables(&w);
    let d = &w.data;
    let lista = |f: &str| String::from_utf8_lossy(&std::fs::read(raiz().join("cliente-editado").join(f)).unwrap_or_default()).into_owned();
    let tiene = |f: &str, n: i32| lista(f).lines().any(|l| l.trim_start().starts_with(&format!("{n}=")));
    let o = |i: i16| w.obj(i).unwrap();
    let mut mal = Vec::new();
    for &(set, piezas) in SETS_TEMATICOS {
        for &(nivel, (i, r, clases, bajo)) in piezas {
            let x = o(i);
            let n = x.name.trim();
            let raiz_set: String = set.to_lowercase().chars().take(6).collect();
            if !n.to_lowercase().contains(&raiz_set) {
                mal.push(format!("{i} {n}: no lleva el nombre del set {set}"));
            }
            if objetos(&w).filter(|(_, y)| y.name.trim() == n).count() != 1 {
                mal.push(format!("{i} {n}: nombre repetido"));
            }
            // Gráficos.
            if !tiene("graficos-nuevos.txt", x.grh_index as i32) {
                mal.push(format!("{n}: ícono {} sin registrar", x.grh_index));
            }
            let gemela = if bajo { Some(i - 1) } else if piezas.iter().any(|p| p.1 .0 == i + 1 && p.1 .3) { Some(i + 1) } else { None };
            for (j, y) in objetos(&w) {
                if j == i || Some(j) == gemela {
                    continue;
                }
                if y.grh_index == x.grh_index {
                    mal.push(format!("{n}: su ícono {} también lo usa {j} {}", x.grh_index, y.name));
                }
                let mismo = match r {
                    Ranura::Cuerpo => y.obj_type == ot::OT_ARMADURA && y.sub_tipo == 0 && y.ropaje == x.ropaje,
                    Ranura::Cabeza => y.obj_type == ot::OT_ARMADURA && y.sub_tipo == 1 && y.casco_anim == x.casco_anim,
                    Ranura::Escudo => y.obj_type == ot::OT_ARMADURA && y.sub_tipo == 2 && y.shield_anim == x.shield_anim,
                    _ => y.obj_type == ot::OT_WEAPON && y.weapon_anim == x.weapon_anim,
                };
                if mismo {
                    mal.push(format!("{n}: {j} {} usa el mismo gráfico puesto", y.name));
                }
            }
            let (f, num) = match r {
                Ranura::Cuerpo => ("cuerpos-nuevos.txt", x.ropaje),
                Ranura::Cabeza => ("cascos-nuevos.txt", x.casco_anim),
                Ranura::Escudo => ("escudos-nuevos.txt", x.shield_anim),
                _ => ("armas-nuevas.txt", x.weapon_anim),
            };
            // Desde D-599 una ropa puede llevar un cuerpo del juego original que no usaba nadie.
            let del_original = r == Ranura::Cuerpo && num < PRIMER_CUERPO_PROPIO;
            if num <= 0 || !(del_original || tiene(f, num as i32)) {
                mal.push(format!("{n}: {num} no está en {f}"));
            }
            // Fabricado, no vendido, nivel y descripción.
            let receta = if x.sk_sastreria > 0 {
                d.obj_sastre.contains(&i) && (x.piel_lobo > 0 || x.piel_oso_pardo > 0)
            } else if x.sk_carpinteria > 0 {
                d.obj_carpintero.contains(&i) && x.madera > 0
            } else if x.obj_type == ot::OT_WEAPON {
                d.armas_herrero.contains(&i) && x.sk_herreria > 0 && x.ling_h > 0
            } else {
                d.armaduras_herrero.contains(&i) && x.sk_herreria > 0 && x.ling_h > 0
            };
            if !receta || vend.contains(&i) || x.min_elv != nivel || x.texto.trim().is_empty() {
                mal.push(format!("{n}: receta {receta}, vendido {}, nivel {}, texto {:?}", vend.contains(&i), x.min_elv, x.texto.trim()));
            }
            if bajo {
                let a = o(i - 1);
                if (a.min_def, a.max_def, a.grh_index, &a.clase_prohibida_v09, a.min_elv) != (x.min_def, x.max_def, x.grh_index, &x.clase_prohibida_v09, x.min_elv)
                    || (a.ling_h, a.ling_p, a.ling_o, a.piel_lobo, a.piel_oso_pardo, a.piel_oso_polar) != (x.ling_h, x.ling_p, x.ling_o, x.piel_lobo, x.piel_oso_pardo, x.piel_oso_polar)
                    || x.raza_enana != 1
                    || a.raza_enana != 0
                {
                    mal.push(format!("{n}: no es gemela de {}", a.name));
                }
            }
            // La escalera, por clase (lo fabricado de los otros sets cuenta como cualquier Sacro).
            let mejor_de = |conj: &BTreeSet<i16>, clase: u8, nv: u8| -> f64 {
                conj.iter()
                    .filter(|&&j| j != i && Some(j) != gemela)
                    .filter_map(|&j| w.obj(j).ok())
                    .filter(|y| match r {
                        Ranura::Cuerpo => ropa_para(y, clase, nv, bajo),
                        _ => sirve(y, clase, r) && y.min_elv <= nv,
                    })
                    .map(|y| valor(y, r))
                    .fold(0.0f64, f64::max)
            };
            for &clase in clases {
                let usa = match r {
                    Ranura::Cuerpo => ropa_para(x, clase, nivel, bajo),
                    _ => sirve(x, clase, r),
                };
                if !usa {
                    mal.push(format!("{n}: la clase {clase} no lo usa"));
                    continue;
                }
                let v = valor(x, r);
                let antes = mejor_de(&tienda, clase, nivel).max(mejor_de(&fab, clase, nivel));
                let despues = (nivel + 1..=50u8).map(|nv| mejor_de(&fab, clase, nv)).find(|&u| u > antes).unwrap_or(f64::MAX);
                if !(v > antes && v < despues) {
                    mal.push(format!("{n} clase {clase}: {v} fuera de ({antes}, {despues})"));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Todo lo que se consigue: lo que vende algún NPC parado en un mapa, lo que se fabrica y los
/// premios de las misiones.
fn obtenibles(w: &World) -> BTreeSet<i16> {
    let com = comerciantes(w);
    let mut s = vendidos_en(&com, None);
    s.extend(fabricables(w));
    s.extend(premios_de_misiones(w));
    s
}

/// Lo que dejan caer los NPCs que no comercian y están en el mundo (`ObjN=` de NPCs.dat).
fn caidas(w: &World) -> BTreeMap<i16, BTreeSet<i16>> {
    let mut m: BTreeMap<i16, BTreeSet<i16>> = BTreeMap::new();
    for i in 1..=w.last_npc {
        let n = &w.npcs[i as usize];
        if n.flags.npc_active && n.comercia != 1 {
            for o in n.invent.object.iter().filter(|o| o.obj_index > 0) {
                m.entry(o.obj_index).or_default().insert(n.numero);
            }
        }
    }
    m
}

fn es_trabajador(clase: u8) -> bool {
    matches!(clase, class::PESCADOR | class::HERRERO | class::LENADOR | class::MINERO | class::CARPINTERO | class::SASTRE)
}

/// P-45 (D-440), pedido del dueño: "el guerrero después de nivel 42/43 no tiene arma, no tiene
/// que pasar con ninguno eso, revisá todos los casos". Para cada clase (las 18, también las
/// trabajadoras) y cada lugar —cuerpo (alto y para bajos), cabeza, escudo y arma— hay algo que
/// se compra, se fabrica o se gana en una misión que mejora lo anterior cada 5 niveles o menos,
/// desde el nivel 1 hasta el máximo (`STAT_MAXELV`). Las armas cazadoras no cuentan (son para
/// una familia de criaturas). Fuera por diseño: el escudo del Mago y, en las trabajadoras, la
/// cabeza y el arma (el VB6 les prohíbe cascos y armas de guerra; su arma es la herramienta).
#[test]
fn ninguna_clase_se_queda_sin_equipo_hasta_el_nivel_maximo() {
    let w = mundo();
    let todo = obtenibles(&w);
    let max = ao_game::consts::STAT_MAXELV;
    let mut mal = Vec::new();
    for clase in 1..=NUMCLASES {
        for (lugar, r, bajo) in [
            ("cuerpo", Ranura::Cuerpo, false),
            ("cuerpo (bajos)", Ranura::Cuerpo, true),
            ("cabeza", Ranura::Cabeza, false),
            ("escudo", Ranura::Escudo, false),
            ("arma", Ranura::Arma, false),
        ] {
            if exenta(clase, r) || es_trabajador(clase) && matches!(r, Ranura::Cabeza | Ranura::Arma) {
                continue;
            }
            let objs: Vec<(i16, &ObjData)> = todo
                .iter()
                .filter_map(|&i| w.obj(i).ok().map(|o| (i, o)))
                .filter(|(_, o)| match r {
                    Ranura::Cuerpo => ropa_para(o, clase, max, bajo),
                    _ => escalon(o, clase, r),
                })
                .collect();
            let mut mejor = f64::MIN;
            let mut escalones = Vec::new();
            for nivel in 1..=max {
                let v = objs.iter().filter(|(_, o)| o.min_elv.max(1) == nivel).map(|(_, o)| valor(o, r)).fold(f64::MIN, f64::max);
                if v > mejor {
                    mejor = v;
                    escalones.push(nivel);
                }
            }
            let mut huecos = Vec::new();
            let mut antes = 1u8;
            for &n in &escalones {
                if n - antes > 5 {
                    huecos.push(format!("{antes}→{n}"));
                }
                antes = n;
            }
            if max - antes > 5 {
                huecos.push(format!("{antes}→{max}"));
            }
            if !huecos.is_empty() {
                mal.push(format!("clase {clase} {lugar}: huecos {} (escalones {escalones:?})", huecos.join(", ")));
            }
        }
    }
    assert!(mal.is_empty(), "equipo con huecos de más de 5 niveles:\n{}", mal.join("\n"));
}

fn sin_tildes(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' => 'a',
            'é' => 'e',
            'í' => 'i',
            'ó' => 'o',
            'ú' | 'ü' => 'u',
            c => c,
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// P-44 (D-440), pedido del dueño: "varios tienen el mismo nombre que otro o mismo ícono;
/// hacelos únicos". Entre todo lo que se consigue (se compra, se fabrica, se gana en una misión
/// o lo deja caer un NPC del mundo): no hay dos objetos con el mismo nombre (sin contar tildes ni
/// mayúsculas; la versión para bajos se llama igual más " (Bajos)" y es `RazaEnana=1`), y no hay
/// dos armas, cuerpos, cascos, escudos o flechas que compartan ícono (`GrhIndex`), salvo los
/// gemelos "X" / "X (Bajos)" / "X (Drow)" y las armaduras de facción (la misma armadura de rango para
/// varias clases, como en el VB6).
#[test]
fn nombres_e_iconos_unicos() {
    let w = mundo();
    let mut todo = obtenibles(&w);
    todo.extend(caidas(&w).into_keys());
    let mut nombres: BTreeMap<String, Vec<i16>> = BTreeMap::new();
    let mut iconos: BTreeMap<(&str, i16), BTreeMap<String, Vec<i16>>> = BTreeMap::new();
    let mut mal = Vec::new();
    for &i in &todo {
        let Ok(o) = w.obj(i) else { continue };
        if o.name.trim().is_empty() {
            continue;
        }
        let n = sin_tildes(&o.name);
        nombres.entry(n.clone()).or_default().push(i);
        if n.ends_with("(bajos)") && o.raza_enana != 1 && o.obj_type == ot::OT_ARMADURA {
            mal.push(format!("{i} {} se llama (Bajos) y no es RazaEnana=1", o.name));
        }
        let tipo = match (o.obj_type, o.sub_tipo) {
            (ot::OT_WEAPON, _) => "arma",
            (ot::OT_ARMADURA, 0) => "cuerpo",
            (ot::OT_ARMADURA, 1) => "casco",
            (ot::OT_ARMADURA, 2) => "escudo",
            (ot::OT_FLECHAS, _) => "flecha",
            _ => continue,
        };
        if faccion(o) {
            continue;
        }
        let unidad = n.trim_end_matches("(bajos)").trim_end_matches("(drow)").trim().to_string();
        iconos.entry((tipo, o.grh_index)).or_default().entry(unidad).or_default().push(i);
    }
    for (n, v) in &nombres {
        if v.len() > 1 {
            mal.push(format!("nombre repetido \"{n}\": {v:?}"));
        }
    }
    for ((tipo, grh), u) in &iconos {
        if u.len() > 1 {
            mal.push(format!("{tipo} con el ícono {grh} repetido: {:?}", u.values().collect::<Vec<_>>()));
        }
    }
    assert!(todo.len() > 500, "sólo {} objetos", todo.len());
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// P-46 (D-440): armas cazadoras. Cada objeto con `MataFamilia=`: multiplica más de 100 %,
/// dice en su ayuda (`Texto=`) contra qué y en qué nivel, es más flojo que lo mejor que la
/// clase consigue a su nivel en el mismo tipo de arma (contra lo demás no es una mejora), y se
/// consigue: lo da una misión de un NPC que está en el mundo, a cambio de un trofeo que dejan
/// caer criaturas de esa familia (`Familia=` en NPCs.dat) que también están en el mundo. Hay
/// al menos una por familia, y la Espada Mata Dragones (402) es la de los dragones.
#[test]
fn las_armas_cazadoras_se_consiguen_y_no_son_un_escalon() {
    use ao_data::consts::familia;
    let w = mundo();
    let caen = caidas(&w);
    let todo = obtenibles(&w);
    let npc_en_mundo = |num: i16| (1..=w.last_npc).any(|i| w.npcs[i as usize].flags.npc_active && w.npcs[i as usize].numero == num);
    let familia_de = |num: i16| (1..=w.last_npc).map(|i| &w.npcs[i as usize]).find(|n| n.flags.npc_active && n.numero == num).map(|n| n.familia).unwrap_or(0);
    let categoria = |o: &ObjData| {
        if o.proyectil == 1 {
            1
        } else if o.apunala == 1 {
            2
        } else if o.efecto_magico == ao_data::objs::efecto_magico::DANO_MAGICO {
            3
        } else {
            4
        }
    };
    let mut mal = Vec::new();
    let mut familias = BTreeSet::new();
    for (i, o) in objetos(&w).filter(|(_, o)| o.mata_familia > 0) {
        familias.insert(o.mata_familia);
        if o.multiplicador_familia <= 100 {
            mal.push(format!("{i} {}: multiplicador {}", o.name, o.multiplicador_familia));
        }
        let fam = familia::nombre(o.mata_familia);
        if !o.texto.contains(fam) && !o.texto.to_lowercase().contains(&fam[..fam.len() - 1]) || !o.texto.contains("nivel") {
            mal.push(format!("{i} {}: la ayuda no dice contra qué ({fam}) ni el nivel: {}", o.name, o.texto));
        }
        // Más flojo que lo mejor de su tipo para alguna clase que lo usa, a su nivel.
        let clases: Vec<u8> = (1..=NUMCLASES).filter(|c| sirve(&ObjData { mata_familia: 0, ..o.clone() }, *c, Ranura::Arma) || o.clase_tipo == 0 && !o.clase_prohibida_v09.contains(c)).collect();
        let val = |x: &ObjData| if categoria(x) == 3 { x.cuanto_aumento as f64 * 100.0 } else { (x.min_hit as f64 + x.max_hit as f64) / 2.0 };
        let mejor = todo
            .iter()
            .filter_map(|&j| w.obj(j).ok())
            .filter(|x| x.obj_type == ot::OT_WEAPON && x.mata_familia == 0 && x.herramienta == 0 && categoria(x) == categoria(o) && x.min_elv <= o.min_elv && x.max_hit < 100 && !faccion(x))
            .filter(|x| clases.iter().any(|c| x.clase_tipo != 0 || !x.clase_prohibida_v09.contains(c)))
            .map(val)
            .fold(0.0f64, f64::max);
        if val(o) >= mejor {
            mal.push(format!("{i} {}: {} no es más flojo que lo mejor de su nivel ({mejor})", o.name, val(o)));
        }
        // Se consigue: misión de un NPC del mundo, con trofeos que dejan caer los de su familia.
        let qs: Vec<_> = w.data.quests.quests.iter().filter(|q| q.premio_objs.iter().any(|p| p.0 == i)).collect();
        let bien = qs.iter().any(|q| {
            npc_en_mundo(q.npc)
                && !q.traer.is_empty()
                && q.traer.iter().all(|&(t, _)| caen.get(&t).is_some_and(|ns| ns.iter().any(|&n| familia_de(n) == o.mata_familia)))
        });
        if !bien {
            mal.push(format!("{i} {}: ninguna misión de un NPC del mundo lo da por trofeos de {fam}", o.name));
        }
    }
    assert_eq!(familias.len(), 4, "familias con arma cazadora: {familias:?}");
    let mdr = w.obj(402).unwrap();
    assert_eq!((mdr.mata_familia, mdr.multiplicador_familia > 100), (familia::DRAGON, true));
    // Cada familia tiene criaturas en el mundo.
    for f in [familia::DRAGON, familia::DEMONIO, familia::NO_MUERTO, familia::GIGANTE] {
        let n = (1..=w.last_npc).filter(|&i| w.npcs[i as usize].flags.npc_active && w.npcs[i as usize].familia == f).count();
        if n == 0 {
            mal.push(format!("ninguna criatura de {} en el mundo", familia::nombre(f)));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Íconos de inventario (32×32 a lo sumo) del cliente con los gráficos de `cliente-editado/`
/// encima: `GrhIndex` ⇒ píxeles RGBA (el negro puro es transparente, como en el juego).
struct Iconos {
    ind: Vec<Option<ao_recursos::recursos::Grh>>,
    nuevos: BTreeMap<i32, ao_recursos::nuevos::GrhNuevo>,
    bmps: std::cell::RefCell<BTreeMap<i32, Option<ao_recursos::imagen::Rgba>>>,
}

impl Iconos {
    fn cargar() -> Self {
        let ind = ao_recursos::recursos::leer_graficos(&std::fs::read(raiz().join("Cliente/Init/graficos.ind")).unwrap());
        let txt = String::from_utf8_lossy(&std::fs::read(raiz().join("cliente-editado/graficos-nuevos.txt")).unwrap()).into_owned();
        let nuevos = ao_recursos::nuevos::leer_lista(&txt).unwrap().into_iter().map(|g| (g.grh, g)).collect();
        Iconos { ind, nuevos, bmps: Default::default() }
    }

    fn es_nuevo(&self, g: i32) -> bool {
        self.nuevos.contains_key(&g)
    }

    /// (archivo, x, y, ancho, alto) del primer cuadro.
    fn recorte(&self, g: i32) -> Option<(i32, i32, i32, i32, i32)> {
        if let Some(n) = self.nuevos.get(&g) {
            return match n.cuadros.first() {
                Some(&c) => self.recorte(c),
                None => Some((n.archivo, n.x, n.y, n.ancho, n.alto)),
            };
        }
        match self.ind.get(g as usize)?.as_ref()? {
            ao_recursos::recursos::Grh::Simple(d) => Some((d[0] as u16 as i32, d[1] as i32, d[2] as i32, d[3] as i32, d[4] as i32)),
            ao_recursos::recursos::Grh::Animado { f } => self.recorte(*f.first()? as i32),
        }
    }

    fn bmp(&self, archivo: i32) -> Option<ao_recursos::imagen::Rgba> {
        self.bmps
            .borrow_mut()
            .entry(archivo)
            .or_insert_with(|| {
                let mut cands = vec![raiz().join(format!("cliente-editado/Graficos/{archivo}.bmp"))];
                for ext in ["bmp", "BMP", "png"] {
                    cands.push(raiz().join(format!("Cliente/Graficos/{archivo}.{ext}")));
                }
                let p = cands.into_iter().find(|p| p.exists())?;
                ao_recursos::imagen::decodificar_con_negro_transparente(&std::fs::read(p).ok()?).ok()
            })
            .clone()
    }

    /// El ícono en una grilla de 32×32 (RGBA), o `None` si no se puede leer.
    fn pixeles(&self, g: i32) -> Option<Vec<[u8; 4]>> {
        let (ar, x, y, w, h) = self.recorte(g)?;
        let b = self.bmp(ar)?;
        let mut out = vec![[0u8; 4]; 32 * 32];
        for yy in 0..h.min(32) {
            for xx in 0..w.min(32) {
                let (sx, sy) = (x + xx, y + yy);
                if sx < 0 || sy < 0 || sx >= b.ancho as i32 || sy >= b.alto as i32 {
                    continue;
                }
                let p = ((sy as u32 * b.ancho + sx as u32) * 4) as usize;
                out[(yy * 32 + xx) as usize] = [b.px[p], b.px[p + 1], b.px[p + 2], b.px[p + 3]];
            }
        }
        Some(out)
    }
}

/// Qué tan "recoloreo" es un ícono de otro (0..1): la misma silueta (intersección sobre unión
/// del alfa) y el mismo dibujo en brillo (correlación de la luminancia en la silueta común). Un
/// cambio de tono o de paleta deja las dos casi en 1; un dibujo distinto no. Igual que
/// `parecido` en `tools/graficos_nuevos/rediseno.py`.
fn parecido_de_recoloreo(a: &[[u8; 4]], b: &[[u8; 4]]) -> f64 {
    let lum = |p: &[u8; 4]| 0.299 * p[0] as f64 + 0.587 * p[1] as f64 + 0.114 * p[2] as f64;
    let (mut inter, mut union) = (0usize, 0usize);
    let mut pares = Vec::new();
    for (p, q) in a.iter().zip(b) {
        let (ea, eb) = (p[3] > 0, q[3] > 0);
        if ea || eb {
            union += 1;
        }
        if ea && eb {
            inter += 1;
            pares.push((lum(p), lum(q)));
        }
    }
    if union == 0 || pares.len() < 8 {
        return 0.0;
    }
    let iou = inter as f64 / union as f64;
    let n = pares.len() as f64;
    let (ma, mb) = (pares.iter().map(|x| x.0).sum::<f64>() / n, pares.iter().map(|x| x.1).sum::<f64>() / n);
    let (mut sab, mut saa, mut sbb) = (0.0, 0.0, 0.0);
    for (x, y) in &pares {
        sab += (x - ma) * (y - mb);
        saa += (x - ma) * (x - ma);
        sbb += (y - mb) * (y - mb);
    }
    if saa.sqrt() / n.sqrt() < 1.0 || sbb.sqrt() / n.sqrt() < 1.0 {
        return iou;
    }
    iou.min(sab / (saa.sqrt() * sbb.sqrt()))
}

/// P-73 (D-447), pedido del dueño: "hay nuevos ítems que no tienen nuevo estilo ni nada, son
/// réplicas de otros en otros colores (el escudo de tortuga para cazadores, lo multiplicaste y
/// cambiaste de color N veces)". Entre todo lo que se consigue (como `nombres_e_iconos_unicos`,
/// más los trofeos), ningún ícono dibujado para el juego nuevo (`cliente-editado/`) es un
/// recoloreo de otro ícono de un objeto que se consigue: misma silueta y mismo dibujo en brillo
/// (ver [`parecido_de_recoloreo`]). Los pares de dos íconos del juego original quedan como
/// están (el VB6 ya tenía armaduras que son recoloreos entre sí).
#[test]
fn ningun_icono_nuevo_es_recoloreo_de_otro() {
    let w = mundo();
    let mut todo = obtenibles(&w);
    todo.extend(caidas(&w).into_keys());
    let ic = Iconos::cargar();
    let mut grhs: BTreeMap<i32, Vec<i16>> = BTreeMap::new();
    for &i in &todo {
        let Ok(o) = w.obj(i) else { continue };
        let tipo_equipo = matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA | ot::OT_FLECHAS);
        if o.name.trim().is_empty() || o.grh_index <= 0 || !(tipo_equipo || (1903..=1906).contains(&i)) {
            continue;
        }
        grhs.entry(o.grh_index as i32).or_default().push(i);
    }
    let px: Vec<(i32, Vec<[u8; 4]>)> = grhs.keys().filter_map(|&g| ic.pixeles(g).map(|p| (g, p))).collect();
    let nuevos = px.iter().filter(|(g, _)| ic.es_nuevo(*g)).count();
    assert!(nuevos > 150, "sólo {nuevos} íconos nuevos de objetos que se consiguen");
    let nombre = |g: &i32| grhs[g].iter().map(|&i| format!("{i} {}", w.obj(i).unwrap().name.trim())).collect::<Vec<_>>().join(", ");
    let mut mal = Vec::new();
    for (k, (ga, pa)) in px.iter().enumerate() {
        for (gb, pb) in &px[k + 1..] {
            if !ic.es_nuevo(*ga) && !ic.es_nuevo(*gb) {
                continue;
            }
            let s = parecido_de_recoloreo(pa, pb);
            if s >= 0.85 {
                mal.push(format!("ícono {gb} ({}) es un recoloreo del {ga} ({}): {s:.3}", nombre(gb), nombre(ga)));
            }
        }
    }
    assert!(mal.is_empty(), "{} íconos recoloreados:\n{}", mal.len(), mal.join("\n"));
}

/// P-246 (D-598), pedido del dueño: "que no queden tan distintos". Los íconos del juego original tienen
/// decenas de tonos; los dibujados para el juego nuevo salían con unos diez colores planos y contorno
/// negro, y al lado de los otros parecían de otro juego. Si falla, falta correr
/// `python3 tools/graficos_nuevos/emparejar.py --aplicar`.
#[test]
fn los_iconos_nuevos_tienen_los_tonos_de_un_clasico() {
    let w = mundo();
    let mut todo = obtenibles(&w);
    todo.extend(caidas(&w).into_keys());
    let ic = Iconos::cargar();
    let mut vistos = std::collections::BTreeSet::new();
    let mut mal = Vec::new();
    for &i in &todo {
        let Ok(o) = w.obj(i) else { continue };
        let g = o.grh_index as i32;
        if !matches!(o.obj_type, ot::OT_WEAPON | ot::OT_ARMADURA | ot::OT_FLECHAS) || !ic.es_nuevo(g) || !vistos.insert(g) {
            continue;
        }
        let Some(px) = ic.pixeles(g) else { continue };
        let tonos: std::collections::BTreeSet<[u8; 3]> = px.iter().filter(|p| p[3] > 0).map(|p| [p[0] / 8, p[1] / 8, p[2] / 8]).collect();
        if tonos.len() < 40 {
            mal.push(format!("{i} {} (ícono {g}): {} tonos", o.name.trim(), tonos.len()));
        }
    }
    assert!(vistos.len() > 150, "sólo {} íconos nuevos", vistos.len());
    assert!(mal.is_empty(), "{} íconos planos:\n{}", mal.len(), mal.join("\n"));
}

/// P-73 (D-447): los broqueles de madera 1909–1918 ya no usan en la mano el Escudo de Tortuga
/// (escudo 6): cada uno tiene su escudo (40–49, `cliente-editado/escudos-nuevos.txt`) que no usa
/// ningún otro objeto.
#[test]
fn los_broqueles_tienen_escudo_propio_en_la_mano() {
    let w = mundo();
    let lista = String::from_utf8_lossy(&std::fs::read(raiz().join("cliente-editado/escudos-nuevos.txt")).unwrap()).into_owned();
    let mut mal = Vec::new();
    for i in 1909..=1918i16 {
        let o = w.obj(i).unwrap();
        let n = o.shield_anim;
        if !(40..=49).contains(&n) || !lista.lines().any(|l| l.trim_start().starts_with(&format!("{n}="))) {
            mal.push(format!("{i} {}: escudo en la mano {n}", o.name));
        }
        for (j, y) in objetos(&w) {
            if j != i && y.obj_type == ot::OT_ARMADURA && y.sub_tipo == 2 && y.shield_anim == n {
                mal.push(format!("{i} {}: su escudo {n} también lo usa {j} {}", o.name, y.name));
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}
