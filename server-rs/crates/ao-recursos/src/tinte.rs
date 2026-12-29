//! D-609: un aspecto de la Tienda Legión en otro color. No hay un dibujo por color: se tiñe el del aspecto al cargarlo.
//!
//! Lo que más color tiene pasa al elegido, lo demás queda cerca y los grises toman un poco. La luz de cada punto no
//! cambia, salvo en el blanco y el negro. El color viaja en los bits de arriba del número de gráfico ([`con`]), que los
//! [`crate::indices::Graficos`] no miran.

const BITS: i32 = 24;

/// Los colores, desde el 1 (0: como se dibujó). Los nombres están en `ao_protocol::tienda::tinte`, en el mismo orden.
pub const COLORES: [[u8; 3]; 7] =
    [[214, 44, 40], [240, 178, 48], [70, 190, 80], [60, 120, 240], [170, 80, 225], [232, 236, 244], [58, 58, 70]];
const BLANCO: u8 = 6;
const NEGRO: u8 = 7;

/// El gráfico `grh` teñido.
pub fn con(grh: i32, color: u8) -> i32 {
    if grh > 0 && (color as usize) <= COLORES.len() { grh | (color as i32) << BITS } else { grh }
}

/// El gráfico sin el color, y el color.
pub fn partir(grh: i32) -> (i32, u8) {
    if grh <= 0 { (grh, 0) } else { (grh & ((1 << BITS) - 1), (grh >> BITS) as u8) }
}

fn a_yiq([r, g, b]: [f32; 3]) -> [f32; 3] {
    [0.299 * r + 0.587 * g + 0.114 * b, 0.5959 * r - 0.2746 * g - 0.3213 * b, 0.2115 * r - 0.5227 * g + 0.3112 * b]
}

fn a_rgb([y, i, q]: [f32; 3]) -> [u8; 3] {
    [y + 0.956 * i + 0.619 * q, y - 0.272 * i - 0.647 * q, y - 1.106 * i + 1.703 * q].map(|v| v.round().clamp(0.0, 255.0) as u8)
}

/// Tiñe una imagen RGBA entera: el tono que manda se busca en toda, así los cuadros de una animación quedan iguales.
pub fn tenir(px: &mut [u8], color: u8) {
    let Some(&c) = (color as usize).checked_sub(1).and_then(|i| COLORES.get(i)) else { return };
    let yiq = |p: &[u8]| a_yiq([p[0] as f32, p[1] as f32, p[2] as f32]);
    // El tono más pintado, pesado por su color.
    const PASOS: usize = 24;
    let vuelta = std::f32::consts::TAU;
    let mut cuanto = [0f32; PASOS];
    for p in px.chunks_exact(4).filter(|p| p[3] > 0) {
        let [_, i, q] = yiq(p);
        cuanto[(q.atan2(i).rem_euclid(vuelta) / vuelta * PASOS as f32) as usize % PASOS] += i * i + q * q;
    }
    let junto = |k: usize| cuanto[(k + PASOS - 1) % PASOS] + 2.0 * cuanto[k] + cuanto[(k + 1) % PASOS];
    let manda = (0..PASOS).max_by(|&a, &b| junto(a).total_cmp(&junto(b))).unwrap_or(0);
    let manda = (manda as f32 + 0.5) / PASOS as f32 * vuelta;
    let [_, ci, cq] = a_yiq(c.map(|v| v as f32));
    let hacia = cq.atan2(ci);
    for p in px.chunks_exact_mut(4).filter(|p| p[3] > 0) {
        let [y, i, q] = yiq(p);
        let croma = i.hypot(q);
        let n = match color {
            BLANCO => [255.0 - (255.0 - y) * 0.72, i * 0.12, q * 0.12],
            NEGRO => [y * 0.5, i * 0.18, q * 0.18 + 2.0],
            _ => {
                let lejos = (q.atan2(i) - manda + vuelta / 2.0).rem_euclid(vuelta) - vuelta / 2.0;
                let gris = (1.0 - croma / 60.0).clamp(0.0, 1.0);
                let (tono, base) = (hacia + lejos * 0.18 * (1.0 - gris), y.min(255.0 - y) * 0.55 * gris);
                [y, croma * tono.cos() + base * hacia.cos(), croma * tono.sin() + base * hacia.sin()]
            }
        };
        p[..3].copy_from_slice(&a_rgb(n));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_color_va_en_el_numero() {
        for c in 0..=COLORES.len() as u8 {
            assert_eq!(partir(con(43600, c)), (43600, c));
        }
        assert_eq!((con(0, 3), con(-5, 3), con(9, 99)), (0, -5, 9));
        assert_eq!((partir(-5), partir(0)), ((-5, 0), (0, 0)));
    }

    #[test]
    fn cada_color_se_parece_al_que_dice() {
        // Una hoja celeste, un puño de cuero, acero gris y lo transparente.
        let dibujo: Vec<u8> = [[80, 170, 230, 255]; 20].into_iter().chain([[150, 90, 40, 255]; 4]).chain([[130, 130, 134, 255]; 6]).chain([[0, 0, 0, 0]; 2]).flatten().collect();
        for (k, c) in COLORES.iter().enumerate() {
            let mut p = dibujo.clone();
            tenir(&mut p, k as u8 + 1);
            assert_eq!(&p[30 * 4..], [0; 8], "lo transparente no se toca");
            let hoja = &p[..3];
            let orden = |v: &[u8]| (0..3).max_by_key(|&i| v[i]).unwrap();
            match k as u8 + 1 {
                BLANCO => assert!(hoja.iter().all(|&v| v > 150), "{hoja:?}"),
                NEGRO => assert!(hoja.iter().all(|&v| v < 100), "{hoja:?}"),
                _ => {
                    assert_eq!(orden(hoja), orden(c), "{hoja:?} para {c:?}");
                    // El acero también cambia, y el puño no se va a otro color.
                    assert_eq!(orden(&p[24 * 4..24 * 4 + 3]), orden(c));
                    assert_eq!(orden(&p[20 * 4..20 * 4 + 3]), orden(c));
                }
            }
        }
        let mut p = dibujo.clone();
        tenir(&mut p, 0);
        tenir(&mut p, 99);
        assert_eq!(p, dibujo);
    }
}
