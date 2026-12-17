//! Paquetes servidor → cliente que existen **sólo para el cliente nuevo** (`ao-client`).
//!
//! No son `ServerPacketID` del VB6 (el último es [`crate::server::SERVER_PACKET_COUNT`] − 1): el
//! ejecutable viejo los tomaría como desconocidos y perdería la sincronización, así que el
//! servidor los manda únicamente a las conexiones que se presentaron con el saludo del cliente
//! nuevo ([`crate::ID_HOLA_CLIENTE_NUEVO`]) con una versión que los conoce (ver
//! [`PaqueteExtra::version_minima`]). Los IDs empiezan después del saludo (250).
//!
//! En el otro sentido, [`PaqueteExtraCliente`] son los paquetes cliente → servidor que sólo manda
//! el cliente nuevo (desde la versión 3 del saludo): el servidor los acepta únicamente de una
//! conexión que saludó como cliente nuevo; de cualquier otra, el ID es desconocido y se corta
//! como hace el VB6 con un `ClientPacketID` que no existe (el último es 247).

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// ID de [`PaqueteExtra::PosicionesParty`].
pub const ID_POSICIONES_PARTY: u8 = 251;
// 253 queda libre (los oficios usan el 240, `ID_RECETAS_OFICIO`).
/// ID de [`PaqueteExtra::FamiliaresPropios`] (D-424).
pub const ID_FAMILIARES_PROPIOS: u8 = 252;
/// ID de [`PaqueteExtra::CorreoBandeja`] (D-177).
pub const ID_CORREO_BANDEJA: u8 = 254;
/// ID de [`PaqueteExtra::CorreoAviso`] (D-177).
pub const ID_CORREO_AVISO: u8 = 255;

/// ID de [`PaqueteExtra::ListaAmigos`] (D-205).
pub const ID_LISTA_AMIGOS: u8 = 241;
/// ID de [`PaqueteExtra::OroBanco`] (D-210).
pub const ID_ORO_BANCO: u8 = 242;
/// ID de [`PaqueteExtra::PreguntaServidor`] (D-206).
pub const ID_PREGUNTA_SERVIDOR: u8 = 243;

/// ID de [`PaqueteExtra::Quests`] (D-191).
pub const ID_QUESTS: u8 = 245;
/// ID de [`PaqueteExtra::Familiar`] (D-350).
pub const ID_FAMILIAR: u8 = 244;
/// ID de [`PaqueteExtra::FamiliarTipos`] (D-351).
pub const ID_FAMILIAR_TIPOS: u8 = 246;
/// ID de [`PaqueteExtra::VelocidadStaff`] (D-417).
pub const ID_VELOCIDAD_STAFF: u8 = 247;

/// Estado del familiar en [`InfoFamiliar::estado`] (D-350).
pub mod estado_familiar {
    /// La clase no tiene familiar (o el servidor no los tiene habilitados).
    pub const SIN_FAMILIAR: u8 = 0;
    /// Guardado: no está en el mundo y se lo puede llamar.
    pub const RETIRADO: u8 = 1;
    /// Acompaña al personaje.
    pub const INVOCADO: u8 = 2;
    /// El personaje lo está llamando (3 segundos).
    pub const INVOCANDO: u8 = 3;
    /// Incapacitado: hay que llevarlo a la Veterinaria.
    pub const MUERTO: u8 = 4;
}

/// El familiar del personaje para el panel del cliente nuevo (D-350).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InfoFamiliar {
    /// [`estado_familiar`].
    pub estado: u8,
    pub nombre: String,
    /// Qué criatura es ("Elemental de fuego").
    pub tipo: String,
    /// Cuerpo y cabeza para el retrato.
    pub cuerpo: i16,
    pub cabeza: i16,
    pub nivel: u8,
    pub exp: i32,
    /// Experiencia para el próximo nivel (0 en el nivel máximo).
    pub exp_siguiente: i32,
    pub min_hp: i32,
    pub max_hp: i32,
    pub min_hit: i16,
    pub max_hit: i16,
    /// Habilidades especiales, ya en texto.
    pub habilidad: String,
}

/// Una habilidad de una criatura familiar y el nivel del familiar desde el que la usa (D-351).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HabilidadFamiliar {
    pub nivel: u8,
    pub nombre: String,
    pub desc: String,
}

/// Una criatura que la clase puede tener de familiar (D-351).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OpcionFamiliar {
    /// Plantilla de `NPCs.dat` (el número que no ve el jugador).
    pub numero: i16,
    pub nombre: String,
    pub cuerpo: i16,
    pub cabeza: i16,
    /// Descripción de Expansiones (`locale_gui_es.ind`).
    pub desc: String,
    /// Habilidades por nivel, de menor a mayor.
    pub habilidades: Vec<HabilidadFamiliar>,
}

/// Un familiar del personaje con su propio progreso (D-424): cada criatura de la clase tiene
/// su nivel, experiencia, vida y nombre.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FamiliarPropio {
    /// Plantilla de `NPCs.dat` (como [`OpcionFamiliar::numero`]).
    pub tipo: i16,
    /// El nombre que le puso el jugador (o el de la criatura).
    pub nombre: String,
    pub cuerpo: i16,
    pub cabeza: i16,
    pub nivel: u8,
    pub exp: i32,
    /// Experiencia para el próximo nivel (0 en el nivel máximo).
    pub exp_siguiente: i32,
    pub min_hp: i32,
    pub max_hp: i32,
    /// [`estado_familiar`] (sólo el elegido puede estar invocado o acudiendo).
    pub estado: u8,
}

/// Máximo de criaturas en [`PaqueteExtra::FamiliarTipos`].
pub const MAX_OPCIONES_FAMILIAR: usize = 16;
/// Máximo de mejoras por criatura en [`PaqueteExtra::FamiliarTipos`].
pub const MAX_HABILIDADES_FAMILIAR: usize = 40;

/// ID de [`PaqueteExtraCliente::Comando`] (cliente → servidor, D-175).
pub const ID_CLI_COMANDO: u8 = 252;
/// ID de [`PaqueteExtraCliente::CorreoEnviar`] (cliente → servidor, D-177).
pub const ID_CLI_CORREO_ENVIAR: u8 = 253;
/// ID de [`PaqueteExtraCliente::CorreoAccion`] (cliente → servidor, D-177).
pub const ID_CLI_CORREO_ACCION: u8 = 254;
/// ID de [`PaqueteExtraCliente::FamiliarInicial`] (cliente → servidor, C-195).
pub const ID_CLI_FAMILIAR_INICIAL: u8 = 249;
/// ID de [`PaqueteExtraCliente::MoverObjeto`] (cliente → servidor, D-427).
pub const ID_CLI_MOVER_OBJETO: u8 = 248;

/// Dónde se mueve un objeto en [`PaqueteExtraCliente::MoverObjeto`].
pub mod lugar_objeto {
    /// El inventario del personaje (casillas 1..=25).
    pub const INVENTARIO: u8 = 0;
    /// La bóveda (casillas 1..=40), con la bóveda abierta.
    pub const BOVEDA: u8 = 1;
}

/// Máximo de cartas en una bandeja que se mandan.
pub const MAX_CARTAS: usize = 40;

/// Una carta de la bandeja de correo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Carta {
    pub emisor: String,
    /// Fecha y hora de envío (texto ya formateado).
    pub fecha: String,
    pub texto: String,
    pub leida: bool,
    /// Objeto adjunto (0 = ninguno).
    pub obj_index: i16,
    pub cantidad: i16,
    /// Gráfico y nombre del objeto adjunto, para mostrarlo sin `obj.dat`.
    pub grh: i32,
    pub obj_nombre: String,
    /// Oro adjunto.
    pub oro: i32,
}

/// Qué hacer con una carta (o con la bandeja) en [`PaqueteExtraCliente::CorreoAccion`].
pub mod accion_correo {
    /// Pedir la bandeja (el índice no se usa).
    pub const PEDIR: u8 = 0;
    /// Marcar como leída.
    pub const LEER: u8 = 1;
    /// Borrar (si tiene adjuntos sin retirar, no se borra).
    pub const BORRAR: u8 = 2;
    /// Retirar el objeto y el oro adjuntos.
    pub const RETIRAR: u8 = 3;
}

/// ID de [`PaqueteExtra::RecetasOficio`] (D-163/D-164). Está por debajo del saludo (los IDs
/// del VB6 terminan en [`crate::server::SERVER_PACKET_COUNT`] − 1) para no chocar con los que se
/// van sumando desde el 251.
pub const ID_RECETAS_OFICIO: u8 = 240;

/// Oficios de [`PaqueteExtra::RecetasOficio`].
pub mod oficio {
    /// Alquimia (Olla, raíces, `ObjDruida.dat`).
    pub const ALQUIMIA: u8 = 1;
    /// Sastrería (Costurero, pieles, `ObjSastre.dat`).
    pub const SASTRERIA: u8 = 2;
}

/// Máximo de recetas y de materiales por receta que se mandan.
pub const MAX_RECETAS: usize = 500;
pub const MAX_MATERIALES: usize = 8;

/// Un material de una receta: objeto, su nombre y cuántos hacen falta para uno.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MaterialReceta {
    pub obj: i16,
    pub nombre: String,
    pub cantidad: i16,
}

/// Algo que se puede fabricar con un oficio.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Receta {
    pub index: i16,
    pub nombre: String,
    pub materiales: Vec<MaterialReceta>,
}

/// Máximo de miembros que se mandan (una party tiene 5 como mucho, `PARTY_MAXMEMBERS`).
pub const MAX_MIEMBROS_PARTY: usize = 16;

/// Dónde está un compañero de party.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MiembroParty {
    pub nombre: String,
    pub mapa: i16,
    pub x: u8,
    pub y: u8,
}

/// Máximo de amigos y de pedidos de amistad que se mandan.
pub const MAX_AMIGOS_PAQUETE: usize = 32;

/// Un amigo de la lista (D-205).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Amigo {
    pub nombre: String,
    pub conectado: bool,
    /// Mapa donde está (0 si no está conectado) y su nombre.
    pub mapa: i16,
    pub mapa_nombre: String,
    pub nivel: u8,
}

/// Máximo de misiones y de objetivos por misión que se mandan.
pub const MAX_QUESTS_PAQUETE: usize = 64;
pub const MAX_OBJETIVOS_QUEST: usize = 12;

/// Estado de una misión para el jugador en [`PaqueteExtra::Quests`] (D-191).
pub mod estado_quest {
    /// El NPC la ofrece y el jugador puede aceptarla.
    pub const DISPONIBLE: u8 = 0;
    /// Aceptada, faltan objetivos.
    pub const EN_CURSO: u8 = 1;
    /// Objetivos cumplidos: falta cobrarla.
    pub const LISTA: u8 = 2;
    /// Ya la cobró (y no se repite).
    pub const HECHA: u8 = 3;
    /// El NPC la ofrece pero el jugador no cumple los requisitos (ver `requisitos`).
    pub const BLOQUEADA: u8 = 4;
}

/// Un objetivo de una misión con su avance ("Lobo", 4 de 10).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ObjetivoQuest {
    pub texto: String,
    pub hecho: i16,
    pub total: i16,
}

/// Una misión como la ve el jugador (D-191).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InfoQuest {
    pub numero: i16,
    pub nombre: String,
    pub desc: String,
    /// [`estado_quest`].
    pub estado: u8,
    pub objetivos: Vec<ObjetivoQuest>,
    /// Recompensa ya armada ("800 monedas de oro, 1500 de experiencia, Poción Roja x10").
    pub premio: String,
    /// Requisitos ("Nivel 3 a 20") o, si está bloqueada, por qué.
    pub requisitos: String,
    /// Con quién se cobra ("Markman").
    pub entregar_a: String,
    /// `true` si se puede cobrar con el NPC con el que se habló (el que abrió la ventana).
    pub se_entrega_aca: bool,
}

/// Un paquete extra del servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaqueteExtra {
    /// Los otros miembros de la party del jugador con su posición (para el minimapa y el mapa
    /// del mundo). Lista vacía: ya no está en una party. Formato: cantidad (byte) y por cada
    /// uno nombre (string), mapa (integer), x (byte), y (byte).
    PosicionesParty { miembros: Vec<MiembroParty> },
    /// La bandeja de correo (D-177). Formato: cantidad (byte) y por cada carta emisor, fecha y
    /// texto (strings), leída (boolean), objeto (integer), cantidad (integer), grh (long),
    /// nombre del objeto (string) y oro (long).
    CorreoBandeja { cartas: Vec<Carta> },
    /// Cuántas cartas sin leer hay (D-177): al entrar y cuando llega una. Formato: byte.
    CorreoAviso { no_leidas: u8 },
    /// Lo que el jugador puede fabricar con un oficio de V0.9 que el VB6 no tiene (Alquimia,
    /// Sastrería; D-163/D-164) y abre su ventana (como `AbrirFormularios` de V0.9). Para
    /// fabricar el cliente manda `CraftCarpenter` con el índice de la receta. Formato: oficio
    /// (byte), cantidad (integer) y por cada receta índice (integer), nombre (string),
    /// cantidad de materiales (byte) y por cada uno objeto (integer), nombre (string) y
    /// cantidad (integer).
    RecetasOficio { oficio: u8, recetas: Vec<Receta> },
    /// La lista de amigos (D-205), los pedidos de amistad sin contestar y la pareja (D-206, vacío
    /// si no está casado). Se manda al entrar, con `/AMIGOS` y cuando algo cambia (un amigo entra
    /// o sale, se agrega o se quita). Formato: cantidad (byte) y por cada amigo nombre (string),
    /// conectado (boolean), mapa (integer), nombre del mapa (string) y nivel (byte); cantidad de
    /// pedidos (byte) y sus nombres (strings); pareja (string) y si está conectada (boolean).
    ListaAmigos { amigos: Vec<Amigo>, pedidos: Vec<String>, pareja: String, pareja_conectada: bool },
    /// El oro depositado en el banco (D-210): al abrir la bóveda y cada vez que cambia mientras
    /// está abierta. Formato: long.
    OroBanco { oro: i32 },
    /// Una pregunta de sí o no (D-206: propuesta de casamiento, pedido de amistad): si el jugador
    /// acepta, el cliente manda `comando` en un [`PaqueteExtraCliente::Comando`]. Formato: texto y
    /// comando (strings).
    PreguntaServidor { texto: String, comando: String },
    /// Misiones (D-191): las que ofrece un NPC de misiones (`npc` = su nombre) o, con `npc`
    /// vacío, el diario del jugador (las que tiene aceptadas). `abrir` = abrir la ventana; si es
    /// `false` sólo se actualiza si ya está abierta (avance al matar). El cliente contesta con
    /// `Comando` "QUEST ACEPTAR n", "QUEST ENTREGAR n", "QUEST ABANDONAR n" o "QUEST".
    /// Formato: npc (string), abrir (boolean), cantidad (byte) y por cada misión número
    /// (integer), nombre, descripción (strings), estado (byte), cantidad de objetivos (byte) y
    /// por cada uno texto (string), hecho y total (integers); premio, requisitos y entregar a
    /// (strings) y se entrega acá (boolean).
    Quests { npc: String, abrir: bool, quests: Vec<InfoQuest> },
    /// El familiar del personaje (D-350): al entrar, cuando algo cambia (nivel, experiencia,
    /// vida, invocado o retirado) y con `/FAMILIAR` (`abrir`: abrir el panel). El panel contesta
    /// con `Comando` "FAMILIAR INVOCAR" o "FAMILIAR RETIRAR". Formato: abrir (boolean), estado
    /// (byte), nombre, tipo (strings), cuerpo, cabeza (integers), nivel (byte), exp, exp
    /// siguiente, vida, vida máxima (longs), golpe mínimo y máximo (integers) y habilidad
    /// (string).
    Familiar { abrir: bool, info: InfoFamiliar },
    /// Las criaturas que la clase puede tener de familiar, con sus habilidades por nivel
    /// (D-351): al entrar, cuando cambian (eligió) y con `/FAMILIAR`. `puede_elegir`: puede
    /// elegir otra criatura (D-351: una sola vez; desde D-424 siempre que la clase tenga más de
    /// una, ver [`PaqueteExtra::FamiliaresPropios`]; el panel manda `Comando` "FAMILIAR TIPO n",
    /// n desde 1 en el orden de `opciones`). `actual`: la plantilla de su familiar elegido. Formato: puede elegir (boolean), actual (integer), cantidad (byte) y por cada
    /// una número, nombre, cuerpo, cabeza, descripción, cantidad de habilidades (byte) y por
    /// cada habilidad nivel (byte), nombre y descripción.
    FamiliarTipos { puede_elegir: bool, actual: i16, opciones: Vec<OpcionFamiliar> },
    /// D-417: multiplicador de la velocidad de caminata que un GM se puso con `/VELOCIDAD`, en
    /// centésimas (100 = normal, 50..=400). Se manda al cambiarlo; al entrar el personaje siempre
    /// camina a 100 (el cliente vuelve a 100 al desconectarse). Formato: integer.
    VelocidadStaff { centesimas: i16 },
    /// D-424: todos los familiares del personaje (uno por criatura de su clase), cada uno con
    /// su nivel, experiencia y vida; `seleccionado` es el que llama "Llamado al familiar".
    /// Se manda al entrar, cuando algo cambia y con `/FAMILIAR`. El panel elige otro con
    /// `Comando` "FAMILIAR ELEGIR n" (n desde 1 en el orden de la lista, que es el de
    /// `FamiliarTipos`). Formato: seleccionado (integer), cantidad (byte) y por cada uno tipo
    /// (integer), nombre (string), cuerpo, cabeza (integers), nivel (byte), exp, exp siguiente,
    /// vida, vida máxima (longs) y estado (byte).
    FamiliaresPropios { seleccionado: i16, familiares: Vec<FamiliarPropio> },
}

impl PaqueteExtra {
    /// ID del paquete.
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => ID_POSICIONES_PARTY,
            PaqueteExtra::CorreoBandeja { .. } => ID_CORREO_BANDEJA,
            PaqueteExtra::CorreoAviso { .. } => ID_CORREO_AVISO,
            PaqueteExtra::RecetasOficio { .. } => ID_RECETAS_OFICIO,
            PaqueteExtra::ListaAmigos { .. } => ID_LISTA_AMIGOS,
            PaqueteExtra::OroBanco { .. } => ID_ORO_BANCO,
            PaqueteExtra::PreguntaServidor { .. } => ID_PREGUNTA_SERVIDOR,
            PaqueteExtra::Quests { .. } => ID_QUESTS,
            PaqueteExtra::Familiar { .. } => ID_FAMILIAR,
            PaqueteExtra::FamiliarTipos { .. } => ID_FAMILIAR_TIPOS,
            PaqueteExtra::VelocidadStaff { .. } => ID_VELOCIDAD_STAFF,
            PaqueteExtra::FamiliaresPropios { .. } => ID_FAMILIARES_PROPIOS,
        }
    }

    /// Versión del saludo del cliente nuevo desde la que se entiende este paquete.
    pub fn version_minima(&self) -> u8 {
        match self {
            PaqueteExtra::PosicionesParty { .. } => 2,
            PaqueteExtra::CorreoBandeja { .. } | PaqueteExtra::CorreoAviso { .. } => 3,
            PaqueteExtra::RecetasOficio { .. } => 3,
            PaqueteExtra::ListaAmigos { .. } | PaqueteExtra::OroBanco { .. } | PaqueteExtra::PreguntaServidor { .. } => 4,
            PaqueteExtra::Quests { .. } => 4,
            PaqueteExtra::Familiar { .. } => 5,
            PaqueteExtra::FamiliarTipos { .. } => 6,
            PaqueteExtra::VelocidadStaff { .. } => 8,
            PaqueteExtra::FamiliaresPropios { .. } => 9,
        }
    }

    /// ¿`id` es de un paquete extra?
    pub fn es_extra(id: u8) -> bool {
        matches!(
            id,
            ID_POSICIONES_PARTY
                | ID_CORREO_BANDEJA
                | ID_CORREO_AVISO
                | ID_RECETAS_OFICIO
                | ID_LISTA_AMIGOS
                | ID_ORO_BANCO
                | ID_PREGUNTA_SERVIDOR
                | ID_QUESTS
                | ID_FAMILIAR
                | ID_FAMILIAR_TIPOS
                | ID_VELOCIDAD_STAFF
                | ID_FAMILIARES_PROPIOS
        )
    }

    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            PaqueteExtra::PosicionesParty { miembros } => {
                let n = miembros.len().min(MAX_MIEMBROS_PARTY);
                q.write_byte(n as u8)?;
                for m in &miembros[..n] {
                    q.write_ascii_string(&m.nombre)?;
                    q.write_integer(m.mapa)?;
                    q.write_byte(m.x)?;
                    q.write_byte(m.y)?;
                }
            }
            PaqueteExtra::CorreoBandeja { cartas } => {
                let n = cartas.len().min(MAX_CARTAS);
                q.write_byte(n as u8)?;
                for c in &cartas[..n] {
                    q.write_ascii_string(&c.emisor)?;
                    q.write_ascii_string(&c.fecha)?;
                    q.write_ascii_string(&c.texto)?;
                    q.write_boolean(c.leida)?;
                    q.write_integer(c.obj_index)?;
                    q.write_integer(c.cantidad)?;
                    q.write_long(c.grh)?;
                    q.write_ascii_string(&c.obj_nombre)?;
                    q.write_long(c.oro)?;
                }
            }
            PaqueteExtra::CorreoAviso { no_leidas } => q.write_byte(*no_leidas)?,
            PaqueteExtra::RecetasOficio { oficio, recetas } => {
                q.write_byte(*oficio)?;
                let n = recetas.len().min(MAX_RECETAS);
                q.write_integer(n as i16)?;
                for rc in &recetas[..n] {
                    q.write_integer(rc.index)?;
                    q.write_ascii_string(&rc.nombre)?;
                    let m = rc.materiales.len().min(MAX_MATERIALES);
                    q.write_byte(m as u8)?;
                    for mat in &rc.materiales[..m] {
                        q.write_integer(mat.obj)?;
                        q.write_ascii_string(&mat.nombre)?;
                        q.write_integer(mat.cantidad)?;
                    }
                }
            }
            PaqueteExtra::ListaAmigos { amigos, pedidos, pareja, pareja_conectada } => {
                let n = amigos.len().min(MAX_AMIGOS_PAQUETE);
                q.write_byte(n as u8)?;
                for a in &amigos[..n] {
                    q.write_ascii_string(&a.nombre)?;
                    q.write_boolean(a.conectado)?;
                    q.write_integer(a.mapa)?;
                    q.write_ascii_string(&a.mapa_nombre)?;
                    q.write_byte(a.nivel)?;
                }
                let n = pedidos.len().min(MAX_AMIGOS_PAQUETE);
                q.write_byte(n as u8)?;
                for p in &pedidos[..n] {
                    q.write_ascii_string(p)?;
                }
                q.write_ascii_string(pareja)?;
                q.write_boolean(*pareja_conectada)?;
            }
            PaqueteExtra::OroBanco { oro } => q.write_long(*oro)?,
            PaqueteExtra::PreguntaServidor { texto, comando } => {
                q.write_ascii_string(texto)?;
                q.write_ascii_string(comando)?;
            }
            PaqueteExtra::Quests { npc, abrir, quests } => {
                q.write_ascii_string(npc)?;
                q.write_boolean(*abrir)?;
                let n = quests.len().min(MAX_QUESTS_PAQUETE);
                q.write_byte(n as u8)?;
                for x in &quests[..n] {
                    q.write_integer(x.numero)?;
                    q.write_ascii_string(&x.nombre)?;
                    q.write_ascii_string(&x.desc)?;
                    q.write_byte(x.estado)?;
                    let m = x.objetivos.len().min(MAX_OBJETIVOS_QUEST);
                    q.write_byte(m as u8)?;
                    for o in &x.objetivos[..m] {
                        q.write_ascii_string(&o.texto)?;
                        q.write_integer(o.hecho)?;
                        q.write_integer(o.total)?;
                    }
                    q.write_ascii_string(&x.premio)?;
                    q.write_ascii_string(&x.requisitos)?;
                    q.write_ascii_string(&x.entregar_a)?;
                    q.write_boolean(x.se_entrega_aca)?;
                }
            }
            PaqueteExtra::Familiar { abrir, info } => {
                q.write_boolean(*abrir)?;
                q.write_byte(info.estado)?;
                q.write_ascii_string(&info.nombre)?;
                q.write_ascii_string(&info.tipo)?;
                q.write_integer(info.cuerpo)?;
                q.write_integer(info.cabeza)?;
                q.write_byte(info.nivel)?;
                q.write_long(info.exp)?;
                q.write_long(info.exp_siguiente)?;
                q.write_long(info.min_hp)?;
                q.write_long(info.max_hp)?;
                q.write_integer(info.min_hit)?;
                q.write_integer(info.max_hit)?;
                q.write_ascii_string(&info.habilidad)?;
            }
            PaqueteExtra::FamiliarTipos { puede_elegir, actual, opciones } => {
                q.write_boolean(*puede_elegir)?;
                q.write_integer(*actual)?;
                let n = opciones.len().min(MAX_OPCIONES_FAMILIAR);
                q.write_byte(n as u8)?;
                for o in &opciones[..n] {
                    q.write_integer(o.numero)?;
                    q.write_ascii_string(&o.nombre)?;
                    q.write_integer(o.cuerpo)?;
                    q.write_integer(o.cabeza)?;
                    q.write_ascii_string(&o.desc)?;
                    let m = o.habilidades.len().min(MAX_HABILIDADES_FAMILIAR);
                    q.write_byte(m as u8)?;
                    for h in &o.habilidades[..m] {
                        q.write_byte(h.nivel)?;
                        q.write_ascii_string(&h.nombre)?;
                        q.write_ascii_string(&h.desc)?;
                    }
                }
            }
            PaqueteExtra::VelocidadStaff { centesimas } => q.write_integer(*centesimas)?,
            PaqueteExtra::FamiliaresPropios { seleccionado, familiares } => {
                q.write_integer(*seleccionado)?;
                let n = familiares.len().min(MAX_OPCIONES_FAMILIAR);
                q.write_byte(n as u8)?;
                for f in &familiares[..n] {
                    q.write_integer(f.tipo)?;
                    q.write_ascii_string(&f.nombre)?;
                    q.write_integer(f.cuerpo)?;
                    q.write_integer(f.cabeza)?;
                    q.write_byte(f.nivel)?;
                    q.write_long(f.exp)?;
                    q.write_long(f.exp_siguiente)?;
                    q.write_long(f.min_hp)?;
                    q.write_long(f.max_hp)?;
                    q.write_byte(f.estado)?;
                }
            }
        }
        Ok(())
    }

    /// Bytes del paquete.
    pub fn bytes(&self) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        // Los strings son nombres y cartas cortas (el servidor las limita): siempre entran.
        let _ = self.encode(&mut q);
        q.as_slice().to_vec()
    }

    /// Decodifica (con el ID). `Ok(None)` si el ID no es de un paquete extra.
    pub fn decode(r: &mut Reader<'_>) -> QResult<Option<PaqueteExtra>> {
        let id = r.byte()?;
        Ok(Some(match id {
            ID_POSICIONES_PARTY => {
                let n = r.byte()? as usize;
                let mut miembros = Vec::with_capacity(n.min(MAX_MIEMBROS_PARTY));
                for _ in 0..n {
                    miembros.push(MiembroParty {
                        nombre: r.string()?,
                        mapa: r.integer()?,
                        x: r.byte()?,
                        y: r.byte()?,
                    });
                }
                PaqueteExtra::PosicionesParty { miembros }
            }
            ID_CORREO_BANDEJA => {
                let n = r.byte()? as usize;
                let mut cartas = Vec::with_capacity(n.min(MAX_CARTAS));
                for _ in 0..n {
                    cartas.push(Carta {
                        emisor: r.string()?,
                        fecha: r.string()?,
                        texto: r.string()?,
                        leida: r.boolean()?,
                        obj_index: r.integer()?,
                        cantidad: r.integer()?,
                        grh: r.long()?,
                        obj_nombre: r.string()?,
                        oro: r.long()?,
                    });
                }
                PaqueteExtra::CorreoBandeja { cartas }
            }
            ID_CORREO_AVISO => PaqueteExtra::CorreoAviso { no_leidas: r.byte()? },
            ID_RECETAS_OFICIO => {
                let oficio = r.byte()?;
                let n = (r.integer()?.max(0) as usize).min(MAX_RECETAS);
                let mut recetas = Vec::with_capacity(n);
                for _ in 0..n {
                    let index = r.integer()?;
                    let nombre = r.string()?;
                    let m = (r.byte()? as usize).min(MAX_MATERIALES);
                    let mut materiales = Vec::with_capacity(m);
                    for _ in 0..m {
                        materiales.push(MaterialReceta { obj: r.integer()?, nombre: r.string()?, cantidad: r.integer()? });
                    }
                    recetas.push(Receta { index, nombre, materiales });
                }
                PaqueteExtra::RecetasOficio { oficio, recetas }
            }
            ID_LISTA_AMIGOS => {
                let n = (r.byte()? as usize).min(MAX_AMIGOS_PAQUETE);
                let mut amigos = Vec::with_capacity(n);
                for _ in 0..n {
                    amigos.push(Amigo {
                        nombre: r.string()?,
                        conectado: r.boolean()?,
                        mapa: r.integer()?,
                        mapa_nombre: r.string()?,
                        nivel: r.byte()?,
                    });
                }
                let n = (r.byte()? as usize).min(MAX_AMIGOS_PAQUETE);
                let mut pedidos = Vec::with_capacity(n);
                for _ in 0..n {
                    pedidos.push(r.string()?);
                }
                PaqueteExtra::ListaAmigos { amigos, pedidos, pareja: r.string()?, pareja_conectada: r.boolean()? }
            }
            ID_ORO_BANCO => PaqueteExtra::OroBanco { oro: r.long()? },
            ID_PREGUNTA_SERVIDOR => PaqueteExtra::PreguntaServidor { texto: r.string()?, comando: r.string()? },
            ID_QUESTS => {
                let npc = r.string()?;
                let abrir = r.boolean()?;
                let n = (r.byte()? as usize).min(MAX_QUESTS_PAQUETE);
                let mut quests = Vec::with_capacity(n);
                for _ in 0..n {
                    let numero = r.integer()?;
                    let nombre = r.string()?;
                    let desc = r.string()?;
                    let estado = r.byte()?;
                    let m = (r.byte()? as usize).min(MAX_OBJETIVOS_QUEST);
                    let mut objetivos = Vec::with_capacity(m);
                    for _ in 0..m {
                        objetivos.push(ObjetivoQuest { texto: r.string()?, hecho: r.integer()?, total: r.integer()? });
                    }
                    quests.push(InfoQuest {
                        numero,
                        nombre,
                        desc,
                        estado,
                        objetivos,
                        premio: r.string()?,
                        requisitos: r.string()?,
                        entregar_a: r.string()?,
                        se_entrega_aca: r.boolean()?,
                    });
                }
                PaqueteExtra::Quests { npc, abrir, quests }
            }
            ID_FAMILIAR => PaqueteExtra::Familiar {
                abrir: r.boolean()?,
                info: InfoFamiliar {
                    estado: r.byte()?,
                    nombre: r.string()?,
                    tipo: r.string()?,
                    cuerpo: r.integer()?,
                    cabeza: r.integer()?,
                    nivel: r.byte()?,
                    exp: r.long()?,
                    exp_siguiente: r.long()?,
                    min_hp: r.long()?,
                    max_hp: r.long()?,
                    min_hit: r.integer()?,
                    max_hit: r.integer()?,
                    habilidad: r.string()?,
                },
            },
            ID_FAMILIAR_TIPOS => {
                let puede_elegir = r.boolean()?;
                let actual = r.integer()?;
                let n = r.byte()? as usize;
                let mut opciones = Vec::with_capacity(n);
                for _ in 0..n {
                    let numero = r.integer()?;
                    let nombre = r.string()?;
                    let cuerpo = r.integer()?;
                    let cabeza = r.integer()?;
                    let desc = r.string()?;
                    let m = r.byte()? as usize;
                    let mut habilidades = Vec::with_capacity(m);
                    for _ in 0..m {
                        habilidades.push(HabilidadFamiliar { nivel: r.byte()?, nombre: r.string()?, desc: r.string()? });
                    }
                    opciones.push(OpcionFamiliar { numero, nombre, cuerpo, cabeza, desc, habilidades });
                }
                PaqueteExtra::FamiliarTipos { puede_elegir, actual, opciones }
            }
            ID_VELOCIDAD_STAFF => PaqueteExtra::VelocidadStaff { centesimas: r.integer()? },
            ID_FAMILIARES_PROPIOS => {
                let seleccionado = r.integer()?;
                let n = r.byte()? as usize;
                let mut familiares = Vec::with_capacity(n);
                for _ in 0..n {
                    familiares.push(FamiliarPropio {
                        tipo: r.integer()?,
                        nombre: r.string()?,
                        cuerpo: r.integer()?,
                        cabeza: r.integer()?,
                        nivel: r.byte()?,
                        exp: r.long()?,
                        exp_siguiente: r.long()?,
                        min_hp: r.long()?,
                        max_hp: r.long()?,
                        estado: r.byte()?,
                    });
                }
                PaqueteExtra::FamiliaresPropios { seleccionado, familiares }
            }
            _ => return Ok(None),
        }))
    }
}

/// Un paquete extra del cliente nuevo al servidor (versión del saludo ≥ 3).
///
/// Todos piden un personaje en juego, salvo un [`PaqueteExtraCliente::Comando`] de cuenta
/// (D-207/D-208: `BORRARPJ nombre|clave` desde la pantalla de la cuenta y
/// `RECUPERAR cuenta[|respuesta|nueva]` desde la de conectar), que el servidor acepta antes de
/// entrar; cualquier otro paquete extra sin personaje cierra la conexión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaqueteExtraCliente {
    /// Un comando de chat que el protocolo del VB6 no tiene (`/GLOBAL`, `/FMSG`, `/TRANSFERIR`,
    /// `/RETAR`, `/SUBASTAR`, `/OFERTAR`, `/CORREO`, ... D-175): el texto sin la barra, tal
    /// cual lo escribió el jugador (el servidor lo separa). Formato: string.
    Comando { texto: String },
    /// Enviar una carta (D-177): destinatario y mensaje (strings), slot del inventario del
    /// objeto adjunto (byte, 0 = ninguno), cantidad (integer) y oro adjunto (long).
    CorreoEnviar { destino: String, mensaje: String, slot: u8, cantidad: i16, oro: i32 },
    /// Una acción sobre la bandeja ([`accion_correo`]) y el número de carta (1..). Formato:
    /// acción (byte) e índice (byte).
    CorreoAccion { accion: u8, indice: u8 },
    /// C-195: el familiar elegido en la pantalla de crear personaje, que el cliente manda justo
    /// antes de `LoginNewChar` (sin personaje en juego; desde la versión
    /// [`PaqueteExtraCliente::VERSION_FAMILIAR_INICIAL`] del saludo). El servidor lo guarda en
    /// `[FAMILIAR]` del personaje nuevo con las mismas reglas que `/FAMILIAR TIPO` y `NOMBRE`.
    /// Formato: tipo (integer, plantilla de `NPCs.dat`) y nombre (string, vacío: sin nombre).
    FamiliarInicial { tipo: i16, nombre: String },
    /// D-427: arrastrar un objeto de la casilla `desde` a la casilla `hasta` (1..) del
    /// inventario o de la bóveda ([`lugar_objeto`]): se intercambian (con lo equipado). Desde
    /// la versión [`PaqueteExtraCliente::VERSION_MOVER_OBJETO`] del saludo. Formato: lugar,
    /// desde y hasta (bytes).
    MoverObjeto { lugar: u8, desde: u8, hasta: u8 },
}

impl PaqueteExtraCliente {
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtraCliente::Comando { .. } => ID_CLI_COMANDO,
            PaqueteExtraCliente::CorreoEnviar { .. } => ID_CLI_CORREO_ENVIAR,
            PaqueteExtraCliente::CorreoAccion { .. } => ID_CLI_CORREO_ACCION,
            PaqueteExtraCliente::FamiliarInicial { .. } => ID_CLI_FAMILIAR_INICIAL,
            PaqueteExtraCliente::MoverObjeto { .. } => ID_CLI_MOVER_OBJETO,
        }
    }

    /// Versión del saludo desde la que el cliente manda [`PaqueteExtraCliente::MoverObjeto`].
    pub const VERSION_MOVER_OBJETO: u8 = 10;

    /// Versión del saludo desde la que el cliente manda [`PaqueteExtraCliente::FamiliarInicial`].
    pub const VERSION_FAMILIAR_INICIAL: u8 = 7;

    /// Versión del saludo desde la que el cliente nuevo los manda.
    pub const VERSION_MINIMA: u8 = 3;

    /// ¿`id` es de un paquete extra del cliente?
    pub fn es_extra(id: u8) -> bool {
        matches!(
            id,
            ID_CLI_COMANDO | ID_CLI_CORREO_ENVIAR | ID_CLI_CORREO_ACCION | ID_CLI_FAMILIAR_INICIAL | ID_CLI_MOVER_OBJETO
        )
    }

    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            PaqueteExtraCliente::Comando { texto } => q.write_ascii_string(texto)?,
            PaqueteExtraCliente::CorreoEnviar { destino, mensaje, slot, cantidad, oro } => {
                q.write_ascii_string(destino)?;
                q.write_ascii_string(mensaje)?;
                q.write_byte(*slot)?;
                q.write_integer(*cantidad)?;
                q.write_long(*oro)?;
            }
            PaqueteExtraCliente::CorreoAccion { accion, indice } => {
                q.write_byte(*accion)?;
                q.write_byte(*indice)?;
            }
            PaqueteExtraCliente::FamiliarInicial { tipo, nombre } => {
                q.write_integer(*tipo)?;
                q.write_ascii_string(nombre)?;
            }
            PaqueteExtraCliente::MoverObjeto { lugar, desde, hasta } => {
                q.write_byte(*lugar)?;
                q.write_byte(*desde)?;
                q.write_byte(*hasta)?;
            }
        }
        Ok(())
    }

    /// Bytes del paquete (vacío si un string no entra).
    pub fn bytes(&self) -> Vec<u8> {
        let mut q = ByteQueue::with_capacity(usize::MAX);
        match self.encode(&mut q) {
            Ok(()) => q.as_slice().to_vec(),
            Err(_) => Vec::new(),
        }
    }

    /// Decodifica (con el ID). `Ok(None)` si el ID no es de un paquete extra del cliente.
    pub fn decode(r: &mut Reader<'_>) -> QResult<Option<PaqueteExtraCliente>> {
        let id = r.byte()?;
        Ok(Some(match id {
            ID_CLI_COMANDO => PaqueteExtraCliente::Comando { texto: r.string()? },
            ID_CLI_CORREO_ENVIAR => PaqueteExtraCliente::CorreoEnviar {
                destino: r.string()?,
                mensaje: r.string()?,
                slot: r.byte()?,
                cantidad: r.integer()?,
                oro: r.long()?,
            },
            ID_CLI_CORREO_ACCION => PaqueteExtraCliente::CorreoAccion { accion: r.byte()?, indice: r.byte()? },
            ID_CLI_FAMILIAR_INICIAL => PaqueteExtraCliente::FamiliarInicial { tipo: r.integer()?, nombre: r.string()? },
            ID_CLI_MOVER_OBJETO => PaqueteExtraCliente::MoverObjeto { lugar: r.byte()?, desde: r.byte()?, hasta: r.byte()? },
            _ => return Ok(None),
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let p = PaqueteExtra::PosicionesParty {
            miembros: vec![
                MiembroParty { nombre: "Juan".into(), mapa: 1, x: 50, y: 60 },
                MiembroParty { nombre: "Ana María".into(), mapa: 34, x: 100, y: 1 },
            ],
        };
        let b = p.bytes();
        assert_eq!(b[0], ID_POSICIONES_PARTY);
        assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        // Vacía.
        let v = PaqueteExtra::PosicionesParty { miembros: vec![] };
        assert_eq!(v.bytes(), vec![ID_POSICIONES_PARTY, 0]);
        // Cortado: faltan datos.
        let mut r = Reader::new(&b[..b.len() - 1]);
        assert!(PaqueteExtra::decode(&mut r).is_err());
        // El VB6 no lo conoce.
        assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
    }

    #[test]
    fn recetas_oficio_ida_y_vuelta() {
        let p = PaqueteExtra::RecetasOficio {
            oficio: oficio::ALQUIMIA,
            recetas: vec![
                Receta {
                    index: 890,
                    nombre: "Poción Violeta (Alquimia)".into(),
                    materiales: vec![MaterialReceta { obj: 888, nombre: "Raíz".into(), cantidad: 12 }],
                },
                Receta { index: 31, nombre: "Vestimentas".into(), materiales: vec![] },
            ],
        };
        let b = p.bytes();
        assert_eq!(b[0], ID_RECETAS_OFICIO);
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
    }

    #[test]
    fn decode_server_lo_reconoce() {
        let p = PaqueteExtra::PosicionesParty { miembros: vec![MiembroParty { nombre: "X".into(), mapa: 2, x: 3, y: 4 }] };
        let mut b = p.bytes();
        let n = b.len();
        b.extend(crate::encode_server(&[crate::ServerPacket::Logged]).unwrap());
        match crate::decode_server(&b) {
            crate::DecodedServer::Extra(q, k) => {
                assert_eq!(q, p);
                assert_eq!(k, n);
            }
            otro => panic!("{otro:?}"),
        }
        assert_eq!(crate::decode_server(&b[..n - 1]), crate::DecodedServer::Incomplete);
    }

    #[test]
    fn correo_ida_y_vuelta() {
        let p = PaqueteExtra::CorreoBandeja {
            cartas: vec![
                Carta {
                    emisor: "Pepe".into(),
                    fecha: "12/12/2026 10:00".into(),
                    texto: "Hola, ¿cómo andás?".into(),
                    leida: false,
                    obj_index: 15,
                    cantidad: 3,
                    grh: 600,
                    obj_nombre: "Daga".into(),
                    oro: 1500,
                },
                Carta { emisor: "Ana".into(), texto: "x".into(), leida: true, ..Default::default() },
            ],
        };
        for p in [p, PaqueteExtra::CorreoAviso { no_leidas: 2 }, PaqueteExtra::CorreoBandeja { cartas: vec![] }] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 3);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            if b.len() > 1 {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            }
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        // El 251 sigue siendo `PosicionesParty`.
        assert_eq!(PaqueteExtra::PosicionesParty { miembros: vec![] }.id(), 251);
    }

    #[test]
    fn amigos_banco_y_pregunta_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::ListaAmigos {
                amigos: vec![
                    Amigo { nombre: "Pepe".into(), conectado: true, mapa: 1, mapa_nombre: "Ullathorpe".into(), nivel: 20 },
                    Amigo { nombre: "Ana María".into(), ..Default::default() },
                ],
                pedidos: vec!["Juan".into()],
                pareja: "Lola".into(),
                pareja_conectada: false,
            },
            PaqueteExtra::ListaAmigos { amigos: vec![], pedidos: vec![], pareja: String::new(), pareja_conectada: false },
            PaqueteExtra::OroBanco { oro: 123_456 },
            PaqueteExtra::PreguntaServidor { texto: "¿Aceptás?".into(), comando: "ACEPTO Pepe".into() },
        ];
        for p in ps {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 4);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= 4) };
    }

    #[test]
    fn quests_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::Quests {
                npc: "Markman".into(),
                abrir: true,
                quests: vec![
                    InfoQuest {
                        numero: 2,
                        nombre: "La manada de lobos".into(),
                        desc: "Los lobos atacan a los viajeros.".into(),
                        estado: estado_quest::EN_CURSO,
                        objetivos: vec![ObjetivoQuest { texto: "Matar Lobo".into(), hecho: 4, total: 10 }],
                        premio: "800 monedas de oro, 1500 de experiencia".into(),
                        requisitos: "Nivel 3 a 20".into(),
                        entregar_a: "Markman".into(),
                        se_entrega_aca: true,
                    },
                    InfoQuest { numero: 3, nombre: "Leña".into(), estado: estado_quest::BLOQUEADA, ..Default::default() },
                ],
            },
            PaqueteExtra::Quests { npc: String::new(), abrir: false, quests: vec![] },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_QUESTS);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert!(p.version_minima() <= crate::VERSION_CLIENTE_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
    }

    #[test]
    fn familiar_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::Familiar {
                abrir: true,
                info: InfoFamiliar {
                    estado: estado_familiar::INVOCADO,
                    nombre: "Chispa".into(),
                    tipo: "Elemental de fuego".into(),
                    cuerpo: 153,
                    cabeza: 0,
                    nivel: 12,
                    exp: 1500,
                    exp_siguiente: 2880,
                    min_hp: 120,
                    max_hp: 135,
                    min_hit: 16,
                    max_hit: 31,
                    habilidad: "Tormenta de fuego".into(),
                },
            },
            PaqueteExtra::Familiar { abrir: false, info: InfoFamiliar::default() },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_FAMILIAR);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert!(p.version_minima() <= crate::VERSION_CLIENTE_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        // No pisa a ningún otro paquete extra.
        assert!(![ID_POSICIONES_PARTY, ID_CORREO_BANDEJA, ID_CORREO_AVISO, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS].contains(&ID_FAMILIAR));
    }

    #[test]
    fn familiar_tipos_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::FamiliarTipos {
                puede_elegir: true,
                actual: 128,
                opciones: vec![
                    OpcionFamiliar {
                        numero: 132,
                        nombre: "Ely".into(),
                        cuerpo: 143,
                        cabeza: 0,
                        desc: "Te protegerá constantemente con sus conjuros defensivos.".into(),
                        habilidades: vec![
                            HabilidadFamiliar { nivel: 1, nombre: "Proyectil mágico".into(), desc: "Ataca a tu objetivo.".into() },
                            HabilidadFamiliar { nivel: 15, nombre: "Curar heridas graves".into(), desc: "Te cura.".into() },
                        ],
                    },
                    OpcionFamiliar { numero: 128, nombre: "Elemental de fuego".into(), ..Default::default() },
                ],
            },
            PaqueteExtra::FamiliarTipos { puede_elegir: false, actual: 0, opciones: vec![] },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_FAMILIAR_TIPOS);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 6);
            assert!(p.version_minima() <= crate::VERSION_CLIENTE_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        assert!(![ID_POSICIONES_PARTY, ID_CORREO_BANDEJA, ID_CORREO_AVISO, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS, ID_FAMILIAR].contains(&ID_FAMILIAR_TIPOS));
    }

    /// D-417: la velocidad de `/VELOCIDAD` de un GM.
    #[test]
    fn velocidad_staff() {
        for c in [50i16, 100, 250, 400] {
            let p = PaqueteExtra::VelocidadStaff { centesimas: c };
            let b = p.bytes();
            assert_eq!(b, vec![ID_VELOCIDAD_STAFF, c as u8, (c >> 8) as u8]);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 8);
            assert!(p.version_minima() <= crate::VERSION_CLIENTE_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        assert!(![ID_POSICIONES_PARTY, ID_CORREO_BANDEJA, ID_CORREO_AVISO, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS, ID_FAMILIAR, ID_FAMILIAR_TIPOS].contains(&ID_VELOCIDAD_STAFF));
    }

    /// D-424: todos los familiares del personaje con su progreso.
    #[test]
    fn familiares_propios_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::FamiliaresPropios {
                seleccionado: 132,
                familiares: vec![
                    FamiliarPropio { tipo: 128, nombre: "Chispa".into(), cuerpo: 1, cabeza: 0, nivel: 7, exp: 33, exp_siguiente: 980, min_hp: 0, max_hp: 120, estado: estado_familiar::MUERTO },
                    FamiliarPropio { tipo: 132, nombre: "Ely".into(), nivel: 1, max_hp: 30, min_hp: 30, estado: estado_familiar::INVOCADO, ..Default::default() },
                ],
            },
            PaqueteExtra::FamiliaresPropios { seleccionado: 0, familiares: vec![] },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_FAMILIARES_PROPIOS);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), 9);
            assert!(p.version_minima() <= crate::VERSION_CLIENTE_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        assert!(![
            ID_POSICIONES_PARTY,
            ID_CORREO_BANDEJA,
            ID_CORREO_AVISO,
            ID_RECETAS_OFICIO,
            ID_LISTA_AMIGOS,
            ID_ORO_BANCO,
            ID_PREGUNTA_SERVIDOR,
            ID_QUESTS,
            ID_FAMILIAR,
            ID_FAMILIAR_TIPOS,
            ID_VELOCIDAD_STAFF
        ]
        .contains(&ID_FAMILIARES_PROPIOS));
    }

    #[test]
    fn extras_del_cliente() {
        let ps = [
            PaqueteExtraCliente::Comando { texto: "GLOBAL hola a todos".into() },
            PaqueteExtraCliente::CorreoEnviar { destino: "Pepe".into(), mensaje: "Te mando esto".into(), slot: 3, cantidad: 10, oro: 500 },
            PaqueteExtraCliente::CorreoAccion { accion: accion_correo::RETIRAR, indice: 2 },
            PaqueteExtraCliente::FamiliarInicial { tipo: 128, nombre: "Chispa".into() },
            PaqueteExtraCliente::FamiliarInicial { tipo: 133, nombre: String::new() },
            PaqueteExtraCliente::MoverObjeto { lugar: lugar_objeto::INVENTARIO, desde: 1, hasta: 25 },
            PaqueteExtraCliente::MoverObjeto { lugar: lugar_objeto::BOVEDA, desde: 40, hasta: 3 },
        ];
        for p in ps {
            let b = p.bytes();
            assert!(PaqueteExtraCliente::es_extra(b[0]));
            // No chocan con ningún `ClientPacketID` del VB6 ni con el saludo.
            assert!(b[0] > 247 && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(crate::decode_client(&b), crate::Decoded::Unknown(b[0]));
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtraCliente::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtraCliente::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= PaqueteExtraCliente::VERSION_MINIMA) };
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= PaqueteExtraCliente::VERSION_FAMILIAR_INICIAL) };
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= PaqueteExtraCliente::VERSION_MOVER_OBJETO) };
    }
}
