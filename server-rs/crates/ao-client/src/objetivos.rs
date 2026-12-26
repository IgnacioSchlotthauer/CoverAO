//! C-230: los eventos del battle (D-517): cuándo es el próximo, dónde están las banderas y de quién es
//! la colina. Se ve en la ventana "Partidas" (`partidas.rs`), debajo del marcador, en el piso y en el
//! minimapa.

use crate::app::App;
use crate::oscuro::{O_APAGADO, O_TEXTO};
use crate::partidas::{Marcador, EQUIPOS};
use ao_protocol::battle::{bandera, zona, EstadoBandera, Modo, EVENTO_BANDOS};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;

/// Lo que se sabe de los eventos.
#[derive(Debug, Clone, PartialEq)]
pub struct Eventos {
    /// El anunciado, si hay.
    pub modo: Option<Modo>,
    /// Es la batalla de bandos (D-521).
    pub bandos: bool,
    segundos: i16,
    pub minimo: u8,
    /// "a las 19 y a las 22".
    pub horario: String,
    llego: f64,
}

impl Eventos {
    pub fn nuevos(p: PaqueteExtra, ahora: f64) -> Option<Self> {
        let PaqueteExtra::BattleEvento { modo, segundos, minimo, horario } = p else { return None };
        let bandos = modo == EVENTO_BANDOS;
        let modo = if bandos { Some(Modo::Equipos) } else { Modo::de(modo) };
        Some(Self { modo, bandos, segundos, minimo, horario, llego: ahora })
    }

    pub fn nombre(&self) -> &'static str {
        match self.modo {
            _ if self.bandos => "Batalla de bandos",
            Some(m) => m.nombre(),
            None => "Eventos",
        }
    }

    /// Los segundos que faltan para que empiece el anunciado.
    pub fn faltan(&self, ahora: f64) -> i32 {
        (self.segundos as f64 - (ahora - self.llego)).ceil().max(0.0) as i32
    }

    /// "empieza en 8:12" o que ya es la hora y falta gente.
    pub fn cuando(&self, ahora: f64) -> String {
        match self.faltan(ahora) {
            0 => "esperando jugadores".into(),
            s => format!("empieza en {}", crate::partidas::reloj(s)),
        }
    }
}

/// Lo que se disputa en la partida.
#[derive(Debug, Clone, PartialEq)]
pub struct Objetivo {
    /// Esquinas de la colina, si la hay.
    pub zona: Option<[i32; 4]>,
    pub dueno: u8,
    pub banderas: Vec<EstadoBandera>,
}

impl Objetivo {
    /// `None`: ya no se disputa nada.
    pub fn nuevo(p: PaqueteExtra) -> Option<Self> {
        let PaqueteExtra::BattleObjetivo { zona, dueno, banderas } = p else { return None };
        let zona = (zona != [0; 4]).then(|| zona.map(i32::from));
        (zona.is_some() || !banderas.is_empty()).then_some(Self { zona, dueno, banderas })
    }

    fn color_zona(&self) -> Color {
        match self.dueno {
            d @ (0 | 1) => EQUIPOS[d as usize].1,
            zona::DISPUTADA => Color::new(1.0, 0.82, 0.30, 1.0),
            _ => Color::new(0.92, 0.92, 0.88, 1.0),
        }
    }

    /// El renglón de abajo del marcador, visto desde el equipo `yo`.
    pub fn renglon(&self, yo: usize) -> Vec<(String, Color)> {
        if self.zona.is_some() {
            let t = match self.dueno {
                d if d as usize == yo => "La colina es de ustedes",
                0 | 1 => "La colina es de los rivales",
                zona::DISPUTADA => "Colina disputada: nadie suma",
                _ => "La colina está libre",
            };
            return vec![(t.into(), self.color_zona())];
        }
        let mut v = Vec::new();
        for (que, e) in [("Tu bandera", yo), ("La de ellos", 1 - yo)] {
            let Some(b) = self.banderas.get(e) else { continue };
            let donde = match b.estado {
                bandera::LLEVADA => format!("la lleva {}", b.quien),
                bandera::CAIDA => format!("en el piso ({}, {})", b.x, b.y),
                _ => "en su base".into(),
            };
            if !v.is_empty() {
                v.push(("·".into(), O_APAGADO));
            }
            v.push((format!("{que}:"), EQUIPOS[e].1));
            v.push((donde, O_TEXTO));
        }
        v
    }

    /// Las banderas que están quietas en algún lado: posición y equipo.
    pub fn en_el_mapa(&self) -> impl Iterator<Item = (f32, f32, Color)> + '_ {
        let quietas = self.banderas.iter().enumerate().filter(|(_, b)| b.estado != bandera::LLEVADA);
        quietas.map(|(e, b)| (b.x as f32, b.y as f32, EQUIPOS[e.min(1)].1))
    }
}

/// Lo que se cuenta de cada evento en la ventana.
pub fn describir(m: Modo) -> &'static str {
    match m {
        Modo::Bandera => "Llevá la bandera del rival al lado de la tuya. Gana el equipo que junta tres.",
        Modo::Colina => "Ocupá la zona marcada sin enemigos adentro: mientras la tengas, tu equipo suma puntos.",
        _ => "",
    }
}

impl App {
    pub fn recibir_evento(&mut self, p: PaqueteExtra) {
        self.battle.eventos = Eventos::nuevos(p, get_time());
    }

    pub fn recibir_objetivo(&mut self, p: PaqueteExtra) {
        self.battle.objetivo = Objetivo::nuevo(p);
        self.mundo.zona = self.battle.objetivo.as_ref().and_then(|o| Some((o.zona?, o.color_zona())));
    }

    /// El segundo renglón del marcador.
    pub(crate) fn renglon_objetivo(&self, m: &Marcador) -> Vec<(String, Color)> {
        let o = self.battle.objetivo.as_ref().filter(|_| m.modo.es_evento());
        o.map(|o| o.renglon(m.propio.min(1) as usize)).unwrap_or_default()
    }

    /// Las banderas y la colina en el minimapa, que tiene un píxel por baldosa.
    pub(crate) fn objetivo_en_minimapa(&self, x: f32, y: f32) {
        let Some(o) = &self.battle.objetivo else { return };
        if let Some(z) = o.zona {
            let [x1, y1, x2, y2] = z.map(|n| n as f32);
            let a = crate::ui::r(x + x1 - 1.0, y + y1 - 1.0, x2 - x1 + 1.0, y2 - y1 + 1.0);
            let c = o.color_zona();
            self.ui.rect(a, Color::new(c.r, c.g, c.b, 0.35));
            self.ui.borde(a, c);
        }
        for (bx, by, c) in o.en_el_mapa() {
            self.ui.rect(crate::ui::r(x + bx - 4.0, y + by - 4.0, 7.0, 7.0), BLACK);
            self.ui.rect(crate::ui::r(x + bx - 3.0, y + by - 3.0, 5.0, 5.0), c);
        }
    }
}

/// `objetivo colina DUEÑO` u `objetivo bandera` de la demostración, alrededor del personaje.
pub fn demo(app: &mut App, arg: &str) {
    let (x, y) = (app.mundo.user_x as u8, app.mundo.user_y as u8);
    let mut n = arg.split_whitespace();
    let p = if n.next() == Some("colina") {
        let dueno = n.next().and_then(|d| d.parse().ok()).unwrap_or(zona::LIBRE);
        PaqueteExtra::BattleObjetivo { zona: [x - 4, y - 3, x + 4, y + 4], dueno, banderas: vec![] }
    } else {
        let yo = app.mundo.user_char;
        if let Some(p) = app.mundo.personajes.get_mut(&yo) {
            p.bandera = 2;
        }
        let quien = app.user.nombre.clone();
        let banderas = vec![
            EstadoBandera { estado: bandera::CAIDA, x: x - 3, y: y - 2, quien: String::new() },
            EstadoBandera { estado: bandera::LLEVADA, x: 0, y: 0, quien },
        ];
        PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas }
    };
    app.recibir_objetivo(p);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texto(v: Vec<(String, Color)>) -> String {
        v.into_iter().map(|x| x.0).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn las_banderas() {
        let b = |estado, x, y, quien: &str| EstadoBandera { estado, x, y, quien: quien.into() };
        let banderas = vec![b(bandera::EN_SU_BASE, 12, 14, ""), b(bandera::LLEVADA, 0, 0, "Ana")];
        let p = PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas };
        let mut o = Objetivo::nuevo(p).unwrap();
        assert_eq!(texto(o.renglon(0)), "Tu bandera: en su base · La de ellos: la lleva Ana");
        o.banderas[1] = b(bandera::CAIDA, 40, 51, "");
        assert_eq!(texto(o.renglon(1)), "Tu bandera: en el piso (40, 51) · La de ellos: en su base");
        assert_eq!(o.en_el_mapa().map(|x| (x.0, x.1)).collect::<Vec<_>>(), [(12.0, 14.0), (40.0, 51.0)]);
    }

    #[test]
    fn la_colina() {
        let o = |dueno| Objetivo::nuevo(PaqueteExtra::BattleObjetivo { zona: [45, 44, 53, 51], dueno, banderas: vec![] }).unwrap();
        assert_eq!(texto(o(1).renglon(1)), "La colina es de ustedes");
        assert_eq!(texto(o(1).renglon(0)), "La colina es de los rivales");
        assert_eq!(texto(o(zona::DISPUTADA).renglon(0)), "Colina disputada: nadie suma");
        assert_eq!(texto(o(zona::LIBRE).renglon(0)), "La colina está libre");
        let vacio = PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas: vec![] };
        assert_eq!(Objetivo::nuevo(vacio), None);
    }

    #[test]
    fn el_reloj() {
        let p = PaqueteExtra::BattleEvento { modo: 3, segundos: 90, minimo: 10, horario: "a las 19".into() };
        let e = Eventos::nuevos(p, 100.0).unwrap();
        assert_eq!((e.modo, e.cuando(105.0), e.cuando(500.0)), (Some(Modo::Bandera), "empieza en 1:25".into(), "esperando jugadores".into()));
        let nada = PaqueteExtra::BattleEvento { modo: ao_protocol::battle::SIN_EVENTO, segundos: 0, minimo: 0, horario: String::new() };
        assert_eq!(Eventos::nuevos(nada, 0.0).unwrap().modo, None);
    }
}
