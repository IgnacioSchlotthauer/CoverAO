//! C-242: los ataques de los jefes que se marcan en el piso ([`ao_protocol::PaqueteExtra::Zona`],
//! servidor en `zonas.rs`, D-536).
//!
//! Mientras avisa, las baldosas se tiñen y el color se va llenando: lleno del todo es que cae. Al
//! caer hay un destello y, si dura, queda el charco o las llamas hasta que se termina.

use macroquad::prelude::*;

/// Una zona marcada.
pub struct Peligro {
    pub id: i16,
    pub tipo: u8,
    baldosas: Vec<(i32, i32)>,
    desde: f64,
    cae: f64,
    termina: f64,
}

/// Lo que dura el destello al caer (segundos).
const DESTELLO: f64 = 0.35;

fn color(tipo: u8) -> (f32, f32, f32) {
    match tipo {
        1 => (0.36, 0.80, 0.16),
        2 => (0.78, 0.70, 1.00),
        4 => (0.95, 0.78, 0.30),
        _ => (1.00, 0.42, 0.08),
    }
}

/// Ruido fijo de una baldosa, de 0 a 1.
fn azar(x: i32, y: i32, k: i32) -> f32 {
    let n = (x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ k.wrapping_mul(1_274_126_177)) as u32;
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

impl Peligro {
    pub fn nuevo(id: i16, tipo: u8, aviso_ms: i16, dura_ms: i16, baldosas: &[(u8, u8)], ahora: f64) -> Self {
        let cae = ahora + aviso_ms as f64 / 1000.0;
        Peligro {
            id,
            tipo,
            baldosas: baldosas.iter().map(|b| (b.0 as i32, b.1 as i32)).collect(),
            desde: ahora,
            cae,
            termina: cae + (dura_ms as f64 / 1000.0).max(DESTELLO),
        }
    }

    pub fn termino(&self, ahora: f64) -> bool {
        ahora >= self.termina
    }

    /// `px` y `py`: dónde empieza cada baldosa en la pantalla.
    pub fn dibujar(&self, ahora: f64, px: impl Fn(i32) -> f32, py: impl Fn(i32) -> f32) {
        let (r, g, b) = color(self.tipo);
        let c = |a: f32| Color::new(r, g, b, a);
        let avisa = ahora < self.cae;
        let lleno = ((ahora - self.desde) / (self.cae - self.desde).max(0.001)).clamp(0.0, 1.0) as f32;
        let destello = (1.0 - (ahora - self.cae) / DESTELLO).clamp(0.0, 1.0) as f32;
        // Se apaga en el último medio segundo.
        let queda = ((self.termina - ahora) / 0.5).clamp(0.0, 1.0) as f32;
        for &(x, y) in &self.baldosas {
            let (sx, sy) = (px(x), py(y));
            if avisa {
                draw_rectangle(sx, sy, 32.0, 32.0, c(0.22));
                let l = 32.0 * lleno;
                draw_rectangle(sx + 16.0 - l / 2.0, sy + 16.0 - l / 2.0, l, l, c(0.36));
            } else {
                if matches!(self.tipo, 1 | 3) {
                    self.piso(x, y, sx, sy, ahora as f32, queda);
                }
                if destello > 0.0 {
                    let k = |v: f32| v + (1.0 - v) * 0.5;
                    draw_rectangle(sx, sy, 32.0, 32.0, Color::new(k(r), k(g), k(b), 0.75 * destello));
                }
            }
        }
        // El borde, sólo por afuera.
        let a = if avisa { 0.80 + 0.20 * (ahora as f32 * 9.0).sin() } else { 0.55 * queda };
        let esta = |x: i32, y: i32| self.baldosas.contains(&(x, y));
        for &(x, y) in &self.baldosas {
            let (sx, sy) = (px(x), py(y));
            for (falta, x1, y1, ancho, alto) in [
                (!esta(x, y - 1), sx, sy, 32.0, 2.0),
                (!esta(x, y + 1), sx, sy + 30.0, 32.0, 2.0),
                (!esta(x - 1, y), sx, sy, 2.0, 32.0),
                (!esta(x + 1, y), sx + 30.0, sy, 2.0, 32.0),
            ] {
                if falta {
                    draw_rectangle(x1, y1, ancho, alto, c(a));
                }
            }
        }
    }

    /// Lo que queda en el piso: burbujas de veneno o llamas.
    fn piso(&self, x: i32, y: i32, sx: f32, sy: f32, t: f32, queda: f32) {
        let (r, g, b) = color(self.tipo);
        draw_rectangle(sx, sy, 32.0, 32.0, Color::new(r * 0.45, g * 0.45, b * 0.45, 0.45 * queda));
        for k in 0..4 {
            let (ax, ay) = (4.0 + 24.0 * azar(x, y, k), 4.0 + 24.0 * azar(x, y, k + 9));
            let fase = (t * (0.7 + 0.6 * azar(x, y, k + 20)) + azar(x, y, k + 31)).fract();
            if self.tipo == 1 {
                let radio = 1.0 + 3.0 * fase;
                draw_circle(sx + ax, sy + ay, radio, Color::new(r, g, b, 0.55 * (1.0 - fase) * queda));
                draw_circle_lines(sx + ax, sy + ay, radio, 1.0, Color::new(0.75, 1.0, 0.55, 0.7 * (1.0 - fase) * queda));
            } else {
                let alto = (6.0 + 8.0 * azar(x, y, k + 40)) * (1.0 - fase * 0.6);
                let (cx, base) = (sx + ax, sy + ay + 4.0);
                let punta = vec2(cx + 1.5 * (t * 9.0 + k as f32).sin(), base - alto);
                draw_triangle(vec2(cx - 3.0, base), vec2(cx + 3.0, base), punta, Color::new(1.0, 0.36, 0.05, 0.75 * queda));
                draw_triangle(vec2(cx - 1.5, base), vec2(cx + 1.5, base), punta + vec2(0.0, alto * 0.4), Color::new(1.0, 0.85, 0.30, 0.85 * queda));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn termina_despues_de_caer() {
        let p = Peligro::nuevo(1, 3, 1800, 4000, &[(5, 5)], 10.0);
        assert!(!p.termino(15.7) && p.termino(15.81));
        // Las que no dejan nada en el piso igual muestran el destello.
        let p = Peligro::nuevo(1, 2, 1800, 0, &[(5, 5)], 10.0);
        assert!(!p.termino(12.0) && p.termino(12.2));
    }
}
