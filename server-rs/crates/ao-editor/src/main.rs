//! `ao-editor`: editor de mapas de CoverAO.
//!
//! Levanta un servidor HTTP local y sirve una página web (embebida en el ejecutable) para ver y
//! editar los mapas `.csm`. Los gráficos salen de `Cliente/Graficos/*.bmp` y de
//! `Cliente/Init/graficos.ind`; los nombres de NPCs y objetos, de `Servidor/Dat/`.
//!
//! Guarda en `datos-editados/Maps/` (o `--salida`) y **no toca** los mapas originales de
//! `Servidor/` ni `Cliente/`. La vieja opción `--escribir-en-repo` se rechaza.

mod web;

/// Los lectores viven en `ao-recursos` (compartidos con el cliente nuevo).
use ao_recursos::{csm, recursos};

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

const AYUDA: &str = "\
Editor de mapas de CoverAO

Uso: ao-editor [opciones]

  --datos CARPETA       carpeta del repo (la que tiene Servidor/ y Cliente/).
                        Si no se indica, se busca desde la carpeta actual hacia arriba.
  --salida CARPETA      dónde se guardan los mapas editados (por defecto: datos-editados/Maps/ del repo
                        en la carpeta actual).
  --puerto N            puerto de la página (por defecto 8765).
  --host IP             dirección donde escuchar (por defecto 127.0.0.1, sólo esta PC).
  --no-abrir            no abrir el navegador automáticamente.
  --ayuda               muestra esta ayuda.
";

/// Configuración elegida por argumentos.
#[derive(Debug, Clone)]
pub struct Config {
    pub repo: PathBuf,
    pub servidor: PathBuf,
    pub cliente: PathBuf,
    pub salida: PathBuf,
    pub escribir_en_repo: bool,
    pub host: String,
    pub puerto: u16,
    pub abrir: bool,
}

fn buscar_repo() -> Option<PathBuf> {
    let mut d = std::env::current_dir().ok()?;
    loop {
        if d.join("Servidor").join("Maps").is_dir() || d.join("Servidor").join("maps").is_dir() {
            return Some(d);
        }
        if !d.pop() {
            return None;
        }
    }
}

/// Subcarpeta sin distinguir mayúsculas (los datos vienen de Windows).
pub fn sub(base: &Path, rel: &str) -> PathBuf {
    vb6compat::path::resolve_ci(base, rel)
}

fn leer_args() -> Result<Config> {
    let mut args = std::env::args().skip(1);
    let mut datos: Option<PathBuf> = None;
    let mut salida: Option<PathBuf> = None;
    let escribir = false;
    let mut puerto = 8765u16;
    let mut host = "127.0.0.1".to_string();
    let mut abrir = true;
    while let Some(a) = args.next() {
        let mut valor = |n: &str| args.next().with_context(|| format!("falta el valor de {n}"));
        match a.as_str() {
            "--datos" => datos = Some(valor("--datos")?.into()),
            "--salida" => salida = Some(valor("--salida")?.into()),
            "--escribir-en-repo" => anyhow::bail!(
                "--escribir-en-repo ya no existe: Servidor/ y Cliente/ tienen los datos originales y no \
                 se tocan. El editor guarda en datos-editados/Maps/, que se despliega encima."
            ),
            "--puerto" => {
                puerto = valor("--puerto")?
                    .parse()
                    .context("--puerto tiene que ser un número")?
            }
            "--host" => host = valor("--host")?,
            "--no-abrir" => abrir = false,
            "--ayuda" | "-h" | "--help" => {
                print!("{AYUDA}");
                std::process::exit(0);
            }
            otro => bail!("opción desconocida: {otro}\n\n{AYUDA}"),
        }
    }
    let repo = match datos {
        Some(d) => d,
        None => buscar_repo().context(
            "no encontré la carpeta del repo (con Servidor/Maps). Indicala con --datos CARPETA",
        )?,
    };
    let servidor = sub(&repo, "Servidor");
    let cliente = sub(&repo, "Cliente");
    if !sub(&servidor, "Maps").is_dir() {
        bail!("no existe {}", servidor.join("Maps").display());
    }
    if !sub(&cliente, "Init/graficos.ind").is_file() {
        bail!(
            "no existe {} (hace falta para ver los gráficos)",
            cliente.join("Init/graficos.ind").display()
        );
    }
    // Por defecto en `datos-editados/Maps` del repo: el despliegue la copia encima de los
    // mapas originales (servidor) y de Recursos/ (parche del cliente).
    let salida = salida.unwrap_or_else(|| repo.join("datos-editados").join("Maps"));
    Ok(Config {
        repo,
        servidor,
        cliente,
        salida,
        escribir_en_repo: escribir,
        host,
        puerto,
        abrir,
    })
}

fn abrir_navegador(url: &str) {
    #[cfg(windows)]
    let r = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let r = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let r = std::process::Command::new("xdg-open")
        .arg(url)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn();
    if r.is_err() {
        println!("(no pude abrir el navegador; abrí la dirección a mano)");
    }
}

fn main() {
    if let Err(e) = correr() {
        eprintln!("Error: {e:#}");
        std::process::exit(1);
    }
}

fn correr() -> Result<()> {
    let cfg = leer_args()?;
    println!("Datos del juego: {}", cfg.repo.display());
    if cfg.escribir_en_repo {
        println!(
            "ATENCIÓN: --escribir-en-repo activo. Al guardar se escribe en {} y {} (con copia .bak).",
            sub(&cfg.servidor, "Maps").display(),
            sub(&cfg.cliente, "Recursos").display()
        );
    } else {
        println!(
            "Los mapas guardados van a: {}",
            std::path::absolute(&cfg.salida)
                .unwrap_or(cfg.salida.clone())
                .display()
        );
    }
    let estado = web::Estado::cargar(cfg.clone())?;
    let dir = format!("{}:{}", cfg.host, cfg.puerto);
    let server = tiny_http::Server::http(&dir)
        .map_err(|e| anyhow::anyhow!("no pude escuchar en {dir}: {e} (¿ya hay otro editor abierto? probá con --puerto)"))?;
    let url = format!("http://{dir}/");
    println!("Editor listo en {url}  (cerrá esta ventana o apretá Ctrl+C para salir)");
    if cfg.abrir {
        abrir_navegador(&url);
    }
    web::servir(server, estado);
    Ok(())
}
