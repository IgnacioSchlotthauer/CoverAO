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

use crate::battle::{
    Articulo, CruceTorneo, DesafioClan, EstadoBandera, FilaClan, FilaMarcador, FilaRanking, InfoCola, MiembroClan,
};
use crate::bytequeue::{ByteQueue, QResult, Reader};

/// ID de [`PaqueteExtra::PosicionesParty`].
pub const ID_POSICIONES_PARTY: u8 = 251;
/// ID de [`PaqueteExtra::DisposicionInventario`] (D-439). Los oficios usan el 240,
/// `ID_RECETAS_OFICIO`.
pub const ID_DISPOSICION_INVENTARIO: u8 = 253;
/// Versión del saludo desde la que el cliente nuevo tiene el inventario 6×6 y las ranuras de
/// equipo (D-439): entiende [`PaqueteExtra::DisposicionInventario`] y `ChangeInventorySlot`
/// de las casillas 26..=43.
pub const VERSION_INVENTARIO_NUEVO: u8 = 11;
/// ID de [`PaqueteExtra::CasaSubastas`] (D-445, P-16). Elegido lejos de los que se van sumando
/// desde arriba (240..=255): los del VB6 terminan en [`crate::server::SERVER_PACKET_COUNT`] − 1.
pub const ID_CASA_SUBASTAS: u8 = 230;
/// Versión del saludo desde la que el cliente entiende [`PaqueteExtra::CasaSubastas`] (sale en
/// la misma tanda que el inventario 6×6, D-439).
pub const VERSION_CASA_SUBASTAS: u8 = 11;
/// ID de [`PaqueteExtra::SonidoExt`] (D-448).
pub const ID_SONIDO_EXT: u8 = 248;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::SonidoExt`] (D-448).
pub const VERSION_SONIDO_EXT: u8 = 12;
/// ID de [`PaqueteExtra::EstadoNpc`] (D-454, P-89).
pub const ID_ESTADO_NPC: u8 = 239;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::EstadoNpc`] (D-454).
pub const VERSION_ESTADO_NPC: u8 = 13;
/// ID de [`PaqueteExtra::Intervalos`] (D-457, P-92, P-93).
pub const ID_INTERVALOS: u8 = 238;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::Intervalos`] (D-457).
pub const VERSION_INTERVALOS: u8 = 14;
/// ID de [`PaqueteExtra::ModoBattle`] (D-483).
pub const ID_MODO_BATTLE: u8 = 229;
/// ID de [`PaqueteExtra::BattleBarra`] (D-486).
pub const ID_BATTLE_BARRA: u8 = 228;
/// ID de [`PaqueteExtra::BattleAviso`] (D-486).
pub const ID_BATTLE_AVISO: u8 = 227;
/// Versión del saludo desde la que el cliente nuevo entiende el modo Battlemap (D-483).
pub const VERSION_BATTLE: u8 = 15;
/// ID de [`PaqueteExtra::InsigniaFaccion`] (D-465, P-102).
pub const ID_INSIGNIA_FACCION: u8 = 237;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::InsigniaFaccion`]
/// (D-465). La 15 es la del Battlemap.
pub const VERSION_INSIGNIA_FACCION: u8 = 16;
/// ID de [`PaqueteExtra::BattleRanking`] (D-492).
pub const ID_BATTLE_RANKING: u8 = 226;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleRanking`].
pub const VERSION_BATTLE_RANKING: u8 = 17;
/// ID de [`PaqueteExtra::BattleMarca`] (D-494).
pub const ID_BATTLE_MARCA: u8 = 225;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleMarca`].
pub const VERSION_BATTLE_MARCA: u8 = 17;
/// ID de [`PaqueteExtra::BattleGm`] (D-496).
pub const ID_BATTLE_GM: u8 = 224;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleGm`].
pub const VERSION_BATTLE_GM: u8 = 17;
/// ID de [`PaqueteExtra::BattleCola`] (D-510).
pub const ID_BATTLE_COLA: u8 = 223;
/// ID de [`PaqueteExtra::BattleMarcador`] (D-510).
pub const ID_BATTLE_MARCADOR: u8 = 222;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleCola`] y
/// [`PaqueteExtra::BattleMarcador`]. Sin ellos no se puede entrar a una cola.
pub const VERSION_BATTLE_PARTIDAS: u8 = 18;
/// ID de [`PaqueteExtra::BattleAdorno`] (D-516).
pub const ID_BATTLE_ADORNO: u8 = 221;
/// ID de [`PaqueteExtra::BattleVitrina`] (D-516).
pub const ID_BATTLE_VITRINA: u8 = 220;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleAdorno`] y
/// [`PaqueteExtra::BattleVitrina`].
pub const VERSION_BATTLE_ADORNOS: u8 = 19;
/// ID de [`PaqueteExtra::BattleEvento`] (D-517).
pub const ID_BATTLE_EVENTO: u8 = 219;
/// ID de [`PaqueteExtra::BattleObjetivo`] (D-517).
pub const ID_BATTLE_OBJETIVO: u8 = 218;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleEvento`] y
/// [`PaqueteExtra::BattleObjetivo`]. Sin ellos no se puede entrar a los eventos.
pub const VERSION_BATTLE_EVENTOS: u8 = 20;
/// ID de [`PaqueteExtra::BattleTorneo`] (D-519).
pub const ID_BATTLE_TORNEO: u8 = 217;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleTorneo`]. Sin él
/// no se puede entrar a un torneo.
pub const VERSION_BATTLE_TORNEO: u8 = 21;
/// ID de [`PaqueteExtra::BattleInsignia`] (D-520).
pub const ID_BATTLE_INSIGNIA: u8 = 216;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleInsignia`] y los
/// artículos de tipo [`crate::battle::articulo::AURA`].
pub const VERSION_BATTLE_INSIGNIA: u8 = 21;
/// ID de [`PaqueteExtra::BattleBandos`] (D-521).
pub const ID_BATTLE_BANDOS: u8 = 215;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleBandos`].
pub const VERSION_BATTLE_BANDOS: u8 = 22;
/// ID de [`PaqueteExtra::BattleClan`] (D-522).
pub const ID_BATTLE_CLAN: u8 = 214;
/// Versión del saludo desde la que el cliente nuevo entiende [`PaqueteExtra::BattleClan`].
pub const VERSION_BATTLE_CLAN: u8 = 23;
/// IDs de [`PaqueteExtra::ClanMundo`], [`PaqueteExtra::ClanBoveda`] y [`PaqueteExtra::ClanRegistro`]
/// (D-530), y la versión del saludo desde la que el cliente nuevo los entiende.
pub const ID_CLAN_MUNDO: u8 = 213;
pub const ID_CLAN_BOVEDA: u8 = 212;
pub const ID_CLAN_REGISTRO: u8 = 211;
pub const VERSION_CLAN_MUNDO: u8 = 24;
/// ID de [`PaqueteExtra::Voz`] (D-531) y la versión del saludo desde la que se entiende.
pub const ID_VOZ: u8 = 210;
pub const VERSION_VOZ: u8 = 25;
/// ID de [`PaqueteExtra::Zona`] (D-536) y la versión del saludo desde la que se entiende.
pub const ID_ZONA: u8 = 209;
pub const VERSION_ZONA: u8 = 26;
/// ID de [`PaqueteExtra::MaterialesBoveda`] y versión del saludo desde la que se entiende (D-542).
pub const ID_MATERIALES_BOVEDA: u8 = 208;
pub const VERSION_MATERIALES_BOVEDA: u8 = 27;
/// ID de [`PaqueteExtra::ClaveServidor`] y versión del saludo desde la que se entiende (D-549).
pub const ID_CLAVE_SERVIDOR: u8 = 207;
pub const VERSION_CLAVE_SERVIDOR: u8 = 28;
/// IDs de [`PaqueteExtra::Tienda`], [`PaqueteExtra::Aspecto`] y [`PaqueteExtra::Beneficios`] (D-550), y la
/// versión del saludo desde la que se entienden.
pub const ID_TIENDA: u8 = 206;
pub const ID_ASPECTO: u8 = 205;
pub const ID_BENEFICIOS: u8 = 204;
/// D-596: desde la 38 la tienda dice en qué arma se ve cada aspecto, y hay armas que sólo tiene el cliente al día.
pub const VERSION_TIENDA: u8 = 38;
pub const VERSION_BENEFICIOS: u8 = 29;
/// IDs de [`PaqueteExtra::CaraDe`], [`PaqueteExtra::CaraDibujo`] y [`PaqueteExtra::CaraMia`] (D-553), y la
/// versión del cliente nuevo desde la que se mandan.
pub const ID_CARA_DE: u8 = 203;
pub const ID_CARA_DIBUJO: u8 = 202;
pub const ID_CARA_MIA: u8 = 201;
/// ID de [`PaqueteExtra::CaraFoto`] (D-554) y la versión del cliente nuevo desde la que se manda.
pub const ID_CARA_FOTO: u8 = 200;
pub const VERSION_FOTO: u8 = 31;
/// ID de [`PaqueteExtra::Habilidad`] y versión del saludo desde la que se entiende (D-627).
pub const ID_HABILIDAD: u8 = 190;
pub const VERSION_HABILIDAD: u8 = 43;
/// ID de [`PaqueteExtra::Premium`] y versión del saludo desde la que se entiende (D-626).
pub const ID_PREMIUM: u8 = 189;
pub const VERSION_PREMIUM: u8 = 43;
/// ID de [`PaqueteExtra::EsperaHechizos`] y versión del saludo desde la que se entiende (D-637).
pub const ID_ESPERA_HECHIZOS: u8 = 188;
pub const VERSION_ESPERA_HECHIZOS: u8 = 44;
/// ID de [`PaqueteExtra::ColoresTienda`] y versión del saludo desde la que se entiende (D-639).
pub const ID_COLORES_TIENDA: u8 = 187;
pub const VERSION_COLORES_TIENDA: u8 = 45;
/// ID de [`PaqueteExtra::Jinete`] y versión del saludo desde la que se entiende (D-642).
pub const ID_JINETE: u8 = 186;
pub const VERSION_JINETE: u8 = 46;
/// ID de [`PaqueteExtra::Cofre`] y versión del saludo desde la que se entiende (D-663).
pub const ID_COFRE: u8 = 185;
pub const VERSION_COFRE: u8 = 47;
/// Cuántos hechizos lleva como mucho.
const MAX_ESPERA_HECHIZOS: usize = 60;
/// D-611: desde esta versión se sabe que la compra ya elegida sigue abierta.
pub const VERSION_FOTO_ELEGIDA: u8 = 42;
pub const VERSION_CARA: u8 = 30;
/// ID de [`PaqueteExtra::CodigoCuenta`] (D-561) y la versión del cliente nuevo desde la que se manda.
pub const ID_CODIGO_CUENTA: u8 = 199;
pub const VERSION_CODIGO_CUENTA: u8 = 32;
/// ID de [`PaqueteExtra::Tutorial`] (D-562) y la versión del cliente nuevo desde la que se manda.
pub const ID_TUTORIAL: u8 = 198;
pub const VERSION_TUTORIAL: u8 = 33;
/// ID de [`PaqueteExtra::BattleArena`] (D-567) y la versión del cliente nuevo desde la que se manda.
pub const ID_BATTLE_ARENA: u8 = 197;
pub const VERSION_BATTLE_ARENA: u8 = 34;
/// ID de [`PaqueteExtra::Grupo`] (D-584) y la versión del cliente nuevo desde la que se manda.
pub const ID_GRUPO: u8 = 196;
pub const VERSION_GRUPO: u8 = 35;
/// ID de [`PaqueteExtra::Compras`] (D-585) y la versión del cliente nuevo desde la que se manda.
pub const ID_COMPRAS: u8 = 195;
pub const VERSION_COMPRAS: u8 = 36;
/// ID de [`PaqueteExtra::Brillo`] (D-591) y la versión del cliente nuevo desde la que se manda.
pub const ID_BRILLO: u8 = 194;
pub const VERSION_BRILLO: u8 = 37;
/// ID de [`PaqueteExtra::Conjuro`] (D-597) y la versión del cliente nuevo desde la que se manda.
pub const ID_CONJURO: u8 = 193;
pub const VERSION_CONJURO: u8 = 39;
/// ID de [`PaqueteExtra::BrilloColgante`] (D-604) y la versión del cliente nuevo desde la que se manda.
pub const ID_BRILLO_COLGANTE: u8 = 192;
pub const VERSION_BRILLO_COLGANTE: u8 = 40;
/// ID de [`PaqueteExtra::Colores`] (D-609) y la versión del cliente nuevo desde la que se manda, la misma desde la que
/// los números de `Aspecto` pueden llevar un color ([`crate::tienda::tinte`]).
pub const ID_COLORES: u8 = 191;
pub const VERSION_COLORES: u8 = 41;

/// Qué muestra el cliente del tutorial ([`GuiaTutorial::fase`]).
pub mod fase_tutorial {
    /// Nada (terminó, lo omitió o la próxima tarea es para más adelante).
    pub const NADA: u8 = 0;
    /// La ventana que pregunta si lo quiere hacer.
    pub const BIENVENIDA: u8 = 1;
    /// Un paso.
    pub const PASO: u8 = 2;
    /// La ventana del final.
    pub const LISTO: u8 = 3;
}

/// El paso del tutorial guiado en el que está el personaje (D-562).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct GuiaTutorial {
    /// [`fase_tutorial`].
    pub fase: u8,
    /// Paso `numero` de `total`; `total` = 0: es una tarea suelta y no del tutorial.
    pub numero: u8,
    pub total: u8,
    pub titulo: String,
    /// `{mover}`, `{combate}`, `{atacar}`, `{usar}` y `{hablar}` los cambia el cliente por las teclas del jugador.
    pub texto: String,
    /// "1.500 de experiencia y 500 de oro"; vacío = no paga (ya lo cobró).
    pub premio: String,
    /// Qué ganó recién. Se manda una sola vez.
    pub aviso: String,
    /// Van `hecho` de `meta`; `meta` = 0: no se cuenta nada.
    pub hecho: i16,
    pub meta: i16,
    /// Objeto para remarcar en el inventario y en el comercio.
    pub obj: i16,
    /// Adónde ir dentro del mapa en el que está; `mapa` = 0: a ningún lado.
    pub mapa: i16,
    pub x: u8,
    pub y: u8,
    /// La marca es un personaje o criatura (si no, una salida).
    pub criatura: bool,
    /// El mapa donde termina el camino.
    pub destino: i16,
    /// Baldosas de `mapa` tapadas por una puerta que se abre.
    pub puertas: Vec<(u8, u8)>,
}

/// Qué ventana del código por mail tiene que mostrar el cliente ([`PaqueteExtra::CodigoCuenta`]).
pub mod paso_codigo {
    /// Ninguna: el código estaba bien.
    pub const CERRAR: u8 = 0;
    /// Está entrando y hace falta el código, salvo que la cuenta conozca esta computadora: el cliente contesta
    /// `EQUIPO marca` si tiene una, o `CODIGO ENVIAR`.
    pub const EQUIPO: u8 = 1;
    /// Se mandó un código a `correo`: hay que escribirlo.
    pub const ESCRIBIR: u8 = 2;
    /// Ya entró, pero la cuenta no tiene un mail confirmado: ofrecerle que lo haga.
    pub const CONFIRMAR: u8 = 3;
    /// Cómo está, para Opciones.
    pub const ESTADO: u8 = 4;
}
/// Filas que entran en un [`PaqueteExtra::BattleRanking`].
pub const MAX_FILAS_RANKING: usize = 50;
/// Lotes que entran en un [`PaqueteExtra::CasaSubastas`] (también el máximo de la casa).
pub const MAX_LOTES_CASA: usize = 300;
/// Subastas terminadas del jugador que entran en un [`PaqueteExtra::CasaSubastas`].
pub const MAX_HISTORIAL_CASA: usize = 40;
/// Duraciones que entran en [`ReglasCasa::duraciones`].
pub const MAX_DURACIONES_CASA: usize = 8;

/// Qué es un lote para el que recibe [`PaqueteExtra::CasaSubastas`] (D-445).
pub mod estado_lote {
    /// Ni lo publicó ni ofertó.
    pub const NINGUNO: u8 = 0;
    /// Tiene la mejor oferta.
    pub const GANANDO: u8 = 1;
    /// Ofertó y alguien lo superó (su oro ya volvió por correo).
    pub const SUPERADO: u8 = 2;
    /// Lo publicó él.
    pub const MIO: u8 = 3;
}

/// Cómo terminó una subasta del historial (D-445).
pub mod resultado_lote {
    /// El que recibe la vendió (el oro le llegó por correo).
    pub const VENDIDA: u8 = 0;
    /// El que recibe la ganó o la compró (el objeto le llegó por correo).
    pub const COMPRADA: u8 = 1;
    /// Venció sin ofertas: el objeto volvió al vendedor por correo.
    pub const VENCIDA: u8 = 2;
    /// El vendedor la canceló (sin ofertas): el objeto volvió por correo.
    pub const CANCELADA: u8 = 3;
}

/// Un lote en venta de la casa de subastas (D-445).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoteSubasta {
    pub id: i32,
    pub obj: i16,
    pub grh: i16,
    pub nombre: String,
    /// `ObjType`.
    pub tipo: u8,
    /// Nivel mínimo para usarlo (0 = cualquiera).
    pub nivel: u8,
    pub cantidad: i16,
    pub vendedor: String,
    pub precio_inicial: i32,
    /// Mejor oferta (0 = sin ofertas).
    pub oferta: i32,
    pub ofertas: i16,
    /// Lo mínimo que hay que ofertar ahora.
    pub minima: i32,
    /// "Comprar ya" (0 = no tiene).
    pub compra_ya: i32,
    /// Segundos que le quedan.
    pub restante_s: i32,
    /// [`estado_lote`] para el que lo recibe.
    pub estado: u8,
}

/// Una subasta terminada en la que participó el que la recibe (D-445).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LoteTerminado {
    pub obj: i16,
    pub grh: i16,
    pub nombre: String,
    pub cantidad: i16,
    /// Precio final (0 si venció o se canceló).
    pub precio: i32,
    /// [`resultado_lote`].
    pub resultado: u8,
    /// El comprador (si la vendió) o el vendedor (si la compró).
    pub otro: String,
    /// Segundos desde que terminó.
    pub hace_s: i32,
}

/// Reglas de la casa de subastas que muestra la ventana (D-445).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ReglasCasa {
    /// (horas, porcentaje del precio inicial que se cobra al publicar).
    pub duraciones: Vec<(u16, u8)>,
    /// Comisión mínima al publicar (oro).
    pub comision_minima: i32,
    /// Porcentaje que se descuenta al vendedor al venderse.
    pub comision_venta_pct: u8,
    /// Cada oferta supera a la anterior al menos en este porcentaje (mínimo 1 moneda).
    pub aumento_minimo_pct: u8,
    pub nivel_minimo: u8,
    /// Subastas abiertas a la vez por jugador.
    pub max_por_jugador: u8,
}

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
/// ID de [`PaqueteExtraCliente::ViajarDirecto`] (cliente → servidor, D-438).
pub const ID_CLI_VIAJAR_DIRECTO: u8 = 255;
/// ID de [`PaqueteExtraCliente::Sellado`] (cliente → servidor, D-549).
pub const ID_CLI_SELLADO: u8 = 251;

/// Dónde se mueve un objeto en [`PaqueteExtraCliente::MoverObjeto`].
pub mod lugar_objeto {
    /// El inventario del personaje (casillas 1..=25).
    pub const INVENTARIO: u8 = 0;
    /// La bóveda (casillas 1..=40), con la bóveda abierta.
    pub const BOVEDA: u8 = 1;
    /// No mueve nada (D-602): avisa qué pestaña de la bóveda se está viendo (`desde`, desde 0; `hasta` va en 255), que es
    /// donde se guarda lo que se deposite.
    pub const PESTANIA_BOVEDA: u8 = 2;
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

/// Uno del grupo (D-584).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MiembroGrupo {
    pub nombre: String,
    pub clase: u8,
    pub nivel: u8,
    /// De 0 a 100. El maná es 255 en las clases que no usan.
    pub vida: u8,
    pub mana: u8,
    pub lider: bool,
    pub muerto: bool,
    /// Está vivo y cerca: cobra su parte de lo que mate quien recibe el paquete.
    pub cobra: bool,
    /// 0: no se sabe (la sede de un clan).
    pub mapa: i16,
    pub x: u8,
    pub y: u8,
}

/// Alguien que invita a su grupo o que pide entrar (D-584).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AvisoGrupo {
    pub nombre: String,
    /// Pide entrar al grupo del que recibe el paquete; si no, lo invita al suyo.
    pub pide: bool,
    pub clase: u8,
    pub nivel: u8,
    /// Cuántos son en el grupo que invita.
    pub cuantos: u8,
    /// Segundos que quedan para contestar, de a diez.
    pub quedan: u8,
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
#[derive(Debug, Clone, PartialEq)]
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
    /// D-439: cómo es el inventario de esta conexión, al entrar y antes de las casillas:
    /// `casillas` (25 o 36), si tiene las ranuras de equipo (casillas 37..=43: arma, armadura,
    /// casco, escudo, barca, montura y runa) y el `FLAGORO` con el que se tira u ofrece oro
    /// (26, o 44 con 36 casillas). Sin este paquete el cliente usa 25 casillas sin ranuras.
    /// Formato: casillas (byte), equipo (boolean) y flag de oro (byte).
    DisposicionInventario { casillas: u8, equipo: bool, flag_oro: u8 },
    /// D-445 (P-16): la casa de subastas para el que la recibe: si hay que abrir la ventana
    /// (clic en el Subastador o `/SUBASTA`; si no, sólo se actualiza la abierta), las reglas,
    /// los lotes en venta (con su [`estado_lote`] para él) y sus subastas terminadas. Desde la
    /// versión [`VERSION_CASA_SUBASTAS`] del saludo. Formato: abrir (boolean); reglas: cantidad
    /// de duraciones (byte) y cada una horas (integer) y porcentaje (byte), comisión mínima
    /// (long), comisión de venta, aumento mínimo, nivel mínimo y máximo por jugador (bytes);
    /// cantidad de lotes (integer) y cada uno id (long), obj, grh (integers), nombre (string),
    /// tipo, nivel (bytes), cantidad (integer), vendedor (string), precio inicial, oferta
    /// (longs), ofertas (integer), mínima, compra ya, restante (longs) y estado (byte);
    /// cantidad de terminadas (byte) y cada una obj, grh (integers), nombre (string), cantidad
    /// (integer), precio (long), resultado (byte), otro (string) y hace (long).
    CasaSubastas { abrir: bool, reglas: ReglasCasa, lotes: Vec<LoteSubasta>, historial: Vec<LoteTerminado> },
    /// D-448: como `PlayWave` pero con el número de sonido de 16 bits, para los sonidos propios
    /// del cliente nuevo (`cliente-editado/WAV/<n>.wav`, n > 255). `x` = `y` = 0: sin distancia
    /// (suena a todo volumen), como `PlayWave`. Desde la versión [`VERSION_SONIDO_EXT`] del
    /// saludo. Formato: sonido (integer), x, y (bytes).
    SonidoExt { wave: u16, x: u8, y: u8 },
    /// D-454 (P-89): cuánto le queda paralizado e inmovilizado a la criatura del `char_index`,
    /// en milisegundos (0 = ya no lo está; con `IntervaloNpcAI` = 380 la parálisis de un
    /// hechizo dura más de 3 minutos, por eso son longs). Se manda al área
    /// cuando se la paraliza o inmoviliza, cuando se le termina antes (remover parálisis,
    /// muerte) y a quien la ve aparecer todavía paralizada. El cliente cuenta hacia atrás solo.
    /// Desde la versión [`VERSION_ESTADO_NPC`] del saludo. Formato: char index (integer),
    /// paralizado, inmovilizado (longs).
    EstadoNpc { char_index: i16, paralizado_ms: u32, inmovilizado_ms: u32 },
    /// Un jefe marcó el piso (D-536): `tipo` 1 veneno, 2 ceguera, 3 fuego, 4 temblor; cae dentro de `aviso_ms`
    /// y queda `dura_ms`. Sin baldosas: la zona `id` se borra.
    Zona { id: i16, tipo: u8, aviso_ms: i16, dura_ms: i16, baldosas: Vec<(u8, u8)> },
    /// Lo que suma la bóveda para fabricar (objeto, cantidad), D-542. Vacío: acá no cuenta.
    MaterialesBoveda { objetos: Vec<(i16, i32)> },
    /// D-549: la clave pública del servidor y un reto nuevo por conexión, para que el cliente mande
    /// las contraseñas cifradas ([`crate::sellado`]). Apenas llega el saludo. Formato: 32 y 16 bytes.
    ClaveServidor { publica: crate::sellado::Clave, reto: crate::sellado::Reto },
    /// La tienda por créditos (D-550): saldo, lo que se vende, lo que ya es de la cuenta y sus compras.
    Tienda(Box<crate::tienda::Tienda>),
    /// D-663: el Cofre de la Legión, después de cada `Tienda` y cuando cambia.
    Cofre(Box<crate::cofre::Cofre>),
    /// Cómo se ve `char_index` en lugar de su equipo real (0: lo real). Sólo si hay algo que cambiar o
    /// si dejó de haberlo. Formato: cinco integers.
    Aspecto { char_index: i16, aspecto: crate::tienda::Aspecto },
    /// Lo que la cuenta tiene de más: personajes, lugares de bóveda y listas de compras en total. En
    /// la pantalla de personajes y al comprar. Formato: tres bytes.
    Beneficios { personajes: u8, boveda: u8, atajos: u8 },
    /// D-627: la habilidad que tiene activa un personaje. `queda_ms` 0: ya no la
    /// tiene. `hechizo` 0: nada activo y todas las esperas en cero. `aciertos`: cuántos
    /// ataques le quedan que no fallan. `defensa`: cuánto menos daño recibe, en % (negativo: cuánto más). `espera_ms` es
    /// lo que falta para volver a usar `hechizo` y `comun_ms`, para usar cualquier otra; al resto del área van en 0.
    Habilidad { char_index: i16, hechizo: i16, queda_ms: i32, aciertos: u8, defensa: i8, espera_ms: i32, comun_ms: i32 },
    /// D-637: cuánto falta para poder lanzar cualquiera de estos hechizos del libro (los que dañan en área).
    /// Formato: long, byte y un integer por hechizo.
    EsperaHechizos { espera_ms: i32, hechizos: Vec<i16> },
    /// D-639: qué colores tiene la cuenta de cada skin y cuánto salen, antes de cada `Tienda`. `parcial`: en esa `Tienda`
    /// vienen sólo los productos que cambiaron. Formato: boolean, integer y por cada uno integer, dos longs y un byte.
    ColoresTienda { parcial: bool, colores: Vec<crate::tienda::Colores> },
    /// Horas de Premium que le quedan a la cuenta, y lo que cuesta suelta una cara de Premium y una de la tienda (D-626).
    /// Sin este paquete se puede elegir cualquiera.
    Premium { horas: i32, cara_premium: i32, cara_tienda: i32 },
    /// D-553: el personaje `char_index` lleva la cara propia `id` en lugar de su cabeza (0: ninguna). En
    /// la lista de personajes, antes de entrar, `char_index` es el lugar en la lista en negativo.
    /// Formato: char_index (integer) e id (long).
    CaraDe { char_index: i16, id: i32 },
    /// D-553: el dibujo de una parte de la cara `id` ([`crate::cara::Dibujo::de_bytes`]; vacío: no hay).
    /// Formato: id (long), parte (byte), largo (integer) y bytes.
    CaraDibujo { id: i32, parte: u8, datos: Vec<u8> },
    /// D-553: la cara propia de este personaje (0: no tiene) y si la lleva puesta y oculta el
    /// casco para que se vea.
    /// Formato: id (long), puesta y sin_casco (bytes).
    CaraMia { id: i32, puesta: bool, sin_casco: bool },
    /// D-554: cómo va la cara que este personaje hace con su foto ([`crate::foto`]): si está el servicio que las
    /// dibuja, el estado ([`crate::foto::estado`]), cuántas fotos le quedan, cuántos dibujos hay para elegir (vienen
    /// antes, como [`Self::CaraDibujo`] con id -1 y -2) y un aviso para mostrarle.
    /// Formato: cuatro bytes y el aviso (string).
    CaraFoto { servicio: bool, estado: u8, quedan: u8, dibujos: u8, aviso: String },
    /// D-561: el código por mail de la cuenta: qué mostrar ([`paso_codigo`]), para qué es el código (0 entrar, 1
    /// confirmar el mail, 2 cambiarlo, 3 apagarlo), el mail (tapado salvo el que se acaba de escribir), si está
    /// confirmado, si el código está prendido, si el servidor puede mandar mails, y un aviso.
    /// Formato: cinco bytes y dos strings.
    CodigoCuenta { paso: u8, para: u8, correo: String, confirmado: bool, activo: bool, disponible: bool, aviso: String },
    /// D-562: el tutorial guiado. Formato: fase, numero, total (bytes), título, texto, premio y aviso (strings),
    /// hecho, meta, obj y mapa (integers), x, y, criatura (bytes), destino (integer), cantidad de puertas (byte) y
    /// por cada una x, y (bytes).
    Tutorial(Box<GuiaTutorial>),
    /// D-567: cuántos rivales vivos hay en el Coliseo o en el de novatos, sin contarlo a él; -1 si no está en
    /// ninguno. Cada vez que cambia. Formato: un integer.
    BattleArena { otros: i16 },
    /// D-584: los del grupo (con él, el líder primero; vacío si no está en ninguno) y quiénes esperan que conteste.
    /// Cada segundo si cambió algo. Formato: cantidad (byte) y por cada uno nombre (string), clase, nivel, vida,
    /// maná, banderas (1 líder, 2 muerto, 4 cobra) (bytes), mapa (integer), x, y (bytes); cantidad de avisos (byte) y
    /// por cada uno nombre (string), si pide (boolean), clase, nivel, cuántos y segundos (bytes).
    Grupo { miembros: Vec<MiembroGrupo>, avisos: Vec<AvisoGrupo> },
    /// D-585: el Proveedor de una ciudad: lo que se vende ahí (objeto y precio de uno) y las listas de compras del
    /// personaje (objeto y cuántos quiere tener). Formato: si abre la ventana (boolean), objetos por lista (byte), oro en
    /// el banco (long), cantidad de productos (integer) y por cada uno objeto (integer) y precio (single); cantidad de
    /// listas (byte) y por cada una cantidad (byte) y objeto y cuántos (integers).
    Compras { abrir: bool, max_objetos: u8, banco: i32, productos: Vec<(i16, f32)>, listas: Vec<Vec<(i16, i16)>> },
    /// D-591: el efecto de fondo del arma de un jugador, apenas se lo ve y cuando cambia. Formato: CharIndex
    /// (integer), nivel (byte, 0 sin efecto), figura (integer), rojo, verde y azul (bytes).
    Brillo { char_index: i16, brillo: crate::brillo::Brillo },
    /// D-604: lo mismo para el colgante, el anillo o el amuleto, que se ve junto con el del arma. Mismo formato.
    BrilloColgante { char_index: i16, brillo: crate::brillo::Brillo },
    /// D-642: lo que lleva puesto un jugador que va montado, para dibujarlo sentado en las monturas que vienen sin jinete:
    /// el cuerpo de su ropa y el de la skin que tiene encima (0: ninguna). Formato: CharIndex, ropa y aspecto (integers).
    Jinete { char_index: i16, ropa: i16, aspecto: i16 },
    /// D-609: de qué color lleva el personaje cada aspecto suyo, antes de cada `Tienda`. Los que no están van como se
    /// dibujaron. Formato: cantidad (byte) y por cada uno producto (integer) y color (byte).
    Colores(Vec<(i16, u8)>),
    /// D-597: un hechizo que se ve, en lugar de `CreateFX` y `CharParticleCreate`: qué hechizo es, el CharIndex del que
    /// lo lanza (0 si no se tiene que saber) y el del que lo recibe, y su FX, vueltas y partícula de siempre, para el que
    /// no tiene un efecto propio en el cliente. Formato: seis integers.
    Conjuro { hechizo: i16, desde: i16, hacia: i16, fx: i16, vueltas: i16, particula: i16 },
    /// D-457: cada cuántos ms puede el personaje pegar, lanzar hechizos, tirar flechas, alternar
    /// golpe y hechizo (`combo`) y tomar pociones, según `Server.ini` y su clase. Al entrar y si
    /// cambia de clase. Formato: cinco integers.
    Intervalos { golpe: i16, hechizo: i16, flechas: i16, combo: i16, pociones: i16 },
    /// D-483: este servidor es el modo Battlemap y no el mundo. Se manda en cuanto llega el
    /// saludo (antes de la cuenta) para que el cliente cambie la creación de personajes y diga
    /// "monedas" en vez de oro. Sin datos.
    ModoBattle,
    /// D-486: la barra de batalla del jugador. Al entrar y cada vez que cambia algo. Formato:
    /// monedas (long), racha (integer), muertes y muertes recibidas (longs).
    BattleBarra { monedas: i32, racha: i16, muertes: i32, muertes_recibidas: i32 },
    /// D-486: alguien mató a alguien en el battle. Formato: asesino, víctima (strings),
    /// monedas que ganó el asesino (long), motivo de los extras (string, puede ser vacío).
    BattleAviso { asesino: String, victima: String, monedas: i32, motivo: String },
    /// D-465: insignia de los rangos altos de facción de un personaje. `ejercito`: 1 Armada, 2
    /// Milicia, 3 Caos; `nivel`: 0 sin insignia, 1 aura (rango 9), 2 aura y nombre con brillo
    /// (rango 10). Al verlo aparecer y cuando cambia. Formato: char index (integer), ejército,
    /// nivel (bytes).
    InsigniaFaccion { char_index: i16, ejercito: u8, nivel: u8 },
    /// D-492: una tabla del ranking del battle, que abre (o actualiza) la ventana de Ranking.
    /// `tabla` y `periodo` son de [`crate::battle`]; `clase` 0 = todas. `minimo`: muertes que
    /// hacen falta para entrar en la tabla (0 = ninguna). `propia`: la del que la pide, aunque no
    /// esté entre las primeras ([`FilaRanking::puesto`] 0 si no entra). Formato: tabla, período,
    /// clase (bytes), temporada, mínimo (integers), cantidad (byte) y las filas; hay propia
    /// (boolean) y la fila. Fila: puesto (integer), nombre (string), clase, raza (bytes), poder
    /// de equipo (integer), valor, muertes, recibidas y asistencias (longs).
    BattleRanking {
        tabla: u8,
        periodo: u8,
        clase: u8,
        temporada: i16,
        minimo: i16,
        filas: Vec<FilaRanking>,
        propia: Option<FilaRanking>,
    },
    /// D-494: la cabeza de un personaje tiene precio (`monedas` que cobra el que lo mate; 0 le
    /// saca la marca). Formato: CharIndex (integer), monedas (integer).
    BattleMarca { char_index: i16, monedas: i16 },
    /// D-496: lo que pidió un GM desde el panel de `/MOD` del battle
    /// ([`crate::battle::tema_gm`]). Formato: tema (byte), título (string), cantidad de filas
    /// (byte) y por fila la cantidad de columnas (byte) y sus textos (strings).
    BattleGm { tema: u8, titulo: String, filas: Vec<Vec<String>> },
    /// D-510: las colas del battle y en qué anda el jugador. `abrir`: abre la ventana (si no,
    /// sólo la actualiza). `estado`: [`crate::battle::estado_cola`]; `modo`: en el que está
    /// esperando o jugando ([`crate::battle::Modo`]); `segundos`: cuánto hace que espera, o
    /// cuánto le falta para poder anotarse. Formato: abrir (boolean), estado, modo (bytes),
    /// segundos (integer), cantidad de modos (byte) y por cada uno en cola, partidas, mínimo
    /// (bytes), Elo, ganadas y perdidas (integers).
    BattleCola { abrir: bool, estado: u8, modo: u8, segundos: i16, modos: Vec<InfoCola> },
    /// D-510: la partida que está jugando. Sin filas: ya no juega ninguna. `fase`:
    /// [`crate::battle::fase`]; `segundos`: lo que falta de la fase; `puntos`: rondas o muertes de
    /// cada equipo; `meta`: con cuántos se gana; `propio`: su equipo; `ganador`: equipo,
    /// [`crate::battle::EMPATE`] o [`crate::battle::SIN_GANADOR`]. Formato: modo, fase (bytes),
    /// segundos, puntos azul, puntos rojo, meta (integers), ronda, propio, ganador (bytes),
    /// cantidad (byte) y por fila equipo (byte), nombre (string), clase, estado (bytes),
    /// muertes, recibidas y asistencias (integers).
    BattleMarcador {
        modo: u8,
        fase: u8,
        segundos: i16,
        puntos: [i16; 2],
        meta: i16,
        ronda: u8,
        propio: u8,
        ganador: u8,
        filas: Vec<FilaMarcador>,
    },
    /// D-516: cómo se ve el nombre de un personaje. `rgb`: el color (todo 0 = el de siempre);
    /// `bandera`: la que lleva encima (0 ninguna, 1 la azul, 2 la roja). Formato: CharIndex
    /// (integer), rojo, verde, azul y bandera (bytes).
    BattleAdorno { char_index: i16, rgb: [u8; 3], bandera: u8 },
    /// D-516: los títulos y colores de nombre, propios y en venta, y lo que se cuenta de la
    /// temporada. `abrir`: abre la ventana (si no, sólo la actualiza). Formato: abrir (boolean),
    /// nombre del personaje (string), precio de cambiarlo (long), cantidad de renglones de la
    /// temporada (byte) y sus textos (strings), cantidad de artículos (byte) y por cada uno tipo
    /// (byte), nombre (string), precio (long), estado, rojo, verde y azul (bytes).
    BattleVitrina { abrir: bool, nombre: String, cambio_nombre: i32, temporada: Vec<String>, articulos: Vec<Articulo> },
    /// D-517: el evento que está por empezar. `modo`: cuál ([`crate::battle::SIN_EVENTO`]: ninguno);
    /// `segundos`: lo que falta (0: espera que se anoten los que hacen falta); `minimo`: con cuántos
    /// empieza; `horario`: a qué horas se juegan. Formato: modo (byte), segundos (integer), mínimo
    /// (byte), horario (string).
    BattleEvento { modo: u8, segundos: i16, minimo: u8, horario: String },
    /// D-517: lo que se disputa en la partida, para dibujarlo. `zona`: las esquinas de la colina
    /// (todo 0: no hay); `dueno`: 0 azul, 1 rojo o [`crate::battle::zona`]; `banderas`: la azul y la
    /// roja, o ninguna. Formato: x1, y1, x2, y2, dueño (bytes), cantidad (byte) y por cada bandera
    /// estado, x, y (bytes) y quién la lleva (string).
    BattleObjetivo { zona: [u8; 4], dueno: u8, banderas: Vec<EstadoBandera> },
    /// D-520: lo que se ve de un personaje además del título y el color: el aura
    /// ([`crate::battle::aura`]), su bando (0: ninguno) y su clan. Formato: CharIndex (integer),
    /// aura, bando (bytes) y clan (string).
    BattleInsignia { char_index: i16, aura: u8, bando: u8, clan: String },
    /// D-521: la guerra de bandos. Los arreglos de a dos son del Alba y del Ocaso.
    BattleBandos {
        /// Abrir la ventana: la pidió el jugador.
        abrir: bool,
        /// Su bando: 1 o 2; 0, todavía no eligió.
        propio: u8,
        /// A cuál puede entrar ahora.
        puede: [bool; 2],
        /// Días que faltan para que termine la semana.
        dias: u8,
        /// Puntos de la semana, semanas ganadas en la temporada y los que jugaron hace poco.
        puntos: [i32; 2],
        semanas: [u8; 2],
        miembros: [i16; 2],
        /// Lo que aportó en la semana y hoy, el tope por día y el mínimo para cobrar.
        aporte: i32,
        hoy: i32,
        tope: i32,
        minimo: i32,
        /// Lo que sale cambiarse.
        cambio: i32,
        /// Cómo terminó la semana pasada; vacío si no se sabe.
        anterior: String,
        reglas: Vec<String>,
        /// Los que más aportaron en la semana.
        mejores: [Vec<(String, i32)>; 2],
    },
    /// D-522: el clan propio y la tabla de clanes.
    BattleClan {
        /// Abrir la ventana: la pidió el jugador.
        abrir: bool,
        /// El clan del que lo recibe; vacío si no tiene.
        propio: String,
        /// [`crate::battle::rango_clan`].
        rango: u8,
        /// Los títulos que ganó el clan.
        logros: Vec<String>,
        miembros: Vec<MiembroClan>,
        /// Los que pidieron entrar. Sólo les llega al líder y a los oficiales.
        pedidos: Vec<String>,
        /// Los clanes que lo invitaron, y al que pidió entrar (vacío: a ninguno).
        invitaciones: Vec<String>,
        pedido: String,
        desafio: DesafioClan,
        tabla: Vec<FilaClan>,
        /// Lo que sale fundar uno, cuántos entran y de cuántos por lado son los desafíos.
        precio: i32,
        maximo: u8,
        lados: [u8; 2],
        reglas: Vec<String>,
    },
    /// D-530: la ventana del clan del Mundo.
    ClanMundo(Box<crate::clan::Ventana>),
    /// D-530: lo que hay en la bóveda del clan.
    ClanBoveda(Vec<crate::clan::EnBoveda>),
    /// D-530: los últimos movimientos del clan, del más nuevo al más viejo.
    ClanRegistro(Vec<crate::clan::Renglon>),
    /// D-531: el chat de voz ([`crate::voz`]): por qué puerto UDP del mismo servidor va, la clave de
    /// esta sesión y a cuántos tiles se oye cada modo. `puerto` 0: el servidor no tiene voz.
    Voz { puerto: u16, token: u64, alcances: crate::voz::Alcances },
    /// D-519: el torneo anunciado, en juego o recién terminado. `estado`:
    /// [`crate::battle::estado_torneo`]; `propio`: [`crate::battle::torneo_propio`]; `segundos`: los
    /// que faltan para que empiece; `pozo`: lo que se lleva el campeón. Formato: abrir (boolean),
    /// estado, propio (bytes), segundos (integer), inscripción, pozo (longs), mínimo, cupos (bytes),
    /// horario (string), cantidad de anotados (byte) y sus nombres (strings), cantidad de peleas
    /// (byte) y por cada una ronda (byte), los dos nombres (strings), sus puntos (2 bytes), jugando
    /// (boolean) y ganador (byte).
    BattleTorneo {
        abrir: bool,
        estado: u8,
        propio: u8,
        segundos: i16,
        inscripcion: i32,
        pozo: i32,
        minimo: u8,
        cupos: u8,
        horario: String,
        anotados: Vec<String>,
        cruces: Vec<CruceTorneo>,
    },
}

/// Hasta 255 textos, con la cantidad (byte) adelante.
fn escribir_textos(q: &mut ByteQueue, v: &[String]) -> QResult<()> {
    let n = v.len().min(u8::MAX as usize);
    q.write_byte(n as u8)?;
    v[..n].iter().try_for_each(|t| q.write_ascii_string(t))
}

fn leer_textos(r: &mut Reader<'_>) -> QResult<Vec<String>> {
    (0..r.byte()?).map(|_| r.string()).collect()
}

fn escribir_fila(q: &mut ByteQueue, f: &FilaRanking) -> QResult<()> {
    q.write_integer(f.puesto as i16)?;
    q.write_ascii_string(&f.nombre)?;
    q.write_byte(f.clase)?;
    q.write_byte(f.raza)?;
    q.write_integer(f.pe as i16)?;
    for v in [f.valor, f.muertes, f.recibidas, f.asistencias] {
        q.write_long(v)?;
    }
    Ok(())
}

fn leer_fila(r: &mut Reader<'_>) -> QResult<FilaRanking> {
    Ok(FilaRanking {
        puesto: r.integer()? as u16,
        nombre: r.string()?,
        clase: r.byte()?,
        raza: r.byte()?,
        pe: r.integer()? as u16,
        valor: r.long()?,
        muertes: r.long()?,
        recibidas: r.long()?,
        asistencias: r.long()?,
    })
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
            PaqueteExtra::DisposicionInventario { .. } => ID_DISPOSICION_INVENTARIO,
            PaqueteExtra::CasaSubastas { .. } => ID_CASA_SUBASTAS,
            PaqueteExtra::SonidoExt { .. } => ID_SONIDO_EXT,
            PaqueteExtra::EstadoNpc { .. } => ID_ESTADO_NPC,
            PaqueteExtra::Intervalos { .. } => ID_INTERVALOS,
            PaqueteExtra::ModoBattle => ID_MODO_BATTLE,
            PaqueteExtra::BattleBarra { .. } => ID_BATTLE_BARRA,
            PaqueteExtra::BattleAviso { .. } => ID_BATTLE_AVISO,
            PaqueteExtra::InsigniaFaccion { .. } => ID_INSIGNIA_FACCION,
            PaqueteExtra::BattleRanking { .. } => ID_BATTLE_RANKING,
            PaqueteExtra::BattleMarca { .. } => ID_BATTLE_MARCA,
            PaqueteExtra::BattleGm { .. } => ID_BATTLE_GM,
            PaqueteExtra::BattleCola { .. } => ID_BATTLE_COLA,
            PaqueteExtra::BattleMarcador { .. } => ID_BATTLE_MARCADOR,
            PaqueteExtra::BattleAdorno { .. } => ID_BATTLE_ADORNO,
            PaqueteExtra::BattleVitrina { .. } => ID_BATTLE_VITRINA,
            PaqueteExtra::BattleEvento { .. } => ID_BATTLE_EVENTO,
            PaqueteExtra::BattleObjetivo { .. } => ID_BATTLE_OBJETIVO,
            PaqueteExtra::BattleTorneo { .. } => ID_BATTLE_TORNEO,
            PaqueteExtra::BattleInsignia { .. } => ID_BATTLE_INSIGNIA,
            PaqueteExtra::BattleBandos { .. } => ID_BATTLE_BANDOS,
            PaqueteExtra::BattleClan { .. } => ID_BATTLE_CLAN,
            PaqueteExtra::ClanMundo(_) => ID_CLAN_MUNDO,
            PaqueteExtra::ClanBoveda(_) => ID_CLAN_BOVEDA,
            PaqueteExtra::ClanRegistro(_) => ID_CLAN_REGISTRO,
            PaqueteExtra::Voz { .. } => ID_VOZ,
            PaqueteExtra::Zona { .. } => ID_ZONA,
            PaqueteExtra::MaterialesBoveda { .. } => ID_MATERIALES_BOVEDA,
            PaqueteExtra::ClaveServidor { .. } => ID_CLAVE_SERVIDOR,
            PaqueteExtra::Tienda(_) => ID_TIENDA,
            PaqueteExtra::Cofre(_) => ID_COFRE,
            PaqueteExtra::Aspecto { .. } => ID_ASPECTO,
            PaqueteExtra::Beneficios { .. } => ID_BENEFICIOS,
            PaqueteExtra::Premium { .. } => ID_PREMIUM,
            PaqueteExtra::Habilidad { .. } => ID_HABILIDAD,
            PaqueteExtra::EsperaHechizos { .. } => ID_ESPERA_HECHIZOS,
            PaqueteExtra::ColoresTienda { .. } => ID_COLORES_TIENDA,
            PaqueteExtra::CaraDe { .. } => ID_CARA_DE,
            PaqueteExtra::CaraDibujo { .. } => ID_CARA_DIBUJO,
            PaqueteExtra::CaraMia { .. } => ID_CARA_MIA,
            PaqueteExtra::CaraFoto { .. } => ID_CARA_FOTO,
            PaqueteExtra::CodigoCuenta { .. } => ID_CODIGO_CUENTA,
            PaqueteExtra::Tutorial(_) => ID_TUTORIAL,
            PaqueteExtra::BattleArena { .. } => ID_BATTLE_ARENA,
            PaqueteExtra::Grupo { .. } => ID_GRUPO,
            PaqueteExtra::Compras { .. } => ID_COMPRAS,
            PaqueteExtra::Brillo { .. } => ID_BRILLO,
            PaqueteExtra::BrilloColgante { .. } => ID_BRILLO_COLGANTE,
            PaqueteExtra::Jinete { .. } => ID_JINETE,
            PaqueteExtra::Colores(_) => ID_COLORES,
            PaqueteExtra::Conjuro { .. } => ID_CONJURO,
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
            PaqueteExtra::DisposicionInventario { .. } => VERSION_INVENTARIO_NUEVO,
            PaqueteExtra::CasaSubastas { .. } => VERSION_CASA_SUBASTAS,
            PaqueteExtra::SonidoExt { .. } => VERSION_SONIDO_EXT,
            PaqueteExtra::EstadoNpc { .. } => VERSION_ESTADO_NPC,
            PaqueteExtra::Intervalos { .. } => VERSION_INTERVALOS,
            PaqueteExtra::ModoBattle | PaqueteExtra::BattleBarra { .. } | PaqueteExtra::BattleAviso { .. } => VERSION_BATTLE,
            PaqueteExtra::InsigniaFaccion { .. } => VERSION_INSIGNIA_FACCION,
            PaqueteExtra::BattleRanking { .. } => VERSION_BATTLE_RANKING,
            PaqueteExtra::BattleMarca { .. } => VERSION_BATTLE_MARCA,
            PaqueteExtra::BattleGm { .. } => VERSION_BATTLE_GM,
            PaqueteExtra::BattleCola { .. } | PaqueteExtra::BattleMarcador { .. } => VERSION_BATTLE_PARTIDAS,
            PaqueteExtra::BattleAdorno { .. } | PaqueteExtra::BattleVitrina { .. } => VERSION_BATTLE_ADORNOS,
            PaqueteExtra::BattleEvento { .. } | PaqueteExtra::BattleObjetivo { .. } => VERSION_BATTLE_EVENTOS,
            PaqueteExtra::BattleTorneo { .. } => VERSION_BATTLE_TORNEO,
            PaqueteExtra::BattleInsignia { .. } => VERSION_BATTLE_INSIGNIA,
            PaqueteExtra::BattleBandos { .. } => VERSION_BATTLE_BANDOS,
            PaqueteExtra::BattleClan { .. } => VERSION_BATTLE_CLAN,
            PaqueteExtra::ClanMundo(_) | PaqueteExtra::ClanBoveda(_) | PaqueteExtra::ClanRegistro(_) => VERSION_CLAN_MUNDO,
            PaqueteExtra::Voz { .. } => VERSION_VOZ,
            PaqueteExtra::Zona { .. } => VERSION_ZONA,
            PaqueteExtra::MaterialesBoveda { .. } => VERSION_MATERIALES_BOVEDA,
            PaqueteExtra::ClaveServidor { .. } => VERSION_CLAVE_SERVIDOR,
            PaqueteExtra::Tienda(_) | PaqueteExtra::Aspecto { .. } => VERSION_TIENDA,
            PaqueteExtra::Beneficios { .. } => VERSION_BENEFICIOS,
            PaqueteExtra::Premium { .. } => VERSION_PREMIUM,
            PaqueteExtra::Habilidad { .. } => VERSION_HABILIDAD,
            PaqueteExtra::EsperaHechizos { .. } => VERSION_ESPERA_HECHIZOS,
            PaqueteExtra::ColoresTienda { .. } => VERSION_COLORES_TIENDA,
            PaqueteExtra::Cofre(_) => VERSION_COFRE,
            PaqueteExtra::CaraDe { .. } | PaqueteExtra::CaraDibujo { .. } | PaqueteExtra::CaraMia { .. } => VERSION_CARA,
            PaqueteExtra::CaraFoto { .. } => VERSION_FOTO,
            PaqueteExtra::CodigoCuenta { .. } => VERSION_CODIGO_CUENTA,
            PaqueteExtra::Tutorial(_) => VERSION_TUTORIAL,
            PaqueteExtra::BattleArena { .. } => VERSION_BATTLE_ARENA,
            PaqueteExtra::Grupo { .. } => VERSION_GRUPO,
            PaqueteExtra::Compras { .. } => VERSION_COMPRAS,
            PaqueteExtra::Brillo { .. } => VERSION_BRILLO,
            PaqueteExtra::BrilloColgante { .. } => VERSION_BRILLO_COLGANTE,
            PaqueteExtra::Jinete { .. } => VERSION_JINETE,
            PaqueteExtra::Colores(_) => VERSION_COLORES,
            PaqueteExtra::Conjuro { .. } => VERSION_CONJURO,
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
                | ID_DISPOSICION_INVENTARIO
                | ID_CASA_SUBASTAS
                | ID_SONIDO_EXT
                | ID_ESTADO_NPC
                | ID_INTERVALOS
                | ID_MODO_BATTLE
                | ID_BATTLE_BARRA
                | ID_BATTLE_AVISO
                | ID_INSIGNIA_FACCION
                | ID_BATTLE_RANKING
                | ID_BATTLE_MARCA
                | ID_BATTLE_GM
                | ID_BATTLE_COLA
                | ID_BATTLE_MARCADOR
                | ID_BATTLE_ADORNO
                | ID_BATTLE_VITRINA
                | ID_BATTLE_EVENTO
                | ID_BATTLE_OBJETIVO
                | ID_BATTLE_TORNEO
                | ID_BATTLE_INSIGNIA
                | ID_BATTLE_BANDOS
                | ID_BATTLE_CLAN
                | ID_CLAN_MUNDO
                | ID_CLAN_BOVEDA
                | ID_CLAN_REGISTRO
                | ID_VOZ
                | ID_ZONA
                | ID_MATERIALES_BOVEDA
                | ID_CLAVE_SERVIDOR
                | ID_TIENDA
                | ID_ASPECTO
                | ID_BENEFICIOS
                | ID_PREMIUM
                | ID_HABILIDAD
                | ID_ESPERA_HECHIZOS
                | ID_COLORES_TIENDA
                | ID_CARA_DE
                | ID_CARA_DIBUJO
                | ID_CARA_MIA
                | ID_CARA_FOTO
                | ID_CODIGO_CUENTA
                | ID_TUTORIAL
                | ID_BATTLE_ARENA
                | ID_GRUPO
                | ID_COMPRAS
                | ID_BRILLO
                | ID_BRILLO_COLGANTE
                | ID_JINETE
                | ID_COFRE
                | ID_COLORES
                | ID_CONJURO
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
            PaqueteExtra::DisposicionInventario { casillas, equipo, flag_oro } => {
                q.write_byte(*casillas)?;
                q.write_boolean(*equipo)?;
                q.write_byte(*flag_oro)?;
            }
            PaqueteExtra::SonidoExt { wave, x, y } => {
                q.write_integer(*wave as i16)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            PaqueteExtra::EstadoNpc { char_index, paralizado_ms, inmovilizado_ms } => {
                q.write_integer(*char_index)?;
                q.write_long(*paralizado_ms as i32)?;
                q.write_long(*inmovilizado_ms as i32)?;
            }
            PaqueteExtra::ClaveServidor { publica, reto } => {
                for &b in publica.iter().chain(reto) {
                    q.write_byte(b)?;
                }
            }
            PaqueteExtra::MaterialesBoveda { objetos } => {
                let n = objetos.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for &(obj, cantidad) in &objetos[..n] {
                    q.write_integer(obj)?;
                    q.write_long(cantidad)?;
                }
            }
            PaqueteExtra::Zona { id, tipo, aviso_ms, dura_ms, baldosas } => {
                q.write_integer(*id)?;
                q.write_byte(*tipo)?;
                q.write_integer(*aviso_ms)?;
                q.write_integer(*dura_ms)?;
                let n = baldosas.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for (x, y) in &baldosas[..n] {
                    q.write_byte(*x)?;
                    q.write_byte(*y)?;
                }
            }
            PaqueteExtra::Intervalos { golpe, hechizo, flechas, combo, pociones } => {
                for v in [golpe, hechizo, flechas, combo, pociones] {
                    q.write_integer(*v)?;
                }
            }
            PaqueteExtra::ModoBattle => {}
            PaqueteExtra::BattleBarra { monedas, racha, muertes, muertes_recibidas } => {
                q.write_long(*monedas)?;
                q.write_integer(*racha)?;
                q.write_long(*muertes)?;
                q.write_long(*muertes_recibidas)?;
            }
            PaqueteExtra::BattleAviso { asesino, victima, monedas, motivo } => {
                q.write_ascii_string(asesino)?;
                q.write_ascii_string(victima)?;
                q.write_long(*monedas)?;
                q.write_ascii_string(motivo)?;
            }
            PaqueteExtra::InsigniaFaccion { char_index, ejercito, nivel } => {
                q.write_integer(*char_index)?;
                q.write_byte(*ejercito)?;
                q.write_byte(*nivel)?;
            }
            PaqueteExtra::BattleGm { tema, titulo, filas } => {
                q.write_byte(*tema)?;
                q.write_ascii_string(titulo)?;
                let filas = &filas[..filas.len().min(u8::MAX as usize)];
                q.write_byte(filas.len() as u8)?;
                for f in filas {
                    let f = &f[..f.len().min(u8::MAX as usize)];
                    q.write_byte(f.len() as u8)?;
                    for t in f {
                        q.write_ascii_string(t)?;
                    }
                }
            }
            PaqueteExtra::BattleCola { abrir, estado, modo, segundos, modos } => {
                q.write_boolean(*abrir)?;
                q.write_byte(*estado)?;
                q.write_byte(*modo)?;
                q.write_integer(*segundos)?;
                let modos = &modos[..modos.len().min(u8::MAX as usize)];
                q.write_byte(modos.len() as u8)?;
                for m in modos {
                    for v in [m.en_cola, m.partidas, m.minimo] {
                        q.write_byte(v)?;
                    }
                    for v in [m.elo, m.ganadas, m.perdidas] {
                        q.write_integer(v)?;
                    }
                }
            }
            PaqueteExtra::BattleMarcador { modo, fase, segundos, puntos, meta, ronda, propio, ganador, filas } => {
                q.write_byte(*modo)?;
                q.write_byte(*fase)?;
                for v in [*segundos, puntos[0], puntos[1], *meta] {
                    q.write_integer(v)?;
                }
                for v in [ronda, propio, ganador] {
                    q.write_byte(*v)?;
                }
                let filas = &filas[..filas.len().min(u8::MAX as usize)];
                q.write_byte(filas.len() as u8)?;
                for f in filas {
                    q.write_byte(f.equipo)?;
                    q.write_ascii_string(&f.nombre)?;
                    q.write_byte(f.clase)?;
                    q.write_byte(f.estado)?;
                    for v in [f.muertes, f.recibidas, f.asistencias] {
                        q.write_integer(v)?;
                    }
                }
            }
            PaqueteExtra::BattleMarca { char_index, monedas } => {
                q.write_integer(*char_index)?;
                q.write_integer(*monedas)?;
            }
            PaqueteExtra::BattleAdorno { char_index, rgb, bandera } => {
                q.write_integer(*char_index)?;
                for v in rgb.iter().chain([bandera]) {
                    q.write_byte(*v)?;
                }
            }
            PaqueteExtra::ClanMundo(v) => v.escribir(q)?,
            PaqueteExtra::Tienda(t) => t.escribir(q)?,
            PaqueteExtra::Cofre(c) => c.escribir(q)?,
            PaqueteExtra::Aspecto { char_index, aspecto } => {
                q.write_integer(*char_index)?;
                aspecto.escribir(q)?;
            }
            PaqueteExtra::Habilidad { char_index, hechizo, queda_ms, aciertos, defensa, espera_ms, comun_ms } => {
                q.write_integer(*char_index)?;
                q.write_integer(*hechizo)?;
                q.write_long(*queda_ms)?;
                q.write_byte(*aciertos)?;
                q.write_byte(*defensa as u8)?;
                q.write_long(*espera_ms)?;
                q.write_long(*comun_ms)?;
            }
            PaqueteExtra::EsperaHechizos { espera_ms, hechizos } => {
                q.write_long(*espera_ms)?;
                let n = hechizos.len().min(MAX_ESPERA_HECHIZOS);
                q.write_byte(n as u8)?;
                for h in &hechizos[..n] {
                    q.write_integer(*h)?;
                }
            }
            PaqueteExtra::Premium { horas, cara_premium, cara_tienda } => {
                q.write_long(*horas)?;
                q.write_long(*cara_premium)?;
                q.write_long(*cara_tienda)?;
            }
            PaqueteExtra::Beneficios { personajes, boveda, atajos } => {
                for v in [personajes, boveda, atajos] {
                    q.write_byte(*v)?;
                }
            }
            PaqueteExtra::CaraDe { char_index, id } => {
                q.write_integer(*char_index)?;
                q.write_long(*id)?;
            }
            PaqueteExtra::CaraDibujo { id, parte, datos } => {
                q.write_long(*id)?;
                q.write_byte(*parte)?;
                q.write_integer(datos.len() as i16)?;
                q.write_block(datos)?;
            }
            PaqueteExtra::CaraMia { id, puesta, sin_casco } => {
                q.write_long(*id)?;
                q.write_byte(*puesta as u8)?;
                q.write_byte(*sin_casco as u8)?;
            }
            PaqueteExtra::CodigoCuenta { paso, para, correo, confirmado, activo, disponible, aviso } => {
                q.write_block(&[*paso, *para, *confirmado as u8, *activo as u8, *disponible as u8])?;
                q.write_ascii_string(correo)?;
                q.write_ascii_string(aviso)?;
            }
            PaqueteExtra::BattleArena { otros } => q.write_integer(*otros)?,
            PaqueteExtra::Brillo { char_index, brillo } | PaqueteExtra::BrilloColgante { char_index, brillo } => {
                q.write_integer(*char_index)?;
                brillo.escribir(q)?;
            }
            PaqueteExtra::Jinete { char_index, ropa, aspecto } => {
                q.write_integer(*char_index)?;
                q.write_integer(*ropa)?;
                q.write_integer(*aspecto)?;
            }
            PaqueteExtra::ColoresTienda { parcial, colores } => {
                q.write_boolean(*parcial)?;
                let n = colores.len().min(i16::MAX as usize);
                q.write_integer(n as i16)?;
                for c in &colores[..n] {
                    q.write_integer(c.producto)?;
                    q.write_long(c.uno)?;
                    q.write_long(c.todos)?;
                    q.write_byte(c.tiene)?;
                }
            }
            PaqueteExtra::Colores(l) => {
                let n = l.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for (producto, color) in &l[..n] {
                    q.write_integer(*producto)?;
                    q.write_byte(*color)?;
                }
            }
            PaqueteExtra::Conjuro { hechizo, desde, hacia, fx, vueltas, particula } => {
                for n in [hechizo, desde, hacia, fx, vueltas, particula] {
                    q.write_integer(*n)?;
                }
            }
            PaqueteExtra::Compras { abrir, max_objetos, banco, productos, listas } => {
                q.write_boolean(*abrir)?;
                q.write_byte(*max_objetos)?;
                q.write_long(*banco)?;
                q.write_integer(productos.len() as i16)?;
                for (o, p) in productos {
                    q.write_integer(*o)?;
                    q.write_single(*p)?;
                }
                q.write_byte(listas.len() as u8)?;
                for l in listas {
                    q.write_byte(l.len() as u8)?;
                    for (o, c) in l {
                        q.write_integer(*o)?;
                        q.write_integer(*c)?;
                    }
                }
            }
            PaqueteExtra::Grupo { miembros, avisos } => {
                q.write_byte(miembros.len() as u8)?;
                for m in miembros {
                    q.write_ascii_string(&m.nombre)?;
                    q.write_block(&[m.clase, m.nivel, m.vida, m.mana, m.lider as u8 | (m.muerto as u8) << 1 | (m.cobra as u8) << 2])?;
                    q.write_integer(m.mapa)?;
                    q.write_block(&[m.x, m.y])?;
                }
                q.write_byte(avisos.len() as u8)?;
                for a in avisos {
                    q.write_ascii_string(&a.nombre)?;
                    q.write_boolean(a.pide)?;
                    q.write_block(&[a.clase, a.nivel, a.cuantos, a.quedan])?;
                }
            }
            PaqueteExtra::Tutorial(g) => {
                q.write_block(&[g.fase, g.numero, g.total])?;
                for s in [&g.titulo, &g.texto, &g.premio, &g.aviso] {
                    q.write_ascii_string(s)?;
                }
                for v in [g.hecho, g.meta, g.obj, g.mapa] {
                    q.write_integer(v)?;
                }
                q.write_block(&[g.x, g.y, g.criatura as u8])?;
                q.write_integer(g.destino)?;
                let puertas = &g.puertas[..g.puertas.len().min(255)];
                q.write_byte(puertas.len() as u8)?;
                for (x, y) in puertas {
                    q.write_block(&[*x, *y])?;
                }
            }
            PaqueteExtra::CaraFoto { servicio, estado, quedan, dibujos, aviso } => {
                q.write_block(&[*servicio as u8, *estado, *quedan, *dibujos])?;
                q.write_ascii_string(aviso)?;
            }
            PaqueteExtra::ClanBoveda(c) => crate::clan::escribir_boveda(q, c)?,
            PaqueteExtra::ClanRegistro(l) => crate::clan::escribir_registro(q, l)?,
            PaqueteExtra::Voz { puerto, token, alcances } => {
                q.write_integer(*puerto as i16)?;
                q.write_long(*token as i32)?;
                q.write_long((*token >> 32) as i32)?;
                for a in alcances {
                    q.write_byte(*a)?;
                }
            }
            PaqueteExtra::BattleClan {
                abrir,
                propio,
                rango,
                logros,
                miembros,
                pedidos,
                invitaciones,
                pedido,
                desafio,
                tabla,
                precio,
                maximo,
                lados,
                reglas,
            } => {
                q.write_boolean(*abrir)?;
                q.write_ascii_string(propio)?;
                q.write_byte(*rango)?;
                for l in [logros, pedidos, invitaciones, reglas] {
                    escribir_textos(q, l)?;
                }
                q.write_ascii_string(pedido)?;
                let n = miembros.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for m in &miembros[..n] {
                    q.write_ascii_string(&m.nombre)?;
                    q.write_byte(m.clase)?;
                    q.write_byte(m.rango)?;
                    q.write_boolean(m.conectado)?;
                    q.write_long(m.semana)?;
                    q.write_long(m.temporada)?;
                    q.write_integer(m.dias)?;
                }
                q.write_byte(desafio.estado)?;
                q.write_ascii_string(&desafio.rival)?;
                q.write_byte(desafio.por_lado)?;
                q.write_integer(desafio.segundos)?;
                q.write_byte(desafio.anotados[0])?;
                q.write_byte(desafio.anotados[1])?;
                q.write_boolean(desafio.anotado)?;
                let n = tabla.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for f in &tabla[..n] {
                    q.write_ascii_string(&f.nombre)?;
                    q.write_byte(f.miembros)?;
                    q.write_byte(f.conectados)?;
                    q.write_long(f.semana)?;
                    q.write_long(f.temporada)?;
                    q.write_long(f.elo)?;
                    q.write_integer(f.ganados)?;
                    q.write_integer(f.perdidos)?;
                }
                q.write_long(*precio)?;
                q.write_byte(*maximo)?;
                q.write_byte(lados[0])?;
                q.write_byte(lados[1])?;
            }
            PaqueteExtra::BattleBandos {
                abrir,
                propio,
                puede,
                dias,
                puntos,
                semanas,
                miembros,
                aporte,
                hoy,
                tope,
                minimo,
                cambio,
                anterior,
                reglas,
                mejores,
            } => {
                q.write_boolean(*abrir)?;
                q.write_byte(*propio)?;
                for v in puede {
                    q.write_boolean(*v)?;
                }
                q.write_byte(*dias)?;
                for e in 0..2 {
                    q.write_long(puntos[e])?;
                    q.write_byte(semanas[e])?;
                    q.write_integer(miembros[e])?;
                }
                for v in [aporte, hoy, tope, minimo, cambio] {
                    q.write_long(*v)?;
                }
                q.write_ascii_string(anterior)?;
                let n = reglas.len().min(u8::MAX as usize);
                q.write_byte(n as u8)?;
                for l in &reglas[..n] {
                    q.write_ascii_string(l)?;
                }
                for l in mejores {
                    let n = l.len().min(u8::MAX as usize);
                    q.write_byte(n as u8)?;
                    for (nombre, puntos) in &l[..n] {
                        q.write_ascii_string(nombre)?;
                        q.write_long(*puntos)?;
                    }
                }
            }
            PaqueteExtra::BattleInsignia { char_index, aura, bando, clan } => {
                q.write_integer(*char_index)?;
                q.write_byte(*aura)?;
                q.write_byte(*bando)?;
                q.write_ascii_string(clan)?;
            }
            PaqueteExtra::BattleEvento { modo, segundos, minimo, horario } => {
                q.write_byte(*modo)?;
                q.write_integer(*segundos)?;
                q.write_byte(*minimo)?;
                q.write_ascii_string(horario)?;
            }
            PaqueteExtra::BattleObjetivo { zona, dueno, banderas } => {
                for v in zona.iter().chain([dueno]) {
                    q.write_byte(*v)?;
                }
                let banderas = &banderas[..banderas.len().min(u8::MAX as usize)];
                q.write_byte(banderas.len() as u8)?;
                for b in banderas {
                    for v in [b.estado, b.x, b.y] {
                        q.write_byte(v)?;
                    }
                    q.write_ascii_string(&b.quien)?;
                }
            }
            PaqueteExtra::BattleTorneo {
                abrir,
                estado,
                propio,
                segundos,
                inscripcion,
                pozo,
                minimo,
                cupos,
                horario,
                anotados,
                cruces,
            } => {
                q.write_boolean(*abrir)?;
                q.write_byte(*estado)?;
                q.write_byte(*propio)?;
                q.write_integer(*segundos)?;
                q.write_long(*inscripcion)?;
                q.write_long(*pozo)?;
                q.write_byte(*minimo)?;
                q.write_byte(*cupos)?;
                q.write_ascii_string(horario)?;
                let anotados = &anotados[..anotados.len().min(u8::MAX as usize)];
                q.write_byte(anotados.len() as u8)?;
                for n in anotados {
                    q.write_ascii_string(n)?;
                }
                let cruces = &cruces[..cruces.len().min(u8::MAX as usize)];
                q.write_byte(cruces.len() as u8)?;
                for c in cruces {
                    q.write_byte(c.ronda)?;
                    for n in &c.nombres {
                        q.write_ascii_string(n)?;
                    }
                    for p in c.puntos {
                        q.write_byte(p)?;
                    }
                    q.write_boolean(c.jugando)?;
                    q.write_byte(c.gano)?;
                }
            }
            PaqueteExtra::BattleVitrina { abrir, nombre, cambio_nombre, temporada, articulos } => {
                q.write_boolean(*abrir)?;
                q.write_ascii_string(nombre)?;
                q.write_long(*cambio_nombre)?;
                let temporada = &temporada[..temporada.len().min(u8::MAX as usize)];
                q.write_byte(temporada.len() as u8)?;
                for t in temporada {
                    q.write_ascii_string(t)?;
                }
                let articulos = &articulos[..articulos.len().min(u8::MAX as usize)];
                q.write_byte(articulos.len() as u8)?;
                for a in articulos {
                    q.write_byte(a.tipo)?;
                    q.write_ascii_string(&a.nombre)?;
                    q.write_long(a.precio)?;
                    for v in [a.estado].iter().chain(&a.rgb) {
                        q.write_byte(*v)?;
                    }
                }
            }
            PaqueteExtra::BattleRanking { tabla, periodo, clase, temporada, minimo, filas, propia } => {
                q.write_byte(*tabla)?;
                q.write_byte(*periodo)?;
                q.write_byte(*clase)?;
                q.write_integer(*temporada)?;
                q.write_integer(*minimo)?;
                let filas = &filas[..filas.len().min(MAX_FILAS_RANKING)];
                q.write_byte(filas.len() as u8)?;
                for f in filas {
                    escribir_fila(q, f)?;
                }
                q.write_boolean(propia.is_some())?;
                if let Some(f) = propia {
                    escribir_fila(q, f)?;
                }
            }
            PaqueteExtra::CasaSubastas { abrir, reglas, lotes, historial } => {
                q.write_boolean(*abrir)?;
                let n = reglas.duraciones.len().min(MAX_DURACIONES_CASA);
                q.write_byte(n as u8)?;
                for (h, p) in &reglas.duraciones[..n] {
                    q.write_integer(*h as i16)?;
                    q.write_byte(*p)?;
                }
                q.write_long(reglas.comision_minima)?;
                q.write_byte(reglas.comision_venta_pct)?;
                q.write_byte(reglas.aumento_minimo_pct)?;
                q.write_byte(reglas.nivel_minimo)?;
                q.write_byte(reglas.max_por_jugador)?;
                let n = lotes.len().min(MAX_LOTES_CASA);
                q.write_integer(n as i16)?;
                for l in &lotes[..n] {
                    q.write_long(l.id)?;
                    q.write_integer(l.obj)?;
                    q.write_integer(l.grh)?;
                    q.write_ascii_string(&l.nombre)?;
                    q.write_byte(l.tipo)?;
                    q.write_byte(l.nivel)?;
                    q.write_integer(l.cantidad)?;
                    q.write_ascii_string(&l.vendedor)?;
                    q.write_long(l.precio_inicial)?;
                    q.write_long(l.oferta)?;
                    q.write_integer(l.ofertas)?;
                    q.write_long(l.minima)?;
                    q.write_long(l.compra_ya)?;
                    q.write_long(l.restante_s)?;
                    q.write_byte(l.estado)?;
                }
                let n = historial.len().min(MAX_HISTORIAL_CASA);
                q.write_byte(n as u8)?;
                for h in &historial[..n] {
                    q.write_integer(h.obj)?;
                    q.write_integer(h.grh)?;
                    q.write_ascii_string(&h.nombre)?;
                    q.write_integer(h.cantidad)?;
                    q.write_long(h.precio)?;
                    q.write_byte(h.resultado)?;
                    q.write_ascii_string(&h.otro)?;
                    q.write_long(h.hace_s)?;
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
            ID_DISPOSICION_INVENTARIO => PaqueteExtra::DisposicionInventario {
                casillas: r.byte()?,
                equipo: r.boolean()?,
                flag_oro: r.byte()?,
            },
            ID_SONIDO_EXT => PaqueteExtra::SonidoExt { wave: r.integer()? as u16, x: r.byte()?, y: r.byte()? },
            ID_ESTADO_NPC => PaqueteExtra::EstadoNpc {
                char_index: r.integer()?,
                paralizado_ms: r.long()? as u32,
                inmovilizado_ms: r.long()? as u32,
            },
            ID_INTERVALOS => PaqueteExtra::Intervalos {
                golpe: r.integer()?,
                hechizo: r.integer()?,
                flechas: r.integer()?,
                combo: r.integer()?,
                pociones: r.integer()?,
            },
            ID_MODO_BATTLE => PaqueteExtra::ModoBattle,
            ID_BATTLE_BARRA => PaqueteExtra::BattleBarra {
                monedas: r.long()?,
                racha: r.integer()?,
                muertes: r.long()?,
                muertes_recibidas: r.long()?,
            },
            ID_BATTLE_AVISO => PaqueteExtra::BattleAviso {
                asesino: r.string()?,
                victima: r.string()?,
                monedas: r.long()?,
                motivo: r.string()?,
            },
            ID_INSIGNIA_FACCION => {
                PaqueteExtra::InsigniaFaccion { char_index: r.integer()?, ejercito: r.byte()?, nivel: r.byte()? }
            }
            ID_BATTLE_GM => {
                let (tema, titulo) = (r.byte()?, r.string()?);
                let n = r.byte()?;
                let mut filas = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    let c = r.byte()?;
                    filas.push((0..c).map(|_| r.string()).collect::<Result<Vec<_>, _>>()?);
                }
                PaqueteExtra::BattleGm { tema, titulo, filas }
            }
            ID_BATTLE_COLA => {
                let (abrir, estado, modo, segundos) = (r.boolean()?, r.byte()?, r.byte()?, r.integer()?);
                let n = r.byte()?;
                let mut modos = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    modos.push(InfoCola {
                        en_cola: r.byte()?,
                        partidas: r.byte()?,
                        minimo: r.byte()?,
                        elo: r.integer()?,
                        ganadas: r.integer()?,
                        perdidas: r.integer()?,
                    });
                }
                PaqueteExtra::BattleCola { abrir, estado, modo, segundos, modos }
            }
            ID_BATTLE_MARCADOR => {
                let (modo, fase, segundos) = (r.byte()?, r.byte()?, r.integer()?);
                let (puntos, meta) = ([r.integer()?, r.integer()?], r.integer()?);
                let (ronda, propio, ganador) = (r.byte()?, r.byte()?, r.byte()?);
                let n = r.byte()?;
                let mut filas = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    filas.push(FilaMarcador {
                        equipo: r.byte()?,
                        nombre: r.string()?,
                        clase: r.byte()?,
                        estado: r.byte()?,
                        muertes: r.integer()?,
                        recibidas: r.integer()?,
                        asistencias: r.integer()?,
                    });
                }
                PaqueteExtra::BattleMarcador { modo, fase, segundos, puntos, meta, ronda, propio, ganador, filas }
            }
            ID_BATTLE_MARCA => PaqueteExtra::BattleMarca { char_index: r.integer()?, monedas: r.integer()? },
            ID_BATTLE_ADORNO => PaqueteExtra::BattleAdorno {
                char_index: r.integer()?,
                rgb: [r.byte()?, r.byte()?, r.byte()?],
                bandera: r.byte()?,
            },
            ID_BATTLE_BANDOS => {
                let (abrir, propio, puede) = (r.boolean()?, r.byte()?, [r.boolean()?, r.boolean()?]);
                let dias = r.byte()?;
                let (mut puntos, mut semanas, mut miembros) = ([0; 2], [0; 2], [0; 2]);
                for e in 0..2 {
                    (puntos[e], semanas[e], miembros[e]) = (r.long()?, r.byte()?, r.integer()?);
                }
                let (aporte, hoy, tope) = (r.long()?, r.long()?, r.long()?);
                let (minimo, cambio, anterior) = (r.long()?, r.long()?, r.string()?);
                let n = r.byte()?;
                let reglas = (0..n).map(|_| r.string()).collect::<Result<_, _>>()?;
                let mut mejores = [Vec::new(), Vec::new()];
                for l in &mut mejores {
                    for _ in 0..r.byte()? {
                        l.push((r.string()?, r.long()?));
                    }
                }
                PaqueteExtra::BattleBandos {
                    abrir,
                    propio,
                    puede,
                    dias,
                    puntos,
                    semanas,
                    miembros,
                    aporte,
                    hoy,
                    tope,
                    minimo,
                    cambio,
                    anterior,
                    reglas,
                    mejores,
                }
            }
            ID_CLAVE_SERVIDOR => {
                let (mut publica, mut reto) = ([0u8; 32], [0u8; 16]);
                for b in publica.iter_mut().chain(&mut reto) {
                    *b = r.byte()?;
                }
                PaqueteExtra::ClaveServidor { publica, reto }
            }
            ID_MATERIALES_BOVEDA => {
                let mut objetos = Vec::new();
                for _ in 0..r.byte()? {
                    objetos.push((r.integer()?, r.long()?));
                }
                PaqueteExtra::MaterialesBoveda { objetos }
            }
            ID_ZONA => {
                let (id, tipo, aviso_ms, dura_ms) = (r.integer()?, r.byte()?, r.integer()?, r.integer()?);
                let mut baldosas = Vec::new();
                for _ in 0..r.byte()? {
                    baldosas.push((r.byte()?, r.byte()?));
                }
                PaqueteExtra::Zona { id, tipo, aviso_ms, dura_ms, baldosas }
            }
            ID_CLAN_MUNDO => PaqueteExtra::ClanMundo(Box::new(crate::clan::Ventana::leer(r)?)),
            ID_TIENDA => PaqueteExtra::Tienda(Box::new(crate::tienda::Tienda::leer(r)?)),
            ID_COFRE => PaqueteExtra::Cofre(Box::new(crate::cofre::Cofre::leer(r)?)),
            ID_ASPECTO => PaqueteExtra::Aspecto { char_index: r.integer()?, aspecto: crate::tienda::Aspecto::leer(r)? },
            ID_HABILIDAD => PaqueteExtra::Habilidad {
                char_index: r.integer()?,
                hechizo: r.integer()?,
                queda_ms: r.long()?,
                aciertos: r.byte()?,
                defensa: r.byte()? as i8,
                espera_ms: r.long()?,
                comun_ms: r.long()?,
            },
            ID_ESPERA_HECHIZOS => {
                let (espera_ms, n) = (r.long()?, r.byte()?);
                PaqueteExtra::EsperaHechizos { espera_ms, hechizos: (0..n).map(|_| r.integer()).collect::<Result<_, _>>()? }
            }
            ID_PREMIUM => PaqueteExtra::Premium { horas: r.long()?, cara_premium: r.long()?, cara_tienda: r.long()? },
            ID_BENEFICIOS => PaqueteExtra::Beneficios { personajes: r.byte()?, boveda: r.byte()?, atajos: r.byte()? },
            ID_CARA_DE => PaqueteExtra::CaraDe { char_index: r.integer()?, id: r.long()? },
            ID_CARA_DIBUJO => {
                let (id, parte, n) = (r.long()?, r.byte()?, r.integer()?);
                PaqueteExtra::CaraDibujo { id, parte, datos: r.block(n.max(0) as usize)? }
            }
            ID_CARA_MIA => PaqueteExtra::CaraMia { id: r.long()?, puesta: r.byte()? != 0, sin_casco: r.byte()? != 0 },
            ID_CODIGO_CUENTA => {
                let (paso, para) = (r.byte()?, r.byte()?);
                let (confirmado, activo, disponible) = (r.byte()? != 0, r.byte()? != 0, r.byte()? != 0);
                PaqueteExtra::CodigoCuenta { paso, para, correo: r.string()?, confirmado, activo, disponible, aviso: r.string()? }
            }
            ID_BATTLE_ARENA => PaqueteExtra::BattleArena { otros: r.integer()? },
            ID_CONJURO => PaqueteExtra::Conjuro {
                hechizo: r.integer()?,
                desde: r.integer()?,
                hacia: r.integer()?,
                fx: r.integer()?,
                vueltas: r.integer()?,
                particula: r.integer()?,
            },
            ID_BRILLO => PaqueteExtra::Brillo { char_index: r.integer()?, brillo: crate::brillo::Brillo::leer(r)? },
            ID_COLORES_TIENDA => {
                let parcial = r.boolean()?;
                let uno = |r: &mut Reader| Ok(crate::tienda::Colores { producto: r.integer()?, uno: r.long()?, todos: r.long()?, tiene: r.byte()? });
                PaqueteExtra::ColoresTienda { parcial, colores: (0..r.integer()?).map(|_| uno(r)).collect::<QResult<_>>()? }
            }
            ID_COLORES => {
                let n = r.byte()?;
                PaqueteExtra::Colores((0..n).map(|_| Ok((r.integer()?, r.byte()?))).collect::<QResult<_>>()?)
            }
            ID_BRILLO_COLGANTE => PaqueteExtra::BrilloColgante { char_index: r.integer()?, brillo: crate::brillo::Brillo::leer(r)? },
            ID_JINETE => PaqueteExtra::Jinete { char_index: r.integer()?, ropa: r.integer()?, aspecto: r.integer()? },
            ID_COMPRAS => {
                let (abrir, max_objetos, banco) = (r.boolean()?, r.byte()?, r.long()?);
                let mut productos = Vec::new();
                for _ in 0..r.integer()? {
                    productos.push((r.integer()?, r.single()?));
                }
                let mut listas = Vec::new();
                for _ in 0..r.byte()? {
                    let mut l = Vec::new();
                    for _ in 0..r.byte()? {
                        l.push((r.integer()?, r.integer()?));
                    }
                    listas.push(l);
                }
                PaqueteExtra::Compras { abrir, max_objetos, banco, productos, listas }
            }
            ID_GRUPO => {
                let mut miembros = Vec::new();
                for _ in 0..r.byte()? {
                    let nombre = r.string()?;
                    let (clase, nivel, vida, mana, b) = (r.byte()?, r.byte()?, r.byte()?, r.byte()?, r.byte()?);
                    let (lider, muerto, cobra) = (b & 1 != 0, b & 2 != 0, b & 4 != 0);
                    miembros.push(MiembroGrupo { nombre, clase, nivel, vida, mana, lider, muerto, cobra, mapa: r.integer()?, x: r.byte()?, y: r.byte()? });
                }
                let mut avisos = Vec::new();
                for _ in 0..r.byte()? {
                    let (nombre, pide) = (r.string()?, r.boolean()?);
                    avisos.push(AvisoGrupo { nombre, pide, clase: r.byte()?, nivel: r.byte()?, cuantos: r.byte()?, quedan: r.byte()? });
                }
                PaqueteExtra::Grupo { miembros, avisos }
            }
            ID_TUTORIAL => {
                let mut g = GuiaTutorial { fase: r.byte()?, numero: r.byte()?, total: r.byte()?, ..Default::default() };
                for s in [&mut g.titulo, &mut g.texto, &mut g.premio, &mut g.aviso] {
                    *s = r.string()?;
                }
                for v in [&mut g.hecho, &mut g.meta, &mut g.obj, &mut g.mapa] {
                    *v = r.integer()?;
                }
                (g.x, g.y, g.criatura, g.destino) = (r.byte()?, r.byte()?, r.byte()? != 0, r.integer()?);
                for _ in 0..r.byte()? {
                    g.puertas.push((r.byte()?, r.byte()?));
                }
                PaqueteExtra::Tutorial(Box::new(g))
            }
            ID_CARA_FOTO => PaqueteExtra::CaraFoto {
                servicio: r.byte()? != 0,
                estado: r.byte()?,
                quedan: r.byte()?,
                dibujos: r.byte()?,
                aviso: r.string()?,
            },
            ID_CLAN_BOVEDA => PaqueteExtra::ClanBoveda(crate::clan::leer_boveda(r)?),
            ID_CLAN_REGISTRO => PaqueteExtra::ClanRegistro(crate::clan::leer_registro(r)?),
            ID_VOZ => PaqueteExtra::Voz {
                puerto: r.integer()? as u16,
                token: u64::from(r.long()? as u32) | u64::from(r.long()? as u32) << 32,
                alcances: [r.byte()?, r.byte()?, r.byte()?],
            },
            ID_BATTLE_CLAN => {
                let abrir = r.boolean()?;
                let propio = r.string()?;
                let rango = r.byte()?;
                let logros = leer_textos(r)?;
                let pedidos = leer_textos(r)?;
                let invitaciones = leer_textos(r)?;
                let reglas = leer_textos(r)?;
                let pedido = r.string()?;
                let mut miembros = Vec::new();
                for _ in 0..r.byte()? {
                    miembros.push(MiembroClan {
                        nombre: r.string()?,
                        clase: r.byte()?,
                        rango: r.byte()?,
                        conectado: r.boolean()?,
                        semana: r.long()?,
                        temporada: r.long()?,
                        dias: r.integer()?,
                    });
                }
                let desafio = DesafioClan {
                    estado: r.byte()?,
                    rival: r.string()?,
                    por_lado: r.byte()?,
                    segundos: r.integer()?,
                    anotados: [r.byte()?, r.byte()?],
                    anotado: r.boolean()?,
                };
                let mut tabla = Vec::new();
                for _ in 0..r.byte()? {
                    tabla.push(FilaClan {
                        nombre: r.string()?,
                        miembros: r.byte()?,
                        conectados: r.byte()?,
                        semana: r.long()?,
                        temporada: r.long()?,
                        elo: r.long()?,
                        ganados: r.integer()?,
                        perdidos: r.integer()?,
                    });
                }
                PaqueteExtra::BattleClan {
                    abrir,
                    propio,
                    rango,
                    logros,
                    miembros,
                    pedidos,
                    invitaciones,
                    pedido,
                    desafio,
                    tabla,
                    precio: r.long()?,
                    maximo: r.byte()?,
                    lados: [r.byte()?, r.byte()?],
                    reglas,
                }
            }
            ID_BATTLE_INSIGNIA => PaqueteExtra::BattleInsignia {
                char_index: r.integer()?,
                aura: r.byte()?,
                bando: r.byte()?,
                clan: r.string()?,
            },
            ID_BATTLE_TORNEO => {
                let (abrir, estado, propio, segundos) = (r.boolean()?, r.byte()?, r.byte()?, r.integer()?);
                let (inscripcion, pozo, minimo, cupos) = (r.long()?, r.long()?, r.byte()?, r.byte()?);
                let horario = r.string()?;
                let n = r.byte()?;
                let anotados = (0..n).map(|_| r.string()).collect::<Result<_, _>>()?;
                let n = r.byte()?;
                let mut cruces = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    cruces.push(CruceTorneo {
                        ronda: r.byte()?,
                        nombres: [r.string()?, r.string()?],
                        puntos: [r.byte()?, r.byte()?],
                        jugando: r.boolean()?,
                        gano: r.byte()?,
                    });
                }
                PaqueteExtra::BattleTorneo {
                    abrir,
                    estado,
                    propio,
                    segundos,
                    inscripcion,
                    pozo,
                    minimo,
                    cupos,
                    horario,
                    anotados,
                    cruces,
                }
            }
            ID_BATTLE_EVENTO => PaqueteExtra::BattleEvento {
                modo: r.byte()?,
                segundos: r.integer()?,
                minimo: r.byte()?,
                horario: r.string()?,
            },
            ID_BATTLE_OBJETIVO => {
                let zona = [r.byte()?, r.byte()?, r.byte()?, r.byte()?];
                let dueno = r.byte()?;
                let n = r.byte()?;
                let mut banderas = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    banderas.push(EstadoBandera { estado: r.byte()?, x: r.byte()?, y: r.byte()?, quien: r.string()? });
                }
                PaqueteExtra::BattleObjetivo { zona, dueno, banderas }
            }
            ID_BATTLE_VITRINA => {
                let (abrir, nombre, cambio_nombre) = (r.boolean()?, r.string()?, r.long()?);
                let n = r.byte()?;
                let temporada = (0..n).map(|_| r.string()).collect::<Result<Vec<_>, _>>()?;
                let n = r.byte()?;
                let mut articulos = Vec::with_capacity(n as usize);
                for _ in 0..n {
                    articulos.push(Articulo {
                        tipo: r.byte()?,
                        nombre: r.string()?,
                        precio: r.long()?,
                        estado: r.byte()?,
                        rgb: [r.byte()?, r.byte()?, r.byte()?],
                    });
                }
                PaqueteExtra::BattleVitrina { abrir, nombre, cambio_nombre, temporada, articulos }
            }
            ID_BATTLE_RANKING => {
                let (tabla, periodo, clase) = (r.byte()?, r.byte()?, r.byte()?);
                let (temporada, minimo) = (r.integer()?, r.integer()?);
                let n = r.byte()? as usize;
                let mut filas = Vec::with_capacity(n.min(MAX_FILAS_RANKING));
                for _ in 0..n {
                    filas.push(leer_fila(r)?);
                }
                let propia = if r.boolean()? { Some(leer_fila(r)?) } else { None };
                PaqueteExtra::BattleRanking { tabla, periodo, clase, temporada, minimo, filas, propia }
            }
            ID_CASA_SUBASTAS => {
                let abrir = r.boolean()?;
                let n = r.byte()? as usize;
                let mut duraciones = Vec::with_capacity(n.min(MAX_DURACIONES_CASA));
                for _ in 0..n {
                    duraciones.push((r.integer()? as u16, r.byte()?));
                }
                let reglas = ReglasCasa {
                    duraciones,
                    comision_minima: r.long()?,
                    comision_venta_pct: r.byte()?,
                    aumento_minimo_pct: r.byte()?,
                    nivel_minimo: r.byte()?,
                    max_por_jugador: r.byte()?,
                };
                let n = r.integer()?.max(0) as usize;
                let mut lotes = Vec::with_capacity(n.min(MAX_LOTES_CASA));
                for _ in 0..n {
                    lotes.push(LoteSubasta {
                        id: r.long()?,
                        obj: r.integer()?,
                        grh: r.integer()?,
                        nombre: r.string()?,
                        tipo: r.byte()?,
                        nivel: r.byte()?,
                        cantidad: r.integer()?,
                        vendedor: r.string()?,
                        precio_inicial: r.long()?,
                        oferta: r.long()?,
                        ofertas: r.integer()?,
                        minima: r.long()?,
                        compra_ya: r.long()?,
                        restante_s: r.long()?,
                        estado: r.byte()?,
                    });
                }
                let n = r.byte()? as usize;
                let mut historial = Vec::with_capacity(n.min(MAX_HISTORIAL_CASA));
                for _ in 0..n {
                    historial.push(LoteTerminado {
                        obj: r.integer()?,
                        grh: r.integer()?,
                        nombre: r.string()?,
                        cantidad: r.integer()?,
                        precio: r.long()?,
                        resultado: r.byte()?,
                        otro: r.string()?,
                        hace_s: r.long()?,
                    });
                }
                PaqueteExtra::CasaSubastas { abrir, reglas, lotes, historial }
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
    /// D-438: "Viajar ya" en la ventana del pirata del puerto: paga el pasaje de la casilla
    /// `slot` (1..) del vendedor y viaja en el momento, sin que el pasaje pase por el
    /// inventario. Desde la versión [`PaqueteExtraCliente::VERSION_VIAJAR_DIRECTO`] del saludo.
    /// Formato: slot (byte).
    ViajarDirecto { slot: u8 },
    /// D-549: otro paquete adentro de un sobre cifrado ([`crate::sellado`]), para los que llevan una
    /// contraseña. Vale sin personaje en juego. Formato: largo (integer) y bytes.
    Sellado { sobre: Vec<u8> },
}

impl PaqueteExtraCliente {
    pub fn id(&self) -> u8 {
        match self {
            PaqueteExtraCliente::Comando { .. } => ID_CLI_COMANDO,
            PaqueteExtraCliente::CorreoEnviar { .. } => ID_CLI_CORREO_ENVIAR,
            PaqueteExtraCliente::CorreoAccion { .. } => ID_CLI_CORREO_ACCION,
            PaqueteExtraCliente::FamiliarInicial { .. } => ID_CLI_FAMILIAR_INICIAL,
            PaqueteExtraCliente::MoverObjeto { .. } => ID_CLI_MOVER_OBJETO,
            PaqueteExtraCliente::ViajarDirecto { .. } => ID_CLI_VIAJAR_DIRECTO,
            PaqueteExtraCliente::Sellado { .. } => ID_CLI_SELLADO,
        }
    }

    /// Versión del saludo desde la que el cliente manda [`PaqueteExtraCliente::MoverObjeto`].
    pub const VERSION_MOVER_OBJETO: u8 = 10;

    /// Versión del saludo desde la que el cliente manda [`PaqueteExtraCliente::ViajarDirecto`].
    pub const VERSION_VIAJAR_DIRECTO: u8 = 11;

    /// Versión del saludo desde la que el cliente manda [`PaqueteExtraCliente::FamiliarInicial`].
    pub const VERSION_FAMILIAR_INICIAL: u8 = 7;

    /// Versión del saludo desde la que el cliente nuevo los manda.
    pub const VERSION_MINIMA: u8 = 3;

    /// ¿`id` es de un paquete extra del cliente?
    pub fn es_extra(id: u8) -> bool {
        matches!(
            id,
            ID_CLI_COMANDO | ID_CLI_CORREO_ENVIAR | ID_CLI_CORREO_ACCION | ID_CLI_FAMILIAR_INICIAL | ID_CLI_MOVER_OBJETO | ID_CLI_VIAJAR_DIRECTO | ID_CLI_SELLADO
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
            PaqueteExtraCliente::ViajarDirecto { slot } => q.write_byte(*slot)?,
            PaqueteExtraCliente::Sellado { sobre } => {
                let n = sobre.len().min(crate::sellado::MAX_SOBRE);
                q.write_integer(n as i16)?;
                q.write_block(&sobre[..n])?;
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
            ID_CLI_VIAJAR_DIRECTO => PaqueteExtraCliente::ViajarDirecto { slot: r.byte()? },
            ID_CLI_SELLADO => {
                let n = r.integer()?;
                if !(0..=crate::sellado::MAX_SOBRE as i16).contains(&n) {
                    return Ok(None);
                }
                PaqueteExtraCliente::Sellado { sobre: (0..n).map(|_| r.byte()).collect::<QResult<_>>()? }
            }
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
            PaqueteExtraCliente::ViajarDirecto { slot: 1 },
            PaqueteExtraCliente::ViajarDirecto { slot: 25 },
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
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= PaqueteExtraCliente::VERSION_VIAJAR_DIRECTO) };
    }

    #[test]
    fn disposicion_inventario_ida_y_vuelta() {
        let ps = [
            PaqueteExtra::DisposicionInventario { casillas: 36, equipo: true, flag_oro: 44 },
            PaqueteExtra::DisposicionInventario { casillas: 25, equipo: false, flag_oro: 26 },
            PaqueteExtra::DisposicionInventario { casillas: 25, equipo: true, flag_oro: 26 },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_DISPOSICION_INVENTARIO);
            assert_eq!(b.len(), 4);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), VERSION_INVENTARIO_NUEVO);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
            match crate::decode_server(&b) {
                crate::DecodedServer::Extra(q, n) => assert_eq!((q, n), (p, b.len())),
                otro => panic!("{otro:?}"),
            }
        }
        // Ningún otro paquete extra del servidor usa el 253.
        assert_eq!(PaqueteExtra::FamiliaresPropios { seleccionado: 0, familiares: vec![] }.id(), ID_FAMILIARES_PROPIOS);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_INVENTARIO_NUEVO) };
    }
    #[test]
    fn casa_subastas_ida_y_vuelta() {
        let reglas = ReglasCasa {
            duraciones: vec![(6, 1), (12, 2), (24, 3), (48, 5)],
            comision_minima: 10,
            comision_venta_pct: 5,
            aumento_minimo_pct: 5,
            nivel_minimo: 10,
            max_por_jugador: 10,
        };
        let lote = LoteSubasta {
            id: 70_000,
            obj: 2,
            grh: 504,
            nombre: "Espada Larga".into(),
            tipo: 2,
            nivel: 12,
            cantidad: 1,
            vendedor: "Ana María".into(),
            precio_inicial: 1000,
            oferta: 1500,
            ofertas: 3,
            minima: 1575,
            compra_ya: 5000,
            restante_s: 86_000,
            estado: estado_lote::SUPERADO,
        };
        let term = LoteTerminado {
            obj: 38,
            grh: 542,
            nombre: "Poción Roja".into(),
            cantidad: 100,
            precio: 2500,
            resultado: resultado_lote::VENDIDA,
            otro: "Pepe".into(),
            hace_s: 3600,
        };
        let ps = [
            PaqueteExtra::CasaSubastas { abrir: true, reglas: reglas.clone(), lotes: vec![lote.clone(), LoteSubasta::default()], historial: vec![term] },
            PaqueteExtra::CasaSubastas { abrir: false, reglas: ReglasCasa::default(), lotes: vec![], historial: vec![] },
        ];
        for p in ps {
            let b = p.bytes();
            assert_eq!(b[0], ID_CASA_SUBASTAS);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), VERSION_CASA_SUBASTAS);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
            match crate::decode_server(&b) {
                crate::DecodedServer::Extra(q, n) => assert_eq!((q, n), (p, b.len())),
                otro => panic!("{otro:?}"),
            }
        }
        // Más lotes que el máximo: se mandan los primeros.
        let muchos = PaqueteExtra::CasaSubastas { abrir: false, reglas, lotes: vec![lote; MAX_LOTES_CASA + 5], historial: vec![] };
        match PaqueteExtra::decode(&mut Reader::new(&muchos.bytes())).unwrap() {
            Some(PaqueteExtra::CasaSubastas { lotes, .. }) => assert_eq!(lotes.len(), MAX_LOTES_CASA),
            otro => panic!("{otro:?}"),
        }
        // No choca con ningún otro paquete extra.
        assert!(![ID_POSICIONES_PARTY, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS, ID_FAMILIAR, ID_FAMILIAR_TIPOS, ID_VELOCIDAD_STAFF, ID_FAMILIARES_PROPIOS, ID_DISPOSICION_INVENTARIO, ID_CORREO_BANDEJA, ID_CORREO_AVISO].contains(&ID_CASA_SUBASTAS));
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_CASA_SUBASTAS) };
    }

    #[test]
    fn sonido_ext_ida_y_vuelta() {
        for p in [
            PaqueteExtra::SonidoExt { wave: 400, x: 50, y: 61 },
            PaqueteExtra::SonidoExt { wave: 32767, x: 0, y: 0 },
            PaqueteExtra::SonidoExt { wave: 1, x: 100, y: 100 },
        ] {
            let b = p.bytes();
            assert_eq!(b[0], ID_SONIDO_EXT);
            assert_eq!(b.len(), 5);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), VERSION_SONIDO_EXT);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
            match crate::decode_server(&b) {
                crate::DecodedServer::Extra(q, n) => assert_eq!((q, n), (p, b.len())),
                otro => panic!("{otro:?}"),
            }
        }
        // No choca con ningún otro paquete extra del servidor ni con los del cliente.
        assert!(![ID_POSICIONES_PARTY, ID_CORREO_BANDEJA, ID_CORREO_AVISO, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS, ID_FAMILIAR, ID_FAMILIAR_TIPOS, ID_VELOCIDAD_STAFF, ID_FAMILIARES_PROPIOS, ID_DISPOSICION_INVENTARIO, ID_CASA_SUBASTAS].contains(&ID_SONIDO_EXT));
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_SONIDO_EXT) };
    }

    #[test]
    fn estado_npc_ida_y_vuelta() {
        for p in [
            PaqueteExtra::EstadoNpc { char_index: 12, paralizado_ms: 3200, inmovilizado_ms: 0 },
            PaqueteExtra::EstadoNpc { char_index: 10000, paralizado_ms: 0, inmovilizado_ms: 190_380 },
            PaqueteExtra::EstadoNpc { char_index: 1, paralizado_ms: 0, inmovilizado_ms: 0 },
        ] {
            let b = p.bytes();
            assert_eq!(b[0], ID_ESTADO_NPC);
            assert_eq!(b.len(), 11);
            assert!(PaqueteExtra::es_extra(b[0]));
            assert!(b[0] >= crate::server::SERVER_PACKET_COUNT && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
            assert_eq!(p.version_minima(), VERSION_ESTADO_NPC);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
            match crate::decode_server(&b) {
                crate::DecodedServer::Extra(q, n) => assert_eq!((q, n), (p, b.len())),
                otro => panic!("{otro:?}"),
            }
        }
        // No choca con ningún otro paquete extra del servidor.
        assert!(![ID_POSICIONES_PARTY, ID_CORREO_BANDEJA, ID_CORREO_AVISO, ID_RECETAS_OFICIO, ID_LISTA_AMIGOS, ID_ORO_BANCO, ID_PREGUNTA_SERVIDOR, ID_QUESTS, ID_FAMILIAR, ID_FAMILIAR_TIPOS, ID_VELOCIDAD_STAFF, ID_FAMILIARES_PROPIOS, ID_DISPOSICION_INVENTARIO, ID_CASA_SUBASTAS, ID_SONIDO_EXT].contains(&ID_ESTADO_NPC));
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_ESTADO_NPC) };
    }

    #[test]
    fn intervalos_ida_y_vuelta() {
        let p = PaqueteExtra::Intervalos { golpe: 1366, hechizo: 1268, flechas: 1300, combo: 400, pociones: 250 };
        let b = p.bytes();
        assert_eq!((b[0], b.len()), (ID_INTERVALOS, 11));
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        assert_eq!(p.version_minima(), VERSION_INTERVALOS);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_INTERVALOS) };
    }

    /// D-549.
    #[test]
    fn entrada_cifrada_ida_y_vuelta() {
        let p = PaqueteExtra::ClaveServidor { publica: std::array::from_fn(|i| i as u8), reto: [9; 16] };
        let b = p.bytes();
        assert_eq!((b.len(), b[0], p.version_minima()), (49, ID_CLAVE_SERVIDOR, VERSION_CLAVE_SERVIDOR));
        assert!(b[0] >= crate::server::SERVER_PACKET_COUNT);
        assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p));
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..48])).is_err());
        let c = PaqueteExtraCliente::Sellado { sobre: vec![1, 2, 3] };
        let b = c.bytes();
        assert_eq!(b, [ID_CLI_SELLADO, 3, 0, 1, 2, 3]);
        assert!(PaqueteExtraCliente::es_extra(b[0]) && b[0] != crate::ID_HOLA_CLIENTE_NUEVO);
        assert_eq!(PaqueteExtraCliente::decode(&mut Reader::new(&b)).unwrap(), Some(c));
        assert!(PaqueteExtraCliente::decode(&mut Reader::new(&b[..5])).is_err());
        // Un largo imposible no espera datos para siempre.
        assert_eq!(PaqueteExtraCliente::decode(&mut Reader::new(&[ID_CLI_SELLADO, 255, 255])).unwrap(), None);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_CLAVE_SERVIDOR) };
    }

    #[test]
    fn battle_ida_y_vuelta() {
        for p in [
            PaqueteExtra::ModoBattle,
            PaqueteExtra::BattleBarra { monedas: 12_345, racha: 7, muertes: 40, muertes_recibidas: 21 },
            PaqueteExtra::BattleAviso {
                asesino: "Ana".into(),
                victima: "Beto".into(),
                monedas: 24,
                motivo: "cortó una racha de 6".into(),
            },
        ] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert_eq!(p.version_minima(), VERSION_BATTLE);
            if b.len() > 1 {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            }
            // El cliente viejo no lo conoce.
            assert_eq!(crate::ServerPacket::decode(&mut Reader::new(&b)).unwrap(), None);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE) };
        // Cada paquete extra del servidor tiene un ID distinto y `es_extra` los conoce a todos.
        assert_eq!((0..=u8::MAX).filter(|i| PaqueteExtra::es_extra(*i)).count(), 63);
    }

    #[test]
    fn tienda_ida_y_vuelta() {
        use crate::tienda::{Aspecto, Colores, Compra, Mio, Producto, Tienda};
        let t = Tienda {
            abrir: true,
            comprados: 700,
            regalo: 50,
            productos: vec![Producto {
                id: 3,
                tipo: crate::tienda::tipo::CONJUNTO,
                nombre: "Conjunto del Alba".into(),
                descripcion: "Las cuatro piezas".into(),
                precio: 720,
                antes: 900,
                icono: 32_740,
                destacado: true,
                dias: 12,
                aspecto: Aspecto { cuerpo: 560, arma: 70, escudo: 40, casco: 60 },
                clase: 1,
                sobre: vec!["Espada de Lazurt".into(), "Espada de Lazurt +1".into()],
                incluye: vec![1, 2],
                estado: crate::tienda::estado::NO,
                motivo: "Te faltan créditos".into(),
            }],
            mios: vec![Mio { producto: 1, puesto: true }],
            compras: vec![Compra { id: 9, fecha: "27/12 10:00".into(), nombre: "Placas".into(), personaje: "Ana".into(), precio: 500, devuelta: false, horas: 23 }],
        };
        for p in [
            PaqueteExtra::Tienda(Box::new(t.clone())),
            PaqueteExtra::Tienda(Box::default()),
            PaqueteExtra::Aspecto { char_index: 512, aspecto: Aspecto { cuerpo: 1, arma: 2, escudo: 3, casco: 4 } },
            PaqueteExtra::Brillo { char_index: 513, brillo: crate::brillo::Brillo::desde_texto("4,20133,FF3300") },
            PaqueteExtra::BrilloColgante { char_index: 514, brillo: crate::brillo::Brillo::desde_texto("3,20152,FF4646") },
            PaqueteExtra::Jinete { char_index: 515, ropa: 169, aspecto: 1005 + 4000 * 3 },
            PaqueteExtra::Colores(vec![(12, 3), (218, 7)]),
            PaqueteExtra::Colores(Vec::new()),
            PaqueteExtra::Conjuro { hechizo: 101, desde: 7, hacia: 10_001, fx: 0, vueltas: 1, particula: 91 },
            PaqueteExtra::Beneficios { personajes: 11, boveda: 80, atajos: 3 },
            PaqueteExtra::Premium { horas: 720, cara_premium: 250, cara_tienda: 400 },
            PaqueteExtra::Habilidad { char_index: 700, hechizo: 167, queda_ms: 6000, aciertos: 3, defensa: -20, espera_ms: 60_000, comun_ms: 10_000 },
            PaqueteExtra::EsperaHechizos { espera_ms: 5000, hechizos: vec![15, 23, 78] },
            PaqueteExtra::ColoresTienda { parcial: true, colores: vec![Colores { producto: 700, uno: 100, todos: 300, tiene: 0x82 }, Colores::default()] },
            PaqueteExtra::CaraDe { char_index: -2, id: 70_000 },
            PaqueteExtra::CaraDibujo { id: 3, parte: 1, datos: crate::cara::de_prueba(true).retrato.unwrap().bytes() },
            PaqueteExtra::CaraMia { id: 3, puesta: true, sin_casco: false },
            PaqueteExtra::CaraFoto { servicio: true, estado: 2, quedan: 1, dibujos: 1, aviso: "Año".into() },
        ] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            let cara = matches!(p, PaqueteExtra::CaraDe { .. } | PaqueteExtra::CaraDibujo { .. } | PaqueteExtra::CaraMia { .. });
            let foto = matches!(p, PaqueteExtra::CaraFoto { .. });
            let brillo = matches!(p, PaqueteExtra::Brillo { .. });
            let colgante = matches!(p, PaqueteExtra::BrilloColgante { .. });
            let beneficios = matches!(p, PaqueteExtra::Beneficios { .. });
            let conjuro = matches!(p, PaqueteExtra::Conjuro { .. });
            let colores = matches!(p, PaqueteExtra::Colores(_));
            let premium = matches!(p, PaqueteExtra::Premium { .. } | PaqueteExtra::Habilidad { .. });
            let espera = matches!(p, PaqueteExtra::EsperaHechizos { .. });
            let a_la_venta = matches!(p, PaqueteExtra::ColoresTienda { .. });
            let jinete = matches!(p, PaqueteExtra::Jinete { .. });
            assert_eq!(p.version_minima(), if jinete { VERSION_JINETE } else if a_la_venta { VERSION_COLORES_TIENDA } else if espera { VERSION_ESPERA_HECHIZOS } else if premium { VERSION_PREMIUM } else if colores { VERSION_COLORES } else if colgante { VERSION_BRILLO_COLGANTE } else if conjuro { VERSION_CONJURO } else if brillo { VERSION_BRILLO } else if beneficios { VERSION_BENEFICIOS } else if foto { VERSION_FOTO } else if cara { VERSION_CARA } else { VERSION_TIENDA });
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        }
        assert_eq!((t.saldo(), t.producto(3).map(|p| p.precio), t.producto(4)), (750, Some(720), None));
        assert_eq!(crate::tienda::cabezas(4, 2), 470..=481);
        // C-277: las de cada clase no pisan las de siempre ni las de otra raza.
        let mut vistas: Vec<i16> = (1..=6).flat_map(|r| (1..=2).flat_map(move |g| crate::tienda::cabezas(r, g))).collect();
        for (r, g) in (1..=6).flat_map(|r| [(r, 1), (r, 2)]) {
            let mut propias: Vec<i16> = (1..=18).filter_map(|c| crate::tienda::cabeza_de_clase(r, g, c)).collect();
            assert_eq!((propias.len(), propias[10], propias[15]), (18, propias[15], propias[10]));
            propias.sort_unstable();
            propias.dedup();
            assert_eq!(propias.len(), 13);
            vistas.extend(propias);
        }
        let n = vistas.len();
        vistas.sort_unstable();
        vistas.dedup();
        assert_eq!((vistas.len(), vistas.contains(&500)), (n, false));
        assert_eq!(crate::tienda::cabeza_de_clase(1, 1, 19), None);
        // D-626: las de siempre, las de Premium y las de la tienda (mago, asesino y nigromante), la de su clase adelante.
        let v = crate::tienda::cabezas_para(6, 2, 2);
        assert_eq!((v.len(), &v[..5], &v[14..]), (17, &[570, 571, 572, 573, 581][..], &[582, 584, 592][..]));
        assert_eq!(v.iter().map(|&c| crate::tienda::nivel_de_cara(c) as usize).sum::<usize>(), 4 + 2 * 10 + 3 * 3);
        for c in 1..=18 {
            let k = crate::tienda::cabeza_de_clase(3, 1, c).unwrap();
            assert_eq!(crate::tienda::clase_de_cabeza(k), Some(if (11..=16).contains(&c) { 11 } else { c }));
        }
        assert_eq!(crate::tienda::clase_de_cabeza(570), None);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_TIENDA) };
    }

    #[test]
    fn codigo_cuenta_ida_y_vuelta() {
        let p = PaqueteExtra::CodigoCuenta { paso: 2, para: 1, correo: "a***@e***.com".into(), confirmado: false, activo: true, disponible: true, aviso: "Año".into() };
        let b = p.bytes();
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        assert_eq!((b[0], p.version_minima()), (ID_CODIGO_CUENTA, VERSION_CODIGO_CUENTA));
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_CODIGO_CUENTA) };
    }

    #[test]
    fn battle_arena_ida_y_vuelta() {
        for otros in [-1, 0, 7] {
            let p = PaqueteExtra::BattleArena { otros };
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!((b[0], p.version_minima()), (ID_BATTLE_ARENA, VERSION_BATTLE_ARENA));
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_ARENA) };
        let uno = MiembroGrupo { nombre: "Ana María".into(), clase: 1, nivel: 50, vida: 80, mana: 255, lider: true, muerto: false, cobra: true, mapa: 34, x: 50, y: 200 };
        let dos = MiembroGrupo { nombre: "Juan".into(), muerto: true, lider: false, ..uno.clone() };
        let aviso = AvisoGrupo { nombre: "Pepe".into(), pide: true, clase: 2, nivel: 9, cuantos: 3, quedan: 60 };
        for p in [PaqueteExtra::Grupo { miembros: vec![uno, dos], avisos: vec![aviso] }, PaqueteExtra::Grupo { miembros: vec![], avisos: vec![] }] {
            let b = p.bytes();
            assert_eq!((b[0], p.version_minima()), (ID_GRUPO, VERSION_GRUPO));
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
            assert_eq!(r.consumed(), b.len());
        }
        let p = PaqueteExtra::Compras {
            abrir: true,
            max_objetos: 12,
            banco: 1_234_567,
            productos: vec![(38, 12.5), (39, 900.0)],
            listas: vec![vec![(38, 200), (39, 10_000)], vec![]],
        };
        let b = p.bytes();
        assert_eq!((b[0], p.version_minima()), (ID_COMPRAS, VERSION_COMPRAS));
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
    }

    #[test]
    fn tutorial_ida_y_vuelta() {
        let g = GuiaTutorial {
            fase: fase_tutorial::PASO,
            numero: 4,
            total: 7,
            titulo: "Entrá".into(),
            texto: "Seguí la huella".into(),
            premio: "2.000 de experiencia".into(),
            aviso: "¡Bien!".into(),
            hecho: 1,
            meta: 5,
            obj: 38,
            mapa: 34,
            x: 55,
            y: 78,
            criatura: true,
            destino: 37,
            puertas: vec![(1, 2), (100, 99)],
        };
        let p = PaqueteExtra::Tutorial(Box::new(g));
        let b = p.bytes();
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        assert_eq!((b[0], p.version_minima()), (ID_TUTORIAL, VERSION_TUTORIAL));
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_TUTORIAL) };
    }

    #[test]
    fn insignia_faccion_ida_y_vuelta() {
        let p = PaqueteExtra::InsigniaFaccion { char_index: 512, ejercito: 3, nivel: 2 };
        let b = p.bytes();
        assert_eq!((b[0], b.len()), (ID_INSIGNIA_FACCION, 5));
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        let mut r = Reader::new(&b);
        assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
        assert_eq!(r.consumed(), b.len());
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        assert_eq!(p.version_minima(), VERSION_INSIGNIA_FACCION);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_INSIGNIA_FACCION) };
    }

    #[test]
    fn panel_de_gm_ida_y_vuelta() {
        for filas in [vec![], vec![vec!["Monedas".to_string(), "1.250".into()], vec![], vec!["Ñandú".into()]]] {
            let p = PaqueteExtra::BattleGm { tema: 1, titulo: "Últimas denuncias".into(), filas };
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_GM);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(p.version_minima(), VERSION_BATTLE_GM);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_GM) };
    }

    #[test]
    fn cola_y_marcador_ida_y_vuelta() {
        let m = InfoCola { en_cola: 3, partidas: 1, minimo: 2, elo: 1487, ganadas: 12, perdidas: 9 };
        let cola = PaqueteExtra::BattleCola { abrir: true, estado: 1, modo: 0, segundos: 75, modos: vec![m, InfoCola::default()] };
        let fila = |equipo, nombre: &str| FilaMarcador {
            equipo,
            nombre: nombre.into(),
            clase: 3,
            estado: 1,
            muertes: 12,
            recibidas: 7,
            asistencias: 20,
        };
        let marcador = PaqueteExtra::BattleMarcador {
            modo: 2,
            fase: 1,
            segundos: 420,
            puntos: [31, 28],
            meta: 50,
            ronda: 0,
            propio: 1,
            ganador: 255,
            filas: vec![fila(0, "Ana"), fila(1, "Beto Ñandú")],
        };
        let vacio = PaqueteExtra::BattleMarcador {
            modo: 0,
            fase: 0,
            segundos: 0,
            puntos: [0, 0],
            meta: 0,
            ronda: 0,
            propio: 0,
            ganador: 255,
            filas: vec![],
        };
        for (p, id) in [(cola, ID_BATTLE_COLA), (marcador, ID_BATTLE_MARCADOR), (vacio, ID_BATTLE_MARCADOR)] {
            let b = p.bytes();
            assert_eq!(b[0], id);
            assert!(PaqueteExtra::es_extra(id) && id >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_PARTIDAS);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_PARTIDAS) };
    }

    #[test]
    fn adornos_ida_y_vuelta() {
        let a = |tipo, nombre: &str, precio, estado, rgb| Articulo { tipo, nombre: nombre.into(), precio, estado, rgb };
        let vitrina = PaqueteExtra::BattleVitrina {
            abrir: true,
            nombre: "Ana".into(),
            cambio_nombre: 3000,
            temporada: vec!["Temporada 2".into(), String::new()],
            articulos: vec![a(0, "Campeón 1v1 T1", 0, 2, [0; 3]), a(1, "Coral", 1500, 0, [255, 140, 120])],
        };
        let vacia = PaqueteExtra::BattleVitrina {
            abrir: false,
            nombre: String::new(),
            cambio_nombre: 0,
            temporada: vec![],
            articulos: vec![],
        };
        let adorno = PaqueteExtra::BattleAdorno { char_index: 513, rgb: [255, 205, 60], bandera: 2 };
        for (p, id) in [(vitrina, ID_BATTLE_VITRINA), (vacia, ID_BATTLE_VITRINA), (adorno, ID_BATTLE_ADORNO)] {
            let b = p.bytes();
            assert_eq!(b[0], id);
            assert!(PaqueteExtra::es_extra(id) && id >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_ADORNOS);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_ADORNOS) };
    }

    #[test]
    fn voz_ida_y_vuelta() {
        for p in [
            PaqueteExtra::Voz { puerto: 57_666, token: 0xFEDC_BA98_8765_4321, alcances: [3, 8, 12] },
            PaqueteExtra::Voz { puerto: 0, token: 0, alcances: [0; 3] },
        ] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_VOZ);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_VOZ) };
    }

    #[test]
    fn materiales_boveda_ida_y_vuelta() {
        for objetos in [vec![], vec![(386, 125), (58, 400_000)]] {
            let p = PaqueteExtra::MaterialesBoveda { objetos };
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_MATERIALES_BOVEDA);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_MATERIALES_BOVEDA) };
    }

    #[test]
    fn zona_ida_y_vuelta() {
        for p in [
            PaqueteExtra::Zona { id: 7, tipo: 1, aviso_ms: 1800, dura_ms: 6000, baldosas: vec![(50, 40), (51, 40), (100, 1)] },
            PaqueteExtra::Zona { id: 7, tipo: 1, aviso_ms: 0, dura_ms: 0, baldosas: vec![] },
        ] {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_ZONA);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_ZONA) };
    }

    #[test]
    fn clan_ida_y_vuelta() {
        use crate::battle::{estado_desafio, rango_clan};
        let m = |nombre: &str, rango, conectado, semana| MiembroClan {
            nombre: nombre.into(),
            clase: 2,
            rango,
            conectado,
            semana,
            temporada: 70_000,
            dias: 3,
        };
        let f = |nombre: &str, elo| FilaClan {
            nombre: nombre.into(),
            miembros: 15,
            conectados: 4,
            semana: 300,
            temporada: 80_000,
            elo,
            ganados: 12,
            perdidos: 300,
        };
        let lleno = PaqueteExtra::BattleClan {
            abrir: true,
            propio: "Los Halcones".into(),
            rango: rango_clan::LIDER,
            logros: vec!["Mejor clan T1".into()],
            miembros: vec![m("Ana María", rango_clan::LIDER, true, 45), m("Beto", rango_clan::MIEMBRO, false, 0)],
            pedidos: vec!["Carla".into()],
            invitaciones: vec!["Otro".into(), "Más".into()],
            pedido: "Aquel".into(),
            desafio: DesafioClan {
                estado: estado_desafio::ANOTANDO,
                rival: "Lobos".into(),
                por_lado: 3,
                segundos: 299,
                anotados: [2, 1],
                anotado: true,
            },
            tabla: vec![f("Los Halcones", 1612), f("Lobos", 1500)],
            precio: 1500,
            maximo: 15,
            lados: [2, 8],
            reglas: vec!["Una".into()],
        };
        let vacio = PaqueteExtra::BattleClan {
            abrir: false,
            propio: String::new(),
            rango: rango_clan::NINGUNO,
            logros: vec![],
            miembros: vec![],
            pedidos: vec![],
            invitaciones: vec![],
            pedido: String::new(),
            desafio: DesafioClan::default(),
            tabla: vec![],
            precio: 0,
            maximo: 0,
            lados: [0; 2],
            reglas: vec![],
        };
        for p in [lleno, vacio] {
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_CLAN);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_CLAN);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_CLAN) };
    }

    #[test]
    fn clan_del_mundo_ida_y_vuelta() {
        use crate::clan::*;
        let v = Ventana {
            abrir: true,
            cerca: true,
            nombre: "Los Halcones".into(),
            alineacion: "Neutro".into(),
            rol: rol::OFICIAL,
            oro: 12_345_678,
            cupo: 30,
            lugares: 40,
            espera: 2,
            objetos_hoy: 3,
            oro_hoy: 100_000,
            permisos: PERMISOS_INICIALES,
            miembros: vec![Miembro { nombre: "ANA".into(), rol: rol::LIDER, clase: 1, nivel: 50, conectado: true, dias: 0 }],
            solicitudes: vec!["Beto".into()],
            noticias: "Reunión a las 22".into(),
            mejoras: vec![Escalon { que: mejora::BOVEDA, valor: 60, oro: 25_000_000 }],
            sede: true,
            en_sede: false,
            clanes: vec![OtroClan { nombre: "Lobos".into(), alineacion: "Real".into(), miembros: 7, cupo: 20, relacion: 1 }],
            requisitos: vec![Requisito { texto: "Ser nivel 25".into(), grh: 0, cumple: true }],
        };
        assert_eq!(v.mio(), PERMISOS_INICIALES[2]);
        assert_eq!(Ventana::default().mio(), Permiso::default());
        let todos = [
            PaqueteExtra::ClanMundo(Box::new(v)),
            PaqueteExtra::ClanMundo(Box::default()),
            PaqueteExtra::ClanBoveda(vec![EnBoveda { lugar: 80, obj: 406, cantidad: 10_000, grh: 70_000, nombre: "Gema Lunar".into() }]),
            PaqueteExtra::ClanRegistro(vec![Renglon { hace_min: 90, que: movimiento::RETIRO, quien: "ANA".into(), detalle: "Gema Lunar".into(), cantidad: 1 }]),
        ];
        for p in todos {
            let b = p.bytes();
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_CLAN_MUNDO);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_CLAN_MUNDO) };
    }

    #[test]
    fn bandos_ida_y_vuelta() {
        let lleno = PaqueteExtra::BattleBandos {
            abrir: true,
            propio: 2,
            puede: [true, false],
            dias: 3,
            puntos: [320, 70_000],
            semanas: [3, 2],
            miembros: [14, 300],
            aporte: 45,
            hoy: 12,
            tope: 60,
            minimo: 20,
            cambio: 1000,
            anterior: "La semana pasada ganó el Alba.".into(),
            reglas: vec!["Una".into(), "Más".into()],
            mejores: [vec![("Ana María".into(), 45), ("Beto".into(), 3)], vec![]],
        };
        let vacio = PaqueteExtra::BattleBandos {
            abrir: false,
            propio: 0,
            puede: [false; 2],
            dias: 7,
            puntos: [0; 2],
            semanas: [0; 2],
            miembros: [0; 2],
            aporte: 0,
            hoy: 0,
            tope: 0,
            minimo: 0,
            cambio: 0,
            anterior: String::new(),
            reglas: vec![],
            mejores: [vec![], vec![]],
        };
        for p in [lleno, vacio] {
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_BANDOS);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_BANDOS);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_BANDOS) };
    }

    #[test]
    fn insignia_ida_y_vuelta() {
        for (aura, bando, clan) in [(0, 0, ""), (4, 2, "Los Ñandúes")] {
            let p = PaqueteExtra::BattleInsignia { char_index: 513, aura, bando, clan: clan.into() };
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_INSIGNIA);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_INSIGNIA);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_INSIGNIA) };
    }

    #[test]
    fn torneo_ida_y_vuelta() {
        use crate::battle::{estado_torneo, torneo_propio, NINGUNO, SIN_RESULTADO};
        let c = |ronda, a: &str, b: &str, puntos, jugando, gano| CruceTorneo { ronda, nombres: [a.into(), b.into()], puntos, jugando, gano };
        let lleno = PaqueteExtra::BattleTorneo {
            abrir: true,
            estado: estado_torneo::EN_JUEGO,
            propio: torneo_propio::ADENTRO,
            segundos: 12,
            inscripcion: 100,
            pozo: 90_000,
            minimo: 4,
            cupos: 16,
            horario: "a las 20".into(),
            anotados: vec!["Ana".into(), "José".into()],
            cruces: vec![c(1, "Ana", "José", [2, 1], false, 0), c(1, "Beto", "", [0, 0], false, NINGUNO), c(2, "", "Ana", [1, 0], true, SIN_RESULTADO)],
        };
        let vacio = PaqueteExtra::BattleTorneo {
            abrir: false,
            estado: estado_torneo::NADA,
            propio: 0,
            segundos: 0,
            inscripcion: 0,
            pozo: 0,
            minimo: 0,
            cupos: 0,
            horario: String::new(),
            anotados: vec![],
            cruces: vec![],
        };
        for p in [lleno, vacio] {
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_TORNEO);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_TORNEO);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_TORNEO) };
    }

    #[test]
    fn eventos_ida_y_vuelta() {
        use crate::battle::{bandera, zona, SIN_EVENTO};
        let evento = PaqueteExtra::BattleEvento { modo: 3, segundos: 600, minimo: 10, horario: "a las 19 y a las 22".into() };
        let ninguno = PaqueteExtra::BattleEvento { modo: SIN_EVENTO, segundos: 0, minimo: 0, horario: String::new() };
        let b = |estado, x, y, quien: &str| EstadoBandera { estado, x, y, quien: quien.into() };
        let banderas = vec![b(bandera::EN_SU_BASE, 12, 14, ""), b(bandera::LLEVADA, 0, 0, "Ana")];
        let bandera = PaqueteExtra::BattleObjetivo { zona: [0; 4], dueno: zona::LIBRE, banderas };
        let colina = PaqueteExtra::BattleObjetivo { zona: [45, 44, 53, 51], dueno: zona::DISPUTADA, banderas: vec![] };
        for (p, id) in [
            (evento, ID_BATTLE_EVENTO),
            (ninguno, ID_BATTLE_EVENTO),
            (bandera, ID_BATTLE_OBJETIVO),
            (colina, ID_BATTLE_OBJETIVO),
        ] {
            let b = p.bytes();
            assert_eq!(b[0], id);
            assert!(PaqueteExtra::es_extra(id) && id >= crate::server::SERVER_PACKET_COUNT);
            assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
            for corte in 1..b.len() {
                assert!(PaqueteExtra::decode(&mut Reader::new(&b[..corte])).is_err(), "cortado en {corte}");
            }
            assert_eq!(p.version_minima(), VERSION_BATTLE_EVENTOS);
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_EVENTOS) };
    }

    #[test]
    fn marca_ida_y_vuelta() {
        let p = PaqueteExtra::BattleMarca { char_index: 513, monedas: 24 };
        let b = p.bytes();
        assert_eq!((b[0], b.len()), (ID_BATTLE_MARCA, 5));
        assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
        assert_eq!(PaqueteExtra::decode(&mut Reader::new(&b)).unwrap(), Some(p.clone()));
        assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
        assert_eq!(p.version_minima(), VERSION_BATTLE_MARCA);
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_MARCA) };
    }

    #[test]
    fn ranking_ida_y_vuelta() {
        let fila = |puesto: u16| FilaRanking {
            puesto,
            nombre: "Anita".into(),
            clase: 3,
            raza: 1,
            pe: 125,
            valor: 233,
            muertes: 70,
            recibidas: 30,
            asistencias: 12,
        };
        let de = |filas: Vec<FilaRanking>, propia| PaqueteExtra::BattleRanking {
            tabla: 1,
            periodo: 2,
            clase: 3,
            temporada: 1,
            minimo: 50,
            filas,
            propia,
        };
        for p in [de(vec![], None), de(vec![fila(1), fila(2)], Some(fila(40_000)))] {
            let b = p.bytes();
            assert_eq!(b[0], ID_BATTLE_RANKING);
            assert!(PaqueteExtra::es_extra(b[0]) && b[0] >= crate::server::SERVER_PACKET_COUNT);
            let mut r = Reader::new(&b);
            assert_eq!(PaqueteExtra::decode(&mut r).unwrap(), Some(p.clone()));
            assert_eq!(r.consumed(), b.len());
            assert!(PaqueteExtra::decode(&mut Reader::new(&b[..b.len() - 1])).is_err());
            assert_eq!(p.version_minima(), VERSION_BATTLE_RANKING);
        }
        // Con más filas de las que entran, se recorta y se sigue leyendo bien.
        let b = de((1..=60).map(fila).collect(), None).bytes();
        match PaqueteExtra::decode(&mut Reader::new(&b)).unwrap() {
            Some(PaqueteExtra::BattleRanking { filas, .. }) => assert_eq!(filas.len(), MAX_FILAS_RANKING),
            otro => panic!("{otro:?}"),
        }
        const { assert!(crate::VERSION_CLIENTE_NUEVO >= VERSION_BATTLE_RANKING) };
    }
}
