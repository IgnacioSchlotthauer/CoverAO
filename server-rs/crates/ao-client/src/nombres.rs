//! C-243 (P-160): qué nombres se ven cuando no entran todos.
//!
//! Los nombres se dibujan nítidos, encima del mundo ya dibujado. En el cliente viejo iban junto
//! con cada personaje, así que el de la fila de abajo los tapaba. Acá quedaban encima de la cara
//! del de abajo, y los de varias criaturas juntas salían amontonados. Ahora un nombre se apaga:
//! - si lo tapa el cuerpo de un personaje parado más abajo;
//! - si cae sobre lo que alguien dice o sobre el tiempo de parálisis de otro;
//! - si se pisa con el de alguien más importante: primero el propio, el que está bajo el mouse,
//!   los jugadores y las criaturas; entre iguales, el que ya se veía y después el más cercano.
//!
//! El propio y el que está bajo el mouse se ven siempre. El clan (o el título) se apaga solo si
//! es lo único que se pisa. El de un vendedor o un jugador quieto baja uno o dos renglones antes
//! de apagarse: dos comerciantes parados uno al lado del otro muestran los dos nombres.

/// (x, y, ancho, alto) en píxeles de la vista.
pub type Caja = (f32, f32, f32, f32);

/// Alto de una línea de nombre o de clan.
pub const ALTO_LINEA: f32 = 12.0;
/// Cuánto baja el nombre de uno que está quieto.
pub const RENGLON: f32 = 13.0;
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

/// Cómo se dibuja una etiqueta.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Lugar {
    pub nombre: bool,
    pub clan: bool,
    /// Cuánto más abajo van las dos cosas.
    pub baja: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct Etiqueta {
    pub quien: Quien,
    /// Se veía en el cuadro anterior (para que no titile cuando dos se cruzan).
    pub visto: bool,
    /// Baldosas hasta el propio personaje.
    pub dist: i32,
    /// Lo tapa el cuerpo de otro personaje.
    pub tapado: bool,
    /// Está quieto: si se pisa, baja uno o dos renglones.
    pub quieto: bool,
    pub nombre: Caja,
    /// Las líneas de clan o título, si tiene.
    pub clan: Option<Caja>,
}

/// ¿Se pisan? Un píxel de roce no cuenta.
pub fn se_pisan(a: Caja, b: Caja) -> bool {
    a.0 + 1.0 < b.0 + b.2 && b.0 + 1.0 < a.0 + a.2 && a.1 + 1.0 < b.1 + b.3 && b.1 + 1.0 < a.1 + a.3
}

/// Dónde va cada etiqueta. `fijos` son los diálogos y los tiempos de parálisis, que no se apagan.
pub fn elegir(etiquetas: &[Etiqueta], fijos: &[Caja]) -> Vec<Lugar> {
    let mut orden: Vec<usize> = (0..etiquetas.len()).collect();
    orden.sort_by_key(|&i| (etiquetas[i].quien, !etiquetas[i].visto, etiquetas[i].dist, i));
    let mut ocupado: Vec<Caja> = Vec::with_capacity(etiquetas.len());
    let mut r = vec![Lugar::default(); etiquetas.len()];
    let bajar = |c: Caja, dy: f32| (c.0, c.1 + dy, c.2, c.3);
    for &i in &orden {
        let e = &etiquetas[i];
        let libre = |dy: f32| !fijos.iter().chain(&ocupado).any(|&c| se_pisan(c, bajar(e.nombre, dy)));
        let baja = if e.quien <= Quien::Mouse {
            Some(0.0)
        } else if e.tapado {
            None
        } else {
            [0.0, RENGLON, 2.0 * RENGLON].into_iter().take(if e.quieto { 3 } else { 1 }).find(|&dy| libre(dy))
        };
        if let Some(baja) = baja {
            r[i] = Lugar { nombre: true, clan: false, baja };
            ocupado.push(bajar(e.nombre, baja));
            if let Some(clan) = e.clan.filter(|_| e.quien <= Quien::Mouse) {
                r[i].clan = true;
                ocupado.push(clan);
            }
        }
    }
    for &i in &orden {
        let e = &etiquetas[i];
        let Some(clan) = e.clan.filter(|_| r[i].nombre && !r[i].clan).map(|c| bajar(c, r[i].baja)) else { continue };
        let propio = bajar(e.nombre, r[i].baja);
        if !fijos.iter().chain(&ocupado).any(|&c| c != propio && se_pisan(c, clan)) {
            r[i].clan = true;
            ocupado.push(clan);
        }
    }
    r
}

/// Acerca la opacidad a 1 o a 0.
pub fn apagar(alfa: f32, visible: bool, ms: f32) -> f32 {
    let paso = ms.max(0.0) / APAGADO_MS;
    (alfa + if visible { paso } else { -paso }).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn e(quien: Quien, x: f32, y: f32, dist: i32) -> Etiqueta {
        Etiqueta { quien, visto: false, dist, tapado: false, quieto: false, nombre: (x, y, 60.0, ALTO_LINEA), clan: None }
    }

    /// Qué nombres se ven.
    fn vistos(t: &[Etiqueta], fijos: &[Caja]) -> Vec<bool> {
        elegir(t, fijos).iter().map(|l| l.nombre).collect()
    }

    /// Tres criaturas pegadas: se ve la más cercana y la que no la pisa.
    #[test]
    fn no_se_amontonan() {
        let t = [e(Quien::Criatura, 0.0, 0.0, 3), e(Quien::Criatura, 32.0, 0.0, 1), e(Quien::Criatura, 96.0, 0.0, 2)];
        assert_eq!(vistos(&t, &[]), [false, true, true]);
    }

    /// Un jugador le gana a una criatura más cercana, y el mouse y el propio a todos.
    #[test]
    fn el_mas_importante_se_ve() {
        let mut t = vec![e(Quien::Criatura, 0.0, 0.0, 1), e(Quien::Jugador, 32.0, 0.0, 5)];
        assert_eq!(vistos(&t, &[]), [false, true]);
        t[0].quien = Quien::Mouse;
        assert_eq!(vistos(&t, &[]), [true, false]);
        t[1].quien = Quien::Propio;
        assert_eq!(vistos(&t, &[]), [true, true]);
    }

    /// El que ya se veía sigue: dos criaturas que se cruzan no se turnan.
    #[test]
    fn no_titila() {
        let mut t = [e(Quien::Criatura, 0.0, 0.0, 3), e(Quien::Criatura, 32.0, 0.0, 1)];
        t[0].visto = true;
        assert_eq!(vistos(&t, &[]), [true, false]);
    }

    /// Vendedores uno al lado del otro: el segundo y el tercero bajan; el cuarto se apaga.
    #[test]
    fn los_quietos_bajan_un_renglon() {
        let mut t = [e(Quien::Criatura, 0.0, 0.0, 1), e(Quien::Criatura, 32.0, 0.0, 2), e(Quien::Criatura, 40.0, 0.0, 3), e(Quien::Criatura, 45.0, 0.0, 4)];
        t.iter_mut().for_each(|x| x.quieto = true);
        t[1].clan = Some((40.0, 13.0, 40.0, ALTO_LINEA));
        let l = elegir(&t, &[]);
        assert_eq!(l[0], Lugar { nombre: true, clan: false, baja: 0.0 });
        assert_eq!(l[1], Lugar { nombre: true, clan: false, baja: RENGLON });
        assert_eq!(l[2], Lugar { nombre: true, clan: false, baja: 2.0 * RENGLON });
        assert!(!l[3].nombre);
    }

    /// La línea del clan propio también ocupa lugar.
    #[test]
    fn el_clan_propio_no_se_pisa() {
        let mut t = [e(Quien::Propio, 0.0, 0.0, 0), e(Quien::Criatura, 32.0, 0.0, 1)];
        t[0].clan = Some((0.0, 13.0, 60.0, ALTO_LINEA));
        t[1].quieto = true;
        assert_eq!(elegir(&t, &[])[1], Lugar { nombre: true, clan: false, baja: 2.0 * RENGLON });
    }

    /// Tapado por un cuerpo o por un diálogo no se ve, salvo el propio y el del mouse.
    #[test]
    fn lo_que_tapa() {
        let mut t = [e(Quien::Jugador, 0.0, 0.0, 1), e(Quien::Criatura, 200.0, 0.0, 1)];
        t[0].tapado = true;
        t[0].quieto = true;
        assert_eq!(vistos(&t, &[(210.0, 4.0, 40.0, 13.0)]), [false, false]);
        t[0].quien = Quien::Propio;
        t[1].quien = Quien::Mouse;
        assert_eq!(vistos(&t, &[(210.0, 4.0, 40.0, 13.0)]), [true, true]);
    }

    /// El clan se apaga solo si pisa el nombre de otro; el nombre propio de cada uno no cuenta.
    #[test]
    fn clanes() {
        let mut t = [e(Quien::Jugador, 0.0, 0.0, 1), e(Quien::Jugador, 0.0, 13.0, 2)];
        t[0].clan = Some((10.0, 13.0, 40.0, ALTO_LINEA));
        t[1].clan = Some((10.0, 26.0, 40.0, ALTO_LINEA));
        let l: Vec<_> = elegir(&t, &[]).iter().map(|l| (l.nombre, l.clan)).collect();
        assert_eq!(l, [(true, false), (true, true)]);
    }

    #[test]
    fn se_apaga_de_a_poco() {
        assert_eq!(apagar(0.0, true, APAGADO_MS / 2.0), 0.5);
        assert_eq!(apagar(0.5, false, APAGADO_MS), 0.0);
        assert_eq!(apagar(1.0, true, 16.0), 1.0);
    }
}
