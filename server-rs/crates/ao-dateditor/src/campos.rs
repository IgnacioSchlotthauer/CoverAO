//! Qué significa cada clave de NPCs.dat, obj.dat y Hechizos.dat (etiqueta, ayuda, tipo y rango).
//!
//! Sacado de cómo las lee el servidor Rust (`ao-data/src/objs.rs`, `ao-data/src/spells.rs`,
//! `ao-game/src/npc.rs::open_npc`) y del VB6 original (`Servidor/Codigo`). El tipo numérico
//! es el de la variable VB6 donde termina el valor: un valor que no entra hace que el juego
//! corte la carga (ver [`crate::validar`]).

use serde::Serialize;

/// Tipo de dato de un campo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tipo {
    /// Texto libre.
    Texto,
    /// `Byte` de VB6: 0 a 255.
    Byte,
    /// `Integer` de VB6: -32768 a 32767.
    Entero,
    /// `Long` de VB6.
    Largo,
    /// Número con decimales (con `min`/`max`).
    Decimal,
    /// 0 = no, 1 = sí (Byte).
    SiNo,
    /// Número de objeto (Integer).
    Obj,
    /// Número de hechizo (Integer).
    Hechizo,
    /// Número de NPC (Integer).
    Npc,
    /// `objeto-cantidad` (inventario de NPC).
    ObjCant,
    /// Nombre de clase (clases prohibidas de un objeto).
    Clase,
}

#[derive(Debug, Clone, Serialize)]
pub struct Campo {
    /// Clave; `#` representa un número (`Obj#` = `Obj1`, `Obj2`, ...).
    pub clave: &'static str,
    pub etiqueta: &'static str,
    pub grupo: &'static str,
    pub tipo: Tipo,
    pub ayuda: &'static str,
    /// Valores posibles con su explicación (se muestran como lista desplegable).
    pub opciones: &'static [(&'static str, &'static str)],
    pub min: Option<f64>,
    pub max: Option<f64>,
    /// `false` si el servidor actual no lee esta clave (se puede editar, pero no hace nada).
    pub usado: bool,
}

const fn c(
    clave: &'static str,
    etiqueta: &'static str,
    grupo: &'static str,
    tipo: Tipo,
    ayuda: &'static str,
) -> Campo {
    Campo {
        clave,
        etiqueta,
        grupo,
        tipo,
        ayuda,
        opciones: &[],
        min: None,
        max: None,
        usado: true,
    }
}

const fn op(mut x: Campo, o: &'static [(&'static str, &'static str)]) -> Campo {
    x.opciones = o;
    x
}

const fn rango(mut x: Campo, min: f64, max: f64) -> Campo {
    x.min = Some(min);
    x.max = Some(max);
    x
}

const fn sin_uso(mut x: Campo) -> Campo {
    x.usado = false;
    x
}

use Tipo::*;

// ------------------------------------------------------------------------------------------
// NPCs
// ------------------------------------------------------------------------------------------

const G_BASICO: &str = "Básico";
const G_COMBATE: &str = "Vida y combate";
const G_PREMIO: &str = "Recompensa al matarlo";
const G_IA: &str = "Comportamiento";
const G_INV: &str = "Comercio, inventario y drops";
const G_SP: &str = "Hechizos que lanza";
const G_ENTR: &str = "Entrenador";
const G_SND: &str = "Sonidos y frases";
const G_NOUSO: &str = "Claves que el servidor no usa";

pub const MOVIMIENTOS: &[(&str, &str)] = &[
    ("1", "Quieto (no se mueve)"),
    ("2", "Camina al azar"),
    ("3", "Hostil: va hacia el usuario más cercano y ataca"),
    ("4", "Se defiende: persigue a quien lo ataca"),
    ("5", "Guardia: persigue criminales"),
    ("8", "Sigue a su amo (mascotas)"),
    ("9", "Ataca a otros NPCs"),
    ("10", "Busca camino (pathfinding)"),
];

/// D-440: valores de `Familia=` (NPCs.dat) y `MataFamilia=` (obj.dat).
pub const FAMILIAS: &[(&str, &str)] = &[
    ("", "Ninguna"),
    ("Dragon", "Dragones"),
    ("Demonio", "Demonios"),
    ("NoMuerto", "No muertos"),
    ("Gigante", "Gigantes y gólems"),
];

pub const TIPOS_NPC: &[(&str, &str)] = &[
    ("0", "Común"),
    ("1", "Revividor (resucita)"),
    ("2", "Guardia real"),
    ("3", "Entrenador (invoca criaturas)"),
    ("4", "Banquero"),
    ("5", "Noble (facciones)"),
    ("6", "Dragón"),
    ("7", "Timbero (apuestas)"),
    ("8", "Guardia del caos"),
    ("9", "Resucitador de newbies"),
    ("10", "Pirata"),
    ("11", "Bot"),
];

pub const TIPOS_OBJ: &[(&str, &str)] = &[
    ("1", "Comida / de un uso"),
    ("2", "Arma"),
    ("3", "Armadura (o casco/escudo según SubTipo)"),
    ("4", "Árbol"),
    ("5", "Dinero"),
    ("6", "Puerta"),
    ("7", "Contenedor"),
    ("8", "Cartel"),
    ("9", "Llave"),
    ("10", "Foro"),
    ("11", "Poción"),
    ("12", "Libro"),
    ("13", "Bebida"),
    ("14", "Leña"),
    ("15", "Fuego"),
    ("16", "Escudo viejo (no se equipa: usá 3 con SubTipo 2)"),
    ("17", "Casco viejo (no se equipa: usá 3 con SubTipo 1)"),
    ("18", "Anillo (defensa mágica)"),
    ("19", "Teleport"),
    ("20", "Mueble / decoración"),
    ("21", "Ítem mágico (el juego no hace nada)"),
    ("22", "Yacimiento"),
    ("23", "Mineral"),
    ("24", "Pergamino de hechizo"),
    ("26", "Instrumento musical"),
    ("27", "Yunque"),
    ("28", "Fragua"),
    ("29", "Lingote / gema"),
    ("30", "Piel"),
    ("31", "Barco"),
    ("32", "Flecha"),
    ("33", "Botella vacía"),
    ("34", "Botella llena"),
    ("35", "Mancha"),
    ("36", "Pasaje"),
    ("37", "Mapa (sin uso)"),
    ("38", "Runa (vuelve a la ciudad)"),
    ("39", "Bolsa de oro"),
    ("40", "Pozo mágico"),
    ("41", "Esposas"),
    ("42", "Raíz"),
    ("43", "Cadáver"),
    ("44", "Montura"),
    ("45", "Puesto de entrenamiento"),
    ("46", "Nudillos (artes marciales)"),
    ("47", "Anillo habilitador (el juego no hace nada)"),
    ("48", "Correo"),
    ("49", "Remueve"),
    ("50", "Poción de invisibilidad"),
    ("1000", "Cualquiera (sólo en «Qué compra» de un NPC)"),
];

/// `SubTipo` de las armaduras (`EquiparInvItem`, InvUsuario.bas:645).
pub const SUBTIPOS: &[(&str, &str)] = &[("0", "Armadura (cuerpo)"), ("1", "Casco"), ("2", "Escudo"), ("5", "Arma arrojadiza (tipo 2)")];

/// `Herramienta=` de obj.dat (D-161, `ao-data/src/objs.rs::herramienta`).
pub const HERRAMIENTAS: &[(&str, &str)] = &[
    ("0", "No es herramienta"),
    ("1", "Hacha de leñador (talar)"),
    ("2", "Piquete de minero (minar)"),
    ("3", "Caña de pescar"),
    ("4", "Red de pesca (varios peces, a 2 pasos del agua)"),
    ("5", "Martillo de herrero"),
    ("6", "Serrucho de carpintero"),
    ("7", "Tijeras (botánica: juntar raíces de los árboles)"),
    ("8", "Olla de alquimia (preparar pociones)"),
    ("9", "Costurero (sastrería: coser ropa)"),
];

/// `TipoPocion` como lo usa el servidor desplegado (`UseInvItem`, `ao-game/src/inv.rs`, con
/// `pocion_violeta_cura_veneno` y `pocion_anti_estupidez` encendidas en `deploy/server.toml`).
pub const TIPOS_POCION: &[(&str, &str)] = &[
    ("1", "Agilidad (sube por un rato)"),
    ("2", "Fuerza (sube por un rato)"),
    ("3", "Cura vida"),
    ("4", "Repone maná (4% del máximo + nivel)"),
    ("5", "Cura el veneno"),
    ("6", "Sube Liderazgo a 100"),
    ("7", "Quita la parálisis"),
    ("9", "Quita la estupidez"),
];

const HEADINGS: &[(&str, &str)] = &[("1", "Norte"), ("2", "Este"), ("3", "Sur"), ("4", "Oeste")];

/// `GiveEXP` y `GiveGLD` se multiplican y van a un Long: el máximo que entra.
pub const MAX_GIVE_EXP: f64 = 10_737_418.0;
pub const MAX_GIVE_GLD: f64 = 53_687_091.0;

pub static NPC: &[Campo] = &[
    c("Name", "Nombre", G_BASICO, Texto, "Nombre que ven los jugadores."),
    c("Desc", "Descripción", G_BASICO, Texto, "Lo que dice cuando le hacen clic."),
    op(c("NpcType", "Tipo de NPC", G_BASICO, Largo, "Qué función especial tiene (comerciante común, banquero, guardia...)."), TIPOS_NPC),
    op(c("Familia", "Familia de criatura", G_COMBATE, Texto, "D-440: dragones, demonios, no muertos o gigantes y gólems. Las armas y báculos cazadores (MataFamilia= en obj.dat) les pegan más."), FAMILIAS),
    c("Body", "Cuerpo (gráfico)", G_BASICO, Entero, "Número de cuerpo/animación (Body) del cliente."),
    c("Head", "Cabeza (gráfico)", G_BASICO, Entero, "Número de cabeza. 0 para bichos sin cabeza."),
    c("Arma", "Arma a la vista", G_BASICO, Entero, "Número de arma de armas.dat del cliente (el campo Anim de un arma de obj.dat). 0 o vacío = sin arma. Sólo se ve, no cambia el golpe."),
    c("Escudo", "Escudo a la vista", G_BASICO, Entero, "Número de escudo de escudos.dat (el Anim de un escudo de obj.dat). 0 o vacío = sin escudo. Sólo se ve."),
    c("Casco", "Casco a la vista", G_BASICO, Entero, "Número de casco de Cascos.ind (el Anim de un casco de obj.dat). 0 o vacío = sin casco. Sólo se ve."),
    op(c("Heading", "Mira hacia", G_BASICO, Largo, "Hacia dónde mira al aparecer."), HEADINGS),
    rango(c("MaxHP", "Vida máxima", G_COMBATE, Largo, "Vida total del NPC."), 0.0, 2_147_483_647.0),
    rango(c("MinHP", "Vida al aparecer", G_COMBATE, Largo, "Vida con la que aparece. Normalmente igual a la máxima."), 0.0, 2_147_483_647.0),
    c("MinHIT", "Daño mínimo", G_COMBATE, Entero, "Daño mínimo de cada golpe."),
    c("MaxHIT", "Daño máximo", G_COMBATE, Entero, "Daño máximo de cada golpe."),
    c("DEF", "Defensa", G_COMBATE, Entero, "Se resta al daño de los golpes físicos que recibe."),
    c("DEFm", "Defensa mágica", G_COMBATE, Entero, "Se resta al daño de los hechizos que recibe."),
    c("PoderAtaque", "Poder de ataque", G_COMBATE, Largo, "Más alto = acierta más golpes."),
    c("PoderEvasion", "Poder de evasión", G_COMBATE, Largo, "Más alto = los jugadores le erran más."),
    c("AtacaDoble", "Ataca doble", G_COMBATE, SiNo, "1 = puede pegar y lanzar hechizo en el mismo turno."),
    rango(c("Veneno", "Envenena", G_COMBATE, Byte, "0 = no envenena. De 1 a 5, la fuerza del veneno: con 3, cada vez saca el triple que con 1."), 0.0, 5.0),
    op(c("AfectaParalisis", "Inmune a parálisis", G_COMBATE, Byte, "1 = los hechizos de parálisis no le hacen nada."), &[("0", "Se puede paralizar"), ("1", "Inmune")]),
    rango(c("GiveEXP", "Experiencia que da", G_PREMIO, Decimal, "El juego la MULTIPLICA por MultiplicadorExperiencia de Server.ini (200 si no está): con 10, GiveEXP=20 da 200 de experiencia."), 0.0, MAX_GIVE_EXP),
    rango(c("GiveGLD", "Oro que da", G_PREMIO, Decimal, "El juego lo MULTIPLICA por MultiplicadorOro de Server.ini (40 si no está): con 3, GiveGLD=10 da 30 monedas."), 0.0, MAX_GIVE_GLD),
    op(c("Movement", "Movimiento / IA", G_IA, Largo, "Cómo se mueve y a quién ataca."), MOVIMIENTOS),
    c("Attackable", "Se puede atacar", G_IA, SiNo, "0 = nadie le puede pegar (comerciantes, sacerdotes...)."),
    c("Hostile", "Hostil", G_IA, SiNo, "1 = ataca a los jugadores por su cuenta."),
    c("Alineacion", "Alineación", G_IA, Entero, "Con Hostil=1: 0 = bicho \"bueno\", distinto de 0 = malvado (cambia a quién ataca)."),
    op(c("ReSpawn", "Reaparece", G_IA, Byte, "Si vuelve a aparecer después de morir."), &[("0", "Sí, reaparece al morir"), ("1", "No reaparece")]),
    c("ReapareceMin", "Tarda en volver (minutos)", G_IA, Entero, "Para jefes: minutos que pasan desde que lo matan hasta que vuelve; al volver se avisa a todos los conectados. 0 o vacío = según \"Reaparece\"."),
    c("InvocaNpc", "Llama criaturas (NPC)", G_IA, Npc, "Para jefes: la criatura que llama durante la pelea. No dan experiencia, oro ni objetos, y se van cuando muere el jefe. Vacío = no llama a nadie."),
    c("InvocaCuantos", "Cuántas llama", G_IA, Entero, "Cuántas llama cada vez; con 30 % de vida o menos, una más."),
    c("InvocaCada", "Vuelve a llamar (segundos)", G_IA, Entero, "Segundos que pasa solo desde que matan a la última hasta que llama de nuevo. 0 = no va por tiempo: llama al bajar a 75, 50 y 25 % de vida."),
    c("InvocaProtege", "Lo protegen", G_IA, SiNo, "1 = mientras quede viva alguna no se le puede hacer daño al jefe."),
    c("InvocaCura", "Lo curan (milésimas por segundo)", G_IA, Entero, "Cuánta vida recupera el jefe por segundo por cada una viva, en milésimas de su vida máxima. 2 con tres vivas = 0,6 % por segundo."),
    c("InvocaLibera", "Les saca la parálisis (segundos)", G_IA, Entero, "Cada cuántos segundos les saca la parálisis a las que llamó, si alguna está paralizada. 0 = nunca."),
    c("InvocaFrase", "Qué dice al llamarlas", G_IA, Texto, "Aparece sobre la cabeza del jefe."),
    c("LiberaFrase", "Qué dice al sacarles la parálisis", G_IA, Texto, "Aparece sobre la cabeza del jefe."),
    c("SolaFrase", "Qué dice cuando matan a la última", G_IA, Texto, "Aparece sobre la cabeza del jefe: es el momento de pegarle."),
    c("GuardaDistancia", "Pelea de lejos (casillas)", G_IA, Entero, "Para las que tiran hechizos: no se acerca a menos de esas casillas y retrocede si la corren. 0 = va hasta al lado."),
    c("Manada", "Llama a las suyas", G_IA, SiNo, "1 = si le pegan avisa a dos de su especie que estén cerca, y entre varias rodean."),
    c("Huye", "Escapa con poca vida (%)", G_IA, Entero, "Con ese % de vida o menos escapa unos segundos, una sola vez. 0 = nunca."),
    c("SeSuelta", "Se suelta de la parálisis (segundos)", G_IA, Entero, "Segundos, más o menos, que aguanta paralizada antes de soltarse sola. 0 = lo que dure la parálisis."),
    c("CuraAliados", "Cura a otras (% de vida)", G_IA, Entero, "Cada 8 segundos le devuelve ese % de vida a la más herida que tenga cerca. 0 = no cura."),
    op(c("ZonaTipo", "Ataque en el piso", G_IA, Byte, "Para jefes: marca unas baldosas y al rato les pasa algo a los que siguen ahí."), &[("0", "No tiene"), ("1", "Veneno"), ("2", "Ceguera"), ("3", "Fuego"), ("4", "Temblor")]),
    op(c("ZonaForma", "Dónde cae", G_IA, Byte, "Qué baldosas marca."), &[("1", "A los pies del que ataca"), ("2", "Alrededor del jefe"), ("3", "En franja hacia el que ataca"), ("4", "A los pies de cada uno")]),
    c("ZonaRadio", "Tamaño (casillas)", G_IA, Entero, "Casillas desde el centro (en la franja, a cada lado). De 0 a 4."),
    c("ZonaCada", "Cada cuánto (segundos)", G_IA, Entero, "Segundos entre un ataque en el piso y el siguiente."),
    c("ZonaAviso", "Cuánto avisa (milisegundos)", G_IA, Entero, "Desde que marca el piso hasta que cae. 1800 = casi dos segundos. Con menos de 1200 no se llega a salir."),
    c("ZonaDano", "Daño del piso (% de vida)", G_IA, Entero, "% de su vida máxima que pierde el que se queda. No lo frena la armadura."),
    c("ZonaDura", "Queda en el piso (segundos)", G_IA, Entero, "Para veneno y fuego: segundos que el piso sigue haciendo daño después de caer."),
    c("ZonaFrase", "Qué dice al marcar el piso", G_IA, Texto, "Aparece sobre la cabeza del jefe."),
    c("ZonaFuria", "Se enfurece (% de vida)", G_IA, Entero, "Con ese % de vida o menos ataca el piso más seguido. 0 = nunca."),
    c("FuriaFrase", "Qué dice al enfurecerse", G_IA, Texto, "Aparece sobre la cabeza del jefe."),
    c("Domable", "Dificultad para domar", G_IA, Entero, "Skill de domar necesaria. 0 = no se puede domar."),
    c("AguaValida", "Anda por el agua", G_IA, SiNo, "1 = puede moverse sobre agua."),
    c("TierraInValida", "No pisa tierra", G_IA, SiNo, "1 = sólo anda por agua (bichos marinos)."),
    c("Faccion", "Facción (nobles)", G_IA, Byte, "Para NPCs tipo Noble: a qué facción representa (0 Armada Real, 1 Legión oscura)."),
    c("BackUp", "Se guarda en el backup del mundo", G_IA, SiNo, "1 = al guardar el mundo se guarda su estado."),
    c("OrigPos", "Reaparece en su posición original", G_IA, SiNo, "1 = al reaparecer vuelve al mismo lugar del mapa."),
    c("PosOrig", "Posición original (backup de mapas)", G_IA, SiNo, "1 = en el backup de mapas se guarda en su lugar original."),
    c("Comercia", "Es comerciante", G_INV, SiNo, "1 = se puede comerciar con él (vende lo de su inventario)."),
    op(c("TipoItems", "Qué compra", G_INV, Entero, "Tipo de objeto que les compra a los jugadores (1000 = cualquiera)."), TIPOS_OBJ),
    rango(c("NROITEMS", "Cantidad de objetos", G_INV, Entero, "Cuántas líneas Obj1..ObjN lee el juego. Máximo 25; un comerciante (Comercia=1), hasta 50 con [compat] tiendas_de_50 (D-441)."), 0.0, 50.0),
    c("Obj#", "Objeto", G_INV, ObjCant, "objeto-cantidad o objeto-cantidad-probabilidad. Comerciantes: lo venden (la probabilidad no se usa). Criaturas: lo pueden tirar al morir; la probabilidad va en % (1 a 100) y si no se pone es 9%."),
    c("InvReSpawn", "No repone el inventario", G_INV, SiNo, "1 = cuando le compran todo, no vuelve a cargar su inventario."),
    c("LanzaSpells", "Cantidad de hechizos", G_SP, Byte, "Cuántas líneas Sp1..SpN lee el juego."),
    c("Sp#", "Hechizo", G_SP, Hechizo, "Número de hechizo (de Hechizos.dat) que puede lanzar."),
    c("NroCriaturas", "Cantidad de criaturas", G_ENTR, Entero, "Sólo entrenadores: cuántas criaturas puede invocar (líneas CI/CN)."),
    c("CI#", "Criatura (número de NPC)", G_ENTR, Npc, "Número de NPC que invoca el entrenador."),
    c("CN#", "Criatura (nombre)", G_ENTR, Texto, "Nombre que muestra el entrenador para esa criatura."),
    c("Snd#", "Sonido", G_SND, Entero, "Snd1 = al atacar, Snd2 = al recibir golpe, Snd3 = al morir (número de .wav)."),
    c("NROEXP", "Cantidad de frases", G_SND, Byte, "Cuántas frases Exp1..ExpN dice al azar."),
    c("Exp#", "Frase", G_SND, Texto, "Algo que el NPC dice al azar."),
    sin_uso(c("LocaleID", "ID de traducción", G_NOUSO, Entero, "No lo usa ni el servidor ni el cliente actual.")),
    sin_uso(c("miedo", "Miedo", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("TiraItem", "Tira ítem", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee (los drops salen de Obj1..ObjN).")),
    sin_uso(c("ObjVendido#", "Objeto vendido", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("RangoSpell", "Rango de hechizos", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("Info", "Info", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("WeaponAnim", "Animación de arma", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("GolpeExacto", "Golpe exacto", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("ItemDrop", "Ítem que tira", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("Inflacion", "Inflación", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("ImpactRate", "Tasa de impacto", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
    sin_uso(c("veinvis", "Ve invisibles", G_NOUSO, Texto, "Clave vieja: el servidor actual no la lee.")),
];

// ------------------------------------------------------------------------------------------
// Objetos
// ------------------------------------------------------------------------------------------

const O_BASICO: &str = "Básico";
const O_USO: &str = "Quién lo puede usar";
const O_COMBATE: &str = "Daño y defensa";
const O_CONSUMO: &str = "Comida, bebida y pociones";
const O_GRAF: &str = "Gráficos y sonido";
const O_OFICIO: &str = "Fabricación (herrería, carpintería, alquimia, sastrería)";
const O_MAGIA: &str = "Magia";
const O_PUERTA: &str = "Puertas, llaves y teleports";
const O_OTROS: &str = "Otros";

/// `EfectoMagico` (`eMagicType` de V0.9); los que no dicen nada no tienen efecto en el juego.
const EFECTOS_MAGICOS: &[(&str, &str)] = &[
    ("0", "Ninguno"),
    ("2", "Suma CuantoAumento al atributo QueAtributo"),
    ("3", "Suma CuantoAumento a la skill QueSkill"),
    ("4", "Regenera la vida un 40% más seguido"),
    ("5", "Meditando recupera 40% más de maná"),
    ("6", "Suma CuantoAumento al golpe contra criaturas"),
    ("7", "Los hechizos hacen CuantoAumento % menos de daño"),
    ("9", "Deshace 35 de cada 100 hechizos de las criaturas (no de los jefes)"),
    ("10", "15 de cada 100 golpes queman (40 más de daño)"),
    ("11", "5 de cada 100 golpes paralizan (no a los jefes)"),
    ("12", "Carro de minerales: al morir conserva CuantoAumento % de los minerales"),
    ("13", "Dura oculto el triple"),
    ("14", "Arma: suma CuantoAumento al daño de los hechizos"),
    ("15", "Pendiente del Sacrificio: al morir se rompe y no se cae ningún objeto (el oro sí)"),
    ("16", "Silencio: no dice las palabras mágicas"),
    ("17", "Invisible, no lo detectan con hechizos"),
    ("18", "Las skills suben CuantoAumento % más seguido"),
    ("19", "10 de cada 100 golpes envenenan"),
    ("20", "La invisibilidad no se termina por tiempo; se rompe al lanzar, golpear o trabajar"),
    ("21", "Suma CuantoAumento a la vida máxima"),
    ("22", "Suma CuantoAumento al maná máximo"),
    ("23", "Cada golpe o flecha recibida hace CuantoAumento menos de daño"),
    ("24", "Suma CuantoAumento a cada golpe o flecha"),
    ("25", "Suma CuantoAumento al daño de cada hechizo"),
];

pub static OBJ: &[Campo] = &[
    c("Name", "Nombre", O_BASICO, Texto, "Nombre del objeto."),
    op(c("ObjType", "Tipo de objeto", O_BASICO, Largo, "Qué clase de objeto es; define qué otras claves se usan."), TIPOS_OBJ),
    op(c("SubTipo", "Subtipo", O_BASICO, Byte, "Tipo 3 (armadura): 0 = armadura (cuerpo), 1 = casco, 2 = escudo. Tipo 2 (arma): 5 = arma arrojadiza (daga arrojadiza: se tira a distancia con la skill Armas arrojadizas y se gasta una de la pila por tiro; con [compat] arrojadizas). En los demás casos el servidor no lo usa."), SUBTIPOS),
    c("Valor", "Precio", O_BASICO, Largo, "Precio en monedas en los comerciantes."),
    c("Agarrable", "No se puede agarrar", O_BASICO, SiNo, "1 = no se puede levantar del piso (árboles, carteles...)."),
    c("Crucial", "Crucial", O_BASICO, SiNo, "1 = objeto crucial (no se cae ni se vende fácilmente)."),
    c("NoSeCae", "No se cae al morir", O_BASICO, SiNo, "1 = el personaje no lo pierde al morir."),
    c("Newbie", "Objeto newbie", O_BASICO, Entero, "1 = sólo para personajes newbie."),
    c("Log", "Registrar en log", O_BASICO, SiNo, "1 = se registra quién lo usa/tira."),
    c("NoLog", "No registrar en log", O_BASICO, SiNo, "1 = no se registra."),
    c("Texto", "Descripción / texto", O_BASICO, Texto, "Lo que dice el cartel o el libro. En los demás objetos es la descripción que muestra el cliente nuevo al pasar el mouse."),
    c("MinELV", "Nivel mínimo", O_USO, Byte, "Nivel necesario para usarlo."),
    c("NivelMaximo", "Nivel máximo", O_USO, Byte, "Último nivel que lo puede usar (0 = cualquiera; D-523)."),
    c("EsperaMs", "Espera entre usos", O_USO, Largo, "Milisegundos entre una y otra (sólo la poción de remover parálisis; D-523)."),
    c("InmovilizaMs", "Inmoviliza (ms)", O_USO, Largo, "Boleadoras (ObjType 52): milisegundos que no deja caminar al jugador que le acierta (D-523)."),
    c("InmovilizaNpcMs", "Inmoviliza a criaturas (ms)", O_USO, Largo, "Lo mismo contra criaturas (vacío = igual que a un jugador). Nunca pasa de `paralisis_criaturas_segundos` (D-578)."),
    c("CofreMinimo", "Cofre: pociones de mínimo", O_USO, Entero, "Cofres (ObjType 53): cuántas pociones trae, en total, el más vacío (D-641)."),
    c("CofreMaximo", "Cofre: pociones de máximo", O_USO, Entero, "Cuántas trae el más lleno."),
    c("ConMana", "Cofre: reparto con maná", O_USO, Texto, "Qué trae si lo abre una clase con maná: poción-cuántas de cada 100, separadas por comas (37-67,38-33)."),
    c("SinMana", "Cofre: reparto sin maná", O_USO, Texto, "Lo mismo para una clase sin maná."),
    c("Reliquias", "Cofre: armas que puede traer", O_USO, Texto, "Números de objeto separados por comas. Le toca una de su clase, del nivel más alto que alcanza el que lo abre (D-644)."),
    c("Potenciador", "Potenciador del arma", O_USO, Texto, "Armas y nudillos: `Velocidad,8` (pega, tira o lanza un 8 % más seguido), `RoboVida,4`, `Perfora,15` (la armadura del otro), `Cazadora,12` (daño a criaturas), `AhorraMana,10` (D-644) o `Paraliza,15` (15 de cada 100 golpes, 4 segundos; D-663)."),
    c("QuedaAlMorir", "Queda al morir", O_USO, SiNo, "1 = no se cae al morir ni se roba, pero se comercia y se subasta (D-663)."),
    c("SinMercado", "Sin venta por plata", O_USO, SiNo, "1 = no se vende en el Mercado de la web, ni suelto ni con el personaje que lo tiene (D-663)."),
    op(c("ClaseTipo", "Ignorar clases prohibidas", O_USO, Byte, "Dejalo en 0. Con cualquier otro valor el servidor NO revisa la lista de clases prohibidas (CP1, CP2...) y todas las clases lo pueden usar."), &[("0", "Revisar las clases prohibidas (normal)"), ("1", "No revisar: todas las clases lo usan")]),
    c("CP#", "Clase prohibida", O_USO, Clase, "Clase que NO puede usarlo (CP1, CP2...). Se leen en orden hasta la primera vacía."),
    op(c("RazaTipo", "Razas", O_USO, Byte, "Armaduras (cuerpo) y monturas. Razas altas: humano, elfo, drow y orco. Razas bajas: gnomo y enano. Con 0 decide «Para razas bajas» (RazaEnana)."), &[("0", "Según «Para razas bajas»"), ("1", "Sólo razas altas"), ("2", "Sólo razas bajas"), ("3", "Sólo orcos")]),
    c("OtraRaza", "Se cambia por", O_USO, Texto, "Montura de una sola raza: si la tiene alguien de otra, al usarla se le cambia por la primera de estas que pueda usar (números separados por comas, D-658)."),
    c("RazaEnana", "Para razas bajas", O_USO, SiNo, "Con «Razas» en 0: 0 = sólo la usan las razas altas, 1 = sólo enanos y gnomos. Ojo: una armadura sin esta clave NO la pueden usar enanos ni gnomos."),
    c("Mujer", "Sólo mujeres", O_USO, SiNo, "1 = sólo personajes mujer."),
    c("Hombre", "Sólo hombres", O_USO, SiNo, "1 = sólo personajes hombre."),
    c("Real", "Armada Real", O_USO, Entero, "1 = sólo para la Armada Real."),
    c("Caos", "Legión del Caos", O_USO, Entero, "1 = sólo para la Legión del Caos."),
    c("Milicia", "Milicia", O_USO, Entero, "1 = sólo para la milicia."),
    c("RangoFaccion", "Rango de facción", O_USO, Byte, "Arma, casco o escudo que da ese rango al ascender (4, 7 u 8) y que después vende el Intendente (D-465). Necesita Real, Caos o Milicia."),
    c("Jerarquia", "Jerarquía", O_USO, Byte, "Armaduras de facción: 1 = 1.ª jerarquía (rango 3), 2 = 2.ª jerarquía (rango 6)."),
    c("Alcance", "Alcance", O_USO, Entero, "Arma de mano: con 2, el Guerrero y el Mercenario le pegan también al que está a dos casillas (D-595)."),
    rango(c("GolpeEnArea", "Golpe en área (%)", O_USO, Entero, "Parte del golpe que alcanza a las criaturas pegadas a la golpeada, hasta 3. En armas de mano, para el Guerrero, el Mercenario y el Gladiador; en flechas, para el Cazador. Nunca a jugadores ni jefes (D-635)."), 0.0, 100.0),
    c("DosManos", "Dos manos", O_USO, SiNo, "En un arma: no se puede usar con escudos comunes. En un escudo: se puede usar con armas de dos manos (D-464)."),
    c("MinHIT", "Daño mínimo", O_COMBATE, Entero, "Armas, flechas, nudillos y barcos."),
    c("MaxHIT", "Daño máximo", O_COMBATE, Entero, "Armas, flechas, nudillos y barcos."),
    c("MINDEF", "Defensa mínima", O_COMBATE, Entero, "Armaduras, cascos, escudos."),
    c("MAXDEF", "Defensa máxima", O_COMBATE, Entero, "Armaduras, cascos, escudos."),
    c("DefensaMagicaMin", "Defensa mágica mínima", O_COMBATE, Entero, "Resta daño de los hechizos que te tiran. Sólo funciona en cascos y anillos (tipo 18)."),
    c("DefensaMagicaMax", "Defensa mágica máxima", O_COMBATE, Entero, "Resta daño de los hechizos que te tiran. Sólo funciona en cascos y anillos (tipo 18)."),
    c("Apuñala", "Apuñala", O_COMBATE, SiNo, "1 = arma que puede apuñalar."),
    rango(c("Envenena", "Envenena", O_COMBATE, Byte, "Armas: 1 = envenena a un jugador en 6 de cada 10 golpes. Flechas: de 1 a 5, la fuerza del veneno (D-649)."), 0.0, 5.0),
    c("Paraliza", "Paraliza", O_COMBATE, SiNo, "Flechas: 1 = paraliza a una criatura o inmoviliza a un jugador, lo que diga «Duración del efecto» en milisegundos (D-649)."),
    c("Quema", "Quema", O_COMBATE, Entero, "Flechas: vida por segundo que saca el fuego, durante lo que diga «Duración del efecto» en milisegundos (D-649)."),
    rango(c("ProbEfecto", "Probabilidad del efecto (%)", O_COMBATE, Entero, "Flechas que envenenan, queman o paralizan: cuántas de cada 100 que aciertan lo hacen. Vacío = todas (D-649)."), 0.0, 100.0),
    c("Proyectil", "Es de proyectiles", O_COMBATE, Entero, "1 = arco/arma a distancia."),
    c("Municiones", "Usa munición", O_COMBATE, Entero, "1 = necesita flechas."),
    c("StaffPower", "Poder de báculo", O_COMBATE, Entero, "Armas: poder mágico del báculo. Los hechizos que piden báculo (NeedStaff) sólo los lanza un mago con un arma de este poder o más."),
    c("CuantoAumento", "Bonus de daño mágico", O_MAGIA, Entero, "Armas (báculos): porcentaje extra de daño de los hechizos del mago que la tiene equipada."),
    c("StaffDamageBonus", "Bonus de daño del báculo", O_MAGIA, Entero, "El juego lo pisa con CuantoAumento."),
    c("CuantoAumenta", "Daño mágico recibido", O_MAGIA, Entero, "Armas: se SUMA al daño de los hechizos que recibe quien la tiene equipada (así está en el juego original)."),
    op(
        c("MataFamilia", "Cazador de", O_COMBATE, Texto, "Armas y báculos cazadores (D-440, [compat] armas_contra_familias): familia de criaturas (Familia= de NPCs.dat) contra la que el golpe, o el daño de los hechizos con el báculo, se multiplica por MultiplicadorFamilia."),
        FAMILIAS,
    ),
    c("AnimViejo", "Animación en el .exe viejo", O_GRAF, Entero, "Armas con una animación mayor a 32: la que ve el .exe viejo, que sólo conoce de la 1 a la 32. Sin esto, ahí no se ve el arma (D-610)."),
    c("Brillo", "Efecto de fondo", O_COMBATE, Texto, "Armas: nivel (1 a 5), figura (número de gráfico) y color, separados por comas: 3,20133,FF3300. A mejor arma, más nivel (D-591). tools/brillo_armas.py lo calcula de nuevo para todas."),
    c("MultiplicadorFamilia", "Multiplicador contra la familia", O_COMBATE, Entero, "En %: 250 = dos veces y media el daño contra la familia de MataFamilia. Vacío = 100."),
    op(
        c("EfectoMagico", "Efecto mágico", O_MAGIA, Byte, "Anillos (tipo 18) y armas, como CoverAO V0.9 (con [compat] efecto_magico). Usa CuantoAumento, QueSkill y QueAtributo."),
        EFECTOS_MAGICOS,
    ),
    rango(
        c("QueSkill", "Skill que sube", O_MAGIA, Byte, "EfectoMagico=3: número de skill (1 a 27) que sube en CuantoAumento mientras el anillo está equipado."),
        0.0,
        27.0,
    ),
    rango(
        c("QueAtributo", "Atributo que sube", O_MAGIA, Byte, "EfectoMagico=2: 1 Fuerza, 2 Agilidad, 3 Inteligencia, 4 Carisma, 5 Constitución."),
        0.0,
        5.0,
    ),
    rango(
        c("TecnicaCaza", "Manual de caza", O_MAGIA, Byte, "Libros (tipo 12): número de la técnica de caza que enseña, 1 a 10 (D-512). Cada una pide la anterior y suma 2 % de daño contra criaturas."),
        0.0,
        10.0,
    ),
    c("HechizoIndex", "Hechizo que enseña", O_MAGIA, Hechizo, "Pergaminos: número de hechizo que aprendés al usarlo."),
    c("AnilloPower", "Poder de anillo", O_MAGIA, Entero, "Los hechizos que piden anillo (NeedAnillo). Ojo: el servidor sólo lo lee en objetos de tipo 3 (armadura)."),
    c("Refuerzo", "Refuerzo (penetración)", O_COMBATE, Byte, "Armas: se resta de la defensa del otro jugador al pegarle (sólo contra jugadores)."),
    op(c("TipoPocion", "Tipo de poción", O_CONSUMO, Byte, "Qué hace la poción (como está configurado el servidor). Para invisibilidad usá el tipo de objeto 50."), TIPOS_POCION),
    c("MinModificador", "Efecto mínimo", O_CONSUMO, Entero, "Pociones de agilidad, fuerza y vida: cuánto sube como mínimo."),
    c("MaxModificador", "Efecto máximo", O_CONSUMO, Entero, "Pociones de agilidad, fuerza y vida: cuánto sube como máximo."),
    c("DuracionEfecto", "Duración del efecto", O_CONSUMO, Largo, "Pociones de agilidad y fuerza: cuánto dura el aumento (en ciclos del juego; las del juego usan 1000 a 2000). Flechas que queman o paralizan: en milisegundos (3000 = 3 segundos)."),
    c("MinHam", "Quita hambre", O_CONSUMO, Entero, "Comida: cuánto llena."),
    c("MinAgu", "Quita sed", O_CONSUMO, Entero, "Bebidas: cuánto quita la sed."),
    sin_uso(c("MinHP", "Vida mínima", O_CONSUMO, Entero, "El servidor lo lee pero no lo usa (para curar vida usá una poción tipo 3).")),
    sin_uso(c("MaxHP", "Vida máxima", O_CONSUMO, Entero, "El servidor lo lee pero no lo usa.")),
    c("GrhIndex", "Ícono (gráfico)", O_GRAF, Entero, "Número de gráfico (Grh) del objeto en el inventario, en las tiendas y tirado en el piso. Elegilo con «Elegir gráfico» o subí un PNG nuevo."),
    c("Anim", "Animación equipada", O_GRAF, Entero, "Lo que se ve sobre el personaje al equiparlo: armas y nudillos = número de armas.dat; cascos = número de Cascos.ind; escudos = número de escudos.dat."),
    c("NumRopaje", "Ropaje (cuerpo)", O_GRAF, Entero, "Armaduras, monturas y barcos: cuerpo (personajes.ind) que se ve al equiparla. Con 0 el personaje queda invisible."),
    c("VGrande", "Gráfico grande", O_GRAF, Entero, "Gráfico secundario (carteles, mapas)."),
    c("SND#", "Sonido", O_GRAF, Entero, "Instrumentos: sonidos."),
    c("LingH", "Lingotes de hierro", O_OFICIO, Entero, "Cuántos hacen falta para fabricarlo."),
    c("LingP", "Lingotes de plata", O_OFICIO, Entero, ""),
    c("LingO", "Lingotes de oro", O_OFICIO, Entero, ""),
    c("SkHerreria", "Skill de herrería", O_OFICIO, Entero, "Skill necesaria para fabricarlo."),
    c("SkCarpinteria", "Skill de carpintería", O_OFICIO, Entero, "Skill necesaria (si es > 0 se lee Madera)."),
    c("Madera", "Madera necesaria", O_OFICIO, Entero, ""),
    op(c("Herramienta", "Es herramienta", O_OFICIO, Byte, "Armas (tipo 2): qué herramienta de trabajo es. Con [compat] herramientas_por_propiedad un objeto nuevo con este campo funciona igual que la herramienta original (doble clic para trabajar). Sin el campo el juego sigue reconociendo las herramientas originales por su número."), HERRAMIENTAS),
    c("SkPociones", "Skill de alquimia", O_OFICIO, Entero, "Pociones: skill Alquimia necesaria para prepararla con la olla (además hay que ponerla en ObjDruida.dat)."),
    c("Raices", "Raíces necesarias", O_OFICIO, Entero, "Pociones: raíces (objeto 888) que gasta prepararla. Las raíces se juntan con las tijeras en los árboles."),
    c("SkSastreria", "Skill de sastrería", O_OFICIO, Entero, "Ropa: skill Sastrería necesaria para coserla con el costurero (además hay que ponerla en ObjSastre.dat)."),
    c("PielLobo", "Pieles de lobo", O_OFICIO, Entero, "Ropa: pieles de lobo (objeto 414) que gasta coserla."),
    c("PielOsoPardo", "Pieles de oso pardo", O_OFICIO, Entero, "Ropa: pieles de oso pardo (objeto 415)."),
    c("PielOsoPolar", "Pieles de oso polar", O_OFICIO, Entero, "Ropa: pieles de oso polar (objeto 1145)."),
    c("LingoteIndex", "Lingote que da", O_OFICIO, Obj, "Minerales: objeto lingote resultante."),
    c("MineralIndex", "Mineral", O_OFICIO, Obj, ""),
    c("MinSkill", "Skill mínima", O_OFICIO, Entero, "Minerales: minería para fundirlo. Barcos: navegación necesaria. (En monturas el servidor no lo lee.)"),
    c("IndexAbierta", "Objeto abierto", O_PUERTA, Obj, "Puertas/botellas: objeto cuando está abierta/llena."),
    c("IndexCerrada", "Objeto cerrado", O_PUERTA, Obj, ""),
    c("IndexCerradaLlave", "Objeto cerrado con llave", O_PUERTA, Obj, ""),
    c("abierta", "Cerrada", O_PUERTA, Entero, "1 = puerta cerrada (lee Llave y Clave)."),
    c("Llave", "Con llave", O_PUERTA, SiNo, ""),
    c("Clave", "Clave", O_PUERTA, Largo, "Número que tiene que coincidir entre puerta y llave."),
    c("Desde", "Pasaje: desde mapa", O_PUERTA, Largo, ""),
    c("Map", "Pasaje: hasta mapa", O_PUERTA, Largo, ""),
    c("X", "Pasaje: X", O_PUERTA, Byte, ""),
    c("Y", "Pasaje: Y", O_PUERTA, Byte, ""),
    c("CuantoAgrega", "Cuánto agrega", O_OTROS, Entero, "Contenedores: espacio extra."),
    c("ID", "ID de foro", O_OTROS, Texto, ""),
    sin_uso(c("LocaleID", "ID de traducción", O_OTROS, Entero, "No lo usa ni el servidor ni el cliente actual.")),
];

// ------------------------------------------------------------------------------------------
// Hechizos
// ------------------------------------------------------------------------------------------

const H_BASICO: &str = "Básico";
const H_COSTO: &str = "Costo y requisitos";
const H_EFECTO: &str = "Efectos sobre vida, maná y atributos";
const H_ESTADO: &str = "Estados";
const H_INVOCA: &str = "Invocación";
const H_HABILIDAD: &str = "Habilidad (sin maná, D-627)";
const H_GRAF: &str = "Gráficos y sonido";
const H_MSG: &str = "Mensajes";

const SUBE: &[(&str, &str)] = &[
    ("0", "No afecta"),
    ("1", "Sube (cura/da)"),
    ("2", "Baja (daña/quita)"),
];

pub static HECHIZO: &[Campo] = &[
    c("Nombre", "Nombre", H_BASICO, Texto, "Nombre del hechizo."),
    c("Desc", "Descripción", H_BASICO, Texto, ""),
    c(
        "PalabrasMagicas",
        "Palabras mágicas",
        H_BASICO,
        Texto,
        "Lo que dice el personaje al lanzarlo (los espacios del principio cuentan).",
    ),
    op(
        c("Tipo", "Tipo", H_BASICO, Largo, "Sobre qué actúa."),
        &[
            ("1", "Vida, maná, energía, hambre, sed"),
            ("2", "Estados del usuario"),
            ("4", "Invocación (NumNpc y Cant)"),
            ("5", "Portal planar: portal de 5 a 15 s a TeleportMap/X/Y (con [compat] portal_planar)"),
            ("6", "Invoca familiar (sin uso)"),
            ("7", "Materializa el objeto IndiceDeItem (comida, bebida)"),
            ("8", "Combinación 1, 2 y 11"),
            ("9", "Estados de NPCs (domar, calmar)"),
            ("10", "Crea arma/armadura mágica"),
            ("11", "Modifica arma/armadura"),
            ("12", "Detecta invisibles"),
        ],
    ),
    op(
        c(
            "Target",
            "Objetivo",
            H_BASICO,
            Largo,
            "A quién se le puede lanzar.",
        ),
        &[
            ("1", "Usuario"),
            ("2", "NPC"),
            ("3", "Usuario y NPC"),
            ("4", "Terreno"),
        ],
    ),
    rango(
        c(
            "ManaRequerido",
            "Maná necesario",
            H_COSTO,
            Entero,
            "Maná que gasta.",
        ),
        0.0,
        32767.0,
    ),
    rango(
        c(
            "StaRequerido",
            "Energía necesaria",
            H_COSTO,
            Entero,
            "Energía (stamina) que gasta.",
        ),
        0.0,
        32767.0,
    ),
    rango(
        c(
            "MinSkill",
            "Skill de magia mínima",
            H_COSTO,
            Entero,
            "Skill de Magia necesaria para lanzarlo (0 a 100: con más nadie podría lanzarlo).",
        ),
        0.0,
        100.0,
    ),
    c(
        "NeedStaff",
        "Necesita báculo",
        H_COSTO,
        Entero,
        "Poder de báculo necesario (0 = no necesita).",
    ),
    c(
        "NeedAnillo",
        "Necesita anillo",
        H_COSTO,
        Entero,
        "Anillo necesario (0 = no necesita).",
    ),
    c(
        "StaffAffected",
        "Lo afecta el báculo",
        H_COSTO,
        SiNo,
        "1 = el báculo aumenta su daño.",
    ),
    op(
        c("SubeHP", "Vida", H_EFECTO, Byte, "1 = cura, 2 = hace daño."),
        SUBE,
    ),
    c(
        "MinHP",
        "Vida: mínimo",
        H_EFECTO,
        Entero,
        "Daño/curación mínima.",
    ),
    c(
        "MaxHP",
        "Vida: máximo",
        H_EFECTO,
        Entero,
        "Daño/curación máxima.",
    ),
    op(c("SubeMana", "Maná", H_EFECTO, Byte, ""), SUBE),
    c("MinMana", "Maná: mínimo", H_EFECTO, Entero, ""),
    c("MaxMana", "Maná: máximo", H_EFECTO, Entero, ""),
    op(c("SubeSta", "Energía", H_EFECTO, Byte, ""), SUBE),
    c("MinSta", "Energía: mínimo", H_EFECTO, Entero, ""),
    c("MaxSta", "Energía: máximo", H_EFECTO, Entero, ""),
    op(c("SubeHam", "Hambre", H_EFECTO, Byte, ""), SUBE),
    c("MinHam", "Hambre: mínimo", H_EFECTO, Entero, ""),
    c("MaxHam", "Hambre: máximo", H_EFECTO, Entero, ""),
    op(c("SubeSed", "Sed", H_EFECTO, Byte, ""), SUBE),
    c("MinSed", "Sed: mínimo", H_EFECTO, Entero, ""),
    c("MaxSed", "Sed: máximo", H_EFECTO, Entero, ""),
    op(c("SubeAG", "Agilidad", H_EFECTO, Byte, ""), SUBE),
    c("MinAG", "Agilidad: mínimo", H_EFECTO, Entero, ""),
    c("MaxAG", "Agilidad: máximo", H_EFECTO, Entero, ""),
    op(c("SubeFU", "Fuerza", H_EFECTO, Byte, ""), SUBE),
    c("MinFU", "Fuerza: mínimo", H_EFECTO, Entero, ""),
    c("MaxFU", "Fuerza: máximo", H_EFECTO, Entero, ""),
    op(c("SubeCA", "Carisma", H_EFECTO, Byte, ""), SUBE),
    c("MinCA", "Carisma: mínimo", H_EFECTO, Entero, ""),
    c("MaxCA", "Carisma: máximo", H_EFECTO, Entero, ""),
    c(
        "Invisibilidad",
        "Invisibilidad",
        H_ESTADO,
        SiNo,
        "1 = vuelve invisible.",
    ),
    c("Paraliza", "Paraliza", H_ESTADO, SiNo, ""),
    c("Inmoviliza", "Inmoviliza", H_ESTADO, SiNo, ""),
    c("RemoverParalisis", "Quita parálisis", H_ESTADO, SiNo, ""),
    c("RemoverEstupidez", "Quita estupidez", H_ESTADO, SiNo, ""),
    c(
        "RemueveInvisibilidadParcial",
        "Quita invisibilidad parcial",
        H_ESTADO,
        SiNo,
        "",
    ),
    c("CuraVeneno", "Cura veneno", H_ESTADO, SiNo, ""),
    c("Envenena", "Envenena", H_ESTADO, SiNo, ""),
    c("Maldicion", "Maldición", H_ESTADO, SiNo, ""),
    c("RemoverMaldicion", "Quita maldición", H_ESTADO, SiNo, ""),
    c("Bendicion", "Bendición", H_ESTADO, SiNo, ""),
    c("Revivir", "Revive", H_ESTADO, SiNo, ""),
    c("Ceguera", "Ceguera", H_ESTADO, SiNo, ""),
    c("Estupidez", "Estupidez", H_ESTADO, SiNo, ""),
    c(
        "Mimetiza",
        "Mimetiza",
        H_ESTADO,
        SiNo,
        "1 = el lanzador toma la apariencia del objetivo.",
    ),
    c("Invoca", "Invoca", H_INVOCA, SiNo, "1 = invoca criaturas."),
    c(
        "NumNpc",
        "NPC que invoca",
        H_INVOCA,
        Npc,
        "Número de NPC (NPCs.dat).",
    ),
    rango(
        c(
            "Cant",
            "Cantidad",
            H_INVOCA,
            Entero,
            "Cuántas criaturas invoca (sin esto no aparece nada, pero el hechizo cobra el maná).",
        ),
        0.0,
        3.0,
    ),
    c(
        "IndiceDeItem",
        "Objeto que materializa",
        H_INVOCA,
        Obj,
        "Tipo 7: número de objeto (obj.dat) que aparece en la baldosa elegida.",
    ),
    c(
        "TeleportMap",
        "Portal: mapa",
        H_INVOCA,
        Entero,
        "Tipo 5 (Portal planar): mapa adonde lleva el portal (sin esto, Intermundia: mapa 49).",
    ),
    rango(
        c("TeleportX", "Portal: x", H_INVOCA, Entero, "Tipo 5: x del destino (1 a 100)."),
        0.0,
        100.0,
    ),
    rango(
        c("TeleportY", "Portal: y", H_INVOCA, Entero, "Tipo 5: y del destino (1 a 100)."),
        0.0,
        100.0,
    ),
    c(
        "HechizoDeArea",
        "De área",
        H_ESTADO,
        SiNo,
        "1 = afecta a todos alrededor del objetivo (con [compat] hechizos_v09).",
    ),
    rango(
        c(
            "AreaEfecto",
            "Diámetro del área",
            H_ESTADO,
            Byte,
            "Hechizos de área: diámetro en baldosas (3 = un cuadrado de 3x3).",
        ),
        0.0,
        20.0,
    ),
    c("Sanacion", "Sanación", H_ESTADO, SiNo, "1 = además de curar quita veneno, parálisis, ceguera y estupidez."),
    c("Resucita", "Resucita completo", H_ESTADO, SiNo, "1 = revive con maná, energía, hambre y sed llenos (con Revivir=1)."),
    c("Metamorfosis", "Metamorfosis", H_ESTADO, SiNo, "1 = cambia el cuerpo del objetivo por Body/Head un rato."),
    c("Body", "Metamorfosis: cuerpo", H_ESTADO, Entero, "Número de cuerpo (personajes.ind) de la metamorfosis."),
    c("Head", "Metamorfosis: cabeza", H_ESTADO, Entero, "Número de cabeza (0 = sin cabeza)."),
    c("Desencantar", "Desencantar", H_ESTADO, SiNo, "1 = quita ceguera, estupidez, parálisis, veneno y la metamorfosis."),
    c("InvisibilidadArcana", "Invisibilidad arcana", H_ESTADO, SiNo, "Con Invisibilidad=1: la de los magos, dura el doble y no se rompe al lanzar hechizos ([compat] invisibilidad_arcana)."),
    c("AutoLanzar", "Se lanza solo", H_ESTADO, SiNo, "1 = se lanza sobre uno mismo apenas se elige, sin pedir objetivo ([compat] invisibilidad_arcana)."),
    c("Reemplaza", "Reemplaza a", H_ESTADO, Texto, "Números de hechizo separados por comas: no se aprende si ya se sabe uno que lo reemplaza, y con el libro lleno ocupa el lugar de uno de éstos (escalones de caza, D-432, D-446)."),
    c("ManaClase", "Maná de cada clase", H_COSTO, Texto, "Lo que le cuesta a cada clase, si no es el maná necesario: clase:maná separados por comas (2:450,18:395). Las clases van por número (1 Clérigo, 2 Mago, 4 Asesino, 6 Bardo, 7 Druida, 9 Paladín, 18 Nigromante; D-615)."),
    c("DuracionMs", "Duración (ms)", H_ESTADO, Largo, "Cuánto paraliza o inmoviliza, en milisegundos (vacío = IntervaloParalizado de Server.ini; D-523)."),
    c("DuracionNpcMs", "Duración en criaturas (ms)", H_ESTADO, Largo, "Lo mismo cuando le cae a una criatura. Nunca pasa de `paralisis_criaturas_segundos` (60; D-578)."),
    rango(c("EsperaAreaMs", "Espera de los de área (ms)", H_COSTO, Largo, "Sólo si daña en área: cuánto hay que esperar, después de lanzarlo, para lanzar otro que dañe en área (D-637)."), 0.0, 600_000.0),
    c("NivelMaximo", "Nivel máximo", H_ESTADO, Byte, "Último nivel que lo puede lanzar (0 = cualquiera; D-523)."),
    rango(c("EsperaMs", "Espera para volver a usarla (ms)", H_HABILIDAD, Largo, "Mayor que 0: es una habilidad. Se usa sobre uno mismo (AutoLanzar=1, Target=1), no gasta maná ni pide Magia y la puede aprender una clase sin maná. Entre una habilidad y otra pasan además 10 segundos."), 0.0, 600_000.0),
    rango(c("EfectoMs", "Cuánto dura (ms)", H_HABILIDAD, Largo, "Lo que duran los cambios de golpe, defensa, esquiva, robo de vida y aciertos. Hasta 6000, así nunca hay dos juntas."), 0.0, 600_000.0),
    rango(c("VidaPct", "Cuesta vida (%)", H_HABILIDAD, Entero, "Parte de la vida máxima que gasta. Nunca mata: hay que tener más que eso."), 0.0, 90.0),
    rango(c("EnergiaPct", "Cuesta energía (%)", H_HABILIDAD, Entero, "Parte de la energía máxima que gasta. No va en «Energía necesaria», que son puntos."), 0.0, 100.0),
    rango(c("GolpePct", "Cambia el golpe (%)", H_HABILIDAD, Entero, "Cuánto más daño hacen las armas (negativo: cuánto menos). La suba vale la tercera parte contra criaturas."), -90.0, 100.0),
    rango(c("DefensaPct", "Cambia la defensa (%)", H_HABILIDAD, Entero, "Cuánto menos daño se recibe de golpes y hechizos (negativo: cuánto más)."), -90.0, 90.0),
    c("Aciertos", "Ataques que no fallan", H_HABILIDAD, Byte, "Cuántos de los próximos ataques no fallan. Lo que no se usa mientras dura se pierde."),
    rango(c("EsquivaPct", "Esquiva (puntos)", H_HABILIDAD, Entero, "Cuántos puntos pierde la puntería de los que le tiran golpes o flechas. No sirve contra hechizos."), 0.0, 100.0),
    rango(c("RoboVidaPct", "Devuelve vida al pegar (%)", H_HABILIDAD, Entero, "Parte del daño hecho con el arma que vuelve en vida."), 0.0, 100.0),
    rango(c("CuraPct", "Cura en el acto (%)", H_HABILIDAD, Entero, "Parte de la vida máxima que cura al usarla."), 0.0, 100.0),
    rango(c("PausaMs", "Sin que lo paralicen de nuevo (ms)", H_HABILIDAD, Largo, "Con RemoverParalisis=1: cuánto tiempo no lo pueden volver a paralizar."), 0.0, 600_000.0),
    c("WAV", "Sonido", H_GRAF, Entero, "Número de .wav."),
    c("FXgrh", "Efecto visual", H_GRAF, Entero, "Número de FX."),
    c("Loops", "Repeticiones del efecto", H_GRAF, Byte, ""),
    c(
        "Particle",
        "Partícula",
        H_GRAF,
        Entero,
        "Número de partícula.",
    ),
    c(
        "HechizeroMsg",
        "Mensaje al lanzador",
        H_MSG,
        Texto,
        "Ej.: \"Has curado a\" + nombre.",
    ),
    c("TargetMsg", "Mensaje al objetivo", H_MSG, Texto, ""),
    c(
        "PropioMsg",
        "Mensaje al lanzárselo a uno mismo",
        H_MSG,
        Texto,
        "",
    ),
];

/// `true` si `clave` coincide con el patrón (`#` = uno o más dígitos), sin distinguir mayúsculas.
pub fn coincide(patron: &str, clave: &str) -> bool {
    let p = vb6compat::strings::ucase(patron);
    let k = vb6compat::strings::ucase(clave);
    match p.strip_suffix('#') {
        Some(pre) => {
            k.len() > pre.len()
                && k.starts_with(pre)
                && k[pre.len()..].chars().all(|c| c.is_ascii_digit())
        }
        None => p == k,
    }
}

/// Busca la definición de una clave en una tabla.
pub fn buscar<'a>(tabla: &'a [Campo], clave: &str) -> Option<&'a Campo> {
    tabla.iter().find(|c| coincide(c.clave, clave))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patrones() {
        assert!(coincide("Obj#", "OBJ12"));
        assert!(coincide("Obj#", "obj1"));
        assert!(!coincide("Obj#", "ObjVendido1"));
        assert!(coincide("ObjVendido#", "ObjVendido1"));
        assert!(!coincide("Obj#", "Obj"));
        assert!(coincide("MaxHP", "maxhp"));
        assert_eq!(buscar(NPC, "snd2").unwrap().etiqueta, "Sonido");
        assert_eq!(buscar(OBJ, "apuñala").unwrap().tipo, Tipo::SiNo);
    }
}
