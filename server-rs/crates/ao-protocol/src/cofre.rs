//! D-663 (P-336): el Cofre de la Legión. Lo que viaja en [`crate::PaqueteExtra::Cofre`].
//!
//! El cliente pide con comandos de chat, como en la tienda ([`crate::tienda`]):
//!
//! * `TIENDA COFRE VER <clase>`: los premios con las armas de esa clase.
//! * `TIENDA COFRE ABRIR <clase> <pedido> <precio>`: `pedido` es un texto al azar que se repite si hay que reintentar (así no
//!   cobra dos veces ni sortea de nuevo); si `precio` no es el del servidor, no se abre.
//! * `TIENDA COFRE CANJEAR <objeto> <pedido> <fragmentos>`: cambia fragmentos por esa arma.
//! * `TIENDA COFRE RETIRAR <número>`: lo que quedó esperando lugar.
//!
//! El premio lo sortea y lo dice el servidor. Los porcentajes son los que usa para sortear, con lo que la cuenta ya tiene.

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// Las partes en que se divide el sorteo: 1 % son 1200. Así el 20 % de los colgantes se reparte justo entre uno, dos, tres o cuatro.
pub const PARTES: i32 = 120_000;

/// Qué es un premio.
pub mod que {
    pub const COLGANTE: u8 = 1;
    /// Un arma de la clase, y una legendaria.
    pub const ARMA: u8 = 2;
    pub const LEGENDARIA: u8 = 3;
    pub const FRAGMENTOS: u8 = 4;
    /// Pociones, el Pendiente del Sacrificio.
    pub const OBJETO: u8 = 5;
    pub const ORO: u8 = 6;
    pub const SKIN: u8 = 7;
    pub const COLOR: u8 = 8;
}

/// Un renglón de la tabla, o lo que salió.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Premio {
    /// [`que`].
    pub que: u8,
    pub nombre: String,
    /// El golpe de un arma, o por qué son fragmentos.
    pub detalle: String,
    /// De [`PARTES`].
    pub partes: i32,
    /// El objeto (0: no es uno) y el dibujo de los que no lo son (0: el cliente pone el suyo).
    pub objeto: i16,
    pub icono: i32,
}

/// Un arma que se puede cambiar por fragmentos.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Canje {
    pub objeto: i16,
    pub nombre: String,
    pub detalle: String,
    pub legendaria: bool,
    pub cuesta: i32,
}

/// Lo que ganó y espera lugar en el inventario.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Espera {
    pub id: i32,
    /// 0: oro.
    pub objeto: i16,
    pub cantidad: i32,
    pub nombre: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cofre {
    pub precio: i32,
    /// Se paga sólo con créditos de regalo.
    pub solo_regalo: bool,
    /// Por qué no se puede abrir ahora. Vacío: se puede.
    pub motivo: String,
    /// Para qué clase son las armas, y para cuáles hay.
    pub clase: u8,
    pub clases: Vec<u8>,
    pub premios: Vec<Premio>,
    pub canjes: Vec<Canje>,
    /// Los que abrió sin que saliera un colgante, y al cuánto sale seguro (0: ya los tiene todos). Lo mismo con las armas.
    pub colgante: (u8, u8),
    pub arma: (u8, u8),
    /// Los que abrió hoy y este mes, y hasta cuántos se puede.
    pub hoy: (u8, u8),
    pub mes: (u8, u8),
    pub fragmentos: i32,
    /// Los que ya le dieron los jefes hoy, y hasta cuántos.
    pub jefes_hoy: (u8, u8),
    pub espera: Vec<Espera>,
    /// Lo que acaba de salir.
    pub salio: Option<Premio>,
}

fn cuantos(q: &mut ByteQueue, n: usize) -> QResult<usize> {
    let n = n.min(u8::MAX as usize);
    q.write_byte(n as u8)?;
    Ok(n)
}

impl Premio {
    fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.que)?;
        q.write_ascii_string(&self.nombre)?;
        q.write_ascii_string(&self.detalle)?;
        q.write_long(self.partes)?;
        q.write_integer(self.objeto)?;
        q.write_long(self.icono)
    }

    fn leer(r: &mut Reader) -> QResult<Self> {
        Ok(Self { que: r.byte()?, nombre: r.string()?, detalle: r.string()?, partes: r.long()?, objeto: r.integer()?, icono: r.long()? })
    }

    /// "6,67 %".
    pub fn por_ciento(&self) -> String {
        por_ciento(self.partes)
    }
}

/// Las partes como se leen: "20 %", "6,67 %", "0,5 %".
pub fn por_ciento(partes: i32) -> String {
    let c = (partes as i64 * 10_000 + PARTES as i64 / 2) / PARTES as i64;
    let t = match (c / 100, c % 100) {
        (e, 0) => e.to_string(),
        (e, d) if d % 10 == 0 => format!("{e},{}", d / 10),
        (e, d) => format!("{e},{d:02}"),
    };
    t + " %"
}

impl Cofre {
    pub(crate) fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_long(self.precio)?;
        q.write_boolean(self.solo_regalo)?;
        q.write_ascii_string(&self.motivo)?;
        q.write_byte(self.clase)?;
        let n = cuantos(q, self.clases.len())?;
        for c in &self.clases[..n] {
            q.write_byte(*c)?;
        }
        let n = cuantos(q, self.premios.len())?;
        for p in &self.premios[..n] {
            p.escribir(q)?;
        }
        let n = cuantos(q, self.canjes.len())?;
        for c in &self.canjes[..n] {
            q.write_integer(c.objeto)?;
            q.write_ascii_string(&c.nombre)?;
            q.write_ascii_string(&c.detalle)?;
            q.write_boolean(c.legendaria)?;
            q.write_long(c.cuesta)?;
        }
        for (a, b) in [self.colgante, self.arma, self.hoy, self.mes, self.jefes_hoy] {
            q.write_byte(a)?;
            q.write_byte(b)?;
        }
        q.write_long(self.fragmentos)?;
        let n = cuantos(q, self.espera.len())?;
        for e in &self.espera[..n] {
            q.write_long(e.id)?;
            q.write_integer(e.objeto)?;
            q.write_long(e.cantidad)?;
            q.write_ascii_string(&e.nombre)?;
        }
        q.write_boolean(self.salio.is_some())?;
        self.salio.as_ref().map_or(Ok(()), |p| p.escribir(q))
    }

    pub(crate) fn leer(r: &mut Reader) -> QResult<Self> {
        let mut c = Cofre { precio: r.long()?, solo_regalo: r.boolean()?, motivo: r.string()?, clase: r.byte()?, ..Default::default() };
        c.clases = (0..r.byte()?).map(|_| r.byte()).collect::<QResult<_>>()?;
        c.premios = (0..r.byte()?).map(|_| Premio::leer(r)).collect::<QResult<_>>()?;
        for _ in 0..r.byte()? {
            c.canjes.push(Canje { objeto: r.integer()?, nombre: r.string()?, detalle: r.string()?, legendaria: r.boolean()?, cuesta: r.long()? });
        }
        for p in [&mut c.colgante, &mut c.arma, &mut c.hoy, &mut c.mes, &mut c.jefes_hoy] {
            *p = (r.byte()?, r.byte()?);
        }
        c.fragmentos = r.long()?;
        for _ in 0..r.byte()? {
            c.espera.push(Espera { id: r.long()?, objeto: r.integer()?, cantidad: r.long()?, nombre: r.string()? });
        }
        if r.boolean()? {
            c.salio = Some(Premio::leer(r)?);
        }
        Ok(c)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extra::VERSION_COFRE;
    use crate::PaqueteExtra;

    #[test]
    fn ida_y_vuelta() {
        let p = |que, partes| Premio { que, nombre: "Última Palabra".into(), detalle: "Golpe 18/23".into(), partes, objeto: 2130, icono: 12 };
        let c = Cofre {
            precio: 250,
            solo_regalo: true,
            motivo: "Hoy ya abriste 10".into(),
            clase: 4,
            clases: vec![1, 2, 18],
            premios: vec![p(que::ARMA, 2400), p(que::LEGENDARIA, 600)],
            canjes: vec![Canje { objeto: 2130, nombre: "Dos Lunas".into(), detalle: "x".into(), legendaria: true, cuesta: 480 }],
            colgante: (3, 10),
            arma: (41, 50),
            hoy: (2, 10),
            mes: (7, 30),
            fragmentos: 123,
            jefes_hoy: (5, 6),
            espera: vec![Espera { id: 9, objeto: 0, cantidad: 300_000, nombre: "Oro".into() }],
            salio: Some(p(que::ORO, 0)),
        };
        for c in [c, Cofre::default()] {
            let p = PaqueteExtra::Cofre(Box::new(c));
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(p.version_minima(), VERSION_COFRE);
            const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_COFRE) };
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        }
    }

    #[test]
    fn los_porcentajes_se_leen() {
        assert_eq!([24_000, 6000, 8000, 1200, 600, 30_000].map(por_ciento), ["20 %", "5 %", "6,67 %", "1 %", "0,5 %", "25 %"]);
    }
}
