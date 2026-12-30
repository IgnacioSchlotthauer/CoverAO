//! Cómo se ve caminar a los demás personajes (P-333, C-311).
//!
//! El servidor manda un paso por vez. El VB6 lo dibujaba siempre en unos 222 ms, pero una criatura da uno cada 380: se movía a
//! los tirones, un paso rápido y una pausa. Acá cada paso dura lo que tardó en llegar el siguiente, y si llega otro antes de
//! terminar se suma a lo que faltaba en vez de saltar.

use crate::recursos::VELOCIDAD_BASE;

/// Cada cuánto da un paso una criatura (`IntervaloNpcAI`), hasta que se le mide el suyo.
const PASO_CRIATURA_MS: f32 = 380.0;
/// Lo más que se estira un paso. Con más tiempo en el medio es que se detuvo.
const PASO_MAXIMO_MS: f32 = 430.0;
/// Lo más atrás de su baldosa que se lo dibuja, en píxeles.
const ATRASO_MAXIMO: f32 = 56.0;

/// Lo que dura un paso a velocidad `v` (1: a pie).
pub fn paso_ms(v: f32) -> f32 {
    32.0 / (8.0 * VELOCIDAD_BASE * v.max(0.1))
}

/// El paso `d` que acaba de llegar, `desde_el_anterior` ms después del otro, con el personaje dibujado a `falta` píxeles de su
/// baldosa. Devuelve a cuántos píxeles queda de la nueva y a cuántos por milisegundo se acerca.
pub fn nuevo_paso(falta: (f32, f32), d: (i32, i32), desde_el_anterior: f32, v: f32, criatura: bool) -> ((f32, f32), f32) {
    let base = paso_ms(v);
    let seguido = desde_el_anterior <= PASO_MAXIMO_MS;
    let dura = match (criatura, seguido) {
        (true, true) => (desde_el_anterior * 1.05).max(base),
        (true, false) => PASO_CRIATURA_MS.max(base),
        _ => base,
    };
    let resto = if seguido { falta } else { (0.0, 0.0) };
    let junto = |resto: f32, d: i32| (resto - 32.0 * d as f32).clamp(-ATRASO_MAXIMO, ATRASO_MAXIMO);
    let mov = (junto(resto.0, d.0), junto(resto.1, d.1));
    (mov, mov.0.abs().max(mov.1.abs()) / dura)
}

/// Acerca `falta` a cero `px` píxeles.
pub fn acercar(falta: f32, px: f32) -> f32 {
    if falta.abs() <= px {
        0.0
    } else {
        falta - px * falta.signum()
    }
}

/// Cuánto se espera el paso siguiente antes de dibujarlo parado.
pub fn espera_ms(criatura: bool) -> f32 {
    if criatura {
        110.0
    } else {
        60.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Camina `pasos` baldosas al este, una cada `cada` ms, a 60 cuadros por segundo. Devuelve dónde se lo dibujó en cada cuadro.
    fn camina(pasos: i32, cada: f32, criatura: bool) -> Vec<f32> {
        let (mut x, mut falta, mut px_ms) = (0, (0.0, 0.0), 0.0);
        let (mut t, mut ultimo, mut dados) = (0.0f32, -1e6f32, 0);
        let mut v = Vec::new();
        while dados < pasos || falta.0 != 0.0 {
            if dados < pasos && t >= dados as f32 * cada {
                (falta, px_ms) = nuevo_paso(falta, (1, 0), t - ultimo, 1.0, criatura);
                (ultimo, dados, x) = (t, dados + 1, x + 1);
            }
            falta.0 = acercar(falta.0, px_ms * 16.6);
            v.push(x as f32 * 32.0 + falta.0);
            t += 16.6;
        }
        v
    }

    #[test]
    fn una_criatura_camina_parejo() {
        for cada in [380.0, 190.0] {
            let v = camina(8, cada, true);
            let saltos: Vec<f32> = v.windows(2).map(|w| w[1] - w[0]).collect();
            // Ni se frena en el medio ni salta: siempre avanza y nunca más del doble de lo parejo.
            let parejo = 32.0 / (cada / 16.6);
            assert!(saltos.iter().take(saltos.len() - 2).all(|&s| s > 0.0 && s < parejo * 2.0), "{cada}: {saltos:?}");
            assert_eq!(*v.last().unwrap(), 8.0 * 32.0);
        }
    }

    #[test]
    fn un_jugador_va_a_su_paso() {
        // Llegan cada 222 ms: se lo dibuja sin atrasarse más de un par de cuadros.
        let v = camina(6, 222.0, false);
        assert!((v.len() as f32 * 16.6 - 6.0 * 222.0).abs() < 60.0, "{}", v.len());
        // Si se detuvo, el paso que sigue no arrastra nada viejo.
        assert_eq!(nuevo_paso((-20.0, 0.0), (0, 1), 900.0, 1.0, false).0, (0.0, -32.0));
        // Montado, más rápido.
        assert!(paso_ms(1.2) < paso_ms(1.0));
    }

    #[test]
    fn no_queda_atras_aunque_lleguen_todos_juntos() {
        let mut falta = (0.0, 0.0);
        for _ in 0..5 {
            falta = nuevo_paso(falta, (1, 0), 5.0, 1.0, true).0;
        }
        assert_eq!(falta, (-ATRASO_MAXIMO, 0.0));
    }
}
