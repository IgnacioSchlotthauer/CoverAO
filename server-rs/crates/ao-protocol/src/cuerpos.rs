//! Qué cuerpos son una montura o una barca: lo tienen que saber igual el servidor y el cliente (la velocidad, el sonido, y qué
//! equipo no se dibuja encima).

/// El `NumRopaje` de las monturas de `obj.dat` (`ObjType=44`): las de siempre, los mismos que `isMontura` del VB6, las de D-633 y las
/// de D-657, con su nivel (de 1 a 3): común, reforzada o de guerra.
pub const MONTURAS: [(i16, u8); 22] = [
    (416, 1), (415, 1), (412, 1), (381, 2), (383, 2), (384, 2), (382, 2), (413, 2), (633, 2), (292, 3), (291, 3), (317, 3), (624, 3), (625, 3),
    (626, 3), (627, 3), (628, 3), (629, 3), (634, 3), (635, 3), (636, 3), (637, 3),
];
/// El de las barcas (`ObjType=31`): Barca, Galera, Galeón y las de D-633.
pub const BARCAS: [i16; 6] = [84, 85, 86, 630, 631, 632];
/// Los aspectos de la Tienda Legión.
pub const ASPECTOS_MONTURA: std::ops::RangeInclusive<i16> = 1101..=1149;
pub const ASPECTOS_BARCA: std::ops::RangeInclusive<i16> = 1151..=1199;

/// D-640: los premium, que además van apenas más rápido.
pub const PREMIUM_MONTURA: std::ops::RangeInclusive<i16> = 1121..=1149;
pub const PREMIUM_BARCA: std::ops::RangeInclusive<i16> = 1171..=1199;
/// A cuánto se camina, en % de lo que se camina a pie: montado, como `velocidadMontando` de V0.9; en barca, igual que a pie.
pub const A_PIE: i32 = 100;
pub const MONTADO: i32 = 120;
/// D-657: lo que corre cada nivel de montura. En la primera, lo de siempre.
pub const POR_NIVEL: [i32; 3] = [MONTADO, 125, 130];
/// Un aspecto premium corre esto o, si la montura ya corre más, [`PREMIUM_DE_MAS`] por encima de ella: nunca la frena.
pub const MONTADO_PREMIUM: i32 = 125;
pub const PREMIUM_DE_MAS: i32 = 2;
pub const EN_BARCA_PREMIUM: i32 = 105;

/// La velocidad del que lleva el cuerpo `cuerpo` (el de verdad) y se ve con el de `aspecto` (0: ninguno).
pub fn velocidad(cuerpo: i16, aspecto: i16) -> i32 {
    let (aspecto, _) = crate::tienda::tinte::partir(aspecto);
    if es_montura(cuerpo) {
        let suya = POR_NIVEL[nivel_montura(cuerpo).max(1) as usize - 1];
        if PREMIUM_MONTURA.contains(&aspecto) { MONTADO_PREMIUM.max(suya + PREMIUM_DE_MAS) } else { suya }
    } else if es_barca(cuerpo) && PREMIUM_BARCA.contains(&aspecto) {
        EN_BARCA_PREMIUM
    } else {
        A_PIE
    }
}

pub fn es_montura(cuerpo: i16) -> bool {
    nivel_montura(cuerpo) > 0 || ASPECTOS_MONTURA.contains(&cuerpo)
}

/// 1 (común), 2 (reforzada) o 3 (de guerra); 0 si no es una montura que se consiga jugando.
pub fn nivel_montura(cuerpo: i16) -> u8 {
    MONTURAS.iter().find(|m| m.0 == cuerpo).map_or(0, |m| m.1)
}

/// También la fragata fantasmal (87), las de la Armada y el Caos (190, 189) y las ciudadanas y criminales (396 a 400). El que
/// navega no lleva cabeza (`DrawPJ` de V0.9 la saltea).
pub fn es_barca(cuerpo: i16) -> bool {
    BARCAS.contains(&cuerpo) || ASPECTOS_BARCA.contains(&cuerpo) || matches!(cuerpo, 87 | 189 | 190 | 396..=400)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_cuerpo_es_una_sola_cosa() {
        let (m, b): (Vec<i16>, Vec<i16>) = ((1..1300).filter(|&n| es_montura(n)).collect(), (1..1300).filter(|&n| es_barca(n)).collect());
        assert_eq!((m.len(), b.len()), (22 + 49, 6 + 49 + 8));
        assert!(m.iter().all(|n| !b.contains(n)));
        // Los premium apenas cambian la velocidad, y sólo mientras se los usa.
        assert_eq!([velocidad(1, 0), velocidad(1, 1121), velocidad(416, 0), velocidad(416, 1101), velocidad(416, 1121)], [100, 100, 120, 120, 125]);
        assert_eq!([velocidad(416, 1121 + 4000 * 3), velocidad(84, 0), velocidad(84, 1151), velocidad(84, 1171), velocidad(84, 1121)], [125, 100, 100, 105, 100]);
        // D-657: por nivel, y con un aspecto premium siempre un poco más que sin él.
        assert_eq!([412, 413, 633, 291, 317, 629, 637].map(|c| velocidad(c, 0)), [120, 125, 125, 130, 130, 130, 130]);
        assert_eq!([415, 384, 628].map(|c| velocidad(c, 1123)), [125, 127, 132]);
        assert_eq!([415, 384, 628].map(|c| velocidad(c, 1103)), [120, 125, 130]);
        assert!(MONTURAS.iter().all(|&(c, _)| velocidad(c, 1121) > velocidad(c, 0)));
        assert!(es_montura(416) && es_barca(84) && !es_montura(1) && !es_barca(1) && !es_barca(88));
    }
}
