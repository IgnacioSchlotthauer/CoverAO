//! Las tablas del ranking del modo Battlemap (D-492) y los modos con cola (D-510), para que el
//! servidor y el cliente hablen de lo mismo: cuáles hay, en qué períodos y si se filtran por clase
//! (PLAN-BATTLEMAP 3.2 y 5.2).

/// Un modo al que se entra por la cola (D-510).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Modo {
    /// Arena 1 contra 1, con Elo.
    Uno,
    /// Arena 2 contra 2, con Elo.
    Dos,
    /// De 4 contra 4 a 8 contra 8.
    Equipos,
    /// Evento (D-517): llevar la bandera del otro equipo a la propia.
    Bandera,
    /// Evento (D-517): ocupar la zona del medio sin enemigos adentro.
    Colina,
}

impl Modo {
    pub const TODOS: [Modo; 5] = [Modo::Uno, Modo::Dos, Modo::Equipos, Modo::Bandera, Modo::Colina];
    /// Los de dos equipos grandes, que reaparecen al morir.
    pub const DE_EQUIPOS: [Modo; 3] = [Modo::Equipos, Modo::Bandera, Modo::Colina];

    pub fn de(n: u8) -> Option<Self> {
        Self::TODOS.get(n as usize).copied()
    }

    /// Cómo se escribe en `/COLA` y en los registros.
    pub fn clave(self) -> &'static str {
        ["1V1", "2V2", "EQUIPOS", "BANDERA", "COLINA"][self as usize]
    }

    pub fn nombre(self) -> &'static str {
        [
            "Arena 1 contra 1",
            "Arena 2 contra 2",
            "Batalla por equipos",
            "Batalla por la bandera",
            "Batalla por la colina",
        ][self as usize]
    }

    /// ¿Se juega por Elo, al mejor de tres rondas?
    pub fn con_elo(self) -> bool {
        matches!(self, Modo::Uno | Modo::Dos)
    }

    /// ¿Son dos equipos grandes, en los que el que muere reaparece?
    pub fn de_equipos(self) -> bool {
        !self.con_elo()
    }

    /// ¿Se juega sólo a sus horas, o cuando lo lanza un GM?
    pub fn es_evento(self) -> bool {
        matches!(self, Modo::Bandera | Modo::Colina)
    }
}

/// Dónde está una bandera (`EstadoBandera::estado`, D-517).
pub mod bandera {
    pub const EN_SU_BASE: u8 = 0;
    pub const LLEVADA: u8 = 1;
    pub const CAIDA: u8 = 2;
}

/// La bandera de un equipo, para el marcador.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EstadoBandera {
    /// [`bandera`].
    pub estado: u8,
    /// Dónde está; 0 si la lleva alguien.
    pub x: u8,
    pub y: u8,
    /// Quién la lleva.
    pub quien: String,
}

/// De quién es la zona de la colina, además de 0 (azul) y 1 (rojo).
pub mod zona {
    pub const DISPUTADA: u8 = 2;
    pub const LIBRE: u8 = 255;
}

/// `BattleEvento::modo` cuando no hay ninguno anunciado.
pub const SIN_EVENTO: u8 = 255;
/// `BattleEvento::modo` de la batalla de bandos (D-521): se juega como [`Modo::Equipos`].
pub const EVENTO_BANDOS: u8 = 100;

/// Cómo va un torneo (`BattleTorneo::estado`, D-519).
pub mod estado_torneo {
    /// Ninguno anunciado.
    pub const NADA: u8 = 0;
    pub const INSCRIPCION: u8 = 1;
    pub const EN_JUEGO: u8 = 2;
    pub const TERMINADO: u8 = 3;
}

/// Qué tiene que ver con el torneo el que lo mira (`BattleTorneo::propio`).
pub mod torneo_propio {
    pub const AFUERA: u8 = 0;
    /// Anotado, o todavía en carrera.
    pub const ADENTRO: u8 = 1;
    pub const ELIMINADO: u8 = 2;
    pub const CAMPEON: u8 = 3;
}

/// `CruceTorneo::gano` mientras no hay resultado, y cuando no pasó ninguno de los dos.
pub const SIN_RESULTADO: u8 = 255;
pub const NINGUNO: u8 = 2;

/// Una pelea del torneo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CruceTorneo {
    /// 1 = la primera ronda del torneo.
    pub ronda: u8,
    /// Vacío: no hay rival, el otro pasa solo.
    pub nombres: [String; 2],
    /// Rondas ganadas de la pelea.
    pub puntos: [u8; 2],
    pub jugando: bool,
    /// 0 o 1, [`NINGUNO`] o [`SIN_RESULTADO`].
    pub gano: u8,
}

/// Cómo se llama la ronda en la que quedan `cruces` peleas.
pub fn nombre_ronda(cruces: usize) -> &'static str {
    match cruces {
        1 => "final",
        2 => "semifinal",
        3..=4 => "cuartos de final",
        5..=8 => "octavos de final",
        _ => "primera ronda",
    }
}

/// En qué anda con las colas el que mira la ventana (`BattleCola::estado`).
pub mod estado_cola {
    pub const LIBRE: u8 = 0;
    pub const ESPERANDO: u8 = 1;
    pub const JUGANDO: u8 = 2;
    /// Abandonó una partida: `segundos` hasta que se pueda anotar.
    pub const PENADO: u8 = 3;
}

/// Un modo en la ventana de colas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InfoCola {
    /// Jugadores anotados y partidas en juego.
    pub en_cola: u8,
    pub partidas: u8,
    /// Los que hacen falta para que empiece.
    pub minimo: u8,
    /// Los números propios de la temporada (0 de Elo: el modo no tiene).
    pub elo: i16,
    pub ganadas: i16,
    pub perdidas: i16,
}

/// Momento de una partida (`BattleMarcador::fase`).
pub mod fase {
    /// Cuenta regresiva: nadie puede moverse ni atacar.
    pub const CUENTA: u8 = 0;
    pub const PELEA: u8 = 1;
    /// Terminó: se ve el resultado y se vuelve a la base.
    pub const FIN: u8 = 2;
}

/// Equipo que ganó la partida (`BattleMarcador::ganador`), o uno de estos dos.
pub const SIN_GANADOR: u8 = 255;
pub const EMPATE: u8 = 2;

/// Un jugador en el marcador.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilaMarcador {
    /// 0 azul, 1 rojo.
    pub equipo: u8,
    pub nombre: String,
    pub clase: u8,
    /// [`estado_jugador`].
    pub estado: u8,
    pub muertes: i16,
    pub recibidas: i16,
    pub asistencias: i16,
}

/// Cómo está un jugador del marcador.
pub mod estado_jugador {
    pub const VIVO: u8 = 0;
    pub const MUERTO: u8 = 1;
    pub const SE_FUE: u8 = 2;
}

/// Un título o un color de nombre en la vitrina (D-516).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Articulo {
    /// [`articulo::TITULO`], [`articulo::COLOR`] o [`articulo::AURA`].
    pub tipo: u8,
    pub nombre: String,
    /// 0: no se vende, se gana.
    pub precio: i32,
    /// [`articulo::EN_VENTA`], [`articulo::PROPIO`] o [`articulo::PUESTO`].
    pub estado: u8,
    pub rgb: [u8; 3],
}

/// Los números de [`Articulo`].
pub mod articulo {
    pub const TITULO: u8 = 0;
    pub const COLOR: u8 = 1;
    /// D-520: sólo para clientes de la versión 21 en adelante.
    pub const AURA: u8 = 2;
    pub const EN_VENTA: u8 = 0;
    pub const PROPIO: u8 = 1;
    pub const PUESTO: u8 = 2;
}

/// Rango en un clan del battle (D-522).
pub mod rango_clan {
    /// No tiene clan.
    pub const NINGUNO: u8 = 0;
    pub const MIEMBRO: u8 = 1;
    pub const OFICIAL: u8 = 2;
    pub const LIDER: u8 = 3;
}

/// Cómo va el desafío del clan propio ([`DesafioClan::estado`]).
pub mod estado_desafio {
    pub const NINGUNO: u8 = 0;
    /// El rival espera que aceptemos.
    pub const NOS_DESAFIARON: u8 = 1;
    /// Esperamos que acepte el rival.
    pub const ESPERAMOS: u8 = 2;
    /// Aceptado: se anotan los que van a pelear.
    pub const ANOTANDO: u8 = 3;
    pub const JUGANDO: u8 = 4;
}

/// Uno del clan propio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MiembroClan {
    pub nombre: String,
    pub clase: u8,
    /// [`rango_clan`].
    pub rango: u8,
    pub conectado: bool,
    /// Lo que sumó en la semana y en la temporada.
    pub semana: i32,
    pub temporada: i32,
    /// Hace cuántos días que no juega.
    pub dias: i16,
}

/// Un clan en la tabla de clanes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FilaClan {
    pub nombre: String,
    pub miembros: u8,
    pub conectados: u8,
    /// Puntos de la semana y de la temporada.
    pub semana: i32,
    pub temporada: i32,
    /// Elo de clan, y desafíos ganados y perdidos en la temporada.
    pub elo: i32,
    pub ganados: i16,
    pub perdidos: i16,
}

/// El desafío que tiene el clan propio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DesafioClan {
    /// [`estado_desafio`].
    pub estado: u8,
    pub rival: String,
    pub por_lado: u8,
    /// Los que quedan para aceptarlo o para anotarse.
    pub segundos: i16,
    /// Cuántos se anotaron: propios y del rival.
    pub anotados: [u8; 2],
    /// ¿Está anotado el que lo recibe?
    pub anotado: bool,
}

/// Los dos lados de la guerra de bandos (D-521). En los paquetes, 1 y 2; 0 es ninguno.
pub const BANDOS: [&str; 2] = ["Alba", "Ocaso"];

/// El aura de los mejores (`PaqueteExtra::BattleInsignia`, D-520).
pub mod aura {
    pub const NINGUNA: u8 = 0;
    /// Los tres primeros de la temporada anterior.
    pub const ORO: u8 = 1;
    pub const PLATA: u8 = 2;
    pub const BRONCE: u8 = 3;
    /// Uno de los tres que más mataron en la semana anterior.
    pub const SEMANA: u8 = 4;
}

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
    /// Elo de las arenas (D-510); con un mínimo de partidas para entrar.
    Elo1,
    Elo2,
    /// Batallas por equipos ganadas.
    Equipos,
    /// Batallas por la bandera y por la colina ganadas (D-517).
    Eventos,
    /// Torneos ganados (D-519).
    Torneos,
}

impl Tabla {
    pub const TODAS: [Tabla; 10] = [
        Tabla::Muertes,
        Tabla::Kd,
        Tabla::Racha,
        Tabla::Curacion,
        Tabla::Monedas,
        Tabla::Elo1,
        Tabla::Elo2,
        Tabla::Equipos,
        Tabla::Eventos,
        Tabla::Torneos,
    ];

    pub fn de(n: u8) -> Option<Self> {
        Self::TODAS.get(n as usize).copied()
    }

    /// Cómo se escribe en `/RANKING` y en la página web.
    pub fn clave(self) -> &'static str {
        ["MUERTES", "KD", "RACHA", "CURACION", "MONEDAS", "1V1", "2V2", "EQUIPOS", "EVENTOS", "TORNEOS"][self as usize]
    }

    pub fn nombre(self) -> &'static str {
        [
            "Más muertes",
            "Mejor K/D",
            "Racha más larga",
            "Más curación",
            "Más monedas",
            "Arena 1 contra 1",
            "Arena 2 contra 2",
            "Batallas ganadas",
            "Eventos ganados",
            "Torneos ganados",
        ][self as usize]
    }

    /// Título de la columna que ordena la tabla.
    pub fn columna(self) -> &'static str {
        ["Mató", "K/D", "Racha", "Curó", "Monedas", "Elo", "Elo", "Ganó", "Ganó", "Ganó"][self as usize]
    }

    /// La arena de la que es el Elo.
    pub fn modo_elo(self) -> Option<Modo> {
        match self {
            Tabla::Elo1 => Some(Modo::Uno),
            Tabla::Elo2 => Some(Modo::Dos),
            _ => None,
        }
    }

    /// Es de partidas y no de muertes: en [`FilaRanking`], `muertes` son las ganadas, `recibidas`
    /// las perdidas y `asistencias` las jugadas.
    pub fn de_partidas(self) -> bool {
        matches!(self, Tabla::Elo1 | Tabla::Elo2 | Tabla::Equipos | Tabla::Eventos | Tabla::Torneos)
    }

    /// Las cuatro columnas de números: la que ordena va primera y no se repite.
    pub fn columnas(self) -> Vec<&'static str> {
        let otras = if self.de_partidas() { ["Ganó", "Perdió", "Jugó", "% ganó"] } else { ["Mató", "Murió", "Asist.", "K/D"] };
        let mut v = vec![self.columna()];
        v.extend(otras.into_iter().filter(|c| *c != self.columna()));
        v.truncate(4);
        v
    }

    /// Lo que va en la columna `col` de [`Tabla::columnas`].
    pub fn celda(self, f: &FilaRanking, col: &str) -> String {
        match col {
            c if c == self.columna() => self.texto_valor(f.valor),
            "Mató" | "Ganó" => miles(f.muertes),
            "Murió" | "Perdió" => miles(f.recibidas),
            "Asist." | "Jugó" => miles(f.asistencias),
            "% ganó" => format!("{} %", f.muertes as i64 * 100 / f.asistencias.max(1) as i64),
            _ => centesimas(f.kd()),
        }
    }

    /// Los períodos que tiene, el primero es el que se muestra al abrirla.
    pub fn periodos(self) -> &'static [Periodo] {
        use Periodo::*;
        match self {
            Tabla::Muertes => &[Dia, Semana, Temporada, Total],
            Tabla::Kd | Tabla::Racha | Tabla::Curacion => &[Semana, Temporada],
            Tabla::Monedas => &[Semana],
            // El Elo es uno solo, el de la temporada.
            Tabla::Elo1 | Tabla::Elo2 => &[Temporada],
            Tabla::Equipos | Tabla::Eventos => &[Temporada, Semana],
            Tabla::Torneos => &[Temporada, Total],
        }
    }

    /// ¿Se puede ver sólo una clase?
    pub fn por_clase(self) -> bool {
        matches!(self, Tabla::Muertes | Tabla::Kd | Tabla::Elo1 | Tabla::Elo2)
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
        assert_eq!((Tabla::de(10), Periodo::de(4)), (None, None));
        for (i, m) in Modo::TODOS.iter().enumerate() {
            assert_eq!(Modo::de(i as u8), Some(*m));
        }
        assert_eq!(Modo::de(5), None);
        assert_eq!(Modo::DE_EQUIPOS.map(|m| (m.de_equipos(), m.con_elo())), [(true, false); 3]);
        assert_eq!(Modo::TODOS.map(Modo::es_evento), [false, false, false, true, true]);
        assert_eq!(Tabla::Kd.texto_valor(235), "2,35");
        assert_eq!(Tabla::Kd.texto_valor(5), "0,05");
        assert_eq!(Tabla::Curacion.texto_valor(1_234_567), "1.234.567");
        assert_eq!((miles(999), miles(1000), miles(-1000)), ("999".into(), "1.000".into(), "-1.000".into()));
        assert_eq!((kd_centesimas(7, 3), kd_centesimas(7, 0)), (233, 700));
    }

    #[test]
    fn columnas_y_celdas() {
        assert_eq!(Tabla::Muertes.columnas(), ["Mató", "Murió", "Asist.", "K/D"]);
        assert_eq!(Tabla::Kd.columnas(), ["K/D", "Mató", "Murió", "Asist."]);
        assert_eq!(Tabla::Racha.columnas(), ["Racha", "Mató", "Murió", "Asist."]);
        assert_eq!(Tabla::Elo1.columnas(), ["Elo", "Ganó", "Perdió", "Jugó"]);
        assert_eq!(Tabla::Equipos.columnas(), ["Ganó", "Perdió", "Jugó", "% ganó"]);
        let ve = |t: Tabla, f: &FilaRanking| t.columnas().iter().map(|c| t.celda(f, c)).collect::<Vec<_>>();
        let f = FilaRanking { valor: 1234, muertes: 30, recibidas: 12, asistencias: 5, ..Default::default() };
        assert_eq!(ve(Tabla::Kd, &f), ["12,34", "30", "12", "5"]);
        assert_eq!(ve(Tabla::Curacion, &f), ["1.234", "30", "12", "5"]);
        assert_eq!(ve(Tabla::Muertes, &f)[3], "2,50");
        let f = FilaRanking { valor: 9, muertes: 9, recibidas: 2, asistencias: 12, ..Default::default() };
        assert_eq!(ve(Tabla::Equipos, &f), ["9", "2", "12", "75 %"]);
        assert_eq!(ve(Tabla::Elo2, &FilaRanking { valor: 1512, ..f }), ["1.512", "9", "2", "12"]);
    }
}
