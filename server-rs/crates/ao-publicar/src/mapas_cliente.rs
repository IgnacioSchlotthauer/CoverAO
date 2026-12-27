//! Qué mapas editados (`datos-editados/Maps/*.csm`) van en el parche del cliente.
//!
//! El cliente dibuja los mapas con su propia copia (`Cliente/Recursos/mapaN.csm`) y usa los
//! bloqueos para moverse. Un mapa editado se le manda si eso no le cambia el aspecto sin querer:
//!
//! - el cliente no tiene ese mapa (mapa nuevo), o
//! - el original del cliente y el del servidor eran iguales, o
//! - los gráficos del editado (capas 1 a 4, luces y partículas) son los del cliente: el mapa se
//!   editó encima de la versión del cliente o se le copiaron sus gráficos, o
//! - el editado se parece más al del cliente que al del servidor, o esos dos se veían igual (D-539): se
//!   editó encima de la versión del cliente y los gráficos que cambian son la edición.
//!
//! Si no, el cliente se queda con el suyo y se avisa (los cambios de NPCs, salidas y triggers de
//! servidor igual valen, porque los maneja el servidor).

use ao_recursos::csm::Mapa;
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub enum Decision {
    Mandar(&'static str),
    NoMandar(String),
}

type Graficos = (
    Vec<i32>,
    [Vec<(i16, i16, i32)>; 3],
    Vec<(i16, i16, i32, u8)>,
    Vec<(i16, i16, i32)>,
);

fn graficos(m: &Mapa) -> Graficos {
    let mut capas = m.capas.clone();
    for c in &mut capas {
        c.sort_unstable();
    }
    let mut luces = m.luces.clone();
    luces.sort_unstable();
    let mut part = m.particulas.clone();
    part.sort_unstable();
    (m.l1.clone(), capas, luces, part)
}

/// En cuántas cosas se ven distintos dos mapas: baldosas del piso, gráficos, luces y partículas.
fn distancia(a: &Graficos, b: &Graficos) -> usize {
    fn sueltos<T: Ord>(a: &[T], b: &[T]) -> usize {
        a.iter().filter(|x| b.binary_search(x).is_err()).count() + b.iter().filter(|x| a.binary_search(x).is_err()).count()
    }
    let piso = a.0.iter().zip(&b.0).filter(|(x, y)| x != y).count() + a.0.len().abs_diff(b.0.len());
    let capas: usize = a.1.iter().zip(&b.1).map(|(x, y)| sueltos(x, y)).sum();
    piso + capas + sueltos(&a.2, &b.2) + sueltos(&a.3, &b.3)
}

/// Decide si `editado` va al cliente, sabiendo los originales del servidor y del cliente.
pub fn decidir(servidor: Option<&[u8]>, cliente: Option<&[u8]>, editado: &[u8]) -> Decision {
    let Some(cliente) = cliente else {
        return Decision::Mandar("el cliente no tiene este mapa");
    };
    if servidor == Some(cliente) {
        return Decision::Mandar("cliente y servidor tenían el mismo original");
    }
    let (ed, cl) = match (Mapa::leer(editado), Mapa::leer(cliente)) {
        (Ok(e), Ok(c)) => (e, c),
        (Err(e), _) => return Decision::NoMandar(format!("el editado no se puede leer: {}", e.0)),
        (_, Err(e)) => {
            return Decision::NoMandar(format!("el del cliente no se puede leer: {}", e.0))
        }
    };
    let (ed, cl) = (graficos(&ed), graficos(&cl));
    let sv = servidor.and_then(|s| Mapa::leer(s).ok()).map(|m| graficos(&m));
    if ed == cl {
        Decision::Mandar("tiene los gráficos del cliente")
    } else if sv.is_some_and(|sv| sv == cl || distancia(&ed, &cl) < distancia(&ed, &sv)) {
        Decision::Mandar("se editó encima de la versión del cliente")
    } else {
        Decision::NoMandar(
            "el cliente tiene otros gráficos para este mapa; se queda con el suyo \
             (para mandarlo, editalo con los gráficos del cliente)"
                .into(),
        )
    }
}

/// Archivo `nombre` en `dir` sin mirar mayúsculas.
fn buscar(dir: &Path, nombre: &str) -> Option<PathBuf> {
    std::fs::read_dir(dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .find(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.eq_ignore_ascii_case(nombre))
        })
}

/// Copia a `cliente` (carpeta `Recursos/` que se publica) los mapas de `editados` que
/// corresponde mandar. Devuelve `(nombre, decisión)` de cada uno.
pub fn copiar(
    servidor: &Path,
    editados: &Path,
    cliente: &Path,
) -> anyhow::Result<Vec<(String, Decision)>> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(editados) else {
        return Ok(out);
    };
    let mut archivos: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("csm"))
        })
        .collect();
    archivos.sort();
    for f in archivos {
        let nombre = f
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_string();
        let ed = std::fs::read(&f)?;
        let srv = buscar(servidor, &nombre).map(std::fs::read).transpose()?;
        let cli_ruta = buscar(cliente, &nombre);
        let cli = cli_ruta.as_ref().map(std::fs::read).transpose()?;
        let d = decidir(srv.as_deref(), cli.as_deref(), &ed);
        if matches!(d, Decision::Mandar(_)) {
            if let Some(p) = &cli_ruta {
                std::fs::remove_file(p)?;
            }
            std::fs::write(cliente.join(&nombre), &ed)?;
        }
        out.push((nombre, d));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mapa(piso: i32, bloq: bool) -> Vec<u8> {
        let mut m = Mapa {
            tam: [100, 1, 100, 1],
            l1: vec![piso; 100 * 100],
            ..Default::default()
        };
        if bloq {
            m.bloqueos.push((50, 50));
        }
        m.escribir(false)
    }

    #[test]
    fn reglas() {
        let a = mapa(1, false);
        let b = mapa(2, false);
        assert!(matches!(decidir(Some(&a), None, &a), Decision::Mandar(_)));
        assert!(matches!(
            decidir(Some(&a), Some(&a), &b),
            Decision::Mandar(_)
        ));
        // Originales distintos: va si el editado tiene los gráficos del cliente (aunque cambien
        // los bloqueos), no si tiene los del servidor.
        assert!(matches!(
            decidir(Some(&a), Some(&b), &mapa(2, true)),
            Decision::Mandar(_)
        ));
        assert!(matches!(
            decidir(Some(&a), Some(&b), &mapa(1, true)),
            Decision::NoMandar(_)
        ));
        // D-539: con muebles agregados sobre la versión del cliente también va; sobre la del servidor, no.
        let con_mueble = |piso| {
            let mut m = Mapa::leer(&mapa(piso, true)).unwrap();
            m.capas[1].push((40, 40, 17392));
            m.escribir(false)
        };
        assert!(matches!(decidir(Some(&a), Some(&b), &con_mueble(2)), Decision::Mandar(_)));
        assert!(matches!(decidir(Some(&a), Some(&b), &con_mueble(1)), Decision::NoMandar(_)));
        // Los originales se veían igual aunque no fueran idénticos: cualquier edición va.
        assert!(matches!(decidir(Some(&a), Some(&mapa(1, true)), &con_mueble(1)), Decision::Mandar(_)));
    }

    #[test]
    fn copia_reemplazando_sin_mirar_mayusculas() {
        let base = std::env::temp_dir().join(format!("mapas-cliente-{}", std::process::id()));
        let (s, e, c) = (base.join("s"), base.join("e"), base.join("c"));
        for d in [&s, &e, &c] {
            std::fs::create_dir_all(d).unwrap();
        }
        std::fs::write(s.join("mapa1.csm"), mapa(1, false)).unwrap();
        std::fs::write(c.join("Mapa1.csm"), mapa(1, false)).unwrap();
        std::fs::write(e.join("mapa1.csm"), mapa(1, true)).unwrap();
        std::fs::write(s.join("mapa2.csm"), mapa(1, false)).unwrap();
        std::fs::write(c.join("mapa2.csm"), mapa(2, false)).unwrap();
        std::fs::write(e.join("mapa2.csm"), mapa(1, true)).unwrap();
        let r = copiar(&s, &e, &c).unwrap();
        assert!(matches!(r[0].1, Decision::Mandar(_)));
        assert!(matches!(r[1].1, Decision::NoMandar(_)));
        assert!(!c.join("Mapa1.csm").exists());
        assert_eq!(std::fs::read(c.join("mapa1.csm")).unwrap(), mapa(1, true));
        assert_eq!(std::fs::read(c.join("mapa2.csm")).unwrap(), mapa(2, false));
        let _ = std::fs::remove_dir_all(&base);
    }
}
