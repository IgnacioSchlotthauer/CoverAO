//! Port parcial de `ModFacciones.bas` (títulos por rango). El resto del
//! módulo (enlistar, recompensas, expulsión) se completa en la fase 5.11.

/// `TituloCaos` (ModFacciones.bas:470). Rango fuera de 1..10 → "".
pub fn titulo_caos(rango: u8) -> &'static str {
    match rango {
        1 => "Miembro de las Hordas",
        2 => "Guerrero del Caos",
        3 => "Teniente del Caos",
        4 => "Comandante del Caos",
        5 => "General del Caos",
        6 => "Elite del Caos",
        7 => "Asolador de las Sombras",
        8 => "Caballero Negro",
        9 => "Emisario de las Sombras",
        10 => "Avatar del Apocalipsis",
        _ => "",
    }
}

/// `TituloReal` (ModFacciones.bas:494).
pub fn titulo_real(rango: u8) -> &'static str {
    match rango {
        1 => "Legionario",
        2 => "Soldado Real",
        3 => "Teniente Real",
        4 => "Comandante Real",
        5 => "General Real",
        6 => "Elite Real",
        7 => "Guardian del Bien",
        8 => "Caballero Imperial",
        9 => "Justiciero",
        10 => "Guardia Imperial",
        _ => "",
    }
}

/// `TituloMilicia` (ModFacciones.bas:518). Sólo 7 rangos.
pub fn titulo_milicia(rango: u8) -> &'static str {
    match rango {
        1 => "Milicia de Reserva",
        2 => "Miliciano",
        3 => "Miliciano Elite",
        4 => "Soldado de la República",
        5 => "Soldado Raso",
        6 => "Soldado Elite",
        7 => "Comandante de la República",
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulos() {
        // ModFacciones.bas:470-540
        assert_eq!(titulo_caos(10), "Avatar del Apocalipsis");
        assert_eq!(titulo_real(1), "Legionario");
        assert_eq!(titulo_milicia(7), "Comandante de la República");
        assert_eq!(titulo_milicia(8), "");
    }
}
