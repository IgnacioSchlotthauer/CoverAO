//! El efecto de fondo de las armas (D-591, C-279): a más nivel, más grande, más vivo y con más cosas.
//!
//! Nivel 1, un reflejo quieto; 2, late; 3, gira y suma un halo; 4, suma chispas; 5, suma un anillo. Los dibujos
//! son los de las auras del juego (`Graficos/10093.bmp` a `10097.bmp`), teñidos y con mezcla aditiva.

use crate::recursos::Recursos;
use ao_protocol::brillo::{Brillo, NIVEL_MAXIMO};
use macroquad::prelude::*;

pub(crate) const HALO: i32 = 20176;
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

/// D-604: el de un colgante o un anillo son luces que le dan la vuelta a la altura del pecho, así se ve junto con el del
/// arma, que va detrás, y también montado o en barca. Más nivel, más luces.
const LUCES: [(u32, f32, f32); NIVEL_MAXIMO as usize] = [(1, 0.20, 0.75), (1, 0.25, 0.9), (2, 0.25, 0.9), (2, 0.30, 1.0), (3, 0.32, 1.0)];
/// Lo que tarda una vuelta (segundos), lo ancho y lo alto del recorrido y a qué altura va.
const VUELTA: (f64, f32, f32, f32) = (3.2, 19.0, 6.0, -2.0);

/// Una luz del colgante: corrimiento desde el medio de la baldosa, si pasa por delante, tamaño y color.
fn luces_del_colgante(b: &Brillo, t: f64, fase: f64) -> impl Iterator<Item = (Vec2, bool, f32, Color)> {
    let (n, tam, k) = LUCES[b.nivel.clamp(1, NIVEL_MAXIMO) as usize - 1];
    let rgb = b.rgb;
    (0..if b.nivel == 0 { 0 } else { n }).map(move |i| {
        let a = (t / VUELTA.0 + fase + i as f64 / n as f64).fract() * std::f64::consts::TAU;
        let (s, c) = (a.sin() as f32, a.cos() as f32);
        // Atrás se ve un poco más chica.
        (vec2(c * VUELTA.1, s * VUELTA.2 + VUELTA.3), s >= 0.0, tam * (0.88 + 0.12 * s), luz(rgb, k))
    })
}

/// Las que van por detrás del personaje (`delante` = false) o por delante, con el personaje en la baldosa que empieza en
/// (`x`, `y`). El centro de cada una, blanco, para que se lea sobre cualquier ropa.
pub fn dibujar_colgante(r: &mut Recursos, b: &Brillo, x: f32, y: f32, t: f64, fase: f64, delante: bool) {
    let figura = b.figura as i32;
    r.dibujar_aditivos(luces_del_colgante(b, t, fase).filter(|l| l.1 == delante).flat_map(|(v, _, e, c)| {
        let en = |e: f32, c: Color| (figura, x + 16.0 + v.x, y + v.y, e, 0.0, c);
        [en(e, c), en(e * 0.45, Color::new(0.8, 0.8, 0.8, 1.0))]
    }));
}

/// D-596: el brillo de un aspecto es del arma misma, aparte del efecto de fondo, que dice cómo es de verdad la que
/// se lleva. Nivel 1, un resplandor que late; 2, más fuerte y un reflejo que la recorre; 3, además chispas.
///
/// C-312 (P-327): va detrás de todo el personaje y no pegado al arma. Con un borde brillante alrededor, el dibujo del arma
/// quedaba como un hueco oscuro. Cuánto suma cada copia de la figura en cada anillo, de adentro para afuera.
const ANILLOS: [[f32; 3]; ao_recursos::aspectos::NIVEL_MAXIMO as usize] = [[0.0, 0.018, 0.022], [0.0, 0.025, 0.031], [0.0, 0.031, 0.038]];
/// Lo que se le pone pegado, por delante de la ropa, para que un arma oscura no se pierda contra una túnica oscura.
const BORDE: f32 = 0.028;
/// Las franjas del reflejo: medio alto y cuánto aclara cada una.
const FRANJAS: [(i32, f32); 2] = [(2, 0.16), (1, 0.16)];
/// Cada cuántos segundos pasa el reflejo y cuánto tarda.
const REFLEJO: (f64, f64) = (2.6, 0.55);
/// Lo que dura una chispa.
const CHISPA: f64 = 1.1;
const CUANTAS_CHISPAS: u32 = 4;

type Aspecto = ao_recursos::aspectos::Brillo;

fn luz(rgb: [u8; 3], k: f32) -> Color {
    let [r, g, b] = rgb.map(|c| c as f32 / 255.0 * k);
    Color::new(r, g, b, 1.0)
}

/// El contorno: el corrimiento de cada copia de la figura y cuánto brilla, a los `t` segundos.
fn contorno(nivel: u8, t: f64) -> impl Iterator<Item = (Vec2, f32)> {
    let late = 0.82 + 0.18 * (t * 2.4).sin() as f32;
    anillos(ANILLOS[(nivel.clamp(1, ao_recursos::aspectos::NIVEL_MAXIMO) - 1) as usize], late)
}

fn anillos(fuerza: [f32; 3], late: f32) -> impl Iterator<Item = (Vec2, f32)> {
    fuerza.into_iter().enumerate().filter(|a| a.1 > 0.0).flat_map(move |(i, k)| {
        let d = i as f32 + 1.0;
        [(1.0, 0.0), (0.0, 1.0), (0.7, 0.7), (0.7, -0.7)]
            .into_iter()
            .flat_map(move |(x, y)| [vec2(x, y) * d, vec2(-x, -y) * d])
            .map(move |v| (v.round(), k * late))
    })
}

/// La fila del medio del reflejo en un dibujo de `alto`, de abajo para arriba. `None`: ahora no pasa.
fn reflejo(alto: u16, t: f64) -> Option<i32> {
    let p = t.rem_euclid(REFLEJO.0) / REFLEJO.1;
    (p < 1.0).then(|| alto as i32 - (p * (alto as f64 + 6.0)) as i32 + 3)
}

/// Antes de dibujar al personaje. El arma va en (x, y) a `e` por píxel.
pub fn detras_del_personaje(r: &mut Recursos, b: &Aspecto, cual: (i32, usize), en: (f32, f32), e: f32, t: f64) {
    r.dibujar_siluetas(cual, en, e, contorno(b.nivel, t).map(|(v, k)| (v, 0..u16::MAX, luz(b.rgb, k))));
}

/// Después de dibujar el arma.
pub fn sobre_el_arma(r: &mut Recursos, b: &Aspecto, (grh, cuadro): (i32, usize), en: (f32, f32), e: f32, t: f64) {
    let Some(alto) = r.graficos.cuadro(grh, cuadro).map(|g| g.alto) else { return };
    if let Some(y) = reflejo(alto, t).filter(|_| b.nivel >= 2) {
        let fila = |y: i32| y.clamp(0, alto as i32) as u16;
        r.dibujar_siluetas((grh, cuadro), en, e, FRANJAS.into_iter().map(|(m, k)| (Vec2::ZERO, fila(y - m)..fila(y + m), Color::new(k, k, k, 1.0))));
    }
}

/// Sobre la ropa y justo antes del arma: lo que la despega del fondo y las chispas, que así salen de atrás de ella.
pub fn junto_al_arma(r: &mut Recursos, b: &Aspecto, (grh, cuadro): (i32, usize), en: (f32, f32), e: f32, t: f64) {
    r.dibujar_siluetas((grh, cuadro), en, e, anillos([BORDE, 0.0, 0.0], 1.0).map(|(v, k)| (v, 0..u16::MAX, luz(b.rgb, k))));
    if b.nivel < 3 {
        return;
    }
    let puntos = r.puntos_dibujados(grh, cuadro);
    if puntos.is_empty() {
        return;
    }
    for i in 0..CUANTAS_CHISPAS {
        let (cual, p) = chispa(i, t);
        // Nace en un punto cualquiera del arma y sube. Contado sobre los puntos de cada cuadro, al caminar la acompaña.
        let (x, y) = puntos[(cual * puntos.len() as f32) as usize];
        let vaiven = (p * 6.0 + i as f32 * 2.0).sin() * 2.0;
        let (px, py) = (en.0 + (x as f32 + vaiven).round() * e, en.1 + (y as f32 - p * 18.0).round() * e);
        let a = (1.0 - p * p) * (p * 8.0).min(1.0);
        let c = |k: f32| Color::new(b.rgb[0] as f32 / 255.0, b.rgb[1] as f32 / 255.0, b.rgb[2] as f32 / 255.0, a * k);
        draw_rectangle(px - e, py, e * 3.0, e, c(0.8));
        draw_rectangle(px, py - e, e, e * 3.0, c(0.8));
        draw_rectangle(px, py, e, e, Color::new(1.0, 1.0, 1.0, a));
    }
}

/// La chispa `i` a los `t` segundos: de qué parte del arma sale (0 a 1) y por dónde va (0 a 1).
fn chispa(i: u32, t: f64) -> (f32, f32) {
    let t = t / CHISPA + i as f64 / CUANTAS_CHISPAS as f64;
    // Mezcla de bits de `splitmix64`: a cada vuelta, otro lugar.
    let mut z = ((t as u64) << 8 | i as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((z >> 40) as f32 / (1u64 << 24) as f32, t.fract() as f32)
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

    /// D-604: las luces del colgante pasan por delante y por detrás, y con más nivel son más.
    #[test]
    fn las_luces_del_colgante() {
        let b = |nivel| Brillo { nivel, figura: 20152, rgb: [255, 80, 80] };
        let cuantas: Vec<usize> = (0..=NIVEL_MAXIMO).map(|n| luces_del_colgante(&b(n), 0.4, 0.0).count()).collect();
        assert_eq!(cuantas, [0, 1, 1, 2, 2, 3]);
        let v: Vec<_> = (0..32).flat_map(|i| luces_del_colgante(&b(1), i as f64 / 10.0, 0.0)).collect();
        assert!(v.iter().any(|l| l.1) && v.iter().any(|l| !l.1));
        assert!(v.iter().all(|l| l.0.x.abs() <= VUELTA.1 && l.0.y.abs() <= VUELTA.2 - VUELTA.3));
    }

    /// D-596: el brillo de los aspectos.
    #[test]
    fn el_brillo_de_un_aspecto() {
        let suma = |n: u8| contorno(n, 0.3).map(|c| c.1).sum::<f32>();
        assert!(suma(1) < suma(2) && suma(2) < suma(3));
        assert!(contorno(3, 1.0).all(|(v, _)| v != Vec2::ZERO && v.x.abs() <= 3.0 && v.y.abs() <= 3.0));
        // Pasa de abajo para arriba y descansa.
        let filas: Vec<i32> = (0..10).filter_map(|i| reflejo(52, i as f64 * REFLEJO.1 / 10.0)).collect();
        assert!(filas.len() == 10 && filas.windows(2).all(|w| w[0] > w[1]) && filas[0] >= 52 && filas[9] < 6, "{filas:?}");
        assert_eq!(reflejo(52, 1.5), None);
        // C-312: ni alrededor ni pegado compite con el arma, aunque se encimen todas las copias que pueden (seis de cada anillo).
        for n in 1..=3 {
            let k = ANILLOS[n - 1];
            assert!(k[0] == 0.0 && (k.iter().sum::<f32>() + BORDE) * 6.0 < 0.6, "{n}");
        }
        assert!(FRANJAS.iter().map(|f| f.1).sum::<f32>() < 0.35);
        // Las chispas salen de toda el arma.
        let v: Vec<f32> = (0..200).map(|n| chispa(1, n as f64 * CHISPA).0).collect();
        assert!(v.iter().all(|x| (0.0..1.0).contains(x)));
        assert!((0..10).all(|k| v.iter().any(|x| (x * 10.0) as i32 == k)));
    }

    #[test]
    fn la_llama_no_gira() {
        let c = capas(&Brillo { nivel: 5, figura: 20147, rgb: [255, 90, 30] }, 7.0, 0.0).find(|c| c.grh == 20147).unwrap();
        assert_eq!(c.giro, 0.0);
    }
}
