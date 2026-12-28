//! Repartir los atributos al crear el personaje: las reglas (las mismas para el cliente y el
//! servidor), los recomendados de cada clase y la suma de la raza.
//!
//! El orden es el de siempre: fuerza, agilidad, inteligencia, carisma y constitución.

pub const FUERZA: usize = 0;
pub const AGILIDAD: usize = 1;
pub const INTELIGENCIA: usize = 2;
pub const CARISMA: usize = 3;
pub const CONSTITUCION: usize = 4;

/// Con cuánto empieza cada atributo (frmCrearPersonaje.frm:2075).
pub const MINIMO: u8 = 6;
/// Hasta cuánto se puede subir (frmCrearPersonaje.frm:1777).
pub const MAXIMO: u8 = 18;
/// Puntos para repartir (frmCrearPersonaje.frm:2070).
pub const PUNTOS: u8 = 40;

/// ¿Se pueden repartir así? Cada uno entre 6 y 18 y no más de 40 puntos en total. Sobrar pueden
/// sobrar (D-079).
pub fn validos(a: &[u8; 5]) -> bool {
    a.iter().all(|v| (MINIMO..=MAXIMO).contains(v)) && libres(a) >= 0
}

/// Los puntos que faltan repartir (negativo: se pasó).
pub fn libres(a: &[u8; 5]) -> i32 {
    PUNTOS as i32 - a.iter().map(|&v| v as i32 - MINIMO as i32).sum::<i32>()
}

/// Los tres que más le rinden a la clase (1..18, como en `eClass`), primero el principal.
pub fn recomendados(clase: u8) -> [usize; 3] {
    match clase {
        // Mago, Druida y Nigromante.
        2 | 7 | 18 => [INTELIGENCIA, CONSTITUCION, AGILIDAD],
        // Clérigo y Bardo.
        1 | 6 => [INTELIGENCIA, AGILIDAD, CONSTITUCION],
        // Asesino y Cazador.
        4 | 10 => [AGILIDAD, FUERZA, CONSTITUCION],
        _ => [FUERZA, AGILIDAD, CONSTITUCION],
    }
}

/// El reparto recomendado: los tres primeros a 18 y lo que queda a inteligencia o a fuerza.
pub fn repartir(clase: u8) -> [u8; 5] {
    let r = recomendados(clase);
    let mut a = [MINIMO; 5];
    for i in r {
        a[i] = MAXIMO;
    }
    let resto = [INTELIGENCIA, FUERZA].into_iter().find(|i| !r.contains(i)).unwrap_or(CARISMA);
    a[resto] += libres(&a) as u8;
    a
}

/// Lo repartido más lo de la raza. Nunca menos de 1: un enano con 6 de inteligencia (−7) daba
/// negativo y no se podía crear (D-571).
pub fn con_raza(a: &[u8; 5], raza: &[i32; 5]) -> [u8; 5] {
    std::array::from_fn(|i| (a[i] as i32 + raza[i]).clamp(1, u8::MAX as i32) as u8)
}

/// Lo que se había repartido, a partir de los atributos con lo de la raza.
pub fn sin_raza(a: &[u8; 5], raza: &[i32; 5]) -> [u8; 5] {
    std::array::from_fn(|i| {
        if a[i] <= 1 {
            MINIMO
        } else {
            (a[i] as i32 - raza[i]).clamp(0, u8::MAX as i32) as u8
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reglas_del_reparto() {
        assert!(validos(&[6; 5]) && validos(&[18, 18, 6, 6, 6]) && validos(&[18, 18, 10, 6, 18]));
        assert!(!validos(&[18; 5]) && !validos(&[19, 6, 6, 6, 6]) && !validos(&[5, 6, 6, 6, 6]));
        assert_eq!((libres(&[6; 5]), libres(&[18, 18, 10, 6, 18])), (40, 0));
    }

    #[test]
    fn el_recomendado_gasta_todo_y_se_puede() {
        for c in 1..=18 {
            let a = repartir(c);
            assert!(validos(&a) && libres(&a) == 0, "{c}: {a:?}");
            assert!(recomendados(c).iter().all(|&i| a[i] == MAXIMO), "{c}: {a:?}");
        }
        assert_eq!(repartir(2), [10, 18, 18, 6, 18]);
        assert_eq!(repartir(3), [18, 18, 10, 6, 18]);
    }

    #[test]
    fn la_raza_se_suma_y_se_saca() {
        let enano = [3, -1, -7, -1, 4];
        assert_eq!(con_raza(&[18, 18, 6, 10, 18], &enano), [21, 17, 1, 9, 22]);
        assert_eq!(sin_raza(&[21, 17, 1, 9, 22], &enano), [18, 18, 6, 10, 18]);
        // Los que nacieron con 18 en todo no salen de ningún reparto.
        assert!(!validos(&sin_raza(&con_raza(&[18; 5], &enano), &enano)));
    }
}
