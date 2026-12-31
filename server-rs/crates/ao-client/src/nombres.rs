//! C-243 y C-266: qué nombres se ven.
//!
//! Los nombres se dibujan nítidos, encima del mundo ya dibujado. En el cliente viejo iban junto
//! con cada personaje, así que el de la fila de abajo los tapaba. Acá un nombre se apaga sólo:
//! - si lo tapa el cuerpo de un personaje parado más abajo;
//! - si cae sobre lo que alguien dice o sobre el tiempo de parálisis de otro.
//!
//! Dos nombres sí se pueden pisar (P-223): C-243 los corría un renglón o apagaba uno, y el dueño
//! prefiere que se superpongan y queden siempre debajo de su personaje. El propio y el que está
//! bajo el mouse se ven siempre, y arriba de los demás.

/// (x, y, ancho, alto) en píxeles de la vista.
pub type Caja = (f32, f32, f32, f32);

/// Alto de una línea de nombre o de clan.
pub const ALTO_LINEA: f32 = 12.0;
/// Lo que tarda en aparecer o apagarse un nombre.
pub const APAGADO_MS: f32 = 160.0;

/// De quién es el nombre, de más a menos importante.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Quien {
    Propio,
    Mouse,
    Jugador,
    Criatura,
}

/// Qué se dibuja de una etiqueta.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Lugar {
    pub nombre: bool,
    pub clan: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct Etiqueta {
    pub quien: Quien,
    /// Lo tapa el cuerpo de otro personaje.
    pub tapado: bool,
    pub nombre: Caja,
    /// Las líneas de clan o título, si tiene.
    pub clan: Option<Caja>,
}

/// ¿Se pisan? Un píxel de roce no cuenta.
pub fn se_pisan(a: Caja, b: Caja) -> bool {
    a.0 + 1.0 < b.0 + b.2 && b.0 + 1.0 < a.0 + a.2 && a.1 + 1.0 < b.1 + b.3 && b.1 + 1.0 < a.1 + a.3
}

/// Qué se ve de cada etiqueta. `fijos` son los diálogos y los tiempos de parálisis.
pub fn elegir(etiquetas: &[Etiqueta], fijos: &[Caja]) -> Vec<Lugar> {
    let libre = |c: Caja| !fijos.iter().any(|&f| se_pisan(f, c));
    etiquetas
        .iter()
        .map(|e| {
            let siempre = e.quien <= Quien::Mouse;
            let nombre = siempre || (!e.tapado && libre(e.nombre));
            Lugar { nombre, clan: nombre && e.clan.is_some_and(|c| siempre || libre(c)) }
        })
        .collect()
}

/// Acerca la opacidad a 1 o a 0.
pub fn apagar(alfa: f32, visible: bool, ms: f32) -> f32 {
    let paso = ms.max(0.0) / APAGADO_MS;
    (alfa + if visible { paso } else { -paso }).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(quien: Quien, x: f32, y: f32) -> Etiqueta {
        Etiqueta { quien, tapado: false, nombre: (x, y, 60.0, ALTO_LINEA), clan: Some((x + 10.0, y + 13.0, 40.0, ALTO_LINEA)) }
    }

    const TODO: Lugar = Lugar { nombre: true, clan: true };

    /// P-223: los que están juntos se superponen; ninguno desaparece.
    #[test]
    fn los_nombres_se_superponen() {
        let t = [e(Quien::Criatura, 0.0, 0.0), e(Quien::Criatura, 32.0, 0.0), e(Quien::Jugador, 40.0, 13.0), e(Quien::Propio, 45.0, 0.0)];
        assert_eq!(elegir(&t, &[]), [TODO; 4]);
    }

    /// Tapado por un cuerpo o por un diálogo no se ve, salvo el propio y el del mouse.
    #[test]
    fn lo_que_tapa() {
        let mut t = [e(Quien::Jugador, 0.0, 0.0), e(Quien::Criatura, 200.0, 0.0), e(Quien::Criatura, 400.0, 0.0)];
        t[0].tapado = true;
        let fijos = [(210.0, 0.0, 40.0, 10.0), (410.0, 15.0, 40.0, 13.0)];
        assert_eq!(elegir(&t, &fijos), [Lugar::default(), Lugar::default(), Lugar { nombre: true, clan: false }]);
        t[0].quien = Quien::Propio;
        t[1].quien = Quien::Mouse;
        assert_eq!(elegir(&t, &fijos)[..2], [TODO; 2]);
    }

    #[test]
    fn se_apaga_de_a_poco() {
        assert_eq!(apagar(0.0, true, APAGADO_MS / 2.0), 0.5);
        assert_eq!(apagar(0.5, false, APAGADO_MS), 0.0);
        assert_eq!(apagar(1.0, true, 16.0), 1.0);
    }
}
