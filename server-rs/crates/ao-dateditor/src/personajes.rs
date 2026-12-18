//! Editor de personajes (D-449): abre un charfile (`NOMBRE.chr`) de una carpeta de copias, lo
//! muestra y guarda los cambios con el mismo código que usa el servidor para guardar
//! (`ao_data::charfile::CharFile::save_to`, port de `SaveUser`), así el archivo lo siguen leyendo
//! el VB6 y el servidor Rust.
//!
//! Trabaja sobre **copias** de los charfiles (los del VPS están en `/var/lib/coverao/Charfile`):
//! ver `deploy/EDITAR.md`, "Editor de personajes". Se niega a guardar un personaje que figura
//! conectado (`[INIT] Logged=1`) y antes de cada guardado deja `NOMBRE.chr.bak` con lo anterior.

use anyhow::{bail, Context, Result};
use ao_data::charfile::{CharFile, InvSlot, SaveExtra};
use ao_data::consts::{
    INVENTARIO_SLOTS_TOTAL, LISTA_ATRIBUTOS, LISTA_CLASES, LISTA_RAZAS, MAXMASCOTAS,
    MAXUSERHECHIZOS, MAX_BANCOINVENTORY_SLOTS, MAX_INVENTORY_SLOTS_NUEVO, NUMATRIBUTOS, NUMSKILLS,
    SKILLS_NAMES,
};
use ao_data::maps::ObjSlot;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use vb6compat::ini::ProfileFile;

/// Cantidad máxima de un objeto por casilla (`MAX_INVENTORY_OBJS`).
pub const MAX_CANTIDAD: i16 = 10_000;
/// Oro máximo (`MAXORO`).
pub const MAX_ORO: i32 = 90_000_000;

/// Claves de `[FAMILIAR]` que se editan (las escribe `ao-game::familiares`).
pub const CLAVES_FAMILIAR: [&str; 6] = ["Tipo", "Nombre", "Nivel", "Exp", "MinHP", "Muerto"];

/// Un personaje en la lista.
#[derive(Debug, Clone, Serialize)]
pub struct Resumen {
    pub nombre: String,
    pub nivel: String,
    pub clase: String,
    pub conectado: bool,
}

/// Casilla de inventario (1..=43; 37..=43 son las ranuras de equipo, D-439).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct Casilla {
    pub slot: u8,
    pub obj: i16,
    pub cant: i16,
    #[serde(default)]
    pub equipado: bool,
}

/// Lo editable de un personaje (lo que va y viene en JSON).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Ficha {
    pub nivel: u8,
    pub exp: f64,
    pub elu: i32,
    pub oro: i32,
    pub banco_oro: i32,
    pub skill_pts: i16,
    pub clase: i32,
    pub raza: i32,
    pub genero: i32,
    pub hogar: i32,
    pub mapa: i16,
    pub x: i16,
    pub y: i16,
    pub muerto: u8,
    pub atributos: Vec<u8>,
    pub skills: Vec<u8>,
    pub max_hp: i16,
    pub min_hp: i16,
    pub max_sta: i16,
    pub min_sta: i16,
    pub max_man: i16,
    pub min_man: i16,
    pub max_hit: i16,
    pub min_hit: i16,
    pub max_agu: i16,
    pub min_agu: i16,
    pub max_ham: i16,
    pub min_ham: i16,
    /// `EjercitoReal`, `EjercitoCaos`, `EjercitoMili`, `Republicano`, `Ciudadano`, `Renegado`
    /// (0/1) y `Rango`.
    pub faccion: HashMap<String, i32>,
    /// Casillas 1..=43 (las vacías también).
    pub inventario: Vec<Casilla>,
    /// Bóveda 1..=40.
    pub banco: Vec<Casilla>,
    /// Hechizos `H1..H35` (0 = vacío).
    pub hechizos: Vec<i16>,
    /// Mascotas `MAS1..MAS3` (número de NPC, 0 = vacío).
    pub mascotas: Vec<i16>,
    /// `[FAMILIAR]`: [`CLAVES_FAMILIAR`] (texto tal cual; vacío = la clave no está).
    pub familiar: HashMap<String, String>,
}

/// Un personaje abierto.
#[derive(Debug, Clone, Serialize)]
pub struct Abierto {
    pub nombre: String,
    pub archivo: String,
    /// Hash del archivo al leerlo: al guardar tiene que seguir igual (nadie lo cambió).
    pub version: String,
    pub conectado: bool,
    pub ficha: Ficha,
    /// `[FAMILIARES]` (progreso de otras criaturas, sólo lectura).
    pub familiares: Vec<(String, String)>,
}

fn hash_hex(b: &[u8]) -> String {
    let mut h = DefaultHasher::new();
    b.hash(&mut h);
    format!("{:016x}", h.finish())
}

/// Nombre de personaje válido para buscar su archivo (sin rutas ni caracteres raros).
fn nombre_valido(n: &str) -> Result<&str> {
    let n = n.trim();
    if n.is_empty()
        || n.len() > 40
        || !n
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '_' | '-'))
    {
        bail!("nombre de personaje inválido: «{n}»");
    }
    Ok(n)
}

/// Personajes (`*.chr`) de la carpeta.
pub fn listar(carpeta: &Path) -> Result<Vec<Resumen>> {
    let mut out = Vec::new();
    let rd = std::fs::read_dir(carpeta)
        .with_context(|| format!("no puedo leer la carpeta {}", carpeta.display()))?;
    for e in rd.flatten() {
        let p = e.path();
        let Some(nombre) = p
            .file_name()
            .and_then(|n| n.to_str())
            .and_then(|n| n.strip_suffix(".chr").or_else(|| n.strip_suffix(".CHR")))
        else {
            continue;
        };
        if nombre_valido(nombre).is_err() || !p.is_file() {
            continue;
        }
        let f = ProfileFile::load(&p);
        let clase = f.get("INIT", "Clase").trim().parse::<usize>().unwrap_or(0);
        out.push(Resumen {
            nombre: nombre.to_string(),
            nivel: f.get("STATS", "ELV").trim().to_string(),
            clase: LISTA_CLASES
                .get(clase.wrapping_sub(1))
                .copied()
                .unwrap_or("")
                .to_string(),
            conectado: f.get("INIT", "Logged").trim() == "1",
        });
    }
    out.sort_by_key(|a| a.nombre.to_uppercase());
    Ok(out)
}

/// Archivo del personaje dentro de la carpeta (sin distinguir mayúsculas).
pub fn archivo(carpeta: &Path, nombre: &str) -> Result<PathBuf> {
    let n = nombre_valido(nombre)?;
    let buscado = format!("{}.CHR", n.to_uppercase());
    for e in std::fs::read_dir(carpeta)
        .with_context(|| format!("no puedo leer la carpeta {}", carpeta.display()))?
        .flatten()
    {
        if e.file_name().to_string_lossy().to_uppercase() == buscado {
            return Ok(e.path());
        }
    }
    bail!("no existe {}.chr en {}", n, carpeta.display())
}

fn faccion_mapa(c: &CharFile) -> HashMap<String, i32> {
    let f = &c.faccion;
    [
        ("EjercitoReal", f.armada_real as i32),
        ("EjercitoCaos", f.fuerzas_caos as i32),
        ("EjercitoMili", f.milicia as i32),
        ("Republicano", f.republicano as i32),
        ("Ciudadano", f.ciudadano as i32),
        ("Renegado", f.renegado as i32),
        ("Rango", f.rango as i32),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .collect()
}

/// Ficha editable de un charfile cargado.
pub fn ficha_de(c: &CharFile, f: &ProfileFile) -> Ficha {
    Ficha {
        nivel: c.elv,
        exp: c.exp,
        elu: c.elu,
        oro: c.gld,
        banco_oro: c.banco,
        skill_pts: c.skill_pts,
        clase: c.clase,
        raza: c.raza,
        genero: c.genero,
        hogar: c.hogar,
        mapa: c.pos.map,
        x: c.pos.x,
        y: c.pos.y,
        muerto: c.muerto,
        atributos: c.atributos.to_vec(),
        skills: c.skills.to_vec(),
        max_hp: c.max_hp,
        min_hp: c.min_hp,
        max_sta: c.max_sta,
        min_sta: c.min_sta,
        max_man: c.max_man,
        min_man: c.min_man,
        max_hit: c.max_hit,
        min_hit: c.min_hit,
        max_agu: c.max_agu,
        min_agu: c.min_agu,
        max_ham: c.max_ham,
        min_ham: c.min_ham,
        faccion: faccion_mapa(c),
        inventario: (1..=INVENTARIO_SLOTS_TOTAL)
            .map(|s| {
                let o = c.obj(s);
                Casilla {
                    slot: s,
                    obj: o.obj_index,
                    cant: o.amount,
                    equipado: o.equipped == 1,
                }
            })
            .collect(),
        banco: c
            .banco_objs
            .iter()
            .enumerate()
            .map(|(i, o)| Casilla {
                slot: i as u8 + 1,
                obj: o.obj_index,
                cant: o.amount,
                equipado: false,
            })
            .collect(),
        hechizos: c.hechizos.to_vec(),
        mascotas: c.mascotas_type.to_vec(),
        familiar: CLAVES_FAMILIAR
            .iter()
            .map(|k| (k.to_string(), f.get("FAMILIAR", k)))
            .collect(),
    }
}

/// Abre un personaje.
pub fn abrir(carpeta: &Path, nombre: &str) -> Result<Abierto> {
    let p = archivo(carpeta, nombre)?;
    let bytes = std::fs::read(&p).with_context(|| format!("no puedo leer {}", p.display()))?;
    let c = CharFile::load(&p).map_err(|e| {
        anyhow::anyhow!(
            "el juego no podría cargar {} ({e:?}): no se edita un archivo roto",
            p.display()
        )
    })?;
    let f = ProfileFile::load(&p);
    let familiares = (1..=2000)
        .filter_map(|t| {
            f.get_opt("FAMILIARES", &format!("T{t}"))
                .map(|v| (format!("T{t}"), v))
        })
        .collect();
    Ok(Abierto {
        nombre: p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        archivo: p.display().to_string(),
        version: hash_hex(&bytes),
        conectado: f.get("INIT", "Logged").trim() == "1",
        ficha: ficha_de(&c, &f),
        familiares,
    })
}

/// Referencias que hay que chequear (objetos y hechizos que existen).
pub struct Catalogo<'a> {
    pub objeto_existe: &'a dyn Fn(i16) -> bool,
    pub hechizo_existe: &'a dyn Fn(i16) -> bool,
}

fn rango<T: PartialOrd + std::fmt::Display + Copy>(
    errores: &mut Vec<String>,
    que: &str,
    v: T,
    min: T,
    max: T,
) {
    if v < min || v > max {
        errores.push(format!("{que}: {v} fuera de rango ({min} a {max})"));
    }
}

/// Aplica la ficha al charfile (validando todo). Devuelve los errores si hay alguno.
pub fn aplicar(c: &mut CharFile, n: &Ficha, cat: &Catalogo) -> std::result::Result<(), Vec<String>> {
    let mut e = Vec::new();
    rango(&mut e, "Nivel", n.nivel, 1, 255);
    if !(n.exp.is_finite() && (0.0..=2_000_000_000.0).contains(&n.exp)) {
        e.push(format!("Experiencia: {} fuera de rango", n.exp));
    }
    rango(&mut e, "Experiencia para subir (ELU)", n.elu, 0, i32::MAX);
    rango(&mut e, "Oro", n.oro, 0, MAX_ORO);
    rango(&mut e, "Oro en el banco", n.banco_oro, 0, i32::MAX);
    rango(&mut e, "Skills libres", n.skill_pts, 0, i16::MAX);
    rango(&mut e, "Clase", n.clase, 1, LISTA_CLASES.len() as i32);
    rango(&mut e, "Raza", n.raza, 1, LISTA_RAZAS.len() as i32);
    rango(&mut e, "Género", n.genero, 1, 2);
    rango(&mut e, "Hogar", n.hogar, 0, 255);
    rango(&mut e, "Mapa", n.mapa, 1, i16::MAX);
    rango(&mut e, "X", n.x, 1, 100);
    rango(&mut e, "Y", n.y, 1, 100);
    rango(&mut e, "Muerto", n.muerto, 0, 1);
    if n.atributos.len() != NUMATRIBUTOS as usize {
        e.push("Atributos: tienen que ser 5".into());
    }
    for (i, &a) in n.atributos.iter().enumerate() {
        rango(&mut e, LISTA_ATRIBUTOS.get(i).copied().unwrap_or("Atributo"), a, 1, 60);
    }
    if n.skills.len() != NUMSKILLS as usize {
        e.push("Skills: tienen que ser 27".into());
    }
    for (i, &s) in n.skills.iter().enumerate() {
        rango(&mut e, SKILLS_NAMES.get(i).copied().unwrap_or("Skill"), s, 0, 100);
    }
    for (que, min, max) in [
        ("Vida", n.min_hp, n.max_hp),
        ("Energía", n.min_sta, n.max_sta),
        ("Maná", n.min_man, n.max_man),
        ("Golpe", n.min_hit, n.max_hit),
    ] {
        rango(&mut e, &format!("{que} máxima"), max, 0, i16::MAX);
        rango(&mut e, &format!("{que} actual/mínima"), min, 0, max.max(0));
    }
    for (que, min, max) in [("Sed", n.min_agu, n.max_agu), ("Hambre", n.min_ham, n.max_ham)] {
        rango(&mut e, &format!("{que} máxima"), max, 0, 255);
        rango(&mut e, &format!("{que} actual"), min, 0, max.max(0));
    }
    let fac = |k: &str| n.faccion.get(k).copied().unwrap_or(0);
    for k in ["EjercitoReal", "EjercitoCaos", "EjercitoMili", "Republicano", "Ciudadano", "Renegado"] {
        rango(&mut e, k, fac(k), 0, 1);
    }
    rango(&mut e, "Rango", fac("Rango"), 0, 255);

    // Inventario.
    if n.inventario.len() != INVENTARIO_SLOTS_TOTAL as usize {
        e.push(format!("Inventario: tienen que ser {INVENTARIO_SLOTS_TOTAL} casillas"));
    }
    let antes_ocupadas = (1..=INVENTARIO_SLOTS_TOTAL)
        .filter(|&s| c.obj(s).obj_index > 0)
        .count() as i16;
    let mut nuevas: Vec<(u8, InvSlot)> = Vec::new();
    for (i, cas) in n.inventario.iter().enumerate() {
        let s = i as u8 + 1;
        if cas.slot != s {
            e.push(format!("Inventario: casilla {} fuera de orden", cas.slot));
            continue;
        }
        let viejo = c.obj(s);
        let (obj, cant) = if cas.obj <= 0 || cas.cant <= 0 { (0, 0) } else { (cas.obj, cas.cant) };
        let cambio_obj = obj != viejo.obj_index;
        if s > MAX_INVENTORY_SLOTS_NUEVO {
            if cambio_obj || cant != viejo.amount {
                e.push(format!(
                    "Casilla de equipo {s}: no se edita (es lo que tiene puesto); poné el objeto en el inventario"
                ));
            }
            continue;
        }
        if viejo.equipped == 1 && cambio_obj {
            e.push(format!(
                "Casilla {s}: tiene equipado {}; no se puede cambiar por otro objeto ni vaciar (sí la cantidad). \
                 Poné el objeto nuevo en otra casilla.",
                viejo.obj_index
            ));
            continue;
        }
        if obj > 0 {
            if !(cat.objeto_existe)(obj) {
                e.push(format!("Casilla {s}: el objeto {obj} no existe"));
            }
            rango(&mut e, &format!("Casilla {s}: cantidad"), cant, 1, MAX_CANTIDAD);
        }
        nuevas.push((
            s,
            InvSlot {
                obj_index: obj,
                amount: cant,
                equipped: if obj > 0 { viejo.equipped } else { 0 },
            },
        ));
    }
    // Bóveda.
    if n.banco.len() != MAX_BANCOINVENTORY_SLOTS as usize {
        e.push(format!("Bóveda: tienen que ser {MAX_BANCOINVENTORY_SLOTS} casillas"));
    }
    let mut banco = c.banco_objs;
    for (i, cas) in n.banco.iter().enumerate().take(MAX_BANCOINVENTORY_SLOTS as usize) {
        let (obj, cant) = if cas.obj <= 0 || cas.cant <= 0 { (0, 0) } else { (cas.obj, cas.cant) };
        if obj > 0 && obj != banco[i].obj_index && !(cat.objeto_existe)(obj) {
            e.push(format!("Bóveda {}: el objeto {obj} no existe", i + 1));
        }
        if obj > 0 {
            rango(&mut e, &format!("Bóveda {}: cantidad", i + 1), cant, 1, MAX_CANTIDAD);
        }
        banco[i] = ObjSlot { obj_index: obj, amount: cant };
    }
    // Hechizos y mascotas.
    if n.hechizos.len() != MAXUSERHECHIZOS as usize {
        e.push(format!("Hechizos: tienen que ser {MAXUSERHECHIZOS}"));
    }
    for (i, &h) in n.hechizos.iter().enumerate() {
        if h < 0 || (h > 0 && h != c.hechizos.get(i).copied().unwrap_or(0) && !(cat.hechizo_existe)(h)) {
            e.push(format!("Hechizo {}: el hechizo {h} no existe", i + 1));
        }
    }
    if n.mascotas.len() != MAXMASCOTAS as usize {
        e.push(format!("Mascotas: tienen que ser {MAXMASCOTAS}"));
    }
    for (i, &m) in n.mascotas.iter().enumerate() {
        rango(&mut e, &format!("Mascota {}", i + 1), m, 0, i16::MAX);
    }
    for (k, v) in &n.familiar {
        if !CLAVES_FAMILIAR.contains(&k.as_str()) {
            e.push(format!("Familiar: clave desconocida {k}"));
        } else if v.contains(['\r', '\n', '[', ']', '=']) {
            e.push(format!("Familiar {k}: caracteres no permitidos"));
        } else if k != "Nombre" && !v.trim().is_empty() && v.trim().parse::<i64>().is_err() {
            e.push(format!("Familiar {k}: «{v}» no es un número"));
        }
    }
    if !e.is_empty() {
        return Err(e);
    }

    c.elv = n.nivel;
    c.exp = n.exp;
    c.elu = n.elu;
    c.gld = n.oro;
    c.banco = n.banco_oro;
    c.skill_pts = n.skill_pts;
    c.clase = n.clase;
    c.raza = n.raza;
    c.genero = n.genero;
    c.hogar = n.hogar;
    c.pos.map = n.mapa;
    c.pos.x = n.x;
    c.pos.y = n.y;
    c.muerto = n.muerto;
    c.atributos.copy_from_slice(&n.atributos);
    c.skills.copy_from_slice(&n.skills);
    (c.max_hp, c.min_hp) = (n.max_hp, n.min_hp);
    (c.max_sta, c.min_sta) = (n.max_sta, n.min_sta);
    (c.max_man, c.min_man) = (n.max_man, n.min_man);
    (c.max_hit, c.min_hit) = (n.max_hit, n.min_hit);
    (c.max_agu, c.min_agu) = (n.max_agu, n.min_agu);
    (c.max_ham, c.min_ham) = (n.max_ham, n.min_ham);
    let b = |k: &str| fac(k).clamp(0, 255) as u8;
    c.faccion.armada_real = b("EjercitoReal");
    c.faccion.fuerzas_caos = b("EjercitoCaos");
    c.faccion.milicia = b("EjercitoMili");
    c.faccion.republicano = b("Republicano");
    c.faccion.ciudadano = b("Ciudadano");
    c.faccion.renegado = b("Renegado");
    c.faccion.rango = b("Rango");
    for (s, o) in nuevas {
        if let Some(x) = c.obj_mut(s) {
            *x = o;
        }
    }
    // `CantidadItems` cuenta casillas ocupadas: se corrige por la diferencia.
    let ahora_ocupadas = (1..=INVENTARIO_SLOTS_TOTAL)
        .filter(|&s| c.obj(s).obj_index > 0)
        .count() as i16;
    c.nro_items = (c.nro_items + ahora_ocupadas - antes_ocupadas).max(0);
    let banco_antes = c.banco_objs.iter().filter(|o| o.obj_index > 0).count() as i16;
    let banco_ahora = banco.iter().filter(|o| o.obj_index > 0).count() as i16;
    c.banco_objs = banco;
    c.banco_nro_items = (c.banco_nro_items + banco_ahora - banco_antes).max(0);
    c.hechizos.copy_from_slice(&n.hechizos);
    c.mascotas_type.copy_from_slice(&n.mascotas);
    c.nro_mascotas = c.mascotas_type.iter().filter(|&&m| m > 0).count() as i16;
    Ok(())
}

/// Guarda la ficha en el charfile. `version` es la de [`abrir`]: si el archivo cambió desde
/// entonces, no se guarda. Deja `NOMBRE.chr.bak` con lo que había.
pub fn guardar(
    carpeta: &Path,
    nombre: &str,
    version: &str,
    n: &Ficha,
    cat: &Catalogo,
) -> Result<Abierto> {
    let p = archivo(carpeta, nombre)?;
    let bytes = std::fs::read(&p).with_context(|| format!("no puedo leer {}", p.display()))?;
    if hash_hex(&bytes) != version {
        bail!("{} cambió en el disco desde que lo abriste: volvé a abrirlo", p.display());
    }
    let mut f = ProfileFile::load(&p);
    if f.get("INIT", "Logged").trim() == "1" {
        bail!(
            "{nombre} figura CONECTADO (Logged=1 en el archivo). No se edita un personaje en \
             juego: el servidor pisaría los cambios al guardarlo. Esperá a que salga (o apagá el \
             servidor), volvé a copiar el archivo y editalo."
        );
    }
    let mut c = CharFile::load(&p).map_err(|e| anyhow::anyhow!("no se puede cargar ({e:?})"))?;
    if let Err(errores) = aplicar(&mut c, n, cat) {
        bail!("No se guardó:\n- {}", errores.join("\n- "));
    }
    // `SaveUser` también anota la IP y la hora en LastIP1..5: el editor no las toca.
    let last_ip: Vec<(String, Option<String>)> = (1..=5)
        .map(|i| {
            let k = format!("LastIP{i}");
            let v = f.get_opt("INIT", &k);
            (k, v)
        })
        .collect();
    let ip = last_ip[0]
        .1
        .as_deref()
        .and_then(|v| v.split(' ').next())
        .unwrap_or("0.0.0.0")
        .to_string();
    let out = c.save_to(
        &mut f,
        true,
        &SaveExtra {
            ip,
            ..Default::default()
        },
    );
    if let Some(e) = out.error {
        bail!("el guardado falló ({e:?}); no se escribió nada");
    }
    if out.skipped_null {
        bail!("clase o nivel en 0: el juego no lo guardaría");
    }
    for (k, v) in &last_ip {
        f.set("INIT", k, v.as_deref());
    }
    let hay_familiar = f.has_section("FAMILIAR")
        || n.familiar.get("Tipo").is_some_and(|t| t.trim().parse::<i64>().unwrap_or(0) > 0);
    if hay_familiar {
        for k in CLAVES_FAMILIAR {
            let v = n.familiar.get(k).map(|s| s.trim().to_string()).unwrap_or_default();
            let antes = f.get_opt("FAMILIAR", k);
            if antes.as_deref().map(str::trim) != Some(v.as_str()) && !(antes.is_none() && v.is_empty()) {
                f.set("FAMILIAR", k, Some(&v));
            }
        }
    }
    let bak = p.with_file_name(format!(
        "{}.bak",
        p.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default()
    ));
    std::fs::write(&bak, &bytes).with_context(|| format!("no pude escribir {}", bak.display()))?;
    f.save(&p).with_context(|| format!("no pude escribir {}", p.display()))?;
    // Verificación: lo que quedó lo tiene que poder cargar el juego.
    if let Err(e) = CharFile::load(&p) {
        let _ = std::fs::write(&p, &bytes);
        bail!("el archivo guardado no se podía cargar ({e:?}): se dejó como estaba");
    }
    abrir(carpeta, nombre)
}

/// Listas para los menús de la página.
pub fn listas() -> serde_json::Value {
    serde_json::json!({
        "clases": LISTA_CLASES,
        "razas": LISTA_RAZAS,
        "atributos": LISTA_ATRIBUTOS,
        "skills": SKILLS_NAMES,
        "inventario_6x6": MAX_INVENTORY_SLOTS_NUEVO,
        "equipo": ao_data::charfile::CLAVES_EQUIPO.iter().map(|(s, k)| (s, k)).collect::<Vec<_>>(),
    })
}
