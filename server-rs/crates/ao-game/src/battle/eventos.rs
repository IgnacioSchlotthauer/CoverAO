//! Los eventos (PLAN-BATTLEMAP 3.2 y D11, D-517): la bandera y la colina se juegan a las horas de
//! `[EVENTOS]`, turnándose, o cuando los lanza un GM. Unos minutos antes se abre la inscripción,
//! que es la cola de ese modo (`cola.rs`), y a la hora empieza con los que haya.

use super::cola::duracion;
use super::Battle;
use crate::clan::date_serial;
use crate::send::font;
use crate::world::World;
use ao_data::battle::{TablaBandos, TablaEquipos, TablaEventos};
use ao_protocol::battle::{Modo, EVENTO_BANDOS, SIN_EVENTO};
use ao_protocol::PaqueteExtra;

const DIA: i64 = 86_400;

/// El que está anunciado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evento {
    pub modo: Modo,
    /// Cuándo empieza, en segundos (`date_serial`).
    pub empieza: i64,
    /// Jugadores en total con los que empieza.
    pub minimo: i32,
    /// Es la batalla de la guerra de bandos (D-521): por equipos, con los lados ya armados.
    pub bandos: bool,
    /// Minutos antes en los que falta avisar, del mayor al menor.
    avisos: Vec<i32>,
    /// Ya es la hora y se avisó que falta gente.
    esperando: bool,
}

impl Evento {
    pub(super) fn nombre(&self) -> &'static str {
        if self.bandos { "Batalla de bandos" } else { self.modo.nombre() }
    }

    /// Lo que va detrás de `/COLA`.
    pub(super) fn clave(&self) -> &'static str {
        if self.bandos { "BANDOS" } else { self.modo.clave() }
    }
}

/// Si a `ahora` ya hay que anunciar el próximo del horario: cuál y a qué hora empieza.
fn del_horario(t: &TablaEventos, ahora: i64) -> Option<(Modo, i64)> {
    let (dia, k, empieza) = proximo(&t.horas, t.anotarse_min, ahora)?;
    // Un día antes uno y al otro día el otro, para que el de cada hora no sea siempre el mismo.
    let n = t.rotacion.len() as i64;
    Some((t.rotacion[(dia + k as i64).rem_euclid(n) as usize], empieza))
}

/// Si a `ahora` ya hay que anunciar la batalla de bandos, que es un día por semana: cuándo empieza.
fn de_bandos(t: &TablaBandos, antes_min: i32, ahora: i64) -> Option<i64> {
    // 1/1/1970, el día 0, fue jueves.
    let (_, _, empieza) = proximo(&[t.hora], antes_min, ahora).filter(|p| (p.0 + 3).rem_euclid(7) + 1 == t.dia as i64)?;
    Some(empieza)
}

/// La de `horas` que empieza dentro de los próximos `antes_min` minutos: día, cuál es y cuándo.
pub(super) fn proximo(horas: &[i32], antes_min: i32, ahora: i64) -> Option<(i64, usize, i64)> {
    let hoy = ahora.div_euclid(DIA);
    // El de la medianoche se anuncia el día anterior.
    [hoy, hoy + 1].into_iter().find_map(|dia| {
        let empieza = |h: i32| dia * DIA + h as i64 * 3600;
        let k = horas.iter().position(|h| (empieza(*h) - antes_min as i64 * 60..empieza(*h)).contains(&ahora))?;
        Some((dia, k, empieza(horas[k])))
    })
}

/// "a las 19 y a las 22".
pub(super) fn horario(horas: &[i32]) -> String {
    let v: Vec<String> = horas.iter().map(|h| if *h == 1 { "a la 1".into() } else { format!("a las {h}") }).collect();
    match v.split_last() {
        Some((u, resto)) if !resto.is_empty() => format!("{} y {u}", resto.join(", ")),
        _ => v.concat(),
    }
}

impl Battle {
    /// El evento anunciado, si es de ese modo.
    pub(super) fn evento_de(&self, m: Modo) -> Option<&Evento> {
        self.evento.as_ref().filter(|e| e.modo == m)
    }

    /// La tabla del modo, con el mínimo del evento si hay uno anunciado.
    pub(super) fn tabla_de(&self, m: Modo) -> TablaEquipos {
        let mut t = self.datos.tabla(m).clone();
        if let Some(e) = self.evento_de(m) {
            t.minimo = e.minimo;
        }
        t
    }

    pub(super) fn horario(&self) -> String {
        horario(&self.datos.eventos.horas)
    }
}

impl World {
    pub(super) fn battle_hora(&self) -> i64 {
        date_serial(&(self.clock)())
    }

    /// Cada segundo: anuncia el del horario, repite los avisos y suspende el que no juntó gente. De
    /// empezarlo se ocupa la cola.
    pub(super) fn battle_evento_segundo(&mut self) {
        let ahora = self.battle_hora();
        let Some(b) = &mut self.battle else { return };
        let Some(e) = &mut b.evento else {
            let antes = b.datos.eventos.anotarse_min;
            let bandos = de_bandos(&b.datos.bandos, antes, ahora).map(|empieza| (Modo::Equipos, empieza, true));
            let evento = del_horario(&b.datos.eventos, ahora).map(|(modo, empieza)| (modo, empieza, false));
            if let Some((modo, empieza, bandos)) = bandos.or(evento).filter(|e| e.1 != b.ultimo_evento) {
                b.ultimo_evento = empieza;
                let minimo = if bandos { b.datos.bandos.jugadores } else { b.datos.tabla(modo).minimo };
                self.battle_anunciar_evento(modo, empieza, minimo, bandos);
            }
            return;
        };
        let falta = e.empieza - ahora;
        let ya = e.avisos.iter().filter(|m| falta <= **m as i64 * 60).count();
        if ya > 0 {
            e.avisos.drain(..ya);
            if falta > 0 {
                let (modo, clave) = (e.nombre(), e.clave());
                let t = format!("{modo} en {}. Anotate en Partidas o con /COLA {clave}.", duracion(falta as u32));
                self.battle_anunciar(&t);
                self.battle_mandar_evento_a_todos();
            }
        }
    }

    /// Abre la inscripción.
    fn battle_anunciar_evento(&mut self, modo: Modo, empieza: i64, minimo: i32, bandos: bool) {
        let falta = (empieza - self.battle_hora()).max(0);
        let Some(b) = &mut self.battle else { return };
        let mut avisos = b.datos.eventos.avisos.clone();
        avisos.retain(|m| (*m as i64) * 60 < falta);
        avisos.sort_unstable_by_key(|m| -m);
        let e = Evento { modo, empieza, minimo, bandos, avisos, esperando: false };
        let (nombre, clave) = (e.nombre(), e.clave());
        b.evento = Some(e);
        let cuando = if falta > 0 { format!("en {}", duracion(falta as u32)) } else { "apenas se anoten los que hacen falta".into() };
        let por_lado = minimo / 2;
        let quienes = if bandos { ": el Alba contra el Ocaso," } else { "" };
        self.battle_anunciar(&format!(
            "¡Evento! {nombre}{quienes} {cuando}, desde {por_lado} contra {por_lado}. Anotate en Partidas o con /COLA {clave}."
        ));
        self.battle_mandar_evento_a_todos();
    }

    /// Ya no hay evento anunciado: empezó o se suspendió. Los que quedaron anotados salen de la
    /// cola, salvo que ese modo se juegue siempre.
    pub(super) fn battle_quitar_evento(&mut self, porque: &str) {
        let Some(b) = &mut self.battle else { return };
        let Some(e) = b.evento.take() else { return };
        if e.modo.es_evento() || e.bandos {
            let (quedan, salen) = std::mem::take(&mut b.colas.anotados).into_iter().partition(|a| a.modo != e.modo);
            b.colas.anotados = quedan;
            for n in salen.iter().flat_map(|a| &a.quienes) {
                let ui = self.usuario_conectado(n);
                if ui > 0 {
                    self.write_console_msg(1, ui, porque, font::GUILD);
                    self.battle_mandar_cola(ui, false);
                }
            }
        }
        self.battle_mandar_evento_a_todos();
    }

    /// Llegó la hora y `faltan` jugadores ("faltan 3 jugadores"): ¿se lo sigue esperando? `false`: se
    /// suspendió.
    pub(super) fn battle_evento_incompleto(&mut self, faltan: &str) -> bool {
        let ahora = self.battle_hora();
        let Some(b) = &mut self.battle else { return false };
        let espera = b.datos.eventos.espera_min;
        let Some(e) = &mut b.evento else { return false };
        let (nombre, clave) = (e.nombre(), e.clave());
        if ahora - e.empieza >= espera as i64 * 60 {
            self.battle_anunciar(&format!("{nombre}: se suspendió porque no se juntaron los que hacen falta."));
            self.battle_quitar_evento("Se suspendió el evento: ya no estás en la cola.");
            return false;
        }
        if !std::mem::replace(&mut e.esperando, true) {
            let t = format!("{nombre}: {faltan}. Se espera hasta {}. /COLA {clave}", duracion(espera as u32 * 60));
            self.battle_anunciar(&t);
        }
        true
    }

    fn battle_paquete_evento(&self) -> Option<PaqueteExtra> {
        let b = self.battle.as_ref()?;
        let (modo, segundos, minimo) = b.evento.as_ref().map_or((SIN_EVENTO, 0, 0), |e| {
            let falta = (e.empieza - self.battle_hora()).clamp(0, i16::MAX as i64);
            (if e.bandos { EVENTO_BANDOS } else { e.modo as u8 }, falta as i16, e.minimo.clamp(0, 255) as u8)
        });
        Some(PaqueteExtra::BattleEvento { modo, segundos, minimo, horario: b.horario() })
    }

    /// Para el que entra.
    pub(super) fn battle_mandar_evento(&mut self, ui: i16) {
        if let Some(p) = self.battle_paquete_evento() {
            self.battle_extra(ui, &p);
        }
    }

    fn battle_mandar_evento_a_todos(&mut self) {
        let Some(p) = self.battle_paquete_evento() else { return };
        for ui in 1..=self.last_user {
            if self.users[ui as usize].flags.user_logged {
                self.battle_extra(ui, &p);
            }
        }
    }

    /// `/BATTLE EVENTO [BANDERA|COLINA|EQUIPOS|BANDOS [jugadores] [minutos] | CANCELAR]`.
    pub(super) fn battle_gm_evento(&mut self, args: &[&str], gm: &str) -> String {
        const VA_ASI: &str =
            "Va así: /BATTLE EVENTO BANDERA (o COLINA, EQUIPOS o BANDOS), y si querés, con cuántos jugadores en total y en cuántos minutos. Para suspenderlo, /BATTLE EVENTO CANCELAR.";
        let Some(b) = &self.battle else { return String::new() };
        let datos = b.datos.clone();
        let que = args.first().map(|x| x.to_uppercase()).unwrap_or_default();
        if que == "CANCELAR" {
            let Some(e) = &b.evento else { return "No hay ningún evento anunciado.".into() };
            let nombre = e.nombre();
            self.battle_log_gm(gm, &format!("suspendió: {nombre}"));
            self.battle_anunciar(&format!("{nombre}: suspendida por un GM."));
            self.battle_quitar_evento("Un GM suspendió el evento: ya no estás en la cola.");
            return format!("Suspendiste: {nombre}.");
        }
        if que.is_empty() {
            let ahora = self.battle_hora();
            let hay = b.evento.as_ref().map(|e| {
                let falta = (e.empieza - ahora).max(0);
                let cuando = if falta > 0 { format!("empieza en {}", duracion(falta as u32)) } else { "espera jugadores".into() };
                format!("{}: {cuando}, con {} o más. ", e.nombre(), e.minimo)
            });
            return format!("{}Los del horario se juegan {}. {VA_ASI}", hay.unwrap_or_default(), b.horario());
        }
        let bandos = que == "BANDOS";
        let modo = Modo::DE_EQUIPOS.into_iter().find(|m| m.clave() == que).or(bandos.then_some(Modo::Equipos));
        let Some(modo) = modo else { return VA_ASI.into() };
        if let Some(e) = &b.evento {
            return format!("Ya hay uno anunciado: {}. Primero /BATTLE EVENTO CANCELAR.", e.nombre());
        }
        if b.partidas.iter().any(|p| p.modo == modo && modo.es_evento()) {
            return format!("{}: ya se está jugando.", modo.nombre());
        }
        let t = datos.tabla(modo);
        let numero = |i: usize, si_no: i32| args.get(i).map_or(Some(si_no), |x| x.parse::<i32>().ok());
        let (Some(minimo), Some(minutos)) = (numero(1, if bandos { datos.bandos.jugadores } else { t.minimo }), numero(2, datos.eventos.gm_min)) else { return VA_ASI.into() };
        if minimo < 2 || minimo % 2 != 0 || minimo > t.maximo {
            return format!("Los jugadores van en total, de a dos y hasta {}: por ejemplo 2, 4 o 6.", t.maximo);
        }
        if !(0..=60).contains(&minutos) {
            return "Los minutos van de 0 a 60.".into();
        }
        let nombre = if bandos { "Batalla de bandos" } else { modo.nombre() };
        self.battle_log_gm(gm, &format!("lanzó: {nombre} con {minimo} en {minutos} min"));
        self.battle_anunciar_evento(modo, self.battle_hora() + minutos as i64 * 60, minimo, bandos);
        format!("Lanzaste: {nombre}, con {minimo} jugadores o más.")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tabla() -> TablaEventos {
        TablaEventos {
            horas: vec![0, 19, 22],
            rotacion: vec![Modo::Bandera, Modo::Colina],
            anotarse_min: 10,
            avisos: vec![5, 1],
            espera_min: 5,
            gm_min: 5,
        }
    }

    #[test]
    fn a_la_hora() {
        let t = tabla();
        let (dia, h) = (100 * DIA, 3600);
        // De 10 minutos antes hasta un segundo antes.
        assert_eq!(del_horario(&t, dia + 19 * h - 601), None);
        for s in [600, 1] {
            assert_eq!(del_horario(&t, dia + 19 * h - s), Some((Modo::Colina, dia + 19 * h)));
        }
        assert_eq!(del_horario(&t, dia + 19 * h), None);
        assert_eq!(del_horario(&t, dia + 22 * h - 60), Some((Modo::Bandera, dia + 22 * h)));
        // Al otro día, al revés.
        assert_eq!(del_horario(&t, dia + DIA + 19 * h - 60), Some((Modo::Bandera, dia + DIA + 19 * h)));
        // El de la medianoche se anuncia la noche anterior.
        assert_eq!(del_horario(&t, dia + DIA - 60), Some((Modo::Colina, dia + DIA)));
    }

    #[test]
    fn la_batalla_de_los_sabados() {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        let t = ao_data::battle::BattleDat::load(&ao_data::paths::DataPaths::new(&raiz, &raiz)).unwrap().bandos;
        // 26/12/2026 es sábado: 20.813 días desde 1970.
        let sabado = 20_813 * DIA + 21 * 3600;
        assert_eq!((t.dia, t.hora), (6, 21));
        assert_eq!([601, 600, 1, 0].map(|s| de_bandos(&t, 10, sabado - s)), [None, Some(sabado), Some(sabado), None]);
        assert_eq!(de_bandos(&t, 10, sabado + DIA - 60), None, "el domingo no");
    }

    #[test]
    fn el_horario_escrito() {
        assert_eq!(horario(&[19, 22]), "a las 19 y a las 22");
        assert_eq!((horario(&[1]), horario(&[])), ("a la 1".to_string(), String::new()));
        assert_eq!(horario(&[1, 15, 21]), "a la 1, a las 15 y a las 21");
    }
}
