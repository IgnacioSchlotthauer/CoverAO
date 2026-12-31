//! C-248: la ventana de la Tienda Legión (D-550), que vende por créditos cómo se ve el personaje y
//! algunas comodidades. Se abre desde el menú, con `/TIENDA` o con el vendedor.
//!
//! A la izquierda lo que se vende; a la derecha el probador: el personaje con lo elegido puesto, que
//! gira y camina. *Aspectos* abre con los que sirven para lo que el personaje lleva puesto (C-275): cada
//! uno tapa sólo las piezas de su clase. Los colores se prueban ahí mismo (C-293) y se compran aparte, de a uno o todos
//! juntos (C-303). *Cofre* es el Cofre de la Legión (`cofre.rs`). *Mis cosas* tiene los aspectos propios, para ponérselos y sacárselos, y las compras.
//!
//! El precio, el saldo y qué se puede comprar los decide el servidor (`ao-game/src/premium.rs`). Cada
//! compra lleva un número al azar que se repite si hubo que reintentar, así no se cobra dos veces.

use ao_protocol::tienda::{cabezas, cabezas_para, clase, estado, nivel_cara, nivel_de_cara, tinte, tipo, Aspecto, Colores, Compra, Mio, Producto, Tienda, LUGARES_PESTANIA};
use macroquad::prelude::*;
use std::collections::HashMap;

use crate::app::{App, Item, Vid, MAX_BANCO};
use crate::datos_juego::miles;
use crate::mundo::{self, Vista, CABEZA_FANTASMA, ESTE, NORTE, OESTE, SUR};
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};

pub(crate) const BIEN: Color = Color::new(0.45, 0.85, 0.45, 1.0);
pub(crate) const MAL: Color = Color::new(1.0, 0.42, 0.36, 1.0);
/// Personajes de una cuenta sin lugares comprados.
const PERSONAJES: u8 = 10;
const LARGO_NOMBRE: usize = 20;
/// Alto de un renglón de productos.
const FILA: f32 = 44.0;

/// Lo que la cuenta tiene de más ([`ao_protocol::PaqueteExtra::Beneficios`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beneficios {
    /// Personajes que entran en la cuenta (0: sin tope).
    pub personajes: u8,
    /// Lugares de la bóveda.
    pub boveda: u8,
    /// Conjuntos de atajos.
    pub atajos: u8,
}

impl Default for Beneficios {
    fn default() -> Self {
        Self { personajes: PERSONAJES, boveda: MAX_BANCO as u8, atajos: 1 }
    }
}

/// [`ao_protocol::PaqueteExtra::Premium`]: las horas que le quedan a la cuenta y lo que cuesta suelta cada cara
/// (0: no se vende, la usa cualquiera).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Caras {
    pub horas: i32,
    pub premium: i32,
    pub tienda: i32,
}

impl Caras {
    /// "de Premium" o "de la tienda". `None`: una de siempre, o no se vende.
    pub fn de_quien(&self, cabeza: i16) -> Option<&'static str> {
        let nivel = nivel_de_cara(cabeza);
        let precio = match nivel {
            nivel_cara::PREMIUM => self.premium,
            nivel_cara::TIENDA => self.tienda,
            _ => 0,
        };
        (precio > 0).then(|| clase::nombre(tipo::CABEZA, nivel))
    }

    /// Qué hace falta para crear un personaje con esa cara. `None`: ya puede.
    pub fn falta(&self, cabeza: i16) -> Option<String> {
        self.de_quien(cabeza)?;
        match nivel_de_cara(cabeza) {
            nivel_cara::PREMIUM if self.horas > 0 => None,
            nivel_cara::PREMIUM => Some(format!("Esta cara viene con Premium. También se compra suelta en la Tienda Legión, desde el juego: {} créditos.", miles(self.premium as i64))),
            _ => Some(format!("Esta cara se compra en la Tienda Legión, desde el juego: {} créditos.", miles(self.tienda as i64))),
        }
    }
}

impl Beneficios {
    pub fn pestanias(&self) -> usize {
        (self.boveda / LUGARES_PESTANIA).max(1) as usize
    }
}

/// Una compra que se mandó. Si se corta la conexión queda guardada: la misma compra vuelve a salir con
/// el mismo número y el servidor no la cobra de nuevo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompraPendiente {
    producto: i16,
    dato: String,
    pedido: String,
    /// Se espera la respuesta en esta conexión.
    en_camino: bool,
}

impl CompraPendiente {
    /// La que hay que mandar: la que quedó sin respuesta si es la misma, o una nueva.
    fn para(antes: Option<&Self>, producto: i16, dato: &str) -> Self {
        let pedido = match antes {
            Some(p) if p.producto == producto && p.dato == dato => p.pedido.clone(),
            _ => pedido_nuevo(),
        };
        Self { producto, dato: dato.into(), pedido, en_camino: true }
    }

    pub fn se_corto(&mut self) {
        self.en_camino = false;
    }
}

pub(crate) fn pedido_nuevo() -> String {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64);
    format!("{t:x}{:08x}", macroquad::rand::rand())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Solapa {
    #[default]
    Destacados,
    Aspectos,
    /// Colgantes y manuales de experiencia.
    Mejoras,
    /// Sólo si el servidor mandó uno.
    Cofre,
    Cara,
    Comodidad,
    Mias,
}

const SOLAPAS: [(Solapa, &str); 7] = [
    (Solapa::Destacados, "Destacados"),
    (Solapa::Aspectos, "Aspectos"),
    (Solapa::Mejoras, "Mejoras"),
    (Solapa::Cofre, "Cofre"),
    (Solapa::Cara, "Tu cara"),
    (Solapa::Comodidad, "Comodidad"),
    (Solapa::Mias, "Mis cosas"),
];

fn va_en(p: &Producto, s: Solapa) -> bool {
    match s {
        Solapa::Destacados => p.estado != estado::YA_LO_TIENE && (p.destacado || p.antes > 0 || p.dias >= 0),
        Solapa::Aspectos => es_aspecto(p.tipo),
        Solapa::Mejoras => matches!(p.tipo, tipo::COLGANTE | tipo::MANUAL),
        Solapa::Cara => matches!(p.tipo, tipo::CABEZA | tipo::GENERO | tipo::NOMBRE | tipo::FOTO),
        Solapa::Comodidad => matches!(p.tipo, tipo::LUGAR | tipo::BOVEDA | tipo::ATAJOS | tipo::PREMIUM),
        Solapa::Cofre | Solapa::Mias => false,
    }
}

/// `a` del `color` elegido.
fn tenido(a: &Aspecto, color: u8) -> Aspecto {
    let c = |n| tinte::con(n, color);
    Aspecto { cuerpo: c(a.cuerpo), arma: c(a.arma), escudo: c(a.escudo), casco: c(a.casco) }
}

/// `v` con el aspecto `p` de ese `color`. El que navega no lleva cabeza.
fn probar(v: Vista, p: &Producto, color: u8) -> Vista {
    let v = v.con(&tenido(&p.aspecto, color));
    if p.tipo == tipo::BARCA { Vista { cabeza: 0, cara: 0, ..v } } else { v }
}

fn es_aspecto(t: u8) -> bool {
    matches!(t, tipo::ARMADURA..=tipo::CONJUNTO | tipo::MONTURA | tipo::BARCA)
}

/// Las solapas que tienen algo.
fn solapas(t: &Tienda, con_cofre: bool) -> Vec<(Solapa, &'static str)> {
    let hay = |s| match s {
        Solapa::Mias => true,
        Solapa::Cofre => con_cofre,
        _ => t.productos.iter().any(|p| va_en(p, s)),
    };
    SOLAPAS.into_iter().filter(|s| hay(s.0)).collect()
}

/// Los filtros de *Aspectos*: el tipo (0: lo que sirve para lo puesto).
const FILTROS: [(u8, &str); 7] = [
    (0, "Para mí"),
    (tipo::ARMA, "Armas"),
    (tipo::ARMADURA, "Ropa"),
    (tipo::CASCO, "Cascos"),
    (tipo::ESCUDO, "Escudos"),
    (tipo::MONTURA, "Viaje"),
    (tipo::CONJUNTO, "Sets"),
];

/// En cuál de los [`FILTROS`] va un tipo: las barcas, con las monturas.
fn filtro_de(t: u8) -> u8 {
    if t == tipo::BARCA { tipo::MONTURA } else { t }
}

/// Cómo se llaman el arma, la ropa, el casco, el escudo, la barca y la montura puestos, en el orden de las ranuras de equipo.
type Puesto = [String; 6];

/// El nombre de lo puesto que cambiaría un aspecto de tipo `t`.
fn lo_puesto(t: u8, puesto: &Puesto) -> &str {
    match t {
        tipo::ARMA => &puesto[0],
        tipo::ARMADURA => &puesto[1],
        tipo::CASCO => &puesto[2],
        tipo::ESCUDO => &puesto[3],
        tipo::BARCA => &puesto[4],
        tipo::MONTURA => &puesto[5],
        _ => "",
    }
}

/// Si el aspecto `p` se ve con lo que hay puesto. Un conjunto, si se ve entero.
fn se_ve(d: &Tienda, p: &Producto, puesto: &Puesto) -> bool {
    if p.tipo == tipo::CONJUNTO {
        return !p.incluye.is_empty() && p.incluye.iter().all(|&i| d.producto(i).is_some_and(|x| x.tipo != tipo::CONJUNTO && se_ve(d, x, puesto)));
    }
    Tienda::tapa(p, lo_puesto(p.tipo, puesto))
}

/// Sobre qué se ve el aspecto y qué pasa con lo que lleva puesto ahora.
fn sobre_que(d: &Tienda, p: &Producto, puesto: &Puesto) -> String {
    if p.tipo == tipo::CONJUNTO {
        return "Cada pieza se pone por separado y se ve sólo sobre las de su clase.".into();
    }
    match p.tipo {
        tipo::MONTURA => return "Se ve mientras vas montado, sobre cualquier montura.".into(),
        tipo::BARCA => return "Se ve mientras navegás, sobre cualquier barca.".into(),
        _ => {}
    }
    let (que, n) = (clase::nombre(p.tipo, p.clase), lo_puesto(p.tipo, puesto));
    let suyo = de_que_objeto(p);
    let que = match p.tipo {
        _ if !suyo.is_empty() => &suyo,
        _ if !que.is_empty() => que,
        tipo::ESCUDO => "escudos",
        tipo::ARMADURA => "armaduras y ropa",
        _ => "cascos y gorros",
    };
    match n {
        _ if se_ve(d, p, puesto) => format!("Se ve sobre {que}: ahora, sobre tu {n}."),
        "" => format!("Se ve sobre {que}. Ahora no llevás nada en ese lugar."),
        _ if !p.sobre.is_empty() => format!("Se ve sólo sobre {que}. Ahora llevás {n}."),
        _ => format!("Se ve sólo sobre {que}: sobre tu {n}, no."),
    }
}

/// El arma o la prenda en la que se ve (D-596, D-631): "Espada de Lazurt y su mejora". Vacío: en todas las de su clase.
fn de_que_objeto(p: &Producto) -> String {
    // La de los bajos y la de mujer son la misma prenda.
    let mut sobre: Vec<&str> = p.sobre.iter().map(|n| n.trim_end_matches(" (Bajos)").trim_end_matches(" (Mujer)")).collect();
    sobre.dedup();
    match &sobre[..] {
        [] => String::new(),
        [uno] => uno.to_string(),
        [uno, _] => format!("{uno} y su mejora"),
        [uno, ..] => format!("{uno} y sus mejoras"),
    }
}

/// Qué es, en pocas palabras.
fn clase_de(p: &Producto) -> String {
    match p.tipo {
        _ if !p.sobre.is_empty() => format!("Aspecto de {}", de_que_objeto(p)),
        tipo::ARMADURA | tipo::ARMA | tipo::CASCO if p.clase > 0 => format!("Aspecto de {}", clase::nombre(p.tipo, p.clase)),
        tipo::ARMADURA => "Aspecto de armadura".into(),
        tipo::ARMA => "Aspecto de arma".into(),
        tipo::ESCUDO => "Aspecto de escudo".into(),
        tipo::CASCO => "Aspecto de casco".into(),
        tipo::MONTURA => "Aspecto de montura".into(),
        tipo::BARCA => "Aspecto de barca".into(),
        tipo::CONJUNTO => format!("Conjunto de {} aspectos", p.incluye.len()),
        tipo::CABEZA if p.clase > 0 => format!("Caras {}", clase::nombre(p.tipo, p.clase)),
        tipo::CABEZA | tipo::GENERO | tipo::NOMBRE | tipo::FOTO => "Para este personaje".into(),
        tipo::COLGANTE => "Colgante: se lleva uno por vez".into(),
        tipo::MANUAL => "Manual: para este personaje".into(),
        _ => "Para toda la cuenta".into(),
    }
}

/// Lo que se avisa de un producto al lado del precio.
fn cartelito(p: &Producto) -> Option<String> {
    match p.dias {
        _ if p.estado == estado::YA_LO_TIENE => Some("Ya lo tenés".into()),
        _ if p.precio == 0 => Some("con Premium".into()),
        0 => Some("Último día".into()),
        1 => Some("Queda 1 día".into()),
        2..=60 => Some(format!("Quedan {} días", p.dias)),
        _ if p.antes > p.precio => Some(format!("{} % menos", 100 - p.precio as i64 * 100 / p.antes.max(1) as i64)),
        _ => None,
    }
}

/// Por qué el nombre no sirve (lo demás lo revisa el servidor).
fn nombre_mal(nuevo: &str, actual: &str) -> Option<&'static str> {
    let n = nuevo.trim();
    if n.is_empty() {
        Some("Escribí el nombre nuevo.")
    } else if n.chars().count() > LARGO_NOMBRE || n.contains("  ") || !n.chars().all(|c| c.is_ascii_alphabetic() || c == ' ') {
        Some("Sólo letras sin acentos y espacios, hasta 20.")
    } else if n.eq_ignore_ascii_case(actual) {
        Some("Ya te llamás así.")
    } else {
        None
    }
}

/// Una forma de comprar una skin: qué es, cuánto sale y lo que se le manda al servidor (D-639).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Opcion {
    que: String,
    precio: i32,
    dato: String,
}

/// Lo que se puede comprar de una skin o de un conjunto con ese `color` elegido en el probador. La primera es la que se está
/// viendo; la otra, con todos los colores.
fn opciones(p: &Producto, c: Option<&Colores>, color: u8) -> Vec<Opcion> {
    let c = c.copied().unwrap_or_default();
    let nombre = tinte::NOMBRES[color as usize % tinte::NOMBRES.len()];
    let todos = |que: &str| Opcion { que: que.into(), precio: c.todos, dato: "TODOS".into() };
    let mut v = Vec::new();
    match p.estado {
        estado::SE_PUEDE if color > 0 && c.uno > 0 => v.push(Opcion { que: format!("En color {}", nombre.to_lowercase()), precio: p.precio + c.uno, dato: color.to_string() }),
        estado::SE_PUEDE => v.push(Opcion { que: "Como se dibujó".into(), precio: p.precio, dato: String::new() }),
        estado::YA_LO_TIENE if c.uno > 0 && !c.es_suyo(color) => v.push(Opcion { que: format!("Color {}", nombre.to_lowercase()), precio: c.uno.min(c.todos), dato: color.to_string() }),
        _ => {}
    }
    match p.estado {
        estado::SE_PUEDE if c.todos > 0 => v.push(todos(&format!("Con los {} colores", tinte::NOMBRES.len()))),
        // Con uno solo por comprar es lo mismo que comprarlo.
        estado::YA_LO_TIENE if c.todos > 0 && (tinte::TODOS & !c.tiene).count_ones() > 1 => v.push(todos("Todos los que faltan")),
        _ => {}
    }
    v
}

/// La pregunta antes de pagar `precio`.
fn pregunta(p: &Producto, o: &Opcion, saldo: i64) -> String {
    let que = match p.tipo {
        tipo::NOMBRE => format!("Vas a llamarte {}", o.dato),
        _ if o.que.is_empty() => p.nombre.clone(),
        _ => format!("{}. {}", p.nombre, o.que),
    };
    let queda = saldo - o.precio as i64;
    let despues = match p.tipo {
        tipo::NOMBRE => "Tu personaje sale un momento del juego y volvés a entrar con el nombre nuevo. No se puede devolver.",
        tipo::CABEZA | tipo::GENERO => "Se aplica ahora y no se puede devolver.",
        tipo::FOTO => "Incluye tres dibujos. Si no te ponés ninguno, durante 24 horas la devolvés y te vuelven los créditos (una vez cada 30 días).",
        t if es_aspecto(t) || t == tipo::COLGANTE => "Si no te lo ponés, lo podés devolver durante 24 horas.",
        tipo::MANUAL => "Las horas son de este personaje y no se pueden devolver.",
        tipo::PREMIUM => "Dura 30 días, es para toda la cuenta y no se puede devolver.",
        _ => "Es para toda la cuenta y no se puede devolver.",
    };
    if o.precio == 0 {
        return format!("{que}, gratis con Premium.\n{despues}");
    }
    format!("{que} por {} créditos.\nTenés {} y te quedan {}.\n{despues}", miles(o.precio as i64), miles(saldo), miles(queda))
}

/// El personaje de la vista previa: el suyo, sin lo que tapa el equipo (la barca, muerto) y bajado de la montura.
fn maniqui(v: Vista, muerto: bool, raza: u8, genero: u8) -> Vista {
    let cabeza = if v.cabeza == 0 || v.cabeza == CABEZA_FANTASMA { *cabezas(raza as i32, genero as i32).start() } else { v.cabeza };
    if !muerto && v.jinete > 0 && mundo::es_cuerpo_montura(v.cuerpo) {
        return Vista { cuerpo: v.jinete, jinete: 0, cabeza, ..v };
    }
    if muerto || v.cuerpo <= 0 || mundo::es_cuerpo_barco(v.cuerpo) || mundo::es_cuerpo_montura(v.cuerpo) {
        let cuerpo = crate::pantallas::cuerpo_inicial((raza as usize).saturating_sub(1), (genero as usize).saturating_sub(1));
        return Vista { cuerpo, cabeza, arma: 2, escudo: 2, casco: 2, cara: v.cara, ..Default::default() };
    }
    Vista { cabeza, ..v }
}

fn girar(rumbo: u8, a_la_derecha: bool) -> u8 {
    const VUELTA: [u8; 4] = [SUR, ESTE, NORTE, OESTE];
    let i = VUELTA.iter().position(|&x| x == rumbo).unwrap_or(0);
    VUELTA[(i + if a_la_derecha { 1 } else { 3 }) % 4]
}

enum Pregunta {
    Comprar { producto: i16, opcion: Opcion },
    Devolver { compra: i32 },
    BorrarCara,
    Cofre(crate::cofre::Pregunta),
}

/// La ventana abierta.
pub struct VTienda {
    d: Tienda,
    /// Hay Cofre de la Legión.
    con_cofre: bool,
    solapa: Solapa,
    /// De [`FILTROS`].
    filtro: u8,
    puesto: Puesto,
    sel: Option<i16>,
    scroll: usize,
    scroll_compras: usize,
    rumbo: u8,
    camina: bool,
    /// La cabeza elegida para la cara o el género.
    cabeza: i16,
    nombre: String,
    /// El color del probador y de qué producto se tomó.
    color: u8,
    color_de: Option<i16>,
    pregunta: Option<Pregunta>,
}

impl VTienda {
    fn nueva(d: Tienda) -> Self {
        let mut v = Self {
            d: Tienda::default(),
            con_cofre: false,
            solapa: Solapa::default(),
            filtro: 0,
            puesto: Puesto::default(),
            sel: None,
            scroll: 0,
            scroll_compras: 0,
            rumbo: SUR,
            camina: true,
            cabeza: 0,
            nombre: String::new(),
            color: 0,
            color_de: None,
            pregunta: None,
        };
        v.solapa = solapas(&d, false)[0].0;
        v.al_dia(d);
        v
    }

    /// Llegaron datos nuevos: lo elegido sigue si todavía está.
    fn al_dia(&mut self, d: Tienda) {
        self.d = d;
        if !solapas(&self.d, self.con_cofre).iter().any(|s| s.0 == self.solapa) {
            self.solapa = Solapa::Mias;
        }
        self.elegir_algo();
    }

    fn ids(&self) -> Vec<i16> {
        if self.solapa == Solapa::Mias {
            return self.d.mios.iter().map(|m| m.producto).collect();
        }
        let entra = |p: &&Producto| match self.filtro {
            _ if self.solapa != Solapa::Aspectos => true,
            0 => se_ve(&self.d, p, &self.puesto),
            t => filtro_de(p.tipo) == t,
        };
        let mut v: Vec<&Producto> = self.d.productos.iter().filter(|p| va_en(p, self.solapa)).filter(entra).collect();
        if self.solapa == Solapa::Aspectos {
            // Pieza por pieza: primero lo que se ve en lo que lleva puesto y después, del más simple al más
            // trabajado (C-278, C-285).
            v.sort_by_key(|p| (FILTROS.iter().position(|f| f.0 == filtro_de(p.tipo)), p.tipo, !se_ve(&self.d, p, &self.puesto), p.precio));
        }
        v.into_iter().map(|p| p.id).collect()
    }

    /// Cambió lo que lleva puesto.
    fn vestido(&mut self, puesto: Puesto) {
        if self.puesto != puesto {
            self.puesto = puesto;
            self.scroll = 0;
            self.elegir_algo();
        }
    }

    fn elegir_algo(&mut self) {
        let ids = self.ids();
        if !self.sel.is_some_and(|s| ids.contains(&s)) {
            self.sel = ids.first().copied();
        }
    }

    fn ir_a(&mut self, s: Solapa) {
        self.solapa = s;
        self.scroll = 0;
        self.elegir_algo();
    }

    fn mio(&self, id: i16) -> Option<&Mio> {
        self.d.mios.iter().find(|m| m.producto == id)
    }

    /// `v` con los aspectos propios que lleva puestos y se ven sobre lo que tiene equipado.
    fn con_lo_mio(&self, v: Vista, colores: &HashMap<i16, u8>) -> Vista {
        let mut mios: Vec<&Producto> = self.d.mios.iter().filter(|m| m.puesto).filter_map(|m| self.d.producto(m.producto)).collect();
        // El del probador está a pie: ni la montura ni la barca.
        mios.retain(|p| (tipo::ARMADURA..=tipo::CASCO).contains(&p.tipo) && se_ve(&self.d, p, &self.puesto));
        // El de esa arma le gana al de todas las de su clase.
        mios.sort_by_key(|p| !p.sobre.is_empty());
        mios.iter().fold(v, |v, p| v.con(&tenido(&p.aspecto, colores.get(&p.id).copied().unwrap_or(0))))
    }

    /// Muestra un producto que ya es suyo, en su solapa.
    fn mostrar(&mut self, id: i16) {
        let Some(t) = self.d.producto(id).map(|p| p.tipo) else { return };
        (self.solapa, self.sel) = (Solapa::Mejoras, Some(id));
        if es_aspecto(t) {
            (self.solapa, self.filtro) = (Solapa::Aspectos, filtro_de(t));
        }
        self.scroll = self.ids().iter().position(|&x| x == id).unwrap_or(0).saturating_sub(2);
    }
}

impl App {
    /// Llegó [`ao_protocol::PaqueteExtra::Tienda`]: la pidió el jugador o cambió algo.
    pub fn recibir_tienda(&mut self, mut d: Tienda) {
        if self.compra_pendiente.as_ref().is_some_and(|c| c.en_camino) {
            self.compra_pendiente = None;
        }
        let abrir = d.abrir;
        let parcial = std::mem::take(&mut self.colores_tienda.0);
        match self.v.tienda.as_mut() {
            Some(v) => {
                if parcial {
                    d.completar(&mut v.d);
                }
                v.al_dia(d);
            }
            None if abrir => self.v.tienda = Some(VTienda::nueva(d)),
            None => return,
        }
        if abrir {
            self.v.al_frente(Vid::Tienda);
            self.foto_con_la_tienda();
        }
    }

    /// Llegó [`ao_protocol::PaqueteExtra::Beneficios`].
    pub fn recibir_beneficios(&mut self, b: Beneficios) {
        self.beneficios = b;
        self.banco.resize(b.boveda.max(MAX_BANCO as u8) as usize, Item::default());
    }

    /// Lo que cuesta la cara con una foto, si la tienda está abierta.
    pub fn tienda_precio_foto(&self) -> Option<i32> {
        self.v.tienda.as_ref()?.d.productos.iter().find(|p| p.tipo == tipo::FOTO).map(|p| p.precio)
    }

    /// La pregunta para comprarla, desde la ventana de la foto. Si no se puede, el producto dice por qué.
    pub fn tienda_preguntar_foto(&mut self) {
        let Some(v) = self.v.tienda.as_mut() else { return };
        let Some((id, precio, e)) = v.d.productos.iter().find(|p| p.tipo == tipo::FOTO).map(|p| (p.id, p.precio, p.estado)) else { return };
        v.ir_a(Solapa::Cara);
        v.sel = Some(id);
        if e == estado::SE_PUEDE && v.d.saldo() >= precio as i64 && !self.compra_pendiente.as_ref().is_some_and(|c| c.en_camino) {
            v.pregunta = Some(Pregunta::Comprar { producto: id, opcion: Opcion { precio, ..Default::default() } });
        }
        self.v.al_frente(Vid::Tienda);
    }

    pub fn cerrar_tienda(&mut self) {
        self.v.tienda = None;
        self.cofre.volver_a_la_tabla();
        self.ui.foco = None;
    }

    pub fn v_tienda(&mut self) {
        let Some(mut v) = self.v.tienda.take() else { return };
        v.con_cofre = self.cofre.hay();
        v.vestido(std::array::from_fn(|i| self.equipo.get(i).filter(|x| !x.vacio()).map_or(String::new(), |x| x.nombre.clone())));
        // Con una pregunta abierta lo de abajo no recibe el mouse ni el teclado.
        let antes = (self.ui.mouse, self.ui.click, self.ui.rueda, self.ui.escape, self.ui.enter);
        if v.pregunta.is_some() {
            (self.ui.mouse, self.ui.click, self.ui.rueda) = (vec2(-999.0, -999.0), false, 0.0);
            (self.ui.escape, self.ui.enter) = (false, false);
            self.ui.foco = None;
        }
        let a = r(40.0, 20.0, 720.0, 560.0);
        let (cerrar, y0) = self.ventana_oscura(a, "Tienda Legión");
        let c = r(a.x + 18.0, y0 - 2.0, a.w - 36.0, a.y + a.h - y0 - 12.0);
        self.tl_cabecera(c, &mut v);
        let cuerpo = r(c.x, c.y + 60.0, c.w, c.h - 60.0 - 22.0);
        let (izq, der) = (r(cuerpo.x, cuerpo.y, 330.0, cuerpo.h), r(cuerpo.x + 342.0, cuerpo.y, cuerpo.w - 342.0, cuerpo.h));
        if v.solapa == Solapa::Mias {
            self.tl_mis_aspectos(izq, &mut v);
            self.tl_mis_compras(der, &mut v);
        } else if v.solapa == Solapa::Cofre {
            if let Some(p) = self.tl_cofre(izq, der, (v.d.comprados as i64, v.d.regalo as i64)) {
                v.pregunta = Some(Pregunta::Cofre(p));
            }
        } else {
            self.tl_lista(izq, &mut v);
            self.tl_elegido(der, &mut v);
        }
        let t = match v.solapa {
            Solapa::Cara => "Lo de esta sección es sólo para el personaje con el que estás jugando.",
            Solapa::Cofre => "Los porcentajes son los de tu cuenta: un colgante que ya tenés no vuelve a salir.",
            Solapa::Mejoras => "Los colgantes sirven para todos tus personajes. Los manuales, sólo para éste.",
            _ => "Los aspectos se compran sueltos o por conjunto. Lo que comprás es para todos los personajes de tu cuenta.",
        };
        self.tl_texto(t, r(c.x, c.y + c.h - 16.0, c.w, 16.0), O_APAGADO, Alin::Centro, 11.0);
        if v.pregunta.is_some() {
            (self.ui.mouse, self.ui.click, self.ui.rueda, self.ui.escape, self.ui.enter) = antes;
            self.tl_pregunta(&mut v);
        }
        self.fin_oscuro();
        self.v.tienda = Some(v);
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            self.cerrar_tienda();
        }
    }

    pub(crate) fn tl_texto(&self, s: &str, a: R, c: Color, al: Alin, tam: f32) {
        self.ui.texto_caja(s, a, al, tam, c, false, Trazo::Sombra);
    }

    /// Un texto en varios renglones. Devuelve la `y` donde termina.
    pub(crate) fn tl_parrafo(&self, s: &str, a: R, c: Color, al: Alin, tam: f32) -> f32 {
        let mut y = a.y;
        for l in self.ui.envolver(s, a.w, tam) {
            self.tl_texto(&l, r(a.x, y, a.w, tam + 4.0), c, al, tam);
            y += tam + 3.0;
        }
        y
    }

    fn tl_cabecera(&mut self, c: R, v: &mut VTienda) {
        let t = format!("Tus créditos: {}", miles(v.d.saldo()));
        self.ui.texto_caja(&t, r(c.x, c.y, 320.0, 22.0), Alin::Izq, 16.0, O_TITULO, true, Trazo::Sombra);
        let t = match v.d.regalo {
            0 => "Son de tu cuenta: los usan todos tus personajes.".to_string(),
            n => format!("{} son de regalo y se gastan primero. Los usan todos tus personajes.", miles(n as i64)),
        };
        self.tl_texto(&t, r(c.x + 240.0, c.y + 1.0, c.w - 240.0, 22.0), O_APAGADO, Alin::Der, 12.0);
        let (cuales, textos): (Vec<_>, Vec<_>) = solapas(&v.d, v.con_cofre).into_iter().unzip();
        if let Some(i) = self.fila_solapas(r(c.x, c.y + 26.0, c.w, 24.0), 112.0, &textos, cuales.iter().position(|&s| s == v.solapa)) {
            v.ir_a(cuales[i]);
        }
    }

    // ---------------------------------------------------------------- lo que se vende

    /// El dibujo chico de un producto: su ícono o, si no tiene, cómo queda puesto.
    fn tl_icono(&mut self, c: R, p: &Producto) {
        self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.6));
        self.ui.borde(c, O_DORADO_OSC);
        let base = self.tl_maniqui();
        let genero = self.user.mini.genero.clamp(1, 2);
        match p.tipo {
            _ if p.icono > 0 => self.grh_ui(p.icono, c.x + (c.w - 32.0) / 2.0, c.y + (c.h - 32.0) / 2.0, 32.0, 32.0, WHITE),
            tipo::CABEZA => {
                // Una de las que vende; en las de siempre, la suya.
                let m = &self.user.mini;
                let otra = cabezas_para(m.raza.clamp(1, 6) as i32, genero as i32, m.clase as i32).into_iter().find(|&h| nivel_de_cara(h) == p.clase);
                self.tl_cara(c, otra.filter(|_| p.clase > nivel_cara::LIBRE).unwrap_or(base.cabeza));
            }
            tipo::FOTO => {
                let id = self.cara_de_ejemplo();
                self.tl_retrato(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), id);
            }
            tipo::GENERO => self.tl_cara(c, *cabezas(self.user.mini.raza as i32, 3 - genero as i32).start()),
            t if es_aspecto(t) => {
                let sin = Vista { arma: 2, escudo: 2, casco: 2, ..base };
                // Los pies, casi abajo de la caja.
                self.dibujar_personaje_ui(&probar(sin, p, 0), SUR, false, r(c.x, c.y, c.w, (c.h - 3.0) * 1.2), 0.7, c);
            }
            _ => {}
        }
    }

    /// El retrato de una cara propia, si ya llegó.
    pub(crate) fn tl_retrato(&mut self, c: R, id: i32) {
        if let Some(t) = self.r.caras.dibujo(id, ao_protocol::cara::RETRATO).cloned() {
            self.dibujar_textura_cara(&t, None, c);
        }
    }

    /// Una cara centrada en la caja.
    fn tl_cara(&mut self, c: R, cabeza: i16) {
        let g = self.r.cabezas.get(cabeza.max(0) as usize).map_or(0, |h| h[SUR as usize - 1] as i32);
        let (w, h) = self.r.tamano(g);
        if w <= 0.0 {
            return;
        }
        // Las cabezas ocupan la parte de abajo de un gráfico alto.
        self.ui.recortar(Some(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0)));
        let s = 1.6;
        let alto = self.tl_alto_cara(g);
        self.grh_ui(g, c.x + (c.w - w * s) / 2.0, c.y + c.h / 2.0 - alto * s, w * s, h * s, WHITE);
        self.ui.recortar(None);
    }

    /// A qué altura de su gráfico está el medio de una cabeza.
    fn tl_alto_cara(&self, grh: i32) -> f32 {
        let h = self.r.tamano(grh).1;
        if h > 32.0 { h - 41.0 } else { h / 2.0 }
    }

    /// Los filtros de *Aspectos*. Devuelve lo que queda para la lista.
    fn tl_filtros(&mut self, a: R, v: &mut VTienda) -> R {
        let (hay, textos): (Vec<_>, Vec<_>) = FILTROS.into_iter().filter(|f| f.0 == 0 || v.d.productos.iter().any(|p| filtro_de(p.tipo) == f.0)).unzip();
        if let Some(i) = self.fila_solapas(r(a.x, a.y, a.w, 20.0), 80.0, &textos, hay.iter().position(|&f| f == v.filtro)) {
            (v.filtro, v.scroll) = (hay[i], 0);
            v.elegir_algo();
        }
        r(a.x, a.y + 26.0, a.w, a.h - 26.0)
    }

    fn tl_lista(&mut self, a: R, v: &mut VTienda) {
        let a = if v.solapa == Solapa::Aspectos { self.tl_filtros(a, v) } else { a };
        let ids = v.ids();
        if ids.is_empty() {
            let t = "No hay aspectos para lo que llevás puesto. Equipate el arma o la ropa que quieras cambiar, o mirá los demás con los botones de arriba.";
            self.tl_parrafo(t, r(a.x + 14.0, a.y + 14.0, a.w - 28.0, 60.0), O_APAGADO, Alin::Izq, 12.0);
        }
        if self.flechas_para(Vid::Tienda, "tienda.nombre") {
            let (_, dy) = self.flecha();
            if dy != 0 {
                let i = crate::navegar::mover_sel(ids.iter().position(|&i| Some(i) == v.sel), dy, ids.len());
                v.sel = i.map(|i| ids[i]);
                let visibles = ((a.h - 4.0) / FILA) as usize;
                if let Some(i) = i {
                    v.scroll = v.scroll.clamp((i + 1).saturating_sub(visibles), i);
                }
            }
        }
        for (i, f) in self.sb_filas(a, ids.len(), FILA, &mut v.scroll) {
            let Some(p) = v.d.producto(ids[i]).cloned() else { continue };
            self.cm_fila(f, v.sel == Some(p.id));
            self.tl_icono(r(f.x + 3.0, f.y + 3.0, 38.0, 38.0), &p);
            let aviso = cartelito(&p);
            let (x, w) = (f.x + 48.0, f.w - 48.0 - if aviso.is_some() { 84.0 } else { 44.0 });
            let col = if p.estado == estado::SE_PUEDE { O_TEXTO } else { O_APAGADO };
            self.tl_texto(&self.ui.acortar(&p.nombre, w, 13.0), r(x, f.y + 5.0, w, 17.0), col, Alin::Izq, 13.0);
            self.tl_texto(&self.ui.acortar(&clase_de(&p), w, 11.0), r(x, f.y + 23.0, w, 15.0), O_APAGADO, Alin::Izq, 11.0);
            let xp = f.x + f.w - 90.0;
            if p.estado != estado::YA_LO_TIENE {
                let y = if aviso.is_some() { f.y + 5.0 } else { f.y + 13.0 };
                let precio = if p.precio == 0 { "Gratis".into() } else { miles(p.precio as i64) };
                self.tl_texto(&precio, r(xp, y, 84.0, 17.0), O_TITULO, Alin::Der, 14.0);
            }
            if let Some(t) = aviso {
                let y = if p.estado == estado::YA_LO_TIENE { f.y + 13.0 } else { f.y + 23.0 };
                self.tl_texto(&t, r(xp, y, 84.0, 15.0), BIEN, Alin::Der, 11.0);
            }
            if self.ui.click && !self.ui.click_usado && f.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                v.sel = Some(p.id);
                self.son.wav_nombre("click", 0);
            }
        }
    }

    // ---------------------------------------------------------------- el probador

    pub(crate) fn tl_maniqui(&self) -> Vista {
        let m = &self.user.mini;
        let v = self.mundo.personajes.get(&self.mundo.user_char).map(|p| p.vista(false)).unwrap_or_default();
        // La cara propia también cuando no se está viendo (muerto, en barca).
        let v = Vista { cara: if self.user.cara.puesta { self.user.cara.id } else { 0 }, ..v };
        maniqui(v, self.user.muerto(), m.raza.clamp(1, 6), m.genero.clamp(1, 2))
    }

    /// Dibuja un personaje en `caja` (los pies a 5/6 de la altura), agrandado `s` veces.
    pub(crate) fn dibujar_personaje_ui(&mut self, v: &Vista, rumbo: u8, camina: bool, caja: R, s: f32, recorte: R) {
        let cuadro = if camina { (get_time() * 9.0) as usize } else { 0 };
        let (tx, ty) = (caja.x + caja.w / 2.0 - 16.0 * s, caja.y + caja.h * 5.0 / 6.0 - 32.0 * s);
        self.ui.recortar(Some(recorte));
        let brillo = self.r.brillo_del_arma(v);
        let fondo = brillo.filter(crate::efectos::tiene);
        let en = (self.ui.x(tx), self.ui.y(ty));
        if let Some(b) = &fondo {
            crate::efectos::dibujar(&mut self.r, b, en, self.ui.escala * s, get_time(), false);
        }
        let partes = mundo::partes(&self.r, v, rumbo, cuadro, cuadro);
        // El mismo orden que en el mapa (`mundo::dibujar_partes`).
        let mut con_arma = false;
        for p in partes.iter().filter(|p| p.es_arma) {
            if let (Some(b), Some((cx, cy))) = (&brillo, self.r.graficos.get(p.grh).map(crate::recursos::centrado)) {
                let en = (self.ui.x(tx + (p.dx + cx) * s), self.ui.y(ty + (p.dy + cy) * s));
                crate::brillos::detras_del_personaje(&mut self.r, b, (p.grh, p.cuadro), en, self.ui.escala * s, get_time());
                con_arma = true;
            }
        }
        for &mundo::Parte { grh: g, cuadro: n, dx, dy, filas, es_arma } in partes.iter() {
            if g < 0 {
                let (px, py) = (self.ui.x(tx + (dx + 8.0) * s), self.ui.y(ty + (dy + 16.0) * s));
                self.r.dibujar_cabeza_propia(-g, n, px, py, self.ui.escala * s, WHITE);
                continue;
            }
            let Some(anim) = self.r.graficos.get(g) else { continue };
            let (cx, cy) = crate::recursos::centrado(anim);
            let Some((w, h)) = self.r.graficos.cuadro(g, n).map(|f| (f.ancho as f32, f.alto as f32)) else { continue };
            let (px, py, e) = (self.ui.x(tx + (dx + cx) * s), self.ui.y(ty + (dy + cy) * s), self.ui.escala * s);
            if let Some(filas) = filas {
                self.r.dibujar_filas(g, n, filas, (px, py), e, WHITE);
                continue;
            }
            let brillo = brillo.filter(|_| es_arma);
            if let Some(b) = &brillo {
                crate::efectos::dibujar(&mut self.r, b, en, e, get_time(), true);
                crate::brillos::junto_al_arma(&mut self.r, b, (g, n), (px, py), e, get_time());
            }
            self.r.dibujar_grh_escalado(g, n, px, py, w * e, h * e, WHITE, 0.0);
            if let Some(b) = &brillo {
                crate::brillos::sobre_el_arma(&mut self.r, b, (g, n), (px, py), e, get_time());
            }
        }
        if let Some(b) = fondo.as_ref().filter(|_| !con_arma) {
            crate::efectos::dibujar(&mut self.r, b, en, self.ui.escala * s, get_time(), true);
        }
        self.ui.recortar(None);
    }

    fn tl_probador(&mut self, a: R, v: &mut VTienda, vista: &Vista) {
        self.ui.rect_degradado(a, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
        self.ui.borde(a, O_DORADO_OSC);
        // Las monturas y las barcas son más altas: al doble no entran.
        let alto = ao_protocol::cuerpos::es_montura(vista.cuerpo) || ao_protocol::cuerpos::es_barca(vista.cuerpo);
        // Una montura con alas es más alta que las otras: entra igual.
        let mide = self.r.cuerpos.get(vista.cuerpo.max(0) as usize).and_then(|c| self.r.graficos.cuadro(c.caminar[2], 0)).map_or(0.0, |c| c.alto as f32);
        let s = if a.h >= 170.0 && !alto { 2.0 } else { 1.5f32.min((a.h * 5.0 / 6.0 - 3.0) / mide.max(1.0)) };
        // La sombra en el piso.
        let (cx, cy) = (self.ui.x(a.x + a.w / 2.0), self.ui.y(a.y + a.h * 5.0 / 6.0 - 3.0));
        draw_ellipse(cx, cy, 15.0 * s * self.ui.escala, 5.0 * s * self.ui.escala, 0.0, Color::new(0.0, 0.0, 0.0, 0.45));
        self.dibujar_personaje_ui(vista, v.rumbo, v.camina, a, s, a);
        let y = a.y + a.h - 28.0;
        if self.cm_boton(r(a.x + 6.0, y, 26.0, 22.0), "<", true) {
            v.rumbo = girar(v.rumbo, false);
        }
        if self.cm_boton(r(a.x + a.w - 32.0, y, 26.0, 22.0), ">", true) {
            v.rumbo = girar(v.rumbo, true);
        }
        self.ui.casilla(a.x + 8.0, a.y + 8.0, "Caminar", &mut v.camina);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.rumbo = girar(v.rumbo, self.ui.rueda < 0.0);
            self.ui.rueda = 0.0;
        }
    }

    /// Los colores del aspecto, al pie del probador. Los que todavía no son suyos llevan un candado.
    fn tl_colores(&mut self, a: R, v: &mut VTienda, suyos: Option<&Colores>) {
        const LADO: f32 = 20.0;
        let n = tinte::NOMBRES.len() as f32;
        let x0 = a.x + (a.w - n * LADO - (n - 1.0) * 4.0) / 2.0;
        self.tl_texto(tinte::NOMBRES[v.color as usize], r(a.x + a.w - 90.0, a.y + 9.0, 82.0, 16.0), O_APAGADO, Alin::Der, 12.0);
        for (i, nombre) in tinte::NOMBRES.iter().enumerate() {
            let c = r(x0 + i as f32 * (LADO + 4.0), a.y + a.h - 27.0, LADO, LADO);
            match i.checked_sub(1).and_then(|i| ao_recursos::tinte::COLORES.get(i)) {
                Some(&[x, y, z]) => self.ui.rect_degradado(c, Color::from_rgba(x, y, z, 255), Color::from_rgba(x / 2, y / 2, z / 2, 255)),
                None => {
                    self.ui.rect(c, Color::new(0.10, 0.09, 0.07, 1.0));
                    self.tl_texto("—", c, O_TEXTO, Alin::Centro, 12.0);
                }
            }
            let falta = suyos.filter(|s| s.uno > 0 && !s.es_suyo(i as u8));
            if falta.is_some() {
                let k = r(c.x + 5.5, c.y + 9.0, 9.0, 7.0);
                self.ui.borde(r(k.x + 1.5, k.y - 4.0, 6.0, 6.0), Color::new(0.0, 0.0, 0.0, 0.85));
                self.ui.rect(k, Color::new(0.0, 0.0, 0.0, 0.85));
                self.ui.rect(r(k.x + 4.0, k.y + 2.0, 1.0, 3.0), O_TITULO);
            }
            let elegido = v.color as usize == i;
            self.ui.borde(c, if elegido { O_TITULO } else { O_DORADO_OSC });
            if elegido {
                self.ui.borde(r(c.x - 2.0, c.y - 2.0, c.w + 4.0, c.h + 4.0), O_TITULO);
            }
            let ayuda = match falta {
                _ if i == 0 => "Como se dibujó".to_string(),
                Some(s) => format!("{nombre}: {} créditos", miles(s.uno as i64)),
                None => nombre.to_string(),
            };
            self.ui.ayuda_si(c, &ayuda);
            if self.ui.click && !self.ui.click_usado && c.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                v.color = i as u8;
                self.son.wav_nombre("click", 0);
            }
        }
    }

    /// Las caras de ese nivel ([`nivel_cara`]) para elegir, todas a la vista.
    fn tl_caras(&mut self, a: R, v: &mut VTienda, genero: i32, nivel: u8) {
        let mut rango = cabezas_para(self.user.mini.raza.clamp(1, 6) as i32, genero, self.user.mini.clase as i32);
        rango.retain(|&h| nivel_de_cara(h) == nivel);
        if !rango.contains(&v.cabeza) {
            v.cabeza = rango[0];
        }
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.borde(a, O_DORADO_OSC);
        let titulo = format!("Caras {}", clase::nombre(tipo::CABEZA, nivel));
        self.tl_texto(&titulo, r(a.x + 6.0, a.y + 1.0, a.w - 12.0, 14.0), O_TITULO, Alin::Izq, 11.5);
        if let Some(n) = crate::personaje::nombre_de_cabeza(v.cabeza) {
            self.tl_texto(&n, r(a.x + 6.0, a.y + 1.0, a.w - 12.0, 14.0), O_APAGADO, Alin::Der, 11.5);
        }
        let celdas = crate::arrastre::celdas_grilla(r(a.x + 3.0, a.y + 17.0, a.w - 6.0, a.h - 20.0), rango.len(), 48.0).0;
        for (c, h) in celdas.into_iter().zip(rango) {
            let c = r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0);
            let sobre = c.contiene(self.ui.mouse);
            if v.cabeza == h || sobre {
                self.ui.rect(c, Color::new(1.0, 0.85, 0.45, if v.cabeza == h { 0.28 } else { 0.10 }));
            }
            self.tl_cara(c, h);
            if v.cabeza == h {
                self.ui.borde(c, O_TITULO);
            }
            if sobre && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                v.cabeza = h;
                self.son.wav_nombre("click", 0);
            }
        }
    }

    fn tl_elegido(&mut self, a: R, v: &mut VTienda) {
        let Some(p) = v.sel.and_then(|s| v.d.producto(s)).cloned() else { return };
        let genero = self.user.mini.genero.clamp(1, 2) as i32;
        let base = self.tl_maniqui();
        let mut y = a.y;
        let mut falta: Option<&str> = None;
        let mut dato = String::new();
        let colores = self.colores_tienda.1.get(&p.id).copied();
        match p.tipo {
            t if es_aspecto(t) => {
                if v.color_de != Some(p.id) {
                    v.color_de = Some(p.id);
                    // El de uno propio es el que tiene. Mirando para comprar, queda el que se estaba probando.
                    if v.mio(p.id).is_some() {
                        v.color = self.colores.get(&p.id).copied().unwrap_or(0);
                    }
                }
                let caja = r(a.x, y, a.w, 192.0);
                let vista = probar(v.con_lo_mio(base, &self.colores), &p, v.color);
                self.tl_probador(caja, v, &vista);
                self.tl_colores(caja, v, colores.as_ref());
                y += 200.0;
            }
            tipo::CABEZA | tipo::GENERO => {
                let g = if p.tipo == tipo::GENERO { 3 - genero } else { genero };
                let actual = v.cabeza == base.cabeza;
                // Sin casco, que tapa lo que se está eligiendo.
                self.tl_probador(r(a.x, y, a.w, 122.0), v, &Vista { cabeza: v.cabeza, casco: 2, cara: 0, ..base });
                self.tl_caras(r(a.x, y + 128.0, a.w, 124.0), v, g, p.clase.max(nivel_cara::LIBRE));
                y += 260.0;
                if actual && p.tipo == tipo::CABEZA {
                    falta = Some("Ya tenés esa cabeza: elegí otra.");
                }
                dato = v.cabeza.to_string();
            }
            tipo::FOTO => {
                let mia = self.user.cara;
                let id = if mia.id > 0 { mia.id } else { self.cara_de_ejemplo() };
                self.r.caras.hace_falta(id, ao_protocol::cara::RETRATO);
                let caja = r(a.x, y, a.w, 132.0);
                self.tl_probador(r(caja.x + 126.0, y, caja.w - 126.0, caja.h), v, &Vista { cara: id, casco: 2, ..base });
                let marco = r(caja.x, y, 120.0, caja.h);
                self.ui.rect_degradado(marco, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
                self.ui.borde(marco, O_DORADO_OSC);
                self.tl_retrato(r(marco.x + 12.0, y + 8.0, 96.0, 96.0), id);
                self.tl_texto(if mia.id > 0 { "Tu cara" } else { "Un ejemplo" }, r(marco.x, y + 108.0, marco.w, 16.0), O_APAGADO, Alin::Centro, 12.0);
                y += 140.0;
                // Acá se carga la foto, también antes de comprar: se elige y se ve cómo entra.
                let t = self.foto_boton_de_tienda();
                if self.cm_boton(r(a.x, y, a.w, 32.0), t, true) {
                    self.abrir_foto();
                }
                y += 40.0;
                if mia.id > 0 {
                    let w = (a.w - 12.0) / 3.0;
                    if self.cm_boton(r(a.x, y, w, 24.0), if mia.puesta { "Sacármela" } else { "Ponérmela" }, true) {
                        self.comando_extra(format!("CARA USAR {}", if mia.puesta { "NO" } else { "SI" }));
                    }
                    // El casco la tapa: se puede no dibujar.
                    if mia.puesta && self.cm_boton(r(a.x + w + 6.0, y, w, 24.0), if mia.sin_casco { "Mostrar casco" } else { "Ocultar casco" }, true) {
                        self.comando_extra(format!("CARA CASCO {}", if mia.sin_casco { "SI" } else { "NO" }));
                    }
                    if self.cm_boton(r(a.x + 2.0 * (w + 6.0), y, w, 24.0), "Borrar", true) {
                        v.pregunta = Some(Pregunta::BorrarCara);
                    }
                    y += 32.0;
                }
            }
            tipo::NOMBRE => {
                self.tl_probador(r(a.x, y, a.w, 150.0), v, &base);
                y += 160.0;
                self.etiqueta_oscura("Nombre nuevo", a.x, y + 4.0);
                self.ui.campo("tienda.nombre", r(a.x + 100.0, y, a.w - 100.0, 22.0), &mut v.nombre, OpcCampo { clave: false, max: LARGO_NOMBRE, solo_numeros: false });
                y += 30.0;
                falta = nombre_mal(&v.nombre, &self.user.nombre);
                dato = v.nombre.trim().to_string();
                // Como se va a leer abajo del personaje.
                let t = if dato.is_empty() { self.user.nombre.clone() } else { dato.clone() };
                self.ui.texto_caja(&t, r(a.x + 40.0, a.y + 126.0, a.w - 80.0, 18.0), Alin::Centro, 13.0, O_TEXTO, true, Trazo::Contorno);
            }
            _ => {
                let c = r(a.x, y, a.w, 96.0);
                self.ui.rect_degradado(c, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
                self.ui.borde(c, O_DORADO_OSC);
                self.grh_ui(p.icono, c.x + c.w / 2.0 - 32.0, c.y + 16.0, 64.0, 64.0, WHITE);
                y += 106.0;
            }
        }
        self.ui.texto_caja(&p.nombre, r(a.x, y, a.w, 20.0), Alin::Izq, 15.0, O_TITULO, true, Trazo::Sombra);
        self.tl_texto(&clase_de(&p), r(a.x, y + 19.0, a.w, 15.0), O_APAGADO, Alin::Izq, 11.0);
        y = self.tl_parrafo(&p.descripcion, r(a.x, y + 38.0, a.w, 60.0), O_TEXTO, Alin::Izq, 12.0);
        if p.tipo == tipo::CONJUNTO {
            let n: Vec<&str> = p.incluye.iter().filter_map(|&i| v.d.producto(i)).map(|x| x.nombre.as_str()).collect();
            if !n.is_empty() {
                y = self.tl_parrafo(&format!("Trae: {}.", n.join(", ")), r(a.x, y + 3.0, a.w, 40.0), O_APAGADO, Alin::Izq, 11.0);
            }
        }
        let b = self.beneficios;
        let hoy = match p.tipo {
            tipo::LUGAR if b.personajes > 0 => Some(format!("Hoy tu cuenta puede tener {} personajes.", b.personajes)),
            tipo::BOVEDA => Some(format!("Hoy tu bóveda tiene {} lugares.", b.boveda)),
            tipo::FOTO if self.user.cara.id > 0 => Some("Si la comprás de nuevo, la que tenés queda hasta que esté la otra.".into()),
            tipo::ATAJOS if b.atajos < 2 => Some("Hoy el Proveedor te guarda una lista de 12 objetos.".into()),
            _ => None,
        };
        if let Some(t) = hoy {
            self.tl_parrafo(&t, r(a.x, y + 3.0, a.w, 30.0), O_APAGADO, Alin::Izq, 11.0);
        }
        let aclara = match p.tipo {
            t if es_aspecto(t) => Some(format!("{} Pega y defiende lo mismo.", sobre_que(&v.d, &p, &v.puesto))),
            tipo::COLGANTE => Some("Sólo cuenta contra criaturas, nunca contra otros jugadores. No ocupa lugar en el inventario ni se cae al morir, y va junto con tu anillo.".into()),
            tipo::MANUAL => Some("No suma en misiones ni con el muñeco. Si tenés dos distintos se usa el mejor y el otro espera: nunca pasa del 25 %.".into()),
            _ => None,
        };
        if let Some(t) = aclara {
            self.tl_parrafo(&t, r(a.x, y + 3.0, a.w, 30.0), O_APAGADO, Alin::Izq, 11.0);
        }

        // Precio y botón, siempre abajo.
        let b = r(a.x + a.w - 130.0, a.y + a.h - 30.0, 130.0, 30.0);
        if es_aspecto(p.tipo) {
            return self.tl_comprar_skin(a, v, &p, colores.as_ref());
        }
        if p.estado == estado::YA_LO_TIENE {
            self.tl_parrafo(&p.motivo, r(a.x, b.y + 7.0, a.w - 140.0, 30.0), BIEN, Alin::Izq, 12.0);
            if let Some(m) = v.mio(p.id).copied() {
                self.tl_poner(b, m, None);
            }
            return;
        }
        let t = if p.precio == 0 { "Gratis".into() } else { format!("{} créditos", miles(p.precio as i64)) };
        self.ui.texto_caja(&t, r(a.x, b.y, 150.0, b.h), Alin::Izq, 16.0, O_TITULO, true, Trazo::Sombra);
        if p.antes > p.precio {
            let x = a.x + self.ui.ancho_texto_ex(&t, 16.0, true) + 10.0;
            let t = miles(p.antes as i64);
            let w = self.ui.ancho_texto(&t, 12.0);
            self.tl_texto(&t, r(x, b.y, w + 4.0, b.h), O_APAGADO, Alin::Izq, 12.0);
            self.ui.rect(r(x - 1.0, b.y + b.h / 2.0, w + 2.0, 1.0), O_APAGADO);
        }
        let esperando = self.compra_pendiente.as_ref().is_some_and(|c| c.en_camino);
        let no: Option<String> = if p.estado == estado::NO {
            Some(p.motivo.clone())
        } else if esperando {
            Some("Esperando la respuesta del servidor...".into())
        } else if let Some(f) = falta {
            Some(f.into())
        } else {
            let faltan = p.precio as i64 - v.d.saldo();
            (faltan > 0).then(|| format!("Te faltan {} créditos.", miles(faltan)))
        };
        if let Some(m) = &no {
            self.tl_texto(m, r(a.x, b.y - 20.0, a.w, 16.0), if esperando { O_APAGADO } else { MAL }, Alin::Der, 12.0);
        }
        if self.cm_boton(b, "Comprar", no.is_none()) {
            self.ui.foco = None;
            v.pregunta = Some(Pregunta::Comprar { producto: p.id, opcion: Opcion { que: String::new(), precio: p.precio, dato } });
        }
    }

    /// Los botones de una skin: ponérsela, y un renglón por cada forma de comprarla.
    fn tl_comprar_skin(&mut self, a: R, v: &mut VTienda, p: &Producto, colores: Option<&Colores>) {
        const ALTO: f32 = 26.0;
        let esperando = self.compra_pendiente.as_ref().is_some_and(|c| c.en_camino);
        let ops = opciones(p, colores, v.color);
        let mio = v.mio(p.id).copied();
        // Ponerse el que se está viendo, si ya es suyo.
        let puede = mio.filter(|_| colores.map_or(true, |c| c.es_suyo(v.color)));
        let renglones = ops.len() + (puede.is_some() || ops.is_empty()) as usize;
        let mut y = a.y + a.h - renglones as f32 * (ALTO + 4.0) + 4.0;
        let aviso = match p.estado {
            _ if esperando => Some(("Esperando la respuesta del servidor...".to_string(), O_APAGADO)),
            estado::NO => Some((p.motivo.clone(), MAL)),
            _ => ops.first().map(|o| o.precio as i64 - v.d.saldo()).filter(|&f| f > 0).map(|f| (format!("Te faltan {} créditos.", miles(f)), MAL)),
        };
        if let Some((t, c)) = aviso {
            self.tl_texto(&t, r(a.x, y - 18.0, a.w, 16.0), c, Alin::Der, 12.0);
        }
        if let Some(m) = puede {
            self.tl_parrafo(&p.motivo, r(a.x, y + 6.0, a.w - 140.0, ALTO), BIEN, Alin::Izq, 12.0);
            self.tl_poner(r(a.x + a.w - 130.0, y, 130.0, ALTO), m, Some(v.color));
            y += ALTO + 4.0;
        } else if ops.is_empty() {
            self.tl_parrafo(&p.motivo, r(a.x, y + 6.0, a.w, ALTO), BIEN, Alin::Izq, 12.0);
        }
        for o in ops {
            let f = r(a.x, y, a.w, ALTO);
            self.tl_texto(&o.que, r(f.x, f.y, 150.0, f.h), O_TEXTO, Alin::Izq, 12.0);
            let t = format!("{} créditos", miles(o.precio as i64));
            self.ui.texto_caja(&t, r(f.x + 120.0, f.y, f.w - 120.0 - 100.0, f.h), Alin::Der, 14.0, O_TITULO, true, Trazo::Sombra);
            if self.cm_boton(r(f.x + f.w - 90.0, f.y, 90.0, f.h), "Comprar", !esperando && o.precio as i64 <= v.d.saldo()) {
                self.ui.foco = None;
                v.pregunta = Some(Pregunta::Comprar { producto: p.id, opcion: o });
            }
            y += ALTO + 4.0;
        }
    }

    /// `color`: el elegido en el probador, si se puede elegir.
    fn tl_poner(&mut self, b: R, m: Mio, color: Option<u8>) {
        let otro = color.filter(|&c| c != self.colores.get(&m.producto).copied().unwrap_or(0));
        let (t, que) = match (m.puesto, otro) {
            (true, Some(_)) => ("Cambiar color", "USAR"),
            (true, None) => ("Sacármelo", "SACAR"),
            _ => ("Ponérmelo", "USAR"),
        };
        if self.cm_boton(b, t, true) {
            let color = otro.map_or(String::new(), |c| format!(" {c}"));
            self.comando_extra(format!("TIENDA {que} {}{color}", m.producto));
        }
    }

    fn tl_pregunta(&mut self, v: &mut VTienda) {
        let (titulo, texto, si) = match &v.pregunta {
            Some(Pregunta::Comprar { producto, opcion }) => match v.d.producto(*producto) {
                Some(p) => ("Confirmar la compra", pregunta(p, opcion, v.d.saldo()), "Comprar"),
                None => return v.pregunta = None,
            },
            Some(Pregunta::Devolver { compra }) => match v.d.compras.iter().find(|c| c.id == *compra) {
                Some(c) => ("Devolver", format!("¿Devolver {}? Vuelven {} créditos a tu cuenta.", c.nombre, miles(c.precio as i64)), "Devolver"),
                None => return v.pregunta = None,
            },
            Some(Pregunta::BorrarCara) => {
                let quedan = if self.foto.estado == ao_protocol::foto::estado::ELEGIDA { self.foto.quedan } else { 0 };
                let mut t = "¿Borrar tu cara? Se borra con todos sus dibujos y volvés a la cabeza del juego. No se puede deshacer ni devolver.".to_string();
                if quedan > 0 {
                    let n = if quedan == 1 { "la foto que te queda, ya pagada" } else { "las dos fotos que te quedan, ya pagadas" };
                    t += &format!("\nTambién perdés {n}: si no te gusta, primero probá con otra.");
                }
                ("Borrar tu cara", t, "Borrar")
            }
            Some(Pregunta::Cofre(p)) => p.texto(&self.cofre, (v.d.comprados as i64, v.d.regalo as i64)),
            None => return,
        };
        self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), Color::new(0.0, 0.0, 0.0, 0.45));
        let toco = self.dialogo_oscuro(Some(titulo), &texto, &[si, "Cancelar"]);
        let cancela = std::mem::take(&mut self.ui.escape);
        if toco == Some(0) {
            match v.pregunta.take() {
                Some(Pregunta::Comprar { producto, opcion }) => self.tl_comprar(producto, &opcion),
                Some(Pregunta::Devolver { compra }) => self.comando_extra(format!("TIENDA DEVOLVER {compra}")),
                Some(Pregunta::BorrarCara) => self.comando_extra("CARA BORRAR".to_string()),
                Some(Pregunta::Cofre(p)) => self.cofre_confirmado(p),
                None => {}
            }
        } else if toco.is_some() || cancela {
            v.pregunta = None;
        }
        // Lo de abajo no se lleva este clic.
        self.ui.click_usado |= self.ui.click;
    }

    fn tl_comprar(&mut self, producto: i16, o: &Opcion) {
        let c = CompraPendiente::para(self.compra_pendiente.as_ref(), producto, &o.dato);
        self.comando_extra(format!("TIENDA COMPRAR {producto} {} {} {}", c.pedido, o.precio, o.dato).trim_end().to_string());
        self.compra_pendiente = Some(c);
    }

    // ---------------------------------------------------------------- mis cosas

    fn tl_mis_aspectos(&mut self, a: R, v: &mut VTienda) {
        self.etiqueta_oscura("Lo que podés ponerte", a.x, a.y);
        let caja = r(a.x, a.y + 18.0, a.w, a.h - 18.0 - 78.0);
        let mios = v.d.mios.clone();
        for (i, f) in self.sb_filas(caja, mios.len(), FILA, &mut v.scroll) {
            let m = mios[i];
            let Some(p) = v.d.producto(m.producto).cloned() else { continue };
            self.cm_fila(f, false);
            self.tl_icono(r(f.x + 3.0, f.y + 3.0, 38.0, 38.0), &p);
            let w = f.w - 48.0 - 96.0;
            self.tl_texto(&self.ui.acortar(&p.nombre, w, 13.0), r(f.x + 48.0, f.y + 5.0, w, 17.0), if m.puesto { O_TITULO } else { O_TEXTO }, Alin::Izq, 13.0);
            // Puesto pero tapando otra clase de pieza, no se ve: que se entienda por qué.
            let de = clase_de(&p);
            let t = if m.puesto && es_aspecto(p.tipo) && !se_ve(&v.d, &p, &v.puesto) { format!("Ahora no se ve · {de}") } else { de };
            self.tl_texto(&self.ui.acortar(&t, w, 11.0), r(f.x + 48.0, f.y + 23.0, w, 15.0), O_APAGADO, Alin::Izq, 11.0);
            if es_aspecto(p.tipo) {
                let c = self.colores.get(&p.id).copied().unwrap_or(0);
                if let Some(&[x, y, z]) = (c as usize).checked_sub(1).and_then(|i| ao_recursos::tinte::COLORES.get(i)) {
                    let k = r(f.x + 33.0, f.y + 33.0, 9.0, 9.0);
                    self.ui.rect(k, Color::from_rgba(x, y, z, 255));
                    self.ui.borde(k, O_DORADO_OSC);
                }
            }
            self.tl_poner(r(f.x + f.w - 92.0, f.y + 10.0, 88.0, 24.0), m, None);
            self.ui.ayuda_si(r(f.x, f.y, f.w - 96.0, f.h), if es_aspecto(p.tipo) { "Clic para probarlo y elegir el color" } else { "Clic para verlo" });
            if self.ui.click && !self.ui.click_usado && f.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                self.son.wav_nombre("click", 0);
                v.mostrar(p.id);
                return;
            }
        }
        if mios.is_empty() {
            let t = "Todavía no compraste aspectos ni colgantes. Cuando tengas uno, te lo ponés y te lo sacás desde acá.";
            self.tl_parrafo(t, r(caja.x + 14.0, caja.y + 14.0, caja.w - 28.0, 60.0), O_APAGADO, Alin::Izq, 12.0);
        }
        let b = self.beneficios;
        self.etiqueta_oscura("Lo que tiene tu cuenta", a.x, caja.y + caja.h + 8.0);
        let personajes = if b.personajes == 0 { "sin límite".to_string() } else { format!("hasta {}", b.personajes) };
        let atajos = if b.atajos > 1 { format!("{} de 30 objetos", b.atajos) } else { "una de 12 objetos".into() };
        for (i, (t, x)) in [("Personajes", personajes), ("Bóveda", format!("{} lugares", b.boveda)), ("Listas de compras", atajos)].iter().enumerate() {
            let f = r(a.x, caja.y + caja.h + 26.0 + i as f32 * 16.0, a.w, 16.0);
            self.tl_texto(t, f, O_APAGADO, Alin::Izq, 12.0);
            self.tl_texto(x, f, O_TEXTO, Alin::Der, 12.0);
        }
    }

    fn tl_mis_compras(&mut self, a: R, v: &mut VTienda) {
        // Como lo ven los demás: con su equipo y lo que tiene puesto de la tienda.
        let vista = v.con_lo_mio(self.tl_maniqui(), &self.colores);
        self.tl_probador(r(a.x, a.y, a.w, 176.0), v, &vista);
        let y = a.y + 186.0;
        self.etiqueta_oscura("Tus compras", a.x, y);
        let caja = r(a.x, y + 18.0, a.w, a.h - 186.0 - 18.0);
        let compras = v.d.compras.clone();
        for (i, f) in self.sb_filas(caja, compras.len(), 36.0, &mut v.scroll_compras) {
            let c: &Compra = &compras[i];
            let col = if c.devuelta { O_APAGADO } else { O_TEXTO };
            let w = f.w - 100.0;
            self.tl_texto(&self.ui.acortar(&c.nombre, w, 12.0), r(f.x + 4.0, f.y + 3.0, w, 16.0), col, Alin::Izq, 12.0);
            let t = self.ui.acortar(&format!("N.º {} · {} · {}", c.id, c.fecha, c.personaje), w, 10.5);
            self.tl_texto(&t, r(f.x + 4.0, f.y + 18.0, w, 14.0), O_APAGADO, Alin::Izq, 10.5);
            let d = r(f.x + f.w - 92.0, f.y, 88.0, 18.0);
            self.tl_texto(&miles(c.precio as i64), r(d.x, d.y + 2.0, d.w, 15.0), if c.devuelta { O_APAGADO } else { O_TITULO }, Alin::Der, 12.0);
            if c.devuelta {
                self.tl_texto("Devuelta", r(d.x, f.y + 18.0, d.w, 14.0), O_APAGADO, Alin::Der, 10.5);
            } else if c.horas > 0 {
                let b = r(d.x + 18.0, f.y + 17.0, 70.0, 17.0);
                self.ui.ayuda_si(b, &format!("Todavía no lo usaste: lo podés devolver durante {} h más.", c.horas));
                if self.cm_boton(b, "Devolver", true) {
                    v.pregunta = Some(Pregunta::Devolver { compra: c.id });
                }
            }
        }
        if compras.is_empty() {
            self.tl_texto("Todavía no compraste nada.", r(caja.x + 14.0, caja.y + 12.0, caja.w - 28.0, 16.0), O_APAGADO, Alin::Izq, 12.0);
        }
    }
}

/// `premium SOLAPA [PRODUCTO [COLOR [PREGUNTA]]]` en las pruebas de pantalla (`bench.rs`): la tienda con datos de mentira.
/// `premium cofre [QUÉ...]`: el cofre ([`crate::cofre::demo`]).
pub fn demo(app: &mut App, arg: &str) {
    let p = |id, t, nombre: &str, descripcion: &str, precio| Producto {
        id,
        tipo: t,
        nombre: nombre.into(),
        descripcion: descripcion.into(),
        precio,
        dias: -1,
        ..Default::default()
    };
    let as_ = |cuerpo, arma, escudo, casco| Aspecto { cuerpo, arma, escudo, casco };
    // Los números de `tools/graficos_nuevos/cuervo.json`.
    let pieza = |id, t, nombre: &str, icono, aspecto| Producto { icono, aspecto, ..p(id, t, nombre, "Acero negro con filos de plata y plumas de cuervo.", if t == tipo::ARMADURA { 500 } else { 200 }) };
    // Las de `tools/graficos_nuevos/monturas.py`.
    let viaje = [
        ("Ciervo Sagrado", 1101, 500, "Un ciervo blanco de astas doradas, con un manto de hojas."),
        ("Lobo de la Escarcha", 1103, 500, "Un lobo gigante con cristales de hielo en el lomo."),
        ("Grifo Real", 1105, 600, "Cabeza de águila, cuerpo de león y las alas plegadas."),
        ("Pesadilla", 1107, 600, "Un caballo negro con la crin y los cascos en llamas."),
        ("Draco", 1109, 700, "Un dragón sin alas, con cuernos y montura de cuero."),
        ("Barco Pirata", 1151, 400, "Velas negras con una calavera y un mascarón de oro."),
        ("Barca del Cisne", 1152, 400, "Una barca blanca con cuello de cisne y corona."),
        ("Navío Élfico", 1153, 500, "Casco de plata, velas de hoja y un cristal en la proa."),
        ("Barco Fantasma", 1154, 500, "Un casco podrido, velas rotas y fuego verde."),
        ("Barco Dragón", 1155, 600, "Casco de escamas de jade, cabeza de dragón y vela roja."),
    ];
    let viaje = viaje.into_iter().enumerate().map(|(i, (nombre, cuerpo, precio, texto))| {
        let t = if cuerpo < 1150 { tipo::MONTURA } else { tipo::BARCA };
        Producto { icono: 46001 + i as i32, aspecto: as_(cuerpo, 0, 0, 0), ..p(340 + i as i16, t, nombre, texto, precio) }
    });
    let premium = [("Pegaso", 1121), ("Tigre de la Tormenta", 1123), ("Behemot de Lava", 1125), ("Dragón de Hueso", 1127), ("Leviatán", 1171), ("Galera del Sol", 1172), ("Barco de Hielo", 1173), ("Barco Infernal", 1174)];
    let premium = premium.into_iter().enumerate().map(|(i, (nombre, cuerpo))| {
        let (t, precio, texto) = if cuerpo < 1150 { (tipo::MONTURA, 1000, "Corre apenas más que la montura que uses: hasta un 4 %.") } else { (tipo::BARCA, 800, "Navega un 5 % más rápido que las otras.") };
        Producto { icono: 46011 + i as i32, aspecto: as_(cuerpo, 0, 0, 0), ..p(356 + i as i16, t, nombre, texto, precio) }
    });
    // Las de `tools/graficos_nuevos/variantes_armas.py`.
    let garveloth = ["del Último Huevo", "del Colmillo", "del Árbol Caído", "del Eclipse"].into_iter().enumerate().map(|(i, nombre)| Producto {
        icono: 77334 + 27 * i as i32,
        sobre: vec!["Báculo de Garveloth".into()],
        aspecto: as_(0, 1475 + i as i16, 0, 0),
        ..p(674 + i as i16, tipo::ARMA, &format!("Báculo de Garveloth {nombre}"), "Otro dibujo y otro efecto de fondo.", 300)
    });
    let mut productos = vec![
        Producto { destacado: true, antes: 1100, incluye: vec![2, 4, 5, 6], dias: 12, icono: 12810, aspecto: as_(542, 65, 58, 62), ..p(1, tipo::CONJUNTO, "Conjunto del Cuervo", "La armadura, la espada, el escudo y el yelmo.", 900) },
        Producto { clase: 1, estado: estado::YA_LO_TIENE, motivo: "Ya es de tu cuenta.".into(), ..pieza(2, tipo::ARMADURA, "Armadura del Cuervo", 12811, as_(542, 0, 0, 0)) },
        Producto { clase: 2, ..pieza(3, tipo::ARMADURA, "Manto del Cuervo", 12812, as_(544, 0, 0, 0)) },
        Producto { clase: 1, ..pieza(4, tipo::ARMA, "Espada del Cuervo", 12813, as_(0, 65, 0, 0)) },
        pieza(5, tipo::ESCUDO, "Escudo del Cuervo", 12818, as_(0, 0, 58, 0)),
        Producto { clase: 1, ..pieza(6, tipo::CASCO, "Yelmo del Cuervo", 12816, as_(0, 0, 0, 62)) },
        Producto { clase: 6, ..pieza(7, tipo::ARMA, "Báculo del Cuervo", 12814, as_(0, 66, 0, 0)) },
        Producto { icono: 42302, sobre: vec!["Báculo de Larzüll".into()], aspecto: as_(0, 1087, 0, 0), ..p(170, tipo::ARMA, "Báculo de Larzüll del Gran Mago", "Un zafiro enorme sobre oro trenzado.", 400) },
        Producto { clase: 5, ..pieza(8, tipo::ARMA, "Daga del Cuervo", 12815, as_(0, 67, 0, 0)) },
        Producto { icono: 44001, sobre: vec!["Túnica de Druida".into(), "Túnica de Druida (Bajos)".into()], aspecto: as_(1001, 0, 0, 0), ..p(219, tipo::ARMADURA, "Túnica del Bosque Encantado", "Seda esmeralda, hombreras de hojas vivas y una joya de ámbar.", 450) },
        Producto { icono: 44009, antes: 1050, incluye: vec![2, 5, 6], aspecto: as_(1017, 0, 1001, 1001), ..p(300, tipo::CONJUNTO, "Conjunto del León Carmesí", "La armadura, el yelmo y el escudo.", 840) },
        Producto { clase: 2, ..pieza(9, tipo::CASCO, "Capucha del Cuervo", 12817, as_(0, 0, 0, 63)) },
        Producto { antes: 900, incluye: vec![3, 7, 9], icono: 12812, aspecto: as_(544, 66, 0, 63), ..p(10, tipo::CONJUNTO, "Conjunto del Cuervo Sabio", "El manto, el báculo y la capucha.", 750) },
        Producto { icono: 15558, ..p(26, tipo::COLGANTE, "Colgante del Vampiro", "Te devuelve en vida el 3 % del daño que les hacés a las criaturas. No funciona contra los jefes.", 1200) },
        Producto { clase: nivel_cara::LIBRE, ..p(20, tipo::CABEZA, "Cambio de cabeza", "Elegís otra de las caras de siempre, de tu raza y tu género. Es para este personaje.", 100) },
        Producto { clase: nivel_cara::PREMIUM, antes: 250, ..p(11, tipo::CABEZA, "Cara de Premium", "Una cara dibujada para el juego, de tu raza y tu género. Con Premium es gratis. Es para este personaje.", 0) },
        Producto { clase: nivel_cara::TIENDA, destacado: true, ..p(12, tipo::CABEZA, "Cara de la tienda", "Las caras más trabajadas: las de mago, asesino y nigromante. Sólo se consiguen acá. Es para este personaje.", 400) },
        Producto { icono: 17475, ..p(778, tipo::MANUAL, "Manual de Experiencia III", "Las criaturas te dan 25 % más de experiencia durante 10 horas de caza. Te quedan 7 h 30 min.", 1000) },
        Producto { icono: 26195, destacado: true, ..p(13, tipo::PREMIUM, "Premium", "30 días para toda la cuenta: las caras de Premium son gratis, al crear un personaje y al cambiarla, y cada semana recibís 75 créditos (300 en total).", 500) },
        p(21, tipo::GENERO, "Cambio de género", "Este personaje cambia de género y elegís su cabeza nueva. Si alguna prenda no le sirve, vuelve al inventario.", 300),
        Producto { icono: 12819, ..p(22, tipo::NOMBRE, "Cambio de nombre", "Este personaje pasa a llamarse como quieras. Se puede una vez cada 30 días y el nombre viejo te queda reservado 90 días.", 500) },
        p(30, tipo::FOTO, "Personaje con tu foto", "Dibujamos la cabeza de este personaje y su retrato con una foto tuya. Elegí la foto, mirá cómo queda y ponétela.", 600),
        Producto { icono: 12821, ..p(24, tipo::BOVEDA, "Pestaña de bóveda", "40 lugares más en la bóveda de todos los personajes de tu cuenta. Se pueden comprar dos.", 400) },
    ];
    productos.extend(viaje.chain(premium).chain(garveloth));
    let c = |id, nombre: &str, precio, devuelta, horas| Compra { id, fecha: "27/12 18:40".into(), nombre: nombre.into(), personaje: "Rustico".into(), precio, devuelta, horas };
    let d = Tienda {
        abrir: true,
        comprados: 0,
        regalo: 1450,
        productos,
        mios: vec![Mio { producto: 2, puesto: true }],
        compras: vec![c(14, "Armadura del Cuervo", 500, false, 0), c(12, "Escudo del Cuervo", 200, false, 19), c(9, "Espada del Cuervo", 200, true, 0)],
    };
    app.v.tienda = None;
    let colores = |p: &Producto| {
        let (suyo, conjunto) = (p.estado == estado::YA_LO_TIENE, p.tipo == tipo::CONJUNTO);
        Colores { producto: p.id, uno: if conjunto { 0 } else { p.precio / 4 }, todos: p.precio * 3 / 4 + if suyo { 0 } else { p.precio }, tiene: if suyo { 0x12 } else { 0 } }
    };
    app.colores_tienda = (false, d.productos.iter().filter(|p| es_aspecto(p.tipo)).map(|p| (p.id, colores(p))).collect());
    app.recibir_tienda(d);
    if let Some(arg) = arg.strip_prefix("cofre") {
        let p = crate::cofre::demo(app, arg);
        if let Some(v) = app.v.tienda.as_mut() {
            (v.con_cofre, v.pregunta) = (true, p.map(Pregunta::Cofre));
            v.ir_a(Solapa::Cofre);
        }
        return;
    }
    let mut a = arg.split_whitespace().filter_map(|x| x.parse::<usize>().ok());
    if let (Some(v), Some(s)) = (app.v.tienda.as_mut(), a.next()) {
        v.ir_a(SOLAPAS[s.min(SOLAPAS.len() - 1)].0);
        if let Some(id) = a.next() {
            v.sel = Some(id as i16);
            if v.solapa == Solapa::Aspectos {
                v.mostrar(id as i16);
            }
        }
        (v.color, v.color_de) = (a.next().filter(|&c| c < tinte::NOMBRES.len()).unwrap_or(0) as u8, v.sel);
        if a.next().is_some() {
            v.pregunta = v.sel.and_then(|id| v.d.producto(id)).map(|p| {
                let o = opciones(p, app.colores_tienda.1.get(&p.id), v.color).pop();
                Pregunta::Comprar { producto: p.id, opcion: o.unwrap_or(Opcion { que: String::new(), precio: p.precio, dato: "Ana Paz".into() }) }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prod(id: i16, t: u8) -> Producto {
        Producto { id, tipo: t, nombre: "X".into(), precio: 500, dias: -1, ..Default::default() }
    }

    /// El arma y la ropa, y lo demás vacío.
    fn de_a_pie(puesto: [&str; 2]) -> Puesto {
        std::array::from_fn(|i| puesto.get(i).map_or(String::new(), |x| x.to_string()))
    }

    #[test]
    fn cada_producto_en_su_solapa() {
        let t = Tienda { productos: vec![prod(1, tipo::ARMA), prod(2, tipo::NOMBRE), prod(3, tipo::BOVEDA)], ..Default::default() };
        assert_eq!(solapas(&t, false).iter().map(|s| s.1).collect::<Vec<_>>(), ["Aspectos", "Tu cara", "Comodidad", "Mis cosas"]);
        // Todos los tipos entran en una y sólo una, sin contar destacados.
        for n in tipo::ARMADURA..=tipo::MANUAL {
            let en = [Solapa::Aspectos, Solapa::Mejoras, Solapa::Cara, Solapa::Comodidad].into_iter().filter(|&s| va_en(&prod(1, n), s)).count();
            assert_eq!(en, 1, "tipo {n}");
        }
        assert!(va_en(&Producto { antes: 700, ..prod(1, tipo::ARMA) }, Solapa::Destacados));
        assert!(!va_en(&Producto { destacado: true, estado: estado::YA_LO_TIENE, ..prod(1, tipo::ARMA) }, Solapa::Destacados));
        // P-336: la del cofre, sólo si hay uno.
        assert_eq!(solapas(&t, true).iter().map(|s| s.1).collect::<Vec<_>>(), ["Aspectos", "Cofre", "Tu cara", "Comodidad", "Mis cosas"]);
        // Mirándolo, que lleguen los datos de la tienda no cambia de solapa.
        let mut v = VTienda::nueva(t.clone());
        v.con_cofre = true;
        v.ir_a(Solapa::Cofre);
        v.al_dia(t);
        assert!(v.solapa == Solapa::Cofre && v.sel.is_none());
        v.con_cofre = false;
        v.al_dia(Tienda::default());
        assert!(v.solapa == Solapa::Mias);
        // Sin nada a la venta queda lo propio.
        let v = VTienda::nueva(Tienda::default());
        assert!(v.solapa == Solapa::Mias && v.sel.is_none());
    }

    /// C-275: con un arma puesta, los aspectos de esa arma.
    #[test]
    fn los_aspectos_de_lo_que_lleva_puesto() {
        let p = |id, t, clase| Producto { clase, ..prod(id, t) };
        let conj = |id, incluye: &[i16]| Producto { incluye: incluye.to_vec(), ..prod(id, tipo::CONJUNTO) };
        let productos = vec![p(1, tipo::ARMA, 1), p(2, tipo::ARMA, 6), p(3, tipo::ARMADURA, 1), p(4, tipo::ARMADURA, 2), p(5, tipo::ESCUDO, 0), conj(6, &[1, 3]), conj(7, &[2, 4])];
        let mut v = VTienda::nueva(Tienda { productos, ..Default::default() });
        v.ir_a(Solapa::Aspectos);
        assert!(v.ids().is_empty() && v.sel.is_none());
        let puesto = |a: &str, b: &str| de_a_pie([a, b]);
        v.vestido(puesto("Espada de Plata", "Cota de Mallas"));
        assert_eq!((v.ids(), v.sel), (vec![1, 3, 6], Some(1)));
        v.vestido(puesto("Báculo Engarzado", "Túnica de Mago"));
        assert_eq!(v.ids(), [2, 4, 7]);
        v.vestido(puesto("Báculo Engarzado", "Cota de Mallas"));
        assert_eq!(v.ids(), [2, 3]);
        let de = |v: &VTienda, id| sobre_que(&v.d, v.d.producto(id).unwrap(), &v.puesto);
        assert_eq!(de(&v, 2), "Se ve sobre báculos: ahora, sobre tu Báculo Engarzado.");
        assert_eq!(de(&v, 1), "Se ve sólo sobre espadas: sobre tu Báculo Engarzado, no.");
        assert_eq!(de(&v, 5), "Se ve sobre escudos. Ahora no llevás nada en ese lugar.");
        // Primero el de lo que lleva puesto; el resto, del más barato al más caro (C-278).
        v.filtro = tipo::ARMA;
        assert_eq!(v.ids(), [2, 1]);
        v.vestido(puesto("", ""));
        assert_eq!(v.ids(), [1, 2]);
        v.d.productos[0].precio = 900;
        assert_eq!(v.ids(), [2, 1]);
    }

    /// C-285: un aspecto por arma.
    #[test]
    fn los_aspectos_de_un_arma() {
        let p = |id, sobre: &[&str]| Producto { sobre: sobre.iter().map(|s| s.to_string()).collect(), ..prod(id, tipo::ARMA) };
        let mut v = VTienda::nueva(Tienda { productos: vec![p(1, &["Daga", "Daga +1"]), p(2, &["Daga Curva"]), p(3, &["Kris", "Kris +1", "Kris +2"])], ..Default::default() });
        v.ir_a(Solapa::Aspectos);
        v.vestido(de_a_pie(["Daga +1", ""]));
        assert_eq!(v.ids(), [1]);
        let de = |id| sobre_que(&v.d, v.d.producto(id).unwrap(), &v.puesto);
        assert_eq!(de(1), "Se ve sobre Daga y su mejora: ahora, sobre tu Daga +1.");
        assert_eq!(de_que_objeto(&p(9, &["Coraza (Mujer)", "Coraza (Bajos)", "Coraza +1", "Coraza +1 (Bajos)"])), "Coraza y su mejora");
        assert_eq!(de(2), "Se ve sólo sobre Daga Curva. Ahora llevás Daga +1.");
        assert_eq!(clase_de(v.d.producto(3).unwrap()), "Aspecto de Kris y sus mejoras");
        v.filtro = tipo::ARMA;
        assert_eq!(v.ids(), [1, 2, 3]);
    }

    /// C-293: los colores del protocolo son los que se saben pintar, y se ve sólo lo que va sobre lo equipado.
    #[test]
    fn los_colores() {
        assert_eq!(tinte::NOMBRES.len(), ao_recursos::tinte::COLORES.len() + 1);
        let arma = |id, clase, n| Producto { clase, aspecto: Aspecto { arma: n, ..Default::default() }, ..prod(id, tipo::ARMA) };
        let unica = Producto { sobre: vec!["Espada de Plata".into()], ..arma(3, 0, 1003) };
        let mios = [1, 2, 3].map(|producto| Mio { producto, puesto: true }).to_vec();
        let mut v = VTienda::nueva(Tienda { productos: vec![unica, arma(1, 1, 60), arma(2, 6, 61)], mios, ..Default::default() });
        let colores = HashMap::from([(1, 2), (3, 5)]);
        let base = Vista { arma: 10, casco: 9, ..Default::default() };
        assert_eq!(v.con_lo_mio(base, &colores), base);
        for (puesta, arma, color) in [("Espada de Plata", 1003, 5), ("Espada Larga", 60, 2), ("Báculo Engarzado", 61, 0)] {
            v.vestido(de_a_pie([puesta, ""]));
            assert_eq!(v.con_lo_mio(base, &colores), Vista { arma, tintes: [0, color, 0, 0], ..base });
        }
        v.solapa = Solapa::Mias;
        v.mostrar(2);
        assert!(v.solapa == Solapa::Aspectos && v.sel == Some(2) && v.ids().contains(&2));
        // Ver un colgante no deja filtrada la lista de aspectos.
        v.d.productos.push(prod(26, tipo::COLGANTE));
        v.mostrar(26);
        assert!(v.solapa == Solapa::Mejoras && v.sel == Some(26));
        v.ir_a(Solapa::Aspectos);
        assert!(v.ids().contains(&2));
    }

    /// C-303: la skin como se dibujó, con el color que se está viendo o con todos; si ya es suya, los colores que faltan.
    #[test]
    fn las_formas_de_comprar_una_skin() {
        let c = Colores { producto: 1, uno: 100, todos: 700, tiene: 0 };
        let p = Producto { precio: 400, ..prod(1, tipo::ARMA) };
        let de = |p: &Producto, c: &Colores, color| opciones(p, Some(c), color).into_iter().map(|o| (o.precio, o.dato)).collect::<Vec<_>>();
        let x = |precio: i32, dato: &str| (precio, dato.to_string());
        assert_eq!(de(&p, &c, 0), [x(400, ""), x(700, "TODOS")]);
        assert_eq!(de(&p, &c, 3), [x(500, "3"), x(700, "TODOS")]);
        // Un conjunto no se vende con un solo color, y sin los precios de los colores queda la skin.
        assert_eq!(de(&p, &Colores { uno: 0, ..c }, 3), [x(400, ""), x(700, "TODOS")]);
        assert_eq!(opciones(&p, None, 3).len(), 1);
        let p = Producto { estado: estado::YA_LO_TIENE, ..p };
        let c = Colores { todos: 300, tiene: 1 << 3, ..c };
        assert_eq!((de(&p, &c, 3), de(&p, &c, 4)), (vec![x(300, "TODOS")], vec![x(100, "4"), x(300, "TODOS")]));
        // El último que falta, y con todos.
        let c = Colores { todos: 100, tiene: tinte::TODOS & !(1 << 4), ..c };
        assert_eq!((de(&p, &c, 4), de(&p, &c, 3)), (vec![x(100, "4")], vec![]));
        assert!(de(&p, &Colores { todos: 0, tiene: tinte::TODOS, ..c }, 5).is_empty());
        assert!(de(&Producto { estado: estado::NO, ..p }, &c, 4).is_empty());
    }

    /// D-633: las de montura y las de barca van juntas, y no se ven en el que está probando otra cosa.
    #[test]
    fn los_aspectos_para_viajar() {
        let p = |id, t, cuerpo| Producto { aspecto: Aspecto { cuerpo, ..Default::default() }, ..prod(id, t) };
        let mios = [1, 2].map(|producto| Mio { producto, puesto: true }).to_vec();
        let productos = vec![p(1, tipo::BARCA, 1151), p(2, tipo::MONTURA, 1101), p(3, tipo::ARMA, 0)];
        let mut v = VTienda::nueva(Tienda { productos, mios, ..Default::default() });
        v.mostrar(1);
        assert_eq!((v.filtro, v.ids()), (tipo::MONTURA, vec![2, 1]));
        v.ir_a(Solapa::Aspectos);
        v.filtro = 0;
        assert!(v.ids().is_empty());
        v.vestido(std::array::from_fn(|i| if i == 5 { "Corcel de Batalla (Altos)".into() } else { String::new() }));
        assert_eq!(v.ids(), [2]);
        let base = Vista { cuerpo: 1, cabeza: 5, casco: 9, ..Default::default() };
        assert_eq!(v.con_lo_mio(base, &HashMap::new()), base);
        assert_eq!(probar(base, v.d.producto(2).unwrap(), 3), Vista { cuerpo: 1101, tintes: [3, 0, 0, 0], jinete: 1, ..base });
        assert_eq!(probar(base, v.d.producto(1).unwrap(), 0), Vista { cuerpo: 1151, cabeza: 0, ..base });
        assert_eq!(sobre_que(&v.d, v.d.producto(1).unwrap(), &v.puesto), "Se ve mientras navegás, sobre cualquier barca.");
    }

    #[test]
    fn lo_elegido_sigue_al_actualizar() {
        let t = |ids: &[i16]| Tienda { productos: ids.iter().map(|&i| prod(i, tipo::ARMA)).collect(), ..Default::default() };
        let mut v = VTienda::nueva(t(&[1, 2, 3]));
        (v.filtro, v.sel) = (tipo::ARMA, Some(3));
        v.al_dia(t(&[2, 3]));
        assert_eq!(v.sel, Some(3));
        v.al_dia(t(&[2]));
        assert_eq!(v.sel, Some(2));
    }

    /// Si se cortó antes de la respuesta, la misma compra repite el número; otra compra, no.
    #[test]
    fn reintentar_no_cobra_dos_veces() {
        let mut a = CompraPendiente::para(None, 24, "");
        assert!((8..=40).contains(&a.pedido.len()) && a.pedido.bytes().all(|b| b.is_ascii_alphanumeric()), "{}", a.pedido);
        a.se_corto();
        let b = CompraPendiente::para(Some(&a), 24, "");
        assert!(b.pedido == a.pedido && b.en_camino);
        assert_ne!(CompraPendiente::para(Some(&a), 20, "5").pedido, a.pedido);
        assert_ne!(CompraPendiente::para(None, 24, "").pedido, a.pedido);
    }

    #[test]
    fn textos_de_la_compra() {
        let p = Producto { precio: 1500, ..prod(1, tipo::ARMADURA) };
        let o = |precio, dato: &str| Opcion { que: String::new(), precio, dato: dato.into() };
        assert_eq!(pregunta(&p, &o(1500, ""), 2000), "X por 1.500 créditos.\nTenés 2.000 y te quedan 500.\nSi no te lo ponés, lo podés devolver durante 24 horas.");
        assert!(pregunta(&p, &Opcion { que: "En color rojo".into(), ..o(1875, "1") }, 2000).starts_with("X. En color rojo por 1.875 créditos."));
        assert!(pregunta(&prod(1, tipo::NOMBRE), &o(500, "Ana Paz"), 500).starts_with("Vas a llamarte Ana Paz por 500 créditos."));
        let c = |antes, dias| cartelito(&Producto { antes, dias, ..prod(1, tipo::ARMA) });
        assert_eq!((c(0, -1), c(1000, -1), c(1000, 0), c(0, 5)), (None, Some("50 % menos".into()), Some("Último día".into()), Some("Quedan 5 días".into())));
        assert_eq!((nombre_mal("", "Ana"), nombre_mal("ana ", "Ana"), nombre_mal("Ana Paz", "Ana")), (Some("Escribí el nombre nuevo."), Some("Ya te llamás así."), None));
        assert!(nombre_mal("Ñandú", "Ana").is_some() && nombre_mal("Ana  Paz", "Ana").is_some() && nombre_mal("abcdefghijklmnopqrstu", "Ana").is_some());
    }

    #[test]
    fn el_probador_muestra_al_personaje_a_pie() {
        let v = Vista { cuerpo: 169, cabeza: 5, arma: 49, escudo: 50, casco: 54, ..Default::default() };
        assert_eq!(maniqui(v, false, 1, 1), v);
        // Muerto, en barca o montado: sin equipo y con una cabeza de su raza.
        let m = maniqui(Vista { cuerpo: 8, cabeza: CABEZA_FANTASMA, ..v }, true, 2, 2);
        assert_eq!((m.cuerpo, m.cabeza, m.arma, m.casco), (2, 170, 2, 2));
        assert_eq!(maniqui(Vista { cuerpo: 84, cabeza: 0, ..v }, false, 1, 1).cabeza, 1);
        // Montado, con la ropa que lleva; si todavía no se sabe cuál es, la de su raza.
        let montado = Vista { cuerpo: 624, arma: 2, ..v };
        assert_eq!(maniqui(Vista { jinete: 169, ..montado }, false, 1, 1), Vista { arma: 2, ..v });
        assert_eq!(maniqui(montado, false, 1, 1).casco, 2);
        // Un aspecto sólo tapa lo que cambia.
        assert_eq!(v.con(&Aspecto { cuerpo: 600, arma: 0, escudo: 0, casco: 70 }), Vista { cuerpo: 600, casco: 70, ..v });
        let mut d = SUR;
        for _ in 0..4 {
            d = girar(d, true);
        }
        assert!(d == SUR && girar(girar(NORTE, true), false) == NORTE);
    }

    #[test]
    fn beneficios() {
        let b = Beneficios::default();
        assert_eq!((b.personajes, b.pestanias(), b.atajos), (10, 1, 1));
        assert_eq!(Beneficios { boveda: 120, ..b }.pestanias(), 3);
    }
}
