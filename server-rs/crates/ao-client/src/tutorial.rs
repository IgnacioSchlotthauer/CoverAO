//! C-258: el tutorial guiado (D-562, servidor en `ao-game/src/tutorial.rs`).
//!
//! El servidor manda el paso y adónde ir dentro del mapa; acá se dibuja: la bienvenida, que hay que contestar para
//! seguir (empezar u omitir), un panel chico con el paso arriba a la derecha de la vista, una huella dorada en el piso que
//! lleva hasta el lugar, y la marca en el minimapa y en los mapas grandes. El objeto del paso se remarca en el inventario
//! y en el comercio.

use std::collections::VecDeque;

use ao_protocol::extra::{fase_tutorial, GuiaTutorial};
use macroquad::prelude::*;

use crate::app::*;
use crate::config::Teclas;
use crate::mundo::{Mundo, MITAD_H, MITAD_W, PX_H, PX_W};
use crate::raton::{Accion, Raton};
use crate::ui::{self, r, Alin, Trazo, R};

pub const DORADO: Color = Color::new(1.0, 0.80, 0.28, 1.0);
const CLARO: Color = Color::new(0.95, 0.91, 0.82, 1.0);
const APAGADO: Color = Color::new(0.75, 0.69, 0.57, 1.0);
/// Panel: ancho, y cuánto tarda en apagarse el brillo de un paso nuevo.
const ANCHO: f32 = 212.0;
const BRILLO: f64 = 2.5;
/// Lo que queda a la vista el premio de un paso.
const AVISO: f64 = 5.0;
/// Cada cuánto se vuelve a buscar el camino aunque no se haya movido (puertas que se abren).
const REPASO: f64 = 0.5;
/// Lo que se espera el tutorial de un personaje nuevo antes de mostrarle la guía escrita.
const ESPERA: f64 = 3.0;

#[derive(Default)]
pub struct Tutorial {
    guia: Option<GuiaTutorial>,
    /// Cuándo llegó el paso.
    desde: f64,
    plegado: bool,
    /// La pregunta de "Omitir todo".
    confirmar: bool,
    aviso: Option<(String, f64)>,
    /// Desde dónde y cuándo se buscó el camino.
    buscado: Option<((i16, i32, i32), f64)>,
    esperar: Option<f64>,
    /// Dónde quedó el panel, contado desde la esquina de la vista.
    panel: Option<R>,
    /// El panel está a la izquierda, para no tapar el lugar.
    izquierda: bool,
}

impl Tutorial {
    /// ¿Hay una ventana que contestar?
    pub fn abierto(&self) -> bool {
        self.confirmar || self.guia.as_ref().is_some_and(|g| matches!(g.fase, fase_tutorial::BIENVENIDA | fase_tutorial::LISTO))
    }

    fn paso(&self) -> Option<&GuiaTutorial> {
        self.guia.as_ref().filter(|g| g.fase == fase_tutorial::PASO)
    }

    /// El mapa al que hay que llegar, si no es en el que está.
    pub fn destino(&self) -> Option<i16> {
        self.paso().filter(|g| g.destino > 0 && g.destino != g.mapa).map(|g| g.destino)
    }

    /// Un personaje recién creado: si el servidor no tiene el tutorial, ve la guía escrita.
    pub fn esperar(&mut self) {
        self.esperar = Some(get_time() + ESPERA);
    }
}

/// La huella que dibuja [`Mundo`] en el piso.
#[derive(Debug, Clone, PartialEq)]
pub struct Huella {
    /// Desde la baldosa que sigue a la del personaje hasta la meta; vacío si no hay camino a la vista.
    pub camino: Vec<(i32, i32)>,
    pub meta: (i32, i32),
    pub criatura: bool,
}

/// Camino más corto entre dos baldosas (sin la primera). `libre`: por dónde se puede pasar. A una salida se llega encima; a
/// una criatura, al lado o, si está detrás de un mostrador, lo más cerca que se pueda.
pub fn camino(desde: (i32, i32), meta: (i32, i32), criatura: bool, libre: impl Fn(i32, i32) -> bool) -> Vec<(i32, i32)> {
    const LADO: usize = 101;
    /// Desde más lejos no se le puede hablar.
    const ALCANCE: i32 = 3;
    let idx = |(x, y): (i32, i32)| y as usize * LADO + x as usize;
    let adentro = |(x, y): (i32, i32)| (1..=100).contains(&x) && (1..=100).contains(&y);
    let lejos = |(x, y): (i32, i32)| (x - meta.0).abs().max((y - meta.1).abs());
    if !adentro(desde) || !adentro(meta) {
        return vec![];
    }
    let mut antes = vec![(0, 0); LADO * LADO];
    antes[idx(desde)] = desde;
    let mut cola = VecDeque::from([desde]);
    let mut mejor: Option<(i32, (i32, i32))> = None;
    while let Some(p) = cola.pop_front() {
        let d = lejos(p);
        if d <= if criatura { ALCANCE } else { 0 } && mejor.map_or(true, |m| d < m.0) {
            mejor = Some((d, p));
            if d <= i32::from(criatura) {
                break;
            }
        }
        for v in [(p.0, p.1 - 1), (p.0 + 1, p.1), (p.0, p.1 + 1), (p.0 - 1, p.1)] {
            if adentro(v) && antes[idx(v)] == (0, 0) && (libre(v.0, v.1) || (!criatura && v == meta)) {
                antes[idx(v)] = p;
                cola.push_back(v);
            }
        }
    }
    let Some((_, mut p)) = mejor else { return vec![] };
    let mut c = vec![];
    while p != desde {
        c.push(p);
        p = antes[idx(p)];
    }
    c.reverse();
    c
}

/// Los textos vienen con `{mover}`, `{combate}`, `{atacar}`, `{usar}` y `{hablar}`: las teclas y el clic de este jugador.
pub fn con_teclas(t: &str, k: &Teclas, raton: &Raton) -> String {
    let n = crate::teclas::nombre_visible;
    let mover = match (k.flechas_tambien, k.wasd) {
        (true, true) => "las flechas o W A S D".to_string(),
        (true, false) => "las flechas".into(),
        (false, true) => "W A S D".into(),
        _ => format!("{}, {}, {} y {}", n(&k.arriba), n(&k.izquierda), n(&k.abajo), n(&k.derecha)),
    };
    // El doble clic izquierdo también habla.
    let hablar = (0..crate::raton::NUM).find(|&b| raton.accion(b) == Accion::Interactuar).map_or("doble clic", |b| ["clic izquierdo", "clic derecho", "clic con la ruedita"][b]);
    t.replace("{hablar}", hablar).replace("{mover}", &mover).replace("{combate}", &n(&k.modo_combate)).replace("{atacar}", &n(&k.atacar)).replace("{usar}", &n(&k.usar))
}

/// Un pie de la huella, en píxeles del juego. `(dx, dy)`: para dónde camina; `lado`: -1 el izquierdo.
fn pie(cx: f32, cy: f32, (dx, dy): (i32, i32), lado: f32, alfa: f32) {
    let (dx, dy) = (dx as f32, dy as f32);
    // Rectángulo dado a lo largo (`a0..a1`) y a lo ancho (`±m`) del paso.
    let parte = |a0: f32, a1: f32, m: f32, corre: f32, c: Color| {
        let (x0, x1) = (cx + dx * a0 - dy * (lado * 5.0 - m), cx + dx * a1 - dy * (lado * 5.0 + m));
        let (y0, y1) = (cy + dy * a0 + dx * (lado * 5.0 - m), cy + dy * a1 + dx * (lado * 5.0 + m));
        draw_rectangle((x0.min(x1) + corre).round(), (y0.min(y1) + corre).round(), (x1 - x0).abs(), (y1 - y0).abs(), c);
    };
    for (corre, c) in [(1.0, Color::new(0.10, 0.05, 0.0, alfa * 0.75)), (0.0, Color::new(DORADO.r, DORADO.g, DORADO.b, alfa))] {
        parte(-7.0, -3.0, 2.0, corre, c);
        parte(-2.0, 0.0, 2.0, corre, c);
        parte(0.0, 5.0, 3.0, corre, c);
        parte(5.0, 7.0, 2.0, corre, c);
    }
}

impl Huella {
    /// En el piso. `px` y `py`: dónde empieza cada baldosa en la pantalla. Con `tapado` dibuja sólo lo que quedó debajo de un
    /// árbol o un techo, más tenue: si no, en el bosque se pierde.
    pub fn dibujar(&self, desde: (i32, i32), px: impl Fn(i32) -> f32, py: impl Fn(i32) -> f32, tapado: Option<&dyn Fn((f32, f32)) -> bool>) {
        let t = get_time();
        let mut antes = desde;
        let n = self.camino.len();
        for (i, &(x, y)) in self.camino.iter().enumerate() {
            let paso = ((x - antes.0).signum(), (y - antes.1).signum());
            antes = (x, y);
            let (sx, sy) = (px(x), py(y));
            if sx < -32.0 || sy < -32.0 || sx > PX_W || sy > PX_H || (i + 1 == n && !self.criatura) {
                continue;
            }
            // Una ola que va hacia el lugar: se entiende para dónde es.
            let ola = 0.5 + 0.5 * (i as f64 * 0.9 - t * 5.0).cos() as f32;
            let mut alfa = 0.40 + 0.55 * ola * ola;
            let (cx, cy) = (sx + 16.0, sy + 16.0);
            if let Some(t) = tapado {
                if !t((cx, cy)) {
                    continue;
                }
                alfa *= 0.65;
            }
            let (fx, fy) = (paso.0 as f32 * 8.0, paso.1 as f32 * 8.0);
            pie(cx - fx, cy - fy, paso, -1.0, alfa);
            pie(cx + fx, cy + fy, paso, 1.0, alfa);
        }
        if tapado.is_some() {
            return;
        }
        // La meta: un aro que se abre.
        let (mx, my) = (px(self.meta.0) + 16.0, py(self.meta.1) + 16.0);
        for k in 0..2 {
            let f = ((t * 0.8 + k as f64 * 0.5) % 1.0) as f32;
            let a = (1.0 - f) * 0.9;
            draw_ellipse_lines(mx, my, 8.0 + 14.0 * f, 5.0 + 9.0 * f, 0.0, 2.0, Color::new(DORADO.r, DORADO.g, DORADO.b, a));
        }
    }
}

/// Flecha dorada con la punta en `(x, y)`, apuntando hacia `d` (unitario).
fn flecha(u: &ui::Ui, x: f32, y: f32, d: Vec2) {
    let n = vec2(-d.y, d.x);
    let p = vec2(x, y);
    for (g, c) in [(2.0, Color::new(0.06, 0.03, 0.0, 0.95)), (0.0, DORADO)] {
        let punta = p + d * g;
        let base = p - d * (11.0 + g * 0.6);
        let cola = p - d * (21.0 + g);
        let v = |q: Vec2| vec2(u.x(q.x), u.y(q.y));
        draw_triangle(v(punta), v(base + n * (9.0 + g)), v(base - n * (9.0 + g)), c);
        let (a, b) = (n * (3.5 + g), base + d);
        draw_triangle(v(b + a), v(b - a), v(cola + a), c);
        draw_triangle(v(b - a), v(cola - a), v(cola + a), c);
    }
}

impl Mundo {
    /// Dónde empieza la baldosa en la vista de 544×416.
    pub fn en_vista(&self, x: i32, y: i32) -> (f32, f32) {
        let (cx, cy) = (x - self.user_x + self.add_x + MITAD_W, y - self.user_y + self.add_y + MITAD_H);
        ((cx * 32) as f32 + self.off_x.round(), (cy * 32) as f32 + self.off_y.round())
    }
}

impl App {
    pub fn recibir_tutorial(&mut self, mut g: GuiaTutorial) {
        let t = &mut self.tutorial;
        t.esperar = None;
        let ahora = get_time();
        let aviso = std::mem::take(&mut g.aviso);
        if !aviso.is_empty() {
            t.aviso = Some((aviso, ahora + AVISO));
        }
        let quien = |g: &GuiaTutorial| (g.fase, g.numero, g.titulo.clone());
        if t.guia.as_ref().map(quien) != Some(quien(&g)) {
            t.desde = ahora;
            t.confirmar = false;
            if g.fase == fase_tutorial::PASO {
                self.son.wav_nombre("click", 0);
            }
        }
        t.buscado = None;
        t.guia = (g.fase != fase_tutorial::NADA).then_some(g);
        if t.guia.is_none() {
            t.confirmar = false;
        }
        self.tutorial_camino();
    }

    /// Una vez por cuadro, antes de dibujar el mundo: la huella según dónde está parado.
    pub fn tutorial_camino(&mut self) {
        let ahora = get_time();
        if self.tutorial.esperar.is_some_and(|t| ahora > t) {
            self.tutorial.esperar = None;
            self.abrir_primeros_pasos();
        }
        let m = &self.mundo;
        let aca = (m.mapa, m.user_x, m.user_y);
        let g = self.tutorial.paso().filter(|g| g.mapa == m.mapa && g.mapa > 0 && !self.battle.activo);
        let Some(g) = g else {
            self.mundo.huella = None;
            self.tutorial.buscado = None;
            return;
        };
        if self.tutorial.buscado.is_some_and(|(p, t)| p == aca && ahora < t + REPASO) {
            return;
        }
        let meta = (g.x as i32, g.y as i32);
        let libre = |x: i32, y: i32| {
            // Pisar otra salida lo llevaría a otro mapa.
            !m.salidas.contains(&(x, y)) && (g.puertas.contains(&(x as u8, y as u8)) || (m.b(x, y).is_some_and(|b| !b.bloqueado) && (self.user.navegando || !m.hay_agua(x, y))))
        };
        let h = Huella { camino: camino((aca.1, aca.2), meta, g.criatura, libre), meta, criatura: g.criatura };
        self.mundo.huella = Some(h);
        self.tutorial.buscado = Some((aca, ahora));
    }

    /// Encima del mundo: la flecha sobre el lugar (o en el borde, si no se ve) y el premio recién ganado.
    pub fn tutorial_en_vista(&mut self, vista: R) {
        let ahora = get_time();
        if let Some(h) = &self.mundo.huella {
            // Una puerta cerrada a pocos pasos: cómo se abre.
            let puerta = h.camino.iter().take(6).find(|p| self.mundo.b(p.0, p.1).is_some_and(|b| b.bloqueado));
            if let Some(&(x, y)) = puerta {
                let (px, py) = self.mundo.en_vista(x, y);
                let t = con_teclas("Abrila con {hablar}", &self.cfg.teclas, &self.cfg.raton);
                let w = self.ui.ancho_texto_ex(&t, 13.0, true);
                let x = (vista.x + px + 16.0 - w / 2.0).clamp(vista.x + 4.0, vista.x + vista.w - w - 4.0);
                self.ui.texto_contorno(&t, x, (vista.y + py + 34.0).min(vista.y + vista.h - 40.0), 13.0, DORADO, true);
            }
            let salto = ((ahora * 4.0).sin() * 3.0) as f32;
            let punto = |(x, y): (i32, i32)| {
                let (px, py) = self.mundo.en_vista(x, y);
                vec2(px + 16.0, py + 16.0)
            };
            let se_ve = |p: Vec2| p.x > 4.0 && p.y > 20.0 && p.x < PX_W - 4.0 && p.y < PX_H - 4.0;
            let m = punto(h.meta);
            if se_ve(m) {
                let alto = if h.criatura { 46.0 } else { 12.0 };
                flecha(&self.ui, vista.x + m.x, vista.y + (m.y - alto + salto).max(26.0), vec2(0.0, 1.0));
            } else {
                // Por donde sale de la pantalla el camino; sin camino, derecho al lugar.
                let p = h.camino.iter().map(|&q| punto(q)).find(|&p| !se_ve(p)).unwrap_or(m);
                let c = vec2(PX_W / 2.0, PX_H / 2.0);
                let d = (p - c).normalize_or_zero();
                if d != Vec2::ZERO {
                    let k = ((PX_W / 2.0 - 18.0) / d.x.abs().max(0.001)).min((PX_H / 2.0 - 18.0) / d.y.abs().max(0.001));
                    let mut q = c + d * (k + salto);
                    // Que no la tape el panel: abajo si va para el costado, y si no a la izquierda.
                    if let Some(p) = self.tutorial.panel.filter(|p| r(p.x - 20.0, 0.0, p.w + 40.0, p.y + p.h + 22.0).contiene(q)) {
                        if d.x.abs() * PX_H > d.y.abs() * PX_W {
                            q.y = p.y + p.h + 24.0;
                        } else {
                            q.x = if self.tutorial.izquierda { p.x + p.w + 22.0 } else { p.x - 22.0 };
                        }
                    }
                    flecha(&self.ui, vista.x + q.x, vista.y + q.y, d);
                }
            }
        }
        // Con el comercio encima no se vería: espera a que se cierre.
        let tapado = !self.v.orden.is_empty();
        if let Some((t, hasta)) = &mut self.tutorial.aviso {
            if tapado {
                *hasta = ahora + AVISO;
            }
            let falta = *hasta - ahora;
            if falta <= 0.0 {
                self.tutorial.aviso = None;
            } else {
                let c = Color::new(DORADO.r, DORADO.g, DORADO.b, falta.min(1.0) as f32);
                let lineas = self.ui.envolver_ex(t, 300.0, 15.0, true);
                for (i, l) in lineas.iter().enumerate() {
                    let w = self.ui.ancho_texto_ex(l, 15.0, true);
                    self.ui.texto_contorno(l, vista.x + (vista.w - w) / 2.0, vista.y + 292.0 + i as f32 * 19.0, 15.0, c, true);
                }
            }
        }
    }

    /// El panel del paso, arriba a la derecha de la vista. Va con lo de abajo de las ventanas.
    pub fn panel_tutorial(&mut self) {
        if self.battle.activo {
            return;
        }
        let Some(g) = self.tutorial.paso().cloned() else { return };
        let vista = self.vista();
        let ancho_t = ANCHO - 20.0;
        let texto = self.ui.envolver(&con_teclas(&g.texto, &self.cfg.teclas, &self.cfg.raton), ancho_t, 12.0);
        let titulo = self.ui.envolver_ex(&g.titulo, ancho_t, 13.0, true);
        let premio = if g.premio.is_empty() { vec![] } else { self.ui.envolver(&format!("Premio: {}", g.premio), ancho_t, 11.0) };
        let plegado = self.tutorial.plegado;
        let alto = if plegado {
            24.0 + titulo.len() as f32 * 16.0
        } else {
            24.0 + titulo.len() as f32 * 16.0
                + 3.0
                + texto.len() as f32 * 15.0
                + if g.meta > 0 { 18.0 } else { 0.0 }
                + if premio.is_empty() { 0.0 } else { 4.0 + premio.len() as f32 * 13.0 }
                + 31.0
        };
        // Del lado en que no tape el lugar; si no estorba en ninguno, se queda donde está.
        let lado = |izq: bool| r(if izq { 6.0 } else { vista.w - ANCHO - 6.0 }, 22.0, ANCHO, alto);
        if let Some(h) = &self.mundo.huella {
            let (px, py) = self.mundo.en_vista(h.meta.0, h.meta.1);
            let tapa = |a: R| px + 48.0 > a.x && px - 16.0 < a.x + a.w && py + 40.0 > a.y && py - 56.0 < a.y + a.h;
            if tapa(lado(self.tutorial.izquierda)) && !tapa(lado(!self.tutorial.izquierda)) {
                self.tutorial.izquierda ^= true;
            }
        }
        let a = lado(self.tutorial.izquierda);
        self.tutorial.panel = Some(a);
        let a = r(vista.x + a.x, vista.y + a.y, a.w, a.h);
        let ahora = get_time();
        let nuevo = (1.0 - (ahora - self.tutorial.desde) / BRILLO).clamp(0.0, 1.0) as f32;
        self.ui.rect(r(a.x + 2.0, a.y + 3.0, a.w, a.h), Color::new(0.0, 0.0, 0.0, 0.35));
        self.ui.rect_degradado(a, Color::new(0.16, 0.11, 0.06, 0.93), Color::new(0.06, 0.04, 0.02, 0.93));
        self.ui.borde(a, Color::new(0.02, 0.01, 0.0, 1.0));
        let late = nuevo * (0.6 + 0.4 * (ahora * 9.0).sin() as f32);
        let marco = Color::new(0.69 + 0.31 * late, 0.54 + 0.36 * late, 0.26 + 0.34 * late, 1.0);
        self.ui.borde(r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0), marco);
        if late > 0.0 {
            self.ui.borde(r(a.x - 1.0, a.y - 1.0, a.w + 2.0, a.h + 2.0), Color::new(1.0, 0.85, 0.4, late));
        }
        let x = a.x + 10.0;
        let cual = if g.total > 0 { format!("Tutorial: paso {} de {}", g.numero, g.total) } else { "Tarea para tu nivel".into() };
        self.ui.texto_caja(&cual, r(x, a.y + 5.0, ancho_t - 20.0, 13.0), Alin::Izq, 10.5, APAGADO, false, Trazo::Sombra);
        // Achicar y agrandar.
        let b = r(a.x + a.w - 21.0, a.y + 5.0, 15.0, 14.0);
        let sobre = b.contiene(self.ui.mouse);
        self.ui.rect(b, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(b, if sobre { DORADO } else { Color::new(0.55, 0.43, 0.21, 1.0) });
        self.ui.rect(r(b.x + 4.0, b.y + 6.0, 7.0, 2.0), CLARO);
        if plegado {
            self.ui.rect(r(b.x + 6.5, b.y + 3.5, 2.0, 7.0), CLARO);
        }
        self.ui.ayuda_si(b, if plegado { "Ver el paso" } else { "Achicar" });
        if self.boton_fondo(b) {
            self.tutorial.plegado = !plegado;
        }
        let mut y = a.y + 20.0;
        for l in &titulo {
            self.ui.texto_caja(l, r(x, y, ancho_t, 16.0), Alin::Izq, 13.0, DORADO, true, Trazo::Sombra);
            y += 16.0;
        }
        if !plegado {
            y += 3.0;
            for l in &texto {
                self.ui.texto_caja(l, r(x, y, ancho_t, 15.0), Alin::Izq, 12.0, CLARO, false, Trazo::Sombra);
                y += 15.0;
            }
            if g.meta > 0 {
                let c = r(x, y + 4.0, ancho_t, 11.0);
                self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.6));
                let f = (g.hecho as f32 / g.meta as f32).clamp(0.0, 1.0);
                self.ui.rect(r(c.x + 1.0, c.y + 1.0, (c.w - 2.0) * f, c.h - 2.0), Color::new(0.62, 0.45, 0.14, 1.0));
                self.ui.borde(c, Color::new(0.55, 0.43, 0.21, 1.0));
                self.ui.texto_caja(&format!("{} de {}", g.hecho, g.meta), c, Alin::Centro, 10.0, WHITE, true, Trazo::Contorno);
                y += 18.0;
            }
            if !premio.is_empty() {
                y += 4.0;
                for l in &premio {
                    self.ui.texto_caja(l, r(x, y, ancho_t, 13.0), Alin::Izq, 11.0, APAGADO, false, Trazo::Sombra);
                    y += 13.0;
                }
            }
            y += 6.0;
            let w = (ancho_t - 6.0) / 2.0;
            if self.ui.boton_oscuro(r(x, y, w, 18.0), "Saltear paso", true) {
                self.comando_extra("TUTORIAL PASO");
            }
            if self.ui.boton_oscuro(r(x + w + 6.0, y, w, 18.0), "Omitir todo", true) {
                self.tutorial.confirmar = true;
            }
        }
        // Un clic en el panel no camina ni ataca en el mundo.
        if a.contiene(self.ui.mouse) && (self.ui.click || self.ui.click_der) {
            self.ui.click_usado = true;
        }
    }

    /// La bienvenida, el final y la pregunta de omitir: encima de todo, y hay que contestar.
    pub fn dialogo_tutorial(&mut self) {
        if self.pantalla != Pantalla::Juego || !self.tutorial.abierto() {
            return;
        }
        let Some(g) = self.tutorial.guia.clone() else { return };
        self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), Color::new(0.0, 0.0, 0.0, 0.55));
        if self.tutorial.confirmar {
            let t = "Dejás de ver los pasos, las huellas y las tareas por nivel, y no cobrás los premios que faltan. Si lo querés de nuevo, escribí /TUTORIAL.";
            match self.dialogo_oscuro(Some("¿Omitir el tutorial?"), t, &["Seguir con él", "Omitir todo"]) {
                Some(1) => self.comando_extra("TUTORIAL OMITIR"),
                None if !self.ui.escape => return,
                _ => {}
            }
            self.tutorial.confirmar = false;
            return;
        }
        let (titulo, botones): (_, &[&str]) = if g.fase == fase_tutorial::BIENVENIDA {
            ("¿Primera vez por acá?", &["Empezar", "Ya sé jugar"])
        } else {
            ("Listo, ya sabés jugar", &["Seguir"])
        };
        let que = self.dialogo_oscuro(Some(titulo), &con_teclas(&g.texto, &self.cfg.teclas, &self.cfg.raton), botones);
        match (g.fase, que) {
            (_, None) => return,
            (fase_tutorial::BIENVENIDA, Some(0)) => self.comando_extra("TUTORIAL EMPEZAR"),
            (fase_tutorial::BIENVENIDA, _) => self.comando_extra("TUTORIAL OMITIR"),
            _ => {}
        }
        self.tutorial.guia = None;
    }

    /// La huella y el lugar en el minimapa (un píxel por baldosa).
    pub fn tutorial_en_minimapa(&self, x: f32, y: f32) {
        let Some(h) = &self.mundo.huella else { return };
        for (i, &(cx, cy)) in h.camino.iter().enumerate() {
            if i % 3 != 2 {
                self.ui.rect(r(x + cx as f32 - 1.0, y + cy as f32 - 1.0, 1.0, 1.0), DORADO);
            }
        }
        self.marca_en_mapa(x + h.meta.0 as f32, y + h.meta.1 as f32);
    }

    /// Rombo dorado que late.
    pub fn marca_en_mapa(&self, x: f32, y: f32) {
        let g = 3.5 + ((get_time() * 5.0).sin() * 1.0) as f32;
        let (x, y, k) = (self.ui.x(x), self.ui.y(y), self.ui.escala);
        draw_poly(x, y, 4, (g + 1.5) * k, 0.0, BLACK);
        draw_poly(x, y, 4, g * k, 0.0, DORADO);
    }

    /// Marca la celda de un mapa grande que es el destino del paso.
    pub fn tutorial_en_celda(&self, c: R) {
        let a = 0.75 + 0.25 * (get_time() * 5.0).sin() as f32;
        let d = Color::new(DORADO.r, DORADO.g, DORADO.b, a);
        self.ui.rect(c, Color::new(d.r, d.g, d.b, a * 0.30));
        for k in 0..3 {
            let k = k as f32;
            self.ui.borde(r(c.x - k, c.y - k, c.w + 2.0 * k, c.h + 2.0 * k), d);
        }
        let t = "Seguí por acá";
        let w = self.ui.ancho_texto_ex(t, 11.0, true);
        let x = (c.x + (c.w - w) / 2.0).max(6.0);
        self.ui.rect(r(x - 3.0, c.y + c.h + 3.0, w + 6.0, 15.0), Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.texto_contorno(t, x, c.y + c.h + 4.0, 11.0, DORADO, true);
    }

    /// Remarca la casilla si tiene el objeto del paso.
    pub fn tutorial_en_casilla(&self, c: R, it: &Item) {
        if it.obj == 0 || it.equipado || self.tutorial.paso().map_or(true, |g| g.obj != it.obj) {
            return;
        }
        let a = 0.55 + 0.45 * (get_time() * 6.0).sin() as f32;
        let d = Color::new(DORADO.r, DORADO.g, DORADO.b, a);
        self.ui.rect(c, Color::new(d.r, d.g, d.b, a * 0.22));
        for k in -1..2 {
            let k = k as f32;
            self.ui.borde(r(c.x + k, c.y + k, c.w - 2.0 * k, c.h - 2.0 * k), d);
        }
    }
}

/// `/PROBARVENTANA TUTORIAL [bienvenida|listo|n]`: sin un servidor que lo mande.
pub fn demo(app: &mut App, arg: &str) {
    let mut g = GuiaTutorial { fase: fase_tutorial::PASO, ..Default::default() };
    match arg.trim() {
        "bienvenida" => {
            g.fase = fase_tutorial::BIENVENIDA;
            g.texto = "Te acompaño en siete pasos cortos: comprar tu primera armadura, encontrar el Newbie Dungeon y cazar tus primeras criaturas. Cada paso tiene su premio.".into();
        }
        "listo" => {
            g.fase = fase_tutorial::LISTO;
            g.texto = "Ya sabés lo básico. Seguí cazando: cuando haya algo nuevo para tu nivel te lo marco acá.".into();
        }
        _ => {
            (g.numero, g.total) = (5, 7);
            g.titulo = "Cazá tus primeras criaturas".into();
            g.texto = "Apretá {combate} para entrar en modo combate, mirá a la criatura y pegale con {atacar}.".into();
            g.premio = "3.000 de experiencia y 300 de oro".into();
            g.aviso = "¡Bien! Ganaste 2.000 de experiencia.".into();
            (g.hecho, g.meta, g.obj) = (2, 5, 38);
            (g.mapa, g.destino) = (app.mundo.mapa, app.mundo.mapa);
            (g.x, g.y) = ((app.mundo.user_x + 7).clamp(1, 100) as u8, (app.mundo.user_y + 4).clamp(1, 100) as u8);
        }
    }
    app.recibir_tutorial(g);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_camino_rodea_y_llega() {
        // Una pared vertical con un hueco abajo.
        let libre = |x: i32, y: i32| x != 10 || y == 20;
        let c = camino((5, 15), (15, 15), false, libre);
        assert_eq!(c.last(), Some(&(15, 15)));
        assert!(c.contains(&(10, 20)));
        assert_eq!(c.len(), 10 + 2 * 5);
        let mut antes = (5, 15);
        for p in &c {
            assert_eq!((p.0 - antes.0).abs() + (p.1 - antes.1).abs(), 1);
            assert!(libre(p.0, p.1));
            antes = *p;
        }
        // A una criatura se llega al lado aunque su baldosa esté tapada.
        let c = camino((5, 15), (8, 15), true, |x, y| (x, y) != (8, 15));
        assert_eq!(c, [(6, 15), (7, 15)]);
        // Detrás de un mostrador: hasta el mostrador.
        assert_eq!(camino((5, 15), (12, 15), true, |x, _| x < 10), [(6, 15), (7, 15), (8, 15), (9, 15)]);
        assert!(camino((5, 15), (14, 15), true, |x, _| x < 10).is_empty());
        assert!(camino((5, 15), (15, 15), false, |x, _| x != 10).is_empty());
        assert!(camino((5, 15), (5, 15), false, |_, _| true).is_empty());
        assert!(camino((0, 15), (5, 15), false, |_, _| true).is_empty());
    }

    #[test]
    fn dice_las_teclas_del_jugador() {
        let mut k = Teclas::default();
        let mut m = Raton::default();
        let t = "Caminá con {mover}, {combate}, {atacar} y {usar}. Hacele {hablar}.";
        assert!(!con_teclas(t, &k, &m).contains('{') && con_teclas(t, &k, &m).contains("Hacele clic derecho"));
        m.derecho = "atacar".into();
        (k.flechas_tambien, k.wasd) = (false, true);
        k.atacar = "Espacio".into();
        let s = con_teclas(t, &k, &m);
        assert!(s.contains("W A S D") && s.contains("Espacio") && s.contains("Hacele doble clic"), "{s}");
    }
}
