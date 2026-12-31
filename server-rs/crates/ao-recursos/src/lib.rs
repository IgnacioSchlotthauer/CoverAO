//! Recursos del cliente de CoverAO, compartidos por el editor de mapas (`ao-editor`) y el
//! cliente nuevo (`ao-client`).
//!
//! * [`csm`]: mapas `.csm` (lectura y escritura byte a byte).
//! * [`recursos`]: `graficos.ind`, `personajes.ind`, `cabezas.ind`, `particulas.ini` (nombres) y
//!   listas de NPCs/objetos del servidor para los buscadores del editor.
//! * [`indices`]: todo lo que necesita el motor del cliente para dibujar (gráficos con sus
//!   cuadros, cuerpos, cabezas, cascos, armas, escudos, FX, partículas, colores del minimapa).
//! * [`imagen`]: carga de `.bmp` (negro = transparente) y `.jpg`.
//! * [`aspectos`]: los dibujos de los aspectos de la Tienda Legión, sólo para el cliente nuevo.
//! * [`tinte`]: esos dibujos con el adorno de otro color.
//! * [`nuevos`]: gráficos agregados con el editor de datos (`cliente-editado/`).

pub mod aspectos;
pub mod csm;
pub mod imagen;
pub mod indices;
pub mod nuevos;
pub mod recursos;
pub mod sonidos;
pub mod tinte;

use std::path::{Path, PathBuf};

/// Busca `rel` (con `/` como separador) dentro de `base` sin distinguir mayúsculas: los datos
/// vienen de Windows (`Cascos.ind`, `Graficos.ind`...). Si no existe, devuelve la ruta tal cual.
pub fn buscar(base: &Path, rel: &str) -> PathBuf {
    let mut actual = base.to_path_buf();
    for parte in rel.split('/').filter(|p| !p.is_empty()) {
        let directo = actual.join(parte);
        if directo.exists() {
            actual = directo;
            continue;
        }
        let encontrado = std::fs::read_dir(&actual).ok().and_then(|rd| {
            rd.flatten()
                .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(parte))
                .map(|e| e.path())
        });
        actual = encontrado.unwrap_or(directo);
    }
    actual
}

#[cfg(test)]
mod tests {
    #[test]
    fn buscar_sin_mayusculas() {
        let d = std::env::temp_dir().join(format!("ao-recursos-buscar-{}", std::process::id()));
        std::fs::create_dir_all(d.join("Init")).unwrap();
        std::fs::write(d.join("Init/Cascos.ind"), b"x").unwrap();
        assert_eq!(super::buscar(&d, "init/cascos.IND"), d.join("Init/Cascos.ind"));
        assert_eq!(super::buscar(&d, "Init/nada.ind"), d.join("Init/nada.ind"));
        std::fs::remove_dir_all(&d).unwrap();
    }
}
