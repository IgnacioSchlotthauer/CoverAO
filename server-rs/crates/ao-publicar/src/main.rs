//! `ao-publicar`: arma y firma la carpeta de actualizaciones del cliente.
//!
//! ```text
//! ao-publicar generar-clave
//! ao-publicar clave-publica [--clave ARCHIVO]
//! ao-publicar armar --origen DIR --salida DIR [--ejecutable RUTA] [--version N] [--texto T]
//!                   [--excluir RUTA]... [--clave ARCHIVO] [--version-en DIR] [--podar]
//! ao-publicar verificar --salida DIR [--publica BASE64]
//! ao-publicar datos-cliente --servidor DIR [--editados DIR] --salida ARCHIVO
//! ao-publicar graficos-nuevos --cliente DIR --nuevos DIR
//! ao-publicar mapas-cliente --servidor DIR --editados DIR --cliente DIR
//! ```
//!
//! La clave privada se lee de `--clave ARCHIVO` (un archivo con la clave en base64) o de la
//! variable de entorno `CLIENTE_CLAVE_FIRMA`. Guía: `server-rs/deploy/ACTUALIZACIONES.md`.

use anyhow::{bail, Context};
use ao_publicar::Publicacion;
use ao_update::manifiesto;
use std::path::PathBuf;

const AYUDA: &str = "\
Uso:
  ao-publicar generar-clave
      Imprime un par de claves nuevo. La PRIVADA va al secreto CLIENTE_CLAVE_FIRMA de GitHub.
  ao-publicar clave-publica [--clave ARCHIVO]
      Imprime la clave pública de la privada (CLIENTE_CLAVE_FIRMA o --clave).
  ao-publicar armar --origen DIR --salida DIR [--ejecutable RUTA] [--version N] [--texto T]
                    [--excluir RUTA]... [--clave ARCHIVO] [--version-en DIR] [--podar]
      Copia los archivos de --origen a --salida/objetos/ y escribe --salida/manifiesto.json
      firmado. --version por defecto: segundos desde 1970. --version-en escribe
      version-cliente.json en esa carpeta (para el ZIP del instalador).
  ao-publicar verificar --salida DIR [--publica BASE64]
      Verifica la firma y los archivos de una carpeta ya armada.
  ao-publicar datos-cliente --servidor DIR [--editados DIR] --salida ARCHIVO
      Escribe el coverao-datos.json del cliente (criaturas de cada mapa, oro, experiencia,
      drops y objetos) con los datos de --servidor y, encima, los de --editados.
  ao-publicar graficos-nuevos --cliente DIR --nuevos DIR
      Agrega a la carpeta del cliente --cliente (la que se va a publicar) los gráficos que se
      subieron con el editor de datos (--nuevos, normalmente cliente-editado/): copia los .bmp
      y los suma al final de Init/graficos.ind y Init/minimap.dat. También copia los sonidos
      de --nuevos/WAV/<n>.wav a Recursos/WAV/ (sin pisar ningún sonido original).
  ao-publicar mapas-cliente --servidor DIR --editados DIR --cliente DIR
      Copia a --cliente (Recursos/ del cliente que se publica) los .csm de --editados que no le
      cambian el aspecto al cliente: mapas nuevos, mapas cuyo original era igual en --servidor
      y --cliente, o editados con los gráficos del cliente. Avisa de los que deja afuera.
";

fn clave_privada(archivo: Option<&PathBuf>) -> anyhow::Result<ao_update::SigningKey> {
    let texto = match archivo {
        Some(p) => {
            std::fs::read_to_string(p).with_context(|| format!("leyendo {}", p.display()))?
        }
        None => std::env::var("CLIENTE_CLAVE_FIRMA").map_err(|_| {
            anyhow::anyhow!(
                "falta la clave privada: usá --clave ARCHIVO o la variable CLIENTE_CLAVE_FIRMA"
            )
        })?,
    };
    Ok(manifiesto::clave_privada_desde_base64(&texto)?)
}

fn main() {
    if let Err(e) = correr() {
        eprintln!("ERROR: {e:#}");
        std::process::exit(1);
    }
}

fn correr() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let Some(cmd) = args.next() else {
        print!("{AYUDA}");
        return Ok(());
    };
    let resto: Vec<String> = args.collect();
    let mut opciones: Vec<(String, Option<String>)> = Vec::new();
    let mut i = 0;
    while i < resto.len() {
        let k = &resto[i];
        if !k.starts_with("--") {
            bail!("argumento inesperado: {k}\n\n{AYUDA}");
        }
        if k == "--podar" {
            opciones.push((k.clone(), None));
            i += 1;
            continue;
        }
        let v = resto
            .get(i + 1)
            .with_context(|| format!("falta el valor de {k}"))?;
        opciones.push((k.clone(), Some(v.clone())));
        i += 2;
    }
    let uno = |k: &str| -> Option<String> {
        opciones
            .iter()
            .rev()
            .find(|(n, _)| n == k)
            .and_then(|(_, v)| v.clone())
    };
    let conocidas: &[&str] = match cmd.as_str() {
        "generar-clave" => &[],
        "clave-publica" => &["--clave"],
        "armar" => &[
            "--origen",
            "--salida",
            "--ejecutable",
            "--version",
            "--texto",
            "--excluir",
            "--clave",
            "--version-en",
            "--podar",
        ],
        "verificar" => &["--salida", "--publica"],
        "datos-cliente" => &["--servidor", "--editados", "--salida"],
        "graficos-nuevos" => &["--cliente", "--nuevos"],
        "mapas-cliente" => &["--servidor", "--editados", "--cliente"],
        "-h" | "--help" | "ayuda" => {
            print!("{AYUDA}");
            return Ok(());
        }
        otro => bail!("comando desconocido: {otro}\n\n{AYUDA}"),
    };
    if let Some((k, _)) = opciones
        .iter()
        .find(|(k, _)| !conocidas.contains(&k.as_str()))
    {
        bail!("opción desconocida para {cmd}: {k}");
    }

    if cmd == "mapas-cliente" {
        use ao_publicar::mapas_cliente::{copiar, Decision};
        let servidor = PathBuf::from(uno("--servidor").context("falta --servidor")?);
        let editados = PathBuf::from(uno("--editados").context("falta --editados")?);
        let cliente = PathBuf::from(uno("--cliente").context("falta --cliente")?);
        let r = copiar(&servidor, &editados, &cliente)?;
        let mandados = r
            .iter()
            .filter(|(_, d)| matches!(d, Decision::Mandar(_)))
            .count();
        for (n, d) in &r {
            if let Decision::NoMandar(motivo) = d {
                println!("::notice::{n}: no se le manda al cliente: {motivo}");
            }
        }
        println!("Mapas editados para el cliente: {mandados} de {}", r.len());
        return Ok(());
    }

    match cmd.as_str() {
        "generar-clave" => {
            let (privada, publica) = ao_publicar::generar_claves()?;
            println!("Clave PRIVADA (secreto de GitHub CLIENTE_CLAVE_FIRMA; no la compartas):");
            println!("{privada}");
            println!();
            println!("Clave pública (va dentro del cliente; no es secreta):");
            println!("{publica}");
        }
        "clave-publica" => {
            let sk = clave_privada(uno("--clave").map(PathBuf::from).as_ref())?;
            println!("{}", manifiesto::clave_publica_de(&sk));
        }
        "armar" => {
            let origen = uno("--origen").context("falta --origen")?;
            let salida = uno("--salida").context("falta --salida")?;
            let sk = clave_privada(uno("--clave").map(PathBuf::from).as_ref())?;
            let version = match uno("--version") {
                Some(v) => v.parse().context("--version tiene que ser un número")?,
                None => ao_publicar::version_por_defecto(),
            };
            let p = Publicacion {
                origen: origen.into(),
                salida: salida.into(),
                ejecutable: uno("--ejecutable"),
                version,
                version_texto: uno("--texto").unwrap_or_else(|| version.to_string()),
                excluir: opciones
                    .iter()
                    .filter(|(k, _)| k == "--excluir")
                    .filter_map(|(_, v)| v.clone())
                    .collect(),
                podar: opciones.iter().any(|(k, _)| k == "--podar"),
            };
            let c = ao_publicar::publicar(&p, &sk)?;
            let total: u64 = c.archivos.iter().map(|a| a.tamano).sum();
            println!(
                "Publicada la versión {} ({}): {} archivos, {:.1} MB, en {}",
                c.version,
                c.version_texto,
                c.archivos.len(),
                total as f64 / 1e6,
                p.salida.display()
            );
            if let Some(d) = uno("--version-en") {
                ao_publicar::escribir_version(std::path::Path::new(&d), &c)?;
                println!("Escrito {d}/{}", ao_update::ARCHIVO_VERSION);
            }
        }
        "verificar" => {
            let salida = uno("--salida").context("falta --salida")?;
            let publica = match uno("--publica") {
                Some(b) => manifiesto::clave_publica_desde_base64(&b)
                    .context("--publica no es una clave pública válida")?,
                None => {
                    let sk = clave_privada(None)?;
                    sk.verifying_key().to_bytes()
                }
            };
            let c = ao_publicar::verificar_carpeta(std::path::Path::new(&salida), &publica)?;
            println!(
                "OK: versión {} ({}), {} archivos verificados",
                c.version,
                c.version_texto,
                c.archivos.len()
            );
        }
        "datos-cliente" => {
            let servidor = uno("--servidor").context("falta --servidor")?;
            let salida = uno("--salida").context("falta --salida")?;
            let editados = uno("--editados").map(PathBuf::from).filter(|p| {
                if !p.is_dir() {
                    println!("No existe {}: sin datos editados.", p.display());
                }
                p.is_dir()
            });
            let origen = ao_publicar::datos_cliente::Origen {
                servidor: servidor.into(),
                editados,
            };
            let d = ao_publicar::datos_cliente::escribir(&origen, std::path::Path::new(&salida))?;
            println!(
                "Escrito {salida}: {} objetos, {} criaturas, {} mapas",
                d.objetos.len(),
                d.npcs.len(),
                d.mapas.len()
            );
        }
        "graficos-nuevos" => {
            let cliente = uno("--cliente").context("falta --cliente")?;
            let nuevos = uno("--nuevos").context("falta --nuevos")?;
            let n = ao_recursos::nuevos::aplicar(
                std::path::Path::new(&cliente),
                std::path::Path::new(&nuevos),
            )
            .map_err(anyhow::Error::msg)?;
            println!("Gráficos y sonidos nuevos agregados a {cliente}: {n}");
        }
        _ => unreachable!(),
    }
    Ok(())
}
