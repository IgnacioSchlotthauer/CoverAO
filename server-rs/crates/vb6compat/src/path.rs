//! Resolución de rutas sin distinguir mayúsculas (Windows), para leer los datos originales
//! en sistemas de archivos sensibles a mayúsculas (Linux).

use std::path::{Component, Path, PathBuf};

/// Resuelve `rel` (con `/` o `\` como separador) relativo a `base` buscando cada componente
/// sin distinguir mayúsculas. Si un componente no existe se usa tal cual (para crear archivos
/// nuevos) y lo que sigue también.
pub fn resolve_ci(base: &Path, rel: &str) -> PathBuf {
    let rel = rel.replace('\\', "/");
    let mut cur = base.to_path_buf();
    let mut exists = cur.exists();
    for comp in Path::new(&rel).components() {
        let name = match comp {
            Component::Normal(n) => n.to_string_lossy().into_owned(),
            Component::ParentDir => {
                cur.pop();
                continue;
            }
            _ => continue,
        };
        if exists {
            let direct = cur.join(&name);
            if direct.exists() {
                cur = direct;
                continue;
            }
            let lower = name.to_lowercase();
            let found = std::fs::read_dir(&cur).ok().and_then(|rd| {
                let mut matches: Vec<PathBuf> = rd
                    .filter_map(|e| e.ok())
                    .filter(|e| e.file_name().to_string_lossy().to_lowercase() == lower)
                    .map(|e| e.path())
                    .collect();
                matches.sort();
                matches.into_iter().next()
            });
            match found {
                Some(p) => cur = p,
                None => {
                    exists = false;
                    cur = cur.join(&name);
                }
            }
        } else {
            cur = cur.join(&name);
        }
    }
    cur
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resuelve_sin_mayusculas() {
        let dir = std::env::temp_dir().join(format!("vb6ci_{}", std::process::id()));
        std::fs::create_dir_all(dir.join("Maps")).unwrap();
        std::fs::write(dir.join("Maps").join("mapa1.csm"), b"x").unwrap();
        let p = resolve_ci(&dir, "\\maps\\Mapa1.csm");
        assert_eq!(p, dir.join("Maps").join("mapa1.csm"));
        let n = resolve_ci(&dir, "MAPS/Nuevo.dat");
        assert_eq!(n, dir.join("Maps").join("Nuevo.dat"));
        let n2 = resolve_ci(&dir, "Otro/Sub/x.txt");
        assert_eq!(n2, dir.join("Otro").join("Sub").join("x.txt"));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
