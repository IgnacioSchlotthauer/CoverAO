//! Logs a archivo de `General.bas` / `FileIO.bas` (`LogDesarrollo`, `logVentaCasa`, `Ban`).
//!
//! Se escriben en la carpeta de guardado (`paths.save`), subcarpeta `logs`, con el mismo
//! nombre de archivo y formato de línea (`Date & " " & time & " " & texto`) que el VB6.
//! Un error de E/S sólo se reporta con `tracing` (D-029).

use crate::world::World;
use std::io::Write;

impl World {
    /// Agrega líneas a `logs\<archivo>` en la carpeta de guardado.
    pub(crate) fn append_log(&self, archivo: &str, lineas: &[String]) {
        let path = self.paths.save(&format!("logs\\{archivo}"));
        let res = (|| -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)?;
            let mut buf = Vec::new();
            for l in lineas {
                buf.extend_from_slice(&vb6compat::encoding::encode_cp1252(l));
                buf.extend_from_slice(b"\r\n");
            }
            f.write_all(&buf)
        })();
        if let Err(e) = res {
            tracing::error!("No se pudo escribir {}: {}", path.display(), e);
        }
    }

    pub(crate) fn fecha_hora(&self) -> String {
        let now = (self.clock)();
        format!("{} {}", now.date_str(), now.time_str())
    }

    /// Final de `Sub Main` (General.bas:476-480): `logs\Main.log` recibe
    /// `Date & " " & time & " server iniciado " & App.Major & "." & App.Minor & "." & App.Revision`.
    /// La versión es la del proyecto (`SERVER.VBP`: MajorVer=0, MinorVer=12, RevisionVer=116).
    pub fn log_server_iniciado(&self) {
        let l = format!("{} server iniciado 0.12.116", self.fecha_hora());
        self.append_log("Main.log", &[l]);
    }

    /// `LogDesarrollo` (General.bas:668): `logs\desarrollo<Month><Year>.log`.
    pub fn log_desarrollo(&self, texto: &str) {
        let now = (self.clock)();
        let archivo = format!("desarrollo{}{}.log", now.month, now.year);
        tracing::info!(target: "desarrollo", "{}", texto);
        self.append_log(&archivo, &[format!("{} {}", self.fecha_hora(), texto)]);
    }

    /// `LogClanes` (General.bas:647): `logs\clanes.log`.
    pub fn log_clanes(&self, texto: &str) {
        tracing::info!(target: "clanes", "{}", texto);
        self.append_log("clanes.log", &[format!("{} {}", self.fecha_hora(), texto)]);
    }

    /// `LogError` (General.bas:600): `logs\errores.log`.
    pub fn log_error(&self, texto: &str) {
        tracing::error!("{}", texto);
        self.append_log("errores.log", &[format!("{} {}", self.fecha_hora(), texto)]);
    }

    /// `logVentaCasa` (General.bas:711): `logs\propiedades.log`.
    pub fn log_venta_casa(&self, texto: &str) {
        let sep = "-".repeat(58);
        self.append_log(
            "propiedades.log",
            &[sep.clone(), format!("{} {}", self.fecha_hora(), texto), sep],
        );
    }

    /// `Ban` (FileIO.bas:2089): `logs\BanDetail.dat` y `logs\GenteBanned.log`.
    pub fn ban(&self, banned_name: &str, baneador: &str, motivo: &str) {
        let path = self.paths.save("logs\\BanDetail.dat");
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        for (k, v) in [("BannedBy", baneador), ("Reason", motivo)] {
            if let Err(e) = vb6compat::ini::write_var(&path, banned_name, k, Some(v)) {
                tracing::error!("No se pudo escribir {}: {}", path.display(), e);
            }
        }
        self.append_log("GenteBanned.log", &[banned_name.to_string()]);
    }
}
