//! Archivos abiertos por el editor: de dónde se leen, adónde se escriben y el registro de
//! cambios de la sesión.

use crate::inidoc::{Clase, Doc};
use crate::validar::{Contexto, TipoReg};
use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};

/// Un archivo de datos soportado.
#[derive(Debug, Clone, Copy)]
pub struct Def {
    pub id: &'static str,
    /// Ruta relativa a `Servidor/`.
    pub rel: &'static str,
    pub titulo: &'static str,
    /// Prefijo de sección de los registros numerados (`NPC`, `OBJ`, `HECHIZO`).
    pub prefijo: Option<&'static str>,
    /// Clave de `[INIT]` con la cantidad de registros que carga el juego.
    pub cantidad: Option<&'static str>,
    pub tipo: Option<TipoReg>,
    /// Comando de GM que recarga el archivo sin reiniciar (si hay).
    pub recarga: &'static str,
    /// Archivo agregado por CoverAO que puede no existir todavía (ni en `Servidor/` ni en la
    /// salida): se empieza con este texto y se crea en la salida al guardar. Vacío = el archivo
    /// tiene que existir.
    pub plantilla: &'static str,
}

pub const DEFS: &[Def] = &[
    Def {
        id: "npcs",
        rel: "Dat/NPCs.dat",
        titulo: "NPCs y criaturas",
        prefijo: Some("NPC"),
        cantidad: None,
        tipo: Some(TipoReg::Npc),
        recarga: "/RELOADNPCS",
        plantilla: "",
    },
    Def {
        id: "objetos",
        rel: "Dat/obj.dat",
        titulo: "Objetos",
        prefijo: Some("OBJ"),
        cantidad: Some("NumOBJs"),
        tipo: Some(TipoReg::Obj),
        recarga: "/RELOADOBJ",
        plantilla: "",
    },
    Def {
        id: "hechizos",
        rel: "Dat/Hechizos.dat",
        titulo: "Hechizos",
        prefijo: Some("HECHIZO"),
        cantidad: Some("NumeroHechizos"),
        tipo: Some(TipoReg::Hechizo),
        recarga: "/RELOADHECHIZOS",
        plantilla: "",
    },
    Def {
        id: "balance",
        rel: "Dat/Balance.dat",
        titulo: "Balance de clases y razas",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "niveles",
        rel: "Dat/Niveles.dat",
        titulo: "Experiencia por nivel (Niveles.dat)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' Experiencia que pide cada nivel (D-506).\n[INIT]\nExperienciaMuneco=25\n[EXPERIENCIA]\n",
    },
    Def {
        id: "dropglobal",
        rel: "Dat/DropGlobal.dat",
        titulo: "Lo que suelta cualquier criatura (DropGlobal.dat)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' Lo que puede soltar cualquier criatura (D-528).\n[INIT]\nNivelMinimo=10\nDiferenciaMaxima=15\n[DROP1]\nUnaCada=10000\nObjetos=1081\n",
    },
    Def {
        id: "clanes",
        rel: "Dat/Clanes.dat",
        titulo: "Clanes (Clanes.dat)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' Los clanes (D-528 y D-530).\n[FUNDAR]\nNivel=40\nLiderazgo=90\nOro=0\n[BOVEDA]\nInicial=20\nMejora1=40-10000000\n[CUPO]\nInicial=20\nMejora1=30-10000000\n[MIEMBROS]\nEspera=3\nAusencia=30\n[SEDE]\nMapa=859\nEntrada=51-50\n",
    },
    Def {
        id: "trabajo",
        rel: "Dat/Trabajo.dat",
        titulo: "Trabajo: energía, avisos y límites (Trabajo.dat)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' El trabajo (D-540).\n[ENERGIA]\nMinutosOficio=20\nMinutosOtros=8\nMinutosDescanso=5\n[AVISO]\nMinutos=15\nCarga=5000\nCargaConNombre=10000\n[LIMITE]\nPersonajesPorConexion=1\n",
    },
    Def {
        id: "server",
        rel: "Server.ini",
        titulo: "Configuración del servidor (Server.ini)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "/RELOADSINI",
        plantilla: "",
    },
    Def {
        id: "invokar",
        rel: "Dat/Invokar.dat",
        titulo: "Criaturas de los entrenadores (Invokar.dat)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "ciudades",
        rel: "Dat/Ciudades.Dat",
        titulo: "Ciudades (dónde aparecés)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "armasherrero",
        rel: "Dat/ArmasHerrero.dat",
        titulo: "Armas que fabrica el herrero",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "armadurasherrero",
        rel: "Dat/ArmadurasHerrero.dat",
        titulo: "Armaduras que fabrica el herrero",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "carpintero",
        rel: "Dat/ObjCarpintero.dat",
        titulo: "Objetos que fabrica el carpintero",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "druida",
        rel: "Dat/ObjDruida.dat",
        titulo: "Pociones que prepara el alquimista (olla)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' Pociones de alquimia (D-163): Index = objeto con SkPociones y Raices.\n[INIT]\nNumObjs=0\n",
    },
    Def {
        id: "sastre",
        rel: "Dat/ObjSastre.dat",
        titulo: "Ropa que cose el sastre (costurero)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "' Ropa de sastrería (D-164): Index = objeto con SkSastreria y pieles.\n[INIT]\nNumObjs=0\n",
    },
    Def {
        id: "motd",
        rel: "Dat/Motd.ini",
        titulo: "Mensaje de bienvenida (Motd.ini)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: "",
    },
    Def {
        id: "ciudadesfaccion",
        rel: "Dat/CiudadesFaccion.dat",
        titulo: "Ciudades por facción (zonas seguras y guardias)",
        prefijo: None,
        cantidad: None,
        tipo: None,
        recarga: "",
        plantilla: crate::faccion::PLANTILLA,
    },
    Def {
        id: "quests",
        rel: "Dat/Quests.dat",
        titulo: "Misiones (quests de los gobernadores)",
        prefijo: Some("QUEST"),
        cantidad: Some("NumQuests"),
        tipo: None,
        recarga: "",
        plantilla: "' Misiones (D-190). Guía: server-rs/deploy/QUESTS.md.\n[INIT]\nNumQuests=0\n",
    },
    Def {
        id: "tutorial",
        rel: "Dat/Tutorial.dat",
        titulo: "Tutorial guiado y tareas por nivel (Tutorial.dat)",
        prefijo: Some("PASO"),
        cantidad: Some("NumPasos"),
        tipo: None,
        recarga: "",
        plantilla: "' El tutorial guiado (D-562).\n[INIT]\nNumPasos=0\nBasicos=0\n",
    },
];

pub fn def(id: &str) -> Result<&'static Def> {
    DEFS.iter()
        .find(|d| d.id == id)
        .with_context(|| format!("archivo desconocido: {id}"))
}

fn hash(b: &[u8]) -> u64 {
    let mut h = DefaultHasher::new();
    b.hash(&mut h);
    h.finish()
}

pub struct Archivo {
    pub def: &'static Def,
    pub doc: Option<Doc>,
    /// De dónde se leyó.
    pub origen: PathBuf,
    /// Adónde se escribe.
    pub destino: PathBuf,
    pub error: Option<String>,
    /// Hash de lo que hay en `destino` (lo que leímos o escribimos); `None` si no existe.
    hash_destino: Option<u64>,
    bak_hecho: bool,
    pub guardado_en_sesion: bool,
}

/// Un cambio hecho en esta sesión (para la pantalla "Cambios").
#[derive(Debug, Clone, Serialize)]
pub struct Cambio {
    pub archivo: String,
    pub seccion: String,
    pub clave: String,
    pub antes: Option<String>,
    pub despues: Option<String>,
}

pub struct Store {
    /// Carpeta `Servidor/` del repo.
    pub repo: PathBuf,
    /// Carpeta de salida (si no se escribe en el repo).
    pub salida: PathBuf,
    pub en_repo: bool,
    pub archivos: Vec<Archivo>,
    pub cambios: Vec<Cambio>,
    /// Gráficos del cliente (vista previa, buscador, íconos nuevos). `None` si no se encontró
    /// `Cliente/` (el editor funciona igual, sin vistas previas).
    pub graficos: Option<crate::graficos::Graficos>,
    /// Por qué no hay gráficos.
    pub graficos_error: Option<String>,
    /// Carpeta con copias de charfiles para el editor de personajes (D-449). Por defecto
    /// `personajes/` en la raíz del repo (ignorada por git).
    pub charfiles: PathBuf,
}

fn resolver(base: &Path, rel: &str) -> PathBuf {
    ao_data::DataPaths::new(base, base).data(rel)
}

impl Store {
    pub fn abrir(repo: PathBuf, salida: PathBuf, en_repo: bool) -> Result<Store> {
        if !resolver(&repo, "Server.ini").exists() {
            bail!(
                "no encuentro {}: pasá la carpeta Servidor del juego con --servidor",
                repo.join("Server.ini").display()
            );
        }
        let charfiles = repo
            .parent()
            .map(|p| p.join("personajes"))
            .unwrap_or_else(|| PathBuf::from("personajes"));
        let mut s = Store {
            charfiles,
            repo,
            salida,
            en_repo,
            archivos: Vec::new(),
            cambios: Vec::new(),
            graficos: None,
            graficos_error: Some("no se abrió la carpeta Cliente/".into()),
        };
        for d in DEFS {
            let a = s.cargar(d);
            s.archivos.push(a);
        }
        Ok(s)
    }

    fn cargar(&self, d: &'static Def) -> Archivo {
        let en_repo = resolver(&self.repo, d.rel);
        let destino = if self.en_repo {
            en_repo.clone()
        } else {
            // En la salida se respeta el nombre real del archivo del repo.
            let rel = en_repo
                .strip_prefix(&self.repo)
                .map(Path::to_path_buf)
                .unwrap_or_else(|_| PathBuf::from(d.rel));
            self.salida.join(rel)
        };
        let origen = if destino.exists() {
            destino.clone()
        } else {
            en_repo
        };
        let mut a = Archivo {
            def: d,
            doc: None,
            origen: origen.clone(),
            destino: destino.clone(),
            error: None,
            hash_destino: None,
            bak_hecho: false,
            guardado_en_sesion: false,
        };
        match std::fs::read(&origen) {
            Ok(b) => {
                if origen == destino {
                    a.hash_destino = Some(hash(&b));
                }
                let doc = Doc::parse(&b);
                match doc.bytes() {
                    Ok(v) if v == b => a.doc = Some(doc),
                    _ => {
                        a.error = Some(
                            "no se puede editar: al volver a guardarlo cambiaría bytes que no \
                             tocaste (codificación rara)"
                                .into(),
                        )
                    }
                }
            }
            Err(_) if !d.plantilla.is_empty() && !origen.exists() => {
                // Todavía no existe: se empieza con la plantilla y se crea al guardar.
                a.doc = Some(Doc::desde_texto(d.plantilla));
            }
            Err(e) => a.error = Some(format!("no se pudo leer {}: {e}", origen.display())),
        }
        a
    }

    /// Abre los gráficos de `cliente` (`Cliente/`) con los agregados en `salida`
    /// (`cliente-editado/`). Si falla, el editor sigue sin vistas previas.
    pub fn abrir_cliente(&mut self, cliente: &Path, salida: &Path) {
        match crate::graficos::Graficos::abrir(cliente, salida) {
            Ok(g) => {
                self.graficos = Some(g);
                self.graficos_error = None;
            }
            Err(e) => {
                self.graficos = None;
                self.graficos_error = Some(format!("{e:#}"));
            }
        }
    }

    pub fn recargar(&mut self, id: &str) -> Result<()> {
        let d = def(id)?;
        let a = self.cargar(d);
        let i = self.idx(id)?;
        self.archivos[i] = a;
        Ok(())
    }

    fn idx(&self, id: &str) -> Result<usize> {
        self.archivos
            .iter()
            .position(|a| a.def.id == id)
            .with_context(|| format!("archivo desconocido: {id}"))
    }

    pub fn archivo(&self, id: &str) -> Result<&Archivo> {
        Ok(&self.archivos[self.idx(id)?])
    }

    pub fn doc(&self, id: &str) -> Result<&Doc> {
        let a = self.archivo(id)?;
        match &a.doc {
            Some(d) => Ok(d),
            None => bail!(
                "{}: {}",
                a.def.rel,
                a.error.clone().unwrap_or_else(|| "no cargado".into())
            ),
        }
    }

    /// Aplica `f` al documento y lo escribe en disco. Si algo falla, el documento en memoria
    /// queda como estaba.
    pub fn modificar<T>(&mut self, id: &str, f: impl FnOnce(&mut Doc) -> Result<T>) -> Result<T> {
        let i = self.idx(id)?;
        let a = &mut self.archivos[i];
        let Some(doc) = a.doc.as_mut() else {
            bail!("{} no está cargado", a.def.rel);
        };
        let copia = doc.clone();
        let r = f(doc).and_then(|t| {
            let bytes = doc.bytes()?;
            Ok((t, bytes))
        });
        let (t, bytes) = match r {
            Ok(x) => x,
            Err(e) => {
                a.doc = Some(copia);
                return Err(e);
            }
        };
        if let Err(e) = escribir(a, &bytes) {
            a.doc = Some(copia);
            return Err(e);
        }
        Ok(t)
    }

    /// Nombres de objetos, hechizos y NPCs que carga el juego.
    pub fn contexto(&self) -> Contexto {
        let mut c = Contexto {
            existentes: self.graficos.as_ref().map(|g| g.existentes.clone()),
            ..Default::default()
        };
        for (id, m) in [
            ("objetos", &mut c.objs),
            ("hechizos", &mut c.hechizos),
            ("npcs", &mut c.npcs),
        ] {
            if let Ok(doc) = self.doc(id) {
                let d = def(id).expect("def");
                for r in registros(doc, d) {
                    if r.cargado {
                        m.entry(r.num).or_insert(r.nombre);
                    }
                }
            }
        }
        c
    }
}

fn escribir(a: &mut Archivo, bytes: &[u8]) -> Result<()> {
    let dest = a.destino.clone();
    match std::fs::read(&dest) {
        Ok(actual) => {
            if Some(hash(&actual)) != a.hash_destino {
                bail!(
                    "{} cambió fuera del editor desde que lo abriste; no lo piso. Tocá \"Releer archivos del disco\" (arriba) para tomar la versión nueva.",
                    dest.display()
                );
            }
            if !a.bak_hecho && a.destino == a.origen && !a.guardado_en_sesion {
                // Respaldo del archivo tal como estaba antes de la primera escritura.
                let mut bak = dest.clone().into_os_string();
                bak.push(".bak");
                std::fs::write(PathBuf::from(&bak), &actual)
                    .with_context(|| format!("no se pudo crear el respaldo {bak:?}"))?;
                a.bak_hecho = true;
            }
        }
        Err(_) => {
            if a.hash_destino.is_some() {
                bail!(
                    "{} desapareció fuera del editor; tocá \"Releer archivos del disco\" (arriba).",
                    dest.display()
                );
            }
        }
    }
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("no se pudo crear la carpeta {}", dir.display()))?;
    }
    let mut tmp = dest.clone().into_os_string();
    tmp.push(".editor-tmp");
    let tmp = PathBuf::from(tmp);
    std::fs::write(&tmp, bytes)
        .with_context(|| format!("no se pudo escribir {}", tmp.display()))?;
    std::fs::rename(&tmp, &dest)
        .with_context(|| format!("no se pudo escribir {}", dest.display()))?;
    a.hash_destino = Some(hash(bytes));
    a.guardado_en_sesion = true;
    Ok(())
}

/// Un registro numerado (`[NPC500]`, `[OBJ12]`...).
#[derive(Debug, Clone, Serialize)]
pub struct Registro {
    pub num: i32,
    pub seccion: String,
    pub nombre: String,
    pub borrado: bool,
    /// `false` si el juego no lo carga (objeto/hechizo con número mayor a la cantidad de
    /// `[INIT]`, o sección repetida).
    pub cargado: bool,
    pub nota: String,
    /// Datos para mostrar en la lista.
    pub resumen: String,
}

fn num_seccion(nombre: &str, prefijo: &str) -> Option<i32> {
    let u = vb6compat::strings::ucase(nombre);
    let r = u.strip_prefix(prefijo)?;
    if r.is_empty() || !r.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    r.parse().ok()
}

pub fn cantidad_init(doc: &Doc, d: &Def) -> Option<i32> {
    d.cantidad
        .and_then(|k| doc.valor("INIT", k))
        .map(|v| vb6compat::strings::val(&v) as i32)
}

pub fn registros(doc: &Doc, d: &Def) -> Vec<Registro> {
    let Some(pre) = d.prefijo else {
        return Vec::new();
    };
    let tope = cantidad_init(doc, d);
    let mut vistos: HashMap<i32, usize> = HashMap::new();
    let mut out = Vec::new();
    for s in doc.secciones() {
        let Some(num) = num_seccion(&s.nombre, pre) else {
            continue;
        };
        let ents = doc.entradas(&s);
        let get = |k: &str| {
            ents.iter()
                .find(|(_, e)| e.clave.eq_ignore_ascii_case(k))
                .map(|(_, e)| e.valor.trim().to_string())
                .unwrap_or_default()
        };
        let nombre = match d.tipo {
            Some(TipoReg::Hechizo) => get("Nombre"),
            // D-190: las misiones también usan `Nombre`.
            None if d.id == "quests" => get("Nombre"),
            _ => get("Name"),
        };
        let resumen = match d.tipo {
            Some(TipoReg::Npc) => {
                let mut r = Vec::new();
                if get("Hostile") == "1" {
                    r.push("hostil".to_string());
                }
                if get("Comercia") == "1" {
                    r.push("comerciante".to_string());
                }
                let hp = get("MaxHP");
                if !hp.is_empty() {
                    r.push(format!("vida {hp}"));
                }
                r.join(" · ")
            }
            Some(TipoReg::Obj) => {
                let t = get("ObjType");
                let tipo = crate::campos::TIPOS_OBJ
                    .iter()
                    .find(|(k, _)| *k == t)
                    .map(|(_, v)| v.to_string())
                    .unwrap_or_default();
                // D-413: golpe o defensa mín–máx y nivel mínimo a la vista en la lista.
                let mut r = vec![tipo];
                let par = |a: &str, b: &str| {
                    let (mn, mx) = (get(a), get(b));
                    (!mx.is_empty() && mx != "0").then(|| format!("{}-{mx}", if mn.is_empty() { "0" } else { &mn }))
                };
                if let Some(g) = par("MinHIT", "MaxHIT") {
                    r.push(format!("golpe {g}"));
                }
                if let Some(d) = par("MinDEF", "MaxDEF") {
                    r.push(format!("def {d}"));
                }
                let niv = get("MinELV");
                if !niv.is_empty() && niv != "0" {
                    r.push(format!("niv {niv}"));
                }
                r.retain(|s| !s.is_empty());
                r.join(" · ")
            }
            Some(TipoReg::Hechizo) => {
                let m = get("ManaRequerido");
                if m.is_empty() {
                    String::new()
                } else {
                    format!("maná {m}")
                }
            }
            None => String::new(),
        };
        let mut cargado = true;
        let mut nota = String::new();
        if let Some(t) = tope {
            if num > t {
                cargado = false;
                nota = format!(
                    "El juego no lo carga: [INIT] {} = {t}",
                    d.cantidad.unwrap_or_default()
                );
            }
        }
        let n = vistos.entry(num).or_default();
        *n += 1;
        if *n > 1 {
            cargado = false;
            nota = format!("Sección [{}] repetida en el archivo", s.nombre);
        }
        out.push(Registro {
            num,
            seccion: s.nombre.clone(),
            nombre,
            borrado: doc.esta_borrado(&s),
            cargado,
            nota,
            resumen,
        });
    }
    out.sort_by_key(|r| r.num);
    out
}

/// Entradas de una sección como pares (clave, valor).
pub fn pares(doc: &Doc, seccion: &str) -> Vec<(String, String)> {
    match doc.seccion(seccion) {
        Some(s) => doc
            .entradas(&s)
            .into_iter()
            .map(|(_, e)| (e.clave, e.valor))
            .collect(),
        None => Vec::new(),
    }
}

/// Copia las líneas de una sección (sin la cabecera, sin las líneas vacías del final, sin la
/// marca de borrado) para crear un registro nuevo.
pub fn cuerpo_para_copiar(doc: &Doc, seccion: &str) -> Vec<String> {
    let Some(s) = doc.seccion(seccion) else {
        return Vec::new();
    };
    let mut v: Vec<String> = (s.cab + 1..s.fin)
        .map(|i| doc.lineas[i].texto.clone())
        .filter(|t| !t.trim_start().starts_with(crate::inidoc::MARCA_BORRADO))
        .collect();
    while v.last().map(|t| t.trim().is_empty()).unwrap_or(false) {
        v.pop();
    }
    // Comentarios sueltos del final (suelen ser el título del siguiente bloque).
    while v
        .last()
        .map(|t| !matches!(crate::inidoc::clasificar(t), Clase::Entrada(_)))
        .unwrap_or(false)
    {
        v.pop();
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D-413: la lista de objetos muestra tipo, golpe o defensa mín–máx y nivel mínimo.
    #[test]
    fn resumen_de_objetos() {
        let doc = Doc::parse(
            b"[OBJ1]\nName=Espada\nObjType=2\nMinHIT=4\nMaxHIT=8\nMinELV=5\n[OBJ2]\nName=Casco\nObjType=3\nMINDEF=10\nMAXDEF=15\n[OBJ3]\nName=Pocion\nObjType=11\n",
        );
        let r: Vec<String> = registros(&doc, def("objetos").unwrap()).into_iter().map(|r| r.resumen).collect();
        assert!(r[0].ends_with("golpe 4-8 · niv 5"), "{r:?}");
        assert!(r[1].ends_with("def 10-15"), "{r:?}");
        assert!(!r[2].contains("golpe") && !r[2].contains("niv"), "{r:?}");
    }
}
