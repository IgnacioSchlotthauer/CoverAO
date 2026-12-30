//! Rutas de la API para las herramientas de administración (D-449): el botón "Publicar"
//! ([`crate::publicar`]) y el editor de personajes ([`crate::personajes`]).

use crate::inidoc::{Doc, SecInfo};
use crate::personajes::{self, Catalogo, Ficha};
use crate::publicar::{revisar_al_dia, revisar_con_python, ArchivoCambiado, Novedad, Repo, Validacion};
use crate::store::{def, registros, Store, DEFS};
use crate::validar::validar_registro;
use anyhow::{Context, Result};
use serde_json::{json, Value};
use std::collections::{BTreeSet, HashMap};
use std::path::{Path, PathBuf};

/// El repo git y las carpetas publicables de este editor.
pub fn repo(st: &Store) -> Result<Repo> {
    let raiz = raiz_editor(st);
    let cliente = st
        .graficos
        .as_ref()
        .map(|g| g.salida.clone())
        .unwrap_or_else(|| raiz.join("cliente-editado"));
    Repo::abrir(&raiz, &[st.salida.as_path(), cliente.as_path()])
}

fn rel_minus(raiz: &Path, p: &Path) -> Option<String> {
    let r = p.strip_prefix(raiz).ok()?;
    Some(r.to_string_lossy().replace('\\', "/").to_lowercase())
}

/// Errores de validación de un documento (registro por registro, más el archivo entero y la
/// prueba de carga con los lectores del servidor).
fn errores_doc(st: &Store, id: &str, doc: &Doc) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let Ok(d) = def(id) else { return out };
    // Sin los gráficos del cliente: si un número de gráfico existe depende de lo que haya en
    // Cliente/ y cliente-editado/ en esta PC (el editor ya lo avisa al guardar); el pipeline no
    // lo revisa, así que tampoco frena la publicación.
    let ctx = crate::validar::Contexto {
        existentes: None,
        ..st.contexto()
    };
    if let Some(t) = d.tipo {
        // Una sola pasada por las secciones (buscar cada una por nombre recorre el archivo).
        let mut secs: HashMap<String, SecInfo> = HashMap::new();
        for si in doc.secciones() {
            secs.entry(si.nombre.to_uppercase()).or_insert(si);
        }
        for r in registros(doc, d) {
            if !r.cargado {
                continue;
            }
            let Some(si) = secs.get(&r.seccion.to_uppercase()) else { continue };
            let pares: Vec<(String, String)> =
                doc.entradas(si).into_iter().map(|(_, e)| (e.clave, e.valor)).collect();
            for p in validar_registro(t, &pares, &ctx) {
                if p.nivel == "error" {
                    out.insert(format!("{} [{}] {}: {}", d.rel, r.seccion, p.clave, p.msg));
                }
            }
        }
    }
    if let Some(ps) = crate::api::validar_archivo(id, doc) {
        for p in ps.into_iter().filter(|p| p.nivel == "error") {
            out.insert(format!("{} {}: {}", d.rel, p.clave, p.msg));
        }
    }
    for m in crate::api::prueba_carga(id, doc) {
        out.insert(format!("{}: {m}", d.rel));
    }
    out
}

/// Validación antes de publicar: en cada archivo editado, los errores que **agrega** la
/// edición respecto del original de `Servidor/` (lo que ya venía mal no frena, igual que el
/// pipeline), y `revisar_datos.py` si hay Python.
pub fn validar_publicacion(st: &Store, raiz: &Path, archivos: &[ArchivoCambiado]) -> Validacion {
    let mut v = Validacion::default();
    let cambiados: BTreeSet<String> = archivos
        .iter()
        .filter(|a| a.estado != "borrado")
        .map(|a| a.ruta.to_lowercase())
        .collect();
    for a in &st.archivos {
        let Some(rel) = rel_minus(raiz, &a.destino) else { continue };
        if !cambiados.contains(&rel) {
            continue;
        }
        let Some(doc) = &a.doc else {
            v.errores.push(format!("{}: {}", a.def.rel, a.error.clone().unwrap_or_default()));
            continue;
        };
        let original = std::fs::read(ao_data::DataPaths::new(&st.repo, &st.repo).data(a.def.rel))
            .map(|b| Doc::parse(&b))
            .ok();
        let antes = original
            .as_ref()
            .map(|o| errores_doc(st, a.def.id, o))
            .unwrap_or_default();
        for e in errores_doc(st, a.def.id, doc) {
            if !antes.contains(&e) {
                v.errores.push(e);
            }
        }
    }
    match revisar_con_python(raiz) {
        Some(Ok(_)) => v
            .avisos
            .push("revisar_datos.py (la revisión del pipeline): sin errores.".into()),
        Some(Err(salida)) => {
            let errs: Vec<String> = salida
                .lines()
                .filter_map(|l| l.strip_prefix("ERROR: "))
                .map(|l| format!("revisar_datos.py: {l}"))
                .collect();
            if errs.is_empty() {
                v.errores.push(format!(
                    "revisar_datos.py falló: {}",
                    salida.lines().rev().take(3).collect::<Vec<_>>().join(" / ")
                ));
            } else {
                v.errores.extend(errs);
            }
        }
        None => v.avisos.push(
            "No se corrió revisar_datos.py (no encontré Python): el pipeline la corre igual y \
             frena el despliegue si hay errores (mapas, Ciudades.Dat...)."
                .into(),
        ),
    }
    // Lo que las guías cuentan de un dato que cambió también frena el despliegue (D-560).
    v.errores.extend(revisar_al_dia(raiz));
    v
}

/// Raíz del repo según el editor (la carpeta de `Servidor/`), en la misma forma que las rutas
/// de los archivos abiertos.
fn raiz_editor(st: &Store) -> PathBuf {
    st.repo.parent().unwrap_or(Path::new(".")).to_path_buf()
}

pub fn revisar_publicar(st: &mut Store) -> Result<Value> {
    let r = repo(st)?;
    let raiz = raiz_editor(st);
    let rev = r.revisar(true, &|a| validar_publicacion(st, &raiz, a))?;
    Ok(json!({ "carpetas": r.carpetas, "revision": rev }))
}

pub fn publicar(st: &mut Store, b: &Value) -> Result<Value> {
    let r = repo(st)?;
    let raiz = raiz_editor(st);
    let msg = b["mensaje"].as_str().unwrap_or_default();
    let texto = b["novedad"].as_str().unwrap_or_default().trim();
    if texto.is_empty() && b["sin_novedades"].as_bool() != Some(true) {
        anyhow::bail!("Escribí la línea que van a leer los jugadores en Novedades, o marcá que no se nota jugando.");
    }
    let novedad = if texto.is_empty() { None } else { Some(Novedad::nueva(b["dia"].as_str().unwrap_or_default(), texto)?) };
    let p = r.publicar(msg, novedad.as_ref(), true, &|a| validar_publicacion(st, &raiz, a))?;
    Ok(json!(p))
}

pub fn actualizar(st: &mut Store) -> Result<Value> {
    let r = repo(st)?;
    let msg = r.actualizar()?;
    // Lo traído puede haber cambiado los archivos que el editor tiene abiertos.
    for d in DEFS {
        let _ = st.recargar(d.id);
    }
    Ok(json!({ "ok": true, "mensaje": msg }))
}

// ------------------------------------------------------------------ personajes

pub fn pj_lista(st: &Store) -> Result<Value> {
    let existe = st.charfiles.is_dir();
    let lista = if existe { personajes::listar(&st.charfiles)? } else { Vec::new() };
    Ok(json!({
        "carpeta": st.charfiles.display().to_string(),
        "existe": existe,
        "personajes": lista,
        "listas": personajes::listas(),
    }))
}

/// Objetos (número, nombre, ícono), hechizos y NPCs para los selectores.
pub fn pj_catalogo(st: &Store) -> Result<Value> {
    let mut objetos = Vec::new();
    if let Ok(doc) = st.doc("objetos") {
        let d = def("objetos")?;
        let mut grh: HashMap<String, i64> = HashMap::new();
        for si in doc.secciones() {
            let g = doc
                .entradas(&si)
                .into_iter()
                .find(|(_, e)| e.clave.trim().eq_ignore_ascii_case("GrhIndex"))
                .map(|(_, e)| vb6compat::strings::val(&e.valor) as i64)
                .unwrap_or(0);
            grh.entry(si.nombre.to_uppercase()).or_insert(g);
        }
        for r in registros(doc, d).into_iter().filter(|r| r.cargado && !r.borrado) {
            let g = grh.get(&r.seccion.to_uppercase()).copied().unwrap_or(0);
            objetos.push(json!([r.num, r.nombre, g]));
        }
    }
    let lista = |id: &str| -> Vec<Value> {
        let (Ok(doc), Ok(d)) = (st.doc(id), def(id)) else { return Vec::new() };
        registros(doc, d)
            .into_iter()
            .filter(|r| r.cargado && !r.borrado)
            .map(|r| json!([r.num, r.nombre]))
            .collect()
    };
    let ciudades: Vec<Value> = ao_data::ciudades::load_ciudades_from(&{
        let ed = st.salida.join("Dat/Ciudades.Dat");
        if ed.exists() {
            ed
        } else {
            ao_data::DataPaths::new(&st.repo, &st.repo).data("Dat/Ciudades.Dat")
        }
    })
    .into_iter()
    .enumerate()
    .map(|(i, c)| json!([i + 1, c.nombre]))
    .collect();
    Ok(json!({
        "objetos": objetos,
        "hechizos": lista("hechizos"),
        "npcs": lista("npcs"),
        "ciudades": ciudades,
    }))
}

pub fn pj_abrir(st: &Store, nombre: &str) -> Result<Value> {
    Ok(json!(personajes::abrir(&st.charfiles, nombre)?))
}

pub fn pj_guardar(st: &mut Store, b: &Value) -> Result<Value> {
    let nombre = b["nombre"].as_str().unwrap_or_default();
    let version = b["version"].as_str().unwrap_or_default();
    let ficha: Ficha =
        serde_json::from_value(b["ficha"].clone()).context("datos del personaje inválidos")?;
    let ctx = st.contexto();
    let cat = Catalogo {
        objeto_existe: &|n| ctx.objs.contains_key(&(n as i32)),
        hechizo_existe: &|n| ctx.hechizos.contains_key(&(n as i32)),
    };
    Ok(json!(personajes::guardar(&st.charfiles, nombre, version, &ficha, &cat)?))
}

pub fn pj_carpeta(st: &mut Store, b: &Value) -> Result<Value> {
    let c = PathBuf::from(b["carpeta"].as_str().unwrap_or_default().trim());
    if !c.is_dir() {
        anyhow::bail!("no existe la carpeta {}", c.display());
    }
    st.charfiles = c;
    pj_lista(st)
}
