//! Qué cuerpos son una montura o una barca: lo tienen que saber igual el servidor y el cliente (la velocidad, el sonido, y qué
//! equipo no se dibuja encima).

/// El `NumRopaje` de las monturas de `obj.dat` (`ObjType=44`): las de siempre, los mismos que `isMontura` del VB6, y las de D-633.
pub const MONTURAS: [i16; 17] = [416, 415, 412, 381, 383, 384, 382, 413, 292, 291, 317, 624, 625, 626, 627, 628, 629];
/// El de las barcas (`ObjType=31`): Barca, Galera, Galeón y las de D-633.
pub const BARCAS: [i16; 6] = [84, 85, 86, 630, 631, 632];
/// Los aspectos de la Tienda Legión.
pub const ASPECTOS_MONTURA: std::ops::RangeInclusive<i16> = 1101..=1149;
pub const ASPECTOS_BARCA: std::ops::RangeInclusive<i16> = 1151..=1199;

pub fn es_montura(cuerpo: i16) -> bool {
    MONTURAS.contains(&cuerpo) || ASPECTOS_MONTURA.contains(&cuerpo)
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
        assert_eq!((m.len(), b.len()), (17 + 49, 6 + 49 + 8));
        assert!(m.iter().all(|n| !b.contains(n)));
        assert!(es_montura(416) && es_barca(84) && !es_montura(1) && !es_barca(1) && !es_barca(88));
    }
}
