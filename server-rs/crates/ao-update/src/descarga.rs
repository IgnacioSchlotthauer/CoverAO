//! Comparación con los archivos locales y descarga a `.parche/v<versión>/`.

use crate::http::{Cliente, Respuesta};
use crate::{
    aplicar, Archivo, Contenido, Error, Fase, Opciones, Progreso, DIR_OBJETOS, DIR_PARCHE,
};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// Un archivo que hay que reemplazar.
#[derive(Debug, Clone)]
pub(crate) struct Cambio {
    pub archivo: Archivo,
    pub destino: PathBuf,
    pub es_exe: bool,
}

/// Dónde va cada archivo del manifiesto.
pub(crate) fn destino(opc: &Opciones, c: &Contenido, a: &Archivo) -> (PathBuf, bool) {
    if c.ejecutable.as_deref() == Some(a.ruta.as_str()) {
        if let Some(exe) = &opc.exe_actual {
            return (exe.clone(), true);
        }
        return (ruta_local(&opc.dir, &a.ruta), true);
    }
    (ruta_local(&opc.dir, &a.ruta), false)
}

/// `dir` + ruta del manifiesto (ya validada: sin `..` ni absolutas).
pub(crate) fn ruta_local(dir: &Path, ruta: &str) -> PathBuf {
    let mut p = dir.to_path_buf();
    for comp in ruta.split('/') {
        p.push(comp);
    }
    p
}

pub(crate) fn dir_version(dir: &Path, version: u64) -> PathBuf {
    dir.join(DIR_PARCHE).join(format!("v{version}"))
}

/// Archivos locales que no coinciden con el manifiesto.
pub(crate) fn calcular_cambios(
    opc: &Opciones,
    c: &Contenido,
    progreso: &mut dyn FnMut(&Progreso),
) -> Vec<Cambio> {
    let mut pr = Progreso {
        fase: Fase::Comparando,
        archivos_total: c.archivos.len(),
        ..Default::default()
    };
    let mut cambios = Vec::new();
    for a in &c.archivos {
        let (dest, es_exe) = destino(opc, c, a);
        let igual = match fs::metadata(&dest) {
            Ok(m) if m.is_file() && m.len() == a.tamano => crate::sha256_archivo(&dest)
                .map(|h| h == a.sha256)
                .unwrap_or(false),
            _ => false,
        };
        if !igual {
            cambios.push(Cambio {
                archivo: a.clone(),
                destino: dest,
                es_exe,
            });
        }
        pr.archivos_hechos += 1;
        pr.archivo = a.ruta.clone();
        progreso(&pr);
    }
    cambios
}

/// Compara, baja, verifica y aplica. Devuelve si se reemplazó el ejecutable y cuántos archivos cambiaron.
pub(crate) fn descargar_y_aplicar(
    opc: &Opciones,
    cliente: &mut Cliente,
    c: &Contenido,
    progreso: &mut dyn FnMut(&Progreso),
) -> Result<(bool, usize), Error> {
    let cambios = calcular_cambios(opc, c, progreso);
    let dv = dir_version(&opc.dir, c.version);
    aprovechar_otras_versiones(&opc.dir, &dv, &cambios);
    if cambios.is_empty() {
        // Todo coincide (p. ej. instalación recién descomprimida sin archivo de versión).
        aplicar::aplicar(opc, c, &dv, &[], progreso)?;
        return Ok((false, 0));
    }
    fs::create_dir_all(&dv)?;

    // Un objeto por hash (dos archivos iguales se bajan una vez).
    let mut objetos: BTreeMap<&str, &Archivo> = BTreeMap::new();
    for cb in &cambios {
        objetos
            .entry(cb.archivo.sha256.as_str())
            .or_insert(&cb.archivo);
    }
    let mut pr = Progreso {
        fase: Fase::Descargando,
        archivos_total: objetos.len(),
        bytes_total: objetos.values().map(|a| a.tamano).sum(),
        ..Default::default()
    };
    let primero = |a: &Archivo| Some(a.ruta.as_str()) == opc.primero.as_deref();
    let mut en_orden: Vec<&Archivo> = objetos.values().copied().collect();
    en_orden.sort_by_key(|a| !primero(a));
    for a in en_orden {
        pr.archivo = a.ruta.clone();
        bajar_objeto(opc, cliente, a, &dv, &mut pr, progreso)?;
        pr.archivos_hechos += 1;
        if primero(a) {
            pr.adelanto = Some(dv.join(&a.sha256));
        }
        progreso(&pr);
    }

    // Verificar TODO antes de tocar nada.
    let mut pr = Progreso {
        fase: Fase::Verificando,
        archivos_total: objetos.len(),
        bytes_total: objetos.values().map(|a| a.tamano).sum(),
        ..Default::default()
    };
    for a in objetos.values() {
        pr.archivo = a.ruta.clone();
        progreso(&pr);
        let p = dv.join(&a.sha256);
        let ok = fs::metadata(&p)
            .map(|m| m.len() == a.tamano)
            .unwrap_or(false)
            && crate::sha256_archivo(&p)? == a.sha256;
        if !ok {
            let _ = fs::remove_file(&p);
            return Err(Error::Hash {
                ruta: a.ruta.clone(),
            });
        }
        pr.archivos_hechos += 1;
        pr.bytes_hechos += a.tamano;
    }
    progreso(&pr);

    Ok((aplicar::aplicar(opc, c, &dv, &cambios, progreso)?, cambios.len()))
}

/// Pasa a la carpeta de esta versión lo que se había bajado para otra y todavía hace falta (cada objeto se llama por su
/// hash, así que es el mismo archivo), y borra lo demás.
fn aprovechar_otras_versiones(dir: &Path, actual: &Path, cambios: &[Cambio]) {
    let Ok(rd) = fs::read_dir(dir.join(DIR_PARCHE)) else {
        return;
    };
    let otras: Vec<PathBuf> = rd.flatten().map(|e| e.path()).filter(|p| p != actual).collect();
    for p in otras {
        if !p.is_dir() {
            let _ = fs::remove_file(&p);
            continue;
        }
        if !cambios.is_empty() {
            let _ = fs::create_dir_all(actual);
        }
        for c in cambios {
            for n in [c.archivo.sha256.clone(), format!("{}.parcial", c.archivo.sha256)] {
                let (de, a) = (p.join(&n), actual.join(&n));
                if de.is_file() && !a.exists() {
                    let _ = fs::rename(de, a);
                }
            }
        }
        let _ = fs::remove_dir_all(&p);
    }
}

/// Baja `objetos/<sha>` a `dv/<sha>` (vía `dv/<sha>.parcial`, que se reanuda).
fn bajar_objeto(
    opc: &Opciones,
    cliente: &mut Cliente,
    a: &Archivo,
    dv: &Path,
    pr: &mut Progreso,
    progreso: &mut dyn FnMut(&Progreso),
) -> Result<(), Error> {
    let fin = dv.join(&a.sha256);
    if fs::metadata(&fin)
        .map(|m| m.len() == a.tamano)
        .unwrap_or(false)
    {
        pr.bytes_hechos += a.tamano;
        return Ok(()); // ya bajado en un intento anterior (se verifica después)
    }
    let parcial = dv.join(format!("{}.parcial", a.sha256));
    let base = pr.bytes_hechos;
    let mut fallos = 0u32;
    let mut ultimo_error;
    loop {
        let mut f = OpenOptions::new()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(&parcial)?;
        let mut tengo = f.metadata()?.len();
        if tengo > a.tamano {
            f.set_len(0)?;
            tengo = 0;
        }
        let antes = tengo;
        let r = if tengo == a.tamano {
            Ok(Respuesta::Ok { desde: 0, largo: 0 })
        } else {
            f.seek(SeekFrom::Start(tengo))?;
            let mut pos_archivo = tengo;
            cliente.get(
                &format!("{DIR_OBJETOS}/{}", a.sha256),
                tengo,
                a.tamano,
                &mut |pos, b| {
                    if pos != pos_archivo {
                        // El servidor mandó desde otro lugar (ignoró el Range).
                        f.set_len(pos)?;
                        f.seek(SeekFrom::Start(pos))?;
                    }
                    f.write_all(b)?;
                    pos_archivo = pos + b.len() as u64;
                    tengo = pos_archivo;
                    pr.bytes_hechos = base + tengo;
                    progreso(pr);
                    Ok(())
                },
            )
        };
        drop(f);
        let mut avanzo = tengo > antes;
        match r {
            Ok(Respuesta::Ok { .. }) if tengo == a.tamano => {
                if crate::sha256_archivo(&parcial)? == a.sha256 {
                    fs::rename(&parcial, &fin)?;
                    pr.bytes_hechos = base + a.tamano;
                    return Ok(());
                }
                let _ = fs::remove_file(&parcial);
                avanzo = false;
                ultimo_error = Error::Hash {
                    ruta: a.ruta.clone(),
                };
            }
            Ok(Respuesta::Ok { .. }) => {
                ultimo_error = Error::Red(format!("{}: respuesta incompleta", a.ruta));
            }
            Ok(Respuesta::RangoInvalido) => {
                let _ = File::create(&parcial);
                ultimo_error = Error::Red(format!("{}: rango inválido", a.ruta));
            }
            Ok(Respuesta::NoEncontrado) => {
                // Puede pasar si el servidor se está actualizando justo ahora.
                ultimo_error = Error::Red(format!("el servidor no tiene {}", a.ruta));
            }
            Err(e @ (Error::Red(_) | Error::SinRespuesta(_))) => ultimo_error = e,
            Err(Error::RespuestaInvalida(_)) => {
                let _ = File::create(&parcial);
                avanzo = false;
                ultimo_error = Error::Hash {
                    ruta: a.ruta.clone(),
                };
            }
            Err(e) => return Err(e),
        }
        // Una descarga que avanzó no gasta intentos (conexiones que se cortan seguido).
        if !avanzo {
            fallos += 1;
        }
        if fallos > opc.reintentos {
            return Err(ultimo_error);
        }
        std::thread::sleep(opc.espera_reintento);
    }
}
