//! Modo Battlemap en el cliente (C-220 en adelante). El servidor de batalla avisa con
//! `PaqueteExtra::ModoBattle` en cuanto llega el saludo; sin ese aviso nada de esto se ve.

use crate::app::{App, CLASES};
use crate::ui::{self, r, R};
use ao_protocol::PaqueteExtra;
use macroquad::prelude::*;
use std::collections::VecDeque;

/// Segundos que se ve cada aviso de muerte.
pub const SEG_AVISO: f64 = 6.0;
/// Avisos de muerte a la vez.
pub const MAX_AVISOS: usize = 5;

/// Comandos que sólo tiene el battle: volver a la base, entrar a pelear, las colas, los de GM y los de
/// la temporada, los títulos, el nombre, el bando y el clan.
pub const COMANDOS: [&str; 15] = [
    "BASE", "BATALLA", "BATTLE", "COLA", "ABANDONAR", "TEMPORADA", "TITULOS", "TITULO", "COLOR", "AURA", "CAMBIARNOMBRE", "BANDO",
    "BANDOS", "CLAN", "CLANES",
];

/// Lo que dice la pantalla de entrada con el battle elegido.
pub const NOTICIAS: [&str; 6] = [
    "Battle: pelea entre jugadores con personajes aparte, al nivel máximo.",
    "Se entra con la misma cuenta y contraseña del Mundo.",
    "Creás hasta 3 personajes de batalla, con equipo y hechizos listos.",
    "Ganás monedas por matar en el Coliseo y comprás equipo Sacro en la base.",
    "Hay arenas de 1 y de 2 con ranking, batallas por equipos y dos eventos por día.",
    "Al morir no perdés nada, y nada pasa del Battle al Mundo.",
];

/// Los consejos al entrar (`foro.rs`), en vez de los del mundo. El primero es el del personaje recién
/// creado.
pub const CONSEJOS: [&str; 17] = [
    "Para atacar tenés que estar en modo combate: apretá C (aparece una espada junto al minimapa) y después Control mirando a tu rival.",
    "Doble clic en el Guía de Novatos te lleva a un Coliseo donde nadie tiene equipo caro. Es el mejor lugar para empezar.",
    "Al aparecer en el Coliseo no te pueden dañar por unos segundos. Si atacás, la protección se corta.",
    "Ayudar también paga: hacer daño, curar al que mata o sacarle la parálisis.",
    "Matar seguido a la misma persona rinde cada vez menos. Conviene buscar otro rival.",
    "Una bolsa de monedas sobre un personaje quiere decir que su cabeza tiene precio: el número es lo que cobrás de más por matarlo.",
    "Con /GUIA ves qué equipo puede comprar tu clase, cuánto sale y quién lo vende.",
    "El Boticario y la vuelta a la base te reponen gratis las pociones y las flechas: usalas sin miedo.",
    "Arrastrá pociones y hechizos a la barra de atajos y usalos con las teclas 1 a 0.",
    "Con /COLA te anotás en las arenas de 1 y de 2 contra rivales parejos, o en las batallas por equipos. Mientras esperás podés seguir en el Coliseo.",
    "En una partida, con Tab ves el marcador completo. Tus compañeros tienen el nombre en verde y los rivales en rojo.",
    "Todos los días hay eventos: la batalla por la bandera y la batalla por la colina. En Partidas dice a qué hora, y ahí mismo te anotás.",
    "Con /BANDO elegís el Alba o el Ocaso por la temporada. Matar y ganarles a los del otro suma para el tuyo, y el que gana la semana cobra.",
    "Con /CLAN fundás un clan o pedís entrar a uno. Todo lo que ganás peleando le suma, y los clanes se desafían entre ellos.",
    "El que lleva la bandera no puede hacerse invisible ni ocultarse. Si cae, tocá la tuya para devolverla a su base.",
    "Con /RANKING ves los mejores del día, de la semana y de la temporada, en general o de tu clase.",
    "Cada temporada dura ocho semanas y los mejores se llevan un título. Con /TITULOS ves los tuyos, comprás otros y le ponés color a tu nombre.",
];

/// Clases que no pelean: en el battle no se pueden crear (PLAN-BATTLEMAP 2.1).
const TRABAJADORAS: [&str; 6] = ["Pescador", "Herrero", "Leñador", "Minero", "Carpintero", "Sastre"];

/// ¿La clase (índice en [`CLASES`]) se puede elegir en el battle?
pub fn clase_de_pelea(clase: usize) -> bool {
    CLASES.get(clase).is_some_and(|c| !TRABAJADORAS.contains(c))
}

/// La barra de batalla (`PaqueteExtra::BattleBarra`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Barra {
    pub monedas: i32,
    pub racha: i16,
    pub muertes: i32,
    pub muertes_recibidas: i32,
}

/// Una muerte para la lista de arriba a la derecha (`PaqueteExtra::BattleAviso`).
#[derive(Debug, Clone, PartialEq)]
pub struct Aviso {
    pub asesino: String,
    pub victima: String,
    pub monedas: i32,
    pub motivo: String,
    /// `get_time()` en el que deja de verse.
    pub hasta: f64,
}

/// Lo que se sabe del battle en esta conexión.
#[derive(Debug, Default)]
pub struct Estado {
    /// El servidor es el battle.
    pub activo: bool,
    pub barra: Barra,
    pub avisos: VecDeque<Aviso>,
    /// Las colas y la partida en juego (`partidas.rs`).
    pub cola: Option<crate::partidas::Cola>,
    pub marcador: Option<crate::partidas::Marcador>,
    /// Los eventos y lo que se disputa en el que se juega (`objetivos.rs`).
    pub eventos: Option<crate::objetivos::Eventos>,
    /// El torneo anunciado, en juego o el último (D-519).
    pub torneo: Option<crate::torneo::Torneo>,
    /// La guerra de bandos, cuando se pidió (D-521).
    pub bandos: Option<crate::bandos::Bandos>,
    /// Los clanes, cuando se pidieron (D-522).
    pub clanes: Option<crate::clanes::Clanes>,
    pub objetivo: Option<crate::objetivos::Objetivo>,
}

impl Estado {
    /// Atiende los paquetes del battle.
    pub fn recibir(&mut self, p: PaqueteExtra, ahora: f64) {
        self.limpiar(ahora);
        match p {
            PaqueteExtra::ModoBattle => self.activo = true,
            PaqueteExtra::BattleBarra { monedas, racha, muertes, muertes_recibidas } => {
                self.barra = Barra { monedas, racha, muertes, muertes_recibidas };
            }
            PaqueteExtra::BattleAviso { asesino, victima, monedas, motivo } => {
                self.avisos.push_back(Aviso { asesino, victima, monedas, motivo, hasta: ahora + SEG_AVISO });
                while self.avisos.len() > MAX_AVISOS {
                    self.avisos.pop_front();
                }
            }
            _ => {}
        }
    }

    /// Saca los avisos vencidos.
    pub fn limpiar(&mut self, ahora: f64) {
        self.avisos.retain(|a| a.hasta > ahora);
    }

    /// Cómo se llama la plata: en el battle, "Monedas".
    pub fn moneda(&self) -> &'static str {
        if self.activo {
            "Monedas"
        } else {
            "Oro"
        }
    }
}

/// Texto de un aviso de muerte: "Ana mató a Beto +24 (venganza)".
pub fn texto_aviso(a: &Aviso) -> String {
    let mut t = format!("{} mató a {}", a.asesino, a.victima);
    if a.monedas > 0 {
        t += &format!(" +{}", a.monedas);
    }
    if !a.motivo.is_empty() {
        t += &format!(" ({})", a.motivo);
    }
    t
}

impl App {
    /// C-220: los dos servidores de la pantalla de entrada, en la caja "Servidor".
    pub(crate) fn selector_de_servidor(&mut self, a: R) {
        let w = a.w / 2.0;
        for (k, (nombre, battle, ayuda)) in [
            ("Mundo", false, "El juego de siempre."),
            (
                "Battle",
                true,
                "Pelea entre jugadores con personajes aparte, al nivel máximo. Se entra con la misma cuenta.",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let b = r(a.x + 6.0 + k as f32 * (w - 3.0), a.y, w - 9.0, a.h);
            let elegido = self.cfg.servidor.battle == battle;
            let encima = b.contiene(self.ui.mouse);
            let (fondo, borde, letra) = if elegido {
                (Color::new(0.30, 0.22, 0.09, 1.0), ui::M_TITULO, ui::M_TITULO)
            } else if encima {
                (Color::new(0.16, 0.14, 0.11, 1.0), Color::new(0.75, 0.62, 0.40, 1.0), ui::M_TEXTO)
            } else {
                (Color::new(0.08, 0.08, 0.08, 1.0), Color::new(0.35, 0.33, 0.30, 1.0), ui::M_APAGADO)
            };
            self.ui.rect(b, fondo);
            self.ui.borde(b, borde);
            self.ui.texto_caja(nombre, b, ui::Alin::Centro, 13.0, letra, true, ui::Trazo::Sombra);
            self.ui.ayuda_si(b, ayuda);
            if encima && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                if !elegido {
                    self.cfg.servidor.battle = battle;
                    self.aviso_login = None;
                    // Los campos de dirección y puerto son los del otro servidor.
                    self.ui.foco = None;
                    self.son.wav_nombre("click", 0);
                }
            }
        }
    }

    /// Lo propio del battle en la pantalla de la cuenta. Devuelve `true` si se salió.
    pub(crate) fn cuenta_battle(&mut self) -> bool {
        self.ui.texto_ex("de batalla", 254.0, 207.0, 14.0, ui::M_TITULO, true);
        self.ui.ayuda_si(
            r(147.0, 505.0, 117.0, 41.0),
            "Crear un personaje de batalla: nace en el nivel máximo, con sus hechizos y su equipo.",
        );
        // En el lugar de "Cambiar contraseña", que se hace desde el mundo.
        let b = r(410.0, 139.0, 117.0, 41.0);
        self.ui.rect(b, Color::new(0.10, 0.10, 0.10, 1.0));
        self.ui.ayuda_si(b, "Desconectarse del Battle y volver a la pantalla de entrada, con el Mundo elegido.");
        if !self.ui.boton_oscuro(b, "Cambiar de mundo", true) {
            return false;
        }
        self.cfg.servidor.battle = false;
        self.desconectar();
        self.volver_al_login();
        true
    }

    /// C-221: tapa lo que no se elige en la creación (`creapj.jpg` lo tiene dibujado) y cuenta
    /// cómo nace el personaje.
    pub(crate) fn creacion_battle(&mut self) {
        let negro = Color::new(0.03, 0.03, 0.03, 0.88);
        // Las flechitas de los atributos y "Puntos restantes".
        for y in [380.0, 404.0, 428.0, 452.0, 476.0] {
            self.ui.rect(r(181.0, y - 5.0, 15.0, 21.0), negro);
        }
        self.ui.rect(r(50.0, 496.0, 150.0, 21.0), Color::new(0.07, 0.07, 0.08, 1.0));
        self.ui.texto_centrado("Iguales para todos", 125.0, 499.0, 12.0, ui::C_TEXTO);

        // Las skills.
        let a = r(219.0, 118.0, 320.0, 404.0);
        self.ui.panel_oscuro(a);
        let cx = a.x + a.w / 2.0;
        let mut y = self.ui.titulo_oscuro("Personaje de batalla", cx, a.y + 16.0, a.w - 60.0) + 6.0;
        for t in [
            "Nace en el nivel máximo, con la vida y el maná de su clase y raza: dos personajes iguales tienen los mismos números.",
            "Todas las skills de pelea en 100 y todos los hechizos de su clase aprendidos.",
            "El mejor equipo de tienda que puede usar, sin cargo. No se pierde al morir.",
            "Las pociones y las flechas las repone gratis el boticario de la base.",
            "Se ganan monedas matando jugadores en el Coliseo, y con ellas se compra el equipo Sacro.",
            "No pasa al Mundo: ni el personaje, ni su equipo, ni sus monedas.",
        ] {
            let lineas = self.ui.envolver(t, a.w - 62.0, 13.0);
            self.ui.texto_ex("•", a.x + 22.0, y, 13.0, ui::M_TITULO, true);
            for l in &lineas {
                self.ui.texto(l, a.x + 36.0, y, 13.0, ui::M_TEXTO);
                y += 17.0;
            }
            y += 8.0;
        }

        // Mascota y ciudad de origen.
        self.ui.rect(r(561.0, 60.0, 200.0, 132.0), Color::new(0.02, 0.02, 0.02, 1.0));
        for (i, t) in ["Sin mascotas ni familiares", "en el Coliseo"].into_iter().enumerate() {
            self.ui.texto_centrado(t, 661.0, 110.0 + i as f32 * 17.0, 13.0, ui::C_GRIS);
        }
        self.ui.texto_centrado("Base del Battle", 662.0, 243.0, 13.0, ui::C_TEXTO);
    }

    /// C-222: la barra de batalla (arriba al medio) y los avisos de muertes (arriba a la
    /// derecha). Devuelve el alto que ocupa la barra, para que lo de la izquierda no la pise.
    pub(crate) fn dibujar_battle(&mut self, vista: R) -> f32 {
        if !self.battle.activo {
            return 0.0;
        }
        let ahora = get_time();
        self.battle.limpiar(ahora);
        let b = self.battle.barra;
        let datos = [
            ("Monedas", b.monedas, Color::from_rgba(255, 215, 80, 255)),
            ("Racha", b.racha as i32, Color::from_rgba(255, 150, 70, 255)),
            ("Mataste", b.muertes, Color::from_rgba(130, 230, 130, 255)),
            ("Te mataron", b.muertes_recibidas, Color::from_rgba(255, 120, 110, 255)),
        ]
        .map(|(t, n, c)| (format!("{t}: "), crate::datos_juego::miles(n as i64), c));
        let (tam, aire) = (11.0, 14.0);
        let ancho: f32 = datos
            .iter()
            .map(|(t, n, _)| self.ui.ancho_texto(t, tam) + self.ui.ancho_texto_ex(n, tam, true))
            .sum::<f32>()
            + aire * (datos.len() + 1) as f32;
        let a = r(vista.x + (vista.w - ancho) / 2.0, vista.y + 2.0, ancho, 17.0);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.60));
        self.ui.borde(a, Color::new(0.75, 0.60, 0.32, 0.80));
        let mut x = a.x + aire;
        for (t, n, c) in &datos {
            self.ui.texto(t, x, a.y + 2.5, tam, ui::M_TEXTO);
            x += self.ui.ancho_texto(t, tam);
            self.ui.texto_ex(n, x, a.y + 2.5, tam, *c, true);
            x += self.ui.ancho_texto_ex(n, tam, true) + aire;
        }

        for (i, v) in self.battle.avisos.iter().enumerate() {
            let alfa = ((v.hasta - ahora) as f32).clamp(0.0, 1.0);
            let (cr, cg, cb) = if v.asesino.eq_ignore_ascii_case(&self.user.nombre) {
                (255, 225, 90)
            } else if v.victima.eq_ignore_ascii_case(&self.user.nombre) {
                (255, 110, 100)
            } else {
                (235, 235, 235)
            };
            let t = texto_aviso(v);
            let w = self.ui.ancho_texto_ex(&t, 12.0, true);
            let col = Color::from_rgba(cr, cg, cb, (alfa * 255.0) as u8);
            self.ui.texto_contorno(&t, vista.x + vista.w - w - 8.0, vista.y + 24.0 + i as f32 * 16.0, 12.0, col, true);
        }
        19.0 + self.dibujar_partida(vista, 19.0, ahora)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recibe_y_vence() {
        let mut e = Estado::default();
        assert!(!e.activo);
        e.recibir(PaqueteExtra::ModoBattle, 0.0);
        e.recibir(PaqueteExtra::BattleBarra { monedas: 90, racha: 3, muertes: 5, muertes_recibidas: 2 }, 0.0);
        assert!(e.activo);
        assert_eq!(e.barra, Barra { monedas: 90, racha: 3, muertes: 5, muertes_recibidas: 2 });
        for i in 0..7 {
            let p = PaqueteExtra::BattleAviso {
                asesino: format!("A{i}"),
                victima: "B".into(),
                monedas: 10,
                motivo: String::new(),
            };
            e.recibir(p, i as f64);
        }
        assert_eq!(e.avisos.len(), MAX_AVISOS);
        assert_eq!(e.avisos[0].asesino, "A2");
        e.limpiar(9.0);
        assert_eq!(e.avisos.len(), 3);
    }

    #[test]
    fn textos() {
        let mut e = Estado::default();
        assert_eq!(e.moneda(), "Oro");
        e.activo = true;
        assert_eq!(e.moneda(), "Monedas");
        let mut a = Aviso { asesino: "Ana".into(), victima: "Beto".into(), monedas: 24, motivo: String::new(), hasta: 0.0 };
        assert_eq!(texto_aviso(&a), "Ana mató a Beto +24");
        (a.monedas, a.motivo) = (0, "misma víctima".into());
        assert_eq!(texto_aviso(&a), "Ana mató a Beto (misma víctima)");
    }

    /// Las clases que ofrece el cliente son las que el servidor deja crear.
    #[test]
    fn clases() {
        let pelea: Vec<&str> = (0..CLASES.len()).filter(|&c| clase_de_pelea(c)).map(|c| CLASES[c]).collect();
        assert_eq!(pelea.len(), 12);
        assert!(pelea.contains(&"Mercenario") && pelea.contains(&"Nigromante") && !pelea.contains(&"Sastre"));
        assert!(clase_de_pelea(crate::pantallas::CrearPj::default().clase));
        assert!(!clase_de_pelea(99));
    }
}
