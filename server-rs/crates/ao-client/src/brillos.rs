//! El efecto de fondo de las armas (D-591, C-279): a más nivel, más grande, más vivo y con más cosas.
//!
//! Nivel 1, un reflejo quieto; 2, late; 3, gira y suma un halo; 4, suma chispas; 5, suma un anillo. Los dibujos
//! son los de las auras del juego (`Graficos/10093.bmp` a `10097.bmp`), teñidos y con mezcla aditiva.

use crate::recursos::Recursos;
use ao_protocol::brillo::{Brillo, NIVEL_MAXIMO};
use macroquad::prelude::*;

const HALO: i32 = 20176;
const CHISPAS: i32 = 20153;
const ANILLO: i32 = 20170;
/// Las figuras que no giran porque tienen arriba y abajo: la llama y el rombo.
const FIJAS: [i32; 2] = [20147, 20151];
/// Por nivel: cuánto brilla, el tamaño, cuánto late y cuánto gira (radianes por segundo).
const NIVELES: [(f32, f32, f32, f32); NIVEL_MAXIMO as usize] =
    [(0.66, 0.84, 0.0, 0.0), (0.76, 0.93, 0.10, 0.0), (0.84, 1.00, 0.12, 0.35), (0.92, 1.08, 0.15, 0.60), (1.0, 1.17, 0.18, 0.90)];

/// Una capa: el dibujo, el tamaño respecto del suyo, el giro y el color.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Capa {
    pub grh: i32,
    pub escala: f32,
    pub giro: f32,
    pub color: Color,
}

/// Las capas de `b` a los `t` segundos, de atrás para adelante. `fase` corre el latido de cada uno, para que
/// no vayan todos juntos.
pub fn capas(b: &Brillo, t: f64, fase: f64) -> impl Iterator<Item = Capa> {
    let nivel = b.nivel.min(NIVEL_MAXIMO);
    let (luz, escala, late, gira) = NIVELES[nivel.max(1) as usize - 1];
    let onda = ((t * 2.0 + fase).sin()) as f32;
    let giro = ((t + fase) % 1000.0) as f32 * gira;
    let [r, g, a] = b.rgb.map(|c| c as f32 / 255.0);
    let capa = |grh: i32, k: f32, escala: f32, giro: f32| Capa { grh, escala, giro, color: Color::new(r * k, g * k, a * k, 1.0) };
    let figura = b.figura as i32;
    [
        (nivel >= 3).then(|| capa(HALO, 0.22 + 0.06 * onda, escala * 1.05, 0.0)),
        (nivel >= 5).then(|| capa(ANILLO, 0.26 + 0.10 * onda, escala * (0.98 + 0.03 * onda), -giro * 0.4)),
        (nivel >= 1).then(|| capa(figura, luz * (1.0 - late + late * onda), escala, if FIJAS.contains(&figura) { 0.0 } else { giro })),
        (nivel >= 4).then(|| capa(CHISPAS, 0.75 - 0.25 * onda, escala, -giro * 0.7)),
    ]
    .into_iter()
    .flatten()
}

/// Detrás del personaje parado en la baldosa que empieza en (`x`, `y`).
pub fn dibujar(r: &mut Recursos, b: &Brillo, x: f32, y: f32, t: f64, fase: f64) {
    r.dibujar_aditivos(capas(b, t, fase).map(|c| (c.grh, x + 16.0, y, c.escala, c.giro, c.color)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mas_nivel_mas_efecto() {
        let medir = |nivel: u8| {
            let b = Brillo { nivel, figura: 20152, rgb: [255; 3] };
            // El promedio de una vuelta entera del latido.
            let n = 64;
            let (mut capas_, mut luz) = (0, 0.0);
            for i in 0..n {
                let v: Vec<_> = capas(&b, i as f64 / n as f64 * std::f64::consts::PI, 0.0).collect();
                capas_ = v.len();
                luz += v.iter().map(|c| c.color.r * c.escala * c.escala).sum::<f32>() / n as f32;
            }
            (capas_, luz)
        };
        assert_eq!(capas(&Brillo::default(), 1.0, 0.0).count(), 0);
        for n in 1..NIVEL_MAXIMO {
            let (a, b) = (medir(n), medir(n + 1));
            assert!(a.0 <= b.0 && a.1 * 1.15 < b.1, "{n}: {a:?} {b:?}");
        }
    }

    #[test]
    fn la_llama_no_gira() {
        let c = capas(&Brillo { nivel: 5, figura: 20147, rgb: [255, 90, 30] }, 7.0, 0.0).find(|c| c.grh == 20147).unwrap();
        assert_eq!(c.giro, 0.0);
    }
}
