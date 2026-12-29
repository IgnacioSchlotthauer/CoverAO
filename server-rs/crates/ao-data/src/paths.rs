//! Rutas de datos (lectura) y de guardado (escritura), resueltas sin distinguir mayúsculas.

use std::path::{Path, PathBuf};
use vb6compat::path::resolve_ci;

/// Carpetas del servidor.
#[derive(Debug, Clone)]
pub struct DataPaths {
    /// `App.Path` del VB6 para lectura: la carpeta `Servidor/` original.
    pub data: PathBuf,
    /// Carpeta de escritura (charfiles, cuentas, clanes, logs). Puede ser igual a `data`.
    pub save: PathBuf,
}

impl DataPaths {
    /// Construye con ambas carpetas.
    pub fn new(data: impl Into<PathBuf>, save: impl Into<PathBuf>) -> Self {
        Self {
            data: data.into(),
            save: save.into(),
        }
    }

    /// Archivo de datos de sólo lectura, p.ej. `data("Dat\\obj.dat")`.
    pub fn data(&self, rel: &str) -> PathBuf {
        resolve_ci(&self.data, rel)
    }

    /// Archivo de estado mutable (Charfile, Cuentas, guilds, logs).
    pub fn save(&self, rel: &str) -> PathBuf {
        resolve_ci(&self.save, rel)
    }

    /// Archivo de `data` que el VB6 también **escribe** (p.ej. `Dat/apuestas.dat`,
    /// `Dat/AreasStats.dat`, `Dat/BanIps.dat`, `Server.ini`): se lee la copia de `save` si
    /// existe, si no el original (MIGRATION_LOG D-011).
    pub fn state_read(&self, rel: &str) -> PathBuf {
        let s = self.save(rel);
        if s.exists() {
            s
        } else {
            self.data(rel)
        }
    }

    /// El `Server.ini` con las listas del staff: siempre el de `data`, el que se despliega. La copia de
    /// `save` se hace la primera vez que se bate el récord de conectados y desde ahí no cambia: tapaba a
    /// los GMs que se agregaban después y dejaba a los que se sacaban (D-613).
    pub fn staff_ini(&self) -> PathBuf {
        self.data("Server.ini")
    }

    /// Destino de escritura para un archivo de [`state_read`](Self::state_read): siempre en
    /// `save`. Si todavía no existe, se copia el original primero (para que `WriteVar`
    /// conserve el resto del archivo).
    pub fn state_write(&self, rel: &str) -> std::io::Result<PathBuf> {
        let s = self.save(rel);
        if !s.exists() {
            if let Some(dir) = s.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let d = self.data(rel);
            if d.exists() && !same_dir(&self.data, &self.save) {
                std::fs::copy(&d, &s)?;
            }
        }
        Ok(s)
    }

    /// `CharPath & UCase$(nombre) & ".chr"`.
    pub fn charfile(&self, name: &str) -> PathBuf {
        self.save(&format!("Charfile/{}.chr", vb6compat::strings::ucase(name)))
    }

    /// `AccountPath & nombre & ".cnt"` (el nombre ya viene en mayúsculas en Cuentas.bas).
    pub fn account(&self, name: &str) -> PathBuf {
        self.save(&format!("Cuentas/{name}.cnt"))
    }

    /// ¿El servidor escribe sobre la misma carpeta de datos?
    pub fn data_is_save(&self) -> bool {
        same_dir(&self.data, &self.save)
    }

    /// La cuenta tal como viene en los datos originales (`data`, no `save`).
    pub fn data_account(&self, name: &str) -> PathBuf {
        resolve_ci(&self.data, &format!("Cuentas/{name}.cnt"))
    }

    /// Si `save` es distinta de `data` y todavía no tiene los directorios de estado, los
    /// siembra copiando `Charfile/`, `Cuentas/` y `guilds/` desde `data`.
    pub fn seed_save_dir(&self) -> std::io::Result<()> {
        if same_dir(&self.data, &self.save) {
            return Ok(());
        }
        std::fs::create_dir_all(&self.save)?;
        for d in ["Charfile", "Cuentas", "guilds", "logs"] {
            let dst = self.save.join(d);
            if dst.exists() {
                continue;
            }
            std::fs::create_dir_all(&dst)?;
            let src = resolve_ci(&self.data, d);
            if let Ok(rd) = std::fs::read_dir(&src) {
                for e in rd.flatten() {
                    if e.file_type().map(|t| t.is_file()).unwrap_or(false) {
                        std::fs::copy(e.path(), dst.join(e.file_name()))?;
                    }
                }
            }
        }
        Ok(())
    }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(x), Ok(y)) => x == y,
        _ => a == b,
    }
}
