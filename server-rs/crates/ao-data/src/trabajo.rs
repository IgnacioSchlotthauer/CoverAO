//! `Dat/Trabajo.dat` (D-540): las reglas del trabajo continuo. No existe en el VB6; sin el archivo
//! valen los números de [`ReglasTrabajo::default`].
//!
//! ```text
//! [ENERGIA]
//! MinutosOficio=20       ' lo que dura la barra llena trabajando en el oficio propio
//! MinutosOtros=8         ' en un oficio ajeno
//! MinutosDescanso=5      ' lo que tarda en volver si el personaje queda solo
//! [AVISO]
//! Carga=5000             ' materia prima encima desde la que se avisa el lugar
//! CargaConNombre=10000   ' y desde la que se dice también quién es
//! Minutos=15
//! [LIMITE]
//! PersonajesPorConexion=1
//! ```

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Archivo de las reglas.
pub const ARCHIVO_TRABAJO: &str = "Dat/Trabajo.dat";

/// Ver la descripción del módulo.
#[derive(Debug, Clone, PartialEq)]
pub struct ReglasTrabajo {
    pub minutos_oficio: f32,
    pub minutos_otros: f32,
    pub minutos_descanso: f32,
    pub carga: i32,
    pub carga_con_nombre: i32,
    pub minutos_aviso: i32,
    /// Cuántos personajes pueden trabajar a la vez desde una misma conexión (0: sin límite). De una
    /// misma cuenta trabaja siempre uno solo.
    pub por_conexion: usize,
}

impl Default for ReglasTrabajo {
    fn default() -> Self {
        ReglasTrabajo {
            minutos_oficio: 20.0,
            minutos_otros: 8.0,
            minutos_descanso: 5.0,
            carga: 5000,
            carga_con_nombre: 10000,
            minutos_aviso: 15,
            por_conexion: 1,
        }
    }
}

/// Lee las reglas; lo que falta toma el valor por defecto.
pub fn load_trabajo(paths: &DataPaths) -> ReglasTrabajo {
    let p = paths.data(ARCHIVO_TRABAJO);
    if p.exists() { load_trabajo_from(&ProfileFile::load(&p)) } else { ReglasTrabajo::default() }
}

/// Como [`load_trabajo`], de un archivo ya abierto.
pub fn load_trabajo_from(f: &ProfileFile) -> ReglasTrabajo {
    let d = ReglasTrabajo::default();
    let num = |seccion: &str, clave: &str, defecto: f64, minimo: f64, tope: f64| {
        let t = f.get(seccion, clave);
        if t.trim().is_empty() { defecto } else { val(&t).clamp(minimo, tope) }
    };
    ReglasTrabajo {
        minutos_oficio: num("ENERGIA", "MinutosOficio", d.minutos_oficio as f64, 0.5, 600.0) as f32,
        minutos_otros: num("ENERGIA", "MinutosOtros", d.minutos_otros as f64, 0.5, 600.0) as f32,
        minutos_descanso: num("ENERGIA", "MinutosDescanso", d.minutos_descanso as f64, 0.1, 600.0) as f32,
        carga: num("AVISO", "Carga", d.carga as f64, 1.0, 1e9) as i32,
        carga_con_nombre: num("AVISO", "CargaConNombre", d.carga_con_nombre as f64, 1.0, 1e9) as i32,
        minutos_aviso: num("AVISO", "Minutos", d.minutos_aviso as f64, 1.0, 1440.0) as i32,
        por_conexion: num("LIMITE", "PersonajesPorConexion", d.por_conexion as f64, 0.0, 100.0) as usize,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_lo_que_esta_y_completa_el_resto() {
        let r = load_trabajo_from(&ProfileFile::parse(
            "[ENERGIA]\r\nMinutosOficio=30\r\nMinutosDescanso=0\r\n[AVISO]\r\nCarga=800\r\n[LIMITE]\r\nPersonajesPorConexion=0\r\n",
        ));
        assert_eq!((r.minutos_oficio, r.minutos_otros, r.minutos_descanso), (30.0, 8.0, 0.1));
        assert_eq!((r.carga, r.carga_con_nombre, r.minutos_aviso, r.por_conexion), (800, 10000, 15, 0));
        assert_eq!(load_trabajo_from(&ProfileFile::parse("")), ReglasTrabajo::default());
    }
}
