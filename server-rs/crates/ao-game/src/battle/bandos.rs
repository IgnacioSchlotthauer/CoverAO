//! La guerra de bandos (PLAN-BATTLEMAP, fase 5.1, D-521). Cada personaje elige el **Alba** o el
//! **Ocaso** por la temporada, y suma para el suyo matando o ganándoles a los del otro. Los sábados hay
//! una batalla de bandos, que es una batalla por equipos (`eventos.rs`) con los lados ya armados. El
//! lunes se cierra la semana (`semana.rs`) y cobran los que aportaron del bando que ganó.

use super::adornos::igual;
use super::cobros::Cobro;
use super::stats::Fechas;
use super::Battle;
use crate::send::font;
use crate::world::World;
use ao_data::battle::TablaBandos;
use ao_protocol::battle::{miles, Modo, BANDOS};
use ao_protocol::extra::VERSION_BATTLE_BANDOS;
use ao_protocol::PaqueteExtra;
use serde::{Deserialize, Serialize};
use vb6compat::ini::ProfileFile;

/// Días sin jugar con los que ya no cuenta para ver qué bando es más grande.
const ACTIVO_DIAS: i32 = 7;
/// Cuántos de cada bando se ven en la ventana.
const MEJORES: usize = 8;
const DIAS: [&str; 7] = ["lunes", "martes", "miércoles", "jueves", "viernes", "sábados", "domingos"];

/// Lo que alguien sumó, por período. Cada número va con el período al que corresponde.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aporte {
    temporada: (i32, i32),
    semana: (i32, i32),
    /// La semana anterior, hasta que se cierra. No se guarda: el que no volvió a jugar la tiene
    /// todavía en `semana`.
    pasada: (i32, i32),
    dia: (i32, i32),
}

impl Aporte {
    /// Suma `n`, hasta `tope` por día. Devuelve lo que entró.
    pub fn sumar(&mut self, hoy: Fechas, n: i32, tope: i32) -> i32 {
        if self.dia.0 != hoy.dia {
            self.dia = (hoy.dia, 0);
        }
        if self.semana.0 != hoy.semana {
            self.pasada = std::mem::replace(&mut self.semana, (hoy.semana, 0));
        }
        if self.temporada.0 != hoy.temporada {
            self.temporada = (hoy.temporada, 0);
        }
        let n = n.min(tope - self.dia.1).max(0);
        for x in [&mut self.dia, &mut self.semana, &mut self.temporada] {
            x.1 += n;
        }
        n
    }

    pub(super) fn de_la_semana(&self, s: i32) -> i32 {
        [self.semana, self.pasada].iter().find(|x| x.0 == s).map_or(0, |x| x.1)
    }

    pub(super) fn de_la_temporada(&self, t: i32) -> i32 {
        if self.temporada.0 == t { self.temporada.1 } else { 0 }
    }

    pub(super) fn de_hoy(&self, dia: i32) -> i32 {
        if self.dia.0 == dia { self.dia.1 } else { 0 }
    }

    /// De cero, pero lo de hoy sigue contando para el tope.
    pub(super) fn vaciar(&mut self) {
        *self = Self { dia: self.dia, ..Default::default() };
    }

    /// `temporada,puntos,semana,puntos,día,puntos`.
    pub(super) fn texto(&self) -> String {
        let v = [self.temporada, self.semana, self.dia];
        v.iter().map(|x| format!("{},{}", x.0, x.1)).collect::<Vec<_>>().join(",")
    }

    pub(super) fn de(t: &str) -> Self {
        let v: Vec<i32> = t.split(',').map(|x| x.trim().parse().unwrap_or(0)).collect();
        let n = |i: usize| (v.get(i).copied().unwrap_or(0), v.get(i + 1).copied().unwrap_or(0).max(0));
        Self { temporada: n(0), semana: n(2), pasada: (0, 0), dia: n(4) }
    }
}

/// El bando de un personaje.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bando {
    /// 1 o 2 ([`BANDOS`]); 0, ninguno.
    cual: u8,
    /// La temporada en la que lo eligió: con la siguiente se elige otra vez.
    temporada: i32,
    /// El día que lo eligió, que cuenta como haber jugado.
    desde: i32,
    pub aporte: Aporte,
    /// La última semana que cobró.
    pagada: i32,
}

impl Bando {
    pub fn de(&self, temporada: i32) -> u8 {
        if self.temporada == temporada { self.cual } else { 0 }
    }

    pub(super) fn leer(f: &ProfileFile, sec: &str) -> Self {
        let n = |k: &str| f.get(sec, k).trim().parse::<i32>().unwrap_or(0);
        Self {
            cual: n("Bando").clamp(0, 2) as u8,
            temporada: n("BandoTemporada"),
            desde: n("BandoDesde"),
            aporte: Aporte::de(&f.get(sec, "BandoAporte")),
            pagada: n("BandoPagada"),
        }
    }

    pub(super) fn escribir(&self, f: &mut ProfileFile, sec: &str) {
        for (k, v) in [
            ("Bando", self.cual.to_string()),
            ("BandoTemporada", self.temporada.to_string()),
            ("BandoDesde", self.desde.to_string()),
            ("BandoAporte", self.aporte.texto()),
            ("BandoPagada", self.pagada.to_string()),
        ] {
            f.set(sec, k, Some(&v));
        }
    }
}

/// Lo de los dos bandos que no es de ningún personaje: `[BANDOS]` de `Battle/Estado.dat`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Guerra {
    /// Semanas que ganó cada uno en `temporada`.
    temporada: i32,
    ganadas: [i32; 2],
    /// Puntos de la batalla de bandos, y de qué semana son.
    batalla: (i32, [i32; 2]),
    /// La última semana que se cerró y cómo terminó.
    cerrada: i32,
    ultima: [i32; 2],
}

impl Guerra {
    pub(super) fn ganadas(&self, temporada: i32) -> [i32; 2] {
        if self.temporada == temporada { self.ganadas } else { [0; 2] }
    }
}

/// "el Alba".
pub(super) fn el_bando(e: usize) -> String {
    format!("el {}", BANDOS[e])
}

/// El que tiene más.
fn mayor(p: [i32; 2]) -> Option<usize> {
    (p[0] != p[1]).then(|| usize::from(p[1] > p[0]))
}

impl Battle {
    /// El bando de esta temporada: 0 o 1.
    pub(super) fn bando_de(&self, clave: &str) -> Option<usize> {
        let n = self.jugadores.get(clave)?.bando.de(self.temporada.numero);
        (n as usize).checked_sub(1)
    }

    /// Los de `quienes` separados por bando, en el orden en que vienen.
    pub(super) fn por_bando<'a>(&self, quienes: impl Iterator<Item = &'a String>) -> [Vec<String>; 2] {
        let mut l = [Vec::new(), Vec::new()];
        for n in quienes {
            if let Some(e) = self.bando_de(n) {
                l[e].push(n.clone());
            }
        }
        l
    }

    /// Cuánto lleva cada uno en la semana `s`.
    fn bandos_puntos(&self, s: i32) -> [i32; 2] {
        let mut p = if self.guerra.batalla.0 == s { self.guerra.batalla.1 } else { [0; 2] };
        for (clave, j) in self.jugadores.iter().filter(|(_, j)| j.en_ranking()) {
            if let Some(e) = self.bando_de(clave) {
                p[e] += j.bando.aporte.de_la_semana(s);
            }
        }
        p
    }

    /// Los de cada uno que jugaron hace poco, sin contar a `menos`.
    fn bandos_activos(&self, hoy: Fechas, menos: &str) -> [i32; 2] {
        let mut n = [0; 2];
        for (clave, j) in &self.jugadores {
            if clave != menos && j.en_ranking() && j.registro.ultimo_dia().max(j.bando.desde) > hoy.dia - ACTIVO_DIAS {
                if let Some(e) = self.bando_de(clave) {
                    n[e] += 1;
                }
            }
        }
        n
    }

    /// ¿Se puede entrar al bando `e`? El que ya le lleva `Ventaja` al otro no recibe más.
    fn bando_abierto(&self, e: usize, hoy: Fechas, quien: &str) -> bool {
        let n = self.bandos_activos(hoy, quien);
        n[e] < n[1 - e] + self.datos.bandos.ventaja
    }

    /// El que ganó más semanas en la temporada; si empatan, el que sumó más puntos.
    pub(super) fn bando_de_la_temporada(&self, t: i32) -> Option<usize> {
        let mut p = [0; 2];
        for (clave, j) in self.jugadores.iter().filter(|(_, j)| j.en_ranking()) {
            if let Some(e) = self.bando_de(clave) {
                p[e] += j.bando.aporte.de_la_temporada(t);
            }
        }
        let g = self.guerra.ganadas(t);
        if g == [0; 2] {
            return None;
        }
        mayor(g).or_else(|| mayor(p))
    }

    /// Los que más aportaron en la semana.
    fn bandos_mejores(&self, s: i32) -> [Vec<(String, i32)>; 2] {
        let mut v = [Vec::new(), Vec::new()];
        for (clave, j) in self.jugadores.iter().filter(|(_, j)| j.en_ranking()) {
            let n = j.bando.aporte.de_la_semana(s);
            if let (Some(e), true) = (self.bando_de(clave), n > 0) {
                v[e].push((j.ficha.nombre.clone(), n));
            }
        }
        for l in &mut v {
            l.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
            l.truncate(MEJORES);
        }
        v
    }
}

/// Los dos lados de la batalla de bandos, iguales: los primeros que se anotaron de cada uno.
pub(super) fn armar_bandos(mut lados: [Vec<String>; 2], maximo: usize) -> [Vec<String>; 2] {
    let n = lados[0].len().min(lados[1].len()).min(maximo / 2);
    lados.iter_mut().for_each(|l| l.truncate(n));
    lados
}

/// "faltan 2 del Alba y 1 del Ocaso", con `n` por lado para empezar.
pub(super) fn faltan(n: usize, hay: [usize; 2]) -> String {
    let falta = hay.map(|h| n.saturating_sub(h));
    let partes: Vec<String> = (0..2).filter(|e| falta[*e] > 0).map(|e| format!("{} del {}", falta[e], BANDOS[e])).collect();
    let verbo = if falta.iter().find(|f| **f > 0) == Some(&1) { "falta" } else { "faltan" };
    format!("{verbo} {}", partes.join(" y "))
}

/// Los puntos de ganar una partida de ese modo.
pub(super) fn por_partida(t: &TablaBandos, m: Modo) -> i32 {
    match m {
        Modo::Uno | Modo::Dos => t.arenas,
        Modo::Equipos => t.equipos,
        Modo::Bandera | Modo::Colina => t.evento,
    }
}

/// "Los sábados a las 21".
fn cuando_es_la_batalla(t: &TablaBandos) -> String {
    let dia = DIAS[(t.dia - 1).clamp(0, 6) as usize];
    format!("Los {dia} {}", super::eventos::horario(&[t.hora]))
}

/// Lo que se lee en la ventana y en `/AYUDA`.
fn reglas(t: &TablaBandos) -> Vec<String> {
    vec![
        format!(
            "Suman para tu bando: cada muerte que paga de uno del otro, {}; ganarle a uno del otro una arena, {}; una batalla por equipos, {}; un evento, {}; y ganar un torneo, {}. Hasta {} por día.",
            t.muerte, t.arenas, t.equipos, t.evento, t.torneo, t.tope_diario
        ),
        format!(
            "{} hay batalla de bandos: todos los del Alba contra todos los del Ocaso. El que gana suma {} de una vez.",
            cuando_es_la_batalla(t),
            t.batalla
        ),
        format!(
            "La semana termina el lunes a la mañana. En el bando que gana, los que aportaron {} o más cobran {} monedas, estén o no conectados. Si empatan, {} para los dos.",
            t.minimo,
            miles(t.premio),
            miles(t.empate)
        ),
        "El bando que gana más semanas en la temporada les da un título a los suyos.".into(),
    ]
}

impl World {
    pub fn battle_leer_guerra(&mut self) {
        let f = ProfileFile::load(&self.paths.save("Battle/Estado.dat"));
        let n = |k: &str| f.get("BANDOS", k).trim().parse::<i32>().unwrap_or(0);
        if let Some(b) = &mut self.battle {
            b.guerra = Guerra {
                temporada: n("Temporada"),
                ganadas: [n("Ganadas1"), n("Ganadas2")],
                batalla: (n("SemanaBatalla"), [n("Batalla1"), n("Batalla2")]),
                cerrada: n("Cerrada"),
                ultima: [n("Ultima1"), n("Ultima2")],
            };
        }
    }

    fn battle_guardar_guerra(&self) {
        let Some(g) = self.battle.as_ref().map(|b| &b.guerra) else { return };
        self.battle_guardar_estado(
            "BANDOS",
            &[
                ("Temporada", g.temporada),
                ("Ganadas1", g.ganadas[0]),
                ("Ganadas2", g.ganadas[1]),
                ("SemanaBatalla", g.batalla.0),
                ("Batalla1", g.batalla.1[0]),
                ("Batalla2", g.batalla.1[1]),
                ("Cerrada", g.cerrada),
                ("Ultima1", g.ultima[0]),
                ("Ultima2", g.ultima[1]),
            ],
        );
    }

    /// `clave` mató o les ganó a `rivales`: suma `n` si alguno es del otro bando. Devuelve lo que se le
    /// cuenta ("3 puntos para el Alba"), o nada si no sumó.
    pub(super) fn battle_sumar_al_bando(&mut self, clave: &str, rivales: &[&str], n: i32) -> Option<String> {
        let hoy = self.battle_fechas();
        let b = self.battle.as_mut()?;
        let mio = b.bando_de(clave)?;
        if !rivales.iter().any(|r| b.bando_de(r) == Some(1 - mio)) {
            return None;
        }
        let tope = b.datos.bandos.tope_diario;
        let j = b.jugadores.get_mut(clave).filter(|j| !j.congelado)?;
        let entro = j.bando.aporte.sumar(hoy, n, tope);
        let puntos = if entro == 1 { "1 punto".to_string() } else { format!("{entro} puntos") };
        (entro > 0).then(|| format!("{puntos} para {}", el_bando(mio)))
    }

    /// El bando `e` ganó la batalla de la semana.
    pub(super) fn battle_batalla_de_bandos(&mut self, e: usize) -> i32 {
        let hoy = self.battle_fechas();
        let Some(b) = &mut self.battle else { return 0 };
        let n = b.datos.bandos.batalla;
        if b.guerra.batalla.0 != hoy.semana {
            b.guerra.batalla = (hoy.semana, [0; 2]);
        }
        b.guerra.batalla.1[e] += n;
        self.battle_guardar_guerra();
        n
    }

    /// Terminó la semana. Primero se paga y después se anota: si el proceso se corta en el medio, al
    /// arrancar se cierra otra vez y el que ya cobró no cobra de nuevo (`pagada`).
    pub(super) fn battle_cerrar_bandos(&mut self, semana: i32) {
        let hoy = self.battle_fechas();
        let Some(b) = &mut self.battle else { return };
        let puntos = b.bandos_puntos(semana);
        if puntos == [0; 2] || b.guerra.cerrada >= semana {
            return;
        }
        let t = b.datos.bandos.clone();
        let gano = mayor(puntos);
        let cobran: Vec<String> = b
            .jugadores
            .iter()
            .filter(|(c, j)| {
                j.en_ranking()
                    && j.bando.aporte.de_la_semana(semana) >= t.minimo
                    && b.bando_de(c).is_some_and(|e| gano.map_or(true, |g| g == e))
            })
            .map(|(c, _)| c.clone())
            .collect();
        let (monedas, motivo) = match gano {
            Some(e) => (t.premio, format!("{} ganó la semana de la guerra de bandos", el_bando(e))),
            None => (t.empate, "la guerra de bandos terminó empatada esta semana".to_string()),
        };
        for clave in &cobran {
            let Some(b) = &mut self.battle else { return };
            let j = b.jugador(clave);
            if j.bando.pagada < semana {
                j.bando.pagada = semana;
                self.battle_pagarle(clave, Cobro { monedas, premio: true, motivo: motivo.clone() });
            }
        }
        let Some(b) = &mut self.battle else { return };
        let mut ganadas = b.guerra.ganadas(hoy.temporada);
        if let Some(e) = gano {
            ganadas[e] += 1;
        }
        let g = &mut b.guerra;
        (g.temporada, g.ganadas, g.cerrada, g.ultima) = (hoy.temporada, ganadas, semana, puntos);
        self.battle_guardar_guerra();
        let como = match gano {
            Some(e) => format!("{} ganó la semana, {} a {}", el_bando(e), miles(puntos[e]), miles(puntos[1 - e])),
            None => format!("la semana terminó empatada en {}", miles(puntos[0])),
        };
        let premio = match cobran.len() {
            0 => String::new(),
            1 => format!(" Cobra uno, {} monedas.", miles(monedas)),
            n => format!(" Cobran {n}, {} monedas cada uno.", miles(monedas)),
        };
        self.battle_anunciar(&format!("guerra de bandos: {como}.{premio}"));
        let l = format!("{} semana {semana}: Alba {}, Ocaso {}. Cobraron {monedas}: {}", self.fecha_hora(), puntos[0], puntos[1], cobran.join(", "));
        self.append_log("Battle-Bandos.log", &[l]);
    }

    /// `/BANDO [ALBA|OCASO [SI]]`. Sin nada abre la ventana, y con `VER` la actualiza.
    pub(crate) fn battle_comando_bando(&mut self, ui: i16, args: &str) {
        let u = &self.users[ui as usize];
        if !u.cliente_nuevo || u.cliente_nuevo_version < VERSION_BATTLE_BANDOS {
            let m = "Para la guerra de bandos cerrá el juego y volvé a abrirlo: se actualiza solo.";
            self.write_console_msg(1, ui, m, font::INFO);
            return;
        }
        let v: Vec<&str> = args.split_whitespace().collect();
        match v[..] {
            [] => return self.battle_mandar_bandos(ui, true),
            [x] if igual(x, "VER") => return self.battle_mandar_bandos(ui, false),
            [x, ref resto @ ..] => {
                let seguro = resto.first().is_some_and(|s| igual(s, "SI") || igual(s, "SÍ"));
                let r = match BANDOS.iter().position(|b| igual(b, x)) {
                    Some(e) => self.battle_elegir_bando(ui, e, seguro),
                    None => Err("Va así: /BANDO ALBA o /BANDO OCASO.".into()),
                };
                let (m, f) = match r {
                    Ok(m) => (m, font::GUILD),
                    Err(m) => (m, font::INFO),
                };
                self.write_console_msg(1, ui, &m, f);
            }
        }
        self.battle_mandar_bandos(ui, false);
    }

    fn battle_elegir_bando(&mut self, ui: i16, e: usize, seguro: bool) -> Result<String, String> {
        let hoy = self.battle_fechas();
        if self.es_gm(ui) {
            return Err("Los GMs no eligen bando.".into());
        }
        if self.battle_partida_de(ui).is_some() {
            return Err("Primero terminá la partida.".into());
        }
        let clave = self.users[ui as usize].name.to_uppercase();
        let monedas = self.users[ui as usize].stats.gld;
        let Some(b) = &mut self.battle else { return Err(String::new()) };
        let (antes, t) = (b.bando_de(&clave), b.datos.bandos.clone());
        if antes == Some(e) {
            return Err(format!("Ya sos del {}.", BANDOS[e]));
        }
        if !b.bando_abierto(e, hoy, &clave) {
            return Err(format!("El {} ya tiene más gente: por ahora sólo se puede entrar al {}.", BANDOS[e], BANDOS[1 - e]));
        }
        if antes.is_some() {
            if !seguro {
                return Err(format!(
                    "Cambiarte de bando sale {} monedas y lo que aportaste se pierde. Si estás seguro: /BANDO {} SI.",
                    miles(t.cambio),
                    BANDOS[e].to_uppercase()
                ));
            }
            if monedas < t.cambio {
                return Err(format!("No te alcanzan las monedas: sale {} y tenés {}.", miles(t.cambio), miles(monedas)));
            }
        }
        let j = b.jugador(&clave);
        (j.bando.cual, j.bando.temporada, j.bando.desde) = (e as u8 + 1, hoy.temporada, hoy.dia);
        j.bando.aporte.vaciar();
        if antes.is_some() {
            self.battle_pagar(ui, t.cambio, &format!("se cambió al {}", BANDOS[e]));
        } else {
            self.battle_guardar_personaje(ui);
        }
        self.battle_avisar_adorno(ui);
        let l = format!("{} {clave} entró al {}", self.fecha_hora(), BANDOS[e]);
        self.append_log("Battle-Bandos.log", &[l]);
        Ok(format!("Sos del {}. Matar y ganarles a los del {} suma para la semana: con /BANDO ves cómo va.", BANDOS[e], BANDOS[1 - e]))
    }

    pub(super) fn battle_mandar_bandos(&mut self, ui: i16, abrir: bool) {
        let hoy = self.battle_fechas();
        let clave = self.users[ui as usize].name.to_uppercase();
        let gm = self.es_gm(ui);
        let Some(b) = &self.battle else { return };
        let t = &b.datos.bandos;
        let vacio = Bando::default();
        let mio = b.jugadores.get(&clave).map_or(&vacio, |j| &j.bando);
        let cual = mio.de(hoy.temporada);
        let aporte = if cual > 0 { mio.aporte.de_la_semana(hoy.semana) } else { 0 };
        let g = &b.guerra;
        let anterior = if g.cerrada > 0 && g.cerrada == hoy.semana - 1 {
            let u = g.ultima;
            match mayor(u) {
                Some(e) => format!("La semana pasada ganó {}, {} a {}.", el_bando(e), miles(u[e]), miles(u[1 - e])),
                None => format!("La semana pasada empataron en {}.", miles(u[0])),
            }
        } else {
            String::new()
        };
        // Lunes: la semana que empieza hoy termina en siete días.
        let dias = 7 - (hoy.dia + 3).rem_euclid(7);
        let p = PaqueteExtra::BattleBandos {
            abrir,
            propio: cual,
            puede: [0, 1].map(|e| !gm && cual != e as u8 + 1 && b.bando_abierto(e, hoy, &clave)),
            dias: dias as u8,
            puntos: b.bandos_puntos(hoy.semana),
            semanas: g.ganadas(hoy.temporada).map(|n| n.clamp(0, 255) as u8),
            miembros: b.bandos_activos(hoy, "").map(|n| n.clamp(0, i16::MAX as i32) as i16),
            aporte,
            hoy: mio.aporte.de_hoy(hoy.dia),
            tope: t.tope_diario,
            minimo: t.minimo,
            cambio: t.cambio,
            anterior,
            reglas: reglas(t),
            mejores: b.bandos_mejores(hoy.semana),
        };
        self.battle_extra(ui, &p);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_aporte() {
        let en = |dia| Fechas::del_dia(dia, 1);
        let lunes = 20_808; // 21/12/2026
        let mut a = Aporte::default();
        assert_eq!([40, 40, 5].map(|n| a.sumar(en(lunes), n, 60)), [40, 20, 0], "con el tope del día");
        assert_eq!(a.sumar(en(lunes + 1), 5, 60), 5);
        let s = en(lunes).semana;
        assert_eq!((a.de_la_semana(s), a.de_la_temporada(1), a.de_hoy(lunes + 1), a.de_hoy(lunes)), (65, 65, 5, 0));
        assert_eq!(Aporte::de(&a.texto()), a);
        // En la semana nueva todavía se sabe lo de la anterior.
        a.sumar(en(lunes + 7), 3, 60);
        assert_eq!((a.de_la_semana(s), a.de_la_semana(s + 1), a.de_la_semana(s + 2)), (65, 3, 0));
        a.vaciar();
        assert_eq!((a.de_la_semana(s + 1), a.de_la_temporada(1), a.sumar(en(lunes + 7), 90, 60)), (0, 0, 57));
        assert_eq!(Aporte::de("x,,3"), Aporte { semana: (3, 0), ..Default::default() });
    }

    #[test]
    fn los_lados_van_iguales() {
        let v = |t: &str| t.split_whitespace().map(String::from).collect::<Vec<_>>();
        assert_eq!(armar_bandos([v("A B C"), v("D E")], 20), [v("A B"), v("D E")], "el que llegó último queda afuera");
        assert_eq!(armar_bandos([v("A B C"), v("D E F")], 4), [v("A B"), v("D E")]);
        assert_eq!([[1, 3], [3, 1], [1, 2], [2, 1], [0, 0]].map(|h| faltan(3, h)), [
            "faltan 2 del Alba",
            "faltan 2 del Ocaso",
            "faltan 2 del Alba y 1 del Ocaso",
            "falta 1 del Alba y 2 del Ocaso",
            "faltan 3 del Alba y 3 del Ocaso"
        ]);
    }

    #[test]
    fn guardar_y_leer() {
        let b = Bando { cual: 2, temporada: 3, desde: 700, aporte: Aporte::de("3,50,100,20,700,5"), pagada: 99 };
        let mut f = ProfileFile::parse("");
        b.escribir(&mut f, "BATTLE");
        assert_eq!(Bando::leer(&f, "BATTLE"), b);
        assert_eq!((b.de(3), b.de(4)), (2, 0), "con otra temporada se elige otra vez");
        assert_eq!(Bando::leer(&ProfileFile::parse(""), "BATTLE"), Bando { aporte: Aporte::de(""), ..Default::default() });
        assert_eq!((mayor([3, 2]), mayor([2, 3]), mayor([2, 2])), (Some(0), Some(1), None));
    }
}
