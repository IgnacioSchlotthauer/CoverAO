//! El ranking (D-492): se arma en memoria al arrancar con los personajes guardados y cada muerte
//! lo cambia en el momento. Las tablas son las de [`ao_protocol::battle`].

use super::stats::{Dato, Fechas, Numeros};
use super::{Battle, Jugador};
use ao_data::consts::player_type;
use crate::send::font;
use crate::world::World;
use ao_data::battle::clave_clase;
use ao_data::consts::{LISTA_CLASES, LISTA_RAZAS};
use ao_protocol::battle::{centesimas, kd_centesimas, miles, FilaRanking, Periodo, Tabla};
use ao_protocol::extra::VERSION_BATTLE_RANKING;
use ao_protocol::PaqueteExtra;
use vb6compat::ini::ProfileFile;

/// Quién es, para mostrarlo aunque no esté conectado.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Ficha {
    /// Como lo escribió el jugador. Vacío: todavía no se sabe nada de él.
    pub nombre: String,
    pub clase: u8,
    pub raza: u8,
    /// Último poder de equipo, en centésimas.
    pub pe: u16,
    /// Los GMs no aparecen en el ranking.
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

fn sin_acentos(s: &str) -> String {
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Cifras {
    muertes: i64,
    recibidas: i64,
    asistencias: i64,
    racha: i64,
    curado: i64,
    ganadas: i64,
}

impl From<&Numeros> for Cifras {
    fn from(n: &Numeros) -> Self {
        Self {
            muertes: n[Dato::Muertes],
            recibidas: n[Dato::Recibidas],
            asistencias: n[Dato::Asistencias],
            racha: n[Dato::RachaMax],
            curado: n[Dato::Curado],
            ganadas: n[Dato::Ganadas],
        }
    }
}

/// El número por el que ordena la tabla, o `None` si con esos números no entra.
fn valor(t: Tabla, n: Cifras, minimo_kd: i32) -> Option<i64> {
    let v = match t {
        Tabla::Muertes => n.muertes,
        Tabla::Kd if n.muertes < minimo_kd as i64 => 0,
        Tabla::Kd => kd_centesimas(n.muertes, n.recibidas) as i64,
        Tabla::Racha => n.racha,
        Tabla::Curacion => n.curado,
        Tabla::Monedas => n.ganadas,
    };
    (v > 0).then_some(v)
}

fn fila(f: &Ficha, n: Cifras, v: i64) -> FilaRanking {
    let i = |v: i64| v.min(i32::MAX as i64) as i32;
    FilaRanking {
        puesto: 0,
        nombre: f.nombre.clone(),
        clase: f.clase,
        raza: f.raza,
        pe: f.pe,
        valor: i(v),
        muertes: i(n.muertes),
        recibidas: i(n.recibidas),
        asistencias: i(n.asistencias),
    }
}

/// La tabla entera, ordenada: gana el número más alto; si empatan, el que murió menos.
fn armar<'a>(de: impl Iterator<Item = (&'a Ficha, Cifras)>, t: Tabla, clase: u8, minimo_kd: i32) -> Vec<FilaRanking> {
    let mut v: Vec<FilaRanking> = de
        .filter(|(f, _)| clase == 0 || f.clase == clase)
        .filter_map(|(f, n)| Some(fila(f, n, valor(t, n, minimo_kd)?)))
        .collect();
    v.sort_by(|a, b| b.valor.cmp(&a.valor).then(a.recibidas.cmp(&b.recibidas)).then_with(|| a.nombre.cmp(&b.nombre)));
    for (i, f) in v.iter_mut().enumerate() {
        f.puesto = (i + 1).min(u16::MAX as usize) as u16;
    }
    v
}

/// Lo que se puede ver desde afuera del juego (D-493): de cada personaje, su ficha pública y las
/// cifras de los cuatro períodos. Nada de cuentas, conexiones ni monedas guardadas.
#[derive(Debug, Clone, Default)]
pub struct Foto {
    pub temporada: i32,
    pub minimo_kd: i32,
    personajes: Vec<(Ficha, [Option<Cifras>; 4])>,
}

impl Foto {
    pub fn tabla(&self, t: Tabla, p: Periodo, clase: u8) -> Vec<FilaRanking> {
        let de = self.personajes.iter().filter_map(|(f, n)| Some((f, n[p as usize]?)));
        armar(de, t, clase, self.minimo_kd)
    }
}

impl Jugador {
    /// ¿Se lo ve en el ranking?
    fn en_ranking(&self) -> bool {
        !self.ficha.staff && !self.ficha.nombre.is_empty()
    }
}

impl Battle {
    pub fn tabla(&self, hoy: Fechas, t: Tabla, p: Periodo, clase: u8) -> Vec<FilaRanking> {
        let de = self.jugadores.values().filter(|j| j.en_ranking());
        let de = de.filter_map(|j| Some((&j.ficha, j.registro.de(p, hoy)?.into())));
        armar(de, t, clase, self.datos.minimo_kd)
    }

    pub fn foto(&self, hoy: Fechas) -> Foto {
        let de = self.jugadores.values().filter(|j| j.en_ranking());
        let cifras = |j: &Jugador| Periodo::TODOS.map(|p| j.registro.de(p, hoy).map(Cifras::from));
        Foto {
            temporada: hoy.temporada,
            minimo_kd: self.datos.minimo_kd,
            personajes: de.map(|j| (j.ficha.clone(), cifras(j))).filter(|(_, n)| n[Periodo::Total as usize] != Some(Cifras::default())).collect(),
        }
    }

    /// Las primeras filas y la de `quien`, que va siempre (con puesto 0 si no entra).
    pub fn ranking(&self, hoy: Fechas, t: Tabla, p: Periodo, clase: u8, quien: &str) -> (Vec<FilaRanking>, Option<FilaRanking>) {
        let mut filas = self.tabla(hoy, t, p, clase);
        let propia = filas.iter().find(|f| f.nombre.eq_ignore_ascii_case(quien)).cloned().or_else(|| {
            let j = self.jugadores.get(&quien.to_uppercase()).filter(|j| j.en_ranking())?;
            let n = j.registro.de(p, hoy).map(Cifras::from).unwrap_or_default();
            // El K/D se muestra aunque todavía no llegue al mínimo.
            let v = valor(t, n, 0).unwrap_or(0);
            Some(fila(&j.ficha, n, v))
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
        let minimo = if t == Tabla::Kd { b.datos.minimo_kd } else { 0 };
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
            "Temporada {}: {} muertes, murió {} veces, {} asistencias. K/D {}, con asistencias {}.",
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
    v.push(format!(
        "Hoy: {} muertes, murió {} veces, ganó {} monedas. En total: {} muertes.",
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
    }
}
