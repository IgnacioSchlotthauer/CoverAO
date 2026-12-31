//! Estado completo del cliente: pantallas, datos del personaje, ventanas abiertas.

use crate::mensajes::Tipo;
use std::collections::VecDeque;
use std::path::PathBuf;

use ao_protocol::ClientPacket;
use macroquad::prelude::*;

use crate::config::Config;
use crate::mundo::Mundo;
use crate::recursos::Recursos;
use crate::red::Red;
use crate::sonido::Sonido;
use crate::ui::Ui;

/// Nombre del juego que ve el jugador (título de la ventana, pantallas, avisos, etiqueta del
/// staff...). Uno solo para poder cambiarlo (C-195; antes "CoverAO"). Los logos dibujados en
/// las imágenes (`assets/clasica/{conectar,cuenta,creapj}.jpg`) se regeneran con
/// `assets/clasica/logo/rehacer_logo.py`.
pub const NOMBRE_JUEGO: &str = "LegionAO";
/// La página del juego. Vacía mientras no esté en línea: los botones "Sitio web" no se muestran.
pub const SITIO: &str = "";

/// Casillas del inventario del VB6 (y de un servidor que no manda `DisposicionInventario`).
pub const MAX_INVENTARIO: usize = 25;
/// D-439: casillas con el inventario 6×6.
pub const MAX_INVENTARIO_NUEVO: usize = 36;
/// D-439: primera casilla (del servidor, desde 1) de las ranuras de equipo.
pub const PRIMERA_RANURA: u8 = 37;
/// D-439: ranuras de equipo (arma, armadura, casco, escudo, barca, montura, runa).
pub const NUM_RANURAS: usize = 7;
pub const MAX_HECHIZOS: usize = 35;
pub const MAX_BANCO: usize = 40;
pub const MAX_NPC: usize = 50;
pub const NUM_SKILLS: usize = 27;
pub const FLAGORO: u8 = MAX_INVENTARIO as u8 + 1;

pub const RAZAS: [&str; 6] = ["Humano", "Elfo", "Drow", "Gnomo", "Enano", "Orco"];
pub const CLASES: [&str; 18] = [
    "Clérigo",
    "Mago",
    "Guerrero",
    "Asesino",
    "Ladrón",
    "Bardo",
    "Druida",
    "Gladiador",
    "Paladín",
    "Cazador",
    "Pescador",
    "Herrero",
    "Leñador",
    "Minero",
    "Carpintero",
    "Sastre",
    "Mercenario",
    "Nigromante",
];
pub const SKILLS: [&str; NUM_SKILLS] = [
    "Tácticas de combate",
    "Combate con armas",
    "Artes marciales",
    "Apuñalar",
    "Armas arrojadizas",
    "Armas de proyectiles",
    "Defensa con escudos",
    "Magia",
    "Resistencia mágica",
    "Meditar",
    "Ocultarse",
    "Domar animales",
    "Música",
    "Robar",
    "Comercio",
    "Supervivencia",
    "Liderazgo",
    "Pesca",
    "Minería",
    "Talar árboles",
    "Botánica",
    "Herrería",
    "Carpintería",
    "Alquimia",
    "Sastrería",
    "Navegación",
    "Equitación",
];
pub const ATRIBUTOS: [&str; 5] = [
    "Fuerza",
    "Agilidad",
    "Inteligencia",
    "Carisma",
    "Constitución",
];

pub fn nombre_raza(n: u8) -> &'static str {
    RAZAS
        .get((n as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("?")
}
pub fn nombre_clase(n: u8) -> &'static str {
    CLASES
        .get((n as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("?")
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Pantalla {
    Conectar,
    CrearCuenta,
    Cuenta,
    CrearPj,
    Juego,
    /// Recuperar la contraseña con la respuesta secreta (D-208).
    Recuperar,
}

/// Qué hacer cuando se abre la conexión.
#[derive(Clone, PartialEq, Debug)]
pub enum AlConectar {
    Nada,
    EntrarCuenta,
    /// Lleva el nombre y la contraseña de la cuenta nueva: pasan a la pantalla de entrada recién cuando
    /// el servidor dice que la creó (C-253).
    CrearCuenta {
        nombre: String,
        clave: String,
        mail: String,
        pregunta: u8,
        respuesta: String,
    },
    /// Mandar `RECUPERAR ...` (D-208): el servidor contesta y cierra.
    Recuperar(String),
}

#[derive(Clone, Default, Debug)]
pub struct Item {
    pub obj: i16,
    pub nombre: String,
    pub cantidad: i32,
    pub equipado: bool,
    pub grh: i16,
    pub tipo: u8,
    pub max_hit: i16,
    pub min_hit: i16,
    pub def: i16,
    pub precio: f32,
    pub puede_usar: bool,
    /// El servidor dijo que no lo puede usar (`can_use` del inventario).
    pub no_sirve: bool,
}

impl Item {
    pub fn vacio(&self) -> bool {
        self.obj == 0 && self.nombre.is_empty()
    }
}

#[derive(Clone, Default, Debug)]
pub struct Pj {
    pub nombre: String,
    pub cabeza: i16,
    pub cuerpo: i16,
    /// La cara propia (D-553).
    pub cara: i32,
    pub casco: u8,
    #[allow(dead_code)]
    pub arma: u8,
    #[allow(dead_code)]
    pub escudo: u8,
    pub nivel: u8,
    pub mapa: i16,
    pub clase: u8,
    pub color: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Canal {
    Chat,
    Combate,
    Global,
    /// C-239: además de en su solapa, se ven en Chat.
    Clan,
    Grupo,
    Faccion,
}

#[derive(Clone, Debug)]
pub struct Linea {
    pub texto: String,
    pub color: Color,
    pub negrita: bool,
    /// Sin fuente itálica: se guarda por si se agrega.
    #[allow(dead_code)]
    pub italica: bool,
    pub canal: Canal,
    /// Mensaje del global que también sale en la pestaña Chat (anuncios de torneo, C-145).
    pub tambien_chat: bool,
    /// Para las casillas de *Opciones → Consola* (P-91).
    pub tipo: Tipo,
    /// Cuántas veces seguidas llegó (se muestra "(x5)") y cuándo fue la última.
    pub veces: u32,
    pub cuando: f64,
}

impl Linea {
    /// ¿Se ve con la pestaña `f` elegida?
    pub fn se_ve_en(&self, f: Canal) -> bool {
        self.canal == f
            || (f == Canal::Chat && (self.tambien_chat || matches!(self.canal, Canal::Clan | Canal::Grupo | Canal::Faccion)))
    }
}

/// Índice de la línea igual a `texto` (y del mismo canal) entre las últimas, si es reciente.
pub fn linea_igual(consola: &[Linea], texto: &str, canal: Canal, ahora: f64) -> Option<usize> {
    let desde = consola.len().saturating_sub(crate::mensajes::AGRUPAR_LINEAS);
    (desde..consola.len()).rev().find(|&i| {
        let l = &consola[i];
        l.canal == canal
            && l.texto == texto
            && ahora - l.cuando <= crate::mensajes::AGRUPAR_SEGUNDOS
    })
}

/// Anuncios del global que también van a la pestaña Chat: los del torneo ("Torneo> ...") los
/// manda el servidor por la consola global, pero son para todos, no charla (C-145).
pub fn global_tambien_en_chat(texto: &str) -> bool {
    texto.trim_start().starts_with("Torneo>")
}

#[derive(Clone, Default, Debug)]
pub struct MiniStats {
    pub ciudadanos: i32,
    pub renegados: i32,
    pub republicanos: i32,
    pub armada: i32,
    pub caos: i32,
    pub milicianos: i32,
    pub usuarios: i32,
    pub npcs: i16,
    pub clase: u8,
    pub raza: u8,
    pub genero: u8,
}

#[derive(Clone, Default, Debug)]
pub struct Usuario {
    pub nombre: String,
    pub max_hp: i16,
    pub min_hp: i16,
    pub max_man: i16,
    pub min_man: i16,
    pub max_sta: i16,
    pub min_sta: i16,
    pub oro: i32,
    pub nivel: u8,
    pub elu: i32,
    pub exp: i32,
    pub max_agu: u8,
    pub min_agu: u8,
    pub max_ham: u8,
    pub min_ham: u8,
    pub atributos: [u8; 5],
    pub skills: [u8; NUM_SKILLS],
    pub skill_pts: i16,
    /// D-553: la cara propia.
    pub cara: crate::caras::MiCara,
    pub mini: MiniStats,
    pub fuerza: u8,
    pub agilidad: u8,
    pub navegando: bool,
    pub montando: bool,
    pub meditando: bool,
    pub descansando: bool,
    pub paralizado: bool,
    pub ciego: bool,
    pub estupido: bool,
    pub seguro: bool,
    pub seguro_resu: bool,
    pub combate: bool,
    pub pausa: bool,
    /// D-627: la activa y lo que falta para volver a usarlas.
    pub habilidades: crate::habilidades::Propias,
}

impl Usuario {
    pub fn muerto(&self) -> bool {
        self.max_hp > 0 && self.min_hp <= 0
    }
}

/// Diálogo de cantidad (tirar, comprar, vender, depositar...).
#[derive(Clone, Debug)]
pub enum Cantidad {
    Tirar(u8),
    TirarOro,
    /// C-198: depositar o retirar de la bóveda lo arrastrado (casilla desde 1).
    Depositar(u8),
    Retirar(u8),
    /// C-237: guardar en la bóveda del clan (casilla del inventario) o sacar (lugar), desde 1.
    MeterClan(u8),
    SacarClan(u8),
}

#[derive(Default)]
pub struct VComercio {
    pub sel_npc: Option<usize>,
    pub sel_inv: Option<usize>,
    pub cantidad: String,
    pub scroll_npc: usize,
    pub scroll_inv: usize,
    /// Lo elegido se eligió con las flechas: Enter compra o vende (C-198).
    pub teclado: bool,
}

#[derive(Default)]
pub struct VBanco {
    pub sel_banco: Option<usize>,
    pub sel_inv: Option<usize>,
    pub cantidad: String,
    pub oro: String,
    pub scroll_banco: usize,
    pub scroll_inv: usize,
    /// Lo elegido se eligió con las flechas: Enter retira o deposita (C-198).
    pub teclado: bool,
    /// La pestaña de la bóveda que se ve, desde 0 (C-248).
    pub pestania: usize,
}

#[derive(Default)]
pub struct VComercioUsu {
    pub sel_inv: Option<usize>,
    pub cantidad: String,
    pub oferta_otro: Option<Item>,
    pub mi_oferta: Option<(String, i32)>,
    pub scroll: usize,
    /// Interfaz clásica: "Oro" elegido en vez de "Objeto", "Esperando respuesta...", la lista
    /// de la oferta del otro.
    pub oro: bool,
    pub esperando: bool,
    pub sel_otro: Option<usize>,
    pub scroll_otro: usize,
}

#[derive(Default)]
pub struct VHerrero {
    pub pestana: usize,
    /// Elegido y desplazamiento de las grillas (ver [`crate::taller`]).
    pub paneles: crate::taller::Paneles,
    /// Cantidad a fabricar (vacío = 1; ver [`crate::fabricar`]).
    pub cantidad: String,
}

#[derive(Default)]
pub struct VCarpintero {
    pub paneles: crate::taller::Paneles,
    /// Cantidad a fabricar (vacío = 1).
    pub cantidad: String,
}

/// Ventana genérica con una lista de textos (listas de GM, clanes, criaturas...).
pub struct VLista {
    pub titulo: String,
    pub items: Vec<String>,
    pub sel: Option<usize>,
    pub scroll: usize,
    pub tipo: TipoLista,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TipoLista {
    Clanes,
    Entrenador,
    Spawn,
    Sos,
    Propuestas { alianza: bool },
    Informativa,
}

#[derive(Default)]
pub struct VLider {
    pub clanes: Vec<String>,
    pub miembros: Vec<String>,
    pub noticias: String,
    pub solicitudes: Vec<String>,
    pub sel_clan: Option<usize>,
    pub sel_miembro: Option<usize>,
    pub sel_sol: Option<usize>,
    pub s1: usize,
    pub s2: usize,
    pub s3: usize,
}

#[derive(Default)]
pub struct VFundar {
    pub nombre: String,
    pub web: String,
    pub desc: String,
    pub codex: [String; 8],
    /// Interfaz clásica: 0 = `frmGuildFoundation` (nombre y web), 1 = `frmGuildDetails`.
    pub paso: u8,
}

#[derive(Default)]
pub struct VOpciones {
    pub cfg: Config,
    pub esperando_tecla: Option<usize>,
    /// Solapa *Mouse*: el botón con la lista abierta, dónde está la lista y si el
    /// clic de este cuadro es para ella.
    pub raton_abierto: Option<usize>,
    pub raton_scroll: usize,
    pub raton_clic: bool,
    pub pestana: usize,
    /// Solapa *Cuenta*: contraseña actual, nueva y repetida.
    pub claves: [String; 3],
    /// Un botón abrió otra ventana: guardar los cambios y cerrar Opciones.
    pub aceptar: bool,
    /// Solapa *Macros*: al cerrar, abrir "Asignar acción" de este macro.
    pub abrir_macro: Option<usize>,
}

/// Ventana para asignar un macro a una tecla F.
#[derive(Default, Clone)]
pub struct VMacro {
    /// 0..11 (F1..F11).
    pub indice: usize,
    /// Acción elegida (1 comando, 2 hechizo, 3 equipar, 4 usar).
    pub accion: u8,
    pub comando: String,
    /// Casilla "Auto-usar (mantener apretado)".
    pub auto: bool,
}

/// `frmForo`: lista de mensajes, lectura de uno y redacción de uno nuevo.
#[derive(Default)]
pub struct VForo {
    pub mensajes: Vec<(String, String)>,
    pub sel: Option<usize>,
    pub scroll: usize,
    /// 0 = lista, 1 = leyendo el mensaje `sel`, 2 = escribiendo uno nuevo.
    pub modo: u8,
    pub titulo: String,
    pub texto: String,
    pub scroll_texto: usize,
}

/// `frmCorreo` con el correo de V0.9 (D-177, C-040; ver `foro.rs`).
#[derive(Default)]
pub struct VCorreo {
    pub para: String,
    pub mensaje: String,
    pub cantidad: String,
    /// Oro adjunto.
    pub oro: String,
    pub sel_inv: Option<usize>,
    pub scroll_inv: usize,
    pub scroll_msg: usize,
    /// La bandeja que mandó el servidor (`PaqueteExtra::CorreoBandeja`).
    pub cartas: Vec<ao_protocol::Carta>,
    /// Carta elegida.
    pub sel: Option<usize>,
    pub scroll_texto: usize,
    /// Ya llegó alguna bandeja (si no, el servidor no tiene correo).
    pub con_servidor: bool,
    /// Cuándo se mandó la carta que todavía no confirmó el servidor (Enviar queda apagado).
    pub enviando: Option<f64>,
}

/// `frmPanelGm`.
#[derive(Default)]
pub struct VPanelGm {
    pub pestana: usize,
    pub usuarios: Vec<String>,
    pub sel: Option<usize>,
    pub scroll: usize,
    /// Nick sobre el que actúan los botones (`cboListaUsus.Text`: se puede escribir).
    pub nick: String,
}

/// `frmCambiaMotd`.
#[derive(Default)]
pub struct VMotd {
    pub texto: String,
    pub negrita: bool,
    pub cursiva: bool,
}

/// Pregunta con uno o más textos a completar (los `InputBox` del cliente viejo) y, al final,
/// una confirmación opcional (`MsgBox ... vbYesNo`). Ver [`crate::gm`].
#[derive(Default, Clone)]
pub struct VPregunta {
    pub titulo: String,
    /// Textos de cada `InputBox`, en orden.
    pub pasos: Vec<String>,
    pub respuestas: Vec<String>,
    pub actual: String,
    /// Comando a ejecutar: `{0}`, `{1}`... son las respuestas.
    pub plantilla: String,
    /// "¿Seguro...?" antes de ejecutar (`{0}`... también se reemplazan).
    pub confirmar: Option<String>,
    /// Se puede dejar vacío el último paso (`/CHATCOLOR`, motivo de `/BANIP`).
    pub vacio_ok: bool,
}

/// Qué hacer al aceptar una confirmación.
#[derive(Clone, Debug, PartialEq)]
pub enum AlConfirmar {
    /// Ejecutar un comando (como si se escribiera en el chat).
    Comando(String),
    /// `/RETIRAR` sin argumentos: `LeaveFaction`.
    DejarFaccion,
    /// Mandar un comando del servidor nuevo (`PaqueteExtraCliente::Comando`), p. ej.
    /// `/TRANSFERIR` después de preguntar.
    Extra(String),
}

/// Ventanas del juego (todas opcionales; pueden estar varias abiertas).
#[derive(Default)]
pub struct Ventanas {
    pub comercio: Option<VComercio>,
    pub banco: Option<VBanco>,
    pub comercio_usu: Option<VComercioUsu>,
    pub herrero: Option<VHerrero>,
    pub carpintero: Option<VCarpintero>,
    /// Alquimia o Sastrería (D-163/D-164, [`crate::oficios`]).
    pub oficio: Option<crate::oficios::VOficio>,
    /// Misiones de un gobernador o diario (D-191, [`crate::quests`]).
    pub quests: Option<crate::quests::VQuests>,
    pub lista: Option<VLista>,
    pub lider: Option<VLider>,
    pub fundar: Option<VFundar>,
    /// Texto informativo con título (detalles de clan, info de personaje, noticias...).
    pub info: Option<(String, Vec<String>)>,
    pub info_scroll: usize,
    pub estadisticas: bool,
    /// C-263: los atributos que se están repartiendo de nuevo en Estadísticas (battle).
    pub atributos: Option<[u8; 5]>,
    /// C-263: abrir Estadísticas ya con los atributos para repartir.
    pub pidio_atributos: bool,
    pub skills: Option<[u8; NUM_SKILLS]>,
    pub opciones: Option<VOpciones>,
    pub mapa: bool,
    /// Imagen del mapa del mundo: 0 superficie, 1 inframundo, 2 Cover AO.
    pub mapa_capa: u8,
    /// Mapa del lugar donde se está (`frmMap`, al usar un objeto de tipo mapa).
    pub mapa_local: bool,
    /// Asignar un macro (`frmBindKey`).
    pub macro_editar: Option<VMacro>,
    /// Menú del ícono al lado de las pestañas del chat (`Shermie`).
    /// Lista del selector de canal del chat abierta (C-239).
    pub menu_destino: bool,
    pub party: bool,
    pub cantidad: Option<(Cantidad, String)>,
    pub peticion: Option<String>,
    pub solicitud_clan: Option<(String, String)>,
    pub confirmar_salir: bool,
    // Datos que llegan antes de abrir la ventana.
    pub npc_inv: Vec<Item>,
    pub armas_herrero: Vec<ao_protocol::server::SmithItem>,
    pub armaduras_herrero: Vec<ao_protocol::server::SmithItem>,
    pub objetos_carp: Vec<ao_protocol::server::CarpItem>,
    pub foro: Vec<(String, String)>,
    pub foro_v: Option<VForo>,
    pub correo: Option<VCorreo>,
    /// Cartas sin leer según el último `PaqueteExtra::CorreoAviso` (D-177).
    pub correo_sin_leer: u8,
    pub panel_gm: Option<VPanelGm>,
    /// P-17: el panel de `/MOD` ([`crate::gm_mod`]) y si se pidió (espera `ShowGMPanelForm`).
    pub gm_mod: Option<crate::gm_mod::VGmMod>,
    pub gm_mod_pedido: bool,
    /// D-445: la casa de subastas ([`crate::subasta`]).
    pub subasta: Option<crate::subasta::VSubasta>,
    /// C-273: la lista de compras del Proveedor.
    pub compras: Option<crate::compras::VCompras>,
    /// C-248: la tienda por créditos ([`crate::tienda`]).
    pub tienda: Option<crate::tienda::VTienda>,
    /// C-251: el staff le pone la cara a alguien ([`crate::caras`]).
    pub cara: Option<crate::caras::VCara>,
    /// C-252: la cara hecha con la foto del jugador ([`crate::foto`]).
    pub foto: Option<crate::foto::VFoto>,
    pub motd: Option<VMotd>,
    pub pregunta: Option<VPregunta>,
    /// Confirmación (Sí / No) con su texto.
    pub confirmar: Option<(String, AlConfirmar)>,
    /// C-305: lo que pregunta otro jugador (amistad, casamiento): el texto, el comando si acepta y cuándo llegó. No es una ventana: se
    /// sigue jugando.
    pub pregunta_servidor: Option<(String, String, f64)>,
    /// `frmMessageTxt`: los 10 mensajes predefinidos que se están editando.
    pub mensajes_rapidos: Option<Vec<String>>,
    /// `frmtip`: consejo que se está mostrando.
    pub consejo: Option<usize>,
    /// Ventana de amigos (D-205) y lo último que mandó el servidor.
    pub amigos: Option<crate::amigos::VAmigos>,
    pub datos_amigos: crate::amigos::DatosAmigos,
    /// Panel del familiar (D-350) y lo último que mandó el servidor.
    pub familiar: Option<crate::familiar::VFamiliar>,
    pub datos_familiar: Option<ao_protocol::extra::InfoFamiliar>,
    /// Criaturas para elegir y sus habilidades (`FamiliarTipos`, D-351).
    pub tipos_familiar: crate::familiar::TiposFamiliar,
    /// C-199: "Guía de mi clase" y sus datos (`Init/coverao-guia.json`, leídos una vez).
    pub guia: Option<crate::guia_clase::VGuia>,
    /// C-224: el ranking del battle.
    pub ranking: Option<crate::ranking::VRanking>,
    /// C-228: las colas de las arenas y los equipos del battle.
    pub cola: Option<crate::partidas::VCola>,
    /// C-229: títulos, colores y nombre del battle.
    pub titulos: Option<crate::titulos::VTitulos>,
    /// La llave del torneo del battle (D-519).
    pub torneo: Option<crate::torneo::VTorneo>,
    /// La guerra de bandos del battle (D-521).
    pub bandos: Option<crate::bandos::VBandos>,
    /// Los clanes del battle (D-522).
    pub clanes: Option<crate::clanes::VClanes>,
    /// Los clanes del Mundo (D-530).
    pub clan_mundo: Option<crate::clan_mundo::VClanMundo>,
    /// Chat de voz: volumen de cada uno (C-238).
    pub voz: Option<crate::voz::VVoz>,
    pub guia_datos: Option<Option<std::rc::Rc<crate::guia_clase::GuiaDatos>>>,
    /// Oro depositado en el banco (`PaqueteExtra::OroBanco`, D-210).
    pub oro_banco: Option<i32>,
    /// Ventanas no modales abiertas, de la de más abajo a la de arriba (la última abierta o
    /// en la que se hizo clic): Escape cierra sólo la última (C-141).
    pub orden: Vec<Vid>,
}

/// Ventanas no modales (pueden estar varias abiertas a la vez). Ver [`Ventanas::orden`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vid {
    Comercio,
    Banco,
    ComercioUsu,
    Herrero,
    Carpintero,
    Oficio,
    Quests,
    Lider,
    Lista,
    Estadisticas,
    Party,
    MapaLocal,
    Mapa,
    Info,
    Peticion,
    Foro,
    Correo,
    Amigos,
    Familiar,
    PanelGm,
    GmMod,
    Subasta,
    Compras,
    Tienda,
    Cara,
    Foto,
    Guia,
    Ranking,
    Cola,
    Titulos,
    Torneo,
    Bandos,
    Clanes,
    ClanMundo,
    Voz,
}

impl Ventanas {
    /// ¿Hay alguna ventana que tome el teclado? Mientras haya una, las teclas no llegan al
    /// juego (C no cambia el modo combate, Enter no abre el chat...). Son las que en el cliente
    /// viejo eran diálogos: el consejo (`frmtip`), los mensajes predefinidos
    /// (`frmMessageTxt`) y el MOTD (`frmCambiaMotd`) también (C-140).
    pub fn alguna_modal(&self) -> bool {
        self.cantidad.is_some()
            || self.fundar.is_some()
            || self.opciones.is_some()
            || self.solicitud_clan.is_some()
            || self.macro_editar.is_some()
            || self.pregunta.is_some()
            || self.confirmar.is_some()
            || self.consejo.is_some()
            || self.mensajes_rapidos.is_some()
            || self.motd.is_some()
            || self.confirmar_salir
    }

    /// C-290: abierta una ventana donde se guardan, compran o cambian objetos. Mientras tanto las teclas de los macros y los
    /// atajos no usan nada.
    pub fn con_objetos(&self) -> bool {
        self.comercio.is_some() || self.banco.is_some() || self.comercio_usu.is_some() || self.clan_mundo.is_some()
    }

    /// Ventanas no modales abiertas ahora, en un orden fijo. Con la interfaz clásica los skills
    /// son parte de la ventana de estadísticas (`skills` guarda lo que se está repartiendo).
    pub fn abiertas(&self) -> Vec<Vid> {
        let todas = [
            (self.comercio.is_some(), Vid::Comercio),
            (self.banco.is_some(), Vid::Banco),
            (self.comercio_usu.is_some(), Vid::ComercioUsu),
            (self.herrero.is_some(), Vid::Herrero),
            (self.carpintero.is_some(), Vid::Carpintero),
            (self.oficio.is_some(), Vid::Oficio),
            (self.quests.is_some(), Vid::Quests),
            (self.lider.is_some(), Vid::Lider),
            (self.lista.is_some(), Vid::Lista),
            (self.estadisticas, Vid::Estadisticas),
            (self.party, Vid::Party),
            (self.mapa_local, Vid::MapaLocal),
            (self.mapa, Vid::Mapa),
            (self.info.is_some(), Vid::Info),
            (self.peticion.is_some(), Vid::Peticion),
            (self.foro_v.is_some(), Vid::Foro),
            (self.correo.is_some(), Vid::Correo),
            (self.amigos.is_some(), Vid::Amigos),
            (self.familiar.is_some(), Vid::Familiar),
            (self.guia.is_some(), Vid::Guia),
            (self.ranking.is_some(), Vid::Ranking),
            (self.cola.is_some(), Vid::Cola),
            (self.titulos.is_some(), Vid::Titulos),
            (self.torneo.is_some(), Vid::Torneo),
            (self.bandos.is_some(), Vid::Bandos),
            (self.clanes.is_some(), Vid::Clanes),
            (self.clan_mundo.is_some(), Vid::ClanMundo),
            (self.voz.is_some(), Vid::Voz),
            (self.panel_gm.is_some(), Vid::PanelGm),
            (self.gm_mod.is_some(), Vid::GmMod),
            (self.subasta.is_some(), Vid::Subasta),
            (self.compras.is_some(), Vid::Compras),
            (self.tienda.is_some(), Vid::Tienda),
            (self.cara.is_some(), Vid::Cara),
            (self.foto.is_some(), Vid::Foto),
        ];
        todas
            .into_iter()
            .filter(|(a, _)| *a)
            .map(|(_, v)| v)
            .collect()
    }

    /// Pone al día [`Self::orden`]: las que se abrieron van arriba (en el orden fijo de
    /// [`Self::abiertas`] si se abrieron varias juntas) y las que se cerraron salen.
    pub fn actualizar_orden(&mut self) {
        let abiertas = self.abiertas();
        self.orden.retain(|v| abiertas.contains(v));
        for v in abiertas {
            if !self.orden.contains(&v) {
                self.orden.push(v);
            }
        }
    }

    /// Pasa `v` arriba de todo (clic sobre ella).
    pub fn al_frente(&mut self, v: Vid) {
        if let Some(i) = self.orden.iter().position(|x| *x == v) {
            let v = self.orden.remove(i);
            self.orden.push(v);
        }
    }
}

/// C-262: cuánto antes de hora se puede apretar el golpe, el hechizo o la flecha: se guarda y sale
/// solo en cuanto se puede. Alcanza para encadenar golpe y hechizo (`combo`, 400 ms).
pub const ADELANTO: f64 = 0.45;
/// C-262: cuánto vale el clic en el objetivo mientras el servidor contesta que se puede lanzar.
pub const ESPERA_OBJETIVO: f64 = 0.8;
/// `ObjType` de las pociones.
pub const OT_POCIONES: u8 = 11;

/// Cada cuánto acepta el servidor cada acción (ms): los manda al entrar
/// (`PaqueteExtra::Intervalos`, D-457). Los valores de fábrica son los de `Server.ini`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tiempos {
    pub golpe: i16,
    pub hechizo: i16,
    pub flechas: i16,
    pub combo: i16,
    pub pociones: i16,
}

impl Default for Tiempos {
    fn default() -> Self {
        Tiempos { golpe: 1400, hechizo: 1300, flechas: 1300, combo: 400, pociones: 250 }
    }
}

#[derive(Default)]
pub struct Intervalos {
    pub tiempos: Tiempos,
    pub atacar: f64,
    pub hechizo: f64,
    pub usar: f64,
    /// D-361: hora desde la que se puede tomar otra poción (`IntervaloPociones` del servidor).
    pub pocion: f64,
    pub trabajo: f64,
    pub flechas: f64,
    pub mover_chequeo: f64,
    pub actualizar: f64,
    /// C-262: se apretó atacar antes de hora: sale solo cuando se puede.
    pub golpe_guardado: bool,
    /// C-262: clic en el objetivo antes de hora (la baldosa), y hasta cuándo sirve.
    pub objetivo_guardado: Option<((u8, u8), f64)>,
    /// C-262: hasta cuándo se espera el "elegí el objetivo" del hechizo recién pedido.
    pub pidio_hechizo: f64,
}

impl Intervalos {
    fn seg(ms: i16) -> f64 {
        ms.max(0) as f64 / 1000.0
    }
    // Sin margen por la demora de la red: el servidor tolera el adelanto (D-570).
    pub fn t_golpe(&self) -> f64 {
        Self::seg(self.tiempos.golpe)
    }
    pub fn t_hechizo(&self) -> f64 {
        Self::seg(self.tiempos.hechizo)
    }
    pub fn t_flechas(&self) -> f64 {
        Self::seg(self.tiempos.flechas)
    }
    /// Espera entre golpe y hechizo (en los dos sentidos).
    pub fn t_combo(&self) -> f64 {
        Self::seg(self.tiempos.combo)
    }
    /// Entre dos pociones: sin margen (el servidor tolera el adelanto de la red, D-457).
    pub fn t_pocion(&self) -> f64 {
        Self::seg(self.tiempos.pociones)
    }
}

pub struct App {
    pub cfg: Config,
    /// La configuración como estaba en disco la última vez que este cliente la leyó o la
    /// escribió (para no pisar lo que guardó otro cliente abierto; ver [`Config::fusionar`]).
    pub cfg_base: Config,
    /// Ya se avisó en la consola que no se pudo guardar la configuración.
    pub aviso_guardar: bool,
    pub ruta_cfg: PathBuf,
    pub r: Recursos,
    pub ui: Ui,
    pub son: Sonido,
    pub red: Option<Red>,
    pub al_conectar: AlConectar,
    /// C-253: lo que contestó el servidor al crear una cuenta o recuperar la contraseña. Se atiende al
    /// cerrarse la conexión: antes la pantalla podía mostrarlo un cuadro antes y al cerrar parecía que
    /// no había contestado.
    pub contesto: Option<String>,
    /// C-305: el servidor ya mostró la cuenta en esta conexión.
    pub cuenta_mostrada: bool,
    /// C-305: en esta conexión el servidor mandó algún mensaje. Si cierra sin decir nada, no fue por la contraseña.
    pub servidor_hablo: bool,
    /// Ya se volvió a intentar una vez, y cuándo toca hacerlo (`get_time`).
    pub cuenta_reintento: bool,
    pub reconectar_a: Option<f64>,
    pub pantalla: Pantalla,
    pub mundo: Mundo,
    pub mensajes: VecDeque<String>,
    pub conectando: bool,
    /// Entrada cifrada (C-247).
    pub sello: crate::sello::Sello,
    /// C-257: el código por mail de la cuenta.
    pub codigo: crate::codigo::Codigo,
    /// C-258: el paso del tutorial.
    pub tutorial: crate::tutorial::Tutorial,
    /// C-272: los del grupo y las invitaciones.
    pub grupo: crate::grupo::Grupo,

    // Login
    pub cuenta: String,
    pub clave: String,
    pub recordar: bool,
    pub pjs: Vec<Pj>,
    pub pj_sel: Option<usize>,
    /// Página de la lista de personajes: entran diez y la cuenta puede tener más (C-248).
    pub pj_pagina: usize,
    /// Con el que se jugó recién: al volver a la cuenta queda elegido, en su página (P-329).
    pub ultimo_pj: String,
    /// Lo que la cuenta compró de más en la tienda (D-550).
    pub beneficios: crate::tienda::Beneficios,
    /// Qué caras puede elegir la cuenta (C-297).
    pub caras: crate::tienda::Caras,
    /// D-609: el color de cada aspecto propio que no va como se dibujó.
    pub colores: std::collections::HashMap<i16, u8>,
    /// D-639: qué colores tiene de cada skin y cuánto salen, y si la `Tienda` que viene trae sólo lo que cambió.
    pub colores_tienda: (bool, std::collections::HashMap<i16, ao_protocol::tienda::Colores>),
    /// C-251: el retrato del que se tocó.
    pub ficha_cara: Option<crate::caras::Ficha>,
    /// C-252: cómo va la cara con su foto, y qué hacer cuando llegue la tienda.
    pub foto: crate::foto::MiFoto,
    pub foto_al_abrir: Option<crate::foto::AlAbrirTienda>,
    /// La compra que se mandó y todavía no contestó el servidor.
    pub compra_pendiente: Option<crate::tienda::CompraPendiente>,
    /// C-316: el Cofre de la Legión.
    pub cofre: crate::cofre::MiCofre,
    pub nueva_cuenta: [String; 5],
    pub pregunta: usize,
    /// Recuperar la contraseña (D-208): cuenta, respuesta, nueva y repetida.
    pub recuperar: [String; 4],
    /// Borrar un personaje desde la cuenta (D-207): nombre escrito y contraseña de la cuenta.
    pub borrar_pj: Option<[String; 2]>,
    pub crear: crate::pantallas::CrearPj,
    /// Al cerrarse la conexión sin estar jugando, volver a entrar a la cuenta.
    pub reentrar_cuenta: bool,

    // Juego
    pub logged: bool,
    pub user: Usuario,
    /// Las casillas del inventario (25, o 36 con el inventario 6×6 de D-439).
    pub inv: Vec<Item>,
    /// D-439: las ranuras de equipo (casillas 37..=43 del servidor), si el servidor las tiene.
    pub equipo: Vec<Item>,
    /// D-439: el servidor tiene las ranuras de equipo para esta conexión.
    pub con_equipo: bool,
    /// D-439: casilla con la que se tira u ofrece oro (26 como el VB6, o la que diga el servidor).
    pub flag_oro: u8,
    pub banco: Vec<Item>,
    /// D-542: lo que suma la bóveda para fabricar acá (objeto → cantidad); vacío fuera de una ciudad.
    pub boveda_materiales: std::collections::HashMap<i16, i64>,
    pub hechizos: Vec<(i16, String)>,
    pub inv_sel: Option<usize>,
    /// D-439: la ranura de equipo elegida (0..7), para el doble clic.
    pub ranura_sel: Option<usize>,
    pub hech_sel: Option<usize>,
    /// Botones del mouse sobre el mapa (C-254).
    pub raton: crate::raton::Estado,
    pub hech_scroll: usize,
    pub pestana_inv: usize,
    pub consola: Vec<Linea>,
    pub consola_scroll: usize,
    pub escribiendo: bool,
    /// El chat se cerró en este cuadro (el mismo Enter no lo tiene que volver a abrir).
    pub chat_cerrado: bool,
    pub texto_chat: String,
    pub historial: Vec<String>,
    pub historial_i: usize,
    pub usando_skill: u8,
    pub iv: Intervalos,
    pub ping_enviado: Option<f64>,
    pub ping_ms: Option<u32>,
    pub ping_manual: bool,
    pub proximo_ping: f64,
    pub v: Ventanas,
    pub mostrar_fps: bool,
    pub fps_suave: f32,
    pub rt_mundo: Option<RenderTarget>,
    pub salir_app: bool,
    pub ultimo_minimapa: Option<(i16, Texture2D)>,
    pub ultimo_cuadro: f64,
    /// Rectángulos de las ventanas abiertas (este cuadro y el anterior), para que los clicks
    /// sobre una ventana no lleguen al mapa ni al panel de abajo.
    pub zonas: Vec<crate::ui::R>,
    pub zonas_prev: Vec<crate::ui::R>,
    /// Rectángulos de cada ventana no modal del cuadro anterior (para pasarla al frente con un
    /// clic, ver [`Ventanas::orden`]).
    pub zonas_vid: Vec<(Vid, crate::ui::R)>,
    pub zonas_vid_prev: Vec<(Vid, crate::ui::R)>,
    /// C-289: el trabajo o el ataque que sigue solo.
    pub continuo: crate::continuo::Continuo,
    /// Auto-usar (macros F10/F11 con acción 5): casilla, hora del último `UseItem` y si ya llegó
    /// el `ChangeInventorySlot` de esa casilla después de mandarlo.
    pub auto_uso: Option<(u8, f64, bool)>,
    /// Auto-usar de un hechizo o comando: macro y hora de la última vez.
    pub auto_otro: Option<(usize, f64)>,
    /// Macro que se está auto-usando en este cuadro (se marca en su cuadro).
    pub auto_activo: Option<usize>,
    /// Última escala de dibujo (píxeles físicos por píxel del lienzo) y desde cuándo: las
    /// imágenes nítidas se rehacen cuando el tamaño de la ventana deja de cambiar.
    pub escala_estable: (f32, f64),
    /// C-212: próxima imagen a precargar, desde cuándo y para qué escala (`precargar_imagenes`).
    pub precarga: (usize, f64, f32),
    /// Ya se ajustó el tamaño de la ventana a la escala de la pantalla (DPI alto).
    /// `Init/coverao-datos.json` (descripción de los objetos); se lee la primera vez que hace
    /// falta. `Some(None)` = no está.
    pub datos: Option<Option<std::rc::Rc<crate::datos_juego::DatosJuego>>>,
    /// Mapa del lugar dibujado a 6 píxeles por baldosa (`frmMap`), por número de mapa.
    pub mapa_local_rt: Option<(i16, RenderTarget)>,
    /// Mapa del mundo armado con los mapas (ver [`crate::mapa_mundo`]).
    pub mapa_mundo: crate::mapa_mundo::Estado,
    /// Objeto o hechizo que se está arrastrando a la barra de atajos.
    pub arrastre: Option<crate::atajos::Arrastre>,
    /// Casillas donde soltar lo arrastrado, anotadas en este cuadro (ver [`crate::arrastre`]).
    pub destinos: Vec<(crate::ui::R, crate::arrastre::Destino, usize)>,
    /// Flecha que se mantiene apretada y cuándo repite (ver [`crate::navegar`]).
    pub flecha_rep: Option<(KeyCode, f64)>,
    /// Botón de skill que se mantiene apretado en Estadísticas: (skill, +1/−1, próxima vez).
    pub skill_rep: Option<(usize, i32, f64)>,
    /// El cursor del sistema está escondido (se dibuja el del juego).
    pub cursor_oculto: bool,
    /// Estado del servidor en la pantalla de conexión.
    pub sonda: crate::sonda::Sonda,
    /// Mostrar la contraseña en la pantalla de conexión.
    pub ver_clave: bool,
    /// Aviso que se muestra dentro del panel de conexión (en vez de una ventana suelta).
    pub aviso_login: Option<String>,
    /// Novedades del panel "Noticias" (C-283). `None`: no hay archivo.
    pub novedades: Option<crate::novedades::Novedades>,
    /// Se está cambiando la dirección del servidor en el inicio.
    pub ver_direccion: bool,
    /// Hasta cuándo (`get_time`) se muestra sobre la vista "Presioná C para el modo combate":
    /// al intentar atacar sin el modo o cuando una criatura te pega sin él (C-071).
    pub aviso_combate: f64,
    /// El personaje se acaba de crear en esta sesión: el primer consejo es el del modo combate.
    pub recien_creado: bool,
    /// Estilo de controles (windows, medieval, oscuro) guardado por [`App::ventana_oscura`].
    pub estilo_oscuro: Option<(bool, bool, bool)>,
    /// Ya se pidió la música del menú.
    pub musica_menu: bool,
    /// Textura del guantelete (cursor normal), cargada la primera vez.
    pub cursor_tex: Option<macroquad::texture::Texture2D>,
    /// "Fabricar N" de herrería o carpintería en curso (ver [`crate::fabricar`]).
    pub fabricacion: Option<crate::fabricar::Fabricacion>,
    /// Contraseña nueva pedida desde Opciones → Cuenta, hasta que el servidor conteste.
    pub clave_pedida: Option<String>,
    /// Modo de pantalla aplicado (ver [`crate::pantalla`]); `None` = todavía el de arranque.
    pub modo_pantalla: Option<crate::pantalla::Modo>,
    /// Versión del parche instalado (`version-cliente.json` del actualizador), para mostrarla
    /// en la pantalla de conexión. `None` = todavía no se leyó.
    pub parche: Option<crate::pantalla::Parche>,
    /// Último mapa del que se avisó la zona (segura / enemiga), ver [`crate::zonas`].
    pub zona_avisada: Option<(i16, crate::zonas::Zona)>,
    /// Nombre del mapa al que se acaba de entrar y hasta cuándo se muestra ("Nombre en el
    /// mapa" de `frmOpciones`).
    pub cartel_mapa: Option<(String, f64)>,
    /// Ya se mostró el consejo del día en esta sesión del programa.
    pub ya_dio_consejo: bool,
    /// Último giro pedido al servidor (`ChangeHeading`) y hasta cuándo no repetirlo.
    pub rumbo_pedido: Option<(u8, f64)>,
    /// Modo Battlemap (C-220): se prende con `ModoBattle` y se apaga al cambiar de conexión.
    pub battle: crate::battle::Estado,
    /// El clan del Mundo (C-237).
    pub clan_mundo: crate::clan_mundo::ClanMundo,
    /// Chat de voz (C-238).
    pub voz: crate::voz::Voz,
    /// Cuadros que faltan para pasar a pantalla completa sin bordes (0 = nada pendiente).
    pub sin_bordes_en: u8,
    /// Lo mismo para darle su tamaño a la ventana al salir de la pantalla completa.
    pub tamano_en: u8,
}

impl App {
    pub fn new(cfg: Config, ruta_cfg: PathBuf, r: Recursos) -> App {
        let ui = Ui::new(r.fuente.clone(), r.fuente_negrita.clone());
        let dias = crate::novedades::de_la_carpeta(&r.dir);
        let novedades = (!dias.is_empty()).then(|| crate::novedades::Novedades { dias, ..Default::default() });
        let son = Sonido::new(&r.dir, &cfg.sonido);
        let mut mundo = Mundo::new();
        mundo.nombres = cfg.juego.nombres;
        let recordar = cfg.cuenta.recordar;
        let cuenta = if recordar {
            cfg.cuenta.nombre.clone()
        } else {
            String::new()
        };
        let mostrar_fps = cfg.video.mostrar_fps;
        App {
            cfg_base: cfg.clone(),
            aviso_guardar: false,
            cfg,
            ruta_cfg,
            r,
            ui,
            son,
            red: None,
            al_conectar: AlConectar::Nada,
            contesto: None,
            cuenta_mostrada: false,
            servidor_hablo: false,
            cuenta_reintento: false,
            reconectar_a: None,
            pantalla: Pantalla::Conectar,
            mundo,
            mensajes: VecDeque::new(),
            conectando: false,
            sello: Default::default(),
            codigo: Default::default(),
            tutorial: Default::default(),
            grupo: Default::default(),
            cuenta,
            clave: String::new(),
            recordar,
            pjs: Vec::new(),
            pj_sel: None,
            pj_pagina: 0,
            ultimo_pj: String::new(),
            beneficios: Default::default(),
            caras: Default::default(),
            colores: Default::default(),
            colores_tienda: Default::default(),
            ficha_cara: None,
            foto: Default::default(),
            foto_al_abrir: None,
            compra_pendiente: None,
            cofre: Default::default(),
            nueva_cuenta: Default::default(),
            recuperar: Default::default(),
            borrar_pj: None,
            pregunta: 0,
            crear: Default::default(),
            reentrar_cuenta: false,
            logged: false,
            user: Usuario::default(),
            inv: vec![Item::default(); MAX_INVENTARIO],
            equipo: vec![Item::default(); NUM_RANURAS],
            con_equipo: false,
            flag_oro: FLAGORO,
            banco: vec![Item::default(); MAX_BANCO],
            boveda_materiales: Default::default(),
            hechizos: vec![(0, String::new()); MAX_HECHIZOS],
            inv_sel: None,
            ranura_sel: None,
            hech_sel: None,
            raton: Default::default(),
            hech_scroll: 0,
            pestana_inv: 0,
            consola: Vec::new(),
            consola_scroll: 0,
            escribiendo: false,
            chat_cerrado: false,
            texto_chat: String::new(),
            historial: Vec::new(),
            historial_i: 0,
            usando_skill: 0,
            iv: Intervalos::default(),
            ping_enviado: None,
            ping_ms: None,
            ping_manual: false,
            proximo_ping: 0.0,
            v: Ventanas::default(),
            mostrar_fps,
            fps_suave: 60.0,
            rt_mundo: None,
            salir_app: false,
            ultimo_minimapa: None,
            ultimo_cuadro: 0.0,
            zonas: Vec::new(),
            zonas_prev: Vec::new(),
            zonas_vid: Vec::new(),
            zonas_vid_prev: Vec::new(),
            continuo: Default::default(),
            auto_uso: None,
            auto_otro: None,
            auto_activo: None,
            escala_estable: (0.0, 0.0),
            precarga: (0, 0.0, 0.0),
            datos: None,
            mapa_local_rt: None,
            mapa_mundo: Default::default(),
            arrastre: None,
            destinos: Vec::new(),
            flecha_rep: None,
            skill_rep: None,
            cursor_oculto: false,
            sonda: Default::default(),
            ver_clave: false,
            aviso_login: None,
            novedades,
            ver_direccion: false,
            aviso_combate: 0.0,
            recien_creado: false,
            estilo_oscuro: None,
            musica_menu: false,
            cursor_tex: None,
            fabricacion: None,
            clave_pedida: None,
            modo_pantalla: None,
            parche: None,
            zona_avisada: None,
            cartel_mapa: None,
            ya_dio_consejo: false,
            rumbo_pedido: None,
            battle: Default::default(),
            clan_mundo: Default::default(),
            voz: Default::default(),
            sin_bordes_en: 0,
            tamano_en: 0,
        }
    }

    pub fn enviar(&mut self, p: ClientPacket) {
        // D-361: el servidor acepta una poción cada 250 ms (`IntervaloPociones`) e ignora las
        // adelantadas; no se mandan (doble clic, U, atajos, macros y auto-usar pasan por acá).
        if let ClientPacket::UseItem { slot } = p {
            if self.es_pocion(slot) {
                let t = get_time();
                if t < self.iv.pocion {
                    return;
                }
                self.iv.pocion = t + self.iv.t_pocion();
            }
        }
        if let Some(red) = self.red.as_mut() {
            red.enviar(p);
        }
    }

    /// ¿La casilla `slot` (1..) tiene una poción?
    pub fn es_pocion(&self, slot: u8) -> bool {
        self.inv
            .get((slot as usize).wrapping_sub(1))
            .is_some_and(|it| !it.vacio() && it.tipo == OT_POCIONES)
    }

    /// `/CI objeto cantidad`: el paquete `CreateItem` del VB6 lleva la cantidad después del
    /// objeto (`WriteCreateItem`), pero `ClientPacket::CreateItem` sólo trae el objeto.
    pub fn enviar_crear_item(&mut self, obj: i16, cantidad: i16) {
        if let Some(red) = self.red.as_mut() {
            red.enviar_con_cola(ClientPacket::CreateItem { obj }, &cantidad.to_le_bytes());
        }
    }

    /// Paquete extra para el servidor nuevo (comandos de chat nuevos y correo, D-175..D-179).
    pub fn enviar_extra(&mut self, p: ao_protocol::PaqueteExtraCliente) {
        if let Some(red) = self.red.as_mut() {
            red.enviar_extra(&p);
        }
    }

    /// Un comando de chat que sólo tiene el servidor nuevo (`/GLOBAL`, `/TRANSFERIR`...), sin la barra.
    pub fn comando_extra(&mut self, texto: impl Into<String>) {
        self.enviar_extra(ao_protocol::PaqueteExtraCliente::Comando {
            texto: texto.into(),
        });
    }

    pub fn mensaje(&mut self, m: impl Into<String>) {
        let m = m.into();
        crate::registro::info(&format!("mensaje: {m}"));
        if self.mensajes.len() < 8 {
            self.mensajes.push_back(m);
        }
    }

    /// Agrega una línea a la consola.
    pub fn consola(
        &mut self,
        texto: impl Into<String>,
        color: Color,
        negrita: bool,
        italica: bool,
        canal: Canal,
    ) {
        let texto: String = texto.into();
        let tipo = crate::mensajes::tipo(&texto);
        self.consola_tipo(texto, color, negrita, italica, canal, tipo);
    }

    /// [`Self::consola`] con el tipo de mensaje ya sabido (las palabras mágicas).
    pub fn consola_tipo(
        &mut self,
        texto: String,
        color: Color,
        negrita: bool,
        italica: bool,
        canal: Canal,
        tipo: Tipo,
    ) {
        let tambien_chat = canal == Canal::Global && global_tambien_en_chat(&texto);
        let ahora = get_time();
        for l in texto.split(['\r', '\n']).filter(|l| !l.is_empty()) {
            let mut veces = 1;
            if self.cfg.consola.agrupar {
                if let Some(i) = linea_igual(&self.consola, l, canal, ahora) {
                    // Una igual hace un momento: se junta y pasa abajo de todo.
                    if self.linea_a_la_vista(i) {
                        self.consola_scroll = self.consola_scroll.saturating_sub(1);
                    }
                    veces = self.consola.remove(i).veces + 1;
                }
            }
            self.consola.push(Linea {
                texto: l.to_string(),
                color,
                negrita,
                italica,
                canal,
                tambien_chat,
                tipo,
                veces,
                cuando: ahora,
            });
            // Leyendo hacia atrás, el texto queda quieto; las que no se ven no lo mueven.
            if self.consola_scroll > 0 && self.linea_a_la_vista(self.consola.len() - 1) {
                self.consola_scroll += 1;
            }
        }
        let max = self.cfg.juego.lineas_consola.max(50);
        if self.consola.len() > max {
            let sobra = self.consola.len() - max;
            self.consola.drain(..sobra);
        }
    }

    /// ¿Se muestra con el canal y los tipos elegidos?
    fn linea_a_la_vista(&self, i: usize) -> bool {
        let (l, c) = (&self.consola[i], &self.cfg.consola);
        c.muestra(l.tipo) && c.filtro().map_or(true, |f| l.se_ve_en(f))
    }

    /// Mensaje rojo en negrita en la consola de combate (como `AddtoRichTextBox(RecCombat, ..., 255,0,0,True)`).
    pub fn combate(&mut self, texto: impl Into<String>) {
        self.consola(
            texto,
            Color::from_rgba(255, 0, 0, 255),
            true,
            false,
            Canal::Combate,
        );
    }

    /// Mensaje con un `FontType` del cliente viejo.
    pub fn consola_fuente(&mut self, texto: impl Into<String>, fuente: u8, canal: Canal) {
        let (c, b, i) = fuente_color(fuente);
        self.consola(texto, c, b, i, canal);
    }

    /// Conecta (o reconecta) al servidor configurado.
    pub fn conectar(&mut self, accion: AlConectar) {
        if let Some(mut r) = self.red.take() {
            r.cerrar();
        }
        // C-220: las cuentas se crean y se recuperan siempre en el mundo.
        let dir = match accion {
            AlConectar::CrearCuenta { .. } | AlConectar::Recuperar(_) => self.cfg.direccion_mundo(),
            _ => self.cfg.direccion(),
        };
        self.battle = Default::default();
        self.clan_mundo = Default::default();
        self.caras = Default::default();
        self.mundo.colores_nombre.clear();
        self.mundo.zona = None;
        self.mundo.peligros.clear();
        self.tutorial = Default::default();
        self.mundo.huella = None;
        crate::registro::info(&format!("conectando a {dir}"));
        self.sello_nuevo(&dir);
        self.red = Some(Red::conectar(&dir));
        self.al_conectar = accion;
        self.contesto = None;
        self.cuenta_mostrada = false;
        self.servidor_hablo = false;
        self.reconectar_a = None;
        self.conectando = true;
    }

    pub fn desconectar(&mut self) {
        if let Some(mut r) = self.red.take() {
            r.cerrar();
        }
        self.reconectar_a = None;
        self.conectando = false;
    }

    /// Vuelve todo el estado del juego a cero (al salir o desconectarse).
    pub fn reiniciar_juego(&mut self) {
        self.logged = false;
        if let Some(c) = self.compra_pendiente.as_mut() {
            c.se_corto();
        }
        self.cofre.se_corto();
        self.desconectar_voz();
        self.tutorial = Default::default(); // C-308: era del personaje que salió.
        let nombres = self.mundo.nombres;
        self.mundo = Mundo::new();
        self.mundo.nombres = nombres;
        self.user = Usuario::default();
        self.inv = vec![Item::default(); MAX_INVENTARIO];
        self.equipo = vec![Item::default(); NUM_RANURAS];
        self.con_equipo = false;
        self.flag_oro = FLAGORO;
        self.banco = vec![Item::default(); self.beneficios.boveda as usize];
        self.hechizos = vec![(0, String::new()); MAX_HECHIZOS];
        self.inv_sel = None;
        self.hech_sel = None;
        self.v = Ventanas::default();
        self.continuo = Default::default();
        self.arrastre = None;
        self.fabricacion = None;
        self.clave_pedida = None;
        self.zona_avisada = None;
        self.cartel_mapa = None;
        self.auto_uso = None;
        self.mapa_local_rt = None;
        self.usando_skill = 0;
        self.escribiendo = false;
        self.texto_chat.clear();
        self.ping_ms = None;
        self.ping_enviado = None;
        self.son.parar_musica();
        // Al volver a la pantalla de inicio suena otra vez su música.
        self.musica_menu = false;
    }

    pub fn guardar_config(&mut self) {
        if self.recordar {
            self.cfg.cuenta.recordar = true;
            self.cfg.cuenta.nombre = self.cuenta.clone();
        } else {
            self.cfg.cuenta.recordar = false;
            self.cfg.cuenta.nombre.clear();
        }
        self.cfg.juego.nombres = self.mundo.nombres;
        self.cfg.video.mostrar_fps = self.mostrar_fps;
        // Si otro cliente abierto en la misma carpeta guardó algo mientras tanto, se conserva
        // (sólo se escribe encima lo que cambió en este).
        if let Some(disco) = Config::leer_si_esta(&self.ruta_cfg) {
            if disco != self.cfg_base {
                self.cfg = Config::fusionar(&self.cfg_base, &self.cfg, &disco);
                self.mundo.nombres = self.cfg.juego.nombres;
                self.mostrar_fps = self.cfg.video.mostrar_fps;
            }
        }
        match self.cfg.guardar(&self.ruta_cfg) {
            Ok(()) => self.cfg_base = self.cfg.clone(),
            Err(e) => {
                crate::registro::error(&format!(
                    "no se pudo guardar la configuración en {}: {e}",
                    self.ruta_cfg.display()
                ));
                if !self.aviso_guardar && self.pantalla == Pantalla::Juego {
                    self.aviso_guardar = true;
                    self.consola(
                        format!("No se pudo guardar la configuración en {} ({e}). Los cambios se pierden al cerrar el juego: probá con la carpeta del juego fuera de Archivos de programa o de OneDrive.", self.ruta_cfg.display()),
                        crate::clasica::rgb(255, 80, 80),
                        true,
                        false,
                        Canal::Chat,
                    );
                }
            }
        }
    }
}

/// `FontTypes` del cliente viejo: (color, negrita, itálica). Los de los GM (18) y del chat global (22) eran (0, 0, 230) y
/// (122, 0, 0), que sobre el negro de la consola no se leen: van más claros.
pub fn fuente_color(i: u8) -> (Color, bool, bool) {
    let (r, g, b, n, it) = match i {
        0 => (128, 128, 128, true, false),
        1 => (0, 200, 200, true, false),
        2 => (255, 255, 255, false, false),
        3 => (0, 191, 128, false, false),
        4 => (65, 190, 156, true, false),
        5 => (130, 130, 130, true, false),
        6 => (255, 180, 250, false, false),
        7 => (255, 255, 255, false, true),
        8 => (255, 255, 255, true, false),
        9 => (255, 255, 0, false, true),
        10 => (228, 199, 27, false, false),
        11 => (130, 130, 255, true, false),
        12 => (255, 60, 0, true, false),
        13 => (0, 200, 255, true, false),
        14 => (255, 50, 0, true, false),
        15 => (0, 255, 0, false, false),
        16 => (0, 255, 0, false, true),
        17 => (30, 255, 30, true, true),
        18 => (96, 140, 255, true, false),
        19 => (30, 150, 30, true, false),
        20 => (0, 128, 0, true, false),
        21 => (0, 255, 255, false, true),
        22 => (214, 84, 72, true, false),
        _ => (255, 255, 255, false, false),
    };
    (Color::from_rgba(r, g, b, 255), n, it)
}

/// Lee un texto con colores `texto~r~g~b~negrita~italica` (`ReadField(..., 126)`).
pub fn texto_con_color(chat: &str) -> Option<(String, Color, bool, bool)> {
    let pos = chat.find('~')?;
    let campos: Vec<&str> = chat.split('~').collect();
    let n = |i: usize| -> f64 {
        campos
            .get(i)
            .map(|s| ao_recursos::indices::val(s))
            .unwrap_or(0.0)
    };
    let c = |v: f64| v.clamp(0.0, 255.0) as u8;
    Some((
        chat[..pos].to_string(),
        Color::from_rgba(c(n(1)), c(n(2)), c(n(3)), 255),
        n(4) != 0.0,
        n(5) != 0.0,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn torneo_tambien_en_chat() {
        assert!(global_tambien_en_chat(
            "Torneo> Se abrió un torneo: 8 cupos."
        ));
        assert!(!global_tambien_en_chat("[Global] Pepe: hola"));
        let l = Linea {
            texto: "Torneo> x".into(),
            color: WHITE,
            negrita: false,
            italica: false,
            canal: Canal::Global,
            tambien_chat: true,
            tipo: Tipo::Otro,
            veces: 1,
            cuando: 0.0,
        };
        assert!(
            l.se_ve_en(Canal::Chat) && l.se_ve_en(Canal::Global) && !l.se_ve_en(Canal::Combate)
        );
    }

    /// P-91: los mensajes iguales y seguidos (aunque se mezclen con otros) se juntan.
    #[test]
    fn lineas_iguales_se_juntan() {
        let l = |t: &str, canal, cuando| Linea {
            texto: t.into(),
            color: WHITE,
            negrita: false,
            italica: false,
            canal,
            tambien_chat: false,
            tipo: Tipo::Otro,
            veces: 1,
            cuando,
        };
        let c = vec![
            l("viejo", Canal::Combate, 9.0),
            l("falla", Canal::Combate, 10.0),
            l("pega", Canal::Combate, 10.5),
            l("hola", Canal::Chat, 11.0),
            l("otra", Canal::Chat, 11.0),
        ];
        assert_eq!(linea_igual(&c, "falla", Canal::Combate, 12.0), Some(1));
        assert_eq!(linea_igual(&c, "falla", Canal::Chat, 12.0), None);
        assert_eq!(linea_igual(&c, "falla", Canal::Combate, 40.0), None);
        // Más de 4 líneas atrás no se busca (no saltan mensajes de lugar).
        assert_eq!(linea_igual(&c, "viejo", Canal::Combate, 12.0), None);
        assert_eq!(crate::mensajes::con_cuenta("falla", 3), "falla (x3)");
        assert_eq!(crate::mensajes::con_cuenta("falla", 1), "falla");
    }

    #[test]
    fn colores_en_texto() {
        let (t, c, b, i) = texto_con_color("Hola mundo~255~0~10~1~0").unwrap();
        assert_eq!(t, "Hola mundo");
        assert_eq!(c, Color::from_rgba(255, 0, 10, 255));
        assert!(b);
        assert!(!i);
        assert!(texto_con_color("sin color").is_none());
        let (_, c, _, _) = texto_con_color("x~999~3~4").unwrap();
        assert_eq!(c, Color::from_rgba(255, 3, 4, 255));
    }

    #[test]
    fn nombres() {
        assert_eq!(nombre_raza(1), "Humano");
        assert_eq!(nombre_clase(18), "Nigromante");
        assert_eq!(nombre_clase(0), "?");
    }
}
