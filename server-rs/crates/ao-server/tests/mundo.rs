//! Grafo del mundo (PLAN-MUNDO.md, D-381) sobre los datos reales **con `datos-editados/`
//! encima**, como se despliega: cada salida que se puede pisar lleva a un mapa que existe y a una
//! casilla legal (o a una a menos de 12, como `DoTileEvents` con `ClosestLegalPos`), y cada
//! dungeon se alcanza desde alguna ciudad de hogar (caminando, navegando o con pasaje).
//!
//! Las listas `PENDIENTES_*` son los problemas que ya traían los mapas y que el plan todavía no
//! arregló (cada uno es una tarea de PLAN-MUNDO.md). Cuando se arregla uno, se saca de la lista:
//! el test falla si un pendiente ya no lo es, para que la lista no quede vieja.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::obj_type::OT_PASAJES;
use ao_data::maps::WorldPos;
use ao_game::world::World;
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-mundo-datos-{}", std::process::id()));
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
    let save = std::env::temp_dir().join(format!("coverao-mundo-{}", std::process::id()));
    let toml = format!(
        "data_dir = {:?}\nsave_dir = {:?}\n[network]\nbind = \"127.0.0.1\"\nport = 0\n",
        datos_combinados(),
        save
    );
    let w = ao_server::build_world(&Config::from_toml(&toml).unwrap()).unwrap();
    assert!(w.data.load_errors.is_empty(), "{:#?}", w.data.load_errors);
    w
}

/// Una salida: origen (mapa, x, y) → destino.
#[derive(Clone, Copy, Debug)]
struct Salida {
    map: i16,
    x: i16,
    y: i16,
    dest: WorldPos,
}

/// Salidas que se pueden pisar (la casilla no está bloqueada).
fn salidas(w: &World) -> Vec<Salida> {
    let mut out = Vec::new();
    for map in 1..=w.num_maps() {
        for y in 1..=100 {
            for x in 1..=100 {
                let t = w.tile(map, x, y).unwrap();
                if t.tile_exit.map != 0 && t.blocked != 1 {
                    out.push(Salida {
                        map,
                        x,
                        y,
                        dest: t.tile_exit,
                    });
                }
            }
        }
    }
    out
}

/// Dónde queda el usuario al pisar la salida, como `DoTileEvents`: la casilla si es legal
/// (navegando, también en el agua), si no `ClosestLegalPos` en tierra. `None`: no se mueve.
fn llegada(w: &World, s: &Salida) -> Option<WorldPos> {
    let d = s.dest;
    if !w.mapa_valido(d.map) || !(1..=100).contains(&d.x) || !(1..=100).contains(&d.y) {
        return None;
    }
    let navegando = w.hay_agua(s.map, s.x, s.y);
    if w.legal_pos(d.map, d.x, d.y, navegando, true).unwrap() {
        return Some(d);
    }
    let mut n = WorldPos::default();
    w.closest_legal_pos(d, &mut n, false, true).unwrap();
    (n.x != 0 && n.y != 0).then_some(n)
}

/// Salidas que todavía no dejan en ningún lado (mapa, x, y). Tareas de PLAN-MUNDO.md §6.
const PENDIENTES_SIN_LLEGADA: &[(i16, i16, i16)] = &[];

/// Mapas de salida con muchas casillas sin llegada (se cuentan por mapa, no una por una).
const PENDIENTES_MAPAS_SIN_LLEGADA: &[i16] = &[
    248, // Jardín Secreto (mapa de GM): no se toca.
];

#[test]
fn salidas_llevan_a_un_lugar_legal() {
    let w = mundo();
    let mut malas = Vec::new();
    let mut fuera_de_mapa = Vec::new();
    for s in salidas(&w) {
        if !w.mapa_valido(s.dest.map)
            || !(1..=100).contains(&s.dest.x)
            || !(1..=100).contains(&s.dest.y)
        {
            fuera_de_mapa.push(s);
            continue;
        }
        if llegada(&w, &s).is_none()
            && !PENDIENTES_MAPAS_SIN_LLEGADA.contains(&s.map)
            && !PENDIENTES_SIN_LLEGADA.contains(&(s.map, s.x, s.y))
        {
            malas.push(s);
        }
    }
    assert!(
        fuera_de_mapa.is_empty(),
        "salidas a mapas o casillas que no existen: {fuera_de_mapa:?}"
    );
    assert!(
        malas.is_empty(),
        "salidas que no dejan en ninguna casilla legal: {malas:#?}"
    );
    // Los pendientes siguen siéndolo (si no, sacarlos de la lista).
    for &(m, x, y) in PENDIENTES_SIN_LLEGADA {
        let t = w.tile(m, x, y).unwrap();
        let s = Salida {
            map: m,
            x,
            y,
            dest: t.tile_exit,
        };
        assert!(
            t.tile_exit.map != 0 && llegada(&w, &s).is_none(),
            "({m},{x},{y}) ya anda: sacarla de PENDIENTES_SIN_LLEGADA"
        );
    }
}

/// D-381: lo que se arregló en esta tanda no vuelve a romperse.
#[test]
fn arreglos_d381() {
    let w = mundo();
    // Esquinas que llevaban al agua de la esquina de enfrente.
    for (m, x, y, d) in [
        (184, 9, 7, (183, 91, 8)),
        (10, 9, 7, (234, 91, 8)),
        (10, 9, 94, (234, 91, 93)),
    ] {
        let t = w.tile(m, x, y).unwrap();
        assert_eq!(
            (t.tile_exit.map, t.tile_exit.x, t.tile_exit.y),
            d,
            "{m} ({x},{y})"
        );
        let s = Salida {
            map: m,
            x,
            y,
            dest: t.tile_exit,
        };
        assert_eq!(llegada(&w, &s), Some(t.tile_exit), "{m} ({x},{y})");
    }
    // NPCs fuera del agua y de las paredes: en tierra, en una casilla no bloqueada.
    for (map, numero) in [(112, 147), (17, 529), (3, 504), (242, 506)] {
        let mut hay = false;
        for n in w
            .npcs
            .iter()
            .skip(1)
            .filter(|n| n.flags.npc_active && n.pos.map == map && n.numero == numero)
        {
            hay = true;
            let p = n.pos;
            let t = w.tile(map, p.x, p.y).unwrap();
            assert!(
                t.blocked != 1 && !w.hay_agua(map, p.x, p.y),
                "NPC {numero} en {p:?}"
            );
        }
        assert!(hay, "no está el NPC {numero} en el mapa {map}");
    }
}

/// D-400 (PLAN-MUNDO Fase 1): salidas que dejaban contra la pared o en ningún lado.
#[test]
fn arreglos_d400_salidas() {
    let w = mundo();
    let destino = |m: i16, x: i16, y: i16| {
        let t = w.tile(m, x, y).unwrap().tile_exit;
        (t.map, t.x, t.y)
    };
    // Toda salida pisable deja a 2 casillas o menos de donde apunta (sin correr al usuario al
    // otro lado de una muralla), salvo los mapas de GM.
    let mut corridas = Vec::new();
    for s in salidas(&w) {
        if PENDIENTES_MAPAS_SIN_LLEGADA.contains(&s.map) {
            continue;
        }
        if let Some(l) = llegada(&w, &s) {
            if (l.x - s.dest.x).abs().max((l.y - s.dest.y).abs()) > 2 {
                corridas.push(s);
            }
        }
    }
    assert!(
        corridas.is_empty(),
        "salidas que te corren lejos: {corridas:#?}"
    );
    // M-05: del Valle del Sur a la Avanzada Imperial por las puertas de la muralla.
    assert_eq!(destino(778, 34, 7), (770, 31, 93));
    // M-10: de la Isla Shilian se vuelve a Rinkel.
    assert_eq!(destino(457, 50, 53), (20, 65, 52));
    // M-12: la Isla Olvidada se entra y se sale por el portal de las Islas Perdidas.
    assert_eq!(w.map_info(355).unwrap().name, "Isla Olvidada");
    assert_eq!(destino(126, 90, 56), (355, 48, 73));
    assert_eq!(destino(355, 48, 78), (126, 89, 56));
    // M-13: el mar 834–837 ya no apunta a los dungeons de tierra del inframundo.
    for m in 834..=837 {
        for y in 1..=100 {
            for x in 1..=100 {
                let d = destino(m, x, y).0;
                assert!(!(830..=839).contains(&d) || d == m || (834..=837).contains(&d));
            }
        }
    }
    // M-14: al Laberinto en el Océano se entra navegando desde el 288.
    assert_eq!(destino(288, 53, 85), (206, 14, 88));
}

/// D-401 (PLAN-MUNDO Fase 2): cada criatura en el tramo de su dungeon (se movieron, no se
/// borraron tipos).
#[test]
fn arreglos_d401_escaleras() {
    let w = mundo();
    let hay = |map: i16, numero: i16| {
        w.npcs
            .iter()
            .skip(1)
            .filter(|n| n.flags.npc_active && n.pos.map == map && n.numero == numero)
            .count()
    };
    // Lo que ya no está donde no correspondía.
    for (map, numero, que) in [
        (249, 537, "Beholder en Instalaciones Secretas (10–20)"),
        (826, 556, "Quark en el Panteón Inferior"),
        (826, 515, "Serpiente en el Panteón Inferior"),
        (
            45,
            510,
            "Araña Gigante en la punta de Nix de las Catacumbas",
        ),
        (
            40,
            510,
            "Araña Gigante en la punta de Ullathorpe de las Catacumbas",
        ),
        (33, 510, "Araña Gigante en Minas Thyr (1–10)"),
        (850, 504, "Serpiente (3) en el Bosque Nÿmphaer (20–30)"),
        (205, 575, "Golem de oro en Minas Thôrdore (20–30)"),
        (205, 579, "Golem de plata en Minas Thôrdore"),
        (205, 561, "Saqueador en Minas Thôrdore"),
        (233, 587, "Golem de hielo en la Mina Kirle"),
        (226, 587, "Golem de hielo en el Bosque Helado"),
        (113, 548, "Leviatán en los Arrecifes (10–20)"),
        (113, 555, "Lord Orco en los Arrecifes"),
        (61, 539, "Tortuga Gigante en el Puerto de Banderbill"),
        (157, 573, "Basilisco en los Bosques de Banderbill"),
        (36, 557, "Jabalí en el Campamento Orco"),
        (140, 552, "Golem de piedra en la entrada de Veriil"),
        (754, 561, "Saqueador en el Subsuelo de Fârzhé"),
        (760, 522, "Orco con el Dragón Legendario"),
    ] {
        assert_eq!(hay(map, numero), 0, "{que}");
    }
    // Dungeons que estaban vacíos ahora tienen sus criaturas.
    for (map, numero) in [
        (752, 574),
        (257, 530),
        (256, 502),
        (410, 523),
        (747, 574),
        (41, 507),
        (44, 507),
        (50, 501),
    ] {
        assert!(hay(map, numero) > 0, "falta el NPC {numero} en el {map}");
    }
    // Toda criatura de un mapa queda en una casilla pisable (y fuera del agua si no nada).
    for n in w.npcs.iter().skip(1).filter(|n| n.flags.npc_active) {
        let p = n.pos;
        let t = w.tile(p.map, p.x, p.y).unwrap();
        assert!(
            t.blocked != 1,
            "NPC {} en {p:?} sobre una casilla bloqueada",
            n.numero
        );
    }
}

/// Dungeons sin entrada desde ninguna ciudad: tareas de PLAN-MUNDO.md §6.
const PENDIENTES_DUNGEONS_AISLADOS: &[i16] = &[
    253, // Sótano: un cuarto de 14×11 todo zona segura, no es dungeon (M-21, sin uso: M-61).
];

/// Mapas de GM y eventos (se entra con /TELEP, torneos, duelos): no necesitan entrada.
const MAPAS_DE_EVENTOS: &[i16] = &[
    49, 238, 247, 248, 251, 745, 750, 751, 840, 841, 842, 843, 845, 848,
];

#[test]
fn todo_dungeon_se_alcanza_desde_una_ciudad() {
    let w = mundo();
    // Grafo por mapas: salidas que se pisan y que dejan en algún lado, y pasajes de barco.
    let mut ady: BTreeMap<i16, BTreeSet<i16>> = BTreeMap::new();
    for s in salidas(&w) {
        if let Some(d) = llegada(&w, &s) {
            ady.entry(s.map).or_default().insert(d.map);
        }
    }
    for o in &w.data.objs.objs {
        if o.obj_type == OT_PASAJES && o.desde_map > 0 && o.hasta_map > 0 {
            ady.entry(o.desde_map as i16)
                .or_default()
                .insert(o.hasta_map as i16);
        }
    }
    let mut visto: BTreeSet<i16> = w.data.ciudades.iter().map(|c| c.map).collect();
    let mut cola: VecDeque<i16> = visto.iter().copied().collect();
    while let Some(m) = cola.pop_front() {
        for &d in ady.get(&m).into_iter().flatten() {
            if visto.insert(d) {
                cola.push_back(d);
            }
        }
    }
    let mut aislados = Vec::new();
    for m in 1..=w.num_maps() {
        let info = w.map_info(m).unwrap();
        let nombre = info.name.to_lowercase();
        let dungeon = info
            .zona
            .trim_matches(|c: char| c == '\0' || c.is_whitespace())
            .eq_ignore_ascii_case("DUNGEON")
            || [
                "dungeon",
                "cueva",
                "caverna",
                "mina",
                "catacumba",
                "mazmorra",
                "sotano",
                "sótano",
                "panteón",
                "templo",
                "laberinto",
            ]
            .iter()
            .any(|k| nombre.contains(k));
        let evento = nombre.contains("arena") || MAPAS_DE_EVENTOS.contains(&m);
        if dungeon && !evento && !visto.contains(&m) && !PENDIENTES_DUNGEONS_AISLADOS.contains(&m) {
            aislados.push(format!("{m} {}", info.name));
        }
    }
    assert!(
        aislados.is_empty(),
        "dungeons sin entrada desde ninguna ciudad: {aislados:#?}"
    );
    for &m in PENDIENTES_DUNGEONS_AISLADOS {
        assert!(
            !visto.contains(&m),
            "el {m} ya se alcanza: sacarlo de PENDIENTES_DUNGEONS_AISLADOS"
        );
    }
    // Desde Nix (donde nacen los ciudadanos) se llega a todas las ciudades de hogar (por
    // tierra, mar o pasaje).
    let mut desde_nix: BTreeSet<i16> = [34].into();
    let mut cola: VecDeque<i16> = [34].into();
    while let Some(m) = cola.pop_front() {
        for &d in ady.get(&m).into_iter().flatten() {
            if desde_nix.insert(d) {
                cola.push_back(d);
            }
        }
    }
    for c in &w.data.ciudades {
        assert!(
            desde_nix.contains(&c.map),
            "{} no se alcanza desde Nix",
            c.nombre
        );
    }
}

/// "Nivel" de una criatura como `tools/inventario_mundo.py` (`nivel_npc`): interpolación
/// logarítmica de VidaMáx × GolpeMáx entre criaturas de referencia (hechicero de tierra = 50).
fn nivel_criatura(max_hp: i32, max_hit: i16) -> f64 {
    const ANCLAS: [(f64, f64); 8] = [
        (5.0, 1.0),
        (1320.0, 6.0),
        (3000.0, 10.0),
        (58500.0, 20.0),
        (319000.0, 28.0),
        (1350000.0, 38.0),
        (4000000.0, 45.0),
        (8400000.0, 50.0),
    ];
    let lx = ((max_hp.max(1) as f64) * (max_hit.max(1) as f64)).ln();
    let p: Vec<(f64, f64)> = ANCLAS.iter().map(|&(a, b)| (a.ln(), b)).collect();
    if lx <= p[0].0 {
        return 1.0;
    }
    for w in p.windows(2) {
        let ((x0, y0), (x1, y1)) = (w[0], w[1]);
        if lx <= x1 {
            return y0 + (y1 - y0) * (lx - x0) / (x1 - x0);
        }
    }
    let ((x0, y0), (x1, y1)) = (p[6], p[7]);
    y1 + (y1 - y0) * (lx - x1) / (x1 - x0)
}

/// D-450 (PLAN-MUNDO M-42): el inframundo va de 50 a 60 por zonas: al lado de las Avanzadas y
/// de las Ruinas Caóticas ~50, más lejos sube, y los dungeons (Panteón, Castillo Maldito, Atrio
/// Arcano) suben piso a piso hasta 60 con los jefes sólo en el fondo.
#[test]
fn inframundo_50_a_60_por_zona() {
    let w = mundo();
    let ciudades = [770, 793, 815];
    let jefes = [(614, 833), (547, 828), (597, 826), (626, 746)];
    let mut por_mapa: BTreeMap<i16, Vec<i32>> = BTreeMap::new();
    for n in w.npcs.iter().skip(1).filter(|n| n.flags.npc_active) {
        let m = n.pos.map;
        if !(m == 746 || (761..=833).contains(&m)) || ciudades.contains(&m) {
            continue;
        }
        if n.hostile != 1 || n.attackable != 1 || n.npc_type == 2 || n.npc_type == 8 {
            continue;
        }
        if let Some(&(_, fondo)) = jefes.iter().find(|&&(j, _)| j == n.numero) {
            assert_eq!(m, fondo, "el jefe {} va en el fondo ({fondo})", n.numero);
            continue;
        }
        let nv = nivel_criatura(n.stats.max_hp, n.stats.max_hit).round() as i32;
        assert!((50..=60).contains(&nv), "NPC {} en {m}: nivel {nv}", n.numero);
        por_mapa.entry(m).or_default().push(nv);
    }
    for (j, fondo) in jefes {
        assert!(
            w.npcs.iter().any(|n| n.flags.npc_active && n.numero == j && n.pos.map == fondo),
            "falta el jefe {j} en {fondo}"
        );
    }
    let mediana = |m: i16| {
        let mut v = por_mapa.get(&m).cloned().unwrap_or_else(|| panic!("{m} sin criaturas"));
        v.sort();
        v[v.len() / 2]
    };
    // Entradas: a un paso de una ciudad.
    for m in [762, 769, 771, 778, 785, 794, 801, 807, 814, 816, 823] {
        assert!(mediana(m) <= 51, "entrada {m}: {}", mediana(m));
    }
    // Lejos de las ciudades (4 o más pasos).
    for m in [765, 766, 767, 774, 775, 776, 781, 782, 783, 788, 797, 804, 811, 819, 820] {
        assert!(mediana(m) >= 54, "{m}: {}", mediana(m));
    }
    assert!((53..=56).contains(&mediana(746)), "Umbral Negro: {}", mediana(746));
    // Dungeons: cada piso igual o más difícil que el anterior y el fondo en 59–60.
    for cadena in [
        &[768, 825, 826][..],
        &[818, 827, 829, 828],
        &[789, 830, 831, 832, 833],
    ] {
        let v: Vec<i32> = cadena.iter().map(|&m| mediana(m)).collect();
        assert!(v.windows(2).all(|x| x[0] <= x[1]), "{cadena:?}: {v:?}");
        assert!(*v.last().unwrap() >= 59, "{cadena:?}: {v:?}");
    }
    let todas: Vec<i32> = por_mapa.keys().map(|&m| mediana(m)).collect();
    assert_eq!((todas.iter().min(), todas.iter().max()), (Some(&50), Some(&60)));
}

/// D-535: los jefes nuevos, el nivel del grupo para el que están y el mapa. No tiran gemas.
const JEFES_NUEVOS: [(i16, i32, i16); 5] = [(644, 9, 52), (646, 20, 850), (648, 27, 205), (650, 36, 752), (652, 49, 748)];

/// D-535: están en su mapa, se llega caminando desde afuera y nadie quedó encerrado al correrlo.
#[test]
fn a_los_jefes_nuevos_se_llega_caminando() {
    let w = mundo();
    let todas = salidas(&w);
    for (jefe, _, map) in JEFES_NUEVOS {
        let bichos: Vec<&ao_game::npc::Npc> =
            w.npcs.iter().skip(1).filter(|n| n.flags.npc_active && n.pos.map == map && n.hostile == 1).collect();
        assert_eq!(bichos.iter().filter(|n| n.numero == jefe).count(), 1, "el jefe {jefe} en el {map}");
        let mut visto = BTreeSet::new();
        let mut cola: Vec<(i16, i16)> = todas.iter().filter(|s| s.dest.map == map).map(|s| (s.dest.x, s.dest.y)).collect();
        while let Some((x, y)) = cola.pop() {
            if !(2..100).contains(&x) || !(2..100).contains(&y) || !visto.insert((x, y)) {
                continue;
            }
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let t = w.tile(map, x + dx, y + dy).unwrap();
                let puerta = map == 748 && (49..=52).contains(&(x + dx)) && [53, 62, 83].contains(&(y + dy));
                if t.blocked == 0 || puerta {
                    cola.push((x + dx, y + dy));
                }
            }
        }
        for n in bichos {
            assert!(visto.contains(&(n.pos.x, n.pos.y)), "en el {map}, {} de ({}, {}) no se alcanza", n.name, n.pos.x, n.pos.y);
        }
    }
}

/// D-509 (P-115): el equipo que tira cada criatura es de su nivel (nunca más de 3 niveles por
/// encima ni de muy por debajo), y el Sacro del final (nivel 50) no lo tira ninguna criatura común.
#[test]
fn el_equipo_que_tiran_es_del_nivel_de_la_criatura() {
    use ao_data::consts::obj_type as ot;
    let w = mundo();
    let jefes = [570, 614, 547, 582, 511, 542, 597, 590, 626, 633, 641];
    let mut con_equipo = std::collections::BTreeSet::new();
    let mut inframundo = 0;
    for n in w.npcs.iter().skip(1).filter(|n| n.flags.npc_active && n.hostile == 1 && n.attackable == 1) {
        // Un jefe tiene mucha más vida que las de su nivel: el de los nuevos es el del grupo.
        let nuevo = JEFES_NUEVOS.iter().find(|j| j.0 == n.numero);
        let nv = nuevo.map_or_else(|| nivel_criatura(n.stats.max_hp, n.stats.max_hit).round() as i32, |j| j.1 + 1);
        let jefe = nuevo.is_some() || jefes.contains(&n.numero);
        for o in n.invent.object.iter().filter(|o| o.obj_index > 0) {
            let d = w.obj(o.obj_index).unwrap();
            let equipo = [ot::OT_ARMADURA, ot::OT_WEAPON, ot::OT_NUDILLOS].contains(&d.obj_type) && d.min_elv > 0;
            if !equipo {
                continue;
            }
            con_equipo.insert(n.numero);
            let pide = d.min_elv as i32;
            assert!(pide <= nv + 3, "{} (nivel {nv}) tira {} (nivel {pide})", n.name, d.name);
            // El Escudo de Tortuga, el Arco Compuesto de los piratas y las espadas de los golems
            // son los de siempre.
            if ![539, 567, 552, 575, 587].contains(&n.numero) {
                assert!(pide >= nv.min(50) - 13, "{} (nivel {nv}) tira {} (nivel {pide})", n.name, d.name);
            }
            if !jefe {
                assert!(pide < 47, "{} no es jefe y tira {}", n.name, d.name);
                assert!(o.prob_tirar <= 9, "{} tira {} demasiado seguido", n.name, d.name);
            }
            if n.pos.map == 746 || (761..=833).contains(&n.pos.map) {
                inframundo += 1;
                assert!(pide >= 38, "{} en el inframundo tira {}", n.name, d.name);
            }
        }
    }
    assert!(con_equipo.len() >= 60 && inframundo > 500, "{} {inframundo}", con_equipo.len());
}

/// Mapas donde están parados los jefes (`ReapareceMin`), por número de criatura.
fn jefes_en_mapas(w: &World) -> BTreeMap<i16, i16> {
    w.npcs
        .iter()
        .skip(1)
        .filter(|n| n.flags.npc_active && n.flags.reaparece_min > 0)
        .map(|n| (n.numero, n.pos.map))
        .collect()
}

/// D-527: ningún jefe queda encerrado detrás de la ciudad de otra facción. El Señor de la Oscuridad
/// (Umbral Negro), único que tira el Anillo de Invisibilidad, sólo tenía entrada por el centro de las
/// dos Avanzadas. Tampoco hay mapas de jefes restringidos por nivel o ejército.
#[test]
fn cada_faccion_llega_a_todos_los_jefes() {
    use ao_data::ciudades::Faccion;
    let w = mundo();
    let jefes = jefes_en_mapas(&w);
    assert_eq!(jefes.len(), 16, "{jefes:?}");
    for (&n, &m) in &jefes {
        let r = w.map_info(m).unwrap().restringir.trim_matches('\0').trim().to_uppercase();
        assert!(!["NEWBIE", "ARMADA", "CAOS", "FACCION"].contains(&r.as_str()), "el jefe {n} está en un mapa {r}");
    }
    let mut guardias: BTreeMap<i16, usize> = BTreeMap::new();
    for n in w.npcs.iter().skip(1).filter(|n| n.flags.npc_active && [2, 8].contains(&n.npc_type)) {
        *guardias.entry(n.pos.map).or_default() += 1;
    }
    let mut ady: BTreeMap<i16, BTreeSet<i16>> = BTreeMap::new();
    for s in salidas(&w) {
        if let Some(d) = llegada(&w, &s) {
            ady.entry(s.map).or_default().insert(d.map);
        }
    }
    for f in [Faccion::Real, Faccion::Milicia, Faccion::Caos] {
        // Cerradas: las ciudades de otra facción con cinco guardias o más. Sin contar pasajes.
        let cerrado = |m: i16| {
            w.ciudad_faccion(m).is_some_and(|c| c.faccion != Faccion::Neutral && c.faccion != f)
                && guardias.get(&m).is_some_and(|&g| g >= 5)
        };
        let mut visto: BTreeSet<i16> = w.data.ciudades.iter().map(|c| c.map).filter(|&m| !cerrado(m)).collect();
        let mut cola: VecDeque<i16> = visto.iter().copied().collect();
        while let Some(m) = cola.pop_front() {
            for &d in ady.get(&m).into_iter().flatten() {
                if !cerrado(d) && visto.insert(d) {
                    cola.push_back(d);
                }
            }
        }
        for (n, m) in &jefes {
            assert!(visto.contains(m), "{f:?} no llega al jefe {n} (mapa {m}) sin cruzar una ciudad enemiga");
        }
    }
}

/// D-527: la Gema Lunar, que hace falta para fundar un clan, no la tiraba ni la vendía nadie; en
/// InmortalAO, que comparte la numeración, sale de los grandes dragones (hoy cada jefe tiene su gema). Y lo que sólo tiraban los jefes
/// que piden ocho jugadores sale también, más raro, de uno al que le alcanza con cinco.
#[test]
fn lo_que_tiran_los_jefes_se_consigue() {
    const DE_OCHO: [i16; 3] = [511, 542, 590];
    let w = mundo();
    let jefes = jefes_en_mapas(&w);
    let tira = |numero: i16| -> BTreeMap<i16, u8> {
        let n = w.npcs.iter().skip(1).find(|n| n.flags.npc_active && n.numero == numero).unwrap();
        n.invent.object.iter().filter(|o| o.obj_index > 0).map(|o| (o.obj_index, o.prob_tirar)).collect()
    };
    // D-529: cada uno de los jefes grandes tiene una de las cuatro gemas de los clanes, con 1 a 5 %.
    let gemas: Vec<i16> = w.data.fundar_clan.as_ref().unwrap().objetos.iter().map(|o| o.0).collect();
    assert_eq!(gemas, [406, 408, 410, 409]);
    for &n in jefes.keys() {
        let t = tira(n);
        let suyas: Vec<u8> = gemas.iter().filter_map(|g| t.get(g).copied()).collect();
        let nuevo = JEFES_NUEVOS.iter().any(|j| j.0 == n);
        assert!(if nuevo { suyas.is_empty() } else { matches!(suyas[..], [1..=5]) }, "el jefe {n} tira {suyas:?}");
    }
    for &g in &gemas {
        assert!(!w.obj(g).unwrap().texto.is_empty());
    }
    // Lo que tiran las demás criaturas vivas, incluidos los jefes de tres y de cinco.
    let resto: BTreeSet<i16> = w
        .npcs
        .iter()
        .skip(1)
        .filter(|n| n.flags.npc_active && !DE_OCHO.contains(&n.numero))
        .flat_map(|n| n.invent.object.iter().filter(|o| o.obj_index > 0).map(|o| o.obj_index))
        .collect();
    for n in DE_OCHO {
        for o in tira(n).into_keys() {
            // Las armaduras y los escudos con receta también se fabrican.
            let d = w.obj(o).unwrap();
            let se_fabrica = d.sk_herreria > 0 || d.sk_carpinteria > 0 || d.sk_sastreria > 0;
            assert!(resto.contains(&o) || se_fabrica, "{} sólo sale de {n}, que pide ocho", d.name);
        }
    }
}

/// D-529: el Pendiente del Sacrificio y, con muchísima suerte, una gema salen de cualquier criatura que
/// ataque; los guardias, las de los entrenadores y las que son mucho más débiles no cuentan.
#[test]
fn drop_global() {
    use ao_data::drop_global::Drop;
    let mut w = mundo();
    let gemas = vec![406, 408, 410, 409];
    assert_eq!(
        w.data.drop_global.as_ref().unwrap().drops,
        [Drop { una_cada: 1_300_000, objetos: gemas.clone() }, Drop { una_cada: 10_000, objetos: vec![1081] }]
    );
    w.users[1].flags.user_logged = true;
    w.users[1].name = "Cazador".into();
    w.users[1].stats.elv = 45;
    let de = |w: &World, numero: i16| w.npcs.iter().skip(1).find(|n| n.flags.npc_active && n.numero == numero).unwrap().clone();
    // Mata `veces` y cuenta lo que quedó en el piso.
    let matar = |w: &mut World, npc: &ao_game::npc::Npc, ui: i16, veces: usize| {
        let mut cayo: BTreeMap<i16, i32> = BTreeMap::new();
        for _ in 0..veces / 10_000 {
            for _ in 0..10_000 {
                w.npc_drop_global(npc, ui);
            }
            for (x, y) in (1..=100).flat_map(|x| (1..=100).map(move |y| (x, y))) {
                let t = w.tile(npc.pos.map, x, y).unwrap().obj_info;
                if t.obj_index == 1081 || gemas.contains(&t.obj_index) {
                    *cayo.entry(t.obj_index).or_default() += t.amount as i32;
                    w.erase_obj(t.amount, npc.pos.map, x, y).unwrap();
                }
            }
        }
        cayo
    };
    let fuerte = de(&w, 633);
    let cayo = matar(&mut w, &fuerte, 1, 200_000);
    let pendientes = cayo.get(&1081).copied().unwrap_or(0);
    assert!((3..=50).contains(&pendientes), "{pendientes} pendientes de unos 20");
    assert!(cayo.iter().filter(|c| *c.0 != 1081).map(|c| c.1).sum::<i32>() <= 4, "{cayo:?}");

    // Más seguido, para ver que salen las cuatro gemas y qué criaturas no cuentan.
    w.data.drop_global.as_mut().unwrap().drops[0].una_cada = 200;
    let cayo = matar(&mut w, &fuerte, 1, 20_000);
    for g in &gemas {
        assert!(cayo.get(g).is_some_and(|c| (5..=60).contains(c)), "{cayo:?}");
    }
    let mut otra = fuerte.clone();
    otra.maestro_npc = 1;
    assert!(matar(&mut w, &otra, 1, 20_000).is_empty(), "las de los entrenadores");
    let guardia = de(&w, 6);
    assert!(matar(&mut w, &guardia, 1, 20_000).is_empty(), "los guardias");
    assert!(matar(&mut w, &fuerte, 0, 20_000).is_empty(), "sin nadie que la mate");
    (otra.maestro_npc, otra.stats.max_hp, otra.stats.max_hit) = (0, 600, 100); // nivel 20
    assert!(matar(&mut w, &otra, 1, 20_000).is_empty(), "mucho más débil que quien la mata");
    w.users[1].stats.elv = 30;
    assert!(!matar(&mut w, &otra, 1, 20_000).is_empty());
    (otra.stats.max_hp, otra.stats.max_hit) = (30, 5);
    w.users[1].stats.elv = 5;
    assert!(matar(&mut w, &otra, 1, 20_000).is_empty(), "las de nivel bajo");
}

/// D-641: cuántos cofres caen depende de la experiencia que da la criatura, no de cuál sea, y ya nadie tira
/// pociones sueltas de las que trae el cofre.
#[test]
fn cofres_de_pociones_por_hora_de_caza() {
    let mut w = mundo();
    for n in w.npcs.iter().skip(1).filter(|n| n.flags.npc_active && n.hostile == 1) {
        assert!(!n.invent.object.iter().any(|o| (36..=39).contains(&o.obj_index)), "{} tira pociones sueltas", n.name);
    }
    let cofres = w.data.drop_global.as_ref().unwrap().cofres.clone();
    assert_eq!(cofres, [(2089, 2.0), (2090, 0.04)]);
    let (cofre, por_hora) = cofres[0];
    w.users[1].flags.user_logged = true;
    w.users[1].name = "Cazador".into();
    w.users[1].invent.max_slots = 25;
    let mut npc = w.npcs.iter().skip(1).find(|n| n.flags.npc_active && n.hostile == 1 && n.attackable == 1 && n.npc_type == 0).unwrap().clone();
    for nivel in [1u8, 12, 30, 50, 60] {
        w.users[1].stats.elv = nivel;
        let n = nivel.min(59);
        // Sin la rebaja por diferencia de nivel (como un jefe) y de una centésima de hora.
        npc.flags.reaparece_min = 1;
        let hora = w.elu_nivel(n) as f64 / ao_game::pelea_bajos::horas_de_nivel(n);
        npc.give_exp = (hora / 100.0).round() as i32;
        let c = w.chance_de_cofre(&npc, 1, por_hora).unwrap();
        assert!((c - 0.02).abs() < 0.0005, "nivel {nivel}: {c}");
        npc.give_exp = (hora * 3.0).min(2.0e9) as i32;
        assert!(w.chance_de_cofre(&npc, 1, por_hora).unwrap() <= 1.0);
    }
    // Con ayuda contra una muy por encima se cobra menos experiencia, y la chance baja igual (D-532).
    w.users[1].stats.elv = 10;
    npc.give_exp = 10_000;
    let bien = w.chance_de_cofre(&npc, 1, por_hora).unwrap();
    npc.flags.reaparece_min = 0;
    (npc.stats.max_hp, npc.stats.max_hit) = (84_000, 100);
    assert!(w.chance_de_cofre(&npc, 1, por_hora).unwrap() < bien * 0.6);
    w.users[1].stats.elv = 50;
    // El sorteo da lo que dice la chance.
    npc.flags.reaparece_min = 1;
    npc.give_exp = (w.elu_nivel(50) as f64 / ao_game::pelea_bajos::horas_de_nivel(50) / 20.0) as i32;
    let tiene = |w: &World| -> i32 { w.users[1].invent.object.iter().filter(|o| o.obj_index == cofre).map(|o| o.amount as i32).sum() };
    for _ in 0..5_000 {
        w.npc_cofre(&npc, 1).unwrap();
    }
    let salieron = tiene(&w);
    assert!((400..=600).contains(&salieron), "{salieron} cofres de unos 500");
    // Los guardias, las de los entrenadores y las que no mató nadie no dejan nada.
    npc.maestro_npc = 1;
    for _ in 0..500 {
        w.npc_cofre(&npc, 1).unwrap();
    }
    npc.maestro_npc = 0;
    for _ in 0..500 {
        w.npc_cofre(&npc, 0).unwrap();
    }
    npc.npc_type = 2;
    for _ in 0..500 {
        w.npc_cofre(&npc, 1).unwrap();
    }
    assert_eq!(tiene(&w), salieron);
}

/// D-462 (M-50): cada entrada a un dungeon desde la superficie, una ciudad o el mar tiene cerca un
/// cartel que se puede leer y dice el nivel recomendado.
#[test]
fn las_entradas_a_dungeons_tienen_cartel_con_nivel() {
    let w = mundo();
    // (mapa de afuera, dungeon)
    let entradas = [
        (1, 40), (34, 45), (22, 33), (28, 849), (36, 753), (38, 50), (63, 256), (68, 257),
        (76, 116), (127, 117), (139, 140), (181, 752), (201, 209), (202, 207), (203, 205),
        (225, 233), (227, 230), (268, 249), (281, 850), (494, 747), (612, 758), (650, 755),
        (650, 789), (768, 825), (770, 746), (815, 746), (793, 746), (810, 829), (20, 457), (59, 457),
        (185, 457), (457, 839), (258, 239), (126, 355), (1, 37), (20, 37), (34, 37), (59, 37),
        (62, 37), (185, 37), (194, 37), (72, 853), (280, 856), (213, 748),
    ];
    let todas = salidas(&w);
    for (map, dungeon) in entradas {
        let puertas: Vec<_> = todas
            .iter()
            .filter(|s| s.map == map && s.dest.map == dungeon)
            .collect();
        assert!(!puertas.is_empty(), "{map} ya no lleva a {dungeon}");
        for s in puertas {
            let hay = (-10..=10).any(|dy: i16| {
                (-10..=10).any(|dx: i16| {
                    let (x, y) = (s.x + dx, s.y + dy);
                    if !(1..=100).contains(&x) || !(1..=100).contains(&y) {
                        return false;
                    }
                    let i = w.tile(map, x, y).unwrap().obj_info.obj_index;
                    if i <= 0 {
                        return false;
                    }
                    let o = w.data.objs.get(i as i32).unwrap();
                    o.obj_type == ao_data::consts::obj_type::OT_CARTELES
                        && o.texto.contains("Nivel recomendado")
                })
            });
            assert!(hay, "sin cartel en {map} ({}, {}) -> {dungeon}", s.x, s.y);
        }
    }
}

/// D-526: a pie no había ningún dungeon entre el 35 (Mazmorra de Orac) y el inframundo (50). La Cripta
/// de los Olvidados y las Cavernas del Coloso cubren ese tramo, cada piso más difícil que el anterior
/// y con un jefe al fondo; el Fuerte Krip-Bhûrz, que estaba vacío, va de 45 a 50.
#[test]
fn dungeons_de_nivel_36_a_50() {
    let w = mundo();
    let nivel = |ni: i16| nivel_criatura(w.npcs[ni as usize].stats.max_hp, w.npcs[ni as usize].stats.max_hit);
    // (mapa, nivel típico mínimo y máximo, jefe)
    let pisos = [
        (853, 35.0, 38.5, 0), (854, 41.0, 44.0, 0), (855, 42.0, 46.5, 633),
        (856, 35.0, 39.5, 0), (857, 40.5, 44.0, 0), (858, 45.5, 49.0, 641),
        (748, 44.0, 49.0, 652), (849, 11.0, 15.0, 0), (144, 35.0, 42.0, 0),
    ];
    let todas = salidas(&w);
    for (map, menos, mas, jefe) in pisos {
        let bichos: Vec<i16> = (1..w.npcs.len() as i16)
            .filter(|&ni| {
                let n = &w.npcs[ni as usize];
                n.flags.npc_active && n.pos.map == map && n.hostile == 1
            })
            .collect();
        assert!(bichos.len() >= 10, "el {map} tiene {} criaturas", bichos.len());
        let mut niveles: Vec<f64> = bichos
            .iter()
            .filter(|&&ni| w.npcs[ni as usize].flags.reaparece_min == 0)
            .map(|&ni| nivel(ni))
            .collect();
        niveles.sort_by(f64::total_cmp);
        let tipico = niveles[niveles.len() / 2];
        assert!((menos..=mas).contains(&tipico), "el {map} es de nivel {tipico:.1}");
        assert!(*niveles.last().unwrap() <= 51.5, "en el {map} hay uno de nivel {:.1}", niveles.last().unwrap());
        let jefes: Vec<i16> = bichos
            .iter()
            .map(|&ni| &w.npcs[ni as usize])
            .filter(|n| n.flags.reaparece_min > 0)
            .map(|n| n.numero)
            .collect();
        assert_eq!(jefes, if jefe == 0 { vec![] } else { vec![jefe] }, "jefes del {map}");
        // Todas se alcanzan caminando desde alguna de las llegadas del mapa (las puertas se abren).
        let mut visto = BTreeSet::new();
        let mut cola: Vec<(i16, i16)> = todas.iter().filter(|s| s.dest.map == map).map(|s| (s.dest.x, s.dest.y)).collect();
        assert!(!cola.is_empty(), "nada lleva al {map}");
        while let Some((x, y)) = cola.pop() {
            if !(2..100).contains(&x) || !(2..100).contains(&y) || !visto.insert((x, y)) {
                continue;
            }
            for (dx, dy) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
                let t = w.tile(map, x + dx, y + dy).unwrap();
                let puerta = map == 748 && (49..=52).contains(&(x + dx)) && [53, 62, 83].contains(&(y + dy));
                if t.blocked == 0 || puerta {
                    cola.push((x + dx, y + dy));
                }
            }
        }
        for &ni in &bichos {
            let p = w.npcs[ni as usize].pos;
            assert!(visto.contains(&(p.x, p.y)), "en el {map}, la criatura de ({}, {}) no se alcanza", p.x, p.y);
        }
    }
    // De la superficie al jefe y de vuelta, piso por piso.
    for camino in [[72, 853, 854, 855], [280, 856, 857, 858]] {
        for p in camino.windows(2) {
            for (a, b) in [(p[0], p[1]), (p[1], p[0])] {
                assert!(todas.iter().any(|s| s.map == a && s.dest.map == b), "no se pasa del {a} al {b}");
            }
        }
    }
}

/// D-646: con `ReSpawn=1` y sin `ReapareceMin` no vuelven, y el inframundo se iba vaciando.
#[test]
fn las_criaturas_vuelven_y_a_donde_se_llega() {
    let mut w = mundo();
    let cuantas = |w: &World, map: i16, n: i16| w.npcs.iter().filter(|x| x.flags.npc_active && x.pos.map == map && x.numero == n).count();
    let ni = w.npcs.iter().position(|x| x.flags.npc_active && x.pos.map == 746 && x.numero == 559).unwrap() as i16;
    let antes = cuantas(&w, 746, 559);
    w.muere_npc(ni, 0);
    assert_eq!(cuantas(&w, 746, 559), antes);
    // Las criaturas de los mapas están donde se puede ir a buscarlas (248 es del staff).
    let encerradas: Vec<_> = w.npcs.iter().filter(|x| x.flags.npc_active && x.hostile != 0 && x.attackable != 0 && x.pos.map != 248).map(|x| (x.numero, x.pos)).collect();
    let encerradas: Vec<_> = encerradas.into_iter().filter(|&(_, p)| !w.se_puede_llegar(p)).collect();
    assert!(encerradas.is_empty(), "{encerradas:?}");
    // Y vuelven afuera de los recintos cerrados: (mapa, criatura, una casilla de adentro).
    for (map, n, x, y) in [(26, 504, 56, 36), (782, 591, 48, 52), (794, 610, 50, 10), (786, 596, 54, 88), (410, 522, 66, 16)] {
        assert!(!w.se_puede_llegar(WorldPos { map, x, y }));
        for _ in 0..300 {
            let p = aparece(&mut w, n, map);
            assert!(w.se_puede_llegar(p), "{map}: {p:?}");
        }
    }
    // El Leviatán, en el agua.
    for _ in 0..200 {
        let p = aparece(&mut w, 548, 117);
        assert!(w.hay_agua(p.map, p.x, p.y), "{p:?}");
    }
}

/// Dónde vuelve una criatura sin lugar propio. La saca.
fn aparece(w: &mut World, n: i16, map: i16) -> WorldPos {
    let antes: Vec<bool> = w.npcs.iter().map(|x| x.flags.npc_active).collect();
    w.crear_npc(n, map, WorldPos::default()).unwrap();
    let ni = (1..w.npcs.len()).find(|&i| w.npcs[i].flags.npc_active && !antes.get(i).copied().unwrap_or(false)).unwrap();
    let p = w.npcs[ni].pos;
    w.quitar_npc(ni as i16);
    p
}

/// D-661: un objeto puesto en un mapa que no está en `obj.dat` se llama "0" y no hace nada. Había 8.600, casi todos árboles que no se podían talar.
#[test]
fn todo_lo_que_hay_en_los_mapas_existe() {
    let w = mundo();
    let mut mal: BTreeMap<i16, usize> = BTreeMap::new();
    for map in 1..=w.data.maps.len() as i16 {
        for (x, y) in (1..=100).flat_map(|y| (1..=100).map(move |x| (x, y))) {
            let oi = w.tile(map, x, y).map_or(0, |t| t.obj_info.obj_index);
            if oi > 0 && w.obj(oi).map_or(true, |o| o.name.len() < 2) {
                *mal.entry(oi).or_default() += 1;
            }
        }
    }
    assert!(mal.is_empty(), "objetos de los mapas que no existen (número: cuántos): {mal:?}");
}
