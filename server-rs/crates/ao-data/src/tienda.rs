//! `Dat/Tienda.dat` (D-550): lo que se vende por créditos. No existe en el VB6. Sin el archivo la
//! tienda queda vacía.
//!
//! ```ini
//! [INIT]
//! NumProductos=2
//!
//! [PRODUCTO1]
//! Nombre=Armadura del Alba
//! Tipo=Armadura          ; Armadura, Arma, Escudo, Casco, Conjunto, Cabeza, Genero, Nombre, Lugar,
//!                        ; Boveda, Atajos, Colgante, Foto (la cara propia, D-553), Montura o Barca (D-633), Manual (D-656)
//! Precio=500
//! Descripcion=...
//! Icono=32740            ; GrhIndex del dibujo en la lista
//! Destacado=1
//! Cuerpo=560             ; aspecto de armadura, montura o barca: el cuerpo de las razas altas...
//! CuerpoBajo=561         ; ...y el de enanos y gnomos (una barca es igual para todos)
//! Arma=70                ; aspecto de arma: la animación en la mano...
//! Objetos=2              ; ...y en qué armas se ve: los números de obj.dat (D-596)...
//! TipoArma=Espada        ; ...o a todas las de un tipo (Espada, Hacha, Maza, Lanza, Daga, Baculo, Arco)
//! Clase=Metal            ; aspecto de armadura o de casco: si tapa los de Metal o los de Tela (sin esto, los dos)
//! Escudo=40
//! Casco=60
//! Incluye=1,2,3          ; conjunto: los productos que trae
//! Efecto=Vida            ; colgante: Vida o Mana (del daño que se hace), Oro o Botin (al matar)...
//! Cuanto=3               ; ...y cuánto, en %. En un manual, la experiencia que suma (hasta 25)...
//! Horas=10               ; ...y cuántas horas de caza dura
//! Desde=2027-01-15       ; sólo se vende entre esas fechas
//! Hasta=2027-02-15
//! PrecioOferta=400       ; más barato hasta OfertaHasta
//! OfertaHasta=2027-01-31
//! ```
//!
//! El número de `[PRODUCTOn]` es el que queda en cada compra: no se reutiliza ni se cambia. Para
//! dejar de vender algo se pone `Hasta` con una fecha pasada: los que lo tienen lo siguen usando.

use crate::objs::ObjData;
use crate::DataPaths;
use ao_protocol::tienda::clase;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

/// Qué se vende. Los números son los de `ao_protocol::tienda::tipo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Tipo {
    #[default]
    Armadura = 1,
    Arma = 2,
    Escudo = 3,
    Casco = 4,
    Conjunto = 5,
    Cabeza = 6,
    Genero = 7,
    Nombre = 8,
    Lugar = 9,
    Boveda = 10,
    Atajos = 11,
    Colgante = 12,
    /// D-553: la cara propia, hecha con una foto. La pone el staff.
    Foto = 13,
    /// D-626: [`Tipo::DIAS_PREMIUM`] días de Premium para la cuenta.
    Premium = 14,
    /// D-633: se ve montado, sobre cualquier montura, o navegando, sobre cualquier barca.
    Montura = 15,
    Barca = 16,
    /// D-656: más experiencia de las criaturas, por unas horas de caza, para un personaje.
    Manual = 17,
}

impl Tipo {
    pub const DIAS_PREMIUM: i64 = 30;

    pub const TODOS: [(Tipo, &'static str); 17] = [
        (Tipo::Armadura, "Armadura"),
        (Tipo::Arma, "Arma"),
        (Tipo::Escudo, "Escudo"),
        (Tipo::Casco, "Casco"),
        (Tipo::Conjunto, "Conjunto"),
        (Tipo::Cabeza, "Cabeza"),
        (Tipo::Genero, "Genero"),
        (Tipo::Nombre, "Nombre"),
        (Tipo::Lugar, "Lugar"),
        (Tipo::Boveda, "Boveda"),
        (Tipo::Atajos, "Atajos"),
        (Tipo::Colgante, "Colgante"),
        (Tipo::Foto, "Foto"),
        (Tipo::Premium, "Premium"),
        (Tipo::Montura, "Montura"),
        (Tipo::Barca, "Barca"),
        (Tipo::Manual, "Manual"),
    ];

    /// Cómo se escribe en `Tienda.dat` y en el libro de créditos.
    pub fn texto(self) -> &'static str {
        Self::TODOS.iter().find(|t| t.0 == self).map_or("", |t| t.1)
    }

    /// Una pieza que se ve puesta (no un conjunto).
    pub fn es_aspecto(self) -> bool {
        matches!(self, Tipo::Armadura | Tipo::Arma | Tipo::Escudo | Tipo::Casco | Tipo::Montura | Tipo::Barca)
    }

    /// Queda en la cuenta y cada personaje se lo pone o se lo saca.
    pub fn se_pone(self) -> bool {
        self.es_aspecto() || self == Tipo::Colgante
    }

    /// Se aplica al comprarlo y se puede volver a comprar cuantas veces se quiera.
    pub fn es_cambio(self) -> bool {
        matches!(self, Tipo::Cabeza | Tipo::Genero | Tipo::Nombre)
    }
}

/// Lo que hace un colgante (D-551). Ninguno actúa contra otros jugadores.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum Efecto {
    #[default]
    Ninguno = 0,
    /// Devuelve en vida (o en maná) una parte del daño hecho a las criaturas.
    Vida = 1,
    Mana = 2,
    /// Más oro, y más chance de cada objeto, de las criaturas que mata.
    Oro = 3,
    Botin = 4,
}

impl Efecto {
    pub const TODOS: [(Efecto, &'static str); 4] =
        [(Efecto::Vida, "Vida"), (Efecto::Mana, "Mana"), (Efecto::Oro, "Oro"), (Efecto::Botin, "Botin")];
}

/// Clase de arma, para que un aspecto no haga pasar un arco por espada. Los números son los de
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Producto {
    pub id: i16,
    pub nombre: String,
    pub tipo: Tipo,
    pub precio: i32,
    pub descripcion: String,
    pub icono: i32,
    pub destacado: bool,
    /// Cuerpo de las razas altas y de las bajas.
    pub cuerpo: [i16; 2],
    pub arma: i16,
    /// Qué piezas tapa (`ao_protocol::tienda::clase`).
    pub clase: u8,
    /// D-596: los únicos objetos que tapa. Vacío: los de su clase.
    pub objetos: Vec<i16>,
    pub escudo: i16,
    pub casco: i16,
    pub incluye: Vec<i16>,
    pub efecto: Efecto,
    /// En %.
    pub cuanto: i32,
    pub horas: i32,
    /// Días desde 1970 (el último cuenta entero).
    pub desde: Option<i64>,
    pub hasta: Option<i64>,
    pub precio_oferta: i32,
    pub oferta_hasta: Option<i64>,
}

impl Producto {
    /// Si este aspecto tapa al objeto `oi`: sólo a los que dice o a los de su clase (D-586, D-596), y al arma sólo si
    /// se ve en la mano.
    pub fn tapa(&self, oi: i16, o: &ObjData) -> bool {
        use crate::consts::obj_type::OT_WEAPON;
        let en_la_mano = o.obj_type == OT_WEAPON && o.weapon_anim > 0 && o.weapon_anim != 2 && o.herramienta == 0;
        let suyo = if self.objetos.is_empty() { clase::tapa(self.tipo as u8, self.clase, &o.name) } else { self.objetos.contains(&oi) };
        (self.tipo != Tipo::Arma || en_la_mano) && suyo
    }

    /// Si no se puede llevar puesto junto con `o`: van en el mismo lugar y taparían la misma pieza. Uno para un arma
    /// en particular y otro para todas las de un tipo sí se pueden: se ve el de esa arma.
    pub fn choca(&self, o: &Producto) -> bool {
        self.tipo == o.tipo
            && match (self.objetos.is_empty(), o.objetos.is_empty()) {
                (true, true) => self.clase == o.clase || self.clase == 0 || o.clase == 0,
                (false, false) => self.objetos.iter().any(|x| o.objetos.contains(x)),
                _ => false,
            }
    }

    pub fn se_vende(&self, dia: i64) -> bool {
        self.desde.map_or(true, |d| dia >= d) && self.hasta.map_or(true, |h| dia <= h)
    }

    pub fn en_oferta(&self, dia: i64) -> bool {
        self.precio_oferta > 0 && self.precio_oferta < self.precio && self.oferta_hasta.is_some_and(|h| dia <= h)
    }

    pub fn precio_hoy(&self, dia: i64) -> i32 {
        if self.en_oferta(dia) { self.precio_oferta } else { self.precio }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Tienda {
    pub productos: Vec<Producto>,
    /// D-639: lo que sale un color de una skin que ya se tiene y lo que salen todos, en % de su precio (`PorcentajeColor` y
    /// `PorcentajeColores` de `[INIT]`).
    pub por_color: i32,
    pub por_colores: i32,
    pub problemas: Vec<String>,
}

impl Tienda {
    pub fn producto(&self, id: i16) -> Option<&Producto> {
        self.productos.iter().find(|p| p.id == id)
    }

    /// Un color suelto de `p`, y todos juntos: de a 5 créditos.
    pub fn precio_color(&self, p: &Producto) -> i32 {
        de_a_5(p.precio, self.por_color)
    }

    pub fn precio_colores(&self, p: &Producto) -> i32 {
        de_a_5(p.precio, self.por_colores)
    }

    /// Las piezas que da comprar `id`: las del conjunto, o él mismo.
    pub fn piezas(&self, id: i16) -> Vec<i16> {
        match self.producto(id) {
            Some(p) if p.tipo == Tipo::Conjunto => p.incluye.clone(),
            Some(p) => vec![p.id],
            None => Vec::new(),
        }
    }
}

fn de_a_5(precio: i32, por: i32) -> i32 {
    ((precio as i64 * por as i64 + 250) / 500 * 5) as i32
}

/// Días desde 1970 de `AAAA-MM-DD`.
pub fn dia_de(s: &str) -> Option<i64> {
    let mut p = s.trim().splitn(3, '-').map(|x| x.trim().parse::<i64>());
    let (y, m, d) = (p.next()?.ok()?, p.next()?.ok()?, p.next()?.ok()?);
    if !(1970..=9999).contains(&y) || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant, days_from_civil.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

pub fn load_tienda(paths: &DataPaths) -> Tienda {
    let p = paths.data("Dat/Tienda.dat");
    if p.exists() { load_tienda_from(&ProfileFile::load(&p)) } else { Tienda::default() }
}

/// Como [`load_tienda`], de un archivo ya abierto. Lo que está mal escrito queda en `problemas` y
/// ese producto no se vende.
pub fn load_tienda_from(f: &ProfileFile) -> Tienda {
    let por = |k: &str, defecto: i32| if f.get("INIT", k).trim().is_empty() { defecto } else { val(&f.get("INIT", k)).clamp(1.0, 1000.0) as i32 };
    let mut t = Tienda { por_color: por("PorcentajeColor", 25), por_colores: por("PorcentajeColores", 75), ..Default::default() };
    let n = val(&f.get("INIT", "NumProductos")).clamp(0.0, 2000.0) as i16;
    for id in 1..=n {
        let sec = format!("PRODUCTO{id}");
        let texto = |k: &str| f.get(&sec, k).split(';').next().unwrap_or("").trim().to_string();
        let num = |k: &str, tope: i32| val(&texto(k)).clamp(0.0, tope as f64) as i32;
        let corto = |k: &str| num(k, i16::MAX as i32) as i16;
        let lista = |k: &str| texto(k).split(',').map(|x| val(x) as i16).filter(|&x| x > 0).collect::<Vec<i16>>();
        let nombre = texto("Nombre");
        if nombre.is_empty() {
            continue; // Un número dado de baja.
        }
        let mut mal = |m: &str| t.problemas.push(format!("[{sec}] {nombre}: {m}"));
        let Some(tipo) = Tipo::TODOS.iter().find(|x| x.1.eq_ignore_ascii_case(&texto("Tipo"))).map(|x| x.0) else {
            mal("no se entiende Tipo");
            continue;
        };
        let mut fecha = |k: &str| {
            let v = texto(k);
            let d = dia_de(&v);
            if d.is_none() && !v.is_empty() {
                mal(&format!("{k} va como AAAA-MM-DD"));
            }
            d
        };
        let (desde, hasta, oferta_hasta) = (fecha("Desde"), fecha("Hasta"), fecha("OfertaHasta"));
        let p = Producto {
            id,
            nombre: nombre.clone(),
            tipo,
            precio: num("Precio", 1_000_000),
            descripcion: texto("Descripcion"),
            icono: num("Icono", i32::MAX),
            destacado: num("Destacado", 1) == 1,
            cuerpo: [corto("Cuerpo"), corto("CuerpoBajo")],
            arma: corto("Arma"),
            clase: clase::leer(tipo as u8, &texto(if tipo == Tipo::Arma { "TipoArma" } else { "Clase" })),
            escudo: corto("Escudo"),
            casco: corto("Casco"),
            objetos: lista("Objetos"),
            incluye: lista("Incluye"),
            efecto: Efecto::TODOS
                .iter()
                .find(|x| x.1.eq_ignore_ascii_case(&texto("Efecto")))
                .map_or(Efecto::Ninguno, |x| x.0),
            cuanto: num("Cuanto", 100),
            horas: num("Horas", 100),
            desde,
            hasta,
            precio_oferta: num("PrecioOferta", 1_000_000),
            oferta_hasta,
        };
        let falta = match tipo {
            _ if p.precio <= 0 => Some("falta Precio"),
            Tipo::Armadura | Tipo::Montura if p.cuerpo.contains(&0) => Some("faltan Cuerpo y CuerpoBajo"),
            Tipo::Barca if p.cuerpo[0] == 0 => Some("falta Cuerpo"),
            Tipo::Arma if p.arma == 0 || (p.clase == 0 && p.objetos.is_empty()) => Some("faltan Arma y Objetos (o TipoArma)"),
            _ if p.clase == 0 && !texto("Clase").is_empty() => Some("Clase va como Metal o Tela en una armadura o un casco, y como Libre, Premium o Tienda en una cabeza"),
            Tipo::Escudo if p.escudo == 0 => Some("falta Escudo"),
            Tipo::Casco if p.casco == 0 => Some("falta Casco"),
            Tipo::Conjunto if p.incluye.is_empty() => Some("falta Incluye"),
            Tipo::Colgante if p.efecto == Efecto::Ninguno || p.cuanto == 0 => Some("faltan Efecto y Cuanto"),
            Tipo::Manual if !(1..=25).contains(&p.cuanto) || p.horas == 0 => Some("faltan Horas y Cuanto, que va de 1 a 25"),
            _ => None,
        };
        match falta {
            Some(m) => mal(m),
            None => t.productos.push(p),
        }
    }
    let aspectos: Vec<i16> = t.productos.iter().filter(|p| p.tipo.es_aspecto()).map(|p| p.id).collect();
    let rotos: Vec<(i16, String)> = t
        .productos
        .iter()
        .filter(|p| p.incluye.iter().any(|i| !aspectos.contains(i)))
        .map(|p| (p.id, format!("[PRODUCTO{}] {}: Incluye algo que no es un aspecto", p.id, p.nombre)))
        .collect();
    t.productos.retain(|p| rotos.iter().all(|r| r.0 != p.id));
    t.problemas.extend(rotos.into_iter().map(|r| r.1));
    t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn leer(s: &str) -> Tienda {
        load_tienda_from(&ProfileFile::parse(&s.replace('\n', "\r\n")))
    }

    #[test]
    fn los_colores_van_aparte() {
        let p = |precio| Producto { precio, ..Default::default() };
        let t = leer("[INIT]\nNumProductos=0\n");
        assert_eq!([200, 300, 400, 500, 700].map(|n| (t.precio_color(&p(n)), t.precio_colores(&p(n)))), [(50, 150), (75, 225), (100, 300), (125, 375), (175, 525)]);
        let t = leer("[INIT]\nNumProductos=0\nPorcentajeColor=10\nPorcentajeColores=50\n");
        assert_eq!((t.precio_color(&p(400)), t.precio_colores(&p(400))), (40, 200));
    }

    #[test]
    fn fechas() {
        assert_eq!(dia_de("1970-01-01"), Some(0));
        assert_eq!(dia_de("2000-03-01"), Some(11_017));
        assert_eq!(dia_de("2026-12-27"), Some(20_814));
        assert_eq!((dia_de(""), dia_de("27/12/2026"), dia_de("2026-13-01")), (None, None, None));
    }

    #[test]
    fn productos_ofertas_y_fechas() {
        let t = leer(
            "[INIT]\nNumProductos=5\n[PRODUCTO1]\nNombre=Placas\nTipo=armadura\nPrecio=500\nCuerpo=560\nCuerpoBajo=561\n\
             PrecioOferta=400\nOfertaHasta=2027-01-10\n[PRODUCTO2]\nNombre=Arco\nTipo=Arma\nPrecio=200\nArma=70\nTipoArma=Arco\n\
             [PRODUCTO4]\nNombre=Todo\nTipo=Conjunto\nPrecio=600\nIncluye=1, 2\nDesde=2027-01-01\nHasta=2027-01-31\n\
             [PRODUCTO5]\nNombre=Bóveda\nTipo=Boveda\nPrecio=400 ; por pestaña\n",
        );
        assert!(t.problemas.is_empty(), "{:?}", t.problemas);
        assert_eq!(t.productos.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 4, 5]);
        let (p, hoy) = (t.producto(1).unwrap(), |s| dia_de(s).unwrap());
        assert_eq!((p.precio_hoy(hoy("2027-01-10")), p.precio_hoy(hoy("2027-01-11"))), (400, 500));
        let c = t.producto(4).unwrap();
        assert!(!c.se_vende(hoy("2026-12-31")) && c.se_vende(hoy("2027-01-31")) && !c.se_vende(hoy("2027-02-01")));
        assert_eq!((t.piezas(4), t.piezas(2), t.piezas(3)), (vec![1, 2], vec![2], vec![]));
        assert_eq!(t.producto(5).unwrap().precio, 400);
    }

    #[test]
    fn lo_mal_escrito_no_se_vende() {
        let t = leer(
            "[INIT]\nNumProductos=5\n[PRODUCTO1]\nNombre=A\nTipo=nada\nPrecio=1\n[PRODUCTO2]\nNombre=B\nTipo=Arma\nPrecio=1\nArma=7\n\
             [PRODUCTO3]\nNombre=C\nTipo=Boveda\n[PRODUCTO4]\nNombre=D\nTipo=Conjunto\nPrecio=9\nIncluye=2\n\
             [PRODUCTO5]\nNombre=E\nTipo=Lugar\nPrecio=9\nHasta=mañana\n",
        );
        assert_eq!(t.productos.iter().map(|p| p.id).collect::<Vec<_>>(), [5]);
        assert_eq!(t.problemas.len(), 5, "{:?}", t.problemas);
    }

    /// D-596: un aspecto por arma.
    #[test]
    fn un_aspecto_para_un_arma() {
        let t = leer(
            "[INIT]\nNumProductos=4\n[PRODUCTO1]\nNombre=A\nTipo=Arma\nPrecio=1\nArma=70\nObjetos=744, 747\n[PRODUCTO2]\nNombre=B\nTipo=Arma\n\
             Precio=1\nArma=71\nObjetos=747\n[PRODUCTO3]\nNombre=C\nTipo=Arma\nPrecio=1\nArma=72\nObjetos=2\n[PRODUCTO4]\nNombre=D\n\
             Tipo=Arma\nPrecio=1\nArma=73\nTipoArma=Espada\n",
        );
        assert!(t.problemas.is_empty(), "{:?}", t.problemas);
        let espada = ObjData { obj_type: crate::consts::obj_type::OT_WEAPON, weapon_anim: 4, name: "Espada de Lazurt".into(), ..Default::default() };
        let tapan = |oi: i16| t.productos.iter().filter(|p| p.tapa(oi, &espada)).map(|p| p.id).collect::<Vec<_>>();
        assert_eq!((tapan(744), tapan(747), tapan(2), tapan(3)), (vec![1, 4], vec![1, 2, 4], vec![3, 4], vec![4]));
        let p = |i| t.producto(i).unwrap();
        assert!(p(1).choca(p(2)) && p(4).choca(p(4)) && !p(1).choca(p(3)) && !p(1).choca(p(4)) && !p(4).choca(p(1)));
    }
}
