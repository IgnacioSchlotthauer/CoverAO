//! API JSON que usa la página web.

use crate::campos::{self, buscar};
use crate::inidoc::{clasificar, parece_numero, Clase, Doc};
use crate::store::{self, cantidad_init, cuerpo_para_copiar, def, pares, registros, Cambio, Store};
use crate::validar::{validar_registro, validar_valor, Problema, TipoReg};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::collections::HashMap;

pub struct Respuesta {
    pub status: u16,
    pub tipo: &'static str,
    pub cuerpo: Vec<u8>,
}

impl Respuesta {
    fn json(v: Value) -> Self {
        Respuesta {
            status: 200,
            tipo: "application/json; charset=utf-8",
            cuerpo: v.to_string().into_bytes(),
        }
    }
    fn error(status: u16, msg: &str) -> Self {
        Respuesta {
            status,
            tipo: "application/json; charset=utf-8",
            cuerpo: json!({ "error": msg }).to_string().into_bytes(),
        }
    }
    fn binario(tipo: &'static str, cuerpo: Vec<u8>) -> Self {
        Respuesta {
            status: 200,
            tipo,
            cuerpo,
        }
    }
    fn estatico(tipo: &'static str, s: &'static str) -> Self {
        Respuesta {
            status: 200,
            tipo,
            cuerpo: s.as_bytes().to_vec(),
        }
    }
}

const INDEX: &str = include_str!("../web/index.html");
const APP_JS: &str = include_str!("../web/app.js");
const ESTILO: &str = include_str!("../web/estilo.css");

fn decodificar_url(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                let hex = |c: u8| (c as char).to_digit(16);
                match (hex(b[i + 1]), hex(b[i + 2])) {
                    (Some(h), Some(l)) => {
                        out.push((h * 16 + l) as u8);
                        i += 2;
                    }
                    _ => out.push(b'%'),
                }
            }
            x => out.push(x),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn query(q: &str) -> HashMap<String, String> {
    q.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((k, v)) => (decodificar_url(k), decodificar_url(v)),
            None => (decodificar_url(p), String::new()),
        })
        .collect()
}

/// Punto de entrada: método, URL (con query) y cuerpo.
pub fn manejar(st: &mut Store, metodo: &str, url: &str, cuerpo: &[u8]) -> Respuesta {
    let (ruta, q) = url.split_once('?').unwrap_or((url, ""));
    let q = query(q);
    match (metodo, ruta) {
        ("GET", "/") | ("GET", "/index.html") => {
            return Respuesta::estatico("text/html; charset=utf-8", INDEX)
        }
        ("GET", "/app.js") => return Respuesta::estatico("text/javascript; charset=utf-8", APP_JS),
        ("GET", "/estilo.css") => return Respuesta::estatico("text/css; charset=utf-8", ESTILO),
        ("GET", "/api/grh") | ("GET", "/api/equipado") => {
            let n = q.get("n").map(|x| vb6compat::strings::val(x) as i32).unwrap_or(0);
            let png = st.graficos.as_mut().and_then(|g| {
                if ruta == "/api/grh" {
                    g.png_grh(n)
                } else {
                    g.png_equipado(q.get("tipo").map(String::as_str).unwrap_or(""), n)
                }
            });
            return match png {
                Some(b) => Respuesta::binario("image/png", b),
                None => Respuesta::error(404, "no hay gráfico"),
            };
        }
        _ => {}
    }
    let body: Value = if metodo == "POST" {
        match serde_json::from_slice(cuerpo) {
            Ok(v) => v,
            Err(e) => return Respuesta::error(400, &format!("JSON inválido: {e}")),
        }
    } else {
        Value::Null
    };
    let r = match (metodo, ruta) {
        ("GET", "/api/estado") => estado(st),
        ("GET", "/api/campos") => Ok(json!({
            "npcs": campos::NPC, "objetos": campos::OBJ, "hechizos": campos::HECHIZO,
            "fichas": crate::fichas::FICHAS, "comunes": crate::fichas::COMUNES,
            "tipos_sin_uso": crate::fichas::TIPOS_SIN_USO,
            "tipos_obj": campos::TIPOS_OBJ,
        })),
        ("GET", "/api/graficos") => graficos_lista(st, &q),
        ("GET", "/api/galeria") => galeria(st, &q),
        ("POST", "/api/grafico-nuevo") => grafico_nuevo(st, &body),
        ("POST", "/api/agregar-a-npc") => agregar_a_npc(st, &body),
        ("GET", "/api/lista") => lista(st, &q),
        ("GET", "/api/registro") => registro(st, &q),
        ("GET", "/api/archivo") => archivo(st, &q),
        ("GET", "/api/balance") => balance(st),
        ("GET", "/api/gms") => gms(st),
        ("GET", "/api/faccion") => faccion(st),
        ("POST", "/api/faccion") => guardar_faccion(st, &body),
        ("GET", "/api/cambios") => Ok(json!(st.cambios)),
        ("POST", "/api/guardar") => guardar(st, &body),
        ("POST", "/api/nuevo") => nuevo(st, &body),
        ("POST", "/api/borrado") => borrado(st, &body),
        ("POST", "/api/gms") => guardar_gms(st, &body),
        ("GET", "/api/publicar") => crate::herramientas::revisar_publicar(st),
        ("POST", "/api/publicar") => crate::herramientas::publicar(st, &body),
        ("POST", "/api/publicar/actualizar") => crate::herramientas::actualizar(st),
        ("GET", "/api/pj/lista") => crate::herramientas::pj_lista(st),
        ("GET", "/api/pj/catalogo") => crate::herramientas::pj_catalogo(st),
        ("GET", "/api/pj") => crate::herramientas::pj_abrir(st, s(&q, "nombre").unwrap_or("")),
        ("POST", "/api/pj/guardar") => crate::herramientas::pj_guardar(st, &body),
        ("POST", "/api/pj/carpeta") => crate::herramientas::pj_carpeta(st, &body),
        ("POST", "/api/recargar") => {
            let id = body["archivo"].as_str().unwrap_or_default();
            st.recargar(id).map(|_| json!({"ok": true}))
        }
        _ => return Respuesta::error(404, "no existe"),
    };
    match r {
        Ok(v) => Respuesta::json(v),
        Err(e) => Respuesta::error(400, &format!("{e:#}")),
    }
}

fn s<'a>(q: &'a HashMap<String, String>, k: &str) -> Result<&'a str> {
    q.get(k)
        .map(String::as_str)
        .with_context(|| format!("falta el parámetro {k}"))
}

fn estado(st: &Store) -> Result<Value> {
    let archivos: Vec<Value> = st
        .archivos
        .iter()
        .map(|a| {
            json!({
                "id": a.def.id,
                "rel": a.def.rel,
                "titulo": a.def.titulo,
                "origen": a.origen.display().to_string(),
                "destino": a.destino.display().to_string(),
                "codificacion": a.doc.as_ref().map(|d| d.codif.nombre()),
                "error": a.error,
                "guardado": a.guardado_en_sesion,
                "recarga": a.def.recarga,
            })
        })
        .collect();
    Ok(json!({
        "repo": st.repo.display().to_string(),
        "salida": st.salida.display().to_string(),
        "en_repo": st.en_repo,
        "archivos": archivos,
        "cambios": st.cambios.len(),
        "graficos": match &st.graficos {
            Some(g) => json!({
                "ok": true,
                "cliente": g.cliente.display().to_string(),
                "salida": g.salida.display().to_string(),
                "nuevos": g.nuevos.len(),
                "armas": g.existentes.armas,
                "cascos": g.existentes.cascos,
                "escudos": g.existentes.escudos,
                "cuerpos": g.existentes.cuerpos,
            }),
            None => json!({"ok": false, "error": st.graficos_error}),
        },
    }))
}

fn lista(st: &Store, q: &HashMap<String, String>) -> Result<Value> {
    let id = s(q, "archivo")?;
    let d = def(id)?;
    let doc = st.doc(id)?;
    Ok(json!({
        "registros": registros(doc, d),
        "cantidad": cantidad_init(doc, d),
        "clave_cantidad": d.cantidad,
    }))
}

fn seccion_de(doc: &Doc, d: &store::Def, q: &HashMap<String, String>) -> Result<String> {
    if let Some(sec) = q.get("seccion") {
        return Ok(sec.clone());
    }
    let num = s(q, "num")?;
    let pre = d
        .prefijo
        .context("este archivo no tiene registros numerados")?;
    let nombre = format!("{pre}{}", num.trim());
    match doc.seccion(&nombre) {
        Some(x) => Ok(x.nombre),
        None => bail!("no existe [{nombre}]"),
    }
}

fn registro(st: &Store, q: &HashMap<String, String>) -> Result<Value> {
    let id = s(q, "archivo")?;
    let d = def(id)?;
    let doc = st.doc(id)?;
    let sec = seccion_de(doc, d, q)?;
    let si = doc.seccion(&sec).context("no existe la sección")?;
    let ents: Vec<Value> = doc
        .entradas(&si)
        .into_iter()
        .map(|(i, e)| {
            json!({
                "linea": i + 1,
                "clave": e.clave,
                "valor": e.valor,
                "comentario": e.comentario(),
            })
        })
        .collect();
    // Comentarios dentro de la sección (p.ej. el nombre del objeto sobre cada Obj#).
    let comentarios: Vec<Value> = (si.cab + 1..si.fin)
        .filter_map(|i| {
            let t = doc.lineas[i].texto.trim();
            (t.starts_with('\'') && !t.starts_with(crate::inidoc::MARCA_BORRADO))
                .then(|| json!({"linea": i + 1, "texto": t}))
        })
        .collect();
    let problemas = match d.tipo {
        Some(t) => validar_registro(t, &pares(doc, &sec), &st.contexto()),
        None => Vec::new(),
    };
    let reg = registros(doc, d)
        .into_iter()
        .find(|r| r.seccion == si.nombre);
    let usos = reg
        .as_ref()
        .map(|r| usos(st, d.id, r.num))
        .unwrap_or_default();
    Ok(json!({
        "usos": usos,
        "seccion": si.nombre,
        "cabecera": doc.lineas[si.cab].texto,
        "linea": si.cab + 1,
        "borrado": doc.esta_borrado(&si),
        "entradas": ents,
        "comentarios": comentarios,
        "problemas": problemas,
        "registro": reg,
    }))
}

/// Dónde se usa un objeto, hechizo o NPC (para no romper referencias).
fn usos(st: &Store, id: &str, num: i32) -> Vec<String> {
    let mut out = Vec::new();
    let up = vb6compat::strings::ucase;
    // (archivo donde buscar, patrón de clave, cómo leer el número, descripción)
    let busquedas: &[(&str, &str, bool, &str)] = match id {
        "objetos" => &[
            ("npcs", "Obj#", true, "lo vende o lo puede tirar"),
            ("objetos", "IndexAbierta", false, "IndexAbierta"),
            ("objetos", "IndexCerrada", false, "IndexCerrada"),
            ("objetos", "IndexCerradaLlave", false, "IndexCerradaLlave"),
            ("objetos", "LingoteIndex", false, "LingoteIndex"),
            ("objetos", "MineralIndex", false, "MineralIndex"),
        ],
        "hechizos" => &[
            ("npcs", "Sp#", false, "lo lanza"),
            ("objetos", "HechizoIndex", false, "pergamino que lo enseña"),
        ],
        "npcs" => &[
            ("hechizos", "NumNpc", false, "lo invoca"),
            ("npcs", "CI#", false, "entrenador que lo invoca"),
            ("invokar", "NI#", false, "lista de Invokar.dat"),
        ],
        _ => &[],
    };
    for &(arch, patron, par, que) in busquedas {
        let Ok(doc) = st.doc(arch) else { continue };
        let Ok(dd) = def(arch) else { continue };
        for si in doc.secciones() {
            let hit = doc.entradas(&si).into_iter().any(|(_, e)| {
                campos::coincide(patron, &e.clave) && {
                    let v = if par {
                        vb6compat::strings::read_field(1, &e.valor, b'-')
                    } else {
                        e.valor.clone()
                    };
                    vb6compat::strings::val(&v) as i32 == num
                }
            });
            if !hit {
                continue;
            }
            let nombre = doc
                .valor(
                    &si.nombre,
                    if arch == "hechizos" { "Nombre" } else { "Name" },
                )
                .unwrap_or_default();
            let tit = match dd.prefijo {
                Some(_) => format!("[{}] {}", si.nombre, nombre.trim()),
                None => format!("{} [{}]", dd.rel, si.nombre),
            };
            out.push(format!("{tit}: {que}"));
            if out.len() >= 200 {
                return out;
            }
        }
    }
    if id == "objetos" {
        if let Ok(doc) = st.doc("server") {
            if let Some(si) = doc.seccion("INIT") {
                for (_, e) in doc.entradas(&si) {
                    if parece_numero(&e.valor)
                        && vb6compat::strings::val(&e.valor) as i32 == num
                        && ["ARMADURA", "TUNICA", "VESTIMENTA", "SACERDOTE"]
                            .iter()
                            .any(|p| up(&e.clave).contains(p))
                    {
                        out.push(format!("Server.ini [INIT] {}: objeto de facción", e.clave));
                    }
                }
            }
        }
    }
    out
}

fn archivo(st: &Store, q: &HashMap<String, String>) -> Result<Value> {
    let id = s(q, "archivo")?;
    let doc = st.doc(id)?;
    let secs: Vec<Value> = doc
        .secciones()
        .into_iter()
        .map(|si| {
            let ents: Vec<Value> = doc
                .entradas(&si)
                .into_iter()
                .map(|(i, e)| {
                    json!({"linea": i + 1, "clave": e.clave, "valor": e.valor,
                           "comentario": e.comentario()})
                })
                .collect();
            // Texto suelto dentro de la sección (ayudas como en [DISTRIBUCION]).
            let notas: Vec<String> = (si.cab + 1..si.fin)
                .filter_map(|i| {
                    let t = doc.lineas[i].texto.trim();
                    (!t.is_empty() && !matches!(clasificar(t), Clase::Entrada(_)))
                        .then(|| t.trim_start_matches('\'').trim().to_string())
                })
                .filter(|t| !t.is_empty() && t.chars().any(char::is_alphanumeric))
                .collect();
            json!({"nombre": si.nombre, "linea": si.cab + 1, "entradas": ents, "notas": notas})
        })
        .collect();
    Ok(json!({ "secciones": secs }))
}

/// Valida un cambio en un archivo sin tabla de campos: si antes era un número, tiene que
/// seguir siéndolo.
fn validar_generico(clave: &str, antes: Option<&str>, v: &str) -> Vec<Problema> {
    let mut out = Vec::new();
    if antes.map(parece_numero).unwrap_or(false) && !v.trim().is_empty() {
        if v.contains(',') {
            out.push(Problema {
                clave: clave.into(),
                nivel: "error",
                msg: "usá punto para los decimales (0.5), no coma".into(),
            });
        } else if !parece_numero(v) {
            out.push(Problema {
                clave: clave.into(),
                nivel: "error",
                msg: format!("«{v}» no es un número"),
            });
        }
    }
    out
}

fn texto_valido(clave: &str, v: &str) -> Result<()> {
    if v.contains(['\r', '\n']) {
        bail!("{clave}: el valor no puede tener saltos de línea");
    }
    Ok(())
}

fn clave_valida(clave: &str) -> Result<()> {
    let c = clave.trim();
    if c.is_empty() || c.contains(['=', '[', ']', '\r', '\n']) || c.starts_with(['\'', ';']) {
        bail!("nombre de clave inválido: «{clave}»");
    }
    Ok(())
}

/// Validaciones de un archivo entero sin registros numerados (D-254): `Balance.dat` (clases y
/// razas). `None` si el archivo no tiene.
pub(crate) fn validar_archivo(id: &str, doc: &Doc) -> Option<Vec<Problema>> {
    match id {
        "balance" => Some(crate::validar::validar_balance(&|s, k| doc.valor(s, k))),
        _ => None,
    }
}

/// Prueba de carga con los mismos lectores del servidor.
pub(crate) fn prueba_carga(id: &str, doc: &Doc) -> Vec<String> {
    let texto = doc.texto();
    let mut out = Vec::new();
    match id {
        "objetos" => {
            let db = ao_data::objs::load_objs_from(&vb6compat::ini::IniReader::parse(&texto));
            if let Some((i, e)) = db.error {
                out.push(format!(
                    "Ojo: el juego cortaría la carga de objetos en el objeto {i} ({e:?}). \
                     Los objetos desde ese número no existirían."
                ));
            }
        }
        "hechizos" => {
            let db = ao_data::spells::load_spells_from(&vb6compat::ini::IniReader::parse(&texto));
            if let Some((i, e)) = db.error {
                out.push(format!(
                    "Ojo: el juego cortaría la carga de hechizos en el hechizo {i} ({e:?})."
                ));
            }
        }
        "balance" => {
            let mut b = ao_data::balance::Balance::default();
            if let Err(e) = ao_data::balance::load_balance_from(
                &vb6compat::ini::ProfileFile::parse(&texto),
                &mut b,
            ) {
                out.push(format!("Ojo: el juego no podría leer Balance.dat ({e:?})."));
            }
        }
        "quests" => {
            // D-190: lo mismo que lee el servidor al arrancar.
            let db = ao_data::quests::load_quests_from(&vb6compat::ini::ProfileFile::parse(&texto));
            out.extend(db.problemas.iter().map(|p| format!("Ojo (Quests.dat): {p}")));
        }
        "tutorial" => {
            // D-562: lo mismo que lee el servidor al arrancar.
            let t = ao_data::tutorial::load_tutorial_from(&vb6compat::ini::ProfileFile::parse(&texto));
            out.extend(t.problemas.iter().map(|p| format!("Ojo (Tutorial.dat): {p}")));
        }
        "niveles" => {
            if ao_data::niveles::load_niveles_from(&vb6compat::ini::ProfileFile::parse(&texto)).is_none() {
                out.push("Ojo: falta algún nivel (van Nivel1 a Nivel59, mayores que 0): el juego usaría la curva original.".into());
            }
        }
        "dropglobal" => {
            if ao_data::drop_global::load_drop_global_from(&vb6compat::ini::ProfileFile::parse(&texto)).is_none() {
                out.push("Ojo: así ninguna criatura suelta nada de esta lista (hace falta un [DROP1] con UnaCada y Objetos).".into());
            }
        }
        "server" => {
            if let Err(e) = ao_data::server_ini::ServerIni::from_profile(
                &vb6compat::ini::ProfileFile::parse(&texto),
                &|_| None,
            ) {
                out.push(format!("Ojo: el juego no podría leer Server.ini ({e:?})."));
            }
        }
        _ => {}
    }
    out
}

fn guardar(st: &mut Store, b: &Value) -> Result<Value> {
    let id = b["archivo"].as_str().context("falta archivo")?;
    let d = def(id)?;
    let sec = b["seccion"].as_str().context("falta seccion")?.to_string();
    let mut cambios: Vec<(String, String)> = Vec::new();
    if let Some(arr) = b["cambios"].as_array() {
        for x in arr {
            let k = x[0].as_str().context("cambio inválido")?.trim().to_string();
            let v = x[1].as_str().context("cambio inválido")?.to_string();
            clave_valida(&k)?;
            texto_valido(&k, &v)?;
            cambios.push((k, v));
        }
    }
    let quitar: Vec<String> = b["quitar"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();

    let doc = st.doc(id)?;
    let si = doc
        .seccion(&sec)
        .with_context(|| format!("no existe la sección [{sec}]"))?;
    let antes = pares(doc, &si.nombre);
    let ctx = st.contexto();
    let mut problemas = Vec::new();
    for (k, v) in &cambios {
        let viejo = antes
            .iter()
            .find(|(x, _)| vb6compat::strings::ucase(x) == vb6compat::strings::ucase(k))
            .map(|(_, v)| v.as_str());
        if viejo == Some(v.as_str()) {
            continue;
        }
        match d.tipo.and_then(|t| buscar(t.tabla(), k)) {
            Some(c) => problemas.extend(validar_valor(c, k, v, &ctx)),
            None => problemas.extend(validar_generico(k, viejo, v)),
        }
    }
    if problemas.iter().any(|p| p.nivel == "error") {
        return Ok(json!({"ok": false, "problemas": problemas}));
    }
    // D-134: no se guarda un cambio que deja el registro con un error que antes no tenía
    // (por ejemplo, un arma sin daño máximo o un ícono que no existe en el cliente).
    if let Some(t) = d.tipo {
        let mut copia = doc.clone();
        for k in &quitar {
            copia.quitar(&si.nombre, k);
        }
        for (k, v) in &cambios {
            copia.set(&si.nombre, k, v)?;
        }
        let viejos = validar_registro(t, &antes, &ctx);
        let nuevos: Vec<Problema> = validar_registro(t, &pares(&copia, &si.nombre), &ctx)
            .into_iter()
            .filter(|p| p.nivel == "error" && !viejos.contains(p))
            .collect();
        if !nuevos.is_empty() {
            problemas.extend(nuevos);
            return Ok(json!({"ok": false, "problemas": problemas}));
        }
    }
    // D-254: lo mismo para los archivos que se validan enteros (Balance.dat).
    if d.tipo.is_none() {
        if let Some(viejos) = validar_archivo(id, doc) {
            let mut copia = doc.clone();
            for k in &quitar {
                copia.quitar(&si.nombre, k);
            }
            for (k, v) in &cambios {
                copia.set(&si.nombre, k, v)?;
            }
            let nuevos: Vec<Problema> = validar_archivo(id, &copia)
                .unwrap_or_default()
                .into_iter()
                .filter(|p| p.nivel == "error" && !viejos.contains(p))
                .collect();
            if !nuevos.is_empty() {
                problemas.extend(nuevos);
                return Ok(json!({"ok": false, "problemas": problemas}));
            }
        }
    }
    let nombre = si.nombre.clone();
    let mut log = Vec::new();
    let tocadas = st.modificar(id, |doc| {
        let mut n = 0;
        for k in &quitar {
            let viejo = doc.valor(&nombre, k);
            let q = doc.quitar(&nombre, k);
            if q > 0 {
                n += q;
                log.push((k.clone(), viejo, None));
            }
        }
        for (k, v) in &cambios {
            let viejo = doc.valor(&nombre, k);
            if doc.set(&nombre, k, v)? {
                n += 1;
                log.push((k.clone(), viejo, Some(v.clone())));
            }
        }
        Ok(n)
    })?;
    for (k, a, dsp) in log {
        st.cambios.push(Cambio {
            archivo: d.rel.into(),
            seccion: nombre.clone(),
            clave: k,
            antes: a,
            despues: dsp,
        });
    }
    let doc = st.doc(id)?;
    let despues = match d.tipo {
        Some(t) => validar_registro(t, &pares(doc, &nombre), &st.contexto()),
        None => validar_archivo(id, doc).unwrap_or_default(),
    };
    let a = st.archivo(id)?;
    let todos: Vec<Problema> = problemas.into_iter().chain(despues).collect();
    Ok(json!({
        "ok": true,
        "lineas_cambiadas": tocadas,
        "problemas": todos,
        "carga": prueba_carga(id, doc),
        "escrito_en": a.destino.display().to_string(),
    }))
}

fn nuevo(st: &mut Store, b: &Value) -> Result<Value> {
    let id = b["archivo"].as_str().context("falta archivo")?;
    let d = def(id)?;
    let pre = d
        .prefijo
        .context("este archivo no tiene registros numerados")?;
    let doc = st.doc(id)?;
    let regs = registros(doc, d);
    let num: i32 = match d.cantidad {
        Some(_) => {
            // Objetos y hechizos: tiene que ser el siguiente a la cantidad de [INIT].
            let n = cantidad_init(doc, d).unwrap_or(0) + 1;
            if doc.seccion(&format!("{pre}{n}")).is_some() {
                bail!(
                    "ya existe [{pre}{n}] en el archivo pero el juego no lo carga; editá ese \
                     y subí {} en [INIT] a mano desde \"Otros archivos\"",
                    d.cantidad.unwrap_or_default()
                );
            }
            n
        }
        None => match b["num"].as_i64() {
            Some(n) => {
                if !(1..=32767).contains(&n) {
                    bail!("el número tiene que estar entre 1 y 32767");
                }
                n as i32
            }
            None => regs.iter().map(|r| r.num).max().unwrap_or(0) + 1,
        },
    };
    if doc.seccion(&format!("{pre}{num}")).is_some() {
        bail!("ya existe [{pre}{num}]");
    }
    let plantilla = match b["plantilla"].as_str() {
        Some(p) if d.tipo == Some(TipoReg::Obj) => {
            Some(crate::fichas::ficha_por_id(p).with_context(|| format!("tipo de objeto desconocido: {p}"))?)
        }
        _ => None,
    };
    let nombre_nuevo = b["nombre"].as_str().map(str::trim).filter(|x| !x.is_empty());
    if let Some(n) = nombre_nuevo {
        texto_valido("Name", n)?;
    }
    let mut cuerpo = match b["copiar_de"].as_i64() {
        _ if plantilla.is_some() => {
            let f = plantilla.expect("plantilla");
            let mut v = vec![format!("Name={}", nombre_nuevo.unwrap_or(f.nombre))];
            v.extend(f.plantilla.iter().map(|(k, x)| format!("{k}={x}")));
            v
        }
        Some(src) => {
            let sec = format!("{pre}{src}");
            if doc.seccion(&sec).is_none() {
                bail!("no existe [{sec}] para copiar");
            }
            cuerpo_para_copiar(doc, &sec)
        }
        None => match d.tipo {
            Some(TipoReg::Hechizo) => vec!["Nombre=Hechizo nuevo".into()],
            _ if d.id == "quests" => vec!["Nombre=Misión nueva".into()],
            _ => vec!["Name=Nuevo".into()],
        },
    };
    // Renombrar la copia.
    let clave_nombre = if d.tipo == Some(TipoReg::Hechizo) || d.id == "quests" {
        "Nombre"
    } else {
        "Name"
    };
    for l in cuerpo.iter_mut() {
        if let Clase::Entrada(e) = clasificar(l) {
            if e.clave.eq_ignore_ascii_case(clave_nombre)
                && b["copiar_de"].is_i64()
                && plantilla.is_none()
            {
                let nom = match nombre_nuevo {
                    Some(n) => n.to_string(),
                    None => format!("{} (copia)", e.valor.trim()),
                };
                *l = e.texto_con(&nom);
                break;
            }
        }
    }
    let cab = format!("[{pre}{num}]");
    let clave_cant = d.cantidad;
    st.modificar(id, |doc| {
        doc.agregar_seccion(&cab, cuerpo);
        if let Some(k) = clave_cant {
            doc.set("INIT", k, &num.to_string())?;
        }
        Ok(())
    })?;
    st.cambios.push(Cambio {
        archivo: d.rel.into(),
        seccion: format!("{pre}{num}"),
        clave: "(registro nuevo)".into(),
        antes: None,
        despues: match plantilla {
            Some(f) => Some(format!("{} nuevo", f.nombre)),
            None => b["copiar_de"]
                .as_i64()
                .map(|n| format!("copia de {pre}{n}"))
                .or(Some("vacío".into())),
        },
    });
    Ok(json!({"ok": true, "num": num, "seccion": format!("{pre}{num}")}))
}

// ------------------------------------------------------------------------------------------
// Gráficos (D-132, D-133)
// ------------------------------------------------------------------------------------------

fn graficos_lista(st: &Store, q: &HashMap<String, String>) -> Result<Value> {
    let g = st
        .graficos
        .as_ref()
        .with_context(|| st.graficos_error.clone().unwrap_or_default())?;
    let desde = q.get("desde").map(|x| vb6compat::strings::val(x) as i32).unwrap_or(1);
    let cant = q
        .get("cant")
        .map(|x| vb6compat::strings::val(x) as usize)
        .unwrap_or(120)
        .clamp(1, 500);
    let lista = g.listar(
        desde,
        cant,
        q.get("iconos").is_some_and(|x| x == "1"),
        q.get("nuevos").is_some_and(|x| x == "1"),
    );
    Ok(json!({ "graficos": lista }))
}

/// Valores de `clave` (`GrhIndex`, `Anim`, `NumRopaje`) que ya usan los objetos (de la ficha
/// `ficha`, si se pasa), con los nombres de los objetos que los usan: para elegir "como el de
/// tal objeto".
fn galeria(st: &Store, q: &HashMap<String, String>) -> Result<Value> {
    let clave = s(q, "clave")?;
    let ficha = q.get("ficha").and_then(|f| crate::fichas::ficha_por_id(f));
    let filtro = q.get("q").map(|x| x.to_lowercase()).unwrap_or_default();
    let doc = st.doc("objetos")?;
    let d = def("objetos")?;
    let mut por_valor: std::collections::BTreeMap<i32, Vec<String>> = Default::default();
    for r in registros(doc, d) {
        if !r.cargado || r.borrado {
            continue;
        }
        let p = pares(doc, &r.seccion);
        let get = |k: &str| {
            p.iter()
                .find(|(x, _)| x.eq_ignore_ascii_case(k))
                .map(|(_, v)| vb6compat::strings::val(v).round() as i32)
        };
        if let Some(f) = ficha {
            if get("ObjType").unwrap_or(0) != f.tipo {
                continue;
            }
            if let Some(sub) = f.subtipo {
                let s2 = get("SubTipo").unwrap_or(0).clamp(0, 255) as u8;
                if (if s2 <= 2 { s2 } else { 0 }) != sub {
                    continue;
                }
            }
        }
        let Some(v) = get(clave).filter(|v| *v > 0) else { continue };
        let nombre = format!("#{} {}", r.num, r.nombre.trim());
        if !filtro.is_empty() && !nombre.to_lowercase().contains(&filtro) && v.to_string() != filtro {
            continue;
        }
        por_valor.entry(v).or_default().push(nombre);
    }
    let items: Vec<Value> = por_valor
        .into_iter()
        .take(600)
        .map(|(v, objs)| json!({"valor": v, "objetos": objs}))
        .collect();
    Ok(json!({ "items": items }))
}

fn grafico_nuevo(st: &mut Store, b: &Value) -> Result<Value> {
    let nombre = b["nombre"].as_str().unwrap_or_default().trim().to_string();
    texto_valido("nombre", &nombre)?;
    let datos = crate::graficos::base64(b["imagen"].as_str().context("falta la imagen")?)?;
    let g = st
        .graficos
        .as_mut()
        .with_context(|| format!("no se pueden agregar gráficos: {}", st.graficos_error.clone().unwrap_or_default()))?;
    let n = g.alta_icono(&datos, &nombre)?;
    let salida = g.salida.display().to_string();
    st.cambios.push(Cambio {
        archivo: format!("cliente-editado/{}", ao_recursos::nuevos::LISTA),
        seccion: format!("Gráfico {}", n.grh),
        clave: "(gráfico nuevo)".into(),
        antes: None,
        despues: Some(format!("Graficos/{}.bmp {}×{} {}", n.archivo, n.ancho, n.alto, n.nombre)),
    });
    Ok(json!({"ok": true, "grh": n.grh, "archivo": n.archivo, "ancho": n.ancho, "alto": n.alto,
              "escrito_en": salida}))
}

/// Pone un objeto a la venta en un comerciante o como drop de una criatura: agrega
/// `ObjN=obj-cantidad[-probabilidad]` al NPC y sube `NROITEMS`.
fn agregar_a_npc(st: &mut Store, b: &Value) -> Result<Value> {
    let npc = b["npc"].as_i64().context("falta el número de NPC")?;
    let obj = b["obj"].as_i64().context("falta el número de objeto")?;
    let cant = b["cantidad"].as_i64().unwrap_or(1);
    let prob = b["prob"].as_i64();
    if !(1..=10_000).contains(&cant) {
        bail!("la cantidad tiene que estar entre 1 y 10000");
    }
    if let Some(p) = prob {
        if !(1..=100).contains(&p) {
            bail!("la probabilidad va en % (de 1 a 100)");
        }
    }
    let ctx = st.contexto();
    if !ctx.objs.contains_key(&(obj as i32)) {
        bail!("el objeto {obj} no existe o el juego no lo carga (¿guardaste el objeto nuevo?)");
    }
    let sec = format!("NPC{npc}");
    let doc = st.doc("npcs")?;
    let si = doc.seccion(&sec).with_context(|| format!("no existe el NPC {npc}"))?;
    let p = pares(doc, &si.nombre);
    let get = |k: &str| {
        p.iter()
            .find(|(x, _)| x.eq_ignore_ascii_case(k))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let n = vb6compat::strings::val(&get("NROITEMS")).max(0.0) as i64;
    // D-441: un comerciante llega a 50 con `[compat] tiendas_de_50`; el resto, 25 como el VB6.
    let comerciante = vb6compat::strings::val(&get("Comercia")) == 1.0;
    let tope = if comerciante { ao_data::consts::MAX_NPC_INVENTORY_SLOTS } else { ao_data::consts::MAX_INVENTORY_SLOTS };
    if n >= tope as i64 {
        bail!("ese NPC ya tiene {n} objetos (el máximo que lee el juego es {tope})");
    }
    for i in 1..=n {
        let l = get(&format!("Obj{i}"));
        if vb6compat::strings::val(&vb6compat::strings::read_field(1, &l, b'-')) as i64 == obj {
            bail!("ese NPC ya tiene el objeto {obj} en Obj{i} ({l}); cambialo desde la pestaña NPCs");
        }
    }
    let comercia = vb6compat::strings::val(&get("Comercia")) == 1.0;
    let atacable = vb6compat::strings::val(&get("Attackable")) != 0.0;
    let mut avisos = Vec::new();
    if !comercia && !atacable {
        avisos.push("Ese NPC no comercia ni se puede matar: el objeto no se va a ver en el juego.".to_string());
    }
    if comercia && prob.is_some() {
        avisos.push("Es comerciante: la probabilidad no se usa (lo vende siempre).".to_string());
    }
    let clave = format!("Obj{}", n + 1);
    let valor = match prob {
        Some(p) => format!("{obj}-{cant}-{p}"),
        None => format!("{obj}-{cant}"),
    };
    let anterior = doc.valor(&si.nombre, &clave);
    let nombre = si.nombre.clone();
    let rel = def("npcs")?.rel;
    let nro = (n + 1).to_string();
    st.modificar("npcs", |doc| {
        doc.set(&nombre, &clave, &valor)?;
        doc.set(&nombre, "NROITEMS", &nro)?;
        Ok(())
    })?;
    st.cambios.push(Cambio {
        archivo: rel.into(),
        seccion: nombre.clone(),
        clave: clave.clone(),
        antes: anterior,
        despues: Some(valor.clone()),
    });
    st.cambios.push(Cambio {
        archivo: rel.into(),
        seccion: nombre,
        clave: "NROITEMS".into(),
        antes: Some(n.to_string()),
        despues: Some(nro),
    });
    Ok(json!({"ok": true, "clave": clave, "valor": valor, "comerciante": comercia, "avisos": avisos}))
}

fn borrado(st: &mut Store, b: &Value) -> Result<Value> {
    let id = b["archivo"].as_str().context("falta archivo")?;
    let d = def(id)?;
    let sec = b["seccion"].as_str().context("falta seccion")?.to_string();
    let marcar = b["marcar"].as_bool().unwrap_or(true);
    let cambio = st.modificar(id, |doc| doc.marcar_borrado(&sec, marcar))?;
    if cambio {
        st.cambios.push(Cambio {
            archivo: d.rel.into(),
            seccion: sec,
            clave: "(marca de borrado)".into(),
            antes: None,
            despues: Some(
                if marcar {
                    "marcado como borrado"
                } else {
                    "desmarcado"
                }
                .into(),
            ),
        });
    }
    Ok(json!({"ok": true}))
}

// ------------------------------------------------------------------------------------------
// GMs
// ------------------------------------------------------------------------------------------

/// (título, clave de cantidad en [INIT], sección, prefijo de clave, explicación)
const LISTAS_GM: &[(&str, &str, &str, &str, &str)] = &[
    (
        "Dioses",
        "Dioses",
        "Dioses",
        "Dios",
        "GM con casi todos los comandos (/TELEP, /RELOADNPCS, invocar NPCs...).",
    ),
    (
        "SemiDioses",
        "SemiDioses",
        "SemiDioses",
        "SemiDios",
        "GM intermedio.",
    ),
    (
        "Consejeros",
        "Consejeros",
        "Consejeros",
        "Consejero",
        "GM con pocos comandos (ayuda a jugadores).",
    ),
    (
        "RolesMasters",
        "RolesMasters",
        "RolesMasters",
        "RM",
        "Role masters (eventos).",
    ),
    (
        "Admines",
        "Admines",
        "Admines",
        "Admin",
        "Administradores: más que Dios. Opcional.",
    ),
];

/// `Dat/CiudadesFaccion.dat`: las entradas, las facciones posibles y las ciudades de
/// `Ciudades.Dat` (para sugerir el nombre que da el hogar).
fn faccion(st: &Store) -> Result<Value> {
    let doc = st.doc("ciudadesfaccion")?;
    let ciudades: Vec<String> = st
        .doc("ciudades")
        .map(|d| {
            d.secciones()
                .into_iter()
                .map(|s| s.nombre)
                .filter(|n| !n.eq_ignore_ascii_case("INIT"))
                .collect()
        })
        .unwrap_or_default();
    let a = st.archivo("ciudadesfaccion")?;
    Ok(json!({
        "mapas": crate::faccion::listar(doc),
        "facciones": crate::faccion::FACCIONES,
        "ciudades": ciudades,
        "existe": a.origen.exists() || a.destino.exists(),
    }))
}

/// Agrega, cambia o quita (`borrar: true`) la entrada de un mapa.
fn guardar_faccion(st: &mut Store, b: &Value) -> Result<Value> {
    let mapa = b["mapa"].as_i64().context("falta el número de mapa")? as i32;
    let borrar = b["borrar"].as_bool().unwrap_or(false);
    let rel = def("ciudadesfaccion")?.rel;
    let sec = format!("MAPA{mapa}");
    let antes = st
        .doc("ciudadesfaccion")
        .ok()
        .and_then(|d| crate::faccion::listar(d).into_iter().find(|e| e.mapa == mapa))
        .map(|e| format!("{} {} {}", e.faccion, e.ciudad, if e.segura { "" } else { "(no segura)" }).trim().to_string());
    let (cambio, despues) = if borrar {
        let q = st.modificar("ciudadesfaccion", |doc| Ok(crate::faccion::quitar(doc, mapa)))?;
        (q, None)
    } else {
        let faccion = b["faccion"].as_str().context("falta la facción")?.to_string();
        let ciudad = b["ciudad"].as_str().unwrap_or_default().to_string();
        let segura = b["segura"].as_bool().unwrap_or(true);
        crate::faccion::validar(mapa, &faccion, &ciudad)?;
        texto_valido("Ciudad", &ciudad)?;
        let c = st.modificar("ciudadesfaccion", |doc| crate::faccion::guardar(doc, mapa, &faccion, &ciudad, segura))?;
        let f = crate::faccion::faccion_valida(&faccion).unwrap_or_default();
        (c, Some(format!("{f} {} {}", ciudad.trim(), if segura { "" } else { "(no segura)" }).trim().to_string()))
    };
    if cambio {
        st.cambios.push(Cambio {
            archivo: rel.into(),
            seccion: sec,
            clave: if borrar { "(mapa quitado)".into() } else { "Faccion / Ciudad / Segura".into() },
            antes,
            despues,
        });
    }
    let a = st.archivo("ciudadesfaccion")?;
    Ok(json!({"ok": true, "cambio": cambio, "escrito_en": a.destino.display().to_string()}))
}

fn gms(st: &Store) -> Result<Value> {
    let doc = st.doc("server")?;
    let listas: Vec<Value> = LISTAS_GM
        .iter()
        .map(|(tit, ck, sec, pre, ayuda)| {
            let n = doc
                .valor("INIT", ck)
                .map(|v| vb6compat::strings::val(&v) as i32)
                .unwrap_or(0);
            let nombres: Vec<String> = (1..=n.max(0))
                .map(|i| doc.valor(sec, &format!("{pre}{i}")).unwrap_or_default())
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty() && x != "-")
                .collect();
            json!({"lista": tit, "cantidad": n, "nombres": nombres, "ayuda": ayuda,
                   "existe": doc.seccion(sec).is_some()})
        })
        .collect();
    Ok(json!({ "listas": listas }))
}

fn guardar_gms(st: &mut Store, b: &Value) -> Result<Value> {
    let lista = b["lista"].as_str().context("falta lista")?;
    let &(_, ck, sec, pre, _) = LISTAS_GM
        .iter()
        .find(|x| x.0 == lista)
        .context("lista desconocida")?;
    let nombres: Vec<String> = b["nombres"]
        .as_array()
        .context("faltan nombres")?
        .iter()
        .filter_map(|x| x.as_str())
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    for n in &nombres {
        if n.contains(['=', '[', ']', '\r', '\n', '\'', ';']) {
            bail!("nombre inválido: «{n}»");
        }
    }
    let viejos = gms(st)?;
    let n = nombres.len();
    st.modificar("server", |doc| {
        if doc.seccion(sec).is_none() {
            doc.agregar_seccion(&format!("[{sec}]"), Vec::new());
        }
        // Quitar las claves PrefijoN que sobran.
        let s = doc.seccion(sec).context("sección")?;
        let sobran: Vec<String> = doc
            .entradas(&s)
            .into_iter()
            .map(|(_, e)| e.clave)
            .filter(|k| {
                campos::coincide(&format!("{pre}#"), k)
                    && vb6compat::strings::val(&k[pre.len()..]) as usize > n.max(1)
            })
            .collect();
        for k in sobran {
            doc.quitar(sec, &k);
        }
        if n == 0 {
            doc.set(sec, &format!("{pre}1"), "-")?;
        }
        for (i, nom) in nombres.iter().enumerate() {
            doc.set(sec, &format!("{pre}{}", i + 1), nom)?;
        }
        doc.set("INIT", ck, &n.to_string())?;
        Ok(())
    })?;
    let antes = viejos["listas"]
        .as_array()
        .and_then(|a| a.iter().find(|x| x["lista"] == lista))
        .map(|x| x["nombres"].to_string());
    st.cambios.push(Cambio {
        archivo: "Server.ini".into(),
        seccion: sec.into(),
        clave: "(lista de GMs)".into(),
        antes,
        despues: Some(json!(nombres).to_string()),
    });
    Ok(json!({"ok": true}))
}

// ------------------------------------------------------------------------------------------
// Balance
// ------------------------------------------------------------------------------------------

const MODS: &[(&str, &str, &str)] = &[
    ("MODEVASION", "Evasión", "Multiplica la evasión (que le erren). Más alto = más difícil de pegarle."),
    ("MODATAQUEARMAS", "Puntería con armas", "Multiplica la chance de acertar cuerpo a cuerpo."),
    ("MODATAQUEPROYECTILES", "Puntería con proyectiles", "Multiplica la chance de acertar con arcos."),
    ("MODDAÑOARMAS", "Daño con armas", "Multiplica el daño cuerpo a cuerpo."),
    ("MODDAÑOPROYECTILES", "Daño con proyectiles", "Multiplica el daño con arcos."),
    ("MODDAÑOWRESTLING", "Daño sin armas", "Multiplica el daño a las piñas (sin arma)."),
    ("MODESCUDO", "Defensa con escudo", "Multiplica la chance de bloquear con escudo."),
    ("MODVELGOLPE", "Velocidad de golpe", "El tiempo entre golpes se divide por esto: 1.025 = 2,5 % más rápido."),
    ("MODVELHECHIZO", "Velocidad de hechizos", "El tiempo entre hechizos se divide por esto: 1.025 = 2,5 % más rápido."),
    ("MODVELFLECHAS", "Velocidad de flechas", "El tiempo entre flechas se divide por esto: 1.025 = 2,5 % más rápido."),
    ("MODDAÑOCRIATURAS", "Daño contra criaturas", "Multiplica el daño de golpes, flechas y hechizos sólo contra criaturas (entre jugadores no cuenta). Sirve para que todas las clases tarden parecido en subir de nivel. Vacío = 1."),
    ("MODVIDA", "Vida por nivel", "Vida promedio que gana al subir de nivel (con constitución 21; cada punto menos resta 0,5)."),
];

/// Experiencia para pasar de cada nivel al siguiente: la de `Dat/Niveles.dat` (D-506) o, si no
/// está completa, la del juego original.
fn tabla_exp_de(st: &Store) -> Vec<(u8, i64)> {
    st.doc("niveles")
        .ok()
        .and_then(|d| ao_data::niveles::load_niveles_from(&vb6compat::ini::ProfileFile::parse(&d.texto())))
        .map(|n| (1..=ao_data::niveles::NIVELES_CON_EXPERIENCIA).filter_map(|k| Some((k, n.elu(k)? as i64))).collect())
        .unwrap_or_else(tabla_exp)
}

/// La curva del juego original (niveles.rs).
pub fn tabla_exp() -> Vec<(u8, i64)> {
    let mut out = Vec::new();
    let mut elu: f64 = 300.0;
    for nivel in 1u8..50 {
        out.push((nivel, elu as i64));
        let siguiente = nivel + 1;
        let e = elu;
        elu = if siguiente < 15 {
            e * 1.4
        } else if siguiente < 21 {
            e * 1.35
        } else if siguiente < 33 {
            e * 1.3
        } else if siguiente < 41 {
            e * 1.225
        } else {
            e * 1.25
        };
        // CLng: redondeo bancario.
        elu = vb6compat::num::clng(elu).map(f64::from).unwrap_or(f64::MAX);
    }
    out
}

fn balance(st: &Store) -> Result<Value> {
    let doc = st.doc("balance")?;
    let clases = ao_data::consts::LISTA_CLASES;
    let razas = ao_data::consts::LISTA_RAZAS;
    let atributos = [
        "Fuerza",
        "Agilidad",
        "Inteligencia",
        "Carisma",
        "Constitucion",
    ];
    let up = vb6compat::strings::ucase;
    let mods: Vec<Value> = MODS
        .iter()
        .map(|(sec, tit, ayuda)| {
            let p = pares(doc, sec);
            let valores: serde_json::Map<String, Value> = clases
                .iter()
                .map(|c| {
                    let v = p
                        .iter()
                        .find(|(k, _)| up(k) == up(c))
                        .map(|(_, v)| v.clone());
                    (c.to_string(), json!(v))
                })
                .collect();
            let extras: Vec<Value> = p
                .iter()
                .filter(|(k, _)| !clases.iter().any(|c| up(c) == up(k)))
                .map(|(k, v)| json!({"clave": k, "valor": v}))
                .collect();
            let nombre = doc
                .seccion(sec)
                .map(|s| s.nombre)
                .unwrap_or_else(|| sec.to_string());
            json!({"seccion": nombre, "titulo": tit, "ayuda": ayuda, "valores": valores,
                   "extras": extras, "existe": doc.seccion(sec).is_some()})
        })
        .collect();
    let mut modraza = serde_json::Map::new();
    let pr = pares(doc, "MODRAZA");
    for r in razas {
        let mut m = serde_json::Map::new();
        for a in atributos {
            let k = format!("{r}{a}");
            let v = pr
                .iter()
                .find(|(x, _)| up(x) == up(&k))
                .map(|(_, v)| v.clone());
            m.insert(a.to_string(), json!(v));
        }
        modraza.insert(r.to_string(), Value::Object(m));
    }
    let otros = json!([
        {"seccion": "DISTRIBUCION", "claves": ["E1","E2","E3","E4","E5","S1","S2","S3","S4"],
         "titulo": "Reparto de la vida al subir de nivel",
         "ayuda": "Probabilidades (%) de sacar más o menos vida que el promedio. Los E suman 100 y los S suman 100."},
        {"seccion": "EXTRA", "claves": ["PorcentajeRecuperoMana"], "titulo": "Extra",
         "ayuda": "PorcentajeRecuperoMana: % de maná que recupera al meditar."},
        {"seccion": "PARTY", "claves": ["ExponenteNivelParty"], "titulo": "Party",
         "ayuda": "ExponenteNivelParty: cómo se reparte la experiencia en party según el nivel (si falta, vale 0)."},
    ]);
    let otros_val: Vec<Value> = otros
        .as_array()
        .expect("array")
        .iter()
        .map(|o| {
            let sec = o["seccion"].as_str().unwrap_or_default();
            let vals: serde_json::Map<String, Value> = o["claves"]
                .as_array()
                .expect("claves")
                .iter()
                .filter_map(|k| k.as_str())
                .map(|k| (k.to_string(), json!(doc.valor(sec, k))))
                .collect();
            let mut o = o.clone();
            o["valores"] = Value::Object(vals);
            o["existe"] = json!(doc.seccion(sec).is_some());
            o
        })
        .collect();
    let exp: Vec<Value> = tabla_exp_de(st)
        .into_iter()
        .map(|(n, e)| json!({"nivel": n, "exp": e}))
        .collect();
    Ok(json!({
        "clases": clases, "razas": razas, "atributos": atributos,
        "mods": mods, "modraza": modraza, "otros": otros_val, "exp": exp,
        "problemas": validar_archivo("balance", doc).unwrap_or_default(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url() {
        assert_eq!(decodificar_url("MODDA%C3%91OARMAS"), "MODDAÑOARMAS");
        assert_eq!(decodificar_url("a+b%2"), "a b%2");
        let q = query("archivo=npcs&num=12");
        assert_eq!(q["num"], "12");
    }

    #[test]
    fn exp() {
        let t = tabla_exp();
        assert_eq!(t[0], (1, 300));
        assert_eq!(t[1], (2, 420));
        assert_eq!(t.len(), 49);
    }
}
