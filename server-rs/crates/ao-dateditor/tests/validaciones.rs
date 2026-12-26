//! D-254: validaciones de hechizos y de clases y razas (`Balance.dat`) sobre los datos reales
//! (`Servidor/` con `datos-editados/` como salida, como lo abre el editor), por la misma API que
//! usa la interfaz.

use ao_dateditor::api::manejar;
use ao_dateditor::store::{Store, DEFS};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Copia los archivos del editor de `Servidor/` (repo) y de `datos-editados/` (salida) a una
/// carpeta temporal.
fn copias(nombre: &str) -> (PathBuf, PathBuf) {
    let base = std::env::temp_dir().join(format!("ao-dateditor-val-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let (repo, salida) = (base.join("repo"), base.join("salida"));
    for d in DEFS {
        for (src, dst) in [(raiz().join("Servidor"), &repo), (raiz().join("datos-editados"), &salida)] {
            let o = ao_data::DataPaths::new(&src, &src).data(d.rel);
            if o.exists() {
                let rel = o.strip_prefix(&src).unwrap().to_path_buf();
                std::fs::create_dir_all(dst.join(&rel).parent().unwrap()).unwrap();
                std::fs::copy(&o, dst.join(rel)).unwrap();
            }
        }
    }
    (repo, salida)
}

fn pedir(st: &mut Store, metodo: &str, url: &str, v: Value) -> Value {
    let r = manejar(st, metodo, url, v.to_string().as_bytes());
    let j: Value = serde_json::from_slice(&r.cuerpo).unwrap();
    assert_eq!(r.status, 200, "{j}");
    j
}

fn errores(j: &Value) -> Vec<String> {
    j["problemas"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["nivel"] == "error")
        .map(|p| format!("{}: {}", p["clave"], p["msg"]))
        .collect()
}

#[test]
fn hechizos_de_datos_editados_sin_errores() {
    let (repo, salida) = copias("hechizos");
    let mut st = Store::abrir(repo, salida, false).unwrap();
    let l = pedir(&mut st, "GET", "/api/lista?archivo=hechizos", Value::Null);
    let regs = l["registros"].as_array().unwrap();
    assert!(regs.len() > 100);
    for r in regs {
        let n = r["num"].as_i64().unwrap();
        let j = pedir(&mut st, "GET", &format!("/api/registro?archivo=hechizos&num={n}"), Value::Null);
        assert!(errores(&j).is_empty(), "hechizo {n}: {:?}", errores(&j));
    }
}

/// El `Hechizos.dat` original tiene el error que encontró AUDITORIA-3 (#15): el 53 invoca sin
/// `Cant` (cobra el maná y no aparece nada). El editor lo marca.
#[test]
fn el_hechizo_53_original_se_marca() {
    let (repo, _) = copias("h53");
    let salida = repo.join("../vacia");
    let mut st = Store::abrir(repo, salida, false).unwrap();
    let j = pedir(&mut st, "GET", "/api/registro?archivo=hechizos&num=53", Value::Null);
    assert!(errores(&j).iter().any(|e| e.contains("Cant")), "{:?}", j["problemas"]);
}

#[test]
fn guardar_hechizo_con_errores_no_se_guarda() {
    let (repo, salida) = copias("guardar-h");
    let mut st = Store::abrir(repo, salida.clone(), false).unwrap();
    let guardar = |st: &mut Store, num: i32, cambios: Value| {
        pedir(st, "POST", "/api/guardar", json!({"archivo": "hechizos", "seccion": format!("HECHIZO{num}"), "cambios": cambios}))
    };
    // Fuera de rango.
    let j = guardar(&mut st, 1, json!([["MinSkill", "150"]]));
    assert_eq!(j["ok"], false, "{j}");
    let j = guardar(&mut st, 1, json!([["ManaRequerido", "-5"]]));
    assert_eq!(j["ok"], false, "{j}");
    // Invocación (26: elemental de fuego) con un NPC que no existe o sin cantidad.
    let j = guardar(&mut st, 26, json!([["NumNpc", "9999"]]));
    assert_eq!(j["ok"], false, "{j}");
    assert!(errores(&j).iter().any(|e| e.contains("9999")), "{j}");
    let j = guardar(&mut st, 26, json!([["Cant", "0"]]));
    assert_eq!(j["ok"], false, "{j}");
    // Materializar (55: comida) con un objeto que no existe.
    let j = guardar(&mut st, 55, json!([["IndiceDeItem", "99999"]]));
    assert_eq!(j["ok"], false, "{j}");
    // Un cambio válido sí.
    let j = guardar(&mut st, 26, json!([["Cant", "2"]]));
    assert_eq!(j["ok"], true, "{j}");
}

#[test]
fn balance_de_clases_y_razas() {
    let (repo, salida) = copias("balance");
    let mut st = Store::abrir(repo, salida, false).unwrap();
    let b = pedir(&mut st, "GET", "/api/balance", Value::Null);
    assert!(b["problemas"].is_array());
    assert!(errores(&b).is_empty(), "{:?}", errores(&b));
    let guardar = |st: &mut Store, sec: &str, cambios: Value| {
        pedir(st, "POST", "/api/guardar", json!({"archivo": "balance", "seccion": sec, "cambios": cambios}))
    };
    // Reparto de vida que no suma 100.
    let j = guardar(&mut st, "DISTRIBUCION", json!([["E1", "50"]]));
    assert_eq!(j["ok"], false, "{j}");
    assert!(errores(&j).iter().any(|e| e.contains("suman")), "{j}");
    // Clase que no gana vida, multiplicador negativo, raza fuera de rango.
    let j = guardar(&mut st, "MODVIDA", json!([["Mago", "0"]]));
    assert_eq!(j["ok"], false, "{j}");
    let j = guardar(&mut st, "MODEVASION", json!([["Guerrero", "-1"]]));
    assert_eq!(j["ok"], false, "{j}");
    let j = guardar(&mut st, "MODRAZA", json!([["HumanoFuerza", "15"]]));
    assert_eq!(j["ok"], false, "{j}");
    // Válido.
    let j = guardar(&mut st, "MODVIDA", json!([["Mago", "5"]]));
    assert_eq!(j["ok"], true, "{j}");
    let b = pedir(&mut st, "GET", "/api/balance", Value::Null);
    assert!(errores(&b).is_empty(), "{:?}", errores(&b));
}
