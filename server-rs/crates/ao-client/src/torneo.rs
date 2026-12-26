//! C-231: los torneos del battle (D-519). La ventana (`/TORNEO` o desde "Partidas") muestra la
//! inscripción con los anotados y, cuando empieza, la llave con el resultado de cada pelea. Todo sale
//! de `PaqueteExtra::BattleTorneo`.

use crate::app::{App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO, O_TEXTO, O_TITULO};
use crate::partidas::reloj;
use crate::ui::{r, Alin, Trazo, R};
use ao_protocol::battle::{estado_torneo as estado, miles, nombre_ronda, torneo_propio as propio, CruceTorneo, NINGUNO, SIN_RESULTADO};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

/// Con la ventana abierta se vuelve a pedir cada tantos segundos.
const REFRESCO: f64 = 5.0;
const GANO: Color = Color::new(1.0, 0.86, 0.35, 1.0);
const JUGANDO: Color = Color::new(0.45, 1.0, 0.55, 1.0);

/// Lo último que se supo.
#[derive(Debug, Clone, PartialEq)]
pub struct Torneo {
    pub estado: u8,
    pub propio: u8,
    segundos: i16,
    pub inscripcion: i32,
    /// Lo que se lleva el campeón.
    pub pozo: i32,
    pub minimo: u8,
    pub cupos: u8,
    pub horario: String,
    pub anotados: Vec<String>,
    pub cruces: Vec<CruceTorneo>,
    llego: f64,
}

/// La ventana abierta.
#[derive(Debug, Clone)]
pub struct VTorneo {
    /// Cuándo se pidió por última vez.
    pedido: f64,
}

/// Un lugar de la llave: el cruce que ya se conoce, o uno por jugarse.
#[derive(Debug, Clone, PartialEq)]
struct Lugar<'a> {
    cruce: Option<&'a CruceTorneo>,
    columna: usize,
    /// El medio, de 0 (arriba) a 1 (abajo).
    centro: f32,
}

impl Torneo {
    pub fn nuevo(p: PaqueteExtra, ahora: f64) -> Option<(bool, Self)> {
        let PaqueteExtra::BattleTorneo {
            abrir,
            estado,
            propio,
            segundos,
            inscripcion,
            pozo,
            minimo,
            cupos,
            horario,
            anotados,
            cruces,
        } = p
        else {
            return None;
        };
        let t = Self { estado, propio, segundos, inscripcion, pozo, minimo, cupos, horario, anotados, cruces, llego: ahora };
        Some((abrir, t))
    }

    pub fn faltan(&self, ahora: f64) -> i32 {
        (self.segundos as f64 - (ahora - self.llego)).ceil().max(0.0) as i32
    }

    fn de_la_ronda(&self, ronda: u8) -> Vec<&CruceTorneo> {
        self.cruces.iter().filter(|c| c.ronda == ronda).collect()
    }

    /// La última ronda que se armó y cómo se llama.
    fn ronda(&self) -> (u8, &'static str) {
        let u = self.cruces.iter().map(|c| c.ronda).max().unwrap_or(0);
        (u, nombre_ronda(self.de_la_ronda(u).len()))
    }

    fn campeon(&self) -> Option<&str> {
        let c = self.cruces.last().filter(|_| self.estado == estado::TERMINADO)?;
        c.nombres.get(c.gano as usize).map(String::as_str)
    }

    /// Cuántas rondas tiene la llave entera.
    fn rondas(&self) -> usize {
        self.de_la_ronda(1).len().next_power_of_two().trailing_zeros() as usize + 1
    }

    /// Todos los lugares de la llave, también los que falta jugar.
    fn llave(&self) -> Vec<Lugar<'_>> {
        let n = self.de_la_ronda(1).len();
        if n == 0 {
            return Vec::new();
        }
        (0..self.rondas())
            .flat_map(|k| {
                let hay = self.de_la_ronda(k as u8 + 1);
                let lugares = (n >> k).max(1);
                (0..lugares).map(move |j| Lugar {
                    cruce: hay.get(j).copied(),
                    columna: k,
                    centro: (j as f32 + 0.5) / lugares as f32,
                })
            })
            .collect()
    }

    /// El renglón de debajo de la barra, para el que juega.
    pub fn cartel(&self, nombre: &str, ahora: f64) -> Option<String> {
        if self.propio != propio::ADENTRO {
            return None;
        }
        match self.estado {
            estado::INSCRIPCION => Some(format!("Torneo: empieza en {}", reloj(self.faltan(ahora)))),
            estado::EN_JUEGO => {
                let (u, ronda) = self.ronda();
                let mio = self.de_la_ronda(u).into_iter().find(|c| c.nombres.iter().any(|n| n.eq_ignore_ascii_case(nombre)))?;
                let rival = mio.nombres.iter().find(|n| !n.eq_ignore_ascii_case(nombre)).filter(|n| !n.is_empty());
                Some(match rival {
                    Some(n) if mio.gano == SIN_RESULTADO => format!("Torneo, {ronda}: te toca contra {n}"),
                    _ => "Torneo: ya pasaste, esperá a los demás".into(),
                })
            }
            _ => None,
        }
    }

    /// Título y explicación, para "Partidas" y para arriba de la ventana.
    fn textos(&self, ahora: f64) -> (String, String) {
        let sale = if self.inscripcion > 0 { format!("Sale {} monedas", miles(self.inscripcion)) } else { "Es gratis".into() };
        match self.estado {
            estado::INSCRIPCION => (
                format!("Torneo: empieza en {}. Anotados: {} de {}.", reloj(self.faltan(ahora)), self.anotados.len(), self.cupos),
                format!("{sale} y el campeón se lleva {}. Hacen falta {}: si no se juntan, se devuelve.", miles(self.pozo), self.minimo),
            ),
            estado::EN_JUEGO => {
                (format!("Torneo en juego: {}.", self.ronda().1), format!("El campeón se lleva {} monedas.", miles(self.pozo)))
            }
            e => {
                let t = match self.campeon() {
                    Some(n) => format!("{n} ganó el último torneo."),
                    None if e == estado::TERMINADO => "El último torneo terminó sin campeón.".into(),
                    None => "Torneo de 1 contra 1".to_string(),
                };
                let cuando = if self.horario.is_empty() { "Los lanza un GM".into() } else { format!("Todos los días {}", self.horario) };
                (t, format!("{cuando}. {sale} y el campeón se lleva el pozo."))
            }
        }
    }
}

impl App {
    pub fn recibir_torneo(&mut self, p: PaqueteExtra) {
        let Some((abrir, t)) = Torneo::nuevo(p, get_time()) else { return };
        if abrir && self.v.torneo.is_none() {
            self.v.torneo = Some(VTorneo { pedido: get_time() });
            self.v.al_frente(Vid::Torneo);
        }
        self.battle.torneo = Some(t);
    }

    /// El torneo dentro de la ventana "Partidas".
    pub(crate) fn pa_torneo(&mut self, a: R, ahora: f64) {
        let Some(t) = self.battle.torneo.clone() else { return };
        let vivo = [estado::INSCRIPCION, estado::EN_JUEGO].contains(&t.estado);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(a, if vivo { O_TITULO } else { O_DORADO });
        let (titulo, abajo) = t.textos(ahora);
        let w = a.w - 150.0;
        self.ui.texto_caja(&titulo, r(a.x + 10.0, a.y + 5.0, w, 18.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
        for (i, l) in self.ui.envolver(&abajo, w, 12.0).iter().take(2).enumerate() {
            let c = r(a.x + 10.0, a.y + 23.0 + i as f32 * 15.0, w, 15.0);
            self.ui.texto_caja(l, c, Alin::Izq, 12.0, O_TEXTO, false, Trazo::Sombra);
        }
        let b = r(a.x + a.w - 134.0, a.y + 16.0, 124.0, 26.0);
        let texto = if t.estado == estado::INSCRIPCION && t.propio == propio::AFUERA { "Ver y anotarme" } else { "Ver torneo" };
        if self.ui.boton_oscuro(b, texto, true) {
            self.son.wav_nombre("click", 0);
            self.comando_extra("TORNEO");
        }
    }

    pub fn v_torneo(&mut self) {
        let Some(mut v) = self.v.torneo.take() else { return };
        let ahora = get_time();
        if ahora - v.pedido > REFRESCO {
            v.pedido = ahora;
            self.comando_extra("TORNEO VER");
        }
        let a = r(50.0, 14.0, 700.0, 572.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Torneo de 1 contra 1");
        let (x, w) = (a.x + 18.0, a.w - 36.0);
        if let Some(t) = self.battle.torneo.clone() {
            let (titulo, abajo) = t.textos(ahora);
            self.ui.texto_caja(&titulo, r(x, y0, w, 18.0), Alin::Centro, 14.0, O_TITULO, true, Trazo::Sombra);
            self.ui.texto_caja(&abajo, r(x, y0 + 19.0, w, 16.0), Alin::Centro, 12.0, O_TEXTO, false, Trazo::Sombra);
            let caja = r(x, y0 + 44.0, w, a.y + a.h - 58.0 - (y0 + 44.0));
            self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.40));
            self.ui.borde(caja, O_DORADO);
            if t.cruces.is_empty() {
                self.pinta_anotados(caja, &t);
            } else {
                self.pinta_llave(caja, &t);
            }
            self.pie_torneo(r(x, a.y + a.h - 48.0, w, 28.0), &t);
        }
        self.fin_oscuro();
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            return;
        }
        // Se cierra sola al empezar una pelea.
        self.v.torneo = Some(v);
    }

    /// Cómo se juega y quiénes están.
    fn pinta_anotados(&self, a: R, t: &Torneo) {
        let reglas = "Se juega por eliminación: cada pelea es al mejor de tres rondas en una arena, sin Elo, y el que pierde queda afuera. Quedate en la base o en el Coliseo, vivo y sin pelear: cuando te toca, vas directo.";
        let mut y = a.y + 10.0;
        for l in self.ui.envolver(reglas, a.w - 24.0, 12.0) {
            self.ui.texto_caja(&l, r(a.x + 12.0, y, a.w - 24.0, 16.0), Alin::Izq, 12.0, O_TEXTO, false, Trazo::Sombra);
            y += 16.0;
        }
        y += 10.0;
        let titulo = match t.anotados.len() {
            _ if t.estado != estado::INSCRIPCION => return,
            0 => "Todavía no se anotó nadie".to_string(),
            n => format!("Anotados: {n}"),
        };
        self.ui.texto_caja(&titulo, r(a.x + 12.0, y, a.w - 24.0, 18.0), Alin::Izq, 13.0, O_TITULO, true, Trazo::Sombra);
        y += 24.0;
        const COLUMNAS: usize = 4;
        let w = (a.w - 24.0) / COLUMNAS as f32;
        for (i, n) in t.anotados.iter().enumerate() {
            let c = r(a.x + 12.0 + (i % COLUMNAS) as f32 * w, y + (i / COLUMNAS) as f32 * 22.0, w - 6.0, 20.0);
            let mio = n.eq_ignore_ascii_case(&self.user.nombre);
            self.ui.rect(c, Color::new(1.0, 1.0, 1.0, if mio { 0.12 } else { 0.05 }));
            let s = self.ui.acortar(n, c.w - 12.0, 12.0);
            self.ui.texto_caja(&s, r(c.x + 6.0, c.y, c.w - 12.0, c.h), Alin::Izq, 12.0, if mio { O_TITULO } else { O_TEXTO }, mio, Trazo::Sombra);
        }
    }

    fn pinta_llave(&self, a: R, t: &Torneo) {
        const TITULO: f32 = 22.0;
        let (rondas, primeros) = (t.rondas(), t.de_la_ronda(1).len().max(1));
        let paso = (a.w - 16.0) / rondas as f32;
        let (alto, y0) = (a.h - TITULO - 10.0, a.y + TITULO + 4.0);
        // Dos renglones por pelea, tan altos como entren.
        let fila = ((alto / primeros as f32 - 4.0) / 2.0).clamp(9.0, 17.0);
        let tam = (fila - 3.0).clamp(8.0, 12.0);
        let ancho = (paso - 22.0).min(190.0);
        let gris = Color::new(0.55, 0.46, 0.30, 0.8);
        for k in 0..rondas {
            let n = nombre_ronda((primeros >> k).max(1));
            let c = r(a.x + 8.0 + k as f32 * paso, a.y + 5.0, ancho, 16.0);
            let mut t = n.to_string();
            t[..1].make_ascii_uppercase();
            self.ui.texto_caja(&t, c, Alin::Centro, 12.0, O_APAGADO, true, Trazo::Sombra);
        }
        let mut anterior: Vec<R> = Vec::new();
        for k in 0..rondas {
            let mut cajas = Vec::new();
            for (j, l) in t.llave().into_iter().filter(|l| l.columna == k).enumerate() {
                let c = r(a.x + 8.0 + k as f32 * paso, y0 + l.centro * alto - fila, ancho, fila * 2.0);
                // De las dos peleas de las que sale.
                for b in anterior.iter().skip(j * 2).take(2) {
                    let (desde, medio) = (b.y + b.h / 2.0, c.x - 11.0);
                    let hasta = c.y + c.h / 2.0;
                    self.ui.rect(r(b.x + b.w, desde, medio - b.x - b.w, 1.0), gris);
                    self.ui.rect(r(medio, desde.min(hasta), 1.0, (desde - hasta).abs() + 1.0), gris);
                    self.ui.rect(r(medio, hasta, c.x - medio, 1.0), gris);
                }
                self.pinta_cruce(c, fila, tam, l.cruce);
                cajas.push(c);
            }
            anterior = cajas;
        }
    }

    fn pinta_cruce(&self, c: R, fila: f32, tam: f32, x: Option<&CruceTorneo>) {
        self.ui.rect(c, Color::new(0.10, 0.07, 0.05, 0.95));
        self.ui.borde(c, if x.is_some_and(|x| x.jugando) { JUGANDO } else { Color::new(0.45, 0.36, 0.22, 1.0) });
        let Some(x) = x else { return };
        for k in 0..2 {
            let f = r(c.x + 5.0, c.y + k as f32 * fila, c.w - 10.0, fila);
            let (n, paso) = (&x.nombres[k], x.gano == k as u8);
            let mio = !n.is_empty() && n.eq_ignore_ascii_case(&self.user.nombre);
            if mio {
                self.ui.rect(r(c.x + 1.0, f.y + 1.0, c.w - 2.0, fila - 2.0), Color::new(1.0, 1.0, 1.0, 0.12));
            }
            let color = match x.gano {
                _ if paso => GANO,
                SIN_RESULTADO if !n.is_empty() => O_TEXTO,
                _ => O_APAGADO,
            };
            let solo = n.is_empty() && x.gano != SIN_RESULTADO && x.gano != NINGUNO;
            let n = if solo { "sin rival" } else { n };
            let s = self.ui.acortar(n, f.w - 16.0, tam);
            self.ui.texto_caja(&s, f, Alin::Izq, tam, color, paso, Trazo::Sombra);
            if x.puntos != [0; 2] {
                self.ui.texto_caja(&x.puntos[k].to_string(), f, Alin::Der, tam, color, paso, Trazo::Sombra);
            }
        }
    }

    fn pie_torneo(&mut self, a: R, t: &Torneo) {
        let nota = match (t.estado, t.propio) {
            (estado::INSCRIPCION, propio::ADENTRO) => "Estás anotado. Si te vas antes de que empiece, se te devuelve.",
            (estado::EN_JUEGO, propio::ADENTRO) => "Seguís en carrera: no te vayas lejos.",
            (_, propio::ELIMINADO) => "Quedaste afuera. ¡La próxima!",
            (_, propio::CAMPEON) => "¡Lo ganaste vos!",
            _ => "",
        };
        self.ui.texto_caja(nota, r(a.x, a.y, a.w - 180.0, a.h), Alin::Izq, 13.0, O_TITULO, false, Trazo::Sombra);
        if t.estado != estado::INSCRIPCION {
            return;
        }
        let (texto, cmd) = match t.propio {
            propio::ADENTRO => ("Borrarme".to_string(), "TORNEO SALIR"),
            _ if t.inscripcion == 0 => ("Anotarme gratis".to_string(), "TORNEO ANOTARME"),
            _ => (format!("Anotarme: {} monedas", miles(t.inscripcion)), "TORNEO ANOTARME"),
        };
        if self.ui.boton_oscuro(r(a.x + a.w - 172.0, a.y, 172.0, a.h), &texto, true) {
            self.son.wav_nombre("click", 0);
            self.comando_extra(cmd);
        }
    }
}

/// `torneo [estado] [anotados]` de la demostración: con datos de mentira.
pub fn demo(app: &mut App, arg: &str) {
    app.battle.activo = true;
    let n: Vec<usize> = arg.split_whitespace().filter_map(|x| x.parse().ok()).collect();
    app.recibir_torneo(de_mentira(n.first().copied().unwrap_or(1) as u8, n.get(1).copied().unwrap_or(13), &app.user.nombre));
    if let Some(v) = app.v.torneo.as_mut() {
        v.pedido = f64::MAX;
    }
}

fn de_mentira(e: u8, n: usize, yo: &str) -> PaqueteExtra {
    let anotados: Vec<String> = (0..n).map(|i| if i == 2 { yo.to_string() } else { format!("Personaje {}", i + 1) }).collect();
    let peleas = n.next_power_of_two() / 2;
    let mut cruces = Vec::new();
    if e >= estado::EN_JUEGO {
        for j in 0..peleas {
            let nombres = [j, peleas + j].map(|i| anotados.get(i).cloned().unwrap_or_default());
            let solo = nombres[1].is_empty();
            let jugado = solo || j % 3 != 1 || e == estado::TERMINADO;
            cruces.push(CruceTorneo {
                ronda: 1,
                nombres,
                puntos: if solo { [0; 2] } else { [if jugado { 2 } else { 1 }, 1] },
                jugando: !jugado,
                gano: if jugado { 0 } else { SIN_RESULTADO },
            });
        }
        let mut ronda = 1;
        while e == estado::TERMINADO && peleas >> ronda > 0 {
            let pasan: Vec<String> = cruces.iter().filter(|c| c.ronda == ronda).map(|c| c.nombres[c.gano as usize].clone()).collect();
            ronda += 1;
            for p in pasan.chunks(2) {
                cruces.push(CruceTorneo { ronda, nombres: [p[0].clone(), p[1].clone()], puntos: [0, 2], jugando: false, gano: 1 });
            }
        }
    }
    PaqueteExtra::BattleTorneo {
        abrir: true,
        estado: e,
        propio: if e == estado::NADA { propio::AFUERA } else { propio::ADENTRO },
        segundos: 252,
        inscripcion: 100,
        pozo: n as i32 * 90,
        minimo: 4,
        cupos: 16,
        horario: "a las 20".into(),
        anotados: if e == estado::NADA { vec![] } else { anotados },
        cruces,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(e: u8, n: usize) -> Torneo {
        Torneo::nuevo(de_mentira(e, n, "Ana"), 100.0).unwrap().1
    }

    #[test]
    fn la_llave_entera() {
        let x = t(estado::EN_JUEGO, 13);
        assert_eq!((x.rondas(), x.llave().len()), (4, 15));
        assert_eq!(x.llave().iter().filter(|l| l.cruce.is_some()).count(), 8);
        assert_eq!((x.llave()[0].centro, x.llave()[14].centro), (0.0625, 0.5));
        // Cada pelea queda en el medio de las dos de las que sale.
        let l = x.llave();
        assert_eq!((l[0].centro + l[1].centro) / 2.0, l[8].centro);
        assert_eq!((t(estado::TERMINADO, 2).rondas(), t(estado::TERMINADO, 32).rondas()), (1, 5));
        assert!(t(estado::INSCRIPCION, 5).llave().is_empty());
        assert_eq!(t(estado::TERMINADO, 8).campeon(), Some("Personaje 4"));
    }

    #[test]
    fn carteles() {
        let mut x = t(estado::INSCRIPCION, 5);
        assert_eq!(x.cartel("ana", 110.0).as_deref(), Some("Torneo: empieza en 4:02"));
        assert!(x.textos(110.0).0.contains("Anotados: 5 de 16"));
        x.propio = propio::AFUERA;
        assert_eq!(x.cartel("ana", 110.0), None);
        let x = t(estado::EN_JUEGO, 8);
        assert_eq!(x.cartel("Ana", 0.0).as_deref(), Some("Torneo: ya pasaste, esperá a los demás"));
        assert_eq!(x.cartel("Personaje 2", 0.0).as_deref(), Some("Torneo, cuartos de final: te toca contra Personaje 6"));
    }
}
