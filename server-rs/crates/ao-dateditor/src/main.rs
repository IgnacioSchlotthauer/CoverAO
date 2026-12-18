//! `ao-dateditor`: servidor web local para editar NPCs, objetos, hechizos, balance y GMs.

use anyhow::{bail, Context, Result};
use ao_dateditor::api::manejar;
use ao_dateditor::store::Store;
use std::io::Read;
use std::path::{Path, PathBuf};

const AYUDA: &str = "\
ao-dateditor: editor de datos del juego (NPCs, objetos, hechizos, balance, GMs).

Uso: ao-dateditor [opciones]

  --servidor CARPETA   carpeta Servidor/ del repo (por defecto la busca sola)
  --salida CARPETA     dónde guardar los archivos editados
                       (por defecto datos-editados/, al lado de la carpeta Servidor/)
  --cliente CARPETA    carpeta Cliente/ del repo, para ver los gráficos
                       (por defecto la que está al lado de Servidor/)
  --salida-cliente CARPETA
                       dónde guardar los gráficos nuevos (por defecto cliente-editado/,
                       al lado de Servidor/; Cliente/ nunca se toca)
  --charfiles CARPETA  copias de charfiles (.chr) para el editor de personajes
                       (por defecto personajes/, al lado de Servidor/; git la ignora)
  --puerto N           puerto de la web (por defecto 8766)
  --no-abrir           no abrir el navegador al arrancar
  --ayuda              esta ayuda
";

struct Opciones {
    servidor: Option<PathBuf>,
    salida: Option<PathBuf>,
    cliente: Option<PathBuf>,
    salida_cliente: Option<PathBuf>,
    charfiles: Option<PathBuf>,
    en_repo: bool,
    puerto: u16,
    abrir: bool,
}

fn opciones() -> Result<Opciones> {
    let mut o = Opciones {
        servidor: None,
        salida: None,
        cliente: None,
        salida_cliente: None,
        charfiles: None,
        en_repo: false,
        puerto: 8766,
        abrir: true,
    };
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valor = |n: &str| {
            args.next()
                .with_context(|| format!("falta el valor de {n}"))
        };
        match a.as_str() {
            "--servidor" => o.servidor = Some(PathBuf::from(valor(&a)?)),
            "--salida" => o.salida = Some(PathBuf::from(valor(&a)?)),
            "--escribir-en-repo" => anyhow::bail!(
                "--escribir-en-repo ya no existe: Servidor/ tiene los datos originales y no se toca. \
                 El editor guarda en datos-editados/, que se despliega encima."
            ),
            "--cliente" => o.cliente = Some(PathBuf::from(valor(&a)?)),
            "--salida-cliente" => o.salida_cliente = Some(PathBuf::from(valor(&a)?)),
            "--charfiles" => o.charfiles = Some(PathBuf::from(valor(&a)?)),
            "--puerto" => {
                o.puerto = valor(&a)?
                    .parse()
                    .context("el puerto tiene que ser un número")?
            }
            "--no-abrir" => o.abrir = false,
            "--ayuda" | "-h" | "--help" => {
                print!("{AYUDA}");
                std::process::exit(0);
            }
            x => bail!("opción desconocida: {x}\n\n{AYUDA}"),
        }
    }
    Ok(o)
}

/// Busca `Servidor/` desde la carpeta actual y desde la del ejecutable, subiendo carpetas.
fn buscar_servidor() -> Option<PathBuf> {
    let mut bases = vec![];
    if let Ok(d) = std::env::current_dir() {
        bases.push(d);
    }
    if let Some(d) = std::env::current_exe()
        .ok()
        .and_then(|e| e.parent().map(Path::to_path_buf))
    {
        bases.push(d);
    }
    for b in bases {
        let mut p: Option<&Path> = Some(&b);
        while let Some(d) = p {
            for cand in [d.join("Servidor"), d.to_path_buf()] {
                if cand.join("Server.ini").exists() && cand.join("Dat").is_dir() {
                    return Some(cand);
                }
            }
            p = d.parent();
        }
    }
    None
}

fn abrir_navegador(url: &str) {
    let r = if cfg!(windows) {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", url])
            .spawn()
    } else if cfg!(target_os = "macos") {
        std::process::Command::new("open").arg(url).spawn()
    } else {
        std::process::Command::new("xdg-open").arg(url).spawn()
    };
    if r.is_err() {
        println!("Abrí el navegador en {url}");
    }
}

fn main() -> Result<()> {
    let o = opciones()?;
    let servidor = match o.servidor {
        Some(s) => s,
        None => buscar_servidor().context(
            "no encontré la carpeta Servidor/ del juego; corré el programa desde el repo o \
             pasá --servidor RUTA",
        )?,
    };
    // Ruta absoluta sin canonicalize (en Windows daría rutas \\?\C:\... feas de mostrar).
    let servidor = if servidor.is_absolute() {
        servidor
    } else {
        std::env::current_dir()?.join(servidor)
    };
    // Por defecto, `datos-editados/` al lado de `Servidor/` (en la raíz del repo).
    let salida = match o.salida {
        Some(s) if s.is_absolute() => s,
        Some(s) => std::env::current_dir()?.join(s),
        None => servidor
            .parent()
            .map(|p| p.join("datos-editados"))
            .unwrap_or_else(|| PathBuf::from("datos-editados")),
    };
    let mut st = Store::abrir(servidor.clone(), salida.clone(), o.en_repo)?;
    let absoluta = |p: PathBuf| -> Result<PathBuf> {
        Ok(if p.is_absolute() { p } else { std::env::current_dir()?.join(p) })
    };
    let raiz = servidor.parent().map(Path::to_path_buf).unwrap_or_default();
    let cliente = match o.cliente {
        Some(c) => absoluta(c)?,
        None => raiz.join("Cliente"),
    };
    let salida_cliente = match o.salida_cliente {
        Some(c) => absoluta(c)?,
        None => raiz.join("cliente-editado"),
    };
    st.abrir_cliente(&cliente, &salida_cliente);
    if let Some(c) = o.charfiles {
        st.charfiles = absoluta(c)?;
    }
    let dir = format!("127.0.0.1:{}", o.puerto);
    let server = tiny_http::Server::http(&dir).map_err(|e| {
        anyhow::anyhow!(
            "no pude abrir {dir} ({e}); ¿ya hay otro editor abierto? probá --puerto 8767"
        )
    })?;
    let url = format!("http://{dir}/");
    println!("Editor de datos de CoverAO");
    println!("  Datos del juego: {}", servidor.display());
    if o.en_repo {
        println!("  Guardando DIRECTO en el repo (con respaldo .bak)");
    } else {
        println!("  Guardando en:    {}", salida.display());
    }
    for a in &st.archivos {
        if let Some(e) = &a.error {
            println!("  ! {}: {e}", a.def.rel);
        }
    }
    match &st.graficos_error {
        None => println!(
            "  Gráficos:        {} (los nuevos van a {})",
            cliente.display(),
            salida_cliente.display()
        ),
        Some(e) => println!("  ! Sin vistas previas de gráficos: {e}"),
    }
    println!("  Abrí {url} en el navegador. Para cerrar: Ctrl+C.");
    if o.abrir {
        abrir_navegador(&url);
    }
    let hosts = [
        format!("127.0.0.1:{}", o.puerto),
        format!("localhost:{}", o.puerto),
    ];
    for mut req in server.incoming_requests() {
        let metodo = req.method().as_str().to_string();
        let url = req.url().to_string();
        // Sólo desde esta máquina y desde la propia página (evita que otra web toque los datos).
        let host_ok = req
            .headers()
            .iter()
            .find(|h| h.field.equiv("Host"))
            .map(|h| {
                hosts
                    .iter()
                    .any(|x| h.value.as_str().eq_ignore_ascii_case(x))
            })
            .unwrap_or(false);
        let json_ok = metodo != "POST"
            || req.headers().iter().any(|h| {
                h.field.equiv("Content-Type") && h.value.as_str().starts_with("application/json")
            });
        let resp = if !host_ok || !json_ok {
            ao_dateditor::api::Respuesta {
                status: 403,
                tipo: "text/plain; charset=utf-8",
                cuerpo: b"prohibido".to_vec(),
            }
        } else {
            let mut cuerpo = Vec::new();
            if req
                .as_reader()
                .take(32 * 1024 * 1024)
                .read_to_end(&mut cuerpo)
                .is_err()
            {
                continue;
            }
            manejar(&mut st, &metodo, &url, &cuerpo)
        };
        let ct = tiny_http::Header::from_bytes("Content-Type", resp.tipo).expect("header");
        let nc = tiny_http::Header::from_bytes("Cache-Control", "no-store").expect("header");
        let r = tiny_http::Response::from_data(resp.cuerpo)
            .with_status_code(resp.status)
            .with_header(ct)
            .with_header(nc);
        let _ = req.respond(r);
    }
    Ok(())
}
