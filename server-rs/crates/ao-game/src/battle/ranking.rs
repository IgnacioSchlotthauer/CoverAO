//! El ranking (D-492): se arma en memoria al arrancar con los personajes guardados y cada muerte
//! lo cambia en el momento. Las tablas son las de [`ao_protocol::battle`].

use super::stats::{Dato, Fechas, Numeros};
use super::{Battle, Jugador};
use ao_data::consts::player_type;
use crate::send::font;
use crate::world::World;
use ao_data::battle::clave_clase;
use ao_data::consts::{LISTA_CLASES, LISTA_RAZAS};
use ao_protocol::battle::{centesimas, kd_centesimas, miles, FilaRanking, Modo, Periodo, Tabla};
use ao_protocol::extra::VERSION_BATTLE_RANKING;
use ao_protocol::PaqueteExtra;
use serde::{Deserialize, Serialize};
use vb6compat::ini::ProfileFile;

/// Quién es, para mostrarlo aunque no esté conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ficha {
    /// Como lo escribió el jugador. Vacío: todavía no se sabe nada de él.
    pub nombre: String,
    pub clase: u8,
    pub raza: u8,
    /// Último poder de equipo, en centésimas.
    pub pe: u16,
    /// Los GMs no aparecen en el ranking.
    #[serde(skip)]
    pub staff: bool,
}

/// Lo que se le pidió a `/RANKING`, sin importar el orden: tabla, período y clase.
pub fn interpretar(args: &str) -> (Tabla, Periodo, u8) {
    let (mut tabla, mut periodo, mut clase) = (Tabla::Muertes, None, 0);
    for p in args.split_whitespace() {
        let p = sin_acentos(&p.to_uppercase());
        if let Some(t) = Tabla::TODAS.into_iter().find(|t| t.clave() == p) {
            tabla = t;
        } else if let Some(x) = Periodo::TODOS.into_iter().find(|x| x.clave() == p) {
            periodo = Some(x);
        } else if let Some(c) = numero_de_clase(&p) {
            clase = c;
        }
    }
    let periodo = periodo.filter(|p| tabla.periodos().contains(p)).unwrap_or(tabla.periodos()[0]);
    (tabla, periodo, if tabla.por_clase() { clase } else { 0 })
}

/// "MAGO" o "2". Las que no entran al battle, no.
fn numero_de_clase(s: &str) -> Option<u8> {
    let n = s.parse().ok().or_else(|| {
        LISTA_CLASES.iter().position(|c| sin_acentos(&c.to_uppercase()) == s).map(|i| i as u8 + 1)
    })?;
    clave_clase(n as i32).map(|_| n)
}

pub(super) fn sin_acentos(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'Á' => 'A',
            'É' => 'E',
            'Í' => 'I',
            'Ó' => 'O',
            'Ú' => 'U',
            c => c,
        })
        .collect()
}

/// Los números de un período que se muestran en las tablas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Cifras {
    muertes: i64,
    recibidas: i64,
    asistencias: i64,
    racha: i64,
    curado: i64,
    ganadas: i64,
    /// Por modo con cola: jugadas, ganadas y perdidas.
    partidas: [[i64; 3]; 3],
    /// Lo mismo de la bandera y la colina juntas.
    eventos: [i64; 3],
    torneos: [i64; 3],
    /// Sólo en las de la temporada; 0 = no jugó.
    elo: [i64; 2],
}

/// Lo que hace falta para entrar en algunas tablas.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Minimos {
    /// Muertes en el período, para la de K/D.
    pub kd: i32,
    /// Partidas de la temporada, para las de Elo.
    pub partidas: i32,
}

impl Minimos {
    /// El de esa tabla (0 = ninguno).
    pub fn de(self, t: Tabla) -> i32 {
        match t {
            Tabla::Kd => self.kd,
            Tabla::Elo1 | Tabla::Elo2 => self.partidas,
            _ => 0,
        }
    }
}

impl From<&Numeros> for Cifras {
    fn from(n: &Numeros) -> Self {
        let de = |m: Modo| [n[Dato::jugadas(m)], n[Dato::ganadas(m)], n[Dato::perdidas(m)]];
        Self {
            muertes: n[Dato::Muertes],
            recibidas: n[Dato::Recibidas],
            asistencias: n[Dato::Asistencias],
            racha: n[Dato::RachaMax],
            curado: n[Dato::Curado],
            ganadas: n[Dato::Ganadas],
            partidas: [Modo::Uno, Modo::Dos, Modo::Equipos].map(de),
            eventos: [0, 1, 2].map(|i| de(Modo::Bandera)[i] + de(Modo::Colina)[i]),
            torneos: [n[Dato::JugadosTorneo], n[Dato::GanadosTorneo], n[Dato::JugadosTorneo] - n[Dato::GanadosTorneo]],
            elo: [0; 2],
        }
    }
}

impl Cifras {
    /// Las partidas del modo de esa tabla.
    fn del_modo(&self, t: Tabla) -> [i64; 3] {
        match t {
            Tabla::Eventos => self.eventos,
            Tabla::Torneos => self.torneos,
            _ => self.partidas[t.modo_elo().unwrap_or(Modo::Equipos) as usize],
        }
    }
}

/// El número por el que ordena la tabla, o `None` si con esos números no entra.
fn valor(t: Tabla, n: Cifras, minimos: Minimos) -> Option<i64> {
    let v = match t {
        Tabla::Muertes => n.muertes,
        Tabla::Kd if n.muertes < minimos.kd as i64 => 0,
        Tabla::Elo1 | Tabla::Elo2 if n.del_modo(t)[0] < minimos.partidas as i64 => 0,
        Tabla::Elo1 => n.elo[0],
        Tabla::Elo2 => n.elo[1],
        Tabla::Equipos | Tabla::Eventos | Tabla::Torneos => n.del_modo(t)[1],
        Tabla::Kd => kd_centesimas(n.muertes, n.recibidas) as i64,
        Tabla::Racha => n.racha,
        Tabla::Curacion => n.curado,
        Tabla::Monedas => n.ganadas,
    };
    (v > 0).then_some(v)
}

fn fila(t: Tabla, f: &Ficha, n: Cifras, v: i64) -> FilaRanking {
    let i = |v: i64| v.min(i32::MAX as i64) as i32;
    let [asistencias, muertes, recibidas] =
        if t.de_partidas() { n.del_modo(t) } else { [n.asistencias, n.muertes, n.recibidas] };
    FilaRanking {
        puesto: 0,
        nombre: f.nombre.clone(),
        clase: f.clase,
        raza: f.raza,
        pe: f.pe,
        valor: i(v),
        muertes: i(muertes),
        recibidas: i(recibidas),
        asistencias: i(asistencias),
    }
}

/// La tabla entera, ordenada: gana el número más alto; si empatan, el que murió (o perdió) menos.
fn armar<'a>(de: impl Iterator<Item = (&'a Ficha, Cifras)>, t: Tabla, clase: u8, minimos: Minimos) -> Vec<FilaRanking> {
    let mut v: Vec<FilaRanking> = de
        .filter(|(f, _)| clase == 0 || f.clase == clase)
        .filter_map(|(f, n)| Some(fila(t, f, n, valor(t, n, minimos)?)))
        .collect();
    v.sort_by(|a, b| b.valor.cmp(&a.valor).then(a.recibidas.cmp(&b.recibidas)).then_with(|| a.nombre.cmp(&b.nombre)));
    for (i, f) in v.iter_mut().enumerate() {
        f.puesto = (i + 1).min(u16::MAX as usize) as u16;
    }
    v
}

/// Lo que se puede ver desde afuera del juego (D-493): de cada personaje, su ficha pública y las
/// cifras de los cuatro períodos. Nada de cuentas, conexiones ni monedas guardadas. Así queda
/// guardada también una temporada que terminó (D-515), sólo con las de ese período.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Foto {
    pub temporada: i32,
    /// Primer y último día (sólo en las que terminaron).
    pub desde: String,
    pub hasta: String,
    pub premios: Vec<super::temporada::Premio>,
    pub minimos: Minimos,
    /// Los clanes que hicieron algo en la temporada, del que más sumó al que menos (D-522).
    pub clanes: Vec<ClanEnFoto>,
    personajes: Vec<(Ficha, [Option<Cifras>; 4])>,
}

/// Un clan en la página del ranking.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClanEnFoto {
    pub nombre: String,
    pub miembros: u8,
    pub semana: i32,
    pub temporada: i32,
    pub elo: i32,
    pub ganados: i16,
    pub perdidos: i16,
}

impl Foto {
    pub fn tabla(&self, t: Tabla, p: Periodo, clase: u8) -> Vec<FilaRanking> {
        let de = self.personajes.iter().filter_map(|(f, n)| Some((f, n[p as usize]?)));
        armar(de, t, clase, self.minimos)
    }

    /// Borra a un personaje; `false` si no estaba.
    pub(super) fn sacar(&mut self, nombre: &str) -> bool {
        let antes = self.personajes.len() + self.premios.len();
        self.personajes.retain(|(f, _)| !f.nombre.eq_ignore_ascii_case(nombre));
        self.premios.retain(|p| !p.nombre.eq_ignore_ascii_case(nombre));
        antes != self.personajes.len() + self.premios.len()
    }

    /// Un personaje cambió de nombre; `false` si no estaba.
    pub(super) fn renombrar(&mut self, viejo: &str, nuevo: &str) -> bool {
        let nombres = self.personajes.iter_mut().map(|(f, _)| &mut f.nombre);
        let suyos = nombres.chain(self.premios.iter_mut().map(|p| &mut p.nombre)).filter(|n| n.eq_ignore_ascii_case(viejo));
        suyos.map(|n| *n = nuevo.to_string()).count() > 0
    }
}

impl Jugador {
    /// ¿Se lo ve en el ranking?
    pub(super) fn en_ranking(&self) -> bool {
        !self.ficha.staff && !self.congelado && !self.ficha.nombre.is_empty()
    }

    fn cifras(&self, p: Periodo, hoy: Fechas) -> Option<Cifras> {
        let mut c = Cifras::from(self.registro.de(p, hoy)?);
        if p == Periodo::Temporada {
            c.elo = [Modo::Uno, Modo::Dos].map(|m| self.registro.elo(hoy, m) as i64);
        }
        Some(c)
    }
}

impl Battle {
    pub fn minimos(&self) -> Minimos {
        Minimos { kd: self.datos.minimo_kd, partidas: self.datos.salas.minimo_ranking }
    }

    pub fn tabla(&self, hoy: Fechas, t: Tabla, p: Periodo, clase: u8) -> Vec<FilaRanking> {
        let de = self.jugadores.values().filter(|j| j.en_ranking());
        let de = de.filter_map(|j| Some((&j.ficha, j.cifras(p, hoy)?)));
        armar(de, t, clase, self.minimos())
    }

    pub fn foto(&self, hoy: Fechas) -> Foto {
        self.foto_de(hoy, &Periodo::TODOS)
    }

    /// Sin los personajes que no hicieron nada en ninguno de esos períodos.
    pub fn foto_de(&self, hoy: Fechas, periodos: &[Periodo]) -> Foto {
        let de = self.jugadores.values().filter(|j| j.en_ranking());
        let cifras = |j: &Jugador| Periodo::TODOS.map(|p| periodos.contains(&p).then(|| j.cifras(p, hoy)).flatten());
        let hizo = |n: &[Option<Cifras>; 4]| n.iter().flatten().any(|c| *c != Cifras::default());
        let clanes = self.tabla_de_clanes(hoy, |_| false).into_iter().map(|c| ClanEnFoto {
            nombre: c.nombre,
            miembros: c.miembros,
            semana: c.semana,
            temporada: c.temporada,
            elo: c.elo,
            ganados: c.ganados,
            perdidos: c.perdidos,
        });
        Foto {
            temporada: hoy.temporada,
            minimos: self.minimos(),
            clanes: clanes.filter(|c| c.temporada > 0 || c.ganados + c.perdidos > 0).collect(),
            personajes: de.map(|j| (j.ficha.clone(), cifras(j))).filter(|(_, n)| hizo(n)).collect(),
            ..Default::default()
        }
    }

    /// Las primeras filas y la de `quien`, que va siempre (con puesto 0 si no entra).
    pub fn ranking(&self, hoy: Fechas, t: Tabla, p: Periodo, clase: u8, quien: &str) -> (Vec<FilaRanking>, Option<FilaRanking>) {
        let mut filas = self.tabla(hoy, t, p, clase);
        let propia = filas.iter().find(|f| f.nombre.eq_ignore_ascii_case(quien)).cloned().or_else(|| {
            let j = self.jugadores.get(&quien.to_uppercase()).filter(|j| j.en_ranking())?;
            let n = j.cifras(p, hoy).unwrap_or_default();
            // El K/D y el Elo se muestran aunque todavía no llegue al mínimo.
            let v = valor(t, n, Minimos::default()).unwrap_or(0);
            Some(fila(t, &j.ficha, n, v))
        });
        filas.truncate(self.datos.filas_ranking);
        (filas, propia)
    }
}

impl World {
    /// Al arrancar: todos los personajes de batalla que hay guardados. La lista sale de las
    /// cuentas, que tienen el nombre como lo escribió el jugador.
    pub(super) fn battle_cargar_ranking(&mut self) {
        let ahora = self.battle_ahora();
        let mut nombres = Vec::new();
        for e in std::fs::read_dir(self.paths.save("Cuentas")).into_iter().flatten().flatten() {
            let f = ProfileFile::load(&e.path());
            let n: usize = f.get("PJS", "NumPjs").trim().parse().unwrap_or(0);
            nombres.extend((1..=n.min(20)).map(|i| f.get("PJS", &format!("PJ{i}")).trim().to_string()));
        }
        let mut cuantos = 0;
        for nombre in nombres {
            let path = self.paths.charfile(&nombre);
            if nombre.is_empty() || !path.is_file() {
                continue;
            }
            let staff = self.user_dar_privilegio_level(&nombre) != player_type::USER;
            let f = ProfileFile::load(&path);
            let n = |s: &str, k: &str| f.get(s, k).trim().parse::<u16>().unwrap_or(0);
            let ficha = Ficha {
                nombre: nombre.clone(),
                clase: n("INIT", "Clase") as u8,
                raza: n("INIT", "Raza") as u8,
                pe: n(super::stats::SEC_TOTAL, "PE"),
                staff,
            };
            let Some(b) = &mut self.battle else { return };
            let j = b.jugador(&nombre);
            j.leer(&f, ahora);
            j.ficha = ficha;
            cuantos += 1;
        }
        tracing::info!("Ranking del battle: {cuantos} personajes");
    }

    /// Pone al día la ficha del personaje conectado en `ui`.
    pub(crate) fn battle_actualizar_ficha(&mut self, ui: i16) {
        let pe = (self.battle_poder(ui) * 100.0).round() as u16;
        let staff = self.es_gm(ui);
        let u = &self.users[ui as usize];
        let (nombre, clase, raza) = (u.name.clone(), u.clase as u8, u.raza as u8);
        let Some(j) = self.battle_jugador(ui) else { return };
        if j.ficha.nombre.is_empty() {
            j.ficha.nombre = nombre;
        }
        (j.ficha.clase, j.ficha.raza, j.ficha.pe, j.ficha.staff) = (clase, raza, pe, staff);
    }

    /// El jugador borró a `nombre`: que no quede en el ranking.
    pub(crate) fn battle_borrado(&mut self, nombre: &str) {
        self.battle_clan_borrado(nombre);
        if let Some(b) = &mut self.battle {
            b.jugadores.remove(&nombre.to_uppercase());
        }
    }

    /// `/RANKING [tabla] [período] [clase]`, el tablero de la base y la ventana del cliente.
    pub(crate) fn battle_ranking(&mut self, ui: i16, args: &str) {
        let hoy = self.battle_fechas();
        let (t, p, clase) = interpretar(args);
        let quien = self.users[ui as usize].name.clone();
        let Some(b) = &self.battle else { return };
        let (filas, propia) = b.ranking(hoy, t, p, clase, &quien);
        let minimo = b.minimos().de(t);
        if self.users[ui as usize].cliente_nuevo_version < VERSION_BATTLE_RANKING {
            // Un cliente de la fase 1 no tiene la ventana: las primeras cinco por consola.
            self.battle_ranking_texto(ui, t, p, &filas, propia.as_ref());
            return;
        }
        let paquete = PaqueteExtra::BattleRanking {
            tabla: t as u8,
            periodo: p as u8,
            clase,
            temporada: hoy.temporada as i16,
            minimo: minimo as i16,
            filas,
            propia,
        };
        self.battle_extra(ui, &paquete);
    }

    fn battle_ranking_texto(&mut self, ui: i16, t: Tabla, p: Periodo, filas: &[FilaRanking], propia: Option<&FilaRanking>) {
        let una = |f: &FilaRanking| format!("{}. {} {}", f.puesto, f.nombre, t.texto_valor(f.valor));
        let lista: Vec<String> = filas.iter().take(5).map(una).collect();
        let lista = if lista.is_empty() { "todavía no hay nadie".to_string() } else { lista.join(", ") };
        self.write_console_msg(1, ui, &format!("{} ({}): {lista}.", t.nombre(), p.nombre()), font::GUILD);
        if let Some(f) = propia.filter(|f| f.puesto > 5) {
            self.write_console_msg(1, ui, &format!("Vos: {}.", una(f)), font::GUILD);
        }
    }

    /// `/INFO nick` del battle: sus números de la temporada, esté conectado o no.
    pub(crate) fn battle_info(&mut self, ui: i16, nick: &str) {
        let hoy = self.battle_fechas();
        let nick = nick.replace('+', " ").trim().to_uppercase();
        let j = self.battle.as_ref().and_then(|b| b.jugadores.get(&nick)).filter(|j| !j.ficha.nombre.is_empty());
        let lineas = match j {
            None => vec!["No hay ningún personaje de batalla con ese nombre.".to_string()],
            Some(j) if j.ficha.staff && !self.es_gm(ui) => vec![format!("{} es del staff.", j.ficha.nombre)],
            Some(j) => resumen(j, hoy),
        };
        for l in lineas {
            self.write_console_msg(1, ui, &l, font::INFO);
        }
    }
}

/// Como se lee: en `LISTA_CLASES` están sin acentos.
pub fn nombre_clase(n: u8) -> &'static str {
    match LISTA_CLASES.get((n as usize).wrapping_sub(1)).copied().unwrap_or("?") {
        "Clerigo" => "Clérigo",
        "Ladron" => "Ladrón",
        "Paladin" => "Paladín",
        c => c,
    }
}

pub fn nombre_raza(n: u8) -> &'static str {
    LISTA_RAZAS.get((n as usize).wrapping_sub(1)).copied().unwrap_or("?")
}

/// Los números de un personaje en unas pocas líneas.
pub(super) fn resumen(j: &Jugador, hoy: Fechas) -> Vec<String> {
    let f = &j.ficha;
    let nada = Numeros::default();
    let n = |p: Periodo| j.registro.de(p, hoy).unwrap_or(&nada);
    let num = |n: &Numeros, d: Dato| miles(n[d].min(i32::MAX as i64) as i32);
    let t = n(Periodo::Temporada);
    let hoy_n = n(Periodo::Dia);
    let mut v = vec![
        format!(
            "{}: {} {}, poder de equipo {}.",
            f.nombre,
            nombre_clase(f.clase),
            nombre_raza(f.raza),
            centesimas(f.pe as i32)
        ),
        format!(
            "Temporada {}: mató {}, murió {}, asistencias {}. K/D {}, con asistencias {}.",
            hoy.temporada,
            num(t, Dato::Muertes),
            num(t, Dato::Recibidas),
            num(t, Dato::Asistencias),
            centesimas((t.kd() * 100.0) as i32),
            centesimas((t.kda() * 100.0) as i32)
        ),
        format!(
            "Racha más larga {} (ahora {}). Daño hecho {} y recibido {}. Vida curada a otros {}.",
            num(t, Dato::RachaMax),
            j.racha,
            num(t, Dato::DanoHecho),
            num(t, Dato::DanoRecibido),
            num(t, Dato::Curado)
        ),
    ];
    let clases = |i: usize| {
        let mut c: Vec<(i32, u8)> = t.clases.iter().map(|(c, x)| (x[i], *c)).filter(|x| x.0 > 0).collect();
        c.sort_unstable_by_key(|x| (-x.0, x.1));
        c.iter().take(3).map(|(n, c)| format!("{} {n}", nombre_clase(*c))).collect::<Vec<_>>().join(", ")
    };
    let (gano, perdio) = (clases(0), clases(1));
    if !gano.is_empty() || !perdio.is_empty() {
        let o = |s: String| if s.is_empty() { "nadie".to_string() } else { s };
        v.push(format!("A quiénes mató más: {}. Quiénes lo mataron más: {}.", o(gano), o(perdio)));
    }
    for m in Modo::TODOS.into_iter().filter(|m| t[Dato::jugadas(*m)] > 0) {
        let elo = match j.registro.elo(hoy, m) {
            0 => String::new(),
            e => format!("Elo {}, ", miles(e)),
        };
        v.push(format!("{}: {elo}ganó {} y perdió {}.", m.nombre(), num(t, Dato::ganadas(m)), num(t, Dato::perdidas(m))));
    }
    let zona = t[Dato::SegColina].clamp(0, u32::MAX as i64) as u32;
    if t[Dato::Capturas] + t[Dato::Devueltas] + zona as i64 > 0 {
        v.push(format!(
            "Banderas: capturó {} y recuperó {}. Tuvo la colina {}.",
            num(t, Dato::Capturas),
            num(t, Dato::Devueltas),
            super::cola::duracion(zona)
        ));
    }
    v.push(format!(
        "Hoy: mató {}, murió {}, ganó {} monedas. En total mató {}.",
        num(hoy_n, Dato::Muertes),
        num(hoy_n, Dato::Recibidas),
        num(hoy_n, Dato::Ganadas),
        num(&j.registro.total, Dato::Muertes)
    ));
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_data::consts::class;

    #[test]
    fn lo_que_se_pide() {
        assert_eq!(interpretar(""), (Tabla::Muertes, Periodo::Dia, 0));
        assert_eq!(interpretar("muertes total mago"), (Tabla::Muertes, Periodo::Total, class::MAGO));
        assert_eq!(interpretar("mago kd temporada"), (Tabla::Kd, Periodo::Temporada, class::MAGO));
        assert_eq!(interpretar("Ladrón KD"), (Tabla::Kd, Periodo::Semana, class::LADRON));
        // Un período que la tabla no tiene, una clase que no pelea o en una tabla sin clases.
        assert_eq!(interpretar("kd dia"), (Tabla::Kd, Periodo::Semana, 0));
        assert_eq!(interpretar("muertes semana 12"), (Tabla::Muertes, Periodo::Semana, 0));
        assert_eq!(interpretar("curación semana mago"), (Tabla::Curacion, Periodo::Semana, 0));
        assert_eq!(interpretar("muertes 3"), (Tabla::Muertes, Periodo::Dia, class::GUERRERO));
        assert_eq!(interpretar("cualquier cosa"), (Tabla::Muertes, Periodo::Dia, 0));
        assert_eq!(interpretar("1v1 mago"), (Tabla::Elo1, Periodo::Temporada, class::MAGO));
        assert_eq!(interpretar("equipos semana"), (Tabla::Equipos, Periodo::Semana, 0));
    }

    /// Las de partidas muestran partidas, y al Elo se entra con un mínimo.
    #[test]
    fn tablas_de_partidas() {
        let f = Ficha { nombre: "Ana".into(), clase: 2, ..Default::default() };
        let c = |jugo, elo| Cifras { partidas: [[jugo, 7, 3], [0; 3], [5, 4, 1]], elo: [elo, 0], muertes: 99, ..Default::default() };
        let min = Minimos { kd: 50, partidas: 10 };
        let v = armar([(&f, c(10, 1540))].into_iter(), Tabla::Elo1, 0, min);
        assert_eq!((v[0].valor, v[0].muertes, v[0].recibidas, v[0].asistencias), (1540, 7, 3, 10));
        assert!(armar([(&f, c(9, 1540))].into_iter(), Tabla::Elo1, 0, min).is_empty());
        assert!(armar([(&f, c(10, 1540))].into_iter(), Tabla::Elo2, 0, min).is_empty());
        let v = armar([(&f, c(0, 0))].into_iter(), Tabla::Equipos, 0, min);
        assert_eq!((v[0].valor, v[0].recibidas, v[0].asistencias), (4, 1, 5));
    }
}
