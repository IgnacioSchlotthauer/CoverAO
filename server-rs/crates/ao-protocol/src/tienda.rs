//! D-550: la tienda por créditos. Lo que comparten el servidor y el cliente nuevo: qué se vende y lo
//! que viaja en [`crate::PaqueteExtra::Tienda`], [`crate::PaqueteExtra::Aspecto`] y
//! [`crate::PaqueteExtra::Beneficios`].
//!
//! El cliente pide con comandos de chat ([`crate::PaqueteExtraCliente::Comando`]):
//!
//! * `TIENDA`: abrirla.
//! * `TIENDA COMPRAR <producto> <pedido> <precio> [dato]`: `pedido` es un texto al azar que se
//!   repite si hay que reintentar (así no cobra dos veces); si `precio` no es el del servidor, la
//!   compra no se hace; `dato` es la cabeza o el nombre elegido.
//! * `TIENDA USAR <producto>` y `TIENDA SACAR <producto>`: ponerse o sacarse un aspecto.
//! * `TIENDA DEVOLVER <compra>`.

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// Qué se vende (`ao_data::tienda::Tipo`).
pub mod tipo {
    pub const ARMADURA: u8 = 1;
    pub const ARMA: u8 = 2;
    pub const ESCUDO: u8 = 3;
    pub const CASCO: u8 = 4;
    pub const CONJUNTO: u8 = 5;
    pub const CABEZA: u8 = 6;
    pub const GENERO: u8 = 7;
    pub const NOMBRE: u8 = 8;
    pub const LUGAR: u8 = 9;
    pub const BOVEDA: u8 = 10;
    pub const ATAJOS: u8 = 11;
    pub const COLGANTE: u8 = 12;
    /// D-553: la cara propia, hecha con una foto.
    pub const FOTO: u8 = 13;
}

/// Clases de arma (`ao_data::tienda::TipoArma`).
pub mod arma {
    /// De 1 a 7, como se leen.
    pub const NOMBRES: [&str; 7] = ["espadas", "hachas", "mazas", "lanzas", "dagas", "báculos", "arcos"];

    pub fn nombre(t: u8) -> &'static str {
        NOMBRES.get((t as usize).wrapping_sub(1)).copied().unwrap_or("")
    }
}

/// Lugares de una pestaña de bóveda, y pestañas que puede haber (la de siempre y dos compradas).
pub const LUGARES_PESTANIA: u8 = 40;
pub const PESTANIAS_BOVEDA: u8 = 3;
/// Listas de compras del Proveedor (D-585) con el producto comprado. Hasta D-585 el mismo producto daba
/// conjuntos de atajos, y por eso el tipo se llama `Atajos`.
pub const LISTAS_COMPRAS: u8 = 3;

/// Lo que se ve en lugar del equipo real (0: lo real).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Aspecto {
    pub cuerpo: i16,
    pub arma: i16,
    pub escudo: i16,
    pub casco: i16,
}

/// Si se puede comprar.
pub mod estado {
    pub const SE_PUEDE: u8 = 0;
    pub const YA_LO_TIENE: u8 = 1;
    /// Ahora no: [`super::Producto::motivo`] dice por qué.
    pub const NO: u8 = 2;
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Producto {
    pub id: i16,
    pub tipo: u8,
    pub nombre: String,
    pub descripcion: String,
    /// Lo que le sale a esta cuenta (un conjunto baja si ya tiene piezas).
    pub precio: i32,
    /// El precio sin oferta (0: no está en oferta).
    pub antes: i32,
    pub icono: i32,
    pub destacado: bool,
    /// Días que quedan a la venta (-1: siempre).
    pub dias: i16,
    /// Cómo se ve en la raza del que mira, y a qué armas se aplica ([`arma`]).
    pub aspecto: Aspecto,
    pub tipo_arma: u8,
    pub incluye: Vec<i16>,
    pub estado: u8,
    pub motivo: String,
}

/// Un aspecto que ya es de la cuenta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Mio {
    pub producto: i16,
    /// Lo tiene puesto este personaje.
    pub puesto: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Compra {
    pub id: i32,
    pub fecha: String,
    pub nombre: String,
    pub personaje: String,
    pub precio: i32,
    pub devuelta: bool,
    /// Horas que quedan para devolverla (0: no se puede).
    pub horas: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tienda {
    /// La pidió el jugador: hay que abrirla.
    pub abrir: bool,
    pub comprados: i32,
    pub regalo: i32,
    /// Lo que se vende y lo que ya no pero el jugador tiene.
    pub productos: Vec<Producto>,
    pub mios: Vec<Mio>,
    pub compras: Vec<Compra>,
}

fn cuantos(q: &mut ByteQueue, n: usize) -> QResult<usize> {
    let n = n.min(u8::MAX as usize);
    q.write_byte(n as u8)?;
    Ok(n)
}

impl Aspecto {
    pub(crate) fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        for v in [self.cuerpo, self.arma, self.escudo, self.casco] {
            q.write_integer(v)?;
        }
        Ok(())
    }

    pub(crate) fn leer(r: &mut Reader) -> QResult<Self> {
        Ok(Self { cuerpo: r.integer()?, arma: r.integer()?, escudo: r.integer()?, casco: r.integer()? })
    }
}

impl Tienda {
    pub(crate) fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_boolean(self.abrir)?;
        q.write_long(self.comprados)?;
        q.write_long(self.regalo)?;
        let n = cuantos(q, self.productos.len())?;
        for p in &self.productos[..n] {
            q.write_integer(p.id)?;
            q.write_byte(p.tipo)?;
            q.write_ascii_string(&p.nombre)?;
            q.write_ascii_string(&p.descripcion)?;
            q.write_long(p.precio)?;
            q.write_long(p.antes)?;
            q.write_long(p.icono)?;
            q.write_boolean(p.destacado)?;
            q.write_integer(p.dias)?;
            p.aspecto.escribir(q)?;
            q.write_byte(p.tipo_arma)?;
            let m = cuantos(q, p.incluye.len())?;
            for i in &p.incluye[..m] {
                q.write_integer(*i)?;
            }
            q.write_byte(p.estado)?;
            q.write_ascii_string(&p.motivo)?;
        }
        let n = cuantos(q, self.mios.len())?;
        for m in &self.mios[..n] {
            q.write_integer(m.producto)?;
            q.write_boolean(m.puesto)?;
        }
        let n = cuantos(q, self.compras.len())?;
        for c in &self.compras[..n] {
            q.write_long(c.id)?;
            q.write_ascii_string(&c.fecha)?;
            q.write_ascii_string(&c.nombre)?;
            q.write_ascii_string(&c.personaje)?;
            q.write_long(c.precio)?;
            q.write_boolean(c.devuelta)?;
            q.write_byte(c.horas)?;
        }
        Ok(())
    }

    pub(crate) fn leer(r: &mut Reader) -> QResult<Self> {
        let mut t = Tienda { abrir: r.boolean()?, comprados: r.long()?, regalo: r.long()?, ..Default::default() };
        for _ in 0..r.byte()? {
            let mut p = Producto {
                id: r.integer()?,
                tipo: r.byte()?,
                nombre: r.string()?,
                descripcion: r.string()?,
                precio: r.long()?,
                antes: r.long()?,
                icono: r.long()?,
                destacado: r.boolean()?,
                dias: r.integer()?,
                aspecto: Aspecto::leer(r)?,
                tipo_arma: r.byte()?,
                ..Default::default()
            };
            for _ in 0..r.byte()? {
                p.incluye.push(r.integer()?);
            }
            p.estado = r.byte()?;
            p.motivo = r.string()?;
            t.productos.push(p);
        }
        for _ in 0..r.byte()? {
            t.mios.push(Mio { producto: r.integer()?, puesto: r.boolean()? });
        }
        for _ in 0..r.byte()? {
            t.compras.push(Compra {
                id: r.long()?,
                fecha: r.string()?,
                nombre: r.string()?,
                personaje: r.string()?,
                precio: r.long()?,
                devuelta: r.boolean()?,
                horas: r.byte()?,
            });
        }
        Ok(t)
    }

    pub fn saldo(&self) -> i64 {
        self.comprados as i64 + self.regalo as i64
    }

    pub fn producto(&self, id: i16) -> Option<&Producto> {
        self.productos.iter().find(|p| p.id == id)
    }
}

/// Cabezas (hombre, mujer) que puede elegir cada raza (`DameOpciones` de `frmCrearPersonaje`).
pub const CABEZAS: [((i16, i16), (i16, i16)); 6] = [
    ((1, 30), (70, 80)),
    ((101, 121), (170, 189)),
    ((202, 212), (270, 278)),
    ((401, 409), (470, 481)),
    ((301, 315), (370, 373)),
    ((501, 514), (570, 573)),
];

/// Las de la raza `raza` (1 a 6) y el género `genero` (1 hombre, 2 mujer).
pub fn cabezas(raza: i32, genero: i32) -> std::ops::RangeInclusive<i16> {
    let r = CABEZAS[(raza - 1).clamp(0, 5) as usize];
    let (a, b) = if genero == 2 { r.1 } else { r.0 };
    a..=b
}
