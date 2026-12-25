//! Estadísticas por personaje (D-491): total, temporada, semana y día. Se guardan con el
//! personaje, en `[BATTLE]`, `[BATTLE_T<n>]`, `[BATTLE_SEMANA]` y `[BATTLE_DIA]`.

use super::Jugador;
use crate::clan::date_serial;
use crate::world::World;
use ao_protocol::battle::{Modo, Periodo};
use std::collections::BTreeMap;
use std::ops::Index;
use vb6compat::ini::ProfileFile;

/// Lo que se cuenta. El orden es el de [`CLAVES`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dato {
    Muertes,
    Recibidas,
    Asistencias,
    /// La racha más larga: no se suma, se queda el mayor.
    RachaMax,
    PrimerasSangres,
    RachasCortadas,
    /// Matar a un marcado de "cabeza con precio".
    Cabezas,
    DanoHecho,
    DanoRecibido,
    /// Vida curada a otros.
    Curado,
    /// Parálisis y venenos que les sacó a otros.
    Auxilios,
    /// Monedas ganadas peleando.
    Ganadas,
    /// Monedas gastadas en la tienda.
    Gastadas,
    /// Segundos vivo en los mapas de pelea.
    SegPelea,
    /// Segundos conectado.
    SegConectado,
    /// Partidas de los modos con cola (D-510): jugadas, ganadas y perdidas de cada uno.
    Jugadas1,
    Jugadas2,
    JugadasEq,
    Ganadas1,
    Ganadas2,
    GanadasEq,
    Perdidas1,
    Perdidas2,
    PerdidasEq,
    /// Los eventos (D-517): las mismas tres cuentas de la bandera y de la colina.
    JugadasBandera,
    JugadasColina,
    GanadasBandera,
    GanadasColina,
    PerdidasBandera,
    PerdidasColina,
    /// Banderas del rival llevadas a la base y propias recuperadas.
    Capturas,
    Devueltas,
    /// Segundos con la colina ganada, adentro.
    SegColina,
    /// Torneos jugados y ganados (D-519).
    JugadosTorneo,
    GanadosTorneo,
}

impl Dato {
    pub fn jugadas(m: Modo) -> Self {
        [Dato::Jugadas1, Dato::Jugadas2, Dato::JugadasEq, Dato::JugadasBandera, Dato::JugadasColina][m as usize]
    }
    pub fn ganadas(m: Modo) -> Self {
        [Dato::Ganadas1, Dato::Ganadas2, Dato::GanadasEq, Dato::GanadasBandera, Dato::GanadasColina][m as usize]
    }
    pub fn perdidas(m: Modo) -> Self {
        [Dato::Perdidas1, Dato::Perdidas2, Dato::PerdidasEq, Dato::PerdidasBandera, Dato::PerdidasColina][m as usize]
    }
}

const DATOS: usize = 35;

/// La clave de cada dato en el charfile. Los primeros cuatro son los de la fase 1.
const CLAVES: [(Dato, &str); DATOS] = [
    (Dato::Muertes, "Muertes"),
    (Dato::Recibidas, "Recibidas"),
    (Dato::Asistencias, "Asistencias"),
    (Dato::RachaMax, "RachaMax"),
    (Dato::PrimerasSangres, "PrimerasSangres"),
    (Dato::RachasCortadas, "RachasCortadas"),
    (Dato::Cabezas, "Cabezas"),
    (Dato::DanoHecho, "DanioHecho"),
    (Dato::DanoRecibido, "DanioRecibido"),
    (Dato::Curado, "Curado"),
    (Dato::Auxilios, "Auxilios"),
    (Dato::Ganadas, "MonedasGanadas"),
    (Dato::Gastadas, "MonedasGastadas"),
    (Dato::SegPelea, "SegPelea"),
    (Dato::SegConectado, "SegConectado"),
    (Dato::Jugadas1, "Jugadas1v1"),
    (Dato::Jugadas2, "Jugadas2v2"),
    (Dato::JugadasEq, "JugadasEquipos"),
    (Dato::Ganadas1, "Ganadas1v1"),
    (Dato::Ganadas2, "Ganadas2v2"),
    (Dato::GanadasEq, "GanadasEquipos"),
    (Dato::Perdidas1, "Perdidas1v1"),
    (Dato::Perdidas2, "Perdidas2v2"),
    (Dato::PerdidasEq, "PerdidasEquipos"),
    (Dato::JugadasBandera, "JugadasBandera"),
    (Dato::JugadasColina, "JugadasColina"),
    (Dato::GanadasBandera, "GanadasBandera"),
    (Dato::GanadasColina, "GanadasColina"),
    (Dato::PerdidasBandera, "PerdidasBandera"),
    (Dato::PerdidasColina, "PerdidasColina"),
    (Dato::Capturas, "Capturas"),
    (Dato::Devueltas, "Devueltas"),
    (Dato::SegColina, "SegColina"),
    (Dato::JugadosTorneo, "TorneosJugados"),
    (Dato::GanadosTorneo, "TorneosGanados"),
];

/// Los números de un personaje en un período.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Numeros {
    v: [i64; DATOS],
    /// Por clase rival: cuántas veces le ganó y cuántas perdió.
    pub clases: BTreeMap<u8, [i32; 2]>,
}

impl Default for Numeros {
    fn default() -> Self {
        Self { v: [0; DATOS], clases: BTreeMap::new() }
    }
}

impl Index<Dato> for Numeros {
    type Output = i64;
    fn index(&self, d: Dato) -> &i64 {
        &self.v[d as usize]
    }
}

impl Numeros {
    /// Suma `n`, o se queda con el mayor si es un récord.
    pub fn sumar(&mut self, d: Dato, n: i64) {
        let x = &mut self.v[d as usize];
        *x = if d == Dato::RachaMax { (*x).max(n) } else { x.saturating_add(n).max(0) };
    }

    /// Muertes por cada vez que murió; sin haber muerto, las muertes.
    pub fn kd(&self) -> f64 {
        self[Dato::Muertes] as f64 / self[Dato::Recibidas].max(1) as f64
    }

    /// Lo mismo contando las asistencias.
    pub fn kda(&self) -> f64 {
        (self[Dato::Muertes] + self[Dato::Asistencias]) as f64 / self[Dato::Recibidas].max(1) as f64
    }

    /// Le saca lo de `otro` (una temporada borrada). El tiempo de juego queda, y el récord, si era
    /// el de esa temporada, vuelve a 0.
    fn restar(&mut self, otro: &Self) {
        for (d, _) in CLAVES {
            let (x, n) = (&mut self.v[d as usize], otro[d]);
            match d {
                Dato::SegPelea | Dato::SegConectado => {}
                Dato::RachaMax if *x > n => {}
                Dato::RachaMax => *x = 0,
                _ => *x = (*x - n).max(0),
            }
        }
        for (c, [gano, perdio]) in &otro.clases {
            if let Some(x) = self.clases.get_mut(c) {
                *x = [(x[0] - gano).max(0), (x[1] - perdio).max(0)];
            }
        }
        self.clases.retain(|_, x| *x != [0, 0]);
    }

    /// Sin nada más que el tiempo de juego.
    fn vaciar(&mut self) {
        let antes = std::mem::take(self);
        for d in [Dato::SegPelea, Dato::SegConectado] {
            self.v[d as usize] = antes[d];
        }
    }

    fn leer(f: &ProfileFile, sec: &str) -> Self {
        let mut n = Self::default();
        for (d, k) in CLAVES {
            n.v[d as usize] = f.get(sec, k).trim().parse::<i64>().unwrap_or(0).max(0);
        }
        for p in f.get(sec, "Clases").split(',') {
            let v: Vec<i32> = p.split(':').filter_map(|x| x.trim().parse().ok()).collect();
            if let [c, gano, perdio] = v[..] {
                if let Ok(c) = u8::try_from(c) {
                    n.clases.insert(c, [gano.max(0), perdio.max(0)]);
                }
            }
        }
        n
    }

    fn escribir(&self, f: &mut ProfileFile, sec: &str) {
        for (d, k) in CLAVES {
            f.set(sec, k, Some(&self[d].to_string()));
        }
        let c: Vec<String> = self.clases.iter().map(|(c, [g, p])| format!("{c}:{g}:{p}")).collect();
        f.set(sec, "Clases", Some(&c.join(",")));
    }
}

/// En qué temporada, semana y día se está.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fechas {
    pub temporada: i32,
    pub semana: i32,
    pub dia: i32,
}

impl Fechas {
    /// `dia` = días desde el 1/1/1970 (que fue jueves); la semana empieza el lunes.
    pub fn del_dia(dia: i32, temporada: i32) -> Self {
        Self { temporada, semana: (dia + 3).div_euclid(7), dia }
    }
}

/// Las estadísticas de un personaje en los cuatro períodos.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Registro {
    pub total: Numeros,
    temporada: Numeros,
    semana: Numeros,
    dia: Numeros,
    /// Elo de la temporada en las arenas de 1 y de 2 (D-510); 0 = todavía no jugó.
    elo: [i32; 2],
    /// A qué temporada, semana y día corresponden.
    fechas: Fechas,
    /// La semana anterior, cuál y sus números, hasta que se cierra (`semana.rs`). No se guarda: el que
    /// no volvió a jugar los tiene todavía en `semana`.
    pasada: (i32, Numeros),
}

/// Claves del Elo en la sección de la temporada.
const CLAVES_ELO: [&str; 2] = ["Elo1v1", "Elo2v2"];

impl Registro {
    /// Empieza de cero lo que ya no es de `hoy`.
    pub fn al_dia(&mut self, hoy: Fechas) {
        if self.fechas.dia != hoy.dia {
            self.dia = Numeros::default();
        }
        if self.fechas.semana != hoy.semana {
            self.pasada = (self.fechas.semana, std::mem::take(&mut self.semana));
        }
        if self.fechas.temporada != hoy.temporada {
            self.temporada = Numeros::default();
            self.elo = [0; 2];
        }
        self.fechas = hoy;
    }

    fn cada_uno(&mut self) -> [&mut Numeros; 4] {
        [&mut self.total, &mut self.temporada, &mut self.semana, &mut self.dia]
    }

    pub fn sumar(&mut self, hoy: Fechas, d: Dato, n: i64) {
        self.al_dia(hoy);
        for x in self.cada_uno() {
            x.sumar(d, n);
        }
    }

    /// Le ganó (o perdió) contra uno de la clase `clase`.
    pub fn contra(&mut self, hoy: Fechas, clase: i32, gano: bool) {
        self.al_dia(hoy);
        let Ok(c) = u8::try_from(clase) else { return };
        for x in self.cada_uno() {
            x.clases.entry(c).or_default()[usize::from(!gano)] += 1;
        }
    }

    /// El Elo de esta temporada en una arena; 0 si todavía no jugó.
    pub fn elo(&self, hoy: Fechas, m: Modo) -> i32 {
        match self.elo.get(m as usize) {
            Some(e) if self.fechas.temporada == hoy.temporada => *e,
            _ => 0,
        }
    }

    pub fn poner_elo(&mut self, hoy: Fechas, m: Modo, elo: i32) {
        self.al_dia(hoy);
        if let Some(e) = self.elo.get_mut(m as usize) {
            *e = elo.max(1);
        }
    }

    /// Empieza la temporada de `hoy`: la semana y el día también arrancan de cero, y el Elo queda a
    /// mitad de camino del inicial. El total no se toca.
    pub fn nueva_temporada(&mut self, hoy: Fechas, inicial: i32) {
        for x in [&mut self.temporada, &mut self.semana, &mut self.dia] {
            *x = Numeros::default();
        }
        self.elo = self.elo.map(|e| if e > 0 { (e + inicial) / 2 } else { 0 });
        self.fechas = hoy;
    }

    /// Borra lo hecho en la temporada `t` (abuso): también del total y, si es la de ahora, de la
    /// semana y del día. Las que ya pasaron están sólo en el archivo.
    pub fn borrar_temporada(&mut self, f: &mut ProfileFile, hoy: Fechas, t: i32) {
        self.al_dia(hoy);
        if t == hoy.temporada {
            self.total.restar(&self.temporada);
            for x in [&mut self.temporada, &mut self.semana, &mut self.dia] {
                x.vaciar();
            }
            self.elo = [0; 2];
        } else {
            let mut n = Numeros::leer(f, &sec_temporada(t));
            self.total.restar(&n);
            n.vaciar();
            n.escribir(f, &sec_temporada(t));
            CLAVES_ELO.iter().for_each(|k| f.set(&sec_temporada(t), k, Some("0")));
        }
    }

    /// Los números del período, si son de `hoy` (`None`: todavía no hizo nada).
    pub fn de(&self, p: Periodo, hoy: Fechas) -> Option<&Numeros> {
        match p {
            Periodo::Total => Some(&self.total),
            Periodo::Temporada => (self.fechas.temporada == hoy.temporada).then_some(&self.temporada),
            Periodo::Semana => (self.fechas.semana == hoy.semana).then_some(&self.semana),
            Periodo::Dia => (self.fechas.dia == hoy.dia).then_some(&self.dia),
        }
    }

    /// El último día en el que jugó.
    pub fn ultimo_dia(&self) -> i32 {
        self.fechas.dia
    }

    /// Los números de la semana `semana`, la de ahora o la anterior.
    pub fn de_la_semana(&self, semana: i32) -> Option<&Numeros> {
        match semana {
            s if s == self.fechas.semana => Some(&self.semana),
            s if s == self.pasada.0 => Some(&self.pasada.1),
            _ => None,
        }
    }

    pub fn leer(f: &ProfileFile, hoy: Fechas) -> Self {
        let n = |s: &str, k: &str| f.get(s, k).trim().parse::<i32>().unwrap_or(0);
        let mut r = Self {
            total: Numeros::leer(f, SEC_TOTAL),
            temporada: Numeros::leer(f, &sec_temporada(hoy.temporada)),
            semana: Numeros::leer(f, SEC_SEMANA),
            dia: Numeros::leer(f, SEC_DIA),
            elo: CLAVES_ELO.map(|k| n(&sec_temporada(hoy.temporada), k).max(0)),
            fechas: Fechas { temporada: hoy.temporada, semana: n(SEC_SEMANA, "Semana"), dia: n(SEC_DIA, "Dia") },
            pasada: Default::default(),
        };
        if f.get(SEC_TOTAL, "SegConectado").trim().is_empty() {
            // Personaje de la fase 1, que sólo tenía el total: todo lo que hizo fue en la
            // primera temporada, y el que ya peleó no es nuevo.
            if hoy.temporada == 1 {
                r.temporada = r.total.clone();
            }
            if r.total[Dato::Muertes] + r.total[Dato::Recibidas] > 0 {
                r.total.sumar(Dato::SegConectado, YA_JUGO_SEG);
            }
        }
        r
    }

    pub fn escribir(&self, f: &mut ProfileFile) {
        self.total.escribir(f, SEC_TOTAL);
        if self.fechas == Fechas::default() {
            return; // recién creado, sin nada que contar
        }
        let t = sec_temporada(self.fechas.temporada);
        self.temporada.escribir(f, &t);
        for (k, e) in CLAVES_ELO.iter().zip(self.elo) {
            f.set(&t, k, Some(&e.to_string()));
        }
        self.semana.escribir(f, SEC_SEMANA);
        f.set(SEC_SEMANA, "Semana", Some(&self.fechas.semana.to_string()));
        self.dia.escribir(f, SEC_DIA);
        f.set(SEC_DIA, "Dia", Some(&self.fechas.dia.to_string()));
    }
}

/// Sección de las estadísticas totales y del resto de lo del battle.
pub const SEC_TOTAL: &str = "BATTLE";
const SEC_SEMANA: &str = "BATTLE_SEMANA";
const SEC_DIA: &str = "BATTLE_DIA";

/// Tiempo de juego que se le reconoce a un personaje de la fase 1 que ya peleó.
const YA_JUGO_SEG: i64 = 24 * 3600;

fn sec_temporada(n: i32) -> String {
    format!("BATTLE_T{n}")
}

impl Jugador {
    /// Un número total, para los avisos y la barra.
    pub fn total(&self, d: Dato) -> i32 {
        self.registro.total[d].min(i32::MAX as i64) as i32
    }
}

impl World {
    /// Número de día del battle: cambia a las `HoraReinicio`, no a medianoche.
    pub(crate) fn battle_dia(&self) -> i32 {
        let hora = self.battle.as_ref().map_or(0, |b| b.datos.abuso.hora_reinicio) as i64;
        ((date_serial(&(self.clock)()) - hora * 3600).div_euclid(86_400)) as i32
    }

    /// Temporada, semana y día de ahora.
    pub fn battle_fechas(&self) -> Fechas {
        Fechas::del_dia(self.battle_dia(), self.battle.as_ref().map_or(0, |b| b.temporada.numero))
    }

    /// Suma `n` al dato `d` del personaje conectado en `ui`, en los cuatro períodos.
    pub(crate) fn battle_contar(&mut self, ui: i16, d: Dato, n: i64) {
        let hoy = self.battle_fechas();
        if let Some(j) = self.battle_jugador(ui) {
            // Congelado (D-496): sólo el tiempo.
            if !j.congelado || matches!(d, Dato::SegConectado | Dato::SegPelea) {
                j.registro.sumar(hoy, d, n);
            }
        }
    }

    /// Cada segundo, por jugador: tiempo conectado y peleando, y su ficha del ranking al día.
    pub(crate) fn battle_contar_tiempo(&mut self, ui: i16, peleando: bool) {
        self.battle_actualizar_ficha(ui);
        self.battle_contar(ui, Dato::SegConectado, 1);
        if peleando {
            self.battle_contar(ui, Dato::SegPelea, 1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hoy(dia: i32) -> Fechas {
        Fechas::del_dia(dia, 1)
    }

    #[test]
    fn la_semana_empieza_el_lunes() {
        // 21/12/2026 es lunes: 20.808 días desde 1970.
        let lunes = hoy(20_808).semana;
        assert_eq!(hoy(20_807).semana, lunes - 1);
        assert_eq!(hoy(20_814).semana, lunes);
        assert_eq!(hoy(20_815).semana, lunes + 1);
    }

    #[test]
    fn cada_periodo_empieza_de_cero() {
        let mut r = Registro::default();
        r.sumar(hoy(20_808), Dato::Muertes, 3);
        r.sumar(hoy(20_808), Dato::RachaMax, 3);
        r.sumar(hoy(20_809), Dato::Muertes, 1);
        r.sumar(hoy(20_809), Dato::RachaMax, 2);
        let ve = |r: &Registro, h: Fechas, d: Dato| Periodo::TODOS.map(|p| r.de(p, h).map_or(0, |n| n[d]));
        assert_eq!(ve(&r, hoy(20_809), Dato::Muertes), [1, 4, 4, 4]);
        assert_eq!(ve(&r, hoy(20_809), Dato::RachaMax), [2, 3, 3, 3]);
        // Sin jugar, al día siguiente no tiene nada en el día, y el lunes tampoco en la semana.
        assert_eq!(ve(&r, hoy(20_810), Dato::Muertes), [0, 4, 4, 4]);
        assert_eq!(ve(&r, hoy(20_815), Dato::Muertes), [0, 0, 4, 4]);
        assert_eq!(ve(&r, Fechas::del_dia(20_815, 2), Dato::Muertes), [0, 0, 0, 4]);
    }

    #[test]
    fn temporada_nueva() {
        let mut r = Registro::default();
        r.sumar(hoy(20_808), Dato::Muertes, 3);
        r.poner_elo(hoy(20_808), Modo::Uno, 1801);
        let otra = Fechas::del_dia(20_808, 2);
        r.nueva_temporada(otra, 1500);
        assert_eq!(Periodo::TODOS.map(|p| r.de(p, otra).map_or(-1, |n| n[Dato::Muertes])), [0, 0, 0, 3]);
        assert_eq!((r.elo(otra, Modo::Uno), r.elo(otra, Modo::Dos)), (1650, 0), "el que no jugó sigue sin Elo");
    }

    #[test]
    fn se_guarda_y_se_lee() {
        let mut r = Registro::default();
        for (i, (d, _)) in CLAVES.iter().enumerate() {
            r.sumar(hoy(20_808), *d, i as i64 + 1);
        }
        r.contra(hoy(20_808), 3, true);
        r.contra(hoy(20_808), 3, true);
        r.contra(hoy(20_808), 5, false);
        r.poner_elo(hoy(20_808), Modo::Dos, 1587);
        let mut f = ProfileFile::parse("");
        r.escribir(&mut f);
        assert_eq!((r.elo(hoy(20_808), Modo::Uno), r.elo(hoy(20_809), Modo::Dos)), (0, 1587));
        assert_eq!(r.elo(Fechas::del_dia(20_808, 2), Modo::Dos), 0, "el Elo es de la temporada");
        assert_eq!(f.get("BATTLE_T1", "Clases"), "3:2:0,5:0:1");
        assert_eq!(Registro::leer(&f, hoy(20_808)), r);
        // En la temporada 2 la primera queda guardada y la nueva arranca vacía.
        let mut t2 = Registro::leer(&f, Fechas::del_dia(20_808, 2));
        assert_eq!(t2.temporada, Numeros::default());
        assert_eq!(t2.elo, [0, 0]);
        t2.sumar(Fechas::del_dia(20_808, 2), Dato::Muertes, 1);
        t2.escribir(&mut f);
        assert_eq!((f.get("BATTLE_T1", "Elo2v2"), f.get("BATTLE_T2", "Elo2v2")), ("1587".into(), "0".into()));
        assert_eq!((f.get("BATTLE_T1", "Muertes"), f.get("BATTLE_T2", "Muertes")), ("1".into(), "1".into()));
    }

    #[test]
    fn borrar_una_temporada() {
        let (t1, t2) = (Fechas::del_dia(20_808, 1), Fechas::del_dia(20_900, 2));
        let mut r = Registro::default();
        for (h, n, racha) in [(t1, 100, 12), (t2, 7, 5)] {
            r.sumar(h, Dato::Muertes, n);
            r.sumar(h, Dato::RachaMax, racha);
            r.sumar(h, Dato::SegConectado, 3600);
            r.contra(h, 3, true);
        }
        let mut f = ProfileFile::parse("");
        // La primera temporada quedó guardada en el archivo.
        let mut vieja = Registro::default();
        vieja.sumar(t1, Dato::Muertes, 100);
        vieja.sumar(t1, Dato::RachaMax, 12);
        vieja.contra(t1, 3, true);
        vieja.escribir(&mut f);
        r.borrar_temporada(&mut f, t2, 1);
        assert_eq!((r.total[Dato::Muertes], r.total[Dato::RachaMax], r.total[Dato::SegConectado]), (7, 0, 7200));
        assert_eq!((f.get("BATTLE_T1", "Muertes"), r.total.clases[&3]), ("0".into(), [1, 0]));
        assert_eq!(r.de(Periodo::Temporada, t2).unwrap()[Dato::Muertes], 7, "la de ahora no se toca");
        r.borrar_temporada(&mut f, t2, 2);
        for p in Periodo::TODOS {
            let n = r.de(p, t2).unwrap();
            assert_eq!((n[Dato::Muertes], n.clases.len()), (0, 0), "{p:?}");
            assert!(n[Dato::SegConectado] >= 3600, "el tiempo queda: no vuelve a ser un personaje nuevo");
        }
    }

    #[test]
    fn personaje_de_la_fase_1() {
        let f = ProfileFile::parse("[BATTLE]\r\nMuertes=30\r\nRecibidas=10\r\nAsistencias=5\r\nRacha=2\r\nRachaMax=7\r\nDia=20800\r\nMonedasDia=90\r\n");
        let r = Registro::leer(&f, hoy(20_808));
        let t = r.de(Periodo::Temporada, hoy(20_808)).unwrap();
        assert_eq!((t[Dato::Muertes], t[Dato::RachaMax]), (30, 7), "todo fue en la primera temporada");
        assert_eq!((t.kd(), t.kda()), (3.0, 3.5));
        assert_eq!(r.de(Periodo::Semana, hoy(20_808)), None);
        assert!(r.total[Dato::SegConectado] >= 2 * 3600, "no es un personaje nuevo");
        // Con la temporada 2 ya abierta no se le regala nada.
        let t2 = Registro::leer(&f, Fechas::del_dia(20_808, 2));
        assert_eq!(t2.temporada, Numeros::default());
    }
}
