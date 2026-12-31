//! C-289 (P-266, P-267): un clic y sigue solo.
//!
//! Pedido del dueño: "yo debería hacer 1 click y que ya quede cargando sin necesidad de tener que
//! estar clickeando constantemente... el accionar suele ser para clickear una vez y mantenerse
//! atacando si el objetivo está quieto, o también el mismo mecanismo para trabajar hasta que se
//! gaste la energía".
//!
//! - **Trabajar.** Con la herramienta puesta, un clic (izquierdo o el de interactuar) en el
//!   yacimiento, el árbol o el agua y el personaje sigue hasta que camina, ataca, cambia de
//!   herramienta o se queda sin energía. Con minerales encima, el de interactuar en la fragua los
//!   funde todos. No pasa por `UseItem`, así que el servidor no vuelve a pedir el objetivo: antes, con
//!   el macro de trabajo, el puntero quedaba con el pico y la consola repetía "Haz click sobre el
//!   yacimiento...".
//! - **Atacar.** El clic de interactuar sobre una criatura (o un jugador, en modo combate) le pega
//!   mientras ninguno de los dos se mueva, al mismo ritmo que apretando la tecla.
//!
//! Las dos se apagan en Opciones → Mouse. El `.exe` viejo tiene su macro de siempre.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::{App, Item};
use crate::cursores::{
    SKILL_ARROJADIZAS, SKILL_BOTANICA, SKILL_FUNDIR, SKILL_HERRERIA, SKILL_MINERIA, SKILL_PESCA, SKILL_PROYECTILES, SKILL_TALAR,
};
use crate::mundo;

/// Segundos entre dos intentos (`INT_MACRO_TRABAJO` del VB6).
const INTERVALO: f64 = 0.9;
/// `OT_WEAPON` y `OT_MINERALES`.
const OT_ARMA: u8 = 2;
const OT_MINERALES: u8 = 23;
/// Guardias de las ciudades (`NpcType`): no son hostiles en los datos y se pueden atacar.
const NPC_GUARDIA: i32 = 2;
/// Energía que gasta como mucho un golpe (`QuitarSta` de 1 a 10): con menos, el servidor no deja.
const ENERGIA_GOLPE: i16 = 10;

/// Los trabajos que se repiten.
const REPITEN: [u8; 5] = [SKILL_PESCA, SKILL_MINERIA, SKILL_TALAR, SKILL_BOTANICA, SKILL_FUNDIR];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Recurso {
    Yacimiento,
    Arbol,
    Agua,
    Fragua,
    Yunque,
}

/// Lo que hay en el piso, por el nombre que manda el servidor.
pub fn recurso(nombre: &str) -> Option<Recurso> {
    Some(match nombre {
        n if n.starts_with("Yacimiento") => Recurso::Yacimiento,
        n if n.starts_with("Árbol") || n.starts_with("Palmera") => Recurso::Arbol,
        n if n.starts_with("Fragua") => Recurso::Fragua,
        n if n.starts_with("Yunque") => Recurso::Yunque,
        _ => return None,
    })
}

/// El trabajo que hace la herramienta puesta en ese recurso.
pub fn oficio(herramienta: &str, que: Recurso) -> Option<u8> {
    let h = |n: &str| herramienta.starts_with(n);
    match que {
        Recurso::Yacimiento if h("Piquete") => Some(SKILL_MINERIA),
        Recurso::Arbol if h("Hacha de Leñador") => Some(SKILL_TALAR),
        Recurso::Arbol if h("Tijeras") => Some(SKILL_BOTANICA),
        Recurso::Agua if h("Caña de Pesca") || h("Red de Pesca") => Some(SKILL_PESCA),
        Recurso::Yunque if h("Martillo de Herrero") => Some(SKILL_HERRERIA),
        Recurso::Fragua => Some(SKILL_FUNDIR),
        _ => None,
    }
}

/// Con la caña se pesca de lejos; lo demás, a dos casillas y no parado encima (como el servidor).
fn al_alcance(herramienta: &str, (dx, dy): (i32, i32)) -> bool {
    herramienta.starts_with("Caña de Pesca") || (1..=2).contains(&(dx.abs() + dy.abs()))
}

/// Hacia dónde mirar para pegarle a lo que está a `(dx, dy)`, con un arma que llega a `alcance` casillas.
fn rumbo_a((dx, dy): (i32, i32), alcance: i32) -> Option<u8> {
    match (dx, dy) {
        (0, y) if y < 0 && -y <= alcance => Some(mundo::NORTE),
        (0, y) if y > 0 && y <= alcance => Some(mundo::SUR),
        (x, 0) if x > 0 && x <= alcance => Some(mundo::ESTE),
        (x, 0) if x < 0 && -x <= alcance => Some(mundo::OESTE),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Trabajo {
    skill: u8,
    lugar: (i32, i32),
    /// Mapa y casilla del personaje al empezar.
    desde: (i16, i32, i32),
}

/// Cómo se le pega.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Golpe {
    /// A mano, hacia ese rumbo.
    Mano(u8),
    /// Un tiro con ese skill (flechas o armas que se lanzan).
    Tiro(u8),
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Ataque {
    quien: i16,
    lugar: (i32, i32),
    desde: (i16, i32, i32),
    arma: i16,
    golpe: Golpe,
}

#[derive(Default)]
pub struct Continuo {
    trabajo: Option<Trabajo>,
    ataque: Option<Ataque>,
    /// Cuándo se puede volver a intentar (cortar y volver a hacer clic no lo adelanta).
    proximo: f64,
    /// El último trabajo, para retomarlo con la tecla.
    ultimo: Option<(i32, i32)>,
    /// Ya se explicó cómo se corta el ataque.
    explicado: bool,
}

impl App {
    fn aca(&self) -> (i16, i32, i32) {
        (self.mundo.mapa, self.mundo.user_x, self.mundo.user_y)
    }

    /// El arma puesta: la de la ranura o, sin ranuras, la equipada del inventario.
    fn arma_puesta(&self) -> Option<&Item> {
        let v = if self.con_equipo { self.equipo.first() } else { self.inv.iter().find(|i| i.equipado && i.tipo == OT_ARMA) };
        v.filter(|i| !i.vacio())
    }

    /// Lo que hay para trabajar en esa casilla o en la de abajo (los árboles y las vetas ocupan más de una).
    fn recurso_en(&self, x: i32, y: i32) -> Option<(Recurso, i32, i32)> {
        for ty in [y, y + 1] {
            if let Some(q) = self.recurso_justo(x, ty) {
                return Some((q, x, ty));
            }
        }
        self.mundo.hay_agua(x, y).then_some((Recurso::Agua, x, y))
    }

    fn recurso_justo(&self, x: i32, y: i32) -> Option<Recurso> {
        self.mundo.b(x, y).and_then(|b| b.obj.as_ref()).and_then(|o| recurso(&o.nombre))
    }

    /// La casilla del mineral a fundir: el elegido o, si no, el montón más grande.
    fn mineral_encima(&self) -> Option<u8> {
        let sirve = |i: &Item| !i.vacio() && i.tipo == OT_MINERALES;
        if let Some(s) = self.inv_sel.filter(|&s| self.inv.get(s).is_some_and(sirve)) {
            return Some(s as u8 + 1);
        }
        let (s, _) = self.inv.iter().enumerate().filter(|(_, i)| sirve(i)).max_by_key(|(_, i)| i.cantidad)?;
        Some(s as u8 + 1)
    }

    /// Un clic en `(x, y)` con la herramienta puesta: empieza a trabajar ahí. `false` si no hay nada que hacer.
    /// `interactuar`: con ese botón también la fragua y el yunque, y avisa si está lejos.
    pub(crate) fn trabajar_en(&mut self, x: i32, y: i32, interactuar: bool) -> bool {
        if !self.cfg.raton.trabajar_solo || self.user.muerto() {
            return false;
        }
        // Con alguien parado ahí, el clic es para él.
        let yo = self.mundo.user_char;
        if self.mundo.personajes.iter().any(|(ci, p)| *ci != yo && p.x == x && (p.y == y || p.y == y + 1)) {
            return false;
        }
        let Some((que, x, y)) = self.recurso_en(x, y) else { return false };
        let herramienta = self.arma_puesta().map_or(String::new(), |i| i.nombre.clone());
        let Some(skill) = oficio(&herramienta, que) else { return false };
        if matches!(que, Recurso::Fragua | Recurso::Yunque) && !interactuar {
            return false;
        }
        if skill == SKILL_FUNDIR && self.mineral_encima().is_none() {
            return false;
        }
        let (_, ux, uy) = self.aca();
        let llega = |x: i32, y: i32| al_alcance(&herramienta, (x - ux, y - uy));
        let (mut x, mut y) = (x, y);
        if skill != SKILL_FUNDIR && skill != SKILL_HERRERIA && !llega(x, y) {
            // Una veta son varias casillas y el dibujo sube bastante: vale otra de las suyas que esté a mano.
            let casillas = (-2..=2).flat_map(|dx| (0..=2).map(move |dy| (x + dx, y + dy)));
            let otra = casillas.filter(|&(a, b)| llega(a, b) && self.recurso_justo(a, b) == Some(que));
            match otra.min_by_key(|&(a, b)| (a - x).abs() + (b - y).abs()) {
                Some(p) => (x, y) = p,
                None => {
                    self.aviso("Acercate un poco más para trabajar ahí.");
                    return interactuar;
                }
            }
        }
        if skill == SKILL_HERRERIA {
            self.enviar(C::WorkLeftClick { x: x as u8, y: y as u8, skill });
            return true;
        }
        if self.user.max_sta > 0 && self.user.min_sta <= 0 {
            // Es lo mismo que mira el servidor para recuperarla (`rec_stamina`).
            self.aviso(if self.user.min_ham == 0 || self.user.min_agu == 0 {
                "Con hambre o con sed no recuperás energía: comé y tomá algo."
            } else {
                "Todavía no recuperaste energía. Vuelve en unos segundos si estás vestido y, cuando llueve, bajo techo."
            });
            return true;
        }
        let t = Trabajo { skill, lugar: (x, y), desde: self.aca() };
        self.continuo.ataque = None;
        self.continuo.ultimo = Some((x, y));
        if self.continuo.trabajo != Some(t) {
            if self.continuo.trabajo.is_none() {
                self.aviso_continuo("Empezaste a trabajar. Seguís solo hasta que camines o te quedes sin energía.");
            }
            self.continuo.trabajo = Some(t);
        }
        true
    }

    /// La tecla de trabajar: para, o sigue donde estaba (o en lo primero que haya al lado).
    pub(crate) fn tecla_de_trabajo(&mut self) {
        if self.continuo.trabajo.is_some() {
            self.dejar_de_trabajar();
            return;
        }
        let (_, ux, uy) = self.aca();
        let cerca = (-2..=2).flat_map(|dy| (-2..=2).map(move |dx| (ux + dx, uy + dy))).filter(|&(x, y)| {
            (1..=2).contains(&((x - ux).abs() + (y - uy).abs()))
        });
        let antes = self.continuo.ultimo.filter(|&(x, y)| (x - ux).abs() + (y - uy).abs() <= 2);
        let lugares: Vec<(i32, i32)> = antes.into_iter().chain(cerca).collect();
        if !lugares.into_iter().any(|(x, y)| self.trabajar_en(x, y, false)) {
            self.aviso("Equipá la herramienta y hacé clic en el yacimiento, el árbol o el agua.");
        }
    }

    fn aviso_continuo(&mut self, t: &str) {
        self.consola(t, Color::from_rgba(0, 200, 200, 255), false, false, crate::app::Canal::Chat);
    }

    /// Corta el trabajo y lo dice.
    pub(crate) fn dejar_de_trabajar(&mut self) {
        if self.continuo.trabajo.take().is_some() {
            self.aviso_continuo("Dejaste de trabajar.");
        }
    }

    /// El servidor dijo que no hay más para fundir o que no sabe.
    pub(crate) fn continuo_al_mensaje(&mut self, chat: &str) {
        const CORTAN: [&str; 3] = ["No tienes suficientes minerales", "No tenes conocimientos de mineria", "No tienes más minerales"];
        if self.continuo.trabajo.is_some_and(|t| t.skill == SKILL_FUNDIR) && CORTAN.iter().any(|c| chat.starts_with(c)) {
            self.continuo.trabajo = None;
        }
    }

    /// ¿El pedido de objetivo es del trabajo en curso? (El mineral se elige usándolo.) Entonces no cambia el puntero.
    pub(crate) fn continuo_espera(&self, skill: u8) -> bool {
        self.continuo.trabajo.is_some_and(|t| t.skill == skill && skill == SKILL_FUNDIR)
    }

    /// El clic de interactuar sobre alguien a quien se le puede pegar: empieza a pegarle.
    pub(crate) fn atacar_a(&mut self, x: i32, y: i32) {
        if !self.cfg.raton.atacar_solo || self.user.muerto() {
            return;
        }
        // Un clic en otro lado corta el ataque.
        self.continuo.ataque = None;
        let yo = self.mundo.user_char;
        let en = |ty: i32| {
            let p = self.mundo.personajes.iter().find(|(ci, p)| **ci != yo && (p.x, p.y) == (x, ty) && !p.invisible && !p.muerto);
            p.map(|(ci, p)| (*ci, (p.x, p.y), p.nombre.clone(), mundo::es_codigo_npc(p.privilegios)))
        };
        let Some((quien, lugar, nombre, npc)) = en(y).or_else(|| en(y + 1)) else { return };
        let datos = self.datos_juego();
        if npc {
            let se_ataca = datos.as_ref().is_some_and(|d| {
                d.npcs.values().any(|n| n.nombre == nombre && n.atacable && (n.hostil || n.tipo == NPC_GUARDIA))
            });
            if !se_ataca {
                return;
            }
        }
        let arma = self.arma_puesta().map_or(0, |i| i.obj);
        let efecto = datos.as_ref().and_then(|d| d.objeto(arma as i32)).map_or(String::new(), |o| o.efecto.clone());
        let (_, ux, uy) = self.aca();
        let golpe = if efecto.contains("a distancia") {
            Golpe::Tiro(SKILL_PROYECTILES)
        } else if efecto.contains("se lanza") {
            Golpe::Tiro(SKILL_ARROJADIZAS)
        } else {
            let larga = efecto.contains("llega a 2 casillas") && crate::equipo::llega_mas_lejos(self.user.mini.clase);
            let Some(r) = rumbo_a((lugar.0 - ux, lugar.1 - uy), if larga { 2 } else { 1 }) else { return };
            Golpe::Mano(r)
        };
        if !self.user.combate {
            // A un jugador no se le pega sin querer.
            if npc {
                let tecla = crate::teclas::nombre_visible(&self.cfg.teclas.modo_combate);
                self.aviso(format!("Para atacar pasá a modo combate: apretá {tecla}."));
            }
            return;
        }
        self.continuo.trabajo = None;
        self.continuo.ataque = Some(Ataque { quien, lugar, desde: self.aca(), arma, golpe });
        if !std::mem::replace(&mut self.continuo.explicado, true) {
            self.aviso_continuo("Seguís atacando mientras ninguno de los dos se mueva. Para cortar, caminá o hacé el mismo clic en el piso.");
        }
    }

    /// Cada cuadro: el próximo intento o el próximo golpe.
    pub(crate) fn atender_continuo(&mut self) {
        let t = get_time();
        if let Some(j) = self.continuo.trabajo {
            if !self.sigue_el_trabajo(&j) {
                self.continuo.trabajo = None;
            } else if self.user.max_sta > 0 && self.user.min_sta <= 0 {
                // El servidor ya dijo que no le queda energía.
                self.continuo.trabajo = None;
            } else if t >= self.continuo.proximo && self.usando_skill == 0 {
                self.intentar_trabajo(&j, t);
            }
        }
        let Some(a) = self.continuo.ataque else { return };
        let quieto = self.mundo.personajes.get(&a.quien).is_some_and(|p| (p.x, p.y) == a.lugar && !p.muerto && !p.invisible);
        let arma = self.arma_puesta().map_or(0, |i| i.obj);
        if !quieto || self.aca() != a.desde || arma != a.arma || self.user.muerto() || !self.user.combate || self.user.min_sta < ENERGIA_GOLPE {
            self.continuo.ataque = None;
            return;
        }
        // Mientras apunta un hechizo o medita, espera.
        if self.usando_skill != 0 || self.user.meditando || self.user.descansando {
            return;
        }
        match a.golpe {
            Golpe::Mano(rumbo) if t >= self.iv.atacar => {
                if self.mundo.personajes.get(&self.mundo.user_char).is_some_and(|p| p.rumbo != rumbo) {
                    self.enviar(C::ChangeHeading { heading: rumbo });
                }
                self.atacar();
            }
            Golpe::Tiro(skill) if t >= self.iv.flechas => {
                self.usando_skill = skill;
                self.tirar_en(a.lugar.0 as u8, a.lugar.1 as u8);
            }
            _ => {}
        }
    }

    /// Sigue en el mismo lugar, con la herramienta puesta y el recurso ahí.
    fn sigue_el_trabajo(&self, j: &Trabajo) -> bool {
        if self.user.muerto() || self.aca() != j.desde {
            return false;
        }
        if j.skill == SKILL_FUNDIR {
            return self.mineral_encima().is_some();
        }
        let herramienta = self.arma_puesta().map_or("", |i| i.nombre.as_str());
        self.recurso_en(j.lugar.0, j.lugar.1).and_then(|(q, _, _)| oficio(herramienta, q)) == Some(j.skill)
    }

    fn intentar_trabajo(&mut self, j: &Trabajo, t: f64) {
        if j.skill == SKILL_FUNDIR {
            // El servidor cuenta los usos muy seguidos: comparte el intervalo con las pociones.
            let Some(slot) = self.mineral_encima().filter(|_| t >= self.iv.usar) else { return };
            self.iv.usar = t + 0.2;
            self.enviar(C::UseItem { slot });
        }
        self.continuo.proximo = t + INTERVALO;
        self.enviar(C::WorkLeftClick { x: j.lugar.0 as u8, y: j.lugar.1 as u8, skill: j.skill });
    }

    /// Un trabajo que se repite (para el que se empieza con la tecla de usar y un clic).
    pub(crate) fn se_repite(skill: u8) -> bool {
        REPITEN.contains(&skill)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_herramienta_en_lo_suyo() {
        let de = |h: &str, n: &str| recurso(n).and_then(|q| oficio(h, q));
        assert_eq!(de("Piquete de Minero", "Yacimiento de Hierro"), Some(SKILL_MINERIA));
        assert_eq!(de("Piquete de Minero (Newbies)", "Yacimiento de Oro"), Some(SKILL_MINERIA));
        assert_eq!(de("Hacha de Leñador", "Árbol"), Some(SKILL_TALAR));
        assert_eq!(de("Hacha de Leñador", "Palmera"), Some(SKILL_TALAR));
        assert_eq!(de("Tijeras", "Árbol"), Some(SKILL_BOTANICA));
        assert_eq!(oficio("Caña de Pesca", Recurso::Agua), Some(SKILL_PESCA));
        assert_eq!(oficio("Red de Pesca", Recurso::Agua), Some(SKILL_PESCA));
        assert_eq!(de("Martillo de Herrero", "Yunque"), Some(SKILL_HERRERIA));
        assert_eq!(de("Espada Larga", "Fragua"), Some(SKILL_FUNDIR));
        // Un arma no trabaja, ni una herramienta donde no va.
        for (h, n) in [("Hacha de Batalla", "Árbol"), ("Piquete de Minero", "Árbol"), ("Caña de Pesca", "Yacimiento de Plata"), ("", "Árbol")] {
            assert_eq!(de(h, n), None, "{h} en {n}");
        }
        assert_eq!(recurso("Cofre"), None);
    }

    #[test]
    fn a_dos_casillas_o_de_lejos_con_la_cania() {
        for (d, si) in [((1, 0), true), ((1, 1), true), ((0, -2), true), ((2, 1), false), ((0, 0), false)] {
            assert_eq!(al_alcance("Piquete de Minero", d), si, "{d:?}");
        }
        assert!(al_alcance("Caña de Pesca", (6, 4)));
        assert!(!al_alcance("Red de Pesca", (6, 4)));
    }

    #[test]
    fn mira_a_quien_le_pega() {
        assert_eq!(rumbo_a((0, -1), 1), Some(mundo::NORTE));
        assert_eq!(rumbo_a((1, 0), 1), Some(mundo::ESTE));
        assert_eq!(rumbo_a((0, 2), 2), Some(mundo::SUR));
        assert_eq!(rumbo_a((-2, 0), 2), Some(mundo::OESTE));
        // De costado, lejos o encima no llega.
        for (d, a) in [((1, 1), 2), ((2, 0), 1), ((0, 0), 2), ((0, 3), 2)] {
            assert_eq!(rumbo_a(d, a), None, "{d:?}");
        }
    }
}
