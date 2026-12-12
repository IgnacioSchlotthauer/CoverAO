//! Pruebas sobre los archivos reales de `Servidor/` (sin modificarlos: se trabaja sobre copias
//! en una carpeta temporal).

use ao_dateditor::api::manejar;
use ao_dateditor::inidoc::Doc;
use ao_dateditor::store::{Store, DEFS};
use std::path::{Path, PathBuf};

fn servidor() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
}

fn ruta(rel: &str) -> PathBuf {
    ao_data::DataPaths::new(servidor(), servidor()).data(rel)
}

#[test]
fn ida_y_vuelta_bytes_identicos() {
    for d in DEFS {
        let p = ruta(d.rel);
        if !d.plantilla.is_empty() && !p.exists() {
            // Archivo de CoverAO que no está en Servidor/ (vive en datos-editados/).
            continue;
        }
        let b = std::fs::read(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
        let doc = Doc::parse(&b);
        assert_eq!(doc.bytes().unwrap(), b, "{} no queda idéntico", d.rel);
    }
}

/// Diferencia línea a línea entre dos textos con la misma cantidad de líneas.
fn lineas_distintas(a: &str, b: &str) -> Vec<(usize, String, String)> {
    let la: Vec<&str> = a.split('\n').collect();
    let lb: Vec<&str> = b.split('\n').collect();
    assert_eq!(la.len(), lb.len());
    la.iter()
        .zip(lb.iter())
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(i, (x, y))| (i, x.to_string(), y.to_string()))
        .collect()
}

#[test]
fn cambiar_un_valor_toca_una_sola_linea() {
    // NPCs.dat (Windows-1252, LF): murciélago.
    let b = std::fs::read(ruta("Dat/NPCs.dat")).unwrap();
    let mut doc = Doc::parse(&b);
    let antes = doc.texto();
    let hp = doc.valor("NPC500", "MaxHP").expect("NPC500");
    assert!(doc.set("NPC500", "MaxHP", "777").unwrap());
    let dif = lineas_distintas(&antes, &doc.texto());
    assert_eq!(dif.len(), 1);
    assert_eq!(dif[0].1.replace(&hp, "777"), dif[0].2);
    let nb = doc.bytes().unwrap();
    assert_eq!(nb.len(), b.len() + 3 - hp.len());
    // Todo lo demás, idéntico byte a byte (incluidas las tildes en Windows-1252).
    let n = b.iter().zip(nb.iter()).take_while(|(x, y)| x == y).count();
    assert_eq!(
        &b[b.len() - (b.len() - n - hp.len())..],
        &nb[nb.len() - (b.len() - n - hp.len())..]
    );
    assert!(nb.contains(&0xE9)); // 'é' en Windows-1252

    // obj.dat (UTF-16 LE con BOM, CRLF).
    let b = std::fs::read(ruta("Dat/obj.dat")).unwrap();
    let mut doc = Doc::parse(&b);
    let antes = doc.texto();
    doc.set("OBJ1", "Valor", "5").unwrap();
    let dif = lineas_distintas(&antes, &doc.texto());
    assert_eq!(dif.len(), 1);
    assert!(dif[0].2.starts_with("Valor=5"));
    let nb = doc.bytes().unwrap();
    assert_eq!(&nb[..2], &[0xFF, 0xFE]);
    assert!(Doc::parse(&nb).texto().contains("Árbol"));

    // Balance.dat: sección con Ñ.
    let b = std::fs::read(ruta("Dat/Balance.dat")).unwrap();
    let mut doc = Doc::parse(&b);
    let antes = doc.texto();
    doc.set("MODDAÑOARMAS", "Leñador", "0.9").unwrap();
    let dif = lineas_distintas(&antes, &doc.texto());
    assert_eq!(dif.len(), 1);
    assert_eq!(dif[0].2, "Leñador=0.9");
    let nb = doc.bytes().unwrap();
    assert!(nb.windows(7).any(|w| w == b"Le\xF1ador"));
}

/// Copia `Servidor/` (sólo los archivos que usa el editor) a una carpeta temporal.
fn copia_temporal(nombre: &str) -> PathBuf {
    let base =
        std::env::temp_dir().join(format!("ao-dateditor-test-{nombre}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("Dat")).unwrap();
    for d in DEFS {
        let origen = ruta(d.rel);
        if !origen.exists() && !d.plantilla.is_empty() {
            continue;
        }
        let rel = origen.strip_prefix(servidor()).unwrap().to_path_buf();
        std::fs::copy(&origen, base.join(rel)).unwrap();
    }
    base
}

fn post(st: &mut Store, url: &str, v: serde_json::Value) -> serde_json::Value {
    let r = manejar(st, "POST", url, v.to_string().as_bytes());
    let j: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap();
    assert_eq!(r.status, 200, "{j}");
    j
}

fn get(st: &mut Store, url: &str) -> serde_json::Value {
    let r = manejar(st, "GET", url, b"");
    let j: serde_json::Value = serde_json::from_slice(&r.cuerpo).unwrap();
    assert_eq!(r.status, 200, "{j}");
    j
}

#[test]
fn flujo_completo_en_salida() {
    let repo = copia_temporal("salida");
    let salida = repo
        .join("../")
        .join(format!("salida-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&salida);
    let original = std::fs::read(repo.join("Dat/NPCs.dat")).unwrap();
    let mut st = Store::abrir(repo.clone(), salida.clone(), false).unwrap();

    let l = get(&mut st, "/api/lista?archivo=npcs");
    assert!(l["registros"].as_array().unwrap().len() > 200);
    let r = get(&mut st, "/api/registro?archivo=npcs&num=500");
    assert_eq!(r["seccion"], "NPC500");

    // Error de rango: no se guarda nada.
    let j = post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "npcs", "seccion": "NPC500", "cambios": [["MaxHIT", "99999"]]}),
    );
    assert_eq!(j["ok"], false);
    assert!(!salida.join("Dat/NPCs.dat").exists());

    let j = post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "npcs", "seccion": "NPC500", "cambios": [["MaxHP", "1234"], ["Name", "Murciélago Ñato"]]}),
    );
    assert_eq!(j["ok"], true, "{j}");
    let nuevo = std::fs::read(salida.join("Dat/NPCs.dat")).unwrap();
    // El repo no se tocó.
    assert_eq!(std::fs::read(repo.join("Dat/NPCs.dat")).unwrap(), original);
    let t = Doc::parse(&nuevo);
    assert_eq!(t.valor("NPC500", "MaxHP").unwrap(), "1234");
    assert_eq!(t.valor("NPC500", "Name").unwrap(), "Murciélago Ñato");
    let distintas = lineas_distintas(&Doc::parse(&original).texto(), &t.texto());
    assert_eq!(distintas.len(), 2);

    // Nuevo NPC copiando otro, y marca de borrado.
    let j = post(
        &mut st,
        "/api/nuevo",
        serde_json::json!({"archivo": "npcs", "copiar_de": 500}),
    );
    let sec = j["seccion"].as_str().unwrap().to_string();
    let j2 = post(
        &mut st,
        "/api/borrado",
        serde_json::json!({"archivo": "npcs", "seccion": "NPC500", "marcar": true}),
    );
    assert_eq!(j2["ok"], true);
    let t = Doc::parse(&std::fs::read(salida.join("Dat/NPCs.dat")).unwrap());
    assert_eq!(t.valor(&sec, "Name").unwrap(), "Murciélago Ñato (copia)");
    assert!(t.esta_borrado(&t.seccion("NPC500").unwrap()));
    // El juego sigue pudiendo leerlo.
    let r = vb6compat::ini::IniReader::parse(&t.texto());
    assert_eq!(r.get_value("NPC500", "MaxHP"), "1234");

    // Objeto nuevo: sube NumOBJs y el juego lo carga.
    let j = post(
        &mut st,
        "/api/nuevo",
        serde_json::json!({"archivo": "objetos", "copiar_de": 1}),
    );
    let n = j["num"].as_i64().unwrap();
    let ob = std::fs::read(salida.join("Dat/obj.dat")).unwrap();
    let db =
        ao_data::objs::load_objs_from(&vb6compat::ini::IniReader::parse(&Doc::parse(&ob).texto()));
    assert_eq!(db.error, None);
    assert_eq!(db.num() as i64, n);
    assert_eq!(db.get(n as i32).unwrap().name, "Manzana Roja (copia)");

    // GMs.
    post(
        &mut st,
        "/api/gms",
        serde_json::json!({"lista": "Dioses", "nombres": ["Eter", "Pepe"]}),
    );
    let s = std::fs::read(salida.join("Server.ini")).unwrap();
    let p = salida.join("Server.ini");
    assert!(ao_data::server_ini::es_gm(
        &p,
        ao_data::server_ini::GmList::Dios,
        "pepe"
    ));
    assert!(!ao_data::server_ini::es_gm(
        &p,
        ao_data::server_ini::GmList::Dios,
        "otro"
    ));
    let txt = Doc::parse(&s).texto();
    assert!(txt.contains("Dioses=2\n"));
    post(
        &mut st,
        "/api/gms",
        serde_json::json!({"lista": "Dioses", "nombres": ["Eter"]}),
    );
    let txt = Doc::parse(&std::fs::read(&p).unwrap()).texto();
    assert!(txt.contains("[Dioses]\nDios1=Eter\n\n"), "{txt}");

    // Balance.
    let b = get(&mut st, "/api/balance");
    assert_eq!(b["mods"][3]["seccion"], "MODDAÑOARMAS");
    post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "balance", "seccion": "MODDAÑOARMAS", "cambios": [["Guerrero", "1.2"]]}),
    );
    let j = post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "balance", "seccion": "MODDAÑOARMAS", "cambios": [["Guerrero", "1,2"]]}),
    );
    assert_eq!(j["ok"], false);

    // Al reabrir, se continúa desde la salida.
    let mut st2 = Store::abrir(repo.clone(), salida.clone(), false).unwrap();
    let r = get(&mut st2, "/api/registro?archivo=npcs&num=500");
    assert_eq!(r["borrado"], true);

    let _ = std::fs::remove_dir_all(&repo);
    let _ = std::fs::remove_dir_all(&salida);
}

#[test]
fn escribir_en_repo_deja_bak() {
    let repo = copia_temporal("repo");
    let original = std::fs::read(repo.join("Dat/Hechizos.dat")).unwrap();
    let mut st = Store::abrir(repo.clone(), repo.join("no-usada"), true).unwrap();
    post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "hechizos", "seccion": "HECHIZO1", "cambios": [["ManaRequerido", "12"]]}),
    );
    post(
        &mut st,
        "/api/guardar",
        serde_json::json!({
        "archivo": "hechizos", "seccion": "HECHIZO1", "cambios": [["ManaRequerido", "13"]]}),
    );
    assert_eq!(
        std::fs::read(repo.join("Dat/Hechizos.dat.bak")).unwrap(),
        original
    );
    let t = Doc::parse(&std::fs::read(repo.join("Dat/Hechizos.dat")).unwrap());
    assert_eq!(t.valor("HECHIZO1", "ManaRequerido").unwrap(), "13");
    // Cambio externo: el editor no lo pisa.
    std::fs::write(repo.join("Dat/Hechizos.dat"), b"x").unwrap();
    let r = manejar(
        &mut st,
        "POST",
        "/api/guardar",
        serde_json::json!({
        "archivo": "hechizos", "seccion": "HECHIZO1", "cambios": [["ManaRequerido", "14"]]})
        .to_string()
        .as_bytes(),
    );
    assert_eq!(r.status, 400);
    assert_eq!(std::fs::read(repo.join("Dat/Hechizos.dat")).unwrap(), b"x");
    let _ = std::fs::remove_dir_all(&repo);
}

/// `CiudadesFaccion.dat`: no existe en `Servidor/`; se empieza con la plantilla, se crea en la
/// salida al agregar el primer mapa y lo lee el servidor.
#[test]
fn ciudades_por_faccion() {
    let repo = copia_temporal("faccion");
    let salida = repo.join("../").join(format!("salida-faccion-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&salida);
    let mut st = Store::abrir(repo.clone(), salida.clone(), false).unwrap();
    let d = get(&mut st, "/api/faccion");
    assert_eq!(d["mapas"].as_array().unwrap().len(), 0);
    assert_eq!(d["existe"], false);
    assert!(d["ciudades"].as_array().unwrap().iter().any(|c| c.as_str().unwrap().eq_ignore_ascii_case("Nix")));
    let j = post(&mut st, "/api/faccion", serde_json::json!({"mapa": 34, "faccion": "real", "ciudad": "Nix", "segura": true}));
    assert_eq!(j["cambio"], true);
    post(&mut st, "/api/faccion", serde_json::json!({"mapa": 806, "faccion": "Milicia", "ciudad": "Avanzada", "segura": false}));
    // Facción inválida: error, no se guarda.
    let r = manejar(&mut st, "POST", "/api/faccion", serde_json::json!({"mapa": 5, "faccion": "Otra"}).to_string().as_bytes());
    assert_eq!(r.status, 400);
    let archivo = salida.join("Dat/CiudadesFaccion.dat");
    let t = ao_data::ciudades::load_ciudades_faccion_from(&archivo);
    assert_eq!(t.len(), 2);
    assert_eq!(t[&34].ciudad, "Nix");
    assert!(t[&34].segura);
    assert!(!t[&806].segura);
    // Quitar.
    post(&mut st, "/api/faccion", serde_json::json!({"mapa": 806, "borrar": true}));
    let t = ao_data::ciudades::load_ciudades_faccion_from(&archivo);
    assert_eq!(t.keys().copied().collect::<Vec<_>>(), vec![34]);
    let d = get(&mut st, "/api/faccion");
    assert_eq!(d["existe"], true);
    assert_eq!(get(&mut st, "/api/cambios").as_array().unwrap().len(), 3);
    let _ = std::fs::remove_dir_all(&salida);
    let _ = std::fs::remove_dir_all(&repo);
}
