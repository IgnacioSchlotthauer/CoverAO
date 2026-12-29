//! Cursores propios del juego: uno por cada cosa que hace el click.
//!
//! - **Normal**: el guantelete de `Recursos/MAIN.cur` del cliente viejo
//!   (`assets/cursores/normal.png`, con su punto de click en 5,3).
//! - **Hechizo**: una mira de precisión celeste con el punto exacto en el centro.
//! - **Proyectiles**: una mira roja de esquinas, también con el punto en el centro.
//! - **Trabajo**: una mira dorada chica y, al costado, la herramienta del oficio (caña,
//!   hacha, piquete, martillo, serrucho) dibujada con el gráfico del juego.
//! - **Robar** / **Domar**: el guantelete con unas monedas o una huella.
//! - Con el mouse sobre una criatura que no ataca (comerciantes, sacerdotes, banqueros...):
//!   el guantelete con un globo de diálogo; sobre un objeto del piso, con un brillo; al
//!   arrastrar un ítem a la barra de atajos, con flechas.
//!
//! Se dibujan encima de todo, en el lugar del cursor del sistema (que se esconde). En
//! Opciones → Mouse se elige el tamaño (C-284) o se vuelve al cursor del sistema.

use crate::app::App;
use crate::ui::r;
use macroquad::prelude::*;

/// Skills que cambian el click (`eSkill` + `FundirMetal`).
pub const SKILL_PROYECTILES: u8 = 6;
/// Armas arrojadizas (D-165): se apunta como con el arco.
pub const SKILL_ARROJADIZAS: u8 = 5;
/// Botánica (D-162): juntar raíces con las tijeras.
pub const SKILL_BOTANICA: u8 = 21;
pub const SKILL_MAGIA: u8 = 8;
pub const SKILL_DOMAR: u8 = 12;
pub const SKILL_ROBAR: u8 = 14;
pub const SKILL_PESCA: u8 = 18;
pub const SKILL_MINERIA: u8 = 19;
pub const SKILL_TALAR: u8 = 20;
pub const SKILL_HERRERIA: u8 = 22;
pub const SKILL_CARPINTERIA: u8 = 23;
pub const SKILL_FUNDIR: u8 = 88;

/// Tamaños de `[video] cursor_tam` (C-284).
pub const TAMANOS: [&str; 3] = ["Normal", "Grande", "Enorme"];

/// Punto de click del guantelete (el *hotspot* de `MAIN.cur`).
const PUNTO_NORMAL: (f32, f32) = (5.0, 3.0);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cursor {
    Normal,
    Hechizo,
    Proyectil,
    /// Con el skill de trabajo.
    Trabajo(u8),
    Robar,
    Domar,
    Hablar,
    Agarrar,
    Arrastrar,
}

/// Qué hay bajo el mouse en el mundo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sobre {
    Nada,
    /// Una criatura que no es un jugador (privilegios 0).
    Npc,
    /// Un objeto tirado en el piso.
    Objeto,
}

/// Elige el cursor: primero lo que va a hacer el click (skill pendiente), después si se está
/// arrastrando algo y por último lo que hay bajo el mouse.
pub fn elegir(skill: u8, arrastrando: bool, sobre: Sobre) -> Cursor {
    match skill {
        SKILL_MAGIA => return Cursor::Hechizo,
        SKILL_PROYECTILES | SKILL_ARROJADIZAS => return Cursor::Proyectil,
        SKILL_ROBAR => return Cursor::Robar,
        SKILL_DOMAR => return Cursor::Domar,
        0 => {}
        s => return Cursor::Trabajo(s),
    }
    if arrastrando {
        return Cursor::Arrastrar;
    }
    match sobre {
        Sobre::Npc => Cursor::Hablar,
        Sobre::Objeto => Cursor::Agarrar,
        Sobre::Nada => Cursor::Normal,
    }
}

/// Gráfico (Grh) de la herramienta de cada trabajo (los de `obj.dat`).
pub fn grh_herramienta(skill: u8) -> i32 {
    match skill {
        SKILL_PESCA => 574,                   // Caña de Pesca
        SKILL_MINERIA => 608,                 // Piquete de Minero
        SKILL_TALAR => 565,                   // Hacha de Leñador
        SKILL_HERRERIA | SKILL_FUNDIR => 726, // Martillo de Herrero
        SKILL_CARPINTERIA => 607,             // Serrucho
        SKILL_BOTANICA => 982,                // Tijeras
        _ => 0,
    }
}

const NEGRO: Color = Color::new(0.0, 0.0, 0.0, 0.9);

impl App {
    /// Qué hay bajo el mouse en la vista del mundo.
    fn sobre_mouse(&self) -> Sobre {
        // Con una ventana abierta el clic no llega al mundo.
        if self.pantalla != crate::app::Pantalla::Juego || self.v.alguna_modal() {
            return Sobre::Nada;
        }
        let v = self.vista();
        if !v.contiene(self.ui.mouse) {
            return Sobre::Nada;
        }
        let (x, y) = self
            .mundo
            .baldosa_en(self.ui.mouse.x - v.x, self.ui.mouse.y - v.y);
        let Some(b) = self.mundo.b(x, y) else {
            return Sobre::Nada;
        };
        if b.personaje != 0 && b.personaje != self.mundo.user_char {
            if let Some(p) = self.mundo.personajes.get(&b.personaje) {
                if crate::mundo::es_codigo_npc(p.privilegios)
                    && !p.nombre.is_empty()
                    && !p.invisible
                {
                    return Sobre::Npc;
                }
            }
        }
        if b.obj.is_some() {
            return Sobre::Objeto;
        }
        Sobre::Nada
    }

    /// Esconde o muestra el cursor del sistema según la opción.
    fn aplicar_cursor_sistema(&mut self) {
        let propio = self.cfg.video.cursor_propio && !crate::pantalla::eligiendo_archivo();
        if self.cursor_oculto != propio {
            show_mouse(!propio);
            self.cursor_oculto = propio;
        }
    }

    /// Dibuja el cursor encima de todo (al final del cuadro).
    pub fn dibujar_cursor(&mut self) {
        self.aplicar_cursor_sistema();
        if !self.cursor_oculto {
            return;
        }
        let arrastrando = self
            .arrastre
            .as_ref()
            .is_some_and(|a| (a.desde - self.ui.mouse).length() > 4.0);
        let skill = if self.pantalla == crate::app::Pantalla::Juego {
            self.usando_skill
        } else {
            0
        };
        let c = elegir(skill, arrastrando, self.sobre_mouse());
        let (mx, my) = mouse_position();
        // Tamaño: el de la interfaz, sin achicarlo nunca.
        let tam = self.cfg.video.cursor_tam;
        let s = escala_mira(self.ui.escala, tam);
        match c {
            Cursor::Hechizo => mira_hechizo(mx, my, s),
            Cursor::Proyectil => mira_proyectil(mx, my, s),
            Cursor::Trabajo(sk) => {
                let g = grh_herramienta(sk);
                if g > 0 {
                    // La herramienta abajo a la derecha de la mira, un poco transparente.
                    let (ux, uy) = (self.ui.mouse.x, self.ui.mouse.y);
                    self.ui.rect(
                        r(ux + 7.0, uy + 7.0, 26.0, 26.0),
                        Color::new(0.0, 0.0, 0.0, 0.45),
                    );
                    self.grh_ui(g, ux + 8.0, uy + 8.0, 24.0, 24.0, WHITE);
                }
                mira_trabajo(mx, my, s);
            }
            otro => {
                let k = escala_guantelete(self.ui.escala, tam);
                self.guantelete(mx, my, k);
                let (bx, by) = (mx + 20.0 * k, my + 20.0 * k);
                match otro {
                    Cursor::Robar => monedas(bx, by, s),
                    Cursor::Domar => huella(bx, by, s),
                    Cursor::Hablar => globo(bx, by, s),
                    Cursor::Agarrar => brillo(bx, by, s),
                    Cursor::Arrastrar => flechas(bx, by, s),
                    _ => {}
                }
            }
        }
    }

    /// Los punteros en un cuadro, para elegir el tamaño en Opciones.
    pub(crate) fn muestra_de_punteros(&mut self, a: crate::ui::R, tam: u8) {
        let e = self.ui.escala;
        let (y, s) = (self.ui.y(a.y + a.h / 2.0), escala_mira(e, tam));
        let k = escala_guantelete(e, tam);
        let x = |u: &crate::ui::Ui, f: f32| u.x(a.x + a.w * f);
        let (x1, x2, x3) = (x(&self.ui, 0.24), x(&self.ui, 0.58), x(&self.ui, 0.84));
        self.guantelete(x1 - 11.0 * k, y - 13.0 * k, k);
        mira_hechizo(x2, y, s);
        mira_proyectil(x3, y, s);
    }

    fn guantelete(&mut self, mx: f32, my: f32, k: f32) {
        let t = self.cursor_tex.get_or_insert_with(|| {
            let t = Texture2D::from_file_with_format(
                include_bytes!("../assets/cursores/normal.png"),
                Some(ImageFormat::Png),
            );
            t.set_filter(FilterMode::Nearest);
            t
        });
        draw_texture_ex(
            t,
            (mx - PUNTO_NORMAL.0 * k).round(),
            (my - PUNTO_NORMAL.1 * k).round(),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(32.0 * k, 32.0 * k)),
                ..Default::default()
            },
        );
    }
}

/// Escala de las miras: la de la interfaz, sin achicarlas nunca, y el tamaño elegido.
fn escala_mira(interfaz: f32, tam: u8) -> f32 {
    interfaz.max(1.0) * (1.0 + 0.5 * tam.min(2) as f32)
}

/// La del guantelete, siempre entera para que el pixel art no se deforme.
fn escala_guantelete(interfaz: f32, tam: u8) -> f32 {
    interfaz.max(1.0).round() + tam.min(2) as f32
}

/// Línea con borde negro (para que se vea sobre cualquier fondo).
fn linea(x1: f32, y1: f32, x2: f32, y2: f32, g: f32, c: Color) {
    draw_line(x1, y1, x2, y2, g + 2.0, NEGRO);
    draw_line(x1, y1, x2, y2, g, c);
}

fn circulo(x: f32, y: f32, rad: f32, g: f32, c: Color) {
    draw_circle_lines(x, y, rad, g + 2.0, NEGRO);
    draw_circle_lines(x, y, rad, g, c);
}

fn punto(x: f32, y: f32, rad: f32, c: Color) {
    draw_circle(x, y, rad + 1.0, NEGRO);
    draw_circle(x, y, rad, c);
}

/// Mira de hechizo: círculo, cuatro marcas que no tapan el centro y el punto exacto.
fn mira_hechizo(x: f32, y: f32, s: f32) {
    let c = Color::new(0.55, 0.92, 1.0, 1.0);
    let g = (1.4 * s).max(1.4);
    circulo(x, y, 10.0 * s, g, c);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        linea(
            x + dx * 4.0 * s,
            y + dy * 4.0 * s,
            x + dx * 15.0 * s,
            y + dy * 15.0 * s,
            g,
            c,
        );
    }
    punto(x, y, 1.3 * s, Color::new(1.0, 0.25, 0.25, 1.0));
}

/// Mira de proyectiles: cuatro esquinas, cruz fina y el punto.
fn mira_proyectil(x: f32, y: f32, s: f32) {
    let c = Color::new(1.0, 0.35, 0.25, 1.0);
    let g = (1.5 * s).max(1.5);
    let (a, l) = (11.0 * s, 5.0 * s);
    for (sx, sy) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        linea(x + sx * a, y + sy * a, x + sx * (a - l), y + sy * a, g, c);
        linea(x + sx * a, y + sy * a, x + sx * a, y + sy * (a - l), g, c);
    }
    linea(x - 6.0 * s, y, x - 2.5 * s, y, g * 0.8, c);
    linea(x + 2.5 * s, y, x + 6.0 * s, y, g * 0.8, c);
    linea(x, y - 6.0 * s, x, y - 2.5 * s, g * 0.8, c);
    linea(x, y + 2.5 * s, x, y + 6.0 * s, g * 0.8, c);
    punto(x, y, 1.2 * s, WHITE);
}

/// Mira chica dorada para los trabajos.
fn mira_trabajo(x: f32, y: f32, s: f32) {
    let c = Color::new(1.0, 0.84, 0.30, 1.0);
    let g = (1.3 * s).max(1.3);
    circulo(x, y, 6.0 * s, g, c);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        linea(
            x + dx * 3.0 * s,
            y + dy * 3.0 * s,
            x + dx * 9.0 * s,
            y + dy * 9.0 * s,
            g,
            c,
        );
    }
    punto(x, y, 1.0 * s, WHITE);
}

fn monedas(x: f32, y: f32, s: f32) {
    let oro = Color::new(1.0, 0.82, 0.2, 1.0);
    for (dx, dy) in [(-4.0, 2.0), (3.0, 3.0), (0.0, -3.0)] {
        punto(x + dx * s, y + dy * s, 3.2 * s, oro);
        draw_circle(
            x + dx * s - 0.8 * s,
            y + dy * s - 0.8 * s,
            1.0 * s,
            Color::new(1.0, 1.0, 0.8, 1.0),
        );
    }
}

fn huella(x: f32, y: f32, s: f32) {
    let c = Color::new(0.62, 0.42, 0.22, 1.0);
    punto(x, y + 2.0 * s, 3.6 * s, c);
    for (dx, dy) in [(-4.5, -3.0), (-1.5, -5.5), (1.5, -5.5), (4.5, -3.0)] {
        punto(x + dx * s, y + dy * s, 1.6 * s, c);
    }
}

fn globo(x: f32, y: f32, s: f32) {
    let (w, h) = (16.0 * s, 10.0 * s);
    let (x0, y0) = (x - w / 2.0, y - h / 2.0);
    draw_rectangle(x0 - 1.0, y0 - 1.0, w + 2.0, h + 2.0, NEGRO);
    draw_rectangle(x0, y0, w, h, Color::new(1.0, 0.97, 0.88, 1.0));
    draw_triangle(
        vec2(x0 + 3.0 * s, y0 + h),
        vec2(x0 + 8.0 * s, y0 + h),
        vec2(x0 + 2.0 * s, y0 + h + 4.0 * s),
        Color::new(1.0, 0.97, 0.88, 1.0),
    );
    for k in 0..3 {
        draw_circle(
            x0 + (4.0 + 4.0 * k as f32) * s,
            y,
            1.1 * s,
            Color::new(0.25, 0.18, 0.1, 1.0),
        );
    }
}

fn brillo(x: f32, y: f32, s: f32) {
    let c = Color::new(1.0, 0.92, 0.5, 1.0);
    let g = (1.3 * s).max(1.3);
    linea(x - 5.0 * s, y, x + 5.0 * s, y, g, c);
    linea(x, y - 5.0 * s, x, y + 5.0 * s, g, c);
    linea(
        x - 3.0 * s,
        y - 3.0 * s,
        x + 3.0 * s,
        y + 3.0 * s,
        g * 0.7,
        c,
    );
    linea(
        x - 3.0 * s,
        y + 3.0 * s,
        x + 3.0 * s,
        y - 3.0 * s,
        g * 0.7,
        c,
    );
}

fn flechas(x: f32, y: f32, s: f32) {
    let c = WHITE;
    let g = (1.3 * s).max(1.3);
    let l = 6.0 * s;
    linea(x - l, y, x + l, y, g, c);
    linea(x, y - l, x, y + l, g, c);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        let (px, py) = (x + dx * l, y + dy * l);
        // Punta de cada flecha.
        linea(
            px,
            py,
            px - dx * 2.5 * s - dy * 2.5 * s,
            py - dy * 2.5 * s - dx * 2.5 * s,
            g,
            c,
        );
        linea(
            px,
            py,
            px - dx * 2.5 * s + dy * 2.5 * s,
            py - dy * 2.5 * s + dx * 2.5 * s,
            g,
            c,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn que_cursor_va() {
        assert_eq!(elegir(0, false, Sobre::Nada), Cursor::Normal);
        assert_eq!(elegir(SKILL_MAGIA, true, Sobre::Npc), Cursor::Hechizo);
        assert_eq!(
            elegir(SKILL_PROYECTILES, false, Sobre::Nada),
            Cursor::Proyectil
        );
        assert_eq!(
            elegir(SKILL_ARROJADIZAS, false, Sobre::Nada),
            Cursor::Proyectil
        );
        assert_eq!(
            elegir(SKILL_PESCA, false, Sobre::Nada),
            Cursor::Trabajo(SKILL_PESCA)
        );
        assert_eq!(elegir(SKILL_ROBAR, false, Sobre::Nada), Cursor::Robar);
        assert_eq!(elegir(SKILL_DOMAR, false, Sobre::Nada), Cursor::Domar);
        assert_eq!(elegir(0, true, Sobre::Npc), Cursor::Arrastrar);
        assert_eq!(elegir(0, false, Sobre::Npc), Cursor::Hablar);
        assert_eq!(elegir(0, false, Sobre::Objeto), Cursor::Agarrar);
    }

    #[test]
    fn herramientas() {
        for s in [
            SKILL_PESCA,
            SKILL_MINERIA,
            SKILL_TALAR,
            SKILL_HERRERIA,
            SKILL_FUNDIR,
            SKILL_CARPINTERIA,
            SKILL_BOTANICA,
        ] {
            assert!(grh_herramienta(s) > 0);
        }
        assert_eq!(grh_herramienta(SKILL_MAGIA), 0);
    }
}
