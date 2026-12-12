//! Servidor HTTP del editor: sirve la página, los gráficos y la API JSON.

use crate::csm::Mapa;
use crate::recursos;
use crate::{sub, Config};
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tiny_http::{Header, Method, Request, Response, Server};
use vb6compat::ini::ProfileFile;

const INDEX_HTML: &str = include_str!("web/index.html");
const APP_JS: &str = include_str!("web/app.js");
const APP_CSS: &str = include_str!("web/app.css");

/// Claves de `Maps/MapaN.dat` que lee el servidor (`CargarMapa`, FileIO.bas).
const CLAVES_DAT: [&str; 7] = [
    "Pk",
    "StartPos",
    "MagiaSinEfecto",
    "InviSinEfecto",
    "ResuSinEfecto",
    "NoEncriptarMP",
    "BackUp",
];

/// Estado compartido entre los hilos que atienden pedidos.
pub struct Estado {
    cfg: Config,
    /// JSON con gráficos, cuerpos, cabezas, NPCs, objetos y partículas (se arma una vez).
    datos_json: String,
    /// Archivo de imagen por número (`Graficos/123.bmp` ⇒ 123).
    imagenes: HashMap<u32, PathBuf>,
}

/// Lo que viaja entre la página y el editor al abrir/guardar un mapa.
#[derive(Debug, Serialize, Deserialize)]
struct MapaJson {
    mapa: Mapa,
    /// Valores de `MapaN.dat` (`None` = la clave no está).
    dat: HashMap<String, String>,
    /// Si existía el `MapaN.dat`.
    #[serde(default)]
    dat_existe: bool,
}

fn mapas_en(dir: &Path) -> Vec<(u32, PathBuf)> {
    let mut v = Vec::new();
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_lowercase();
            if let Some(num) = n
                .strip_prefix("mapa")
                .and_then(|r| r.strip_suffix(".csm"))
                .and_then(|r| r.parse::<u32>().ok())
            {
                v.push((num, e.path()));
            }
        }
    }
    v.sort();
    v
}

/// Archivo `mapaN.<ext>` dentro de `dir` sin distinguir mayúsculas; si no existe, `mapaN.<ext>`.
fn archivo_mapa(dir: &Path, n: u32, ext: &str) -> (PathBuf, bool) {
    let buscado = format!("mapa{n}.{ext}");
    if let Ok(rd) = std::fs::read_dir(dir) {
        for e in rd.flatten() {
            if e.file_name().to_string_lossy().eq_ignore_ascii_case(&buscado) {
                return (e.path(), true);
            }
        }
    }
    (dir.join(buscado), false)
}

fn leer_dat(path: &Path, n: u32) -> (HashMap<String, String>, bool) {
    let mut m = HashMap::new();
    if !path.is_file() {
        return (m, false);
    }
    let p = ProfileFile::load(path);
    for k in CLAVES_DAT {
        if let Some(v) = p.get_opt(&format!("Mapa{n}"), k) {
            m.insert(k.to_string(), v);
        }
    }
    (m, true)
}

impl Estado {
    /// Lee los índices de gráficos y los `.dat` y arma el JSON para la página.
    pub fn cargar(cfg: Config) -> Result<Arc<Self>> {
        let init = sub(&cfg.cliente, "Init");
        let graficos = recursos::leer_graficos(&std::fs::read(sub(&init, "graficos.ind"))?);
        let cuerpos = recursos::leer_ind(
            &std::fs::read(sub(&init, "personajes.ind")).unwrap_or_default(),
            6,
        );
        let cabezas = recursos::leer_ind(
            &std::fs::read(sub(&init, "cabezas.ind")).unwrap_or_default(),
            4,
        );
        let dat = sub(&cfg.servidor, "Dat");
        let npcs = recursos::leer_npcs(&recursos::leer_texto(&sub(&dat, "NPCs.dat")));
        let objs = recursos::leer_objs(&recursos::leer_texto(&sub(&dat, "obj.dat")));
        let particulas =
            recursos::leer_particulas(&recursos::leer_texto(&sub(&init, "particulas.ini")));
        let mut imagenes = HashMap::new();
        if let Ok(rd) = std::fs::read_dir(sub(&cfg.cliente, "Graficos")) {
            for e in rd.flatten() {
                let nombre = e.file_name().to_string_lossy().to_lowercase();
                let Some((num, ext)) = nombre.split_once('.') else {
                    continue;
                };
                if !matches!(ext, "bmp" | "png" | "jpg") {
                    continue;
                }
                if let Ok(num) = num.parse::<u32>() {
                    // Si hay .bmp y .jpg del mismo número, gana el .bmp (el cliente usa .bmp).
                    if ext == "bmp" || !imagenes.contains_key(&num) {
                        imagenes.insert(num, e.path());
                    }
                }
            }
        }
        println!(
            "Cargados: {} gráficos, {} imágenes, {} NPCs, {} objetos, {} partículas",
            graficos.iter().filter(|g| g.is_some()).count(),
            imagenes.len(),
            npcs.len(),
            objs.len(),
            particulas.len()
        );
        let datos_json = serde_json::json!({
            "graficos": graficos,
            "cuerpos": cuerpos,
            "cabezas": cabezas,
            "npcs": npcs,
            "objs": objs,
            "particulas": particulas,
        })
        .to_string();
        Ok(Arc::new(Estado {
            cfg,
            datos_json,
            imagenes,
        }))
    }

    fn dir_maps_servidor(&self) -> PathBuf {
        sub(&self.cfg.servidor, "Maps")
    }
    fn dir_recursos_cliente(&self) -> PathBuf {
        sub(&self.cfg.cliente, "Recursos")
    }

    fn num_maps(&self) -> i64 {
        let p = ProfileFile::load(&sub(&self.cfg.servidor, "Dat/Map.dat"));
        p.get("INIT", "NumMaps").trim().parse().unwrap_or(0)
    }

    fn info(&self) -> serde_json::Value {
        let servidor: Vec<u32> = mapas_en(&self.dir_maps_servidor())
            .into_iter()
            .map(|m| m.0)
            .collect();
        let editados: Vec<u32> = if self.cfg.escribir_en_repo {
            Vec::new()
        } else {
            mapas_en(&self.cfg.salida).into_iter().map(|m| m.0).collect()
        };
        serde_json::json!({
            "mapas": servidor,
            "editados": editados,
            "salida": std::path::absolute(&self.cfg.salida).unwrap_or(self.cfg.salida.clone()),
            "escribir_en_repo": self.cfg.escribir_en_repo,
            "num_maps": self.num_maps(),
            "repo": self.cfg.repo,
        })
    }

    /// Abre un mapa. `origen`: `auto` (lo editado si existe, si no el del servidor),
    /// `servidor`, `cliente` o `salida`.
    fn abrir_mapa(&self, n: u32, origen: &str) -> Result<serde_json::Value, String> {
        let (srv, srv_ok) = archivo_mapa(&self.dir_maps_servidor(), n, "csm");
        let (cli, cli_ok) = archivo_mapa(&self.dir_recursos_cliente(), n, "csm");
        let (sal, sal_ok) = archivo_mapa(&self.cfg.salida, n, "csm");
        let sal_ok = sal_ok && !self.cfg.escribir_en_repo;
        let (path, origen_real) = match origen {
            "servidor" => (srv.clone(), "servidor"),
            "cliente" => (cli.clone(), "cliente"),
            "salida" => (sal.clone(), "salida"),
            _ if sal_ok => (sal.clone(), "salida"),
            _ if srv_ok => (srv.clone(), "servidor"),
            _ => (cli.clone(), "cliente"),
        };
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("no pude leer {}: {e}", path.display()))?;
        let mapa = Mapa::leer(&bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        // .dat: el de la salida si se está editando desde ahí, si no el del servidor.
        let (dat_sal, _) = archivo_mapa(&self.cfg.salida, n, "dat");
        let (dat_srv, _) = archivo_mapa(&self.dir_maps_servidor(), n, "dat");
        let (dat, dat_existe) = if origen_real == "salida" && dat_sal.is_file() {
            leer_dat(&dat_sal, n)
        } else {
            leer_dat(&dat_srv, n)
        };
        // ¿El cliente tiene el mismo mapa que el servidor?
        let difiere = if srv_ok && cli_ok {
            let a = std::fs::read(&srv).ok().and_then(|b| Mapa::leer(&b).ok());
            let b = std::fs::read(&cli).ok().and_then(|b| Mapa::leer(&b).ok());
            match (a, b) {
                (Some(mut a), Some(mut b)) => {
                    a.sobrante.clear();
                    b.sobrante.clear();
                    Some(a != b)
                }
                _ => None,
            }
        } else {
            None
        };
        Ok(serde_json::json!({
            "numero": n,
            "origen": origen_real,
            "archivo": path,
            "existe_servidor": srv_ok,
            "existe_cliente": cli_ok,
            "existe_salida": sal_ok,
            "difiere_cliente": difiere,
            "sobrante": mapa.sobrante.len(),
            "mapa": mapa,
            "dat": dat,
            "dat_existe": dat_existe,
        }))
    }

    /// Guarda el `.csm` (y el `.dat` si hace falta). Devuelve los archivos escritos.
    fn guardar_mapa(&self, n: u32, cuerpo: &str) -> Result<serde_json::Value, String> {
        if n == 0 || n > 32767 {
            return Err("el número de mapa tiene que estar entre 1 y 32767".into());
        }
        let j: MapaJson =
            serde_json::from_str(cuerpo).map_err(|e| format!("datos inválidos: {e}"))?;
        let problemas = j.mapa.validar();
        if !problemas.is_empty() {
            return Err(format!(
                "No se guardó. Problemas:\n- {}",
                problemas.join("\n- ")
            ));
        }
        let bytes = j.mapa.escribir(false);
        let mut escritos = Vec::new();
        let mut avisos = j.mapa.avisos();
        if avisos.len() > 5 {
            let resto = avisos.len() - 5;
            avisos.truncate(5);
            avisos.push(format!("… y {resto} avisos más"));
        }
        let hay_dat = j.dat_existe || j.dat.values().any(|v| !v.trim().is_empty());
        if self.cfg.escribir_en_repo {
            for dir in [self.dir_maps_servidor(), self.dir_recursos_cliente()] {
                let (p, existe) = archivo_mapa(&dir, n, "csm");
                if existe {
                    respaldar(&p)?;
                }
                std::fs::write(&p, &bytes)
                    .map_err(|e| format!("no pude escribir {}: {e}", p.display()))?;
                escritos.push(p);
            }
            if hay_dat {
                let (p, existe) = archivo_mapa(&self.dir_maps_servidor(), n, "dat");
                if existe {
                    respaldar(&p)?;
                }
                escribir_dat(&p, &p, n, &j.dat)?;
                escritos.push(p);
            }
            avisos.push(
                "Mapas.iao del cliente no se regenera: el cliente no lo usa (lee los mapaN.csm \
                 sueltos de Recursos/)."
                    .to_string(),
            );
        } else {
            std::fs::create_dir_all(&self.cfg.salida)
                .map_err(|e| format!("no pude crear {}: {e}", self.cfg.salida.display()))?;
            let p = self.cfg.salida.join(format!("mapa{n}.csm"));
            std::fs::write(&p, &bytes)
                .map_err(|e| format!("no pude escribir {}: {e}", p.display()))?;
            escritos.push(p);
            if hay_dat {
                let destino = self.cfg.salida.join(format!("mapa{n}.dat"));
                let (orig, _) = archivo_mapa(&self.dir_maps_servidor(), n, "dat");
                let base = if destino.is_file() { destino.clone() } else { orig };
                escribir_dat(&base, &destino, n, &j.dat)?;
                escritos.push(destino);
            }
        }
        let nm = self.num_maps();
        if nm > 0 && n as i64 > nm {
            avisos.push(format!(
                "El servidor sólo carga los mapas 1 a {nm} (NumMaps en Servidor/Dat/Map.dat). \
                 Para usar el mapa {n} hay que subir ese número."
            ));
        }
        Ok(serde_json::json!({
            "ok": true,
            "archivos": escritos.iter().map(|p| std::path::absolute(p).unwrap_or(p.clone())).collect::<Vec<_>>(),
            "avisos": avisos,
            "bytes": bytes.len(),
        }))
    }
}

/// Copia `p` a `p.bak` si todavía no hay respaldo (así el `.bak` es siempre el original).
fn respaldar(p: &Path) -> Result<(), String> {
    let mut bak = p.as_os_str().to_owned();
    bak.push(".bak");
    let bak = PathBuf::from(bak);
    if !bak.exists() {
        std::fs::copy(p, &bak).map_err(|e| format!("no pude respaldar {}: {e}", p.display()))?;
    }
    Ok(())
}

fn escribir_dat(
    base: &Path,
    destino: &Path,
    n: u32,
    valores: &HashMap<String, String>,
) -> Result<(), String> {
    let mut p = ProfileFile::load(base);
    let sec = format!("Mapa{n}");
    for k in CLAVES_DAT {
        let v = valores.get(k).map(|s| s.trim()).filter(|s| !s.is_empty());
        if v.is_some() || p.get_opt(&sec, k).is_some() {
            p.set(&sec, k, v);
        }
    }
    p.save(destino)
        .map_err(|e| format!("no pude escribir {}: {e}", destino.display()))
}

fn header(k: &str, v: &str) -> Header {
    Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("encabezado válido")
}

fn responder(req: Request, codigo: u16, tipo: &str, cuerpo: Vec<u8>) {
    let r = Response::from_data(cuerpo)
        .with_status_code(codigo)
        .with_header(header("Content-Type", tipo))
        .with_header(header("Cache-Control", "no-store"));
    let _ = req.respond(r);
}

fn responder_json(req: Request, r: Result<serde_json::Value, String>) {
    match r {
        Ok(v) => responder(
            req,
            200,
            "application/json; charset=utf-8",
            v.to_string().into_bytes(),
        ),
        Err(e) => responder(
            req,
            400,
            "application/json; charset=utf-8",
            serde_json::json!({ "error": e }).to_string().into_bytes(),
        ),
    }
}

fn atender(est: &Estado, mut req: Request) {
    let url = req.url().to_string();
    let (ruta, consulta) = url.split_once('?').unwrap_or((&url, ""));
    let param = |k: &str| {
        consulta
            .split('&')
            .filter_map(|p| p.split_once('='))
            .find(|(kk, _)| *kk == k)
            .map(|(_, v)| v.to_string())
            .unwrap_or_default()
    };
    let metodo = req.method().clone();
    match (&metodo, ruta) {
        (Method::Get, "/") | (Method::Get, "/index.html") => responder(
            req,
            200,
            "text/html; charset=utf-8",
            INDEX_HTML.as_bytes().to_vec(),
        ),
        (Method::Get, "/app.js") => responder(
            req,
            200,
            "text/javascript; charset=utf-8",
            APP_JS.as_bytes().to_vec(),
        ),
        (Method::Get, "/app.css") => responder(
            req,
            200,
            "text/css; charset=utf-8",
            APP_CSS.as_bytes().to_vec(),
        ),
        (Method::Get, "/api/info") => responder_json(req, Ok(est.info())),
        (Method::Get, "/api/datos") => responder(
            req,
            200,
            "application/json; charset=utf-8",
            est.datos_json.as_bytes().to_vec(),
        ),
        (Method::Get, r) if r.starts_with("/api/mapa/") => {
            let r = match r["/api/mapa/".len()..].parse::<u32>() {
                Ok(n) => est.abrir_mapa(n, &param("origen")),
                Err(_) => Err("número de mapa inválido".into()),
            };
            responder_json(req, r);
        }
        (Method::Post, r) if r.starts_with("/api/mapa/") => {
            let mut cuerpo = String::new();
            let r = match req.as_reader().read_to_string(&mut cuerpo) {
                Err(e) => Err(format!("no pude leer el pedido: {e}")),
                Ok(_) => match r["/api/mapa/".len()..].parse::<u32>() {
                    Ok(n) => est.guardar_mapa(n, &cuerpo),
                    Err(_) => Err("número de mapa inválido".into()),
                },
            };
            if let Ok(v) = &r {
                println!("Guardado: {}", v["archivos"]);
            }
            responder_json(req, r);
        }
        (Method::Get, r) if r.starts_with("/grafico/") => {
            let n = r["/grafico/".len()..].parse::<u32>().ok();
            match n.and_then(|n| est.imagenes.get(&n)) {
                Some(p) => match std::fs::read(p) {
                    Ok(b) => {
                        let tipo = match p.extension().and_then(|e| e.to_str()) {
                            Some(e) if e.eq_ignore_ascii_case("png") => "image/png",
                            Some(e) if e.eq_ignore_ascii_case("jpg") => "image/jpeg",
                            _ => "image/bmp",
                        };
                        let resp = Response::from_data(b)
                            .with_header(header("Content-Type", tipo))
                            .with_header(header("Cache-Control", "max-age=3600"));
                        let _ = req.respond(resp);
                    }
                    Err(_) => responder(req, 404, "text/plain", b"no encontrado".to_vec()),
                },
                None => responder(req, 404, "text/plain", b"no encontrado".to_vec()),
            }
        }
        _ => responder(
            req,
            404,
            "text/plain; charset=utf-8",
            b"no encontrado".to_vec(),
        ),
    }
}

/// Atiende pedidos con unos pocos hilos (la página pide muchas imágenes a la vez).
pub fn servir(server: Server, est: Arc<Estado>) {
    let server = Arc::new(server);
    let hilos: Vec<_> = (0..4)
        .map(|_| {
            let s = Arc::clone(&server);
            let e = Arc::clone(&est);
            std::thread::spawn(move || {
                while let Ok(req) = s.recv() {
                    atender(&e, req);
                }
            })
        })
        .collect();
    for h in hilos {
        let _ = h.join();
    }
}
