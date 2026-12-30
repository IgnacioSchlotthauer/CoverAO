//! Fichas por tipo de objeto: qué claves de `obj.dat` usa el servidor para cada `ObjType`
//! (y `SubTipo` en las armaduras), cuáles son obligatorias, qué hace el tipo en el juego y con
//! qué valores arranca un objeto nuevo de ese tipo.
//!
//! Sacado de cómo carga los objetos `ao-data/src/objs.rs` (`LoadOBJData`: algunas claves se leen
//! sólo para ciertos tipos) y de cómo los usa `ao-game` (`inv.rs`: `EquiparInvItem`,
//! `UseInvItem`, `Desequipar`; `combate.rs`; `hechizos.rs`; `trabajo.rs`). D-130.

use serde::Serialize;

/// Una clave que usa un tipo de objeto.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct ClaveFicha {
    pub clave: &'static str,
    /// `"obligatorio"` (sin esto el objeto no funciona o rompe algo), `"recomendado"` u
    /// `"opcional"`.
    pub req: &'static str,
    /// Qué hace en este tipo (vacío = la ayuda general del campo).
    pub nota: &'static str,
}

const fn ob(clave: &'static str, nota: &'static str) -> ClaveFicha {
    ClaveFicha { clave, req: "obligatorio", nota }
}
const fn re(clave: &'static str, nota: &'static str) -> ClaveFicha {
    ClaveFicha { clave, req: "recomendado", nota }
}
const fn op(clave: &'static str, nota: &'static str) -> ClaveFicha {
    ClaveFicha { clave, req: "opcional", nota }
}

/// Qué tan bien funciona un objeto nuevo de este tipo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Soporte {
    /// Un objeto nuevo de este tipo funciona solo, con lo que se pone en la ficha.
    Completo,
    /// Funciona, pero con límites (ver la explicación).
    Parcial,
    /// El juego no hace nada con este tipo, o lo reconoce por un número fijo de objeto.
    Ninguno,
    /// Objeto del mapa (árbol, puerta, yacimiento...): se pone con el editor de mapas.
    Mapa,
}

/// Qué gráfico de "equipado" usa (para la vista previa del editor).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Equipado {
    Nada,
    /// `Anim` = número de `Init/armas.dat`.
    Arma,
    /// `Anim` = número de `Init/Cascos.ind`.
    Casco,
    /// `Anim` = número de `Init/escudos.dat`.
    Escudo,
    /// `NumRopaje` = número de `Init/personajes.ind`.
    Ropaje,
}

#[derive(Debug, Clone, Serialize)]
pub struct Ficha {
    /// `"2"`, `"3"`, `"3-1"` (casco), `"3-2"` (escudo)...
    pub id: &'static str,
    pub tipo: i32,
    /// Sólo para las armaduras (0 cuerpo, 1 casco, 2 escudo).
    pub subtipo: Option<u8>,
    pub nombre: &'static str,
    pub explicacion: &'static str,
    pub soporte: Soporte,
    pub equipado: Equipado,
    /// Claves propias del tipo (además de [`COMUNES`]).
    pub claves: &'static [ClaveFicha],
    /// Valores con los que arranca un objeto nuevo de este tipo (además de `Name`).
    pub plantilla: &'static [(&'static str, &'static str)],
    /// Objeto del juego que sirve de ejemplo.
    pub ejemplo: i32,
}

/// Claves que usan todos los objetos que se llevan en el inventario.
pub const COMUNES: &[ClaveFicha] = &[
    ob("Name", "Nombre que ve el jugador."),
    ob("ObjType", ""),
    ob("GrhIndex", "Ícono en el inventario y en el piso. Sin ícono el objeto no se ve."),
    re("Valor", "Precio en los comerciantes (los NPC le pagan al jugador una parte al comprárselo)."),
    op("Texto", "Descripción que muestra el cliente nuevo al pasar el mouse."),
    op("MinELV", "Nivel mínimo para usarlo o equiparlo."),
    op("Newbie", "1 = sólo lo pueden usar los newbies (y se pierde al dejar de serlo)."),
    op("NoSeCae", "1 = no se cae al morir."),
    op("Crucial", ""),
];

/// Clases prohibidas: `CP1`, `CP2`... (se leen en orden hasta la primera que falta).
const CP: ClaveFicha = op("CP#", "Clases que NO lo pueden usar.");
const FAC_REAL: ClaveFicha = op("Real", "1 = sólo miembros de la Armada Real.");
const FAC_CAOS: ClaveFicha = op("Caos", "1 = sólo miembros de la Legión del Caos.");
const FAC_MIL: ClaveFicha = op("Milicia", "1 = sólo milicianos.");
const HERRERIA: [ClaveFicha; 4] = [
    op("SkHerreria", "Para que lo fabrique el herrero (además hay que ponerlo en ArmasHerrero.dat o ArmadurasHerrero.dat)."),
    op("LingH", "Lingotes de hierro para fabricarlo."),
    op("LingP", "Lingotes de plata."),
    op("LingO", "Lingotes de oro."),
];
const SASTRERIA: [ClaveFicha; 4] = [
    op("SkSastreria", "Para que se cosa con el costurero (además hay que ponerlo en ObjSastre.dat)."),
    op("PielLobo", "Pieles de lobo para coserlo."),
    op("PielOsoPardo", "Pieles de oso pardo."),
    op("PielOsoPolar", "Pieles de oso polar."),
];
const CARPINTERIA: [ClaveFicha; 2] = [
    op("SkCarpinteria", "Para que lo fabrique el carpintero (además hay que ponerlo en ObjCarpintero.dat)."),
    op("Madera", "Leña que hace falta."),
];

pub static FICHAS: &[Ficha] = &[
    Ficha {
        id: "2",
        tipo: 2,
        subtipo: None,
        nombre: "Arma",
        explicacion: "Se equipa en la mano. Cuerpo a cuerpo usa la skill «Combate con armas» y el modificador de daño con armas de la clase; con «Es de proyectiles» = 1 (arcos) usa «Proyectiles» y, si además «Usa munición» = 1, necesita flechas equipadas. «Apuñala» = 1 permite apuñalar (skill Apuñalar). Los báculos son armas con «Poder de báculo». Con «Subtipo» = 5 es arrojadiza (se tira a distancia y se gasta). Herramientas: las originales el juego las reconoce por su número; un objeto nuevo funciona como hacha, piquete, caña, red, martillo, serrucho, tijeras, olla o costurero si tiene «Es herramienta» (Herramienta=) y [compat] herramientas_por_propiedad está encendido.",
        soporte: Soporte::Completo,
        equipado: Equipado::Arma,
        claves: &[
            ob("MinHIT", "Daño mínimo del golpe."),
            ob("MaxHIT", "Daño máximo del golpe."),
            re("Anim", "Arma que se ve en la mano (número de armas.dat). Sin esto no se ve el arma."),
            op("Apuñala", ""),
            op("Envenena", ""),
            op("Proyectil", "1 = arma a distancia (arco)."),
            op("Municiones", "1 = necesita flechas equipadas."),
            op("StaffPower", ""),
            op("CuantoAumento", ""),
            op("CuantoAumenta", ""),
            op("Refuerzo", ""),
            op("SubTipo", "5 = arma arrojadiza (dagas arrojadizas): se tira con clic a distancia, gasta una de la pila y usa la skill Armas arrojadizas."),
            op("Herramienta", "Herramienta de trabajo (1 hacha, 2 piquete, 3 caña, 4 red, 5 martillo, 6 serrucho, 7 tijeras, 8 olla, 9 costurero). Ponele MinHIT/MaxHIT bajos."),
            CP,
            FAC_REAL,
            FAC_CAOS,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
            CARPINTERIA[0], CARPINTERIA[1],
        ],
        plantilla: &[("GrhIndex", "504"), ("ObjType", "2"), ("MinHIT", "4"), ("MaxHIT", "8"), ("Anim", "1"), ("Valor", "350"), ("Crucial", "1")],
        ejemplo: 2,
    },
    Ficha {
        id: "3",
        tipo: 3,
        subtipo: Some(0),
        nombre: "Armadura / ropa",
        explicacion: "Se viste en el cuerpo: cambia el cuerpo del personaje por el «Ropaje» y su defensa resta daño de los golpes (en el torso y las piernas; el escudo suma su defensa a la de la armadura). Se revisan clase, sexo, raza y facción. Razas: con «Razas» = 0 y «Para razas bajas» = 0 sólo la usan humanos, elfos, drows y orcos; para enanos y gnomos poné «Para razas bajas» = 1.",
        soporte: Soporte::Completo,
        equipado: Equipado::Ropaje,
        claves: &[
            ob("NumRopaje", "Cuerpo que se ve al vestirla (personajes.ind). Con 0 el personaje queda invisible."),
            re("MINDEF", "Defensa mínima."),
            re("MAXDEF", "Defensa máxima."),
            op("SubTipo", "0 (o sin poner) = armadura de cuerpo."),
            op("RazaTipo", ""),
            op("RazaEnana", ""),
            op("Mujer", ""),
            op("Hombre", ""),
            CP,
            FAC_REAL,
            FAC_CAOS,
            FAC_MIL,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
            SASTRERIA[0], SASTRERIA[1], SASTRERIA[2], SASTRERIA[3],
        ],
        plantilla: &[("GrhIndex", "605"), ("NumRopaje", "45"), ("ObjType", "3"), ("MINDEF", "10"), ("MAXDEF", "15"), ("Valor", "1000"), ("Crucial", "1")],
        ejemplo: 195,
    },
    Ficha {
        id: "3-1",
        tipo: 3,
        subtipo: Some(1),
        nombre: "Casco",
        explicacion: "Tipo 3 con «Subtipo» = 1. Se pone en la cabeza: su defensa resta daño de los golpes a la cabeza y su defensa mágica resta daño de los hechizos. Sólo se revisa la clase (no sexo, raza ni facción).",
        soporte: Soporte::Completo,
        equipado: Equipado::Casco,
        claves: &[
            ob("SubTipo", "1 = casco."),
            re("Anim", "Casco que se ve en la cabeza (número de Cascos.ind)."),
            re("MINDEF", "Defensa mínima (golpes a la cabeza)."),
            re("MAXDEF", "Defensa máxima."),
            op("DefensaMagicaMin", ""),
            op("DefensaMagicaMax", ""),
            CP,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
            SASTRERIA[0], SASTRERIA[1], SASTRERIA[2], SASTRERIA[3],
        ],
        plantilla: &[("Anim", "1"), ("GrhIndex", "559"), ("ObjType", "3"), ("SubTipo", "1"), ("MINDEF", "5"), ("MAXDEF", "10"), ("Valor", "4000"), ("Crucial", "1")],
        ejemplo: 132,
    },
    Ficha {
        id: "3-2",
        tipo: 3,
        subtipo: Some(2),
        nombre: "Escudo",
        explicacion: "Tipo 3 con «Subtipo» = 2. Se lleva en la otra mano: su defensa se suma a la de la armadura y permite bloquear golpes (skill Defensa con escudos). Se revisan clase y facción.",
        soporte: Soporte::Completo,
        equipado: Equipado::Escudo,
        claves: &[
            ob("SubTipo", "2 = escudo."),
            re("Anim", "Escudo que se ve en la mano (número de escudos.dat)."),
            re("MINDEF", "Defensa mínima."),
            re("MAXDEF", "Defensa máxima."),
            CP,
            FAC_REAL,
            FAC_CAOS,
            FAC_MIL,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
        ],
        plantilla: &[("Anim", "6"), ("GrhIndex", "712"), ("ObjType", "3"), ("SubTipo", "2"), ("MINDEF", "2"), ("MAXDEF", "2"), ("Valor", "300"), ("Crucial", "1")],
        ejemplo: 404,
    },
    Ficha {
        id: "11",
        tipo: 11,
        subtipo: None,
        nombre: "Poción",
        explicacion: "Se toma con doble clic y se gasta. Lo que hace depende de «Tipo de poción»: agilidad y fuerza suben el atributo entre el mínimo y el máximo durante «Duración del efecto» (como mucho al doble del original); vida cura entre el mínimo y el máximo; maná repone una cantidad fija según el maná máximo y el nivel (no usa mínimo/máximo); las demás curan un estado. Hay que esperar un poco entre poción y poción.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[
            ob("TipoPocion", ""),
            ob("MinModificador", "Agilidad, fuerza y vida: cuánto sube como mínimo."),
            ob("MaxModificador", "Agilidad, fuerza y vida: cuánto sube como máximo."),
            ob("DuracionEfecto", "Agilidad y fuerza: cuánto dura."),
            op("SkPociones", "Para que se prepare con la olla de alquimia (además hay que ponerla en ObjDruida.dat)."),
            op("Raices", "Raíces que gasta prepararla."),
        ],
        plantilla: &[("GrhIndex", "542"), ("ObjType", "11"), ("TipoPocion", "3"), ("MinModificador", "30"), ("MaxModificador", "30"), ("Valor", "20"), ("Crucial", "1")],
        ejemplo: 38,
    },
    Ficha {
        id: "50",
        tipo: 50,
        subtipo: None,
        nombre: "Poción de invisibilidad",
        explicacion: "Al tomarla el personaje se vuelve invisible hasta que cambia de mapa. No tiene más claves.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[],
        plantilla: &[("GrhIndex", "891"), ("ObjType", "50"), ("Valor", "1000")],
        ejemplo: 1096,
    },
    Ficha {
        id: "1",
        tipo: 1,
        subtipo: None,
        nombre: "Comida",
        explicacion: "Se come con doble clic, se gasta y quita hambre.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[ob("MinHam", "Cuánta hambre quita (el máximo de la barra es 100).")],
        plantilla: &[("GrhIndex", "506"), ("ObjType", "1"), ("MinHam", "10"), ("Valor", "2"), ("Crucial", "1")],
        ejemplo: 1,
    },
    Ficha {
        id: "13",
        tipo: 13,
        subtipo: None,
        nombre: "Bebida",
        explicacion: "Se toma con doble clic, se gasta y quita la sed.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[ob("MinAgu", "Cuánta sed quita (el máximo de la barra es 100).")],
        plantilla: &[("GrhIndex", "537"), ("ObjType", "13"), ("MinAgu", "30"), ("Valor", "3"), ("Crucial", "1")],
        ejemplo: 43,
    },
    Ficha {
        id: "24",
        tipo: 24,
        subtipo: None,
        nombre: "Pergamino de hechizo",
        explicacion: "Al usarlo el personaje aprende el hechizo (si tiene maná o es una habilidad, no tiene hambre ni sed y le queda lugar) y el pergamino se gasta.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[ob("HechizoIndex", "Número del hechizo (Hechizos.dat) que enseña."), CP],
        plantilla: &[("GrhIndex", "26025"), ("ObjType", "24"), ("HechizoIndex", "2"), ("Valor", "100"), ("Crucial", "1")],
        ejemplo: 199,
    },
    Ficha {
        id: "32",
        tipo: 32,
        subtipo: None,
        nombre: "Flechas (munición)",
        explicacion: "Se equipan y las gastan los arcos con «Usa munición» = 1: su daño se suma al del arco. Se revisa la clase.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[
            ob("MinHIT", "Daño mínimo que suma al arco."),
            ob("MaxHIT", "Daño máximo que suma al arco."),
            op("Envenena", ""),
            op("Paraliza", ""),
            op("Quema", ""),
            op("ProbEfecto", ""),
            op("DuracionEfecto", "Flechas que queman o paralizan: en milisegundos (3000 = 3 segundos)."),
            CP,
            CARPINTERIA[0], CARPINTERIA[1],
        ],
        plantilla: &[("GrhIndex", "752"), ("ObjType", "32"), ("MinHIT", "4"), ("MaxHIT", "6"), ("Valor", "1")],
        ejemplo: 480,
    },
    Ficha {
        id: "46",
        tipo: 46,
        subtipo: None,
        nombre: "Nudillos (artes marciales)",
        explicacion: "Se equipan en vez de un arma: suben el daño a las piñas (skill Artes marciales). Se revisa la clase.",
        soporte: Soporte::Completo,
        equipado: Equipado::Arma,
        claves: &[
            ob("MinHIT", ""),
            ob("MaxHIT", ""),
            op("Anim", "Lo que se ve en la mano (número de armas.dat)."),
            CP,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
        ],
        plantilla: &[("GrhIndex", "25678"), ("ObjType", "46"), ("MinHIT", "1"), ("MaxHIT", "8"), ("Valor", "4000"), ("Crucial", "1")],
        ejemplo: 1331,
    },
    Ficha {
        id: "18",
        tipo: 18,
        subtipo: None,
        nombre: "Anillo",
        explicacion: "Se equipa (uno por vez). Su defensa mágica resta daño de los hechizos que te tiran. Un anillo con defensa mágica 0 cuenta como «guantes de hurto» para los ladrones. Los anillos con efectos especiales (laúd, flauta, súper anillo) el juego los reconoce por su número fijo: uno nuevo no los copia. Se revisa la clase.",
        soporte: Soporte::Parcial,
        equipado: Equipado::Nada,
        claves: &[
            re("DefensaMagicaMin", ""),
            re("DefensaMagicaMax", ""),
            CP,
            HERRERIA[0], HERRERIA[1], HERRERIA[2], HERRERIA[3],
        ],
        plantilla: &[("GrhIndex", "895"), ("ObjType", "18"), ("DefensaMagicaMin", "2"), ("DefensaMagicaMax", "5"), ("Valor", "5000"), ("Crucial", "1")],
        ejemplo: 670,
    },
    Ficha {
        id: "44",
        tipo: 44,
        subtipo: None,
        nombre: "Montura",
        explicacion: "Se usa con doble clic para montar y desmontar: el personaje toma el cuerpo del «Ropaje» y su defensa ayuda contra otros jugadores. Se revisan clase, raza y Equitación («Skill mínima»). Lo que corre depende del cuerpo: la tabla está en ao-protocol/src/cuerpos.rs, con tres niveles (docs-migracion/MONTURAS.md).",
        soporte: Soporte::Parcial,
        equipado: Equipado::Ropaje,
        claves: &[
            ob("NumRopaje", "Cuerpo del personaje montado (personajes.ind)."),
            re("MINDEF", "Defensa contra jugadores mientras está montado."),
            re("MAXDEF", ""),
            op("RazaTipo", "1 = altos, 2 = bajos, 3 = orcos (los cuerpos de montura son distintos para cada tamaño)."),
            op("RazaEnana", ""),
            CP,
        ],
        plantilla: &[("GrhIndex", "30094"), ("NumRopaje", "416"), ("ObjType", "44"), ("MINDEF", "15"), ("MAXDEF", "15"), ("RazaTipo", "1"), ("Valor", "280000"), ("NoSeCae", "1"), ("Crucial", "1")],
        ejemplo: 1342,
    },
    Ficha {
        id: "31",
        tipo: 31,
        subtipo: None,
        nombre: "Barco",
        explicacion: "Se usa al lado del agua para navegar. La skill «Navegación» tiene que llegar a «Skill mínima» (los pescadores necesitan menos). El daño y la defensa cuentan al pelear navegando.",
        soporte: Soporte::Completo,
        equipado: Equipado::Ropaje,
        claves: &[
            re("NumRopaje", "Cuerpo del barco."),
            re("MinSkill", "Navegación necesaria."),
            op("MinHIT", ""),
            op("MaxHIT", ""),
            op("MINDEF", ""),
            op("MAXDEF", ""),
            CARPINTERIA[0], CARPINTERIA[1],
        ],
        plantilla: &[("GrhIndex", "749"), ("ObjType", "31"), ("NumRopaje", "84"), ("MinSkill", "40"), ("MinHIT", "15"), ("MaxHIT", "15"), ("MINDEF", "15"), ("MAXDEF", "15"), ("Valor", "5000")],
        ejemplo: 879,
    },
    Ficha {
        id: "36",
        tipo: 36,
        subtipo: None,
        nombre: "Pasaje",
        explicacion: "Lo vende un pirata (NPC tipo 7). Con el pasaje en el inventario, clic en el pirata y usarlo: te lleva al mapa y la posición del pasaje.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[
            re("Desde", "Mapa de la ciudad desde donde sale."),
            ob("Map", "Mapa de destino."),
            ob("X", "Posición X de destino."),
            ob("Y", "Posición Y de destino."),
        ],
        plantilla: &[("GrhIndex", "910"), ("ObjType", "36"), ("Desde", "1"), ("Map", "34"), ("X", "50"), ("Y", "50"), ("Valor", "500")],
        ejemplo: 593,
    },
    Ficha {
        id: "26",
        tipo: 26,
        subtipo: None,
        nombre: "Instrumento",
        explicacion: "Se usa para tocar música (suena uno de sus sonidos). Con Real o Caos = 1 es un cuerno de facción.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[re("SND1", "Sonido (número de .wav)."), op("SND2", ""), op("SND3", ""), FAC_REAL, FAC_CAOS, FAC_MIL],
        plantilla: &[("GrhIndex", "685"), ("ObjType", "26"), ("SND1", "49"), ("Valor", "100")],
        ejemplo: 469,
    },
    Ficha {
        id: "29",
        tipo: 29,
        subtipo: None,
        nombre: "Material (lingote, gema)",
        explicacion: "No se usa solo: sirve de material para fabricar o para vender. Se puede poner a la venta o como drop.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[],
        plantilla: &[("GrhIndex", "724"), ("ObjType", "29"), ("Valor", "10")],
        ejemplo: 386,
    },
    Ficha {
        id: "30",
        tipo: 30,
        subtipo: None,
        nombre: "Piel / trofeo",
        explicacion: "No se usa sola: típico drop de criaturas para vender. Las pieles de lobo (414), oso pardo (415) y oso polar (1145) son el material de la sastrería (claves PielLobo/PielOsoPardo/PielOsoPolar de la ropa).",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[],
        plantilla: &[("GrhIndex", "697"), ("ObjType", "30"), ("Valor", "10")],
        ejemplo: 414,
    },
    Ficha {
        id: "23",
        tipo: 23,
        subtipo: None,
        nombre: "Mineral",
        explicacion: "Se usa en una fragua para fundirlo en el lingote de «Lingote que da», con la skill «Skill mínima» de minería.",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[ob("LingoteIndex", "Objeto lingote que sale al fundirlo."), re("MinSkill", "Minería necesaria.")],
        plantilla: &[("GrhIndex", "604"), ("ObjType", "23"), ("LingoteIndex", "386"), ("MinSkill", "1"), ("Valor", "5")],
        ejemplo: 192,
    },
    Ficha {
        id: "9",
        tipo: 9,
        subtipo: None,
        nombre: "Llave",
        explicacion: "Abre y cierra las puertas con llave que tengan la misma «Clave».",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[ob("Clave", "Número que tiene que coincidir con el de la puerta.")],
        plantilla: &[("GrhIndex", "310"), ("ObjType", "9"), ("Clave", "1"), ("Valor", "1")],
        ejemplo: 1126,
    },
    Ficha {
        id: "12",
        tipo: 12,
        subtipo: None,
        nombre: "Libro",
        explicacion: "Se lee: muestra el «Texto».",
        soporte: Soporte::Completo,
        equipado: Equipado::Nada,
        claves: &[re("Texto", "Lo que dice el libro.")],
        plantilla: &[("GrhIndex", "539"), ("ObjType", "12"), ("Valor", "10")],
        ejemplo: 41,
    },
];

/// La ficha de un tipo (y subtipo en las armaduras).
pub fn ficha_de(tipo: i32, subtipo: u8) -> Option<&'static Ficha> {
    if tipo == 3 {
        let sub = if subtipo <= 2 { subtipo } else { 0 };
        return FICHAS.iter().find(|f| f.tipo == 3 && f.subtipo == Some(sub));
    }
    FICHAS.iter().find(|f| f.tipo == tipo)
}

/// Ficha por su identificador (`"3-1"`).
pub fn ficha_por_id(id: &str) -> Option<&'static Ficha> {
    FICHAS.iter().find(|f| f.id == id)
}

/// Tipos que no sirven para un objeto nuevo y por qué.
pub const TIPOS_SIN_USO: &[(i32, &str)] = &[
    (16, "No se equipa: para un escudo usá el tipo 3 con Subtipo 2."),
    (17, "No se equipa: para un casco usá el tipo 3 con Subtipo 1."),
    (21, "El juego no hace nada con los ítems mágicos."),
    (47, "El juego no hace nada con este tipo."),
    (48, "El juego no hace nada con este tipo."),
    (49, "El juego no hace nada con este tipo."),
    (37, "El juego no hace nada con los mapas."),
    (38, "La runa siempre lleva a la misma ciudad (no se configura)."),
    (39, "Bolsa de oro: el juego no la usa como objeto propio."),
    (14, "Leña: el juego reconoce la leña por su número (58) para hacer fogatas."),
    (42, "Raíz: la alquimia reconoce la raíz por su número (888); se junta con las tijeras en los árboles."),
    (5, "Dinero: hay uno solo (las monedas de oro)."),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fichas_coherentes() {
        for f in FICHAS {
            // Cada ficha tiene ObjType en la plantilla y coincide con su tipo.
            let t = f.plantilla.iter().find(|(k, _)| *k == "ObjType").map(|x| x.1);
            assert_eq!(t, Some(f.tipo.to_string().as_str()), "{}", f.id);
            assert!(f.plantilla.iter().any(|(k, _)| *k == "GrhIndex"), "{}", f.id);
            // Las claves existen en la tabla de campos.
            for c in f.claves {
                assert!(crate::campos::buscar(crate::campos::OBJ, &c.clave.replace('#', "1")).is_some(), "{} {}", f.id, c.clave);
            }
        }
        assert_eq!(ficha_de(3, 1).unwrap().nombre, "Casco");
        assert_eq!(ficha_de(3, 0).unwrap().id, "3");
        assert_eq!(ficha_de(3, 9).unwrap().id, "3");
        assert!(ficha_de(4, 0).is_none());
    }
}
