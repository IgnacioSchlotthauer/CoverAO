//! D-554: la foto con la que el jugador hace su cara ([`crate::cara`]). La elige y la encuadra en el cliente
//! nuevo; el servidor se la deja al servicio que la dibuja (`server-rs/fotos/`) y no la guarda.
//!
//! Viaja sin comprimir, siempre del mismo largo: así el servidor nunca abre una imagen que mandó otro. Son
//! 256×256 píxeles en luz y color por separado, con el color a la mitad de tamaño (como un JPEG): el plano Y y
//! después Cb y Cr de 128×128. Va adentro de un sobre que sólo abre el servidor ([`crate::sellado`]).
//!
//! Comandos ([`crate::PaqueteExtraCliente::Comando`]), que contestan con [`crate::PaqueteExtra::CaraFoto`]:
//!
//! * `FOTO SUBIR <i> <n> <hexadecimal>`: el sobre, en pedazos ([`crate::cara::en_pedazos`]). El último la manda.
//! * `FOTO ELEGIR <k>`: ponerse el dibujo `k` (de 1 a [`INTENTOS`]). Se puede cambiar de dibujo después.
//! * `FOTO DEVOLVER`: ninguno le gusta. Devuelve la compra si todavía no se puso ninguno.
//! * `FOTO ESTADO`: cómo va.

/// Lado de la foto encuadrada.
pub const LADO: usize = 256;
const MITAD: usize = LADO / 2;
pub const LARGO: usize = LADO * LADO + 2 * MITAD * MITAD;
/// Lo que agrega el sobre: la clave de un solo uso y la firma.
const SOBRE: usize = crate::sellado::LARGO_CLAVE + 16;
pub const MAX_PEDAZOS: usize = (LARGO + SOBRE).div_ceil(crate::cara::PEDAZO);
/// Dibujos que trae cada compra.
pub const INTENTOS: u8 = 3;

/// Cómo va la foto de este personaje.
pub mod estado {
    /// No hay ninguna comprada.
    pub const NADA: u8 = 0;
    /// Comprada: se puede mandar una foto o elegir un dibujo.
    pub const COMPRADA: u8 = 1;
    pub const DIBUJANDO: u8 = 2;
    /// Ya se puso uno de los dibujos, y puede cambiar por otro o usar los que le quedan. Sólo desde
    /// [`crate::extra::VERSION_FOTO_ELEGIDA`]; a los de antes les llega [`NADA`].
    pub const ELEGIDA: u8 = 3;
}

/// De `LADO`×`LADO` píxeles r, g, b a como viaja.
pub fn de_rgb(rgb: &[u8]) -> Vec<u8> {
    assert_eq!(rgb.len(), LADO * LADO * 3);
    let en = |x: usize, y: usize| {
        let i = (y * LADO + x) * 3;
        [rgb[i] as f32, rgb[i + 1] as f32, rgb[i + 2] as f32]
    };
    let byte = |v: f32| v.round().clamp(0.0, 255.0) as u8;
    let mut b = Vec::with_capacity(LARGO);
    for y in 0..LADO {
        for x in 0..LADO {
            let [r, g, a] = en(x, y);
            b.push(byte(0.299 * r + 0.587 * g + 0.114 * a));
        }
    }
    for (kr, kg, kb) in [(-0.168_736, -0.331_264, 0.5), (0.5, -0.418_688, -0.081_312)] {
        for y in 0..MITAD {
            for x in 0..MITAD {
                let suma: f32 = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().map(|(dx, dy)| en(2 * x + dx, 2 * y + dy)).map(|[r, g, a]| kr * r + kg * g + kb * a).sum();
                b.push(byte(128.0 + suma / 4.0));
            }
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largo_y_colores() {
        assert_eq!(LARGO, 98_304);
        // Blanco, negro y rojo: los valores de siempre del JPEG.
        for (c, yuv) in [([255, 255, 255], [255, 128, 128]), ([0, 0, 0], [0, 128, 128]), ([255, 0, 0], [76, 85, 255])] {
            let b = de_rgb(&c.repeat(LADO * LADO));
            assert_eq!((b.len(), [b[0], b[LADO * LADO], b[LARGO - 1]]), (LARGO, yuv));
        }
    }

    #[test]
    fn el_sobre_entra_en_los_pedazos() {
        let sobre = crate::sellado::sellar(&crate::sellado::publica(&[7; 32]), &[1; 16], &vec![9; LARGO]).unwrap();
        assert_eq!(sobre.len(), LARGO + SOBRE);
        let v = crate::cara::en_pedazos("FOTO SUBIR", &sobre);
        assert_eq!(v.len(), MAX_PEDAZOS);
        let p = crate::cara::pedazo(v[98].strip_prefix("FOTO SUBIR ").unwrap(), MAX_PEDAZOS).unwrap();
        assert_eq!((p.0, p.1), (98, MAX_PEDAZOS));
    }
}
