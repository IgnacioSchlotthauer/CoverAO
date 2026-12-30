//! Aplicación atómica de un parche ya bajado y verificado.
//!
//! Para cada archivo: el viejo se mueve a un respaldo (`.parche/v<n>/respaldo/<i>`, o
//! `<exe>.old` para el ejecutable) y el nuevo se mueve a su lugar. Todo son `rename` dentro del
//! mismo disco. Antes de empezar se escribe un diario (`aplicando.json`) con la lista; si algo
//! falla se deshace en el momento, y si el proceso muere a mitad, [`preparar_arranque`] lo
//! termina (si ya se movió todo) o lo deshace (si no) en el próximo arranque.
//!
//! El ejecutable se aplica último: en Windows un `.exe` abierto no se puede sobrescribir pero sí
//! renombrar, así que se renombra a `.old` y el nuevo ocupa su nombre. El `.old` se borra en el
//! siguiente arranque.

use crate::descarga::Cambio;
use crate::{Contenido, Error, Fase, Opciones, Progreso, ARCHIVO_VERSION, DIR_PARCHE};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

const DIARIO: &str = "aplicando.json";

/// Versión instalada (`version-cliente.json`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VersionLocal {
    /// Número de versión.
    pub version: u64,
    /// Texto de la versión.
    pub version_texto: String,
}

/// Lee la versión instalada en `dir` (`None` si no hay archivo o está dañado).
pub fn version_local(dir: &Path) -> Option<VersionLocal> {
    let b = fs::read(dir.join(ARCHIVO_VERSION)).ok()?;
    serde_json::from_slice(&b).ok()
}

/// Escribe `version-cliente.json` en `dir` (lo usa `ao-publicar` para el instalador).
pub fn guardar_version(dir: &Path, v: &VersionLocal) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(v).map_err(std::io::Error::other)?;
    escribir_atomico(&dir.join(ARCHIVO_VERSION), &json)
}

#[derive(Debug, Serialize, Deserialize)]
struct Diario {
    version: VersionLocal,
    entradas: Vec<Entrada>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Entrada {
    /// Archivo nuevo, ya verificado.
    origen: PathBuf,
    /// Dónde va.
    destino: PathBuf,
    /// Dónde se guarda el viejo.
    respaldo: PathBuf,
    /// Si había un archivo viejo.
    existia: bool,
}

/// Escribe un archivo de forma atómica (temporal + rename).
fn escribir_atomico(p: &Path, datos: &[u8]) -> std::io::Result<()> {
    let tmp = p.with_extension("tmp-actualizador");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(datos)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, p)
}

/// Los nombres que puede tomar el ejecutable viejo: `.old` y, si ése lo está usando otro juego abierto, `.old2` a `.old9`.
fn rutas_old(exe: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    (1..=9).map(move |i| {
        let mut s = exe.as_os_str().to_owned();
        s.push(if i == 1 { ".old".to_string() } else { format!(".old{i}") });
        PathBuf::from(s)
    })
}

/// El primero libre, después de borrar el que haya quedado de otra actualización.
fn old_libre(exe: &Path) -> std::io::Result<PathBuf> {
    let mut error = std::io::Error::from(std::io::ErrorKind::AlreadyExists);
    for p in rutas_old(exe) {
        match fs::remove_file(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(p),
            Err(e) => error = e,
        }
    }
    Err(error)
}

/// Aplica `cambios` (bajados y verificados en `dv`) y marca la versión.
pub(crate) fn aplicar(
    opc: &Opciones,
    c: &Contenido,
    dv: &Path,
    cambios: &[Cambio],
    progreso: &mut dyn FnMut(&Progreso),
) -> Result<bool, Error> {
    let version = VersionLocal {
        version: c.version,
        version_texto: c.version_texto.clone(),
    };
    let mut pr = Progreso {
        fase: Fase::Aplicando,
        archivos_total: cambios.len(),
        ..Default::default()
    };
    progreso(&pr);

    // El ejecutable va último.
    let mut orden: Vec<&Cambio> = cambios.iter().filter(|c| !c.es_exe).collect();
    orden.extend(cambios.iter().filter(|c| c.es_exe));

    // Un origen distinto por entrada: si dos archivos tienen el mismo contenido, todos menos
    // el último usan una copia.
    let mut entradas = Vec::with_capacity(orden.len());
    for (i, cb) in orden.iter().enumerate() {
        let obj = dv.join(&cb.archivo.sha256);
        let usado_despues = orden[i + 1..]
            .iter()
            .any(|o| o.archivo.sha256 == cb.archivo.sha256);
        let origen = if usado_despues {
            let copia = dv.join(format!("{}.{i}", cb.archivo.sha256));
            fs::copy(&obj, &copia)?;
            copia
        } else {
            obj
        };
        let respaldo = if cb.es_exe {
            permisos_de_ejecutable(&origen, &cb.destino)?;
            old_libre(&cb.destino)?
        } else {
            dv.join("respaldo").join(i.to_string())
        };
        entradas.push(Entrada {
            origen,
            existia: cb.destino.exists(),
            destino: cb.destino.clone(),
            respaldo,
        });
    }
    fs::create_dir_all(dv.join("respaldo"))?;
    let diario = Diario {
        version: version.clone(),
        entradas,
    };
    let diario_json = serde_json::to_vec_pretty(&diario)
        .map_err(|e| Error::Manifiesto(format!("diario: {e}")))?;
    escribir_atomico(&dv.join(DIARIO), &diario_json)?;

    for (i, e) in diario.entradas.iter().enumerate() {
        pr.archivo = orden[i].archivo.ruta.clone();
        progreso(&pr);
        if let Err(err) = mover(e) {
            deshacer(&diario.entradas[..=i]);
            let _ = fs::remove_file(dv.join(DIARIO));
            return Err(err.into());
        }
        pr.archivos_hechos += 1;
    }
    terminar(&opc.dir, dv, &version)?;
    progreso(&pr);
    Ok(cambios.iter().any(|c| c.es_exe))
}

/// El ejecutable nuevo hereda los permisos del viejo (en Linux, el bit de ejecución; sin él no
/// se podría volver a abrir).
fn permisos_de_ejecutable(nuevo: &Path, viejo: &Path) -> std::io::Result<()> {
    match fs::metadata(viejo) {
        Ok(m) => fs::set_permissions(nuevo, m.permissions()),
        #[cfg(unix)]
        Err(_) => {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(nuevo, fs::Permissions::from_mode(0o755))
        }
        #[cfg(not(unix))]
        Err(_) => Ok(()),
    }
}

fn mover(e: &Entrada) -> std::io::Result<()> {
    if let Some(p) = e.destino.parent() {
        fs::create_dir_all(p)?;
    }
    if e.existia {
        fs::rename(&e.destino, &e.respaldo)?;
    }
    fs::rename(&e.origen, &e.destino)
}

/// Vuelve atrás las entradas dadas, de la última a la primera. Mira el disco para saber hasta
/// dónde se llegó en cada una.
fn deshacer(entradas: &[Entrada]) {
    for e in entradas.iter().rev() {
        if e.existia {
            if e.respaldo.exists() {
                // El nuevo (si llegó a moverse) se devuelve al origen para no perderlo.
                if !e.origen.exists() && e.destino.exists() {
                    let _ = fs::rename(&e.destino, &e.origen);
                }
                let _ = fs::rename(&e.respaldo, &e.destino);
            }
        } else if !e.origen.exists() && e.destino.exists() {
            let _ = fs::rename(&e.destino, &e.origen);
        }
    }
}

/// Punto final: marca la versión y borra la carpeta del parche.
fn terminar(dir: &Path, dv: &Path, version: &VersionLocal) -> Result<(), Error> {
    guardar_version(dir, version)?;
    // Desde acá la actualización está hecha; borrar es limpieza.
    let _ = fs::remove_file(dv.join(DIARIO));
    let _ = fs::remove_dir_all(dv);
    let parche = dir.join(DIR_PARCHE);
    if fs::read_dir(&parche)
        .map(|mut r| r.next().is_none())
        .unwrap_or(false)
    {
        let _ = fs::remove_dir(&parche);
    }
    Ok(())
}

/// Llamar al arrancar el cliente, antes de abrir recursos: borra el `.old` del ejecutable de
/// una actualización anterior y termina o deshace una aplicación cortada a mitad.
/// ([`crate::actualizar`] ya la llama.)
pub fn preparar_arranque(dir: &Path, exe: Option<&Path>) -> Result<(), Error> {
    if let Ok(rd) = fs::read_dir(dir.join(DIR_PARCHE)) {
        for d in rd.flatten() {
            let dv = d.path();
            let Ok(b) = fs::read(dv.join(DIARIO)) else {
                continue; // descarga a medias: se reanuda
            };
            let Ok(diario) = serde_json::from_slice::<Diario>(&b) else {
                // Diario ilegible: se escribe atómicamente, así que esto no debería pasar.
                // Se descarta la descarga; lo que falte se vuelve a bajar.
                let _ = fs::remove_dir_all(&dv);
                continue;
            };
            if diario.entradas.iter().all(|e| !e.origen.exists()) {
                // Se movió todo: sólo faltaba marcar la versión.
                terminar(dir, &dv, &diario.version)?;
            } else {
                deshacer(&diario.entradas);
                let _ = fs::remove_file(dv.join(DIARIO));
            }
        }
    }
    if let Some(exe) = exe {
        // En Windows falla si el viejo sigue abierto (p. ej. no terminó de cerrarse): se
        // reintenta en el próximo arranque.
        for p in rutas_old(exe) {
            let _ = fs::remove_file(p);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Archivo;

    fn tmp(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ao-update-aplicar-{n}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn preparar(dir: &Path, nuevos: &[(&str, &[u8])]) -> (Contenido, PathBuf, Vec<Cambio>) {
        let dv = crate::descarga::dir_version(dir, 2);
        fs::create_dir_all(&dv).unwrap();
        let mut archivos = Vec::new();
        let mut cambios = Vec::new();
        for (ruta, datos) in nuevos {
            let sha = crate::sha256_bytes(datos);
            fs::write(dv.join(&sha), datos).unwrap();
            let a = Archivo {
                ruta: ruta.to_string(),
                tamano: datos.len() as u64,
                sha256: sha,
            };
            cambios.push(Cambio {
                archivo: a.clone(),
                destino: crate::descarga::ruta_local(dir, ruta),
                es_exe: *ruta == "juego.exe",
            });
            archivos.push(a);
        }
        let c = Contenido {
            formato: 1,
            version: 2,
            version_texto: "dos".into(),
            fecha: String::new(),
            ejecutable: cambios.iter().any(|c| c.es_exe).then(|| "juego.exe".into()),
            archivos,
        };
        (c, dv, cambios)
    }

    #[test]
    fn aplica_y_reemplaza_ejecutable() {
        let dir = tmp("exe");
        fs::write(dir.join("juego.exe"), b"exe viejo").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(dir.join("juego.exe"), fs::Permissions::from_mode(0o750)).unwrap();
        }
        fs::write(dir.join("a.txt"), b"a viejo").unwrap();
        let (c, dv, cambios) = preparar(
            &dir,
            &[
                ("a.txt", b"a nuevo"),
                ("b/c.txt", b"igual"),
                ("b/d.txt", b"igual"),
                ("juego.exe", b"exe nuevo"),
            ],
        );
        let mut opc = Opciones::para_carpeta("x:1", &dir, [0; 32]);
        opc.exe_actual = Some(dir.join("juego.exe"));
        let reiniciar = aplicar(&opc, &c, &dv, &cambios, &mut |_| {}).unwrap();
        assert!(reiniciar);
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"a nuevo");
        assert_eq!(fs::read(dir.join("b/c.txt")).unwrap(), b"igual");
        assert_eq!(fs::read(dir.join("b/d.txt")).unwrap(), b"igual");
        assert_eq!(fs::read(dir.join("juego.exe")).unwrap(), b"exe nuevo");
        assert_eq!(fs::read(dir.join("juego.exe.old")).unwrap(), b"exe viejo");
        assert_eq!(
            fs::metadata(dir.join("juego.exe")).unwrap().permissions(),
            fs::metadata(dir.join("juego.exe.old"))
                .unwrap()
                .permissions()
        );
        assert_eq!(version_local(&dir).unwrap().version, 2);
        assert!(!dir.join(DIR_PARCHE).exists());
        preparar_arranque(&dir, Some(&dir.join("juego.exe"))).unwrap();
        assert!(!dir.join("juego.exe.old").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn falla_a_mitad_deja_todo_como_estaba() {
        let dir = tmp("falla");
        fs::write(dir.join("a.txt"), b"a viejo").unwrap();
        fs::write(dir.join("z.txt"), b"z viejo").unwrap();
        let (c, dv, cambios) = preparar(
            &dir,
            &[
                ("a.txt", b"a nuevo"),
                ("n.txt", b"nuevo"),
                ("z.txt", b"z nuevo"),
            ],
        );
        // El tercer archivo "desaparece" de la descarga: el rename falla en el medio.
        fs::remove_file(dv.join(&cambios[2].archivo.sha256)).unwrap();
        let opc = Opciones::para_carpeta("x:1", &dir, [0; 32]);
        assert!(aplicar(&opc, &c, &dv, &cambios, &mut |_| {}).is_err());
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"a viejo");
        assert_eq!(fs::read(dir.join("z.txt")).unwrap(), b"z viejo");
        assert!(!dir.join("n.txt").exists());
        assert!(version_local(&dir).is_none());
        // Lo ya bajado sigue en .parche para reintentar.
        assert!(dv.join(&cambios[0].archivo.sha256).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Simula que el proceso murió a mitad de aplicar (diario escrito, algunos archivos
    /// movidos): el próximo arranque deshace.
    #[test]
    fn corte_a_mitad_se_deshace_al_arrancar() {
        let dir = tmp("corte");
        fs::write(dir.join("a.txt"), b"a viejo").unwrap();
        fs::write(dir.join("z.txt"), b"z viejo").unwrap();
        let (c, dv, cambios) = preparar(
            &dir,
            &[
                ("a.txt", b"a nuevo"),
                ("n.txt", b"nuevo"),
                ("z.txt", b"z nuevo"),
            ],
        );
        let opc = Opciones::para_carpeta("x:1", &dir, [0; 32]);
        aplicar(&opc, &c, &dv, &cambios, &mut |_| {}).unwrap();
        // Reconstruir el estado "a mitad": volver a la versión 1 a mano y armar un diario con
        // la primera entrada movida, la segunda a medio mover y la tercera sin tocar.
        let dv = crate::descarga::dir_version(&dir, 3);
        fs::create_dir_all(dv.join("respaldo")).unwrap();
        fs::write(dir.join("a.txt"), b"a nuevo").unwrap();
        fs::write(dv.join("respaldo/0"), b"a viejo").unwrap();
        fs::remove_file(dir.join("n.txt")).unwrap();
        fs::write(dv.join("n"), b"nuevo").unwrap();
        fs::write(dir.join("z.txt"), b"z viejo").unwrap();
        fs::write(dv.join("z"), b"z nuevo").unwrap();
        fs::write(dv.join("aorig"), b"").unwrap();
        fs::remove_file(dv.join("aorig")).unwrap();
        let diario = Diario {
            version: VersionLocal {
                version: 3,
                version_texto: "tres".into(),
            },
            entradas: vec![
                Entrada {
                    origen: dv.join("aorig"),
                    destino: dir.join("a.txt"),
                    respaldo: dv.join("respaldo/0"),
                    existia: true,
                },
                Entrada {
                    origen: dv.join("n"),
                    destino: dir.join("n.txt"),
                    respaldo: dv.join("respaldo/1"),
                    existia: false,
                },
                Entrada {
                    origen: dv.join("z"),
                    destino: dir.join("z.txt"),
                    respaldo: dv.join("respaldo/2"),
                    existia: true,
                },
            ],
        };
        fs::write(dv.join(DIARIO), serde_json::to_vec(&diario).unwrap()).unwrap();
        preparar_arranque(&dir, None).unwrap();
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"a viejo");
        assert!(!dir.join("n.txt").exists());
        assert_eq!(fs::read(dir.join("z.txt")).unwrap(), b"z viejo");
        assert_eq!(version_local(&dir).unwrap().version, 2);
        assert!(!dv.join(DIARIO).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// Si el corte fue después de mover todo pero antes de marcar la versión, se completa.
    #[test]
    fn corte_al_final_se_completa_al_arrancar() {
        let dir = tmp("final");
        let dv = crate::descarga::dir_version(&dir, 5);
        fs::create_dir_all(&dv).unwrap();
        fs::write(dir.join("a.txt"), b"a nuevo").unwrap();
        let diario = Diario {
            version: VersionLocal {
                version: 5,
                version_texto: "cinco".into(),
            },
            entradas: vec![Entrada {
                origen: dv.join("ya-movido"),
                destino: dir.join("a.txt"),
                respaldo: dv.join("respaldo/0"),
                existia: true,
            }],
        };
        fs::write(dv.join(DIARIO), serde_json::to_vec(&diario).unwrap()).unwrap();
        preparar_arranque(&dir, None).unwrap();
        assert_eq!(version_local(&dir).unwrap().version, 5);
        assert_eq!(fs::read(dir.join("a.txt")).unwrap(), b"a nuevo");
        assert!(!dir.join(DIR_PARCHE).exists());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn con_el_old_en_uso_se_usa_otro_nombre() {
        let dir = tmp("old-en-uso");
        let exe = dir.join("juego.exe");
        fs::write(&exe, b"exe viejo").unwrap();
        fs::create_dir(dir.join("juego.exe.old")).unwrap(); // `remove_file` no la puede borrar
        let (c, dv, cambios) = preparar(&dir, &[("juego.exe", b"exe nuevo")]);
        let mut opc = Opciones::para_carpeta("x:1", &dir, [0; 32]);
        opc.exe_actual = Some(exe.clone());
        assert!(aplicar(&opc, &c, &dv, &cambios, &mut |_| {}).unwrap());
        assert_eq!(fs::read(&exe).unwrap(), b"exe nuevo");
        assert_eq!(fs::read(dir.join("juego.exe.old2")).unwrap(), b"exe viejo");
        preparar_arranque(&dir, Some(&exe)).unwrap();
        assert!(!dir.join("juego.exe.old2").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
