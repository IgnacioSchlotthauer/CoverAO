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
//! [LINGOTES]
//! Hierro=12              ' minerales que lleva cada lingote (sin esto, los del VB6: 14, 20 y 35)
//! Plata=24
//! Oro=36
//! [RENDIMIENTO]          ' de cada 100 intentos de minar, cuántos sacan algo (sin esto, la fórmula del VB6)
//! Minima=12              ' con la habilidad en 0
//! Maxima=83              ' con la habilidad en 100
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
    /// D-601: minerales por lingote de hierro, plata y oro.
    pub lingotes: [i16; 3],
    pub rendimiento: Option<Rendimiento>,
    /// D-616: cuántos minerales salen por acierto, según la habilidad: `[desde, hasta]` con 0 y con 100.
    pub minerales: Option<[[u8; 2]; 2]>,
}

/// D-601: qué parte de los intentos de minar saca algo, de 0 a 100 de habilidad.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rendimiento {
    pub minima: f64,
    pub maxima: f64,
    /// D-616: los del oficio en la mina, que casi no fallan.
    pub oficio: [f64; 2],
}

impl Rendimiento {
    /// De cada 10.000 intentos con la habilidad `sk`. `aciertos`: los del dado del VB6; la mina tiene 5 y los demás
    /// oficios 6, así que rinden un quinto más.
    pub fn de_diez_mil(&self, sk: u8, aciertos: i32) -> i32 {
        let p = self.minima + (self.maxima - self.minima) * sk.min(100) as f64 / 100.0;
        (p * 100.0 * aciertos as f64 / 5.0).round().clamp(0.0, 10_000.0) as i32
    }

    /// Lo mismo en la mina para un Minero o un Herrero.
    pub fn del_oficio(&self, sk: u8) -> i32 {
        let [a, b] = self.oficio;
        ((a + (b - a) * sk.min(100) as f64 / 100.0) * 100.0).round() as i32
    }
}

/// D-616: de cuántos a cuántos minerales salen con la habilidad `sk`.
pub fn minerales_por_golpe(m: &[[u8; 2]; 2], sk: u8) -> (i32, i32) {
    let v = |k: usize| {
        let (a, b) = (m[0][k] as i32, m[1][k] as i32);
        a + ((b - a) * sk.min(100) as i32 + 50).div_euclid(100)
    };
    (v(0), v(1).max(v(0)))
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
            lingotes: [14, 20, 35],
            rendimiento: None,
            minerales: None,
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
        lingotes: [("Hierro", 0), ("Plata", 1), ("Oro", 2)].map(|(k, i)| num("LINGOTES", k, d.lingotes[i] as f64, 1.0, 10_000.0) as i16),
        rendimiento: (!f.get("RENDIMIENTO", "Maxima").trim().is_empty()).then(|| Rendimiento {
            minima: num("RENDIMIENTO", "Minima", 0.0, 0.0, 100.0),
            maxima: num("RENDIMIENTO", "Maxima", 0.0, 0.0, 100.0),
            oficio: ["MinimaOficio", "MaximaOficio"].map(|k| {
                let comun = num("RENDIMIENTO", if k.starts_with("Min") { "Minima" } else { "Maxima" }, 0.0, 0.0, 100.0);
                num("RENDIMIENTO", k, comun, 0.0, 100.0)
            }),
        }),
        minerales: (!f.get("MINERALES", "Hasta100").trim().is_empty())
            .then(|| ["0", "100"].map(|n| ["Desde", "Hasta"].map(|k| num("MINERALES", &format!("{k}{n}"), 1.0, 1.0, 100.0) as u8))),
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
        let r = load_trabajo_from(&ProfileFile::parse("[LINGOTES]\r\nHierro=12\r\nOro=36\r\n[RENDIMIENTO]\r\nMinima=12\r\nMaxima=83\r\n"));
        assert_eq!((r.lingotes, r.rendimiento), ([12, 20, 36], Some(Rendimiento { minima: 12.0, maxima: 83.0, oficio: [12.0, 83.0] })));
    }

    /// D-616: "cuando tenías poco skill extraías entre 1 y 3, con 100 entre 3 y 6".
    #[test]
    fn los_minerales_segun_la_habilidad() {
        let f = "[MINERALES]\r\nDesde0=1\r\nHasta0=3\r\nDesde100=3\r\nHasta100=6\r\n";
        let m = load_trabajo_from(&ProfileFile::parse(f)).minerales.unwrap();
        assert_eq!(m, [[1, 3], [3, 6]]);
        assert_eq!([0, 20, 25, 50, 80, 100, 200].map(|s| minerales_por_golpe(&m, s)), [(1, 3), (1, 4), (2, 4), (2, 5), (3, 5), (3, 6), (3, 6)]);
    }

    /// Con 100 rinde lo mismo que en el VB6 (5 de 6 en la mina, siempre en los demás) y con menos, más.
    #[test]
    fn el_rendimiento_sube_parejo() {
        let r = Rendimiento { minima: 12.0, maxima: 83.0, oficio: [70.0, 98.0] };
        assert_eq!([0, 50, 100, 200].map(|sk| r.del_oficio(sk)), [7000, 8400, 9800, 9800]);
        assert_eq!([0, 7, 50, 100].map(|sk| r.de_diez_mil(sk, 5)), [1200, 1697, 4750, 8300]);
        assert_eq!([0, 50, 100, 200].map(|sk| r.de_diez_mil(sk, 6)), [1440, 5700, 9960, 9960]);
    }
}
