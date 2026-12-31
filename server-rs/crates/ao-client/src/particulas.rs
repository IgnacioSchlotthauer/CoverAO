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
    /// Arriba a la izquierda, arriba a la derecha, abajo a la derecha y abajo a la izquierda. `None`: la luz del mapa.
    colores: [Option<Color>; 4],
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

/// C-287: los `ColorSet` del `.ini`, uno por esquina. El original los arma con `RGB()` de VB6, que deja el rojo en el byte
/// de abajo, y se los pasa a Direct3D, que ahí espera el azul: se ven con el rojo y el azul cambiados, y así están elegidos
/// ("Fire" es `0,146,255`, naranja). El negro es "sin color": la luz del mapa (`Device_Box_Textured_Render`). Los que se
/// agrandan van siempre en blanco (`Device_Box_Textured_Render_Advance`).
fn esquinas(s: &Stream) -> [Option<Color>; 4] {
    // `Geometry_Create_Box`: abajo a la izquierda, arriba a la izquierda, abajo a la derecha, arriba a la derecha.
    [1, 3, 2, 0].map(|k| {
        let [r, g, b] = s.colores[k];
        if s.resize {
            Some(WHITE)
        } else if (r, g, b) == (0, 0, 0) {
            None
        } else {
            Some(Color::from_rgba(b, g, r, 255))
        }
    })
}

impl Grupo {
    /// `General_Particle_Create`: `vida_ms = 0` usa el `life_counter` del `.ini`.
    pub fn nuevo(r: &Recursos, tipo: usize, vida_ms: i32) -> Option<Grupo> {
        let s = r.streams.get(tipo)?.clone();
        if s.num_particulas <= 0 || s.grh_list.is_empty() {
            return None;
        }
        let colores = esquinas(&s);
        let vida = if vida_ms == 0 {
            s.life_counter
        } else {
            vida_ms
        };
        Some(Grupo {
            tipo,
            particulas: vec![Particula::default(); s.num_particulas.min(2000) as usize],
            s,
            colores,
            contador: 0.0,
            nacio: get_time(),
            vida_ms: vida,
        })
    }

    /// La misma partícula, toda de otro color.
    pub fn tenir(&mut self, color: Color) {
        self.colores = [Some(color); 4];
    }

    /// ¿Terminó su vida?
    pub fn muerto(&self) -> bool {
        self.vida_ms != -1 && (get_time() - self.nacio) * 1000.0 > self.vida_ms as f64
    }

    /// `Particle_Group_Render` en (x, y) de la pantalla del mundo.
    pub fn dibujar(&mut self, r: &mut Recursos, (x, y): (f32, f32), luz: Color, ms: f32) {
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
        let colores = self.colores.map(|c| c.unwrap_or(luz));
        let mut dibujos = Vec::with_capacity(self.particulas.len());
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
                // `Particle_Render` le pasa `rx` al alto y `ry` al ancho.
                (s.ry as f32, s.rx as f32)
            } else {
                (w, h)
            };
            let mut px = x + p.x;
            let mut py = y + p.y;
            // Centrado de `Grh_Render`.
            if w != 32.0 {
                px = px - (w / 32.0 * 16.0).floor() + 16.0;
            }
            if h != 32.0 {
                py = py - h + 32.0;
            }
            let cuadro = if r.cuadros(p.grh) > 1 {
                ((get_time() * 8.0) as usize) % r.cuadros(p.grh)
            } else {
                0
            };
            let rot = if s.spin { p.angulo } else { 0.0 };
            dibujos.push(crate::recursos::Cuadro { grh: p.grh, cuadro, en: Rect::new(px, py, dw, dh), giro: rot });
        }
        r.dibujar_cuadros(&dibujos, colores);
        if aditivo {
            gl_use_default_material();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stream(colores: [[u8; 3]; 4], resize: bool) -> Stream {
        Stream { colores, resize, ..Default::default() }
    }

    /// C-287: "Fire" es `0,146,255` en el `.ini` y en el Argentum se ve naranja.
    #[test]
    fn los_colores_van_con_el_rojo_y_el_azul_cambiados() {
        let naranja = Color::from_rgba(255, 146, 0, 255);
        assert_eq!(esquinas(&stream([[0, 146, 255]; 4], false)), [Some(naranja); 4]);
    }

    /// `ColorSet1..4` son abajo-izquierda, arriba-izquierda, abajo-derecha y arriba-derecha; el negro es la luz del mapa.
    #[test]
    fn cada_esquina_tiene_su_color() {
        let c = esquinas(&stream([[0, 0, 1], [0, 0, 2], [0, 0, 3], [0, 0, 0]], false));
        let rojo = |r| Some(Color::from_rgba(r, 0, 0, 255));
        assert_eq!(c, [rojo(2), None, rojo(3), rojo(1)]);
    }

    #[test]
    fn los_que_se_agrandan_van_en_blanco() {
        assert_eq!(esquinas(&stream([[9, 9, 9]; 4], true)), [Some(WHITE); 4]);
    }
}
