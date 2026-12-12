//! Arma la carpeta de actualizaciones del cliente: copia cada archivo a `objetos/<sha256>` y
//! escribe `manifiesto.json` firmado. La carpeta resultante se sirve tal cual con el
//! `actualizaciones_dir` de `ao-server`.

pub mod datos_cliente;
pub mod mapas_cliente;

use anyhow::{bail, Context};
use ao_update::manifiesto::{self, Archivo, Contenido, FORMATO};
use ao_update::{SigningKey, ARCHIVO_VERSION, DIR_OBJETOS, DIR_PARCHE, NOMBRE_MANIFIESTO};
use std::fs;
use std::path::{Path, PathBuf};

/// Qué publicar.
#[derive(Debug, Clone)]
pub struct Publicacion {
    /// Carpeta del cliente (el `.exe` + recursos).
    pub origen: PathBuf,
    /// Carpeta de salida (se crea si no existe).
    pub salida: PathBuf,
    /// Ruta (relativa a `origen`, con `/`) del ejecutable del cliente.
    pub ejecutable: Option<String>,
    /// Número de versión (creciente).
    pub version: u64,
    /// Texto de la versión.
    pub version_texto: String,
    /// Rutas (relativas, con `/`) a dejar afuera; una carpeta deja afuera todo su contenido.
    pub excluir: Vec<String>,
    /// Borrar de `salida/objetos` lo que el manifiesto nuevo no usa.
    pub podar: bool,
}

/// Número de versión por defecto: segundos desde 1970 (siempre crece entre publicaciones).
pub fn version_por_defecto() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Recorre `dir` y devuelve las rutas relativas (con `/`) de todos los archivos, ordenadas.
fn listar(origen: &Path, excluir: &[String]) -> anyhow::Result<Vec<(String, PathBuf)>> {
    let mut out = Vec::new();
    let mut pila = vec![(String::new(), origen.to_path_buf())];
    while let Some((rel, dir)) = pila.pop() {
        let mut hijos: Vec<_> = fs::read_dir(&dir)
            .with_context(|| format!("leyendo {}", dir.display()))?
            .collect::<Result<_, _>>()?;
        hijos.sort_by_key(|e| e.file_name());
        for e in hijos {
            let nombre = e
                .file_name()
                .into_string()
                .map_err(|n| anyhow::anyhow!("nombre de archivo no UTF-8: {n:?}"))?;
            let ruta = if rel.is_empty() {
                nombre.clone()
            } else {
                format!("{rel}/{nombre}")
            };
            if rel.is_empty() && (nombre == DIR_PARCHE || nombre == ARCHIVO_VERSION) {
                continue;
            }
            if excluir.iter().any(|x| {
                ruta.eq_ignore_ascii_case(x)
                    || ruta
                        .to_lowercase()
                        .starts_with(&format!("{}/", x.to_lowercase()))
            }) {
                continue;
            }
            let tipo = e.file_type()?;
            if tipo.is_symlink() {
                bail!("{ruta} es un enlace simbólico; copiá el archivo real");
            } else if tipo.is_dir() {
                pila.push((ruta, e.path()));
            } else {
                manifiesto::validar_ruta(&ruta).map_err(anyhow::Error::msg)?;
                out.push((ruta, e.path()));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// Publica. Devuelve el contenido firmado.
pub fn publicar(p: &Publicacion, clave: &SigningKey) -> anyhow::Result<Contenido> {
    if !p.origen.is_dir() {
        bail!("no existe la carpeta {}", p.origen.display());
    }
    let archivos = listar(&p.origen, &p.excluir)?;
    if archivos.is_empty() {
        bail!("la carpeta {} está vacía", p.origen.display());
    }
    if let Some(e) = &p.ejecutable {
        if !archivos.iter().any(|(r, _)| r == e) {
            bail!("no está el ejecutable {e} en {}", p.origen.display());
        }
    }
    let objetos = p.salida.join(DIR_OBJETOS);
    fs::create_dir_all(&objetos).with_context(|| format!("creando {}", objetos.display()))?;
    let mut lista = Vec::with_capacity(archivos.len());
    for (ruta, path) in &archivos {
        let sha = ao_update::sha256_archivo(path).with_context(|| format!("leyendo {ruta}"))?;
        let tamano = fs::metadata(path)?.len();
        let dest = objetos.join(&sha);
        if fs::metadata(&dest)
            .map(|m| m.len() != tamano)
            .unwrap_or(true)
        {
            let tmp = objetos.join(format!("{sha}.tmp"));
            fs::copy(path, &tmp).with_context(|| format!("copiando {ruta}"))?;
            fs::rename(&tmp, &dest)?;
        }
        lista.push(Archivo {
            ruta: ruta.clone(),
            tamano,
            sha256: sha,
        });
    }
    let contenido = Contenido {
        formato: FORMATO,
        version: p.version,
        version_texto: p.version_texto.clone(),
        fecha: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ejecutable: p.ejecutable.clone(),
        archivos: lista,
    };
    let firmado = manifiesto::firmar(&contenido, clave)?;
    // Verificación de lo que se escribe, con la pública de la misma clave.
    manifiesto::verificar(&firmado, &clave.verifying_key().to_bytes())?;
    // El manifiesto va último y de forma atómica: nunca apunta a objetos que no están.
    let tmp = p.salida.join(format!("{NOMBRE_MANIFIESTO}.tmp"));
    fs::write(&tmp, &firmado)?;
    fs::rename(&tmp, p.salida.join(NOMBRE_MANIFIESTO))?;
    if p.podar {
        let usados: std::collections::HashSet<&str> = contenido
            .archivos
            .iter()
            .map(|a| a.sha256.as_str())
            .collect();
        for e in fs::read_dir(&objetos)?.flatten() {
            let n = e.file_name().to_string_lossy().into_owned();
            if !usados.contains(n.as_str()) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
    Ok(contenido)
}

/// `version-cliente.json` para incluir en el instalador (ZIP): así el primer arranque no
/// revisa archivo por archivo.
pub fn escribir_version(dir: &Path, c: &Contenido) -> anyhow::Result<()> {
    let v = ao_update::VersionLocal {
        version: c.version,
        version_texto: c.version_texto.clone(),
    };
    ao_update::guardar_version(dir, &v)?;
    Ok(())
}

/// Verifica una carpeta publicada: firma, y que cada objeto exista con el hash correcto.
pub fn verificar_carpeta(salida: &Path, publica: &[u8; 32]) -> anyhow::Result<Contenido> {
    let bytes = fs::read(salida.join(NOMBRE_MANIFIESTO))
        .with_context(|| format!("leyendo {}", salida.join(NOMBRE_MANIFIESTO).display()))?;
    let m = manifiesto::verificar(&bytes, publica)?;
    for a in &m.contenido.archivos {
        let p = salida.join(DIR_OBJETOS).join(&a.sha256);
        let h = ao_update::sha256_archivo(&p)
            .with_context(|| format!("falta el objeto de {}", a.ruta))?;
        if h != a.sha256 {
            bail!("el objeto de {} está dañado", a.ruta);
        }
    }
    Ok(m.contenido)
}

/// Par de claves nuevo `(privada, pública)` en base64.
pub fn generar_claves() -> anyhow::Result<(String, String)> {
    let mut semilla = [0u8; 32];
    getrandom::getrandom(&mut semilla)
        .map_err(|e| anyhow::anyhow!("sin números aleatorios: {e}"))?;
    Ok(manifiesto::claves_desde_semilla(semilla))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publica_y_verifica() {
        let base = std::env::temp_dir().join(format!("ao-publicar-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let origen = base.join("cliente");
        fs::create_dir_all(origen.join("Graficos")).unwrap();
        fs::create_dir_all(origen.join("Codigo")).unwrap();
        fs::write(origen.join("CoverAO.exe"), b"MZ exe").unwrap();
        fs::write(origen.join("Graficos/1.bmp"), b"bmp").unwrap();
        fs::write(origen.join("Graficos/2.bmp"), b"bmp").unwrap();
        fs::write(origen.join("Codigo/x.bas"), b"vb").unwrap();
        fs::write(origen.join(ARCHIVO_VERSION), b"{}").unwrap();
        let (privada, publica) = generar_claves().unwrap();
        let sk = manifiesto::clave_privada_desde_base64(&privada).unwrap();
        let pk = manifiesto::clave_publica_desde_base64(&publica).unwrap();
        let p = Publicacion {
            origen: origen.clone(),
            salida: base.join("salida"),
            ejecutable: Some("CoverAO.exe".into()),
            version: 10,
            version_texto: "diez".into(),
            excluir: vec!["codigo".into()],
            podar: true,
        };
        let c = publicar(&p, &sk).unwrap();
        let rutas: Vec<_> = c.archivos.iter().map(|a| a.ruta.as_str()).collect();
        assert_eq!(rutas, ["CoverAO.exe", "Graficos/1.bmp", "Graficos/2.bmp"]);
        // Dos archivos iguales: un solo objeto.
        assert_eq!(
            fs::read_dir(base.join("salida/objetos")).unwrap().count(),
            2
        );
        assert_eq!(verificar_carpeta(&p.salida, &pk).unwrap(), c);
        // Objeto dañado: la verificación lo detecta.
        fs::write(
            base.join("salida/objetos").join(&c.archivos[0].sha256),
            b"MZ otro",
        )
        .unwrap();
        assert!(verificar_carpeta(&p.salida, &pk).is_err());
        escribir_version(&origen, &c).unwrap();
        assert_eq!(ao_update::version_local(&origen).unwrap().version, 10);
        let _ = fs::remove_dir_all(&base);
    }
}
