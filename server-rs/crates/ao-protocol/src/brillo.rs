//! D-591: el efecto de fondo de un arma. En el VB6 dependía de su dibujo (`PonerAura`, en el cliente); acá
//! lo dicen los datos y se lo avisa el servidor al cliente nuevo, así un arma mejor nunca brilla menos.

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// El nivel más alto.
pub const NIVEL_MAXIMO: u8 = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Brillo {
    /// De 1 a [`NIVEL_MAXIMO`]; 0, sin efecto.
    pub nivel: u8,
    /// El `Grh` del dibujo.
    pub figura: i16,
    pub rgb: [u8; 3],
}

impl Brillo {
    /// `nivel,figura,RRGGBB`. Lo que no se entiende es sin efecto.
    pub fn desde_texto(t: &str) -> Self {
        let mut p = t.split(',').map(str::trim);
        let mut leer = || {
            let nivel = p.next()?.parse().ok().filter(|n| (1..=NIVEL_MAXIMO).contains(n))?;
            let figura = p.next()?.parse().ok().filter(|&g| g > 0)?;
            let c = p.next().filter(|c| c.len() == 6)?;
            let c = u32::from_str_radix(c, 16).ok()?;
            Some(Self { nivel, figura, rgb: [(c >> 16) as u8, (c >> 8) as u8, c as u8] })
        };
        leer().unwrap_or_default()
    }

    pub(crate) fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.nivel)?;
        q.write_integer(self.figura)?;
        self.rgb.iter().try_for_each(|&c| q.write_byte(c))
    }

    pub(crate) fn leer(r: &mut Reader) -> QResult<Self> {
        Ok(Self { nivel: r.byte()?, figura: r.integer()?, rgb: [r.byte()?, r.byte()?, r.byte()?] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn del_texto() {
        assert_eq!(Brillo::desde_texto("5, 20133,FF3300"), Brillo { nivel: 5, figura: 20133, rgb: [0xFF, 0x33, 0] });
        for malo in ["", "0,20133,FF3300", "6,20133,FF3300", "3,20133", "3,x,FF3300", "3,20133,ROJO", "3,20133,FF33"] {
            assert_eq!(Brillo::desde_texto(malo), Brillo::default(), "{malo:?}");
        }
    }
}
