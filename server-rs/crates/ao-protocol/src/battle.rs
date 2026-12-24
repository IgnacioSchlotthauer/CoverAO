//! Las tablas del ranking del modo Battlemap (D-492), para que el servidor y el cliente hablen
//! de lo mismo: cuáles hay, en qué períodos y si se filtran por clase (PLAN-BATTLEMAP 5.2).

/// Qué trae `PaqueteExtra::BattleGm` (D-496).
pub mod tema_gm {
    /// Filas `[qué, valor]` de un personaje.
    pub const FICHA: u8 = 0;
    /// Filas `[cuándo, quién denuncia, a quién, motivo]`.
    pub const DENUNCIAS: u8 = 1;
    /// Filas `[cuándo, asesino, víctima, monedas, detalle]`.
    pub const MUERTES: u8 = 2;
    /// El resultado de un comando, en el título.
    pub const AVISO: u8 = 3;
}

/// Un período de las estadísticas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Periodo {
    Dia,
    Semana,
    Temporada,
    Total,
}

impl Periodo {
    pub const TODOS: [Periodo; 4] = [Periodo::Dia, Periodo::Semana, Periodo::Temporada, Periodo::Total];

    pub fn de(n: u8) -> Option<Self> {
        Self::TODOS.get(n as usize).copied()
    }

    /// Cómo se escribe en `/RANKING` y en la página web.
    pub fn clave(self) -> &'static str {
        ["DIA", "SEMANA", "TEMPORADA", "TOTAL"][self as usize]
    }

    pub fn nombre(self) -> &'static str {
        ["Hoy", "Semana", "Temporada", "Total"][self as usize]
    }
}

/// Una tabla del ranking.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Tabla {
    Muertes,
    /// Muertes por cada vez que murió; con un mínimo de muertes para entrar.
    Kd,
    Racha,
    Curacion,
    Monedas,
}

impl Tabla {
    pub const TODAS: [Tabla; 5] = [Tabla::Muertes, Tabla::Kd, Tabla::Racha, Tabla::Curacion, Tabla::Monedas];

    pub fn de(n: u8) -> Option<Self> {
        Self::TODAS.get(n as usize).copied()
    }

    /// Cómo se escribe en `/RANKING` y en la página web.
    pub fn clave(self) -> &'static str {
        ["MUERTES", "KD", "RACHA", "CURACION", "MONEDAS"][self as usize]
    }

    pub fn nombre(self) -> &'static str {
        ["Más muertes", "Mejor K/D", "Racha más larga", "Más curación", "Más monedas"][self as usize]
    }

    /// Título de la columna que ordena la tabla.
    pub fn columna(self) -> &'static str {
        ["Mató", "K/D", "Racha", "Curó", "Monedas"][self as usize]
    }

    /// Los períodos que tiene, el primero es el que se muestra al abrirla.
    pub fn periodos(self) -> &'static [Periodo] {
        use Periodo::*;
        match self {
            Tabla::Muertes => &[Dia, Semana, Temporada, Total],
            Tabla::Kd | Tabla::Racha | Tabla::Curacion => &[Semana, Temporada],
            Tabla::Monedas => &[Semana],
        }
    }

    /// ¿Se puede ver sólo una clase?
    pub fn por_clase(self) -> bool {
        matches!(self, Tabla::Muertes | Tabla::Kd)
    }

    /// El número que ordena, como se muestra (el K/D viaja en centésimas).
    pub fn texto_valor(self, v: i32) -> String {
        match self {
            Tabla::Kd => centesimas(v),
            _ => miles(v),
        }
    }
}

/// 235 = "2,35".
pub fn centesimas(v: i32) -> String {
    format!("{},{:02}", v / 100, (v % 100).abs())
}

/// 12345 = "12.345".
pub fn miles(v: i32) -> String {
    let s = v.unsigned_abs().to_string();
    let mut t = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            t.push('.');
        }
        t.push(c);
    }
    if v < 0 {
        t.insert(0, '-');
    }
    t
}

/// Un personaje en una tabla.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilaRanking {
    /// Desde 1. 0: no entra en la tabla (sólo para la fila propia).
    pub puesto: u16,
    pub nombre: String,
    pub clase: u8,
    pub raza: u8,
    /// Poder de equipo en centésimas.
    pub pe: u16,
    /// Lo que ordena la tabla.
    pub valor: i32,
    pub muertes: i32,
    pub recibidas: i32,
    pub asistencias: i32,
}

impl FilaRanking {
    /// Muertes por cada vez que murió, en centésimas.
    pub fn kd(&self) -> i32 {
        kd_centesimas(self.muertes as i64, self.recibidas as i64)
    }
}

/// K/D en centésimas; sin haber muerto, las muertes.
pub fn kd_centesimas(muertes: i64, recibidas: i64) -> i32 {
    (muertes * 100 / recibidas.max(1)).min(i32::MAX as i64) as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numeros_y_textos() {
        for (i, t) in Tabla::TODAS.iter().enumerate() {
            assert_eq!(Tabla::de(i as u8), Some(*t));
            assert!(!t.periodos().is_empty());
        }
        for (i, p) in Periodo::TODOS.iter().enumerate() {
            assert_eq!(Periodo::de(i as u8), Some(*p));
        }
        assert_eq!((Tabla::de(5), Periodo::de(4)), (None, None));
        assert_eq!(Tabla::Kd.texto_valor(235), "2,35");
        assert_eq!(Tabla::Kd.texto_valor(5), "0,05");
        assert_eq!(Tabla::Curacion.texto_valor(1_234_567), "1.234.567");
        assert_eq!((miles(999), miles(1000), miles(-1000)), ("999".into(), "1.000".into(), "-1.000".into()));
        assert_eq!((kd_centesimas(7, 3), kd_centesimas(7, 0)), (233, 700));
    }
}
