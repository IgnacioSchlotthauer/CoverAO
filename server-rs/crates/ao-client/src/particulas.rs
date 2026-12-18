//! Partículas (`Particle_Group_*` de `clsEngineDX8.cls`): grupos en una baldosa del mapa o
//! pegados a un personaje, con los parámetros de `Init/particulas.ini`.

use crate::recursos::{Recursos, VELOCIDAD_BASE};
use ao_recursos::indices::Stream;
use macroquad::prelude::*;

#[derive(Clone, Default)]
struct Particula {
    grh: i32,
    x: f32,
    y: f32,
    vx: f32,
    vy: f32,
    angulo: f32,
    vida: i32,
    friccion: i32,
}

#[derive(Clone)]
pub struct Grupo {
    /// Número de `particulas.ini`.
    pub tipo: usize,
    s: Stream,
    particulas: Vec<Particula>,
    color: Color,
    contador: f32,
    /// Momento de creación (segundos) y vida en ms (-1 = infinita).
    nacio: f64,
    vida_ms: i32,
}

fn azar(a: i32, b: i32) -> i32 {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    if lo == hi {
        lo
    } else {
        macroquad::rand::gen_range(lo, hi + 1)
    }
}

fn azar_f(a: f32, b: f32) -> f32 {
    let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
    if lo == hi {
        lo
    } else {
        macroquad::rand::gen_range(lo, hi)
    }
}

impl Grupo {
    /// `General_Particle_Create`: `vida_ms = 0` usa el `life_counter` del `.ini`.
    pub fn nuevo(r: &Recursos, tipo: usize, vida_ms: i32) -> Option<Grupo> {
        let s = r.streams.get(tipo)?.clone();
        if s.num_particulas <= 0 || s.grh_list.is_empty() {
            return None;
        }
        let mut cr = 0.0;
        let mut cg = 0.0;
        let mut cb = 0.0;
        for c in &s.colores {
            cr += c[0] as f32;
            cg += c[1] as f32;
            cb += c[2] as f32;
        }
        let color = Color::new(cr / 1020.0, cg / 1020.0, cb / 1020.0, 1.0);
        let vida = if vida_ms == 0 {
            s.life_counter
        } else {
            vida_ms
        };
        Some(Grupo {
            tipo,
            particulas: vec![Particula::default(); s.num_particulas.min(2000) as usize],
            s,
            color,
            contador: 0.0,
            nacio: get_time(),
            vida_ms: vida,
        })
    }

    /// ¿Terminó su vida?
    pub fn muerto(&self) -> bool {
        self.vida_ms != -1 && (get_time() - self.nacio) * 1000.0 > self.vida_ms as f64
    }

    /// `Particle_Group_Render` en (x, y) de la pantalla del mundo.
    pub fn dibujar(&mut self, r: &mut Recursos, x: f32, y: f32, ms: f32) {
        self.contador += ms * VELOCIDAD_BASE;
        let mover = if self.contador > self.s.speed {
            self.contador = 0.0;
            true
        } else {
            false
        };
        let aditivo = self.s.alpha_blend && r.aditivo.is_some();
        if aditivo {
            if let Some(m) = &r.aditivo {
                gl_use_material(m);
            }
        }
        let s = &self.s;
        for p in self.particulas.iter_mut() {
            if mover {
                if p.vida <= 0 {
                    p.grh = s.grh_list[azar(0, s.grh_list.len() as i32 - 1) as usize];
                    p.x = (azar(s.x1, s.x2) - 16) as f32;
                    p.y = (azar(s.y1, s.y2) - 16) as f32;
                    p.vx = azar(s.vecx1, s.vecx2) as f32;
                    p.vy = azar(s.vecy1, s.vecy2) as f32;
                    p.angulo = s.angulo as f32;
                    p.vida = azar(s.life1, s.life2);
                    p.friccion = s.friction;
                } else {
                    if s.gravity {
                        p.vy += s.grav_strength as f32;
                        if p.y > 0.0 {
                            p.vy = s.bounce_strength as f32;
                        }
                    }
                    if s.spin {
                        p.angulo += azar_f(s.spin_speed_l, s.spin_speed_h) / 100.0;
                    }
                    if s.x_move {
                        p.vx = azar(s.move_x1, s.move_x2) as f32;
                    }
                    if s.y_move {
                        p.vy = azar(s.move_y1, s.move_y2) as f32;
                    }
                }
                let f = if p.friccion == 0 { 1 } else { p.friccion };
                // `\` de VB6: división entera.
                p.x += ((p.vx as i32) / f) as f32;
                p.y += ((p.vy as i32) / f) as f32;
                p.vida -= 1;
            }
            if p.grh <= 0 {
                continue;
            }
            let (w, h) = r.tamano(p.grh);
            let (dw, dh) = if s.resize && s.rx > 0 && s.ry > 0 {
                (s.rx as f32, s.ry as f32)
            } else {
                (w, h)
            };
            let mut px = x + p.x;
            let mut py = y + p.y;
            // Centrado de `Grh_Render`.
            if dw != 32.0 {
                px = px - (dw / 32.0 * 16.0).floor() + 16.0;
            }
            if dh != 32.0 {
                py = py - dh + 32.0;
            }
            let cuadro = if r.cuadros(p.grh) > 1 {
                ((get_time() * 8.0) as usize) % r.cuadros(p.grh)
            } else {
                0
            };
            let rot = if s.spin { p.angulo } else { 0.0 };
            r.dibujar_grh_escalado(p.grh, cuadro, px, py, dw, dh, self.color, rot);
        }
        if aditivo {
            gl_use_default_material();
        }
    }
}
