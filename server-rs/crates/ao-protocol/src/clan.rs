//! D-530: los clanes del Mundo con roles, oro, bóveda, mejoras y sede. Lo que comparten el servidor y el
//! cliente nuevo: los roles, los permisos y lo que viaja en [`crate::PaqueteExtra::ClanMundo`],
//! [`crate::PaqueteExtra::ClanBoveda`] y [`crate::PaqueteExtra::ClanRegistro`].

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// `clan_type` de `GuildFundate` para fundar el clan del ejército en el que está el personaje (D-612). El
/// VB6 manda de 0 a 5.
pub const FUNDAR_DE_MI_EJERCITO: u8 = 6;
/// Cómo se nombra en la ventana la alineación de un clan de antes, sin ejército.
pub const SIN_EJERCITO: &str = "Sin ejército";

/// Qué es cada uno en su clan.
pub mod rol {
    pub const NINGUNO: u8 = 0;
    pub const RECLUTA: u8 = 1;
    pub const MIEMBRO: u8 = 2;
    pub const OFICIAL: u8 = 3;
    pub const SEGUNDO: u8 = 4;
    pub const LIDER: u8 = 5;

    pub fn nombre(r: u8) -> &'static str {
        match r {
            RECLUTA => "Recluta",
            MIEMBRO => "Miembro",
            OFICIAL => "Oficial",
            SEGUNDO => "Segundo al mando",
            LIDER => "Líder",
            _ => "",
        }
    }
}

/// Lo que el líder puede dar o sacar a cada rol: bits de [`Permiso::puede`].
pub mod puede {
    pub const VER_BOVEDA: u8 = 1;
    pub const VER_REGISTRO: u8 = 2;
    pub const SOLICITUDES: u8 = 4;
    pub const ECHAR: u8 = 8;
    /// Pasar de Recluta a Miembro y al revés.
    pub const ASCENDER: u8 = 16;
    pub const NOTICIAS: u8 = 32;
    pub const TODOS: u8 = 63;

    /// Los bits y cómo se leen, en el orden de la ventana.
    pub const LISTA: [(u8, &str); 6] = [
        (VER_BOVEDA, "Ver la bóveda"),
        (VER_REGISTRO, "Ver el registro"),
        (SOLICITUDES, "Aceptar o rechazar solicitudes"),
        (ECHAR, "Echar a los de rol más bajo"),
        (ASCENDER, "Pasar de Recluta a Miembro"),
        (NOTICIAS, "Editar las noticias"),
    ];
}

/// Sin tope por día.
pub const SIN_TOPE: i32 = -1;

/// Lo que puede un rol.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Permiso {
    /// Bits de [`puede`].
    pub puede: u8,
    /// Objetos (unidades) y oro que saca por día; [`SIN_TOPE`].
    pub objetos: i32,
    pub oro: i32,
}

/// Con qué arranca un clan, de Recluta a Líder.
pub const PERMISOS_INICIALES: [Permiso; 5] = [
    Permiso { puede: 0, objetos: 0, oro: 0 },
    Permiso { puede: puede::VER_BOVEDA, objetos: 3, oro: 0 },
    Permiso { puede: puede::TODOS, objetos: 10, oro: 250_000 },
    Permiso { puede: puede::TODOS, objetos: 20, oro: 1_000_000 },
    Permiso { puede: puede::TODOS, objetos: SIN_TOPE, oro: SIN_TOPE },
];

/// Las mejoras que se compran con el oro del clan.
pub mod mejora {
    pub const BOVEDA: u8 = 0;
    pub const CUPO: u8 = 1;
}

/// Qué pasó, en el registro del clan.
pub mod movimiento {
    pub const DEPOSITO: u8 = 0;
    pub const RETIRO: u8 = 1;
    pub const DEPOSITO_ORO: u8 = 2;
    pub const RETIRO_ORO: u8 = 3;
    pub const MEJORA: u8 = 4;
    pub const ENTRO: u8 = 5;
    pub const SALIO: u8 = 6;
    pub const ECHADO: u8 = 7;
    pub const ROL: u8 = 8;
    pub const PERMISOS: u8 = 9;
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Miembro {
    pub nombre: String,
    pub rol: u8,
    pub clase: u8,
    pub nivel: u8,
    pub conectado: bool,
    /// Hace cuántos días que no entra.
    pub dias: i16,
}

/// Otro clan, como se lo ve en la lista.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OtroClan {
    pub nombre: String,
    pub alineacion: String,
    pub miembros: u8,
    pub cupo: u8,
    /// 0 en paz, 1 en guerra, 2 aliados.
    pub relacion: u8,
}

/// Lo que hace falta para fundar.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Requisito {
    pub texto: String,
    /// El dibujo del objeto (0: no es un objeto).
    pub grh: i32,
    pub cumple: bool,
}

/// Un escalón de una mejora.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Escalon {
    /// [`mejora`].
    pub que: u8,
    /// Lugares de bóveda o cupo de miembros.
    pub valor: u8,
    pub oro: i32,
}

/// La ventana del clan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Ventana {
    /// La pidió el jugador: hay que abrirla.
    pub abrir: bool,
    /// Está al lado del Maestre de Clanes.
    pub cerca: bool,
    /// Vacío si no tiene clan.
    pub nombre: String,
    pub alineacion: String,
    /// [`rol`] del que la recibe.
    pub rol: u8,
    pub oro: i32,
    pub cupo: u8,
    pub lugares: u8,
    /// Días que le faltan para poder sacar cosas.
    pub espera: u8,
    /// Lo que ya sacó hoy.
    pub objetos_hoy: i32,
    pub oro_hoy: i32,
    pub permisos: [Permiso; 5],
    pub miembros: Vec<Miembro>,
    pub solicitudes: Vec<String>,
    pub noticias: String,
    /// Los escalones que faltan comprar, los de cada mejora en orden.
    pub mejoras: Vec<Escalon>,
    /// Hay sede.
    pub sede: bool,
    pub en_sede: bool,
    pub clanes: Vec<OtroClan>,
    pub requisitos: Vec<Requisito>,
}

/// Algo guardado en la bóveda del clan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EnBoveda {
    /// Desde 1.
    pub lugar: u8,
    pub obj: i16,
    pub cantidad: i32,
    pub grh: i32,
    pub nombre: String,
}

/// Un renglón del registro.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Renglon {
    pub hace_min: i32,
    /// [`movimiento`].
    pub que: u8,
    pub quien: String,
    /// El objeto, el otro personaje o la mejora.
    pub detalle: String,
    pub cantidad: i32,
}

fn cuantos(q: &mut ByteQueue, n: usize) -> QResult<usize> {
    let n = n.min(u8::MAX as usize);
    q.write_byte(n as u8)?;
    Ok(n)
}

impl Ventana {
    pub(crate) fn escribir(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_boolean(self.abrir)?;
        q.write_boolean(self.cerca)?;
        q.write_ascii_string(&self.nombre)?;
        q.write_ascii_string(&self.alineacion)?;
        q.write_byte(self.rol)?;
        q.write_long(self.oro)?;
        q.write_byte(self.cupo)?;
        q.write_byte(self.lugares)?;
        q.write_byte(self.espera)?;
        q.write_long(self.objetos_hoy)?;
        q.write_long(self.oro_hoy)?;
        for p in &self.permisos {
            q.write_byte(p.puede)?;
            q.write_long(p.objetos)?;
            q.write_long(p.oro)?;
        }
        let n = cuantos(q, self.miembros.len())?;
        for m in &self.miembros[..n] {
            q.write_ascii_string(&m.nombre)?;
            q.write_byte(m.rol)?;
            q.write_byte(m.clase)?;
            q.write_byte(m.nivel)?;
            q.write_boolean(m.conectado)?;
            q.write_integer(m.dias)?;
        }
        let n = cuantos(q, self.solicitudes.len())?;
        for s in &self.solicitudes[..n] {
            q.write_ascii_string(s)?;
        }
        q.write_ascii_string(&self.noticias)?;
        let n = cuantos(q, self.mejoras.len())?;
        for e in &self.mejoras[..n] {
            q.write_byte(e.que)?;
            q.write_byte(e.valor)?;
            q.write_long(e.oro)?;
        }
        q.write_boolean(self.sede)?;
        q.write_boolean(self.en_sede)?;
        let n = cuantos(q, self.clanes.len())?;
        for c in &self.clanes[..n] {
            q.write_ascii_string(&c.nombre)?;
            q.write_ascii_string(&c.alineacion)?;
            q.write_byte(c.miembros)?;
            q.write_byte(c.cupo)?;
            q.write_byte(c.relacion)?;
        }
        let n = cuantos(q, self.requisitos.len())?;
        for r in &self.requisitos[..n] {
            q.write_ascii_string(&r.texto)?;
            q.write_long(r.grh)?;
            q.write_boolean(r.cumple)?;
        }
        Ok(())
    }

    pub(crate) fn leer(r: &mut Reader) -> QResult<Self> {
        let mut v = Ventana {
            abrir: r.boolean()?,
            cerca: r.boolean()?,
            nombre: r.string()?,
            alineacion: r.string()?,
            rol: r.byte()?,
            oro: r.long()?,
            cupo: r.byte()?,
            lugares: r.byte()?,
            espera: r.byte()?,
            objetos_hoy: r.long()?,
            oro_hoy: r.long()?,
            ..Default::default()
        };
        for p in &mut v.permisos {
            *p = Permiso { puede: r.byte()?, objetos: r.long()?, oro: r.long()? };
        }
        for _ in 0..r.byte()? {
            v.miembros.push(Miembro {
                nombre: r.string()?,
                rol: r.byte()?,
                clase: r.byte()?,
                nivel: r.byte()?,
                conectado: r.boolean()?,
                dias: r.integer()?,
            });
        }
        for _ in 0..r.byte()? {
            v.solicitudes.push(r.string()?);
        }
        v.noticias = r.string()?;
        for _ in 0..r.byte()? {
            v.mejoras.push(Escalon { que: r.byte()?, valor: r.byte()?, oro: r.long()? });
        }
        v.sede = r.boolean()?;
        v.en_sede = r.boolean()?;
        for _ in 0..r.byte()? {
            v.clanes.push(OtroClan {
                nombre: r.string()?,
                alineacion: r.string()?,
                miembros: r.byte()?,
                cupo: r.byte()?,
                relacion: r.byte()?,
            });
        }
        for _ in 0..r.byte()? {
            v.requisitos.push(Requisito { texto: r.string()?, grh: r.long()?, cumple: r.boolean()? });
        }
        Ok(v)
    }

    /// Lo que puede el que la recibe.
    pub fn mio(&self) -> Permiso {
        match self.rol {
            rol::RECLUTA..=rol::LIDER => self.permisos[self.rol as usize - 1],
            _ => Permiso::default(),
        }
    }
}

pub(crate) fn escribir_boveda(q: &mut ByteQueue, cosas: &[EnBoveda]) -> QResult<()> {
    let n = cuantos(q, cosas.len())?;
    for c in &cosas[..n] {
        q.write_byte(c.lugar)?;
        q.write_integer(c.obj)?;
        q.write_long(c.cantidad)?;
        q.write_long(c.grh)?;
        q.write_ascii_string(&c.nombre)?;
    }
    Ok(())
}

pub(crate) fn leer_boveda(r: &mut Reader) -> QResult<Vec<EnBoveda>> {
    let mut v = Vec::new();
    for _ in 0..r.byte()? {
        v.push(EnBoveda { lugar: r.byte()?, obj: r.integer()?, cantidad: r.long()?, grh: r.long()?, nombre: r.string()? });
    }
    Ok(v)
}

pub(crate) fn escribir_registro(q: &mut ByteQueue, l: &[Renglon]) -> QResult<()> {
    let n = cuantos(q, l.len())?;
    for x in &l[..n] {
        q.write_long(x.hace_min)?;
        q.write_byte(x.que)?;
        q.write_ascii_string(&x.quien)?;
        q.write_ascii_string(&x.detalle)?;
        q.write_long(x.cantidad)?;
    }
    Ok(())
}

pub(crate) fn leer_registro(r: &mut Reader) -> QResult<Vec<Renglon>> {
    let mut v = Vec::new();
    for _ in 0..r.byte()? {
        v.push(Renglon { hace_min: r.long()?, que: r.byte()?, quien: r.string()?, detalle: r.string()?, cantidad: r.long()? });
    }
    Ok(v)
}
