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
//!   En una skin, `dato` es el número de un color de [`tinte`] o `TODOS` (D-639): la skin con eso, o sólo eso si ya es suya.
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
    /// D-626: 30 días de Premium.
    pub const PREMIUM: u8 = 14;
    /// D-633: se ven sobre cualquier montura o barca.
    pub const MONTURA: u8 = 15;
    pub const BARCA: u8 = 16;
    /// D-656: horas de caza con más experiencia, para un personaje.
    pub const MANUAL: u8 = 17;
}

/// D-626: de quién es cada cara.
pub mod nivel_cara {
    /// Las del juego de siempre.
    pub const LIBRE: u8 = 1;
    /// Las de cada clase: con Premium, o sueltas.
    pub const PREMIUM: u8 = 2;
    /// Las que más se destacan: sólo en la tienda.
    pub const TIENDA: u8 = 3;
}

/// D-586: qué clase de pieza es cada una, por cómo se llama. Un aspecto sólo tapa las de su clase, así
/// los demás siguen viendo si alguien lleva una espada o un báculo, metal o tela.
pub mod clase {
    use super::tipo;

    /// Cómo se escriben en `Tienda.dat` (`TipoArma` las de arma, `Clase` las otras) y cómo se leen, de 1
    /// en adelante. 0: cualquiera.
    const ARMA: [(&str, &str); 7] = [
        ("Espada", "espadas"),
        ("Hacha", "hachas"),
        ("Maza", "mazas"),
        ("Lanza", "lanzas"),
        ("Daga", "dagas"),
        ("Baculo", "báculos"),
        ("Arco", "arcos"),
    ];
    const CUERPO: [(&str, &str); 2] = [("Metal", "armaduras y cotas"), ("Tela", "túnicas y ropa")];
    const CABEZA: [(&str, &str); 2] = [("Metal", "cascos y yelmos"), ("Tela", "gorros y capuchas")];
    /// En el orden de [`super::nivel_cara`].
    const CARA: [(&str, &str); 3] = [("Libre", "de siempre"), ("Premium", "de Premium"), ("Tienda", "de la tienda")];

    fn todas(t: u8) -> &'static [(&'static str, &'static str)] {
        match t {
            tipo::ARMA => &ARMA,
            tipo::ARMADURA => &CUERPO,
            tipo::CASCO => &CABEZA,
            tipo::CABEZA => &CARA,
            _ => &[],
        }
    }

    /// La clase que se escribe así. 0 si no existe.
    pub fn leer(t: u8, s: &str) -> u8 {
        todas(t).iter().position(|c| c.0.eq_ignore_ascii_case(s)).map_or(0, |i| i as u8 + 1)
    }

    /// "espadas", "túnicas y ropa"... Vacío: cualquiera.
    pub fn nombre(t: u8, c: u8) -> &'static str {
        todas(t).get((c as usize).wrapping_sub(1)).map_or("", |c| c.1)
    }

    /// La clase del objeto `nombre`, que es de tipo `t`. 0: ningún aspecto lo tapa (herramientas, armas
    /// arrojadizas, nudillos).
    pub fn de(t: u8, nombre: &str) -> u8 {
        let n = nombre.to_lowercase();
        let empieza = |v: &[&str]| v.iter().any(|p| n.starts_with(p));
        match t {
            tipo::ARMA if n.contains("arrojadiz") => 0,
            tipo::ARMA if empieza(&["shuriken", "jabalina", "arpón", "hacha de leñador", "martillo de herrero"]) => 0,
            tipo::ARMA => {
                const COMIENZOS: [&[&str]; 7] = [
                    &["espada", "cimitarra", "alfanje", "katana", "kodachi", "sable", "sica", "spatha", "mandoble", "harbinger"],
                    &["hacha", "gran hacha", "alabarda"],
                    &["maza", "martillo"],
                    &["lanza", "horquilla"],
                    &["daga", "puñal", "kris", "estilete"],
                    &["báculo", "cayado", "vara"],
                    &["arco", "ballesta"],
                ];
                COMIENZOS.iter().position(|c| empieza(c)).map_or(0, |i| i as u8 + 1)
            }
            // Las de nigromante se llaman armaduras, pero son túnicas.
            tipo::ARMADURA if empieza(&["armadura", "cota", "coraza"]) && !n.contains("nigromante") => 1,
            tipo::CASCO if empieza(&["casco", "yelmo", "celada", "capacete", "almete", "bacinete"]) => 1,
            tipo::ARMADURA | tipo::CASCO => 2,
            _ => 0,
        }
    }

    /// Si un aspecto de tipo `t` y clase `c` tapa al objeto `nombre`.
    pub fn tapa(t: u8, c: u8, nombre: &str) -> bool {
        let suya = de(t, nombre);
        matches!(t, tipo::ESCUDO | tipo::MONTURA | tipo::BARCA) || if t == tipo::ARMA { c != 0 && c == suya } else { c == 0 || c == suya }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn cada_pieza_en_su_clase() {
            for (t, n, c) in [
                (tipo::ARMA, "Espada de Plata", "Espada"),
                (tipo::ARMA, "Gran Hacha", "Hacha"),
                (tipo::ARMA, "Báculo Engarzado", "Baculo"),
                (tipo::ARMA, "Ballesta Pesada", "Arco"),
                (tipo::ARMADURA, "Cota de Mallas", "Metal"),
                (tipo::ARMADURA, "Armadura de Nigromante Imperial", "Tela"),
                (tipo::ARMADURA, "Túnica de Mago", "Tela"),
                (tipo::CASCO, "Yelmo", "Metal"),
                (tipo::CASCO, "Corona de Flores", "Tela"),
            ] {
                assert_eq!(de(t, n), leer(t, c), "{n}");
                assert!(leer(t, c) > 0 && tapa(t, leer(t, c), n), "{n}");
            }
            for n in ["Daga arrojadiza", "Hacha de Leñador", "Martillo de Herrero", "Nudillos de Hierro", "Red de Pesca"] {
                assert!((0..=7).all(|c| !tapa(tipo::ARMA, c, n)), "{n}");
            }
            assert!(!tapa(tipo::ARMADURA, 1, "Túnica de Mago") && tapa(tipo::ARMADURA, 0, "Túnica de Mago"));
            assert_eq!((nombre(tipo::ARMA, 1), nombre(tipo::CASCO, 2), nombre(tipo::ESCUDO, 1)), ("espadas", "gorros y capuchas", ""));
        }
    }
}

/// D-609: el color de un aspecto. En [`Aspecto`] va sumado a su número, así el que lo ve sabe de qué color dibujarlo.
pub mod tinte {
    /// Los colores en el orden de `ao_recursos::tinte::COLORES`, después del 0.
    pub const NOMBRES: [&str; 8] = ["Original", "Rojo", "Dorado", "Verde", "Azul", "Violeta", "Blanco", "Negro"];
    /// Hasta acá llegan los números de cuerpos, armas, escudos y cascos.
    pub const SALTO: i16 = 4000;

    /// Un bit por color, sin el original, que viene con la skin (D-639).
    pub const TODOS: u8 = 0xFE;

    /// El número `n` de ese `color`. Hasta el 2 (nada) no se tiñen.
    pub fn con(n: i16, color: u8) -> i16 {
        if (3..SALTO).contains(&n) && (color as usize) < NOMBRES.len() { n + SALTO * color as i16 } else { n }
    }

    /// El número sin el color, y el color.
    pub fn partir(n: i16) -> (i16, u8) {
        if n < SALTO { (n, 0) } else { (n % SALTO, (n / SALTO) as u8) }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ida_y_vuelta() {
            for c in 0..NOMBRES.len() as u8 {
                for n in [3, 542, 1159, SALTO - 1] {
                    assert_eq!(partir(con(n, c)), (n, c));
                }
                assert_eq!((con(0, c), con(2, c), con(-1, c)), (0, 2, -1));
            }
            assert_eq!((con(60, 8), partir(-4), partir(0)), (60, (-4, 0), (0, 0)));
        }
    }
}

/// Lugares de una pestaña de bóveda, y pestañas que puede haber (la de siempre y dos compradas).
pub const LUGARES_PESTANIA: u8 = 40;
pub const PESTANIAS_BOVEDA: u8 = 3;
/// Listas de compras del Proveedor (D-585) con el producto comprado. Hasta D-585 el mismo producto daba
/// conjuntos de atajos, y por eso el tipo se llama `Atajos`.
pub const LISTAS_COMPRAS: u8 = 3;

/// Lo que se ve en lugar del equipo real (0: lo real).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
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

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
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
    /// Cómo se ve en la raza del que mira, y qué piezas tapa ([`clase`]).
    pub aspecto: Aspecto,
    pub clase: u8,
    /// D-596: cómo se llaman las únicas piezas que tapa (un arma y sus mejoras). Vacío: las de su clase.
    pub sobre: Vec<String>,
    pub incluye: Vec<i16>,
    pub estado: u8,
    pub motivo: String,
}

/// D-639: los colores de una skin o de un conjunto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Colores {
    pub producto: i16,
    /// Lo que sale uno solo (0: no se vende suelto).
    pub uno: i32,
    /// Lo que sale tenerlo con todos: la skin y sus colores, o los que faltan si ya es suya. 0: no hay nada para comprar.
    pub todos: i32,
    /// Los que ya son de la cuenta: un bit por color ([`tinte::TODOS`]).
    pub tiene: u8,
}

impl Colores {
    /// Si puede ponerse ese color. El original viene con la skin.
    pub fn es_suyo(&self, color: u8) -> bool {
        color == 0 || color < 8 && self.tiene & (1 << color) != 0
    }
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
    /// Los números sin el color, y el color de cada uno ([`tinte`]).
    pub fn partir(&self) -> (Self, [u8; 4]) {
        let [a, b, c, d] = [self.cuerpo, self.arma, self.escudo, self.casco].map(tinte::partir);
        (Self { cuerpo: a.0, arma: b.0, escudo: c.0, casco: d.0 }, [a.1, b.1, c.1, d.1])
    }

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
        // Más de 255: hay un aspecto por arma (D-596).
        let n = self.productos.len().min(i16::MAX as usize);
        q.write_integer(n as i16)?;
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
            q.write_byte(p.clase)?;
            let m = cuantos(q, p.sobre.len())?;
            for n in &p.sobre[..m] {
                q.write_ascii_string(n)?;
            }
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
        for _ in 0..r.integer()? {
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
                clase: r.byte()?,
                ..Default::default()
            };
            for _ in 0..r.byte()? {
                p.sobre.push(r.string()?);
            }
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

    /// Si el aspecto `p` tapa a la pieza que se llama `nombre`.
    pub fn tapa(p: &Producto, nombre: &str) -> bool {
        !nombre.is_empty() && if p.sobre.is_empty() { clase::tapa(p.tipo, p.clase, nombre) } else { p.sobre.iter().any(|n| n == nombre) }
    }

    /// Llegó sólo lo que cambió: lo demás sigue como en `antes`.
    pub fn completar(&mut self, antes: &mut Self) {
        for p in std::mem::replace(&mut self.productos, std::mem::take(&mut antes.productos)) {
            match self.productos.iter_mut().find(|x| x.id == p.id) {
                Some(x) => *x = p,
                None => self.productos.push(p),
            }
        }
    }

    pub fn producto(&self, id: i16) -> Option<&Producto> {
        self.productos.iter().find(|p| p.id == id)
    }
}

/// Cabezas (hombre, mujer) que puede elegir cada raza (`DameOpciones` de `frmCrearPersonaje`), sin la 121, la 314 y
/// la 315, que no tienen dibujo: el personaje quedaba sin cabeza (C-277).
pub const CABEZAS: [((i16, i16), (i16, i16)); 6] = [
    ((1, 30), (70, 80)),
    ((101, 120), (170, 189)),
    ((202, 212), (270, 278)),
    ((401, 409), (470, 481)),
    ((301, 313), (370, 373)),
    ((501, 514), (570, 573)),
];

/// Las de la raza `raza` (1 a 6) y el género `genero` (1 hombre, 2 mujer).
pub fn cabezas(raza: i32, genero: i32) -> std::ops::RangeInclusive<i16> {
    let r = CABEZAS[(raza - 1).clamp(0, 5) as usize];
    let (a, b) = if genero == 2 { r.1 } else { r.0 };
    a..=b
}

/// La primera de las cabezas propias de cada clase (hombre, mujer), por raza: 13 seguidas, en los
/// números que `cabezas.ind` tenía vacíos (C-277). Se dibujan con `tools/graficos_nuevos/caras.py`.
pub const CABEZAS_CLASE: [(i16, i16); 6] = [(41, 81), (131, 150), (221, 279), (421, 482), (321, 374), (521, 581)];

/// La cabeza propia de una clase (1 a 18). Los trabajadores (11 a 16) comparten una.
pub fn cabeza_de_clase(raza: i32, genero: i32, clase: i32) -> Option<i16> {
    let k = match clase {
        1..=10 => clase - 1,
        11..=16 => 12,
        17 | 18 => clase - 7,
        _ => return None,
    };
    let (h, m) = CABEZAS_CLASE[(raza - 1).clamp(0, 5) as usize];
    Some(if genero == 2 { m } else { h } + k as i16)
}

/// Las 13 nuevas de su raza y género: primero la de su clase (C-280).
pub fn cabezas_nuevas(raza: i32, genero: i32, clase: i32) -> Vec<i16> {
    let (h, m) = CABEZAS_CLASE[(raza - 1).clamp(0, 5) as usize];
    let a = if genero == 2 { m } else { h };
    let suya = cabeza_de_clase(raza, genero, clase);
    suya.into_iter().chain((a..a + 13).filter(|&c| Some(c) != suya)).collect()
}

/// De qué clase es una de las nuevas (1 a 18; de las que comparten los trabajadores, la primera).
pub fn clase_de_cabeza(cabeza: i16) -> Option<i32> {
    let k = CABEZAS_CLASE.iter().flat_map(|&(h, m)| [h, m]).map(|a| cabeza - a).find(|k| (0..13).contains(k))? as i32;
    Some(match k {
        0..=9 => k + 1,
        12 => 11,
        _ => k + 7,
    })
}

/// D-626: el nivel de una cara ([`nivel_cara`]). Las de la tienda son la del mago, la del asesino y la del nigromante.
pub fn nivel_de_cara(cabeza: i16) -> u8 {
    match clase_de_cabeza(cabeza) {
        None => nivel_cara::LIBRE,
        Some(2 | 4 | 18) => nivel_cara::TIENDA,
        Some(_) => nivel_cara::PREMIUM,
    }
}

/// La cara de un personaje nuevo: la que eligió si es de su raza y su género, o la primera de las suyas (como hace al entrar con
/// 121, 314 y 315, que las ofrece el `.exe` viejo y no son de nadie).
pub fn cara_de_nacimiento(raza: i32, genero: i32, clase: i32, elegida: i16) -> i16 {
    if cabezas_para(raza, genero, clase).contains(&elegida) {
        elegida
    } else {
        *cabezas(raza, genero).start()
    }
}

/// Las que existen para un personaje: las de siempre, las de Premium y las de la tienda.
pub fn cabezas_para(raza: i32, genero: i32, clase: i32) -> Vec<i16> {
    let mut v: Vec<i16> = cabezas(raza, genero).chain(cabezas_nuevas(raza, genero, clase)).collect();
    v.sort_by_key(|&c| nivel_de_cara(c)); // Sin cambiar el orden de las de cada nivel.
    v
}

#[cfg(test)]
mod caras {
    use super::*;

    #[test]
    fn nadie_nace_con_la_cara_de_otro() {
        assert_eq!(cara_de_nacimiento(1, 1, 3, 17), 17);
        // El fantasma, un número sin dibujo, la de otra raza y la del otro género.
        for c in [500, 0, -3, 101, 70, 121] {
            assert_eq!(cara_de_nacimiento(1, 1, 3, c), 1, "{c}");
        }
        for c in cabezas_para(2, 2, 2) {
            assert_eq!(cara_de_nacimiento(2, 2, 2, c), c);
        }
    }
}
