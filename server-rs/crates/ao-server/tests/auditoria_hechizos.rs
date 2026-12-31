//! Auditoría de `Hechizos.dat` (PLAN-COMBATE 2.2, D-360; docs-migracion/AUDITORIA-HECHIZOS.md) y
//! plan de hechizos por clase (docs-migracion/PLAN-HECHIZOS.md), sobre los datos reales con
//! `datos-editados/` encima (como se despliega).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ao_data::consts::{class, level_skill, obj_type as ot};
use ao_data::spells::Hechizo;
use ao_game::world::World;
use ao_server::config::Config;

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// `Servidor/` (sin `Codigo/`) con `datos-editados/` encima, con enlaces simbólicos.
fn datos_combinados() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dst = std::env::temp_dir().join(format!("coverao-aud-hechizos-datos-{}", std::process::id()));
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
    let save = std::env::temp_dir().join(format!("coverao-aud-hechizos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&save);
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

fn hechizos(w: &World) -> Vec<(i32, Hechizo)> {
    w.data.spells.spells.iter().cloned().enumerate().map(|(i, h)| ((i + 1) as i32, h)).collect()
}

/// Hechizos que pueden costar 0 de maná, cada uno con su razón (AUDITORIA-HECHIZOS.md).
const MANA_CERO_PERMITIDO: [(i32, &str); 6] = [
    (36, "sólo NPC (Hechizo de NPC: elementales, dragones)"),
    (37, "sólo NPC (HechizoNPCB: Torre Imperial, Arquero Pirata)"),
    (51, "sólo NPC (HechizoNPCC: fuegos fatuos)"),
    (98, "sólo NPC (Hechizo de la vaca loca)"),
    (59, "llamado al familiar: gratis a propósito (D-350)"),
    (61, "señal a la mascota: gratis a propósito"),
];

/// Pergaminos (`ObjType=24`) por hechizo: `(objeto, datos)`.
fn pergaminos(w: &World) -> BTreeMap<i16, Vec<(i16, ao_data::objs::ObjData)>> {
    let mut m: BTreeMap<i16, Vec<_>> = BTreeMap::new();
    for oi in 1..=w.data.objs.num() {
        let o = w.obj(oi).unwrap();
        if o.obj_type == ot::OT_PERGAMINOS {
            m.entry(o.hechizo_index).or_default().push((oi, o.clone()));
        }
    }
    m
}

/// Objetos que vende cada NPC (`ObjN=objeto-cantidad` de NPCs.dat).
fn ventas(w: &World) -> BTreeMap<i16, BTreeSet<i16>> {
    let ini = w.data.npcs_dat.as_ref().unwrap();
    let mut m: BTreeMap<i16, BTreeSet<i16>> = BTreeMap::new();
    for npc in 1..=1000 {
        let sec = format!("NPC{npc}");
        let n: usize = ini.get_value(&sec, "NROITEMS").trim().parse().unwrap_or(0);
        for i in 1..=n {
            let v = ini.get_value(&sec, &format!("Obj{i}"));
            if let Ok(oi) = v.split('-').next().unwrap().trim().parse::<i16>() {
                m.entry(oi).or_default().insert(npc);
            }
        }
    }
    m
}

/// Lugar sin sección en `Hechizos.dat` (el lector devuelve "0" o vacío).
fn vacio(h: &Hechizo) -> bool {
    h.nombre.is_empty() || h.nombre == "0"
}

fn util(h: &Hechizo) -> bool {
    h.sube_h_p > 0
        || h.sube_mana > 0
        || h.sube_sta > 0
        || h.sube_agilidad > 0
        || h.sube_fuerza > 0
        || h.paraliza > 0
        || h.inmoviliza > 0
        || h.envenena > 0
        || h.ceguera > 0
        || h.estupidez > 0
        || h.invisibilidad > 0
        || h.revivir > 0
        || h.cura_veneno > 0
        || h.remover_paralisis > 0
        || h.invoca > 0
        || h.metamorfosis > 0
        || h.remueve_invisibilidad_parcial > 0
}

/// Ningún hechizo que dañe, cure, cambie estados o invoque cuesta 0 de maná, salvo los de NPC y
/// los del familiar (lista con razones). El Proyectil Mágico costaba 0.
#[test]
fn ningun_hechizo_util_cuesta_cero() {
    let w = mundo();
    let perm: BTreeMap<i32, &str> = MANA_CERO_PERMITIDO.into_iter().collect();
    let perg = pergaminos(&w);
    for (i, h) in hechizos(&w) {
        // Las habilidades (D-627) cuestan vida o energía: `partes/habilidades.rs`.
        if vacio(&h) || !util(&h) || h.es_habilidad() {
            continue;
        }
        if h.mana_requerido <= 0 {
            assert!(perm.contains_key(&i), "hechizo {i} {} cuesta {} de maná", h.nombre, h.mana_requerido);
        }
    }
    // Los de NPC de la lista no se aprenden con ningún pergamino.
    for i in [36, 37, 51, 98] {
        assert!(!perg.contains_key(&(i as i16)), "el hechizo de NPC {i} tiene pergamino");
    }
    let p = w.data.spells.get(2).unwrap();
    assert_eq!((p.mana_requerido, p.min_h_p, p.max_h_p, p.min_skill), (6, 2, 7, 3));
}

/// Todos los pares mínimo/máximo en orden (incluido el maná y la defensa).
#[test]
fn minimos_no_mayores_que_maximos() {
    let w = mundo();
    for (i, h) in hechizos(&w) {
        for (k, a, b) in [
            ("HP", h.min_h_p, h.max_h_p),
            ("Mana", h.mi_mana, h.ma_mana),
            ("Sta", h.min_sta, h.max_sta),
            ("Ham", h.min_ham, h.max_ham),
            ("Sed", h.min_sed, h.max_sed),
            ("AG", h.min_agilidad, h.max_agilidad),
            ("FU", h.min_fuerza, h.max_fuerza),
            ("CA", h.min_carisma, h.max_carisma),
            ("Def", h.min_def, h.max_def),
        ] {
            assert!(a <= b, "hechizo {i} {}: Min{k}={a} > Max{k}={b}", h.nombre);
        }
    }
}

/// Cada pergamino enseña un hechizo que existe y tiene nombre; todo hechizo que se vende tiene
/// skill mínimo, `Target` 1..4 y `Tipo`, y nadie lo vende sin pergamino a la venta.
#[test]
fn pergaminos_apuntan_a_hechizos_existentes() {
    let w = mundo();
    let n = w.data.spells.num();
    let vende = ventas(&w);
    let mut vendidos = BTreeSet::new();
    for (h, objs) in pergaminos(&w) {
        for (oi, o) in &objs {
            assert!(h >= 1 && h <= n, "pergamino {oi} {} enseña el hechizo {h} (hay {n})", o.name);
            let sp = w.data.spells.get(h as i32).unwrap();
            assert!(!vacio(sp), "pergamino {oi} {} enseña el hechizo vacío {h}", o.name);
            if vende.contains_key(oi) {
                vendidos.insert(h);
            }
        }
    }
    for h in vendidos {
        let sp = w.data.spells.get(h as i32).unwrap();
        assert!((1..=4).contains(&sp.target), "hechizo {h} {}: Target={}", sp.nombre, sp.target);
        assert!(sp.tipo > 0, "hechizo {h} {}: sin Tipo", sp.nombre);
        assert!(sp.min_skill > 0 || sp.es_habilidad(), "hechizo {h} {} se vende y se lanza con skill 0", sp.nombre);
        assert!(sp.mana_requerido > 0 || sp.es_habilidad(), "hechizo {h} {} se vende y no cuesta maná", sp.nombre);
    }
    // Todos los hechizos con nombre tienen Target (el 102 es la Invisibilidad arcana, D-426; 103-120 y 129-152 son los escalones de la progresión lenta, D-432).
    for (i, h) in hechizos(&w) {
        if !vacio(&h) {
            assert!((1..=4).contains(&h.target), "hechizo {i} {}: Target={}", h.nombre, h.target);
        }
    }
}

/// Escalera de hechizos de daño generales (Hechizos Generales, NPC 51): cada escalón pide más
/// skill, hace más daño y cuesta más maná.
#[test]
fn escalera_de_dano_sube() {
    let w = mundo();
    let mut prev: Option<(i32, Hechizo)> = None;
    for h in ESCALERA {
        let sp = w.data.spells.get(h).unwrap().clone();
        let prom = (sp.min_h_p + sp.max_h_p) as f64 / 2.0;
        if let Some((ph, p)) = &prev {
            let pprom = (p.min_h_p + p.max_h_p) as f64 / 2.0;
            assert!(sp.min_skill > p.min_skill, "{h} vs {ph}: skill");
            assert!(prom > pprom, "{h} vs {ph}: daño");
            assert!(sp.mana_requerido > p.mana_requerido, "{h} vs {ph}: maná");
        }
        prev = Some((h, sp));
    }
    // El último es sólo contra criaturas (no sube el 1 vs 1).
    assert_eq!(w.data.spells.get(94).unwrap().target, 2);
}

const ESCALERA: [i32; 6] = [2, 6, 7, 92, 93, 94];

/// Maná máximo con Inteligencia 18 (`ConnectNewUser` + `aumentos_clase` por nivel).
fn mana_max(clase: u8, nivel: u8) -> i32 {
    let mut m: i32 = match clase {
        class::MAGO => 54,
        class::CLERIGO | class::DRUIDA | class::BARDO | class::ASESINO | class::NIGROMANTE => 50,
        _ => 0,
    };
    for elv in 2..=nivel {
        m += ao_game::niveles::aumentos_clase(clase as i32, elv, 18).unwrap().1 as i32;
    }
    m
}

/// Energía máxima mínima (tirada 20×2 al crear + `AumentoSTA` por nivel).
fn energia_max(clase: u8, nivel: u8) -> i32 {
    let mut m = 40;
    for elv in 2..=nivel {
        m += ao_game::niveles::aumentos_clase(clase as i32, elv, 18).unwrap().2 as i32;
    }
    m
}

/// PLAN-HECHIZOS.md: hechizo para cazar criaturas de cada clase desde cada nivel.
const PLAN_PVE: &[(u8, u8, i32)] = &[
    (class::MAGO, 1, 2),
    (class::MAGO, 5, 6),
    (class::MAGO, 9, 7),
    (class::MAGO, 12, 92),
    (class::MAGO, 15, 92),
    (class::MAGO, 20, 93),
    (class::MAGO, 25, 93),
    (class::MAGO, 30, 94),
    (class::MAGO, 35, 94),
    (class::MAGO, 40, 94),
    (class::MAGO, 45, 94),
    (class::MAGO, 50, 94),
    (class::CLERIGO, 1, 2),
    (class::CLERIGO, 5, 6),
    (class::CLERIGO, 9, 7),
    (class::CLERIGO, 12, 92),
    (class::CLERIGO, 15, 92),
    (class::CLERIGO, 20, 93),
    (class::CLERIGO, 25, 93),
    (class::CLERIGO, 30, 94),
    (class::CLERIGO, 35, 94),
    (class::CLERIGO, 40, 94),
    (class::CLERIGO, 45, 94),
    (class::CLERIGO, 50, 94),
    (class::DRUIDA, 1, 2),
    (class::DRUIDA, 5, 6),
    (class::DRUIDA, 9, 7),
    (class::DRUIDA, 12, 92),
    (class::DRUIDA, 15, 92),
    (class::DRUIDA, 20, 93),
    (class::DRUIDA, 25, 93),
    (class::DRUIDA, 30, 94),
    (class::DRUIDA, 35, 94),
    (class::DRUIDA, 40, 94),
    (class::DRUIDA, 45, 94),
    (class::DRUIDA, 50, 94),
    (class::BARDO, 1, 2),
    (class::BARDO, 5, 6),
    (class::BARDO, 9, 7),
    (class::BARDO, 12, 92),
    (class::BARDO, 15, 92),
    (class::BARDO, 20, 93),
    (class::BARDO, 25, 93),
    (class::BARDO, 30, 94),
    (class::BARDO, 35, 94),
    (class::BARDO, 40, 94),
    (class::BARDO, 45, 94),
    (class::BARDO, 50, 94),
    (class::NIGROMANTE, 1, 2),
    (class::NIGROMANTE, 5, 6),
    (class::NIGROMANTE, 9, 7),
    (class::NIGROMANTE, 12, 92),
    (class::NIGROMANTE, 15, 92),
    (class::NIGROMANTE, 20, 93),
    (class::NIGROMANTE, 25, 93),
    (class::NIGROMANTE, 30, 94),
    (class::NIGROMANTE, 35, 94),
    (class::NIGROMANTE, 40, 94),
    (class::NIGROMANTE, 45, 94),
    (class::NIGROMANTE, 50, 94),
    (class::PALADIN, 5, 2),
    (class::PALADIN, 9, 6),
    (class::PALADIN, 12, 7),
    (class::PALADIN, 15, 7),
    (class::PALADIN, 20, 92),
    (class::PALADIN, 25, 93),
    (class::PALADIN, 30, 94),
    (class::PALADIN, 35, 94),
    (class::PALADIN, 40, 94),
    (class::PALADIN, 45, 94),
    (class::PALADIN, 50, 94),
    (class::ASESINO, 1, 2),
    (class::ASESINO, 5, 6),
    (class::ASESINO, 9, 7),
    (class::ASESINO, 12, 7),
    (class::ASESINO, 15, 92),
    (class::ASESINO, 20, 93),
    (class::ASESINO, 25, 93),
    (class::ASESINO, 30, 94),
    (class::ASESINO, 35, 94),
    (class::ASESINO, 40, 94),
    (class::ASESINO, 45, 94),
    (class::ASESINO, 50, 94),
];

/// Lo que dice el plan es real: el hechizo de caza de cada tramo se compra en su vendedor
/// (Hechizos Generales, NPC 51) con esa clase y nivel, se lanza con el skill de ese nivel,
/// alcanza para 8 o más lanzamientos con el maná lleno y la energía que pide se recupera
/// entre lanzamiento y lanzamiento (`recupera`).
#[test]
fn plan_de_caza_alcanza_ocho_lanzamientos() {
    let w = mundo();
    let perg = pergaminos(&w);
    let vende = ventas(&w);
    for &(clase, nivel, h) in PLAN_PVE {
        let sp = w.data.spells.get(h).unwrap();
        let mana = mana_max(clase, nivel);
        let casts = mana / sp.mana_de(clase as i32) as i32;
        assert!(casts >= 8, "clase {clase} nivel {nivel}: {} ({} de maná) alcanza para {casts} con {mana}", sp.nombre, sp.mana_de(clase as i32));
        assert!(level_skill(nivel) >= sp.min_skill, "clase {clase} nivel {nivel}: {} pide skill {}", sp.nombre, sp.min_skill);
        assert!(sp.target == 2 || sp.target == 3);
        // Pergamino a la venta en Hechizos Generales que la clase puede usar a ese nivel
        // (el Proyectil mágico además lo trae el Mago al nacer).
        let ok = perg.get(&(h as i16)).is_some_and(|v| {
            v.iter().any(|(oi, o)| {
                vende.get(oi).is_some_and(|s| s.contains(&51))
                    && !o.clase_prohibida_v09.contains(&clase)
                    && o.min_elv <= nivel
            })
        });
        assert!(ok, "clase {clase} nivel {nivel}: no puede comprar {} ({h})", sp.nombre);
        let recupera = recupera(&w, clase, nivel);
        assert!(
            sp.sta_requerido as f64 <= recupera + 0.5,
            "clase {clase} nivel {nivel}: {} pide {} de energía y recupera {recupera:.1} por lanzamiento",
            sp.nombre,
            sp.sta_requerido
        );
    }
    // Cada clase con maná tiene un tramo cada 5 niveles o menos desde que tiene maná.
    for clase in [class::MAGO, class::CLERIGO, class::DRUIDA, class::BARDO, class::NIGROMANTE, class::PALADIN, class::ASESINO] {
        let niveles: Vec<u8> = PLAN_PVE.iter().filter(|p| p.0 == clase).map(|p| p.1).collect();
        assert!(niveles.windows(2).all(|x| x[1] - x[0] <= 5), "{clase}: {niveles:?}");
        assert_eq!(*niveles.last().unwrap(), 50);
    }
}

// ------------------------------------------------------------------ D-432: progresión lenta

/// Clases que lanzan hechizos de daño: las de magia y las híbridas con maná.
const PUROS: [u8; 5] = [class::MAGO, class::CLERIGO, class::DRUIDA, class::BARDO, class::NIGROMANTE];
const HIBRIDOS: [u8; 2] = [class::PALADIN, class::ASESINO];

/// Lanzamientos con el maná lleno para que un hechizo cuente como "de caza" (sostenible con pociones; D-615).
const UMBRAL: i32 = 5;

/// NPCs que comercian y están en alguna ciudad principal (mapa ⇒ número de NPC).
fn vendedores_en_ciudades(w: &World) -> BTreeSet<i16> {
    const CIUDADES: [i16; 11] = [1, 34, 59, 151, 20, 194, 112, 184, 218, 62, 180];
    (1..=w.last_npc)
        .map(|i| &w.npcs[i as usize])
        .filter(|n| n.flags.npc_active && n.comercia == 1 && CIUDADES.contains(&n.pos.map))
        .map(|n| n.numero)
        .collect()
}

/// Energía que se recupera en promedio entre dos lanzamientos de la clase (1,3 s sobre su
/// `[MODVELHECHIZO]`, D-457): `RecStamina` suma RandomNumber(1, 5 % de la máxima) cada
/// StaminaIntervaloSinDescansar+1 ticks de 40 ms.
fn recupera(w: &World, clase: u8, nivel: u8) -> f64 {
    let iv_sta = w.data.server_ini.intervalos.stamina_intervalo_sin_descansar as f64;
    let sta = energia_max(clase, nivel) as f64;
    let ms = w.data.server_ini.intervalos.intervalo_user_puede_castear as f64 / w.data.balance.mod_clase(clase).vel_hechizo;
    ms / ((iv_sta + 1.0) * 40.0) * (1.0 + (sta * 0.05).floor().max(1.0)) / 2.0
}

/// Escalera de caza de la clase: (nivel, hechizo, daño promedio, daño por maná) cada vez que
/// aparece un hechizo de daño que hace más daño que lo anterior y que la clase puede comprar
/// en una ciudad, lanzar con el skill del nivel y sostener (`umbral` lanzamientos con el maná
/// lleno y la energía que pide se recupera entre lanzamiento y lanzamiento).
fn escalera_de_caza(w: &World, clase: u8) -> Vec<(u8, i32, f64, f64)> {
    let perg = pergaminos(w);
    let vende = ventas(w);
    let en_ciudad = vendedores_en_ciudades(w);
    let mut entradas: Vec<(u8, i32, f64, f64)> = Vec::new();
    for (h, sp) in hechizos(w) {
        if sp.sube_h_p != 2 || sp.tipo != 1 || !(sp.target == 2 || sp.target == 3) || sp.mana_requerido <= 0 {
            continue;
        }
        let Some(nivel_perg) = perg.get(&(h as i16)).and_then(|v| {
            v.iter()
                .filter(|(oi, o)| {
                    !o.clase_prohibida_v09.contains(&clase) && vende.get(oi).is_some_and(|s| s.iter().any(|n| en_ciudad.contains(n)))
                })
                .map(|(_, o)| o.min_elv.max(1))
                .min()
        }) else {
            continue;
        };
        let entrada = (nivel_perg..=50).find(|&n| {
            level_skill(n) >= sp.min_skill
                && mana_max(clase, n) / sp.mana_de(clase as i32) as i32 >= UMBRAL
                && sp.sta_requerido as f64 <= recupera(w, clase, n) + 0.5
        });
        if let Some(n) = entrada {
            let prom = (sp.min_h_p + sp.max_h_p) as f64 / 2.0;
            entradas.push((n, h, prom, prom / sp.mana_de(clase as i32) as f64));
        }
    }
    let mut out: Vec<(u8, i32, f64, f64)> = Vec::new();
    for nivel in 1..=50u8 {
        let mejor = entradas.iter().filter(|e| e.0 == nivel).fold(None::<&(u8, i32, f64, f64)>, |a, b| match a {
            Some(x) if x.2 >= b.2 => Some(x),
            _ => Some(b),
        });
        if let Some(&e) = mejor {
            if out.last().map_or(true, |u| e.2 > u.2) {
                out.push(e);
            }
        }
    }
    out
}

/// Pedido del dueño (D-432): "la idea es que el juego sea de progreso lento... de level 12 a 40
/// solo hay 4 spells de mejoras"; y "que las armaduras se tengan que cambiar cada 3-5 niveles, al
/// igual que los hechizos". Cada clase con maná sube su hechizo de caza (uno que hace más daño,
/// sostenible a ese nivel) cada 5 niveles o menos de 1 a 50 (el Paladín, sin maná al nacer,
/// desde el 16).
#[test]
fn escalera_de_caza_cada_5_niveles_hasta_50() {
    let w = mundo();
    let mut mal = Vec::new();
    for clase in PUROS.into_iter().chain(HIBRIDOS) {
        let e = escalera_de_caza(&w, clase);
        let lista: Vec<String> = e.iter().map(|(n, h, p, d)| format!("{n}:{h}({p}, {d:.2}/maná)")).collect();
        let primero = if clase == class::PALADIN { 16 } else { 1 };
        let mut antes = e.first().map_or(50, |x| x.0);
        if antes > primero {
            mal.push(format!("clase {clase}: el primer hechizo de caza llega a nivel {antes} | {}", lista.join(" ")));
        }
        for x in &e {
            if x.0 - antes > 5 {
                mal.push(format!("clase {clase}: hueco {antes}→{} | {}", x.0, lista.join(" ")));
            }
            antes = x.0;
        }
        if 50 - antes > 5 {
            mal.push(format!("clase {clase}: la escalera termina en {antes} | {}", lista.join(" ")));
        }
        // Después del 40 todavía hay dos escalones (el juego es lento: del 40 al 50 se tarda).
        if e.iter().filter(|x| x.0 > 40).count() < 2 {
            mal.push(format!("clase {clase}: menos de 2 escalones después del 40 | {}", lista.join(" ")));
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Escalones de caza de clase de D-432 (sólo criaturas).
const CAZA_D428: [i32; 33] = [
    103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 129, 130, 131, 132, 133,
    134, 135, 138, 139, 140, 141, 149, 150, 151, 152,
];
/// Escalones generales de D-432 (Hechizos Generales, después del 40).
const GENERALES_D428: [i32; 2] = [136, 137];
/// Hechizos de pelea de D-432 (también a usuarios).
const PELEA_D428: [i32; 7] = [142, 143, 144, 145, 146, 147, 148];

/// Los escalones de caza nuevos no dejan sin maná: a su nivel (el del pergamino) alcanzan para 5
/// lanzamientos o más con el maná lleno (Int 18; D-615),
/// la energía que piden se recupera entre lanzamiento y lanzamiento, sólo dañan criaturas, se
/// lanzan con el skill de su nivel y su pergamino lo vende un NPC de una ciudad principal.
#[test]
fn los_escalones_de_caza_nuevos_rinden_y_se_venden() {
    let w = mundo();
    let perg = pergaminos(&w);
    let vende = ventas(&w);
    let en_ciudad = vendedores_en_ciudades(&w);
    let mut mal = Vec::new();
    for h in CAZA_D428.into_iter().chain(GENERALES_D428) {
        let sp = w.data.spells.get(h).unwrap();
        if sp.target != 2 || sp.sube_h_p != 2 {
            mal.push(format!("{h} {}: no es de caza (Target {}, SubeHP {})", sp.nombre, sp.target, sp.sube_h_p));
        }
        let Some(v) = perg.get(&(h as i16)) else {
            mal.push(format!("{h} {}: sin pergamino", sp.nombre));
            continue;
        };
        for (oi, o) in v {
            if !vende.get(oi).is_some_and(|s| s.iter().any(|n| en_ciudad.contains(n))) {
                mal.push(format!("{h} {}: el pergamino {oi} no se vende en ninguna ciudad principal", sp.nombre));
            }
            let nivel = o.min_elv;
            if level_skill(nivel) < sp.min_skill || sp.min_skill < 100 && nivel > 1 && level_skill(nivel - 1) >= sp.min_skill {
                mal.push(format!("{h} {}: skill {} no es el tope del nivel {nivel}", sp.nombre, sp.min_skill));
            }
            for clase in PUROS.into_iter().chain(HIBRIDOS) {
                if o.clase_prohibida_v09.contains(&clase) {
                    continue;
                }
                let minimo = 5;
                let casts = mana_max(clase, nivel) / sp.mana_de(clase as i32) as i32;
                if casts < minimo {
                    mal.push(format!("{h} {} clase {clase} nivel {nivel}: {casts} lanzamientos (< {minimo})", sp.nombre));
                }
                if sp.sta_requerido as f64 > recupera(&w, clase, nivel) + 0.5 {
                    mal.push(format!("{h} {} clase {clase} nivel {nivel}: energía {}", sp.nombre, sp.sta_requerido));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// D-615 (P-290): "debería gastar al menos unos 450 cada uno en nivel 50... que si le vaya bajando de a poco". Lo que
/// gasta el hechizo de caza sube de a poco con el nivel, y todas las clases gastan la misma parte de su reserva.
#[test]
fn cazar_gasta_mana_de_verdad() {
    let w = mundo();
    let perg = pergaminos(&w);
    let furia = w.data.spells.get(137).unwrap();
    assert_eq!(furia.mana_de(class::MAGO as i32), 450);
    let mut mal = Vec::new();
    for clase in PUROS.into_iter().chain(HIBRIDOS) {
        let mut antes = 0.0;
        let mut v: Vec<(u8, i32)> = CAZA_D428.into_iter().chain(GENERALES_D428).chain([94]).filter_map(|h| {
            let (_, o) = perg.get(&(h as i16))?.first()?;
            (!o.clase_prohibida_v09.contains(&clase)).then_some((o.min_elv, h))
        }).collect();
        v.sort();
        for (nivel, h) in v {
            let gasta = w.data.spells.get(h).unwrap().mana_de(clase as i32) as f64;
            let parte = gasta / mana_max(clase, nivel) as f64;
            let tope = if nivel >= 47 { 0.17..0.21 } else { 0.05..0.18 };
            if gasta <= antes || !tope.contains(&parte) {
                mal.push(format!("clase {clase} nivel {nivel}: {h} gasta {gasta} ({:.1} %), el anterior {antes}", parte * 100.0));
            }
            antes = gasta;
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// Los hechizos de pelea de D-432 son una mejora lenta para el 1 vs 1: hacen más daño por
/// lanzamiento que Descarga eléctrica pero vacían el maná, así que con la cuenta de la matriz de
/// combate (daño de 5 lanzamientos con el maná lleno) a 30, 40 y 50 ninguna clase los prefiere a
/// la Descarga: no mueven el equilibrio medido.
#[test]
fn los_hechizos_de_pelea_no_cambian_la_matriz() {
    let w = mundo();
    let perg = pergaminos(&w);
    let descarga = w.data.spells.get(93).unwrap().clone();
    let cuenta = |sp: &Hechizo, pool: i32| (sp.min_h_p + sp.max_h_p) as i64 * (pool / sp.mana_requerido as i32).min(5) as i64;
    let mut mal = Vec::new();
    for h in PELEA_D428 {
        let sp = w.data.spells.get(h).unwrap().clone();
        assert_eq!(sp.target, 3, "{h} {}", sp.nombre);
        let (_, o) = &perg[&(h as i16)][0];
        for clase in PUROS.into_iter().chain(HIBRIDOS) {
            if o.clase_prohibida_v09.contains(&clase) {
                continue;
            }
            for nivel in [30u8, 40, 50] {
                let pool = mana_max(clase, nivel);
                if cuenta(&sp, pool) >= cuenta(&descarga, pool) {
                    mal.push(format!("{h} {} clase {clase} nivel {nivel}: {} >= Descarga {}", sp.nombre, cuenta(&sp, pool), cuenta(&descarga, pool)));
                }
            }
        }
    }
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}

/// `Reemplaza` (D-432) apunta a hechizos que existen, que hacen menos daño y que no lo
/// reemplazan de vuelta (sin ciclos).
#[test]
fn reemplaza_apunta_a_escalones_peores() {
    let w = mundo();
    let mut mal = Vec::new();
    let mut con = 0;
    for (h, sp) in hechizos(&w) {
        if sp.reemplaza.is_empty() {
            continue;
        }
        con += 1;
        let prom = sp.min_h_p as i32 + sp.max_h_p as i32;
        for &r in &sp.reemplaza {
            match w.data.spells.get(r as i32) {
                Ok(v) if !vacio(v) => {
                    if v.min_h_p as i32 + v.max_h_p as i32 >= prom {
                        mal.push(format!("{h} {} reemplaza a {r} {} que hace igual o más daño", sp.nombre, v.nombre));
                    }
                }
                _ => mal.push(format!("{h} {} reemplaza al hechizo {r}, que no existe", sp.nombre)),
            }
        }
        if w.reemplazados_por(h as i16).iter().any(|&r| w.reemplazados_por(r).contains(&(h as i16))) {
            mal.push(format!("{h} {}: ciclo en Reemplaza", sp.nombre));
        }
    }
    assert!(con >= 25, "sólo {con} hechizos con Reemplaza");
    assert!(mal.is_empty(), "{}", mal.join("\n"));
}
