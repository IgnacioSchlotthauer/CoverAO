//! El mapa y los personajes, y cómo se dibujan (`TileEngine.bas` + `clsEngineDX8.RenderScreen`).
//!
//! La vista es de 17×13 baldosas de 32 píxeles (544×416), como el cliente VB6: el personaje
//! propio queda en la baldosa (9, 7) de la vista. Las capas se dibujan en el orden del original:
//! piso (1) y capa 2; después, fila por fila, objetos, capa 3 y personajes; partículas; techos (4),
//! que se vuelven transparentes cuando el personaje está bajo techo.

use crate::particulas::Grupo;
use crate::recursos::{Anim, Recursos, VELOCIDAD_BASE};
use ao_protocol::tienda::Aspecto;
use ao_recursos::aspectos::Brillo;
use ao_recursos::tinte;
use ao_recursos::csm::Mapa;
use macroquad::prelude::*;
use std::collections::HashMap;

pub const VISTA_W: i32 = 17;
pub const VISTA_H: i32 = 13;
pub const MITAD_W: i32 = 8;
pub const MITAD_H: i32 = 6;
pub const PX_W: f32 = (VISTA_W * 32) as f32;
pub const PX_H: f32 = (VISTA_H * 32) as f32;
/// Baldosas de más que se recorren alrededor de la vista (gráficos grandes, `TileBufferSize`).
const BUFFER: i32 = 9;

/// `CASPER_HEAD`: cabeza de fantasma (personaje muerto).
pub const CABEZA_FANTASMA: i16 = 500;
/// Direcciones (`E_Heading`).
pub const NORTE: u8 = 1;
pub const ESTE: u8 = 2;
pub const SUR: u8 = 3;
pub const OESTE: u8 = 4;

pub fn delta(dir: u8) -> (i32, i32) {
    match dir {
        NORTE => (0, -1),
        ESTE => (1, 0),
        SUR => (0, 1),
        OESTE => (-1, 0),
        _ => (0, 0),
    }
}

#[derive(Clone, Default)]
pub struct ObjSuelo {
    pub anim: Anim,
    pub nombre: String,
}

#[derive(Clone, Default)]
pub struct Baldosa {
    /// Capas 1 a 4.
    pub capa: [Anim; 4],
    pub bloqueado: bool,
    pub trigger: i16,
    pub obj: Option<ObjSuelo>,
    pub personaje: i16,
    pub particula: Option<Box<Grupo>>,
}

#[derive(Clone)]
pub struct Dialogo {
    pub lineas: Vec<String>,
    pub color: Color,
    pub inicio: f64,
    pub vida_ms: f64,
    /// C-210 (P-88): cuánto lleva dibujándose (suma los ms de cada cuadro dibujado, así la
    /// prueba del mundo, que cuenta 16 ms por cuadro, sale siempre igual).
    pub edad_ms: f32,
    /// Es un número de daño o curación (`write_dano_over_head`: "37", "¡146!"): sigue subiendo
    /// despacio y se apaga al final.
    pub numero: bool,
}

#[derive(Clone, Default)]
pub struct Personaje {
    pub cuerpo: i16,
    pub cabeza: i16,
    pub casco: i16,
    pub arma: i16,
    pub escudo: i16,
    pub rumbo: u8,
    pub x: i32,
    pub y: i32,
    pub mov_x: f32,
    pub mov_y: f32,
    pub dir_x: i32,
    pub dir_y: i32,
    pub moviendo: bool,
    pub cuadro_caminar: f32,
    /// C-311: a cuántos píxeles por milisegundo termina el paso, cuándo llegó ([`Mundo::reloj`]) y hace cuánto está quieto.
    pub px_ms: f32,
    pub llego_paso: f64,
    pub quieto_ms: f32,
    pub nombre: String,
    pub criminal: u8,
    pub privilegios: u8,
    pub color_nombre: Option<Color>,
    /// C-229: color de nombre comprado o ganado en el battle; va en vez del de siempre.
    pub adorno: Option<Color>,
    /// La bandera que lleva en el battle: 0 ninguna, 1 azul, 2 roja.
    pub bandera: u8,
    pub invisible: bool,
    pub muerto: bool,
    pub fx: Option<(usize, Anim)>,
    pub particulas: Vec<Grupo>,
    pub dialogo: Option<Dialogo>,
    /// Gráficos extra (auras de armas y escudos especiales: `PonerAura`).
    pub aura: [(i32, Color); 3],
    pub alfa: f32,
    pub alfa_subiendo: bool,
    pub pie: bool,
    /// D-454 (P-89): hasta cuándo (`get_time()`) sigue paralizada (false) o inmovilizada
    /// (true) la criatura, según el último `EstadoNpc`.
    pub paralisis_hasta: Option<(f64, bool)>,
    /// D-465: insignia de los rangos 9 y 10 de facción: ejército (1 Armada, 2 Milicia, 3 Caos)
    /// y nivel (1 aura, 2 también brillo en el nombre). Ver [`insignia_aura`].
    pub insignia: (u8, u8),
    /// D-520: su aura de los mejores del battle. Ver [`aura_battle`].
    pub aura_battle: u8,
    /// D-521: su bando del battle, 1 o 2.
    pub bando: u8,
    /// D-522: el nombre de su clan del battle; vacío si no tiene.
    pub clan: String,
    /// C-243: opacidad del nombre y del clan, que se apagan si algo los tapa.
    pub nombre_alfa: (f32, f32),
    /// D-494: lo que cobra el que lo mate ("cabeza con precio" del battle); 0 sin marca.
    pub precio: i16,
    /// D-550: lo que se ve en lugar de su equipo.
    pub aspecto: Aspecto,
    /// D-553: la cara propia, en lugar de su cabeza (0: ninguna).
    pub cara: i32,
    /// D-591: el efecto de fondo de su arma. `None` (las criaturas): el del dibujo ([`poner_aura`]).
    pub brillo: Option<ao_protocol::brillo::Brillo>,
    /// D-604: el del colgante, que se ve a la vez que el del arma.
    pub brillo_colgante: ao_protocol::brillo::Brillo,
    /// D-642: su ropa y la skin que lleva encima, para cuando va montado (0, 0: no se sabe).
    pub jinete: (i16, i16),
    /// D-627: la habilidad que tiene activa.
    pub habilidad: Option<crate::habilidades::Activa>,
}

/// Un texto a dibujar encima del mundo (nombres, diálogos), en píxeles de la vista.
pub struct TextoMundo {
    pub texto: String,
    pub x: f32,
    pub y: f32,
    pub color: Color,
    pub centrado: bool,
    pub negrita: bool,
    pub tam: f32,
    /// C-206: en qué tanda se dibuja: 0 nombres, 1 clanes, 2 diálogos (ver
    /// [`Mundo::ordenar_textos`]).
    pub tanda: u8,
    /// Un gráfico chico a la izquierda (el emblema del bando, D-521).
    pub marca: Option<i32>,
    /// C-243: ancho en píxeles, lo mide [`Mundo::terminar_textos`].
    pub ancho: f32,
    /// C-266: el nombre propio y el que está bajo el mouse van encima de los que pisan.
    pub arriba: bool,
}

pub struct Mundo {
    pub mapa: i16,
    pub nombre_mapa: String,
    pub info: ao_recursos::csm::InfoMapa,
    pub baldosas: Vec<Baldosa>,
    pub personajes: HashMap<i16, Personaje>,
    pub user_char: i16,
    pub user_x: i32,
    pub user_y: i32,
    /// `AddtoUserPos` y `OffsetCounter` (desplazamiento suave de la cámara).
    pub add_x: i32,
    pub add_y: i32,
    pub off_x: f32,
    pub off_y: f32,
    /// Los píxeles que la cámara se pasó de la baldosa en el último cuadro: el paso siguiente arranca con ellos.
    sobra: f32,
    pub user_moving: bool,
    /// Multiplica la velocidad de desplazamiento del propio personaje y de la cámara: 1 a pie,
    /// [`VELOCIDAD_MONTADO`] montado (como `velocidadMontando` de V0.9). Lo fija el juego en cada
    /// cuadro con [`Mundo::fijar_velocidad_propia`].
    pub velocidad_propia: f32,
    /// D-417: multiplicador de `/VELOCIDAD` de un GM (`PaqueteExtra::VelocidadStaff`), 1 normal,
    /// de [`VELOCIDAD_STAFF_MIN`] a [`VELOCIDAD_STAFF_MAX`]. Vuelve a 1 al entrar y al cortarse.
    pub velocidad_staff: f32,
    alfa_techo: f32,
    /// C-213: gráficos del mapa que faltan adelantar, con las baldosas donde están.
    por_adelantar: Vec<(u32, Vec<(u8, u8)>)>,
    pub luces: Vec<(i16, i16, i32, u8)>,
    pub nombres: bool,
    /// C-210 (P-88): lo que dicen los personajes (diálogos, palabras mágicas, números de daño)
    /// entra subiendo y apareciendo de a poco (ver [`anim_texto`]). Lo fija la opción
    /// `juego.textos_animados`.
    pub textos_animados: bool,
    /// Mostrar cuánto le queda de parálisis a cada criatura (P-89): `juego.tiempo_paralisis`.
    pub tiempo_paralisis: bool,
    /// Mostrar lo que los demás compraron en la tienda (C-248): `juego.ver_aspectos`.
    pub ver_aspectos: bool,
    /// C-286: cada hechizo con su propio efecto (`juego.efectos_hechizos`), y los que se están viendo.
    pub efectos_hechizos: bool,
    conjuros: crate::conjuros::Conjuros,
    /// D-627: a quiénes les cambia la defensa en este cuadro: escudo o flecha, dónde y con qué opacidad.
    defensas: Vec<(bool, Vec2, f32)>,
    /// Los que hablan por voz en este momento, y con qué modo (C-238).
    pub hablan: Vec<(i16, u8)>,
    pub lluvia: bool,
    /// `SendNight`: es de noche (el mundo se oscurece de a poco, ver [`Mundo::avanzar_luz`]).
    pub noche: bool,
    /// Límites del área visible que manda el servidor (`CambioDeArea`).
    pub area: (i32, i32, i32, i32),
    pub textos: Vec<TextoMundo>,
    /// Tinte de luz (día/noche), o blanco.
    pub luz: Color,
    gotas: Vec<(f32, f32, f32)>,
    /// Los otros miembros de la party y dónde están (`PosicionesParty`, sólo servidor nuevo):
    /// se dibujan en el minimapa y en el mapa del mundo.
    pub party: Vec<ao_protocol::MiembroParty>,
    /// C-228: en una partida del battle, el color del nombre de cada uno (en mayúsculas).
    pub colores_nombre: std::collections::HashMap<String, Color>,
    /// La colina del battle: esquinas en baldosas y el color del que la tiene (C-230).
    pub zona: Option<([i32; 4], Color)>,
    /// C-258: la huella del tutorial, hasta el lugar del paso.
    pub huella: Option<crate::tutorial::Huella>,
    /// Las baldosas de este mapa que llevan a otro.
    pub salidas: Vec<(i32, i32)>,
    /// Lo que marcaron los jefes en el piso (C-242).
    pub peligros: Vec<crate::peligro::Peligro>,
    /// Dónde se dibujó el propio personaje en este cuadro (x, y, cuadro del cuerpo, paso de
    /// arma y escudo), para volver a dibujarlo semitransparente si lo tapa un árbol o un techo.
    silueta: Option<(f32, f32, usize, usize)>,
    /// C-206: gráficos de la capa 3 y techos dibujados en este cuadro (en orden), y los textos
    /// de cada personaje, para esconder los nombres tapados (ver [`alfa_nombre`]).
    capa3_dib: Vec<Tapa>,
    techos_dib: Vec<Tapa>,
    textos_pj: Vec<TextosPj>,
    /// C-243: los cuerpos dibujados en el cuadro, en orden.
    cuerpos_dib: Vec<Tapa>,
    /// C-243: nombres de criaturas y vendedores siempre a la vista; si no, sólo con el mouse
    /// encima (`juego.nombres_criaturas`).
    pub nombres_criaturas: bool,
    /// Milisegundos dibujados.
    pub reloj: f64,
    /// Cuántos gráficos de la capa 3 había dibujados al dibujar el propio personaje.
    orden_propio: usize,
}

/// C-206: un gráfico dibujado que puede tapar textos (capa 3 o techo).
struct Tapa {
    /// Rectángulo que ocupa (x, y, ancho, alto).
    rect: (f32, f32, f32, f32),
    grh: i32,
    cuadro: usize,
    x: f32,
    y: f32,
}

impl Tapa {
    fn cubre(&self, r: &Recursos, pt: (f32, f32)) -> bool {
        let (x, y, w, h) = self.rect;
        pt.0 >= x && pt.0 < x + w && pt.1 >= y && pt.1 < y + h && r.opaco(self.grh, self.cuadro, self.x, self.y, pt)
    }
}

/// C-206: los textos de un personaje en [`Mundo::textos`] (rangos) y dónde se dibujó.
struct TextosPj {
    /// Gráficos de la capa 3 dibujados antes que él: los que siguen lo pueden tapar.
    orden: usize,
    propio: bool,
    x: f32,
    y: f32,
    /// Alto de la cabeza (`HeadOffset.y`).
    hy: f32,
    nombre: (usize, usize),
    dialogo: (usize, usize),
    /// C-243 (P-160): los primeros de `nombre` que son el nombre y el clan o título (los demás,
    /// el tiempo de parálisis y el precio, no se apagan).
    lineas: usize,
    ci: i16,
    /// Lo que dice es un número de daño.
    numero: bool,
    /// Cuerpos dibujados hasta él inclusive: los que siguen lo pueden tapar.
    cuerpo: usize,
}

/// C-206 (P-19): opacidad del nombre (y clan) de un personaje según lo que lo tapa, como en el
/// cliente viejo, donde el nombre se dibuja junto con el personaje y le pasan por encima la
/// capa 3 de las filas de más abajo (paredes, frentes de casas, árboles) y los techos:
/// - el propio nombre se ve siempre (como la silueta del propio personaje, C-142: uno no se
///   pierde detrás de una casa o un árbol);
/// - tapado por la capa 3 dibujada después: no se ve;
/// - tapado por un techo: se apaga junto con el techo (al entrar a una casa los techos se
///   vuelven transparentes y los nombres de adentro aparecen de a poco).
pub fn alfa_nombre(propio: bool, tras_capa3: bool, bajo_techo: bool, alfa_techo: f32) -> f32 {
    if propio {
        1.0
    } else if tras_capa3 {
        0.0
    } else if bajo_techo {
        1.0 - (alfa_techo / 255.0).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// C-206 (P-19): opacidad de lo que dice un personaje. En el viejo los diálogos se dibujan
/// después de la capa 3 y antes de los techos: sólo los tapa un techo.
pub fn alfa_dialogo(propio: bool, bajo_techo: bool, alfa_techo: f32) -> f32 {
    alfa_nombre(propio, false, bajo_techo, alfa_techo)
}

/// C-206 (P-19): un texto se da por tapado si lo están al menos 2 de sus 3 puntos (izquierda,
/// centro y derecha): el texto no se puede tapar a medias como en el viejo.
pub fn texto_tapado(puntos_tapados: usize) -> bool {
    puntos_tapados >= 2
}

/// C-244 (P-162): alto en píxeles desde el que un gráfico de la capa 3 es una construcción o un árbol y
/// tapa los nombres. Los muebles bajos (el mostrador de los vendedores, una mesa) no los tapan.
const ALTO_TAPA_NOMBRES: f32 = 60.0;

/// Puntos de un texto centrado en `cx` a la altura `y` que se miran para saber si está tapado.
fn puntos_texto(cx: f32, y: f32) -> [(f32, f32); 3] {
    [(cx - 18.0, y), (cx, y), (cx + 18.0, y)]
}

/// C-210 (P-88): cuánto tarda un texto sobre la cabeza en entrar (subir y aparecer).
pub const ENTRADA_TEXTO_MS: f32 = 200.0;
/// C-210: cuántos píxeles más abajo arranca un texto que entra.
pub const SUBIDA_TEXTO_PX: f32 = 10.0;
/// C-210: lo que sigue subiendo un número de daño, en píxeles por segundo.
pub const SUBIDA_NUMERO_PX_S: f32 = 4.0;
/// C-210: en cuánto se apaga un número de daño al final de su vida.
pub const SALIDA_NUMERO_MS: f32 = 500.0;

/// C-210 (P-88): desplazamiento vertical (positivo = más abajo) y opacidad de un texto sobre
/// la cabeza que lleva `edad_ms` dibujándose y al que le quedan `restante_ms` de vida.
/// Entra en [`ENTRADA_TEXTO_MS`] desde [`SUBIDA_TEXTO_PX`] más abajo, frenando al llegar
/// (cúbica de salida) y apareciendo a la par. Un número de daño (`numero`) además sigue
/// subiendo despacio y se apaga en los últimos [`SALIDA_NUMERO_MS`].
pub fn anim_texto(edad_ms: f32, restante_ms: f32, numero: bool) -> (f32, f32) {
    let t = (edad_ms / ENTRADA_TEXTO_MS).clamp(0.0, 1.0);
    let e = 1.0 - (1.0 - t).powi(3);
    let mut dy = SUBIDA_TEXTO_PX * (1.0 - e);
    let mut alfa = 1.0 - (1.0 - t) * (1.0 - t);
    if numero {
        dy -= SUBIDA_NUMERO_PX_S * edad_ms.max(0.0) / 1000.0;
        alfa *= (restante_ms / SALIDA_NUMERO_MS).clamp(0.0, 1.0);
    }
    (dy, alfa)
}

/// C-210: un texto sobre la cabeza que es sólo un número de daño o curación ("37", "¡146!",
/// "-12", "+30").
pub fn es_numero_dano(texto: &str) -> bool {
    let t = texto.trim().trim_matches(['¡', '!', '-', '+']);
    !t.is_empty() && t.chars().all(|c| c.is_ascii_digit())
}

/// Gráfico de la fogata encendida (`HayFogata`: `ObjGrh.GrhIndex = 1521`).
pub const GRH_FOGATA: i32 = 1521;

/// Opacidad del propio personaje dibujado otra vez encima de los árboles y techos que lo
/// tapan (C-142).
const ALFA_SILUETA: f32 = 0.55;

pub fn en_mapa(x: i32, y: i32) -> bool {
    (1..=100).contains(&x) && (1..=100).contains(&y)
}

/// Tinte del mundo de noche (`m_Color_Noche` de `clsMeteorologic.cls`: 170, 170, 170).
pub const LUZ_NOCHE: f32 = 170.0 / 255.0;

fn idx(x: i32, y: i32) -> usize {
    ((y - 1) * 100 + (x - 1)) as usize
}

/// Colores del nombre sobre los personajes, por facción.
///
/// El servidor manda la facción en `CharacterCreate.privileges` y en
/// `CharStatus.priv_` (`UserTypeColor` del VB6). Para cambiar un color basta
/// con tocar esta tabla: (código que manda el servidor, facción, R, G, B).
pub const COLORES_NOMBRE: [(u8, &str, u8, u8, u8); 9] = [
    (1, "Renegado", 135, 135, 135),
    (2, "Ciudadano imperial", 70, 130, 255),
    (6, "Armada Real", 70, 130, 255),
    (3, "Fuerzas del Caos", 230, 30, 30),
    (4, "Milicia / República", 255, 140, 0),
    (5, "Staff (GM)", 232, 225, 0),
    // NPC de ciudades por facción (el servidor manda el código de usuario + 10).
    (NPC_REAL, "NPC de la Sagrada Orden", 70, 130, 255),
    (NPC_CAOS, "NPC del Caos", 230, 30, 30),
    (NPC_MILICIA, "NPC de la Milicia", 255, 140, 0),
];

pub const NPC_REAL: u8 = 12;
pub const NPC_CAOS: u8 = 13;
pub const NPC_MILICIA: u8 = 14;

/// Código de los GM en `privileges`.
pub const PRIV_STAFF: u8 = 5;

pub fn es_staff(p: u8) -> bool {
    p == PRIV_STAFF
}

/// ¿El código de `privileges` es de un NPC (0 o uno de los colores de NPC de ciudad)?
pub fn es_codigo_npc(p: u8) -> bool {
    p == 0 || (NPC_REAL..=NPC_MILICIA).contains(&p)
}

/// Código de renegado (gris), usado cuando `UpdateTagAndStatus` avisa que el
/// personaje pasó a ser criminal.
pub const PRIV_RENEGADO: u8 = 1;

/// Color de nombre según el código de facción que manda el servidor.
pub fn color_faccion(p: u8) -> Option<Color> {
    COLORES_NOMBRE
        .iter()
        .find(|c| c.0 == p)
        .map(|&(_, _, r, g, b)| Color::from_rgba(r, g, b, 255))
}

/// Código de facción a usar tras un `UpdateTagAndStatus`: el servidor sólo
/// dice si es renegado o no. Si pasó a renegado y era ciudadano, armada o
/// miliciano, queda gris; si dejó de serlo y figuraba renegado, se deja como
/// está hasta que llegue el `CharStatus` con la facción real.
pub fn priv_tras_estado(actual: u8, criminal: bool) -> u8 {
    if criminal && matches!(actual, 2 | 4 | 6) {
        PRIV_RENEGADO
    } else {
        actual
    }
}

/// C-213: los `Graficos/<n>.bmp` que usa el mapa (todos los cuadros de cada capa) y en qué
/// baldosas.
fn graficos_del_mapa(g: &ao_recursos::indices::Graficos, bs: &[Baldosa]) -> Vec<(u32, Vec<(u8, u8)>)> {
    let mut m: std::collections::BTreeMap<u32, Vec<(u8, u8)>> = Default::default();
    for (i, b) in bs.iter().enumerate() {
        let pos = ((i % 100) as u8 + 1, (i / 100) as u8 + 1);
        for a in &b.capa {
            for c in 0..g.get(a.grh).map_or(0, |x| x.frames.len()) {
                if let Some(x) = g.cuadro(a.grh, c) {
                    let v = m.entry(x.archivo).or_default();
                    if v.last() != Some(&pos) {
                        v.push(pos);
                    }
                }
            }
        }
    }
    m.into_iter().collect()
}

impl Mundo {
    pub fn new() -> Mundo {
        Mundo {
            mapa: 0,
            nombre_mapa: String::new(),
            info: Default::default(),
            baldosas: vec![Baldosa::default(); 10000],
            personajes: HashMap::new(),
            user_char: 0,
            user_x: 50,
            user_y: 50,
            add_x: 0,
            add_y: 0,
            off_x: 0.0,
            off_y: 0.0,
            sobra: 0.0,
            user_moving: false,
            velocidad_propia: 1.0,
            velocidad_staff: 1.0,
            party: Vec::new(),
            alfa_techo: 255.0,
            por_adelantar: Vec::new(),
            colores_nombre: Default::default(),
            zona: None,
            huella: None,
            salidas: Vec::new(),
            peligros: Vec::new(),
            silueta: None,
            capa3_dib: Vec::new(),
            techos_dib: Vec::new(),
            textos_pj: Vec::new(),
            cuerpos_dib: Vec::new(),
            nombres_criaturas: true,
            reloj: 0.0,
            orden_propio: 0,
            luces: Vec::new(),
            nombres: true,
            textos_animados: true,
            tiempo_paralisis: true,
            ver_aspectos: true,
            efectos_hechizos: true,
            conjuros: Default::default(),
            defensas: Vec::new(),
            hablan: Vec::new(),
            lluvia: false,
            noche: false,
            area: (1, 100, 1, 100),
            textos: Vec::new(),
            luz: WHITE,
            gotas: Vec::new(),
        }
    }

    pub fn b(&self, x: i32, y: i32) -> Option<&Baldosa> {
        if en_mapa(x, y) {
            self.baldosas.get(idx(x, y))
        } else {
            None
        }
    }

    pub fn bm(&mut self, x: i32, y: i32) -> Option<&mut Baldosa> {
        if en_mapa(x, y) {
            self.baldosas.get_mut(idx(x, y))
        } else {
            None
        }
    }

    /// `SwitchMap`: carga `Recursos/mapa<n>.csm`.
    pub fn cargar_mapa(&mut self, r: &mut Recursos, n: i16) -> Result<(), String> {
        let ruta = ao_recursos::buscar(&r.dir, &format!("Recursos/mapa{n}.csm"));
        let b = std::fs::read(&ruta).map_err(|e| format!("No se encontró el mapa {n} ({e})."))?;
        let m = Mapa::leer(&b).map_err(|e| format!("El mapa {n} está dañado: {e}"))?;
        r.liberar_texturas_si_hace_falta();
        self.personajes.clear();
        self.conjuros.limpiar();
        let mut bs = vec![Baldosa::default(); 10000];
        let (ancho, x0, y0) = (m.ancho(), m.tam[1] as i32, m.tam[3] as i32);
        for (i, &g) in m.l1.iter().enumerate() {
            let x = x0 + (i % ancho) as i32;
            let y = y0 + (i / ancho) as i32;
            if g > 0 && en_mapa(x, y) {
                bs[idx(x, y)].capa[0] = Anim::nueva(r, g);
            }
        }
        for &(x, y) in &m.bloqueos {
            if en_mapa(x as i32, y as i32) {
                bs[idx(x as i32, y as i32)].bloqueado = true;
            }
        }
        for k in 0..3 {
            for &(x, y, g) in &m.capas[k] {
                if en_mapa(x as i32, y as i32) {
                    bs[idx(x as i32, y as i32)].capa[k + 1] = Anim::nueva(r, g);
                }
            }
        }
        for &(x, y, t) in &m.triggers {
            if en_mapa(x as i32, y as i32) {
                bs[idx(x as i32, y as i32)].trigger = t;
            }
        }
        for &(x, y, p) in &m.particulas {
            if en_mapa(x as i32, y as i32) && p > 0 {
                bs[idx(x as i32, y as i32)].particula =
                    Grupo::nuevo(r, p as usize, 0).map(Box::new);
            }
        }
        self.por_adelantar = graficos_del_mapa(&r.graficos, &bs);
        self.baldosas = bs;
        self.luces = m.luces.clone();
        self.info = m.info.clone();
        self.salidas = m.salidas.iter().map(|s| (s.0 as i32, s.1 as i32)).collect();
        self.mapa = n;
        Ok(())
    }

    /// C-213: adelanta de a poco (en otro hilo) los gráficos del mapa, primero los más cercanos al
    /// personaje, para que caminar por una zona nueva o abrir el mapa del lugar no trabe.
    pub fn adelantar_graficos(&mut self, r: &mut Recursos) {
        if !r.recibir_adelanto() || self.por_adelantar.is_empty() {
            return;
        }
        self.por_adelantar.retain(|(n, _)| !r.cargado(*n));
        let (ux, uy) = (self.user_x, self.user_y);
        let lejos = |v: &[(u8, u8)]| v.iter().map(|&(x, y)| (x as i32 - ux).abs().max((y as i32 - uy).abs())).min();
        let mejor = (0..self.por_adelantar.len()).min_by_key(|&i| lejos(&self.por_adelantar[i].1));
        if let Some(i) = mejor {
            let (n, _) = self.por_adelantar.swap_remove(i);
            r.adelantar(n);
        }
    }

    /// ¿Hay techo sobre la posición del personaje? (`bTecho`).
    pub fn bajo_techo(&self) -> bool {
        self.techo_en(self.user_x, self.user_y)
    }

    /// ¿La baldosa (x, y) está bajo un techo? (los triggers que usa `bTecho`).
    pub fn techo_en(&self, x: i32, y: i32) -> bool {
        self.b(x, y)
            .map(|b| matches!(b.trigger, 1 | 2 | 4 | 7) || b.trigger >= 20)
            .unwrap_or(false)
    }

    /// `HayFogata`: distancia (en baldosas) a una fogata (el objeto con el gráfico 1521) a
    /// 8 baldosas o menos a los costados y 6 arriba o abajo del personaje.
    pub fn fogata_cerca(&self) -> Option<i32> {
        let (ux, uy) = (self.user_x, self.user_y);
        let mut mejor: Option<i32> = None;
        for y in (uy - 6)..=(uy + 6) {
            for x in (ux - 8)..=(ux + 8) {
                if self
                    .b(x, y)
                    .and_then(|b| b.obj.as_ref())
                    .is_some_and(|o| o.anim.grh == GRH_FOGATA)
                {
                    let d = (x - ux).abs().max((y - uy).abs());
                    mejor = Some(mejor.map_or(d, |m| m.min(d)));
                }
            }
        }
        mejor
    }

    /// `HayAgua`.
    pub fn hay_agua(&self, x: i32, y: i32) -> bool {
        self.b(x, y)
            .map(|b| {
                let g = b.capa[0].grh;
                ((1505..=1520).contains(&g)
                    || (5665..=5680).contains(&g)
                    || (13547..=13562).contains(&g))
                    && b.capa[1].grh == 0
            })
            .unwrap_or(false)
    }

    /// Lleva el tinte del mundo hacia el de la noche o el del día en un segundo y medio.
    pub fn avanzar_luz(&mut self, ms: f32) {
        let objetivo = if self.noche { LUZ_NOCHE } else { 1.0 };
        let paso = (1.0 - LUZ_NOCHE) * ms.max(0.0) / 1500.0;
        let v = self.luz.r;
        let v = if v < objetivo {
            (v + paso).min(objetivo)
        } else {
            (v - paso).max(objetivo)
        };
        self.luz = Color::new(v, v, v, 1.0);
    }

    /// `LegalPos` (TileEngine.bas:660-690): libre y, a pie en tierra o navegando en el agua.
    ///
    /// `cruza_costa` (navegando, o con un barco en el inventario): el paso de la tierra al agua
    /// o del agua a la tierra se manda igual y decide el servidor, que sube o baja del barco
    /// solo (D-284) o devuelve `PosUpdate` si no puede.
    ///
    /// Montado ya no se frena nada: el servidor baja de la montura al entrar bajo techo
    /// (trigger ≥ 20) o a un dungeon (D-286) y no rechaza esos pasos. Antes el cliente no dejaba
    /// pasar a las baldosas con trigger 1, 2, 4 o ≥ 20 (`LegalPos` de V0.9).
    pub fn posicion_legal(&self, x: i32, y: i32, navegando: bool, cruza_costa: bool) -> bool {
        let Some(b) = self.b(x, y) else { return false };
        if b.bloqueado || b.personaje > 0 {
            return false;
        }
        cruza_costa || navegando == self.hay_agua(x, y)
    }

    // ---------- Personajes ----------

    /// `MakeChar`.
    #[allow(clippy::too_many_arguments)]
    pub fn crear_personaje(
        &mut self,
        r: &Recursos,
        ci: i16,
        cuerpo: i16,
        cabeza: i16,
        rumbo: u8,
        x: i32,
        y: i32,
        arma: i16,
        escudo: i16,
        casco: i16,
    ) {
        if let Some(viejo) = self.personajes.get(&ci) {
            let (ox, oy) = (viejo.x, viejo.y);
            if let Some(b) = self.bm(ox, oy) {
                if b.personaje == ci {
                    b.personaje = 0;
                }
            }
        }
        let p = self.personajes.entry(ci).or_default();
        p.cuerpo = cuerpo;
        p.cabeza = cabeza;
        p.arma = if arma == 0 { 2 } else { arma };
        p.escudo = if escudo == 0 { 2 } else { escudo };
        p.casco = if casco == 0 { 2 } else { casco };
        p.rumbo = if (1..=4).contains(&rumbo) { rumbo } else { SUR };
        p.moviendo = false;
        p.mov_x = 0.0;
        p.mov_y = 0.0;
        p.x = x;
        p.y = y;
        p.muerto = cabeza == CABEZA_FANTASMA;
        p.insignia = (0, 0);
        (p.aura_battle, p.bando) = (0, 0);
        p.clan.clear();
        p.precio = 0;
        p.aspecto = Aspecto::default();
        p.cara = 0;
        p.brillo = None;
        p.jinete = (0, 0);
        p.habilidad = None;
        if let Some(c) = color_faccion(p.privilegios) {
            p.color_nombre = Some(c);
        }
        poner_aura(r, p);
        if let Some(b) = self.bm(x, y) {
            b.personaje = ci;
        }
    }

    /// `EraseChar`.
    pub fn borrar_personaje(&mut self, ci: i16) {
        if let Some(p) = self.personajes.remove(&ci) {
            if let Some(b) = self.bm(p.x, p.y) {
                if b.personaje == ci {
                    b.personaje = 0;
                }
            }
        }
    }

    /// `Char_Move_By_Pos` (movimiento que manda el servidor).
    pub fn mover_personaje_a(&mut self, ci: i16, nx: i32, ny: i32) {
        let Some(p) = self.personajes.get(&ci) else {
            return;
        };
        let (x, y) = (p.x, p.y);
        if let Some(b) = self.bm(x, y) {
            if b.personaje == ci {
                b.personaje = 0;
            }
        }
        let (ax, ay) = (nx - x, ny - y);
        let reloj = self.reloj;
        if let Some(p) = self.personajes.get_mut(&ci) {
            let mut rumbo = p.rumbo;
            if ax > 0 {
                rumbo = ESTE;
            }
            if ax < 0 {
                rumbo = OESTE;
            }
            if ay < 0 {
                rumbo = NORTE;
            }
            if ay > 0 {
                rumbo = SUR;
            }
            p.x = nx;
            p.y = ny;
            let velocidad = velocidad_cuerpo(p.cuerpo, p.aspecto.cuerpo);
            let hace = (reloj - p.llego_paso) as f32;
            ((p.mov_x, p.mov_y), p.px_ms) = crate::andar::nuevo_paso((p.mov_x, p.mov_y), (ax, ay), hace, velocidad, p.brillo.is_none());
            p.llego_paso = reloj;
            // Saltos grandes (teletransporte): sin animación.
            if ax.abs() > 1 || ay.abs() > 1 {
                p.mov_x = 0.0;
                p.mov_y = 0.0;
            }
            p.moviendo = true;
            p.rumbo = rumbo;
            p.dir_x = ax.signum();
            p.dir_y = ay.signum();
            if let Some((f, _)) = p.fx {
                if (40..=49).contains(&f) {
                    p.fx = None;
                }
            }
        }
        if let Some(b) = self.bm(nx, ny) {
            b.personaje = ci;
        }
        let (x0, x1, y0, y1) = self.area;
        if (nx < x0 || nx > x1 || ny < y0 || ny > y1) && ci != self.user_char {
            self.borrar_personaje(ci);
        }
    }

    /// `Char_Move_By_Head` (el propio personaje o `ForceCharMove`).
    pub fn mover_personaje_rumbo(&mut self, ci: i16, rumbo: u8) {
        let Some(p) = self.personajes.get(&ci) else {
            return;
        };
        let (dx, dy) = delta(rumbo);
        let (x, y) = (p.x, p.y);
        let (nx, ny) = (x + dx, y + dy);
        if let Some(b) = self.bm(x, y) {
            if b.personaje == ci {
                b.personaje = 0;
            }
        }
        if let Some(b) = self.bm(nx, ny) {
            b.personaje = ci;
        }
        let falta = 32.0 - if ci == self.user_char { self.sobra } else { 0.0 };
        if let Some(p) = self.personajes.get_mut(&ci) {
            p.x = nx;
            p.y = ny;
            p.mov_x = -falta * dx as f32;
            p.mov_y = -falta * dy as f32;
            p.moviendo = true;
            p.rumbo = rumbo;
            p.dir_x = dx;
            p.dir_y = dy;
        }
    }

    /// `MoveScreen`.
    pub fn mover_pantalla(&mut self, rumbo: u8) {
        let (dx, dy) = delta(rumbo);
        let (tx, ty) = (self.user_x + dx, self.user_y + dy);
        if !en_mapa(tx, ty) {
            return;
        }
        self.add_x = dx;
        self.add_y = dy;
        let sobra = std::mem::take(&mut self.sobra);
        self.off_x = -sobra * dx as f32;
        self.off_y = -sobra * dy as f32;
        self.user_x = tx;
        self.user_y = ty;
        self.user_moving = true;
    }

    /// `CambioDeArea`.
    pub fn cambio_de_area(&mut self, x: i32, y: i32) {
        let min_x = (x / 9 - 1) * 9;
        let min_y = (y / 9 - 1) * 9;
        self.area = (min_x, min_x + 26, min_y, min_y + 26);
        let (x0, x1, y0, y1) = self.area;
        let fuera: Vec<i16> = self
            .personajes
            .iter()
            .filter(|(&ci, p)| {
                ci != self.user_char && (p.x < x0 || p.x > x1 || p.y < y0 || p.y > y1)
            })
            .map(|(&ci, _)| ci)
            .collect();
        for ci in fuera {
            self.borrar_personaje(ci);
        }
        for yy in 1..=100 {
            for xx in 1..=100 {
                if xx < x0 || xx > x1 || yy < y0 || yy > y1 {
                    self.baldosas[idx(xx, yy)].obj = None;
                }
            }
        }
    }

    /// `SetCharacterFx`.
    pub fn poner_fx(&mut self, r: &Recursos, ci: i16, fx: i16, vueltas: i16) {
        let Some(p) = self.personajes.get_mut(&ci) else {
            return;
        };
        if fx <= 0 {
            p.fx = None;
            return;
        }
        let Some(d) = r.fxs.get(fx as usize) else {
            return;
        };
        let mut a = Anim::nueva(r, d.animacion as i32);
        a.vueltas = vueltas as i32;
        a.iniciada = r.cuadros(d.animacion as i32) > 1;
        p.fx = Some((fx as usize, a));
    }

    /// `CharParticleCreate`.
    pub fn poner_particula(&mut self, r: &Recursos, ci: i16, particula: i16) {
        if particula < 1 || particula as usize >= r.streams.len() {
            return;
        }
        let Some(p) = self.personajes.get_mut(&ci) else { return };
        if let Some(g) = crate::particulas::Grupo::nuevo(r, particula as usize, 0) {
            p.particulas.retain(|x| x.tipo != particula as usize);
            p.particulas.push(g);
        }
    }

    /// C-286: un hechizo que se ve. El que no tiene efecto propio, o con la opción apagada, con el `fx` y la
    /// `particula` de siempre.
    pub fn conjurar(&mut self, r: &Recursos, a: &crate::conjuros::Aviso, fx: i16, particula: i16) {
        match crate::conjuros::efecto_de(a.hechizo).filter(|_| self.efectos_hechizos) {
            Some(e) => {
                if let Some(c) = crate::conjuros::Conjuro::nuevo(e, a, &self.personajes, get_time()) {
                    self.conjuros.sumar(c);
                }
            }
            None => {
                if fx > 0 {
                    self.poner_fx(r, a.hacia, fx, a.vueltas);
                }
                self.poner_particula(r, a.hacia, particula);
            }
        }
    }

    pub fn decir(&mut self, ci: i16, texto: &str, color: Color) {
        let Some(p) = self.personajes.get_mut(&ci) else {
            return;
        };
        let lineas = partir_dialogo(texto);
        p.dialogo = Some(Dialogo {
            lineas,
            color,
            inicio: get_time(),
            vida_ms: 5000.0 + 100.0 * texto.chars().count() as f64,
            edad_ms: 0.0,
            numero: es_numero_dano(texto),
        });
    }

    // ---------- Dibujo ----------

    /// Fija [`Mundo::velocidad_propia`]: `v` es la de su montura o su barca
    /// ([`velocidad_cuerpo`]), nunca más que [`VELOCIDAD_MAXIMA`]; por encima, el multiplicador
    /// de `/VELOCIDAD` del staff (D-417).
    pub fn fijar_velocidad_propia(&mut self, v: f32) {
        let staff = self
            .velocidad_staff
            .clamp(VELOCIDAD_STAFF_MIN, VELOCIDAD_STAFF_MAX);
        self.velocidad_propia = v.clamp(1.0, VELOCIDAD_MAXIMA) * staff;
    }

    /// D-417: fija el multiplicador de `/VELOCIDAD` (en centésimas, como lo manda el servidor).
    pub fn fijar_velocidad_staff(&mut self, centesimas: i16) {
        self.velocidad_staff =
            (centesimas as f32 / 100.0).clamp(VELOCIDAD_STAFF_MIN, VELOCIDAD_STAFF_MAX);
    }

    /// Avanza la cámara (`RenderScreen`, primera parte). Lo que se pasa de la baldosa queda en [`Mundo::sobra`] para el paso
    /// siguiente: si no, a 60 cuadros por segundo una montura de guerra y una común tardaban lo mismo (C-314).
    fn avanzar_camara(&mut self, ms: f32) {
        let ticks = ms * VELOCIDAD_BASE * self.velocidad_propia;
        self.sobra = 0.0;
        if self.user_moving {
            if self.add_x != 0 {
                self.off_x -= 8.0 * self.add_x as f32 * ticks;
                if self.off_x.abs() >= 32.0 {
                    self.sobra = (self.off_x.abs() - 32.0).min(SOBRA_MAXIMA);
                    self.off_x = 0.0;
                    self.add_x = 0;
                    self.user_moving = false;
                }
            }
            if self.add_y != 0 {
                self.off_y -= 8.0 * self.add_y as f32 * ticks;
                if self.off_y.abs() >= 32.0 {
                    self.sobra = (self.off_y.abs() - 32.0).min(SOBRA_MAXIMA);
                    self.off_y = 0.0;
                    self.add_y = 0;
                    self.user_moving = false;
                }
            }
            if self.add_x == 0 && self.add_y == 0 {
                self.user_moving = false;
            }
        }
    }

    /// Coordenadas de baldosa bajo un punto de la vista (en píxeles de la vista).
    pub fn baldosa_en(&self, px: f32, py: f32) -> (i32, i32) {
        let tx = self.user_x - MITAD_W + (px / 32.0).floor() as i32;
        let ty = self.user_y - MITAD_H + (py / 32.0).floor() as i32;
        (tx.clamp(1, 100), ty.clamp(1, 100))
    }

    /// La baldosa a la que va un tiro o un golpe con el mouse en ese punto: si ahí no hay nadie y se ve pasar a alguien que para
    /// el servidor ya está en la de al lado, la de él.
    pub fn blanco_en(&self, px: f32, py: f32) -> (i32, i32) {
        let (x, y) = self.baldosa_en(px, py);
        let ahi = |(a, b): (i32, i32)| a == x && (b == y || b == y + 1);
        let mut hay = self.personajes.iter().filter(|(_, p)| !p.invisible);
        if hay.clone().any(|(_, p)| ahi((p.x, p.y))) {
            return (x, y);
        }
        let dibujado = |p: &Personaje| (p.x + (p.mov_x / 32.0).round() as i32, p.y + (p.mov_y / 32.0).round() as i32);
        let pasa = hay.find(|(ci, p)| **ci != self.user_char && p.moviendo && ahi(dibujado(p)));
        pasa.map_or((x, y), |(_, p)| (p.x, p.y))
    }

    /// Dibuja el mundo en la vista actual (la cámara ya apunta a la textura de 544×416).
    pub fn dibujar(&mut self, r: &mut Recursos, ms: f32) {
        self.textos.clear();
        self.capa3_dib.clear();
        self.techos_dib.clear();
        self.textos_pj.clear();
        self.cuerpos_dib.clear();
        self.defensas.clear();
        self.reloj += ms as f64;
        self.avanzar_camara(ms);
        let tile_x = self.user_x - self.add_x;
        let tile_y = self.user_y - self.add_y;
        let off_x = self.off_x.round();
        let off_y = self.off_y.round();
        let px = |x: i32| ((x - tile_x + MITAD_W) * 32) as f32 + off_x;
        let py = |y: i32| ((y - tile_y + MITAD_H) * 32) as f32 + off_y;
        self.avanzar_luz(ms);
        let luz = self.luz;

        // Techos: se desvanecen bajo techo (5 por cada 18 ms).
        let paso = ms / 18.0 * 5.0;
        if self.bajo_techo() {
            self.alfa_techo = (self.alfa_techo - paso).max(0.0);
        } else {
            self.alfa_techo = (self.alfa_techo + paso).min(255.0);
        }

        // Capas 1 y 2.
        let t_fase = std::time::Instant::now();
        for y in (tile_y - MITAD_H - 1)..=(tile_y + MITAD_H + 1) {
            for x in (tile_x - MITAD_W - 1)..=(tile_x + MITAD_W + 1) {
                if !en_mapa(x, y) {
                    continue;
                }
                let i = idx(x, y);
                for k in 0..2 {
                    let a = &mut self.baldosas[i].capa[k];
                    if a.grh == 0 {
                        continue;
                    }
                    a.avanzar(r, ms);
                    let (g, c) = (a.grh, a.indice());
                    r.dibujar_grh(g, c, px(x), py(y), luz, k == 1);
                }
            }
        }

        // C-230: la colina del battle, marcada en el piso.
        if let Some(([x1, y1, x2, y2], c)) = self.zona {
            let (x, y, w, h) = (px(x1), py(y1), ((x2 - x1 + 1) * 32) as f32, ((y2 - y1 + 1) * 32) as f32);
            let late = 0.13 + 0.04 * (get_time() * 2.5).sin() as f32;
            draw_rectangle(x, y, w, h, Color::new(c.r, c.g, c.b, late));
            draw_rectangle_lines(x, y, w, h, 6.0, Color::new(c.r, c.g, c.b, 0.80));
        }

        if let Some(h) = &self.huella {
            h.dibujar((self.user_x, self.user_y), px, py, None);
        }

        // C-242: donde va a caer el ataque de un jefe.
        let ahora = get_time();
        self.peligros.retain(|p| !p.termino(ahora));
        for p in &self.peligros {
            p.dibujar(ahora, px, py);
        }

        // C-286: los círculos de los hechizos.
        let origen = vec2(px(0), py(0));
        self.conjuros.piso(r, &self.personajes, origen, ms);

        // Objetos, capa 3 y personajes, fila por fila. Se anotan los árboles y demás de la
        // capa 3 que se dibujan después del propio personaje (los de más abajo o a su derecha):
        // si alguno lo tapa, al final se lo vuelve a dibujar semitransparente encima (C-142).
        crate::perfil::sumar(crate::perfil::Fase::Piso, t_fase);
        let t_fase = std::time::Instant::now();
        self.silueta = None;
        let (min_y, max_y) = (
            (tile_y - MITAD_H - BUFFER).max(1),
            (tile_y + MITAD_H + BUFFER).min(100),
        );
        let (min_x, max_x) = (
            (tile_x - MITAD_W - BUFFER).max(1),
            (tile_x + MITAD_W + BUFFER).min(100),
        );
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let i = idx(x, y);
                if let Some(o) = self.baldosas[i].obj.as_mut() {
                    o.anim.avanzar(r, ms);
                    let (g, c) = (o.anim.grh, o.anim.indice());
                    r.dibujar_grh(g, c, px(x), py(y), luz, true);
                }
                let a = &mut self.baldosas[i].capa[2];
                if a.grh != 0 {
                    a.avanzar(r, ms);
                    let (g, c) = (a.grh, a.indice());
                    r.dibujar_grh(g, c, px(x), py(y), luz, true);
                    if let Some(rect) = r.rect_grh(g, px(x), py(y), true) {
                        self.capa3_dib.push(Tapa { rect, grh: g, cuadro: c, x: px(x), y: py(y) });
                    }
                }
                let ci = self.baldosas[i].personaje;
                if ci != 0 {
                    let ok = self
                        .personajes
                        .get(&ci)
                        .map(|p| p.x == x && p.y == y)
                        .unwrap_or(false);
                    if ok {
                        self.dibujar_personaje(r, ci, px(x), py(y), ms);
                    } else {
                        self.baldosas[i].personaje = 0;
                    }
                }
                // El propio se dibuja siempre, aunque la baldosa haya quedado anotada para otro.
                let yo = self.user_char;
                if ci != yo && self.personajes.get(&yo).is_some_and(|p| (p.x, p.y) == (x, y)) {
                    self.dibujar_personaje(r, yo, px(x), py(y), ms);
                }
            }
        }

        crate::perfil::sumar(crate::perfil::Fase::Personajes, t_fase);
        let t_fase = std::time::Instant::now();
        // Partículas del mapa.
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let i = idx(x, y);
                let muerto = if let Some(g) = self.baldosas[i].particula.as_mut() {
                    g.dibujar(r, (px(x) + 16.0, py(y) + 16.0), luz, ms);
                    g.muerto()
                } else {
                    false
                };
                if muerto {
                    self.baldosas[i].particula = None;
                }
            }
        }

        self.conjuros.dibujar(r, origen, luz, ms);
        for (escudo, c, alfa) in self.defensas.drain(..) {
            crate::conjuros::simbolo_defensa(r, escudo, c, alfa);
        }

        crate::perfil::sumar(crate::perfil::Fase::Particulas, t_fase);
        let t_fase = std::time::Instant::now();
        // Techos.
        let techo = Color::new(luz.r, luz.g, luz.b, self.alfa_techo / 255.0);
        if self.alfa_techo > 0.5 {
            for y in min_y..=max_y {
                for x in min_x..=max_x {
                    let a = &mut self.baldosas[idx(x, y)].capa[3];
                    if a.grh != 0 {
                        a.avanzar(r, ms);
                        let (g, c) = (a.grh, a.indice());
                        r.dibujar_grh(g, c, px(x), py(y), techo, true);
                        if let Some(rect) = r.rect_grh(g, px(x), py(y), true) {
                            self.techos_dib.push(Tapa { rect, grh: g, cuadro: c, x: px(x), y: py(y) });
                        }
                    }
                }
            }
        }

        self.ocultar_textos_tapados(r);
        crate::perfil::sumar(crate::perfil::Fase::Techos, t_fase);
        let t_fase = std::time::Instant::now();
        // El propio personaje tapado por un árbol o un techo: se lo vuelve a dibujar encima,
        // semitransparente. Ni el cliente viejo ni el V0.9 lo hacen (los árboles se dibujan
        // opacos y el techo sólo se vuelve transparente estando debajo), pero así uno no se
        // pierde detrás de un árbol o de una casa. Donde no lo tapa nada, dibujarlo otra vez
        // encima de sí mismo no cambia nada (de lo que va detrás de una montura se ocupa `translucido`).
        if let Some((sx, sy, cuadro, paso)) = self.silueta {
            let caja = (sx + 4.0, sy - 28.0, 24.0, 60.0);
            let techos: &[Tapa] = if self.alfa_techo > 64.0 { &self.techos_dib } else { &[] };
            let tapado = self.capa3_dib[self.orden_propio.min(self.capa3_dib.len())..].iter().chain(techos).any(|t| {
                let t = t.rect;
                t.0 < caja.0 + caja.2
                    && caja.0 < t.0 + t.2
                    && t.1 < caja.1 + caja.3
                    && caja.1 < t.1 + t.3
            });
            if tapado {
                if let Some(p) = self.personajes.get(&self.user_char) {
                    if !p.invisible && !p.muerto {
                        let c = Color::new(luz.r, luz.g, luz.b, ALFA_SILUETA);
                        dibujar_partes(r, &partes(r, &Vista { translucido: true, ..p.vista(true) }, p.rumbo, cuadro, paso), sx, sy, c, None);
                    }
                }
            }
        }

        if let Some(h) = &self.huella {
            let techos: &[Tapa] = if self.alfa_techo > 64.0 { &self.techos_dib } else { &[] };
            let tapado = |pt: (f32, f32)| self.capa3_dib.iter().chain(techos).any(|t| t.cubre(r, pt));
            h.dibujar((self.user_x, self.user_y), px, py, Some(&tapado));
        }

        if self.lluvia && !self.bajo_techo() {
            self.dibujar_lluvia(ms);
        }
        crate::perfil::sumar(crate::perfil::Fase::Silueta, t_fase);
    }

    /// C-206 (P-19): apaga los nombres y diálogos de los personajes tapados por una pared, un
    /// árbol o un techo (ver [`alfa_nombre`]). Se mira si los gráficos tapan el texto con
    /// píxeles no transparentes, no sólo su rectángulo.
    fn ocultar_textos_tapados(&mut self, r: &Recursos) {
        let Mundo { textos, capa3_dib, techos_dib, textos_pj, alfa_techo, .. } = self;
        let techos: &[Tapa] = if *alfa_techo > 0.5 { techos_dib } else { &[] };
        let contar = |lista: &[Tapa], pts: &[(f32, f32); 3]| pts.iter().filter(|&&pt| lista.iter().any(|t| t.cubre(r, pt))).count();
        for p in textos_pj.iter().filter(|p| !p.propio) {
            if p.nombre.1 > p.nombre.0 {
                let pts = puntos_texto(p.x + 16.0, p.y + 38.0);
                let tapan = capa3_dib[p.orden.min(capa3_dib.len())..].iter().filter(|t| t.rect.3 >= ALTO_TAPA_NOMBRES);
                let tras3 = texto_tapado(pts.iter().filter(|&&pt| tapan.clone().any(|t| t.cubre(r, pt))).count());
                let techo = !tras3 && texto_tapado(contar(techos, &pts));
                let a = alfa_nombre(false, tras3, techo, *alfa_techo);
                if a < 1.0 {
                    textos[p.nombre.0..p.nombre.1].iter_mut().for_each(|t| t.color.a *= a);
                }
            }
            if p.dialogo.1 > p.dialogo.0 && !techos.is_empty() {
                let pts = puntos_texto(p.x + 16.0, p.y + p.hy - 8.0);
                let a = alfa_dialogo(false, texto_tapado(contar(techos, &pts)), *alfa_techo);
                if a < 1.0 {
                    textos[p.dialogo.0..p.dialogo.1].iter_mut().for_each(|t| t.color.a *= a);
                }
            }
        }
    }

    /// C-243 (P-160): mide los textos, apaga los nombres que quedan sobre otro personaje o un diálogo (ver [`crate::nombres`]) y los deja en el orden en que se dibujan. `mouse` va en
    /// píxeles de la vista; `None` si está afuera o sobre una ventana.
    pub fn terminar_textos(&mut self, r: &Recursos, mouse: Option<(f32, f32)>, ms: f32, medir: impl Fn(&str, f32, bool) -> f32) {
        use crate::nombres::{apagar, elegir, Caja, Etiqueta, Quien, ALTO_LINEA};
        for t in self.textos.iter_mut() {
            t.ancho = medir(&t.texto, t.tam, t.negrita);
        }
        let caja = |t: &TextoMundo| -> Caja { (if t.centrado { t.x - t.ancho / 2.0 } else { t.x }, t.y, t.ancho, ALTO_LINEA) };
        let se_ve = |t: &&TextoMundo| t.color.a > 0.02;
        let Mundo { textos, textos_pj, cuerpos_dib, personajes, nombres_criaturas, .. } = self;
        let mut fijos: Vec<Caja> = Vec::new();
        let mut etiquetas: Vec<Etiqueta> = Vec::new();
        let mut de: Vec<usize> = Vec::new();
        for (k, t) in textos_pj.iter().enumerate() {
            fijos.extend(textos[t.nombre.0 + t.lineas..t.nombre.1].iter().filter(se_ve).map(caja));
            if !t.numero {
                fijos.extend(textos[t.dialogo.0..t.dialogo.1].iter().filter(se_ve).map(caja));
            }
            let Some(p) = personajes.get(&t.ci).filter(|_| t.lineas > 0 && textos[t.nombre.0].color.a > 0.02) else {
                continue;
            };
            let en_mouse = mouse.is_some_and(|(mx, my)| {
                let arriba = t.hy.min(-8.0);
                mx >= t.x && mx < t.x + 32.0 && my >= t.y + arriba && my < t.y + 32.0
            });
            let quien = if t.propio {
                Quien::Propio
            } else if en_mouse {
                Quien::Mouse
            } else if es_codigo_npc(p.privilegios) {
                Quien::Criatura
            } else {
                Quien::Jugador
            };
            let pts = puntos_texto(t.x + 16.0, t.y + 38.0);
            let cuerpos = &cuerpos_dib[t.cuerpo.min(cuerpos_dib.len())..];
            let clan = textos[t.nombre.0 + 1..t.nombre.0 + t.lineas].iter().map(caja).reduce(|a, b| {
                let (x, y) = (a.0.min(b.0), a.1.min(b.1));
                (x, y, (a.0 + a.2).max(b.0 + b.2) - x, (a.1 + a.3).max(b.1 + b.3) - y)
            });
            etiquetas.push(Etiqueta {
                quien,
                tapado: (quien == Quien::Criatura && !*nombres_criaturas)
                    || (quien > Quien::Mouse
                        && texto_tapado(pts.iter().filter(|&&pt| cuerpos.iter().any(|c| c.cubre(r, pt))).count())),
                nombre: caja(&textos[t.nombre.0]),
                clan,
            });
            de.push(k);
        }
        for (i, (l, &k)) in elegir(&etiquetas, &fijos).into_iter().zip(&de).enumerate() {
            let t = &textos_pj[k];
            let Some(p) = personajes.get_mut(&t.ci) else { continue };
            p.nombre_alfa.0 = apagar(p.nombre_alfa.0, l.nombre, ms);
            p.nombre_alfa.1 = apagar(p.nombre_alfa.1, l.clan, ms);
            let arriba = etiquetas[i].quien <= Quien::Mouse;
            textos[t.nombre.0..t.nombre.0 + t.lineas].iter_mut().for_each(|x| x.arriba = arriba);
            textos[t.nombre.0].color.a *= p.nombre_alfa.0;
            textos[t.nombre.0 + 1..t.nombre.0 + t.lineas].iter_mut().for_each(|x| x.color.a *= p.nombre_alfa.1);
        }
        textos.retain(|t| t.color.a > 0.02);
        self.ordenar_textos();
    }

    /// C-206: los textos del mundo quedan en tres tandas, primero los nombres (en negrita),
    /// después los clanes y al final los diálogos (como `Dialogos.Render` del viejo, después de
    /// todos los personajes). Intercalados, cada nombre y cada clan cambiaban la fuente (dos
    /// texturas distintas) y cortaban la tanda de dibujo: dos llamadas por personaje. Un nombre
    /// y un clan no se pisan (van 13 píxeles más abajo), así que no cambia cómo se ve.
    fn ordenar_textos(&mut self) {
        let orden = |t: &TextoMundo| (t.tanda, t.arriba);
        if self.textos.windows(2).any(|w| orden(&w[0]) > orden(&w[1])) {
            self.textos.sort_by_key(orden);
        }
    }

    fn dibujar_lluvia(&mut self, ms: f32) {
        if self.gotas.len() < 160 {
            for _ in 0..4 {
                self.gotas.push((
                    macroquad::rand::gen_range(0.0, PX_W + 100.0),
                    macroquad::rand::gen_range(-PX_H, 0.0),
                    macroquad::rand::gen_range(0.5, 1.0),
                ));
            }
        }
        let c = Color::new(0.7, 0.75, 0.9, 0.45);
        for g in self.gotas.iter_mut() {
            g.0 -= 0.25 * ms * g.2;
            g.1 += 0.9 * ms * g.2;
            if g.1 > PX_H || g.0 < -20.0 {
                g.0 = macroquad::rand::gen_range(0.0, PX_W + 100.0);
                g.1 = macroquad::rand::gen_range(-40.0, 0.0);
            }
            draw_line(g.0, g.1, g.0 + 3.0, g.1 - 10.0, 1.0, c);
        }
    }

    /// `Char_Render`.
    fn dibujar_personaje(&mut self, r: &mut Recursos, ci: i16, x: f32, y: f32, ms: f32) {
        let ticks = ms * VELOCIDAD_BASE;
        let luz = self.luz;
        let nombres = self.nombres;
        let es_user = ci == self.user_char;
        // En el cliente viejo los nombres y diálogos se dibujan antes que los techos (y los
        // nombres, antes que la capa 3 de las filas de más abajo), así que un personaje dentro
        // de una casa o detrás de una pared no muestra su nombre si uno está afuera. Acá los
        // textos van aparte: se anotan y al final se apagan los tapados (C-206, P-19).
        let orden = self.capa3_dib.len();
        let inicio_textos = self.textos.len();
        let velocidad_propia = self.velocidad_propia;
        let (textos_animados, ver_aspectos) = (self.textos_animados, self.ver_aspectos);
        let Some(p) = self.personajes.get_mut(&ci) else {
            return;
        };
        // Montado se camina más rápido: el propio personaje va al paso de la cámara; los demás
        // se reconocen por el cuerpo de montura (si no, cada paso nuevo llega antes de terminar
        // el anterior y el personaje salta).
        let velocidad = if es_user {
            velocidad_propia
        } else {
            velocidad_cuerpo(p.cuerpo, p.aspecto.cuerpo)
        };
        let ticks_paso = ticks * velocidad;
        let mut movio = false;
        // Cuánto avanzan las piernas: medio cuadro cada 8 píxeles.
        let mut piernas = ticks_paso * 0.5;
        if p.moviendo && !es_user {
            let px = p.px_ms * ms;
            movio = p.mov_x != 0.0 || p.mov_y != 0.0;
            (p.mov_x, p.mov_y) = (crate::andar::acercar(p.mov_x, px), crate::andar::acercar(p.mov_y, px));
            piernas = px / 16.0;
        } else if p.moviendo {
            if p.dir_x != 0 {
                p.mov_x += 8.0 * p.dir_x as f32 * ticks_paso;
                movio = true;
                if (p.dir_x > 0 && p.mov_x >= 0.0) || (p.dir_x < 0 && p.mov_x <= 0.0) {
                    p.mov_x = 0.0;
                    p.dir_x = 0;
                }
            }
            if p.dir_y != 0 {
                p.mov_y += 8.0 * p.dir_y as f32 * ticks_paso;
                movio = true;
                if (p.dir_y > 0 && p.mov_y >= 0.0) || (p.dir_y < 0 && p.mov_y <= 0.0) {
                    p.mov_y = 0.0;
                    p.dir_y = 0;
                }
            }
        }
        if !(1..=4).contains(&p.rumbo) {
            p.rumbo = SUR;
        }
        let d = (p.rumbo - 1) as usize;
        let vista = p.vista(es_user || ver_aspectos);
        let g_cuerpo = r.cuerpos.get(vista.cuerpo.max(0) as usize).map_or(0, |c| c.caminar[d]);
        if movio {
            let n = r.cuadros(g_cuerpo).max(1) as f32;
            p.cuadro_caminar += piernas;
            if p.cuadro_caminar > n {
                p.cuadro_caminar = 1.0 + (p.cuadro_caminar % n).floor();
            }
            p.quieto_ms = 0.0;
        } else {
            // Entre un paso y otro no junta los pies.
            p.quieto_ms += ms;
            movio = p.moviendo && !es_user && p.quieto_ms < crate::andar::espera_ms(p.brillo.is_none());
            if !movio {
                p.cuadro_caminar = 1.0;
                p.moviendo = false;
            }
        }
        // Redondeado, como el VB6: truncando, el último cuadro no se veía nunca y las criaturas de dos no aleteaban.
        let cuadro = (p.cuadro_caminar.round() as usize).saturating_sub(1);
        let x = (x + p.mov_x).round();
        let y = (y + p.mov_y).round();

        // Auras (`plusGrh`): `Grh_Render(..., alpha_blend:=True)`, mezcla aditiva. Con la normal
        // el fondo casi negro del gráfico se veía como un círculo negro alrededor del personaje.
        for k in [2usize, 0, 1] {
            let (g, c) = p.aura[k];
            if g != 0 && (k != 0 || p.brillo.is_none()) {
                let n = r.cuadros(g).max(1);
                let f = ((get_time() * 9.0) as usize) % n;
                r.dibujar_grh_aditivo(g, f, x, y + 32.0, c, true);
            }
        }

        // D-465: aura de los rangos altos de facción (no delata a un invisible).
        if !p.invisible && !p.muerto {
            // D-638: el de la skin, si trae uno, va en lugar del que tiene el arma de verdad.
            match (r.brillo_del_arma(&vista).filter(crate::efectos::tiene), &p.brillo) {
                (Some(b), _) => crate::efectos::dibujar(r, &b, (x, y), 1.0, get_time() + ci as f64 * 0.7, false),
                (None, Some(b)) => crate::brillos::dibujar(r, b, x, y, get_time(), ci as f64),
                _ => {}
            }
            crate::brillos::dibujar_colgante(r, &p.brillo_colgante, x, y, get_time(), ci as f64 * 0.37, false);
            for (g, c) in [insignia_aura(p.insignia, get_time()), aura_battle(p.aura_battle, get_time())].into_iter().flatten() {
                r.dibujar_grh_aditivo(g, 0, x, y + 32.0, c, true);
            }
        }

        let color = if !p.invisible && !p.muerto {
            p.alfa = 0.0;
            luz
        } else {
            // `RoofAlphaCalculateToAlpha`: parpadeo de transparencia.
            if p.alfa_subiendo {
                p.alfa += ticks * 6.7;
                if p.alfa >= 255.0 {
                    p.alfa = 255.0;
                    p.alfa_subiendo = false;
                }
            } else {
                p.alfa -= ticks * 6.7;
                if p.alfa <= 0.0 {
                    p.alfa = 0.0;
                    p.alfa_subiendo = true;
                }
            }
            let a = if p.invisible && !es_user {
                p.alfa / 255.0 * 0.5
            } else {
                (p.alfa / 255.0).max(0.35)
            };
            Color::new(luz.r, luz.g, luz.b, a)
        };

        let paso = if movio { cuadro } else { 0 };
        let brillo = r.brillo_del_arma(&vista).filter(|_| !p.invisible && !p.muerto).map(|b| (b, ci as f64 * 0.7));
        let con_arma = dibujar_partes(r, &partes(r, &Vista { translucido: color.a < 1.0, ..vista }, p.rumbo, cuadro, paso), x, y, color, brillo);
        if !p.invisible && !p.muerto {
            crate::brillos::dibujar_colgante(r, &p.brillo_colgante, x, y, get_time(), ci as f64 * 0.37, true);
            // Montado o en barca, sin el arma a la vista.
            if let Some((b, fase)) = brillo.filter(|_| !con_arma) {
                crate::efectos::dibujar(r, &b, (x, y), 1.0, get_time() + fase, true);
            }
        }
        if es_user {
            self.silueta = Some((x, y, cuadro, paso));
            self.orden_propio = orden;
        }
        if g_cuerpo != 0 && !p.invisible {
            if let Some(rect) = r.rect_grh(g_cuerpo, x, y, true) {
                let n = r.cuadros(g_cuerpo).max(1);
                self.cuerpos_dib.push(Tapa { rect, grh: g_cuerpo, cuadro: cuadro % n, x, y });
            }
        }
        let hy = donde_la_cabeza(r, &vista, p.rumbo).1;

        // Nombre.
        if nombres && !p.invisible && !p.nombre.is_empty() {
            let adorno = p.adorno.filter(|_| p.privilegios != 5);
            let mut col = adorno
                .or(p.color_nombre)
                .unwrap_or(Color::from_rgba(255, 255, 255, 255));
            if p.insignia.1 >= 2 {
                col = brillo_nombre(col, get_time());
            }
            // C-228: aliados y rivales de una partida del battle.
            if !self.colores_nombre.is_empty() {
                let solo = p.nombre.split('<').next().unwrap_or("").trim_end();
                col = self.colores_nombre.get(&solo.to_uppercase()).copied().unwrap_or(col);
            }
            let (n1, n2) = match p.nombre.find('<') {
                Some(i) => (
                    p.nombre[..i].trim_end().to_string(),
                    p.nombre[i..].to_string(),
                ),
                None => (p.nombre.clone(), String::new()),
            };
            self.textos.push(TextoMundo {
                texto: n1,
                x: x + 16.0,
                y: y + 32.0,
                color: col,
                centrado: true,
                negrita: true,
                tam: 11.0,
                tanda: 0,
                marca: crate::bandos::emblema_chico(p.bando),
                ancho: 0.0,
                arriba: false,
            });
            let n2 = if p.privilegios == 5 {
                format!("<{} Staff>", crate::app::NOMBRE_JUEGO)
            } else {
                n2
            };
            let abajo = if n2.is_empty() { 45.0 } else { 57.0 };
            if !n2.is_empty() {
                self.textos.push(TextoMundo {
                    texto: n2,
                    x: x + 16.0,
                    y: y + 45.0,
                    color: col,
                    centrado: true,
                    negrita: false,
                    tam: 10.0,
                    tanda: 1,
                    marca: None,
                    ancho: 0.0,
                    arriba: false,
                });
            }
            if !p.clan.is_empty() {
                self.textos.push(TextoMundo {
                    texto: p.clan.clone(),
                    x: x + 16.0,
                    y: y + abajo,
                    color: crate::clanes::COLOR_NOMBRE,
                    centrado: true,
                    negrita: false,
                    tam: 10.0,
                    tanda: 1,
                    marca: None,
                    ancho: 0.0,
                    arriba: false,
                });
            }
        }

        let lineas = self.textos.len() - inicio_textos;

        // C-225: la cabeza con precio del battle: una bolsa de monedas que late y cuánto paga.
        if p.precio > 0 && !p.invisible && !p.muerto {
            let late = (get_time() * 3.0).sin() as f32;
            let lado = 22.0 + late;
            let arriba = if p.paralisis_hasta.is_some() { 26.0 } else { 10.0 };
            let t = format!("+{}", p.precio);
            let (cx, cy) = (x + 16.0 - 12.0, y - hy.abs().max(8.0) - arriba);
            r.dibujar_grh_escalado(GRH_BOLSA, 0, cx - lado / 2.0, cy - lado / 2.0, lado, lado, WHITE, 0.0);
            self.textos.push(TextoMundo {
                texto: t,
                x: cx + 13.0,
                y: cy - 7.0,
                color: Color::from_rgba(255, 215, 80, 255),
                centrado: false,
                negrita: true,
                tam: 13.0,
                tanda: 0,
                marca: None,
                ancho: 0.0,
                arriba: false,
            });
        }

        // C-230: la bandera que lleva en el battle, atrás del hombro.
        if let Some(g) = [GRH_BANDERA_AZUL, GRH_BANDERA_ROJA].get((p.bandera as usize).wrapping_sub(1)) {
            r.dibujar_grh_escalado(*g, 0, x + 6.0, y - 72.0, 48.0, 104.0, WHITE, 0.0);
        }

        // D-454: cuánto le queda de parálisis o inmovilización.
        if let Some((hasta, inmo)) = p.paralisis_hasta {
            let resta = hasta - get_time();
            if resta <= 0.0 {
                p.paralisis_hasta = None;
            } else if !p.invisible && self.tiempo_paralisis {
                self.textos.push(TextoMundo {
                    texto: format!("{resta:.1}s"),
                    x: x + 16.0,
                    y: y - hy.abs().max(8.0) - 14.0,
                    color: if inmo { Color::from_rgba(240, 210, 90, 255) } else { Color::from_rgba(140, 200, 255, 255) },
                    centrado: true,
                    negrita: true,
                    tam: 11.0,
                    tanda: 0,
                    marca: None,
                    ancho: 0.0,
                    arriba: false,
                });
            }
        }

        // D-627: recibe menos daño (escudo) o más (flecha) por una habilidad: chico, al lado del hombro, donde no hay
        // textos. A un invisible no se lo marca.
        if let Some((escudo, alfa)) = p.habilidad.and_then(|h| h.simbolo(get_time())).filter(|_| !p.muerto && (es_user || !p.invisible)) {
            let sube = ((get_time() * 3.0).sin() * 1.5) as f32;
            self.defensas.push((escudo, vec2(x + 28.0, y - 1.0 + sube), alfa));
        }

        // C-238: habla por voz. A un invisible se lo oye, pero no se marca dónde está.
        if let Some((_, m)) = self.hablan.iter().find(|h| h.0 == ci).filter(|_| es_user || !p.invisible) {
            crate::voz::dibujar_parlante(x + 16.0, y - hy.abs().max(8.0) + 16.0, *m, get_time());
        }

        let fin_nombre = self.textos.len();
        // Diálogo.
        if let Some(dl) = &mut p.dialogo {
            let t = (get_time() - dl.inicio) * 1000.0;
            if t > dl.vida_ms {
                p.dialogo = None;
            } else {
                // C-210 (P-88): entra subiendo y apareciendo (cada diálogo nuevo vuelve a 0).
                dl.edad_ms += ms;
                let (dy, alfa) = if textos_animados {
                    anim_texto(dl.edad_ms, (dl.vida_ms - t) as f32, dl.numero)
                } else {
                    (0.0, 1.0)
                };
                let mut color = dl.color;
                color.a *= alfa;
                let base = y + hy - 4.0 - (dl.lineas.len() as f32) * 13.0 + dy.round();
                for (k, l) in dl.lineas.iter().enumerate() {
                    self.textos.push(TextoMundo {
                        texto: l.clone(),
                        x: x + 16.0,
                        y: base + k as f32 * 13.0,
                        color,
                        centrado: true,
                        negrita: true,
                        tam: 11.0,
                        tanda: 2,
                        marca: None,
                        ancho: 0.0,
                        arriba: false,
                    });
                }
            }
        }

        if self.textos.len() > inicio_textos {
            self.textos_pj.push(TextosPj {
                orden,
                propio: es_user,
                x,
                y,
                hy,
                nombre: (inicio_textos, fin_nombre),
                dialogo: (fin_nombre, self.textos.len()),
                lineas,
                ci,
                numero: p.dialogo.as_ref().is_some_and(|d| d.numero),
                cuerpo: self.cuerpos_dib.len(),
            });
        }

        // Partículas del personaje.
        p.particulas.retain(|g| !g.muerto());
        for g in p.particulas.iter_mut() {
            g.dibujar(r, (x + 16.0, y), luz, ms);
        }

        // FX (mezcla aditiva).
        let mut fin_fx = false;
        if let Some((f, a)) = p.fx.as_mut() {
            a.avanzar(r, ms);
            let d = r.fxs.get(*f).copied().unwrap_or_default();
            let (g, c) = (a.grh, a.indice());
            r.dibujar_grh_aditivo(
                g,
                c,
                x + d.offset_x as f32,
                y + d.offset_y as f32,
                WHITE,
                true,
            );
            if !a.iniciada {
                fin_fx = true;
            }
        }
        if fin_fx {
            p.fx = None;
        }
    }
}

/// Lo que se ve de un personaje: índices de cuerpo, cabeza, arma, escudo y casco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Vista {
    pub cuerpo: i16,
    pub cabeza: i16,
    pub arma: i16,
    pub escudo: i16,
    pub casco: i16,
    /// La cara propia ([`crate::caras`]).
    pub cara: i32,
    /// D-609: de qué color van el cuerpo, el arma, el escudo y el casco (0: como se dibujaron).
    pub tintes: [u8; 4],
    /// D-642: la ropa del que va montado, con su color ([`ao_protocol::tienda::tinte::con`]).
    pub jinete: i16,
    /// Se dibuja con transparencia: lo que tapa la montura no se pone, porque se vería a través.
    pub translucido: bool,
}

impl Vista {
    /// C-248: con un aspecto de la tienda encima (0: queda lo que había).
    pub fn con(mut self, a: &Aspecto) -> Self {
        let (a, tintes) = a.partir();
        // Al probarse una montura, arriba va lo que tenía puesto.
        if es_cuerpo_montura(a.cuerpo) && !es_cuerpo_montura(self.cuerpo) {
            self.jinete = ao_protocol::tienda::tinte::con(self.cuerpo, self.tintes[0]);
        }
        let de = [&mut self.cuerpo, &mut self.arma, &mut self.escudo, &mut self.casco];
        for (i, (de, x)) in de.into_iter().zip([a.cuerpo, a.arma, a.escudo, a.casco]).enumerate() {
            if x != 0 {
                *de = x;
                self.tintes[i] = tintes[i];
            }
        }
        self
    }
}

impl Personaje {
    /// Cómo se dibuja: con el equipo de verdad o, si `aspectos`, con lo que tiene puesto de la tienda
    /// (D-550).
    pub fn vista(&self, aspectos: bool) -> Vista {
        let (ropa, skin) = self.jinete;
        let jinete = if aspectos && skin != 0 { skin } else { ropa };
        let v = Vista { cuerpo: self.cuerpo, cabeza: self.cabeza, arma: self.arma, escudo: self.escudo, casco: self.casco, jinete, ..Default::default() };
        if aspectos { Vista { cara: self.cara, ..v.con(&self.aspecto) } } else { v }
    }
}

/// Un gráfico de un personaje: el `Grh` (0: no va), su cuadro y dónde va respecto de la baldosa. En negativo es una cara
/// propia y el cuadro es para dónde mira.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Parte {
    pub grh: i32,
    pub cuadro: usize,
    pub dx: f32,
    pub dy: f32,
    /// Sólo estas filas del dibujo: desde cuál y cuántas (`None`: entero).
    pub filas: Option<(u16, u16)>,
    /// La que lleva el brillo de la skin.
    pub es_arma: bool,
}

/// Los gráficos de un personaje, en el orden en que se dibujan.
#[derive(Debug, Clone, Copy, Default)]
pub struct Partes {
    lista: [Parte; 20],
    n: usize,
}

impl Partes {
    pub fn poner(&mut self, p: Parte) {
        if p.grh != 0 && self.n < self.lista.len() {
            self.lista[self.n] = p;
            self.n += 1;
        }
    }

    pub fn iter(&self) -> std::slice::Iter<'_, Parte> {
        self.lista[..self.n].iter()
    }
}

/// La cabeza, o la cara propia, con el cuello en `en`.
pub fn parte_cabeza(r: &Recursos, v: &Vista, d: usize, (dx, dy): (f32, f32)) -> Parte {
    let con_cara = v.cara > 0 && v.cabeza > 0 && v.cabeza != CABEZA_FANTASMA && r.caras.dibujo(v.cara, ao_protocol::cara::CABEZA).is_some();
    let (grh, cuadro) = if con_cara { (-v.cara, d) } else { (r.cabezas.get(v.cabeza.max(0) as usize).map_or(0, |g| g[d] as i32), 0) };
    Parte { grh, cuadro, dx, dy, ..Default::default() }
}

pub fn parte_casco(r: &Recursos, v: &Vista, d: usize, (dx, dy): (f32, f32)) -> Parte {
    Parte { grh: tinte::con(r.cascos.get(v.casco.max(0) as usize).map_or(0, |g| g[d]), v.tintes[3]), dx, dy, ..Default::default() }
}

/// Dónde va la cabeza respecto de la baldosa.
pub fn donde_la_cabeza(r: &Recursos, v: &Vista, rumbo: u8) -> (f32, f32) {
    crate::montado::cabeza(r, v, (rumbo.clamp(1, 4) - 1) as usize)
        .unwrap_or_else(|| r.cuerpos.get(v.cuerpo.max(0) as usize).map_or((0.0, 0.0), |c| (c.cabeza_x as f32, c.cabeza_y as f32)))
}

/// Los gráficos de un personaje mirando a `rumbo`, en el orden en que se dibujan (la parte de
/// `Char_Render`): el escudo si mira al este, cuerpo, cabeza, arma, escudo si no mira al este y casco.
/// `cuadro` es el del cuerpo; `paso`, el del arma y el escudo.
pub fn partes(r: &Recursos, v: &Vista, rumbo: u8, cuadro: usize, paso: usize) -> Partes {
    let d = (rumbo.clamp(1, 4) - 1) as usize;
    if let Some(p) = crate::montado::partes(r, v, d, cuadro) {
        return p;
    }
    let de = |lista: &[[i32; 4]], i: i16| lista.get(i.max(0) as usize).map_or(0, |g| g[d]);
    let [t_cuerpo, t_arma, t_escudo, _] = v.tintes;
    let arma = tinte::con(de(&r.armas, v.arma), t_arma);
    let cuerpo = r.cuerpos.get(v.cuerpo.max(0) as usize).cloned().unwrap_or_default();
    let g_cuerpo = tinte::con(cuerpo.caminar[d], t_cuerpo);
    let escudo = tinte::con(de(&r.escudos, v.escudo), t_escudo);
    let (n_esc, n_arma) = (r.cuadros(escudo).max(1), r.cuadros(arma).max(1));
    let en = (cuerpo.cabeza_x as f32, cuerpo.cabeza_y as f32);
    let con_equipo = !es_cuerpo_barco(v.cuerpo);
    let sube = escudo_sube(r, v.cuerpo) as f32;
    let al_este = rumbo == ESTE;
    let parte = |grh, cuadro, dx, dy| Parte { grh, cuadro, dx, dy, ..Default::default() };
    let mut p = Partes::default();
    if con_equipo && al_este {
        p.poner(parte(escudo, paso % n_esc, 0.0, -sube));
    }
    p.poner(parte(g_cuerpo, cuadro % r.cuadros(g_cuerpo).max(1), 0.0, 0.0));
    p.poner(parte_cabeza(r, v, d, en));
    if con_equipo {
        if !es_cuerpo_montura(v.cuerpo) {
            p.poner(Parte { es_arma: true, ..parte(arma, paso % n_arma, en.0, en.1 + 36.0) });
        }
        if !al_este {
            p.poner(parte(escudo, paso % n_esc, 0.0, 3.0 - sube));
        }
        p.poner(parte_casco(r, v, d, en));
    }
    p
}

/// Dibuja [`partes`] con la baldosa en (x, y), y el arma con su `brillo` (el del aspecto que lleva, con lo que se
/// corre el latido). El arma va adelante: lo único que se le pone encima es el reflejo (C-312). Devuelve si dibujó una.
fn dibujar_partes(r: &mut Recursos, partes: &Partes, x: f32, y: f32, color: Color, brillo: Option<(Brillo, f64)>) -> bool {
    let brillo_en = |r: &Recursos, p: &Parte| {
        let (b, fase) = brillo.filter(|_| p.es_arma)?;
        let (cx, cy) = r.graficos.get(p.grh).map(crate::recursos::centrado)?;
        Some((b, ((x + p.dx + cx).round(), (y + p.dy + cy).round()), get_time() + fase))
    };
    let mut hay_arma = false;
    for p in partes.iter() {
        if let Some((b, en, t)) = brillo_en(r, p) {
            crate::brillos::detras_del_personaje(r, &b, (p.grh, p.cuadro), en, 1.0, t);
            hay_arma = true;
        }
    }
    for p in partes.iter() {
        let brillo = brillo_en(r, p);
        let &Parte { grh: g, cuadro, dx, dy, filas, .. } = p;
        if g < 0 {
            r.dibujar_cabeza_propia(-g, cuadro, (x + dx).round() + 8.0, (y + dy).round() + 16.0, 1.0, color);
        } else if let Some(filas) = filas {
            let (cx, cy) = r.graficos.get(g).map_or((0.0, 0.0), crate::recursos::centrado);
            r.dibujar_filas(g, cuadro, filas, ((x + dx + cx).round(), (y + dy + cy).round()), 1.0, color);
        } else {
            if let Some((b, en, t)) = &brillo {
                crate::efectos::dibujar(r, b, (x, y), 1.0, *t, true);
                crate::brillos::junto_al_arma(r, b, (g, cuadro), *en, 1.0, *t);
            }
            r.dibujar_grh(g, cuadro, x + dx, y + dy, color, true);
            if let Some((b, en, t)) = &brillo {
                crate::brillos::sobre_el_arma(r, b, (g, cuadro), *en, 1.0, *t);
            }
        }
    }
    hay_arma
}

impl Default for Mundo {
    fn default() -> Self {
        Self::new()
    }
}

pub use ao_protocol::cuerpos::{es_barca as es_cuerpo_barco, es_montura as es_cuerpo_montura};

/// Tope de la velocidad montado (+35 %): entra la montura de guerra con un aspecto premium (132).
pub const VELOCIDAD_MAXIMA: f32 = 1.35;
/// Lo más que se arrastra de un paso al siguiente, en píxeles: un tirón de la computadora no regala media baldosa.
const SOBRA_MAXIMA: f32 = 16.0;
/// D-417: límites del multiplicador de `/VELOCIDAD` del staff (los mismos que el servidor).
pub const VELOCIDAD_STAFF_MIN: f32 = 0.5;
pub const VELOCIDAD_STAFF_MAX: f32 = 4.0;

/// Velocidad de desplazamiento de un personaje según su cuerpo y el que se le ve por la Tienda Legión: montado, entre un 20 %
/// (`velocidadMontando = 1.2` de V0.9, CoverAO Expansiones) y un 30 % más rápido según la montura (D-657); con una premium, apenas más.
pub fn velocidad_cuerpo(body: i16, aspecto: i16) -> f32 {
    ao_protocol::cuerpos::velocidad(body, aspecto) as f32 / 100.0
}

fn bgr(c: u32) -> Color {
    Color::from_rgba(
        (c & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        ((c >> 16) & 0xFF) as u8,
        255,
    )
}

fn rgb_hex(c: u32) -> Color {
    Color::from_rgba(
        ((c >> 16) & 0xFF) as u8,
        ((c >> 8) & 0xFF) as u8,
        (c & 0xFF) as u8,
        255,
    )
}

/// C-225: el "Gran Saco de Oro" (objeto 607), la marca de la cabeza con precio.
const GRH_BOLSA: i32 = 866;
/// Los estandartes de los objetos 1491 y 1492.
const GRH_BANDERA_AZUL: i32 = 26783;
const GRH_BANDERA_ROJA: i32 = 29179;

/// D-465: gráfico y color del aura de la insignia de facción, con un latido suave.
pub fn insignia_aura((ejercito, nivel): (u8, u8), t: f64) -> Option<(i32, Color)> {
    let (g, c) = match ejercito {
        _ if nivel == 0 => return None,
        1 => (20152, rgb_hex(0x3C78FF)),
        2 => (20152, rgb_hex(0xFF8C14)),
        3 => (20152, rgb_hex(0xE61E1E)),
        _ => return None,
    };
    let k = 0.72 + 0.16 * (t * 2.2).sin() as f32;
    Some((g, Color::new(c.r * k, c.g * k, c.b * k, 1.0)))
}

/// D-520: la de los mejores del battle, de oro, plata, bronce o la violeta de la semana.
pub fn aura_battle(n: u8, t: f64) -> Option<(i32, Color)> {
    use ao_protocol::battle::aura;
    let (g, c) = match n {
        aura::ORO => (20146, rgb_hex(0xFFC22E)),
        aura::PLATA => (20146, rgb_hex(0xC4D4F0)),
        aura::BRONCE => (20146, rgb_hex(0xE0803A)),
        aura::SEMANA => (20133, rgb_hex(0x8A48D8)),
        _ => return None,
    };
    let k = 0.80 + 0.20 * (t * 1.8).sin() as f32;
    Some((g, Color::new(c.r * k, c.g * k, c.b * k, 1.0)))
}

/// D-465: el nombre de un rango 10 va y viene entre su color y uno más claro.
fn brillo_nombre(c: Color, t: f64) -> Color {
    let k = (0.5 + 0.5 * (t * 3.0).sin()) as f32 * 0.6;
    let m = |v: f32| v + (1.0 - v) * k;
    Color::new(m(c.r), m(c.g), m(c.b), c.a)
}

/// El copo de `tools/graficos_nuevos/aura_hielo.py`.
const GRH_AURA_HIELO: i32 = 16134;

/// `PonerAura`.
pub fn poner_aura(r: &Recursos, p: &mut Personaje) {
    let _ = r;
    let _ = bgr;
    p.aura = [(0, WHITE); 3];
    if p.cuerpo == 255 {
        p.aura[2] = (20206, rgb_hex(0xFFFD7E));
    }
    if p.escudo == 14 {
        p.aura[1] = (20128, rgb_hex(0xFFCC33));
    }
    p.aura[0] = match p.arma {
        23 => (20128, rgb_hex(0xFFCC33)),
        24 => (20133, rgb_hex(0xFF3300)),
        25 => (20152, rgb_hex(0xFF0000)),
        26 => (20185, rgb_hex(0xFF0000)),
        31 => (20155, rgb_hex(0xFF0000)),
        27 => (20151, rgb_hex(0xFFFF00)),
        28 => (20147, rgb_hex(0x0000FF)),
        29 => (20146, rgb_hex(0x006B1B)),
        30 => (20200, rgb_hex(0xCCFF33)),
        // C-264: en el VB6 la Espada de Hielo llevaba la misma aura que la Argentum (28).
        32 => (GRH_AURA_HIELO, rgb_hex(0x2FA8FF)),
        _ => (0, WHITE),
    };
}

/// Cuánto más arriba va el escudo según el cuerpo (la otra parte de `PonerAura`).
fn escudo_sube(r: &Recursos, cuerpo: i16) -> i32 {
    let cabeza_y = r.cuerpos.get(cuerpo.max(0) as usize).map_or(0, |c| c.cabeza_y);
    let n = match cuerpo {
        291 => 30,
        415 | 384 | 382 => 16,
        416 => 32,
        282 | 292 | 317 => 20,
        381 | 383 => 24,
        _ => 0,
    };
    let bajo = (-32..=-24).contains(&cabeza_y);
    if bajo { n - 5 } else { n }
}

/// Parte un diálogo en líneas de hasta 18 caracteres (`clsDialogs.CreateDialog`).
pub fn partir_dialogo(texto: &str) -> Vec<String> {
    const MAX: usize = 18;
    let mut out = Vec::new();
    let mut linea = String::new();
    for palabra in texto.split(' ') {
        let largo = linea.chars().count();
        let lp = palabra.chars().count();
        if largo > 0 && largo + lp + 1 > MAX {
            out.push(std::mem::take(&mut linea));
        }
        if !linea.is_empty() {
            linea.push(' ');
        }
        linea.push_str(palabra);
        while linea.chars().count() > MAX * 2 {
            let corte: String = linea.chars().take(MAX).collect();
            let resto: String = linea.chars().skip(MAX).collect();
            out.push(corte);
            linea = resto;
        }
    }
    if !linea.is_empty() {
        out.push(linea);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialogos() {
        assert_eq!(partir_dialogo("hola"), vec!["hola"]);
        let l = partir_dialogo("esto es un dialogo bastante largo para partir");
        assert!(l.len() > 1);
        assert!(l.iter().all(|x| x.chars().count() <= 36));
    }

    /// Montado la cámara recorre una baldosa un 20 % más rápido; a pie, como el VB6 (~222 ms).
    #[test]
    fn montado_camina_mas_rapido() {
        let pasos = |montado: bool| {
            let mut m = Mundo::new();
            m.fijar_velocidad_propia(velocidad_cuerpo(if montado { 416 } else { 1 }, 0));
            m.mover_pantalla(ESTE);
            let mut n = 0;
            while m.user_moving {
                m.avanzar_camara(10.0);
                n += 1;
            }
            n
        };
        let (a_pie, montado) = (pasos(false), pasos(true));
        assert_eq!(a_pie, 23);
        assert_eq!(montado, 19);
    }

    /// Mientras camina se la ve en la baldosa de antes, y para el servidor ya está en la otra: el tiro va a la de verdad.
    #[test]
    fn el_tiro_va_a_la_que_se_ve() {
        let mut m = Mundo::new();
        (m.user_char, m.user_x, m.user_y) = (1, 50, 50);
        let clic = |m: &Mundo, x: i32, y: i32| m.blanco_en(((x - 50 + MITAD_W) * 32 + 5) as f32, ((y - 50 + MITAD_H) * 32 + 5) as f32);
        let p = |x, y, mov_x: f32| Personaje { x, y, mov_x, moviendo: mov_x != 0.0, ..Default::default() };
        m.personajes.insert(1, p(50, 50, 0.0));
        m.personajes.insert(2, p(54, 50, -28.0));
        assert_eq!([clic(&m, 53, 50), clic(&m, 53, 49), clic(&m, 54, 50), clic(&m, 52, 50)], [(54, 50), (54, 50), (54, 50), (52, 50)]);
        // Ya va más cerca de la nueva.
        m.personajes.insert(2, p(54, 50, -10.0));
        assert_eq!(clic(&m, 53, 50), (53, 50));
        // Si ahí hay otro, es para ése.
        m.personajes.insert(2, p(54, 50, -28.0));
        m.personajes.insert(3, p(53, 50, 0.0));
        assert_eq!(clic(&m, 53, 50), (53, 50));
    }

    /// C-314: sin perder lo que sobra de cada baldosa, los tres niveles de montura se notan a cualquier cantidad de cuadros.
    #[test]
    fn cada_nivel_de_montura_se_nota() {
        const PASOS: i32 = 60;
        for cuadros in [30.0f32, 60.0, 75.0, 120.0, 144.0] {
            let ms = 1000.0 / cuadros;
            let tarda = |cuerpo: i16| {
                let mut m = Mundo::new();
                m.user_char = 1;
                (m.user_x, m.user_y) = (20, 20);
                m.fijar_velocidad_propia(velocidad_cuerpo(cuerpo, 0));
                let (mut n, mut t) = (0, 0.0f32);
                while n < PASOS || m.user_moving {
                    if !m.user_moving {
                        m.mover_pantalla(ESTE);
                        n += 1;
                    }
                    m.avanzar_camara(ms);
                    t += ms;
                }
                t / PASOS as f32
            };
            for (cuerpo, v) in [(1, 1.0), (416, 1.2), (381, 1.25), (624, 1.3)] {
                let justo = 32.0 / (8.0 * VELOCIDAD_BASE * v);
                let medido = tarda(cuerpo);
                assert!((medido / justo - 1.0).abs() < 0.02, "{cuadros} cuadros, cuerpo {cuerpo}: {medido} ms y no {justo}");
            }
        }
        // Al frenar no queda nada guardado para el paso que venga después.
        let mut m = Mundo::new();
        m.fijar_velocidad_propia(1.3);
        m.mover_pantalla(ESTE);
        while m.user_moving {
            m.avanzar_camara(33.0);
        }
        assert!(m.sobra > 0.0);
        m.avanzar_camara(33.0);
        m.mover_pantalla(ESTE);
        assert_eq!(m.off_x, 0.0);
    }

    /// D-417: con `/VELOCIDAD 2` una baldosa tarda la mitad; fuera de rango se recorta.
    #[test]
    fn velocidad_staff_multiplica() {
        let ms_por_baldosa = |c: i16, montado: bool| {
            let mut m = Mundo::new();
            m.fijar_velocidad_staff(c);
            m.fijar_velocidad_propia(velocidad_cuerpo(if montado { 416 } else { 1 }, 0));
            m.mover_pantalla(ESTE);
            let mut n: i32 = 0;
            while m.user_moving {
                m.avanzar_camara(1.0);
                n += 1;
            }
            n
        };
        let normal = ms_por_baldosa(100, false);
        assert!((221..=223).contains(&normal), "{normal}");
        assert!((ms_por_baldosa(200, false) - normal / 2).abs() <= 1);
        assert!((ms_por_baldosa(400, false) - normal / 4).abs() <= 1);
        assert!((ms_por_baldosa(50, false) - normal * 2).abs() <= 1);
        assert_eq!(ms_por_baldosa(1000, false), ms_por_baldosa(400, false));
        assert!(ms_por_baldosa(200, true) < ms_por_baldosa(200, false));
    }

    #[test]
    fn cuerpos_de_montura_y_barco() {
        assert!(es_cuerpo_montura(416) && es_cuerpo_montura(317) && !es_cuerpo_montura(1));
        assert_eq!((velocidad_cuerpo(412, 0), velocidad_cuerpo(412, 1121), velocidad_cuerpo(21, 0)), (1.2, 1.25, 1.0));
        assert!((1..700).all(|c| velocidad_cuerpo(c, 1121) <= VELOCIDAD_MAXIMA));
        for b in [84, 85, 86, 87, 189, 190, 396, 400] {
            assert!(es_cuerpo_barco(b), "{b}");
        }
        assert!(!es_cuerpo_barco(1) && !es_cuerpo_barco(416) && !es_cuerpo_barco(88));
    }

    /// Los triggers no frenan (montado decide el servidor, D-286); con barco se cruza la costa
    /// en los dos sentidos (D-284); bloqueada u ocupada sigue sin poderse.
    #[test]
    fn posicion_legal_costa_y_triggers() {
        let mut m = Mundo::new();
        for (x, t) in [
            (10, 0),
            (11, 1),
            (12, 2),
            (13, 3),
            (14, 4),
            (15, 20),
            (16, 39),
        ] {
            m.bm(x, 10).unwrap().trigger = t;
        }
        assert!((10..=16).all(|x| m.posicion_legal(x, 10, false, false)));
        // Agua en (20, 10).
        m.bm(20, 10).unwrap().capa[0].grh = 1505;
        assert!(m.hay_agua(20, 10));
        assert!(
            !m.posicion_legal(20, 10, false, false),
            "a pie sin barco no entra al agua"
        );
        assert!(
            m.posicion_legal(20, 10, false, true),
            "con barco se manda el paso"
        );
        assert!(m.posicion_legal(20, 10, true, true));
        assert!(
            !m.posicion_legal(10, 10, true, false),
            "navegando sin poder cruzar"
        );
        assert!(
            m.posicion_legal(10, 10, true, true),
            "navegando hacia tierra decide el servidor"
        );
        m.bm(10, 10).unwrap().bloqueado = true;
        assert!(!m.posicion_legal(10, 10, true, true));
        m.bm(11, 10).unwrap().personaje = 5;
        assert!(!m.posicion_legal(11, 10, false, true));
    }

    /// `HayFogata`: la fogata más cerca a 8 baldosas a los costados y 6 arriba o abajo.
    #[test]
    fn fogata_cerca() {
        let mut m = Mundo::new();
        (m.user_x, m.user_y) = (50, 50);
        assert_eq!(m.fogata_cerca(), None);
        let fogata = |g| {
            Some(ObjSuelo {
                anim: Anim {
                    grh: g,
                    ..Default::default()
                },
                nombre: String::new(),
            })
        };
        m.bm(58, 50).unwrap().obj = fogata(GRH_FOGATA);
        assert_eq!(m.fogata_cerca(), Some(8));
        m.bm(50, 53).unwrap().obj = fogata(GRH_FOGATA);
        assert_eq!(m.fogata_cerca(), Some(3));
        m.bm(50, 53).unwrap().obj = fogata(1);
        m.bm(58, 50).unwrap().obj = None;
        m.bm(50, 57).unwrap().obj = fogata(GRH_FOGATA);
        assert_eq!(m.fogata_cerca(), None, "a 7 hacia abajo ya no se oye");
    }

    /// `SendNight`: el tinte baja hasta (170, 170, 170) y vuelve a blanco.
    #[test]
    fn luz_de_noche() {
        let mut m = Mundo::new();
        m.noche = true;
        m.avanzar_luz(100.0);
        assert!(m.luz.r < 1.0 && m.luz.r > LUZ_NOCHE);
        m.avanzar_luz(5000.0);
        assert_eq!(m.luz.r, LUZ_NOCHE);
        assert_eq!((m.luz.g, m.luz.b, m.luz.a), (LUZ_NOCHE, LUZ_NOCHE, 1.0));
        m.noche = false;
        m.avanzar_luz(5000.0);
        assert_eq!(m.luz.r, 1.0);
    }

    #[test]
    fn area() {
        let mut m = Mundo::new();
        m.cambio_de_area(50, 50);
        assert_eq!(m.area, (36, 62, 36, 62));
    }
}

#[cfg(test)]
mod tests_colores {
    use super::*;

    #[test]
    fn colores_por_faccion() {
        let rgb = |p| {
            color_faccion(p).map(|c| {
                (
                    (c.r * 255.0) as u8,
                    (c.g * 255.0) as u8,
                    (c.b * 255.0) as u8,
                )
            })
        };
        // Imperiales (ciudadano y armada) comparten el azul.
        assert_eq!(rgb(2), rgb(6));
        let azul = rgb(2).unwrap();
        assert!(azul.2 > azul.0 && azul.2 > azul.1);
        let gris = rgb(1).unwrap();
        assert!(gris.0 == gris.1 && gris.1 == gris.2);
        let rojo = rgb(3).unwrap();
        assert!(rojo.0 > 200 && rojo.1 < 80 && rojo.2 < 80);
        let naranja = rgb(4).unwrap();
        assert!(naranja.0 == 255 && naranja.1 > 100 && naranja.2 < 50);
        assert!(rgb(0).is_none());
        assert!(rgb(9).is_none());
    }

    #[test]
    fn pasar_a_renegado() {
        assert_eq!(priv_tras_estado(2, true), PRIV_RENEGADO);
        assert_eq!(priv_tras_estado(6, true), PRIV_RENEGADO);
        assert_eq!(priv_tras_estado(4, true), PRIV_RENEGADO);
        assert_eq!(priv_tras_estado(3, true), 3);
        assert_eq!(priv_tras_estado(5, true), 5);
        assert_eq!(priv_tras_estado(1, false), 1);
        assert_eq!(priv_tras_estado(2, false), 2);
    }
}

#[cfg(test)]
mod tests_nombres_tapados {
    use super::*;

    /// P-19: el nombre de otro tapado por una pared o un árbol de más abajo no se ve; bajo un
    /// techo se apaga con el techo; el propio se ve siempre.
    #[test]
    fn nombre_tapado_por_estructuras() {
        // Libre: se ve.
        assert_eq!(alfa_nombre(false, false, false, 255.0), 1.0);
        // Detrás de la capa 3 (pared, frente de una casa, árbol): no se ve.
        assert_eq!(alfa_nombre(false, true, false, 255.0), 0.0);
        assert_eq!(alfa_nombre(false, true, true, 0.0), 0.0);
        // Bajo un techo dibujado (uno está afuera): no se ve; con el techo ya transparente
        // (uno entró a una casa) sí, y a mitad del desvanecido, a medias.
        assert_eq!(alfa_nombre(false, false, true, 255.0), 0.0);
        assert_eq!(alfa_nombre(false, false, true, 0.0), 1.0);
        assert!((alfa_nombre(false, false, true, 127.5) - 0.5).abs() < 1e-6);
        // El propio, siempre.
        assert_eq!(alfa_nombre(true, true, true, 255.0), 1.0);
        // Los diálogos sólo los tapa un techo (en el viejo van después de la capa 3).
        assert_eq!(alfa_dialogo(false, true, 255.0), 0.0);
        assert_eq!(alfa_dialogo(false, false, 255.0), 1.0);
        assert_eq!(alfa_dialogo(true, true, 255.0), 1.0);
        // Tapado si lo están 2 de los 3 puntos del texto.
        assert!(!texto_tapado(0));
        assert!(!texto_tapado(1));
        assert!(texto_tapado(2));
        assert!(texto_tapado(3));
        let p = puntos_texto(100.0, 50.0);
        assert_eq!(p[1], (100.0, 50.0));
        assert!(p[0].0 < 100.0 && p[2].0 > 100.0);
    }
}

#[cfg(test)]
mod tests_textos_animados {
    use super::*;

    #[test]
    fn entra_desde_abajo_y_aparece() {
        let (dy, a) = anim_texto(0.0, 5000.0, false);
        assert_eq!(dy, SUBIDA_TEXTO_PX);
        assert_eq!(a, 0.0);
        // A mitad de camino ya subió más de la mitad (frena al llegar) y se ve bastante.
        let (dy, a) = anim_texto(ENTRADA_TEXTO_MS / 2.0, 5000.0, false);
        assert!(dy > 0.0 && dy < SUBIDA_TEXTO_PX / 2.0, "{dy}");
        assert!(a > 0.5 && a < 1.0, "{a}");
        // Terminada la entrada queda quieto y opaco para siempre (un diálogo no se mueve).
        for edad in [ENTRADA_TEXTO_MS, 1000.0, 4000.0] {
            assert_eq!(anim_texto(edad, 10.0, false), (0.0, 1.0));
        }
    }

    #[test]
    fn sube_y_aparece_sin_volver_atras() {
        let mut antes = anim_texto(0.0, 5000.0, false);
        for k in 1..=30 {
            let ahora = anim_texto(k as f32 * 8.0, 5000.0, false);
            assert!(ahora.0 <= antes.0 && ahora.1 >= antes.1, "{k}: {antes:?} -> {ahora:?}");
            antes = ahora;
        }
    }

    #[test]
    fn numero_sigue_subiendo_y_se_apaga_al_final() {
        let (dy1, a1) = anim_texto(1000.0, 4000.0, true);
        let (dy2, a2) = anim_texto(3000.0, 2000.0, true);
        assert!(dy1 < 0.0 && dy2 < dy1, "{dy1} {dy2}");
        assert_eq!((a1, a2), (1.0, 1.0));
        let (_, a) = anim_texto(5000.0, SALIDA_NUMERO_MS / 2.0, true);
        assert!((a - 0.5).abs() < 1e-6, "{a}");
        assert_eq!(anim_texto(5300.0, 0.0, true).1, 0.0);
        assert_eq!(anim_texto(5400.0, -50.0, true).1, 0.0);
    }

    #[test]
    fn numeros_de_dano() {
        for t in ["37", "¡146!", "-12", "+30", " 5 "] {
            assert!(es_numero_dano(t), "{t}");
        }
        for t in ["", "¡!", "Hola", "In Vax Por", "12 de daño", "+"] {
            assert!(!es_numero_dano(t), "{t}");
        }
    }
}

#[cfg(test)]
mod tests_adelantos {
    use super::*;

    /// C-213: cada archivo una vez, con todas las baldosas donde está, y las animaciones con
    /// todos sus cuadros.
    #[test]
    fn junta_los_graficos_del_mapa() {
        use ao_recursos::indices::{Graficos, GrhData};
        let simple = |n: u32, archivo: u32| Some(GrhData { frames: vec![n], archivo, ancho: 32, alto: 32, ..Default::default() });
        let mut g = Graficos { grh: vec![None; 10], ..Default::default() };
        g.grh[1] = simple(1, 500);
        g.grh[2] = simple(2, 501);
        g.grh[3] = simple(3, 502);
        g.grh[4] = Some(GrhData { frames: vec![2, 3], ..Default::default() });
        let mut bs = vec![Baldosa::default(); 10000];
        let poner = |bs: &mut Vec<Baldosa>, x: i32, y: i32, capa: usize, grh: i32| bs[idx(x, y)].capa[capa].grh = grh;
        poner(&mut bs, 1, 1, 0, 1);
        poner(&mut bs, 1, 1, 2, 1);
        poner(&mut bs, 100, 100, 0, 1);
        poner(&mut bs, 50, 7, 1, 4);
        poner(&mut bs, 51, 7, 1, 9); // no existe
        assert_eq!(
            graficos_del_mapa(&g, &bs),
            vec![(500, vec![(1, 1), (100, 100)]), (501, vec![(50, 7)]), (502, vec![(50, 7)])]
        );
    }
}
