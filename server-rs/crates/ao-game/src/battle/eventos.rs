//! Los eventos (PLAN-BATTLEMAP 3.2 y D11, D-517): la bandera y la colina se juegan a las horas de
//! `[EVENTOS]`, turnándose, o cuando los lanza un GM. Unos minutos antes se abre la inscripción,
//! que es la cola de ese modo (`cola.rs`), y a la hora empieza con los que haya.

use super::cola::duracion;
use super::Battle;
use crate::clan::date_serial;
use crate::send::font;
use crate::world::World;
use ao_data::battle::{TablaEquipos, TablaEventos};
use ao_protocol::battle::{Modo, SIN_EVENTO};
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
    /// Minutos antes en los que falta avisar, del mayor al menor.
    avisos: Vec<i32>,
    /// Ya es la hora y se avisó que falta gente.
    esperando: bool,
}

/// Si a `ahora` ya hay que anunciar el próximo del horario: cuál y a qué hora empieza.
fn del_horario(t: &TablaEventos, ahora: i64) -> Option<(Modo, i64)> {
    let (dia, k, empieza) = proximo(&t.horas, t.anotarse_min, ahora)?;
    // Un día antes uno y al otro día el otro, para que el de cada hora no sea siempre el mismo.
    let n = t.rotacion.len() as i64;
    Some((t.rotacion[(dia + k as i64).rem_euclid(n) as usize], empieza))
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
            let toca = del_horario(&b.datos.eventos, ahora).filter(|(_, empieza)| *empieza != b.ultimo_evento);
            if let Some((modo, empieza)) = toca {
                b.ultimo_evento = empieza;
                let minimo = b.datos.tabla(modo).minimo;
                self.battle_anunciar_evento(modo, empieza, minimo);
            }
            return;
        };
        let falta = e.empieza - ahora;
        let ya = e.avisos.iter().filter(|m| falta <= **m as i64 * 60).count();
        if ya > 0 {
            e.avisos.drain(..ya);
            if falta > 0 {
                let (modo, clave) = (e.modo.nombre(), e.modo.clave());
                let t = format!("{modo} en {}. Anotate en Partidas o con /COLA {clave}.", duracion(falta as u32));
                self.battle_anunciar(&t);
                self.battle_mandar_evento_a_todos();
            }
        }
    }

    /// Abre la inscripción.
    fn battle_anunciar_evento(&mut self, modo: Modo, empieza: i64, minimo: i32) {
        let falta = (empieza - self.battle_hora()).max(0);
        let Some(b) = &mut self.battle else { return };
        let mut avisos = b.datos.eventos.avisos.clone();
        avisos.retain(|m| (*m as i64) * 60 < falta);
        avisos.sort_unstable_by_key(|m| -m);
        b.evento = Some(Evento { modo, empieza, minimo, avisos, esperando: false });
        let cuando = if falta > 0 { format!("en {}", duracion(falta as u32)) } else { "apenas se anoten los que hacen falta".into() };
        let por_lado = minimo / 2;
        self.battle_anunciar(&format!(
            "¡Evento! {} {cuando}, desde {por_lado} contra {por_lado}. Anotate en Partidas o con /COLA {}.",
            modo.nombre(),
            modo.clave()
        ));
        self.battle_mandar_evento_a_todos();
    }

    /// Ya no hay evento anunciado: empezó o se suspendió. Los que quedaron anotados salen de la
    /// cola, salvo que ese modo se juegue siempre.
    pub(super) fn battle_quitar_evento(&mut self, porque: &str) {
        let Some(b) = &mut self.battle else { return };
        let Some(e) = b.evento.take() else { return };
        if e.modo.es_evento() {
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

    /// A la hora y con `hay` anotados de los que hacen falta: ¿se lo sigue esperando? `false`: se
    /// suspendió.
    pub(super) fn battle_evento_incompleto(&mut self, hay: usize) -> bool {
        let ahora = self.battle_hora();
        let Some(b) = &mut self.battle else { return false };
        let espera = b.datos.eventos.espera_min;
        let Some(e) = &mut b.evento else { return false };
        let nombre = e.modo.nombre();
        if ahora - e.empieza >= espera as i64 * 60 {
            self.battle_anunciar(&format!("{nombre}: se suspendió porque no se juntaron los que hacen falta."));
            self.battle_quitar_evento("Se suspendió el evento: ya no estás en la cola.");
            return false;
        }
        if !std::mem::replace(&mut e.esperando, true) {
            let faltan = (e.minimo as usize).saturating_sub(hay);
            let faltan = if faltan == 1 { "falta un jugador".to_string() } else { format!("faltan {faltan} jugadores") };
            let t = format!("{nombre}: {faltan}. Se espera hasta {}. /COLA {}", duracion(espera as u32 * 60), e.modo.clave());
            self.battle_anunciar(&t);
        }
        true
    }

    fn battle_paquete_evento(&self) -> Option<PaqueteExtra> {
        let b = self.battle.as_ref()?;
        let (modo, segundos, minimo) = b.evento.as_ref().map_or((SIN_EVENTO, 0, 0), |e| {
            let falta = (e.empieza - self.battle_hora()).clamp(0, i16::MAX as i64);
            (e.modo as u8, falta as i16, e.minimo.clamp(0, 255) as u8)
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

    /// `/BATTLE EVENTO [BANDERA|COLINA|EQUIPOS [jugadores] [minutos] | CANCELAR]`.
    pub(super) fn battle_gm_evento(&mut self, args: &[&str], gm: &str) -> String {
        const VA_ASI: &str =
            "Va así: /BATTLE EVENTO BANDERA (o COLINA, o EQUIPOS), y si querés, con cuántos jugadores en total y en cuántos minutos. Para suspenderlo, /BATTLE EVENTO CANCELAR.";
        let Some(b) = &self.battle else { return String::new() };
        let datos = b.datos.clone();
        let que = args.first().map(|x| x.to_uppercase()).unwrap_or_default();
        if que == "CANCELAR" {
            let Some(e) = &b.evento else { return "No hay ningún evento anunciado.".into() };
            let nombre = e.modo.nombre();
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
                format!("{}: {cuando}, con {} o más. ", e.modo.nombre(), e.minimo)
            });
            return format!("{}Los del horario se juegan {}. {VA_ASI}", hay.unwrap_or_default(), b.horario());
        }
        let Some(modo) = Modo::DE_EQUIPOS.into_iter().find(|m| m.clave() == que) else { return VA_ASI.into() };
        if let Some(e) = &b.evento {
            return format!("Ya hay uno anunciado: {}. Primero /BATTLE EVENTO CANCELAR.", e.modo.nombre());
        }
        if b.partidas.iter().any(|p| p.modo == modo && modo.es_evento()) {
            return format!("{}: ya se está jugando.", modo.nombre());
        }
        let t = datos.tabla(modo);
        let numero = |i: usize, si_no: i32| args.get(i).map_or(Some(si_no), |x| x.parse::<i32>().ok());
        let (Some(minimo), Some(minutos)) = (numero(1, t.minimo), numero(2, datos.eventos.gm_min)) else { return VA_ASI.into() };
        if minimo < 2 || minimo % 2 != 0 || minimo > t.maximo {
            return format!("Los jugadores van en total, de a dos y hasta {}: por ejemplo 2, 4 o 6.", t.maximo);
        }
        if !(0..=60).contains(&minutos) {
            return "Los minutos van de 0 a 60.".into();
        }
        self.battle_log_gm(gm, &format!("lanzó: {} con {minimo} en {minutos} min", modo.nombre()));
        self.battle_anunciar_evento(modo, self.battle_hora() + minutos as i64 * 60, minimo);
        format!("Lanzaste: {}, con {minimo} jugadores o más.", modo.nombre())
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
    fn el_horario_escrito() {
        assert_eq!(horario(&[19, 22]), "a las 19 y a las 22");
        assert_eq!((horario(&[1]), horario(&[])), ("a la 1".to_string(), String::new()));
        assert_eq!(horario(&[1, 15, 21]), "a la 1, a las 15 y a las 21");
    }
}
