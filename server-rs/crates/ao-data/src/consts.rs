//! Constantes y enums de `Declares.bas` y listas de nombres de `General.bas` (Sub Main).
//!
//! Los enums de VB6 son `Long` numéricos; se dejan como constantes para comparar con los
//! valores leídos de los archivos exactamente como el original (incluidos valores fuera de
//! rango y duplicados como `otRuna = otMapas = 38`).

/// Declares.bas:452-455
pub const X_MIN_MAP_SIZE: i16 = 1;
/// Declares.bas:452
pub const X_MAX_MAP_SIZE: i16 = 100;
/// Declares.bas:455
pub const Y_MIN_MAP_SIZE: i16 = 1;
/// Declares.bas:454
pub const Y_MAX_MAP_SIZE: i16 = 100;

/// Declares.bas:243
pub const MAXUSERHECHIZOS: u8 = 35;
/// Declares.bas:340
pub const NUMSKILLS: u8 = 27;
/// Declares.bas:344
pub const NUMATRIBUTOS: u8 = 5;
/// Declares.bas:348
pub const NUMCLASES: u8 = 18;
/// Declares.bas:352
pub const NUMRAZAS: u8 = 6;
/// Declares.bas:375
pub const MAXMASCOTAS: u8 = 3;
/// Declares.bas:169
pub const MAXMASCOTASENTRENADOR: u8 = 7;
/// Declares.bas:497
pub const MAX_INVENTORY_SLOTS: u8 = 25;
/// D-441: casillas del inventario de un NPC comerciante con más de 25 objetos en NPCs.dat
/// (`[compat] tiendas_de_50`). El cliente VB6 ya las tenía (`MAX_NPC_INVENTORY_SLOTS = 50`,
/// Cliente/Codigo/Modules/Declares.bas:164); el servidor VB6 se quedaba en 25.
pub const MAX_NPC_INVENTORY_SLOTS: u8 = 50;
/// D-550: casillas físicas de la bóveda: las 40 de siempre y dos pestañas más de 40, que se compran
/// en la tienda. El `.exe` viejo ve sólo las primeras 40.
pub const BOVEDA_SLOTS_TOTAL: u8 = 120;
/// D-439: casillas del inventario con el cliente nuevo (6×6). El `.exe` viejo sigue con 25.
pub const MAX_INVENTORY_SLOTS_NUEVO: u8 = 36;
/// D-439: casillas físicas de `Invent.Object`: las 36 del inventario y las 7 ranuras de
/// equipo ([`ranura_equipo`]).
pub const INVENTARIO_SLOTS_TOTAL: u8 = 43;
/// D-439: `FLAGORO` (tirar u ofrecer oro) del cliente nuevo con 36 casillas (el 26 es una
/// casilla de verdad).
pub const FLAGORO_NUEVO: u8 = INVENTARIO_SLOTS_TOTAL + 1;

/// D-439: ranuras de equipo fuera del inventario (cliente nuevo), como casillas 37..=43 de
/// `Invent.Object`. Lo equipado vive ahí con `Equipped = 1` y los `*EqpSlot` apuntan a la
/// ranura, así el combate, la defensa y la navegación no cambian.
pub mod ranura_equipo {
    /// Arma (o nudillos).
    pub const ARMA: u8 = 37;
    /// Armadura (vestimenta).
    pub const ARMADURA: u8 = 38;
    pub const CASCO: u8 = 39;
    pub const ESCUDO: u8 = 40;
    pub const BARCA: u8 = 41;
    pub const MONTURA: u8 = 42;
    pub const RUNA: u8 = 43;
    /// Primera y última ranura.
    pub const PRIMERA: u8 = ARMA;
    pub const ULTIMA: u8 = RUNA;
    /// Nombre para los mensajes y el cliente.
    pub fn nombre(r: u8) -> &'static str {
        match r {
            ARMA => "arma",
            ARMADURA => "armadura",
            CASCO => "casco",
            ESCUDO => "escudo",
            BARCA => "barca",
            MONTURA => "montura",
            RUNA => "runa",
            _ => "",
        }
    }
}
/// Declares.bas:912
pub const MAX_BANCOINVENTORY_SLOTS: u8 = 40;
/// Declares.bas:144
pub const LIMITE_NEWBIE: u8 = 12;

/// `PlayerType` (Declares.bas).
pub mod player_type {
    pub const USER: i32 = 0x1;
    pub const CONSEJERO: i32 = 0x2;
    pub const SEMI_DIOS: i32 = 0x4;
    pub const DIOS: i32 = 0x8;
    pub const ADMIN: i32 = 0x10;
    pub const ROLE_MASTER: i32 = 0x20;
    pub const CHAOS_COUNCIL: i32 = 0x40;
    pub const ROYAL_COUNCIL: i32 = 0x80;
}

/// `eClass`.
pub mod class {
    pub const CLERIGO: u8 = 1;
    pub const MAGO: u8 = 2;
    pub const GUERRERO: u8 = 3;
    pub const ASESINO: u8 = 4;
    pub const LADRON: u8 = 5;
    pub const BARDO: u8 = 6;
    pub const DRUIDA: u8 = 7;
    pub const GLADIADOR: u8 = 8;
    pub const PALADIN: u8 = 9;
    pub const CAZADOR: u8 = 10;
    pub const PESCADOR: u8 = 11;
    pub const HERRERO: u8 = 12;
    pub const LENADOR: u8 = 13;
    pub const MINERO: u8 = 14;
    pub const CARPINTERO: u8 = 15;
    pub const SASTRE: u8 = 16;
    pub const MERCENARIO: u8 = 17;
    pub const NIGROMANTE: u8 = 18;
}

/// `eRaza`.
pub mod race {
    pub const HUMANO: u8 = 1;
    pub const ELFO: u8 = 2;
    pub const DROW: u8 = 3;
    pub const GNOMO: u8 = 4;
    pub const ENANO: u8 = 5;
    pub const ORCO: u8 = 6;
}

/// `eGenero`.
pub mod gender {
    pub const HOMBRE: u8 = 1;
    pub const MUJER: u8 = 2;
}

/// `eHeading`.
pub mod heading {
    pub const NORTH: u8 = 1;
    pub const EAST: u8 = 2;
    pub const SOUTH: u8 = 3;
    pub const WEST: u8 = 4;
}

/// `eTrigger`.
pub mod trigger {
    pub const NADA: i16 = 0;
    pub const BAJOTECHO: i16 = 1;
    pub const TRIGGER_2: i16 = 2;
    pub const POSINVALIDA: i16 = 3;
    pub const ZONASEGURA: i16 = 4;
    pub const ANTIPIQUETE: i16 = 5;
    pub const ZONAPELEA: i16 = 6;
}

/// `eNPCType`.
pub mod npc_type {
    pub const COMUN: i16 = 0;
    pub const REVIVIDOR: i16 = 1;
    pub const GUARDIA_REAL: i16 = 2;
    pub const ENTRENADOR: i16 = 3;
    pub const BANQUERO: i16 = 4;
    pub const NOBLE: i16 = 5;
    pub const DRAGON: i16 = 6;
    pub const TIMBERO: i16 = 7;
    pub const GUARDIAS_CAOS: i16 = 8;
    pub const RESUCITADOR_NEWBIE: i16 = 9;
    pub const PIRATA: i16 = 10;
    pub const BOT: i16 = 11;
}

/// D-440: `Familia=` de `NPCs.dat` y `MataFamilia=` de `obj.dat` (claves de CoverAO; el VB6 no
/// las lee): a qué familia de criaturas pertenece un NPC y contra cuál pega más un arma o báculo
/// "cazador" (`[compat] armas_contra_familias`).
pub mod familia {
    pub const NINGUNA: u8 = 0;
    pub const DRAGON: u8 = 1;
    pub const DEMONIO: u8 = 2;
    pub const NO_MUERTO: u8 = 3;
    pub const GIGANTE: u8 = 4;

    /// Nombre de la clave (`Dragon`, `Demonio`, `NoMuerto`, `Gigante`, sin importar mayúsculas
    /// ni tildes) o su número; otra cosa ⇒ [`NINGUNA`].
    pub fn desde_texto(s: &str) -> u8 {
        let t: String = s
            .trim()
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-' && *c != '_')
            .map(|c| match c {
                'á' | 'Á' => 'a',
                'é' | 'É' => 'e',
                'í' | 'Í' => 'i',
                'ó' | 'Ó' => 'o',
                'ú' | 'Ú' => 'u',
                c => c.to_ascii_lowercase(),
            })
            .collect();
        match t.as_str() {
            "dragon" | "dragones" | "1" => DRAGON,
            "demonio" | "demonios" | "2" => DEMONIO,
            "nomuerto" | "nomuertos" | "3" => NO_MUERTO,
            "gigante" | "gigantes" | "4" => GIGANTE,
            _ => NINGUNA,
        }
    }

    /// Nombre para los mensajes y la ayuda de los objetos.
    pub fn nombre(f: u8) -> &'static str {
        match f {
            DRAGON => "dragones",
            DEMONIO => "demonios",
            NO_MUERTO => "no muertos",
            GIGANTE => "gigantes y gólems",
            _ => "",
        }
    }
}

/// `eSkill`.
pub mod skill {
    pub const TACTICAS: u8 = 1;
    pub const ARMAS: u8 = 2;
    pub const ARTES: u8 = 3;
    pub const APUNALAR: u8 = 4;
    pub const ARROJADIZAS: u8 = 5;
    pub const PROYECTILES: u8 = 6;
    pub const DEFENSA_ESCUDOS: u8 = 7;
    pub const MAGIA: u8 = 8;
    pub const RESISTENCIA: u8 = 9;
    pub const MEDITAR: u8 = 10;
    pub const OCULTARSE: u8 = 11;
    pub const DOMAR: u8 = 12;
    pub const MUSICA: u8 = 13;
    pub const ROBAR: u8 = 14;
    pub const COMERCIAR: u8 = 15;
    pub const SUPERVIVENCIA: u8 = 16;
    pub const LIDERAZGO: u8 = 17;
    pub const PESCA: u8 = 18;
    pub const MINERIA: u8 = 19;
    pub const TALAR: u8 = 20;
    pub const BOTANICA: u8 = 21;
    pub const HERRERIA: u8 = 22;
    pub const CARPINTERIA: u8 = 23;
    pub const ALQUIMIA: u8 = 24;
    pub const SASTRERIA: u8 = 25;
    pub const NAVEGACION: u8 = 26;
    pub const EQUITACION: u8 = 27;
}

/// `eAtributos`.
pub mod attr {
    pub const FUERZA: u8 = 1;
    pub const AGILIDAD: u8 = 2;
    pub const INTELIGENCIA: u8 = 3;
    pub const CARISMA: u8 = 4;
    pub const CONSTITUCION: u8 = 5;
}

/// `eOBJType` (Declares.bas). ⚠ `OT_RUNA` y `OT_MAPAS` valen ambos 38 en el original
/// (Declares.bas:539-541); acá `OT_MAPAS` pasa a 37, un número libre (D-081).
pub mod obj_type {
    pub const OT_USE_ONCE: i32 = 1;
    pub const OT_WEAPON: i32 = 2;
    pub const OT_ARMADURA: i32 = 3;
    pub const OT_ARBOLES: i32 = 4;
    pub const OT_GUITA: i32 = 5;
    pub const OT_PUERTAS: i32 = 6;
    pub const OT_CONTENEDORES: i32 = 7;
    pub const OT_CARTELES: i32 = 8;
    pub const OT_LLAVES: i32 = 9;
    pub const OT_FOROS: i32 = 10;
    pub const OT_POCIONES: i32 = 11;
    pub const OT_LIBROS: i32 = 12;
    pub const OT_BEBIDAS: i32 = 13;
    pub const OT_LENA: i32 = 14;
    pub const OT_FUEGO: i32 = 15;
    pub const OT_ESCUDO: i32 = 16;
    pub const OT_CASCO: i32 = 17;
    pub const OT_ANILLO: i32 = 18;
    pub const OT_TELEPORT: i32 = 19;
    pub const OT_MUEBLES: i32 = 20;
    pub const OT_ITEMS_MAGICOS: i32 = 21;
    pub const OT_YACIMIENTO: i32 = 22;
    pub const OT_MINERALES: i32 = 23;
    pub const OT_PERGAMINOS: i32 = 24;
    pub const OT_INSTRUMENTOS: i32 = 26;
    pub const OT_YUNQUE: i32 = 27;
    pub const OT_FRAGUA: i32 = 28;
    pub const OT_LINGOTES: i32 = 29;
    pub const OT_PIELES: i32 = 30;
    pub const OT_BARCOS: i32 = 31;
    pub const OT_FLECHAS: i32 = 32;
    pub const OT_BOTELLA_VACIA: i32 = 33;
    pub const OT_BOTELLA_LLENA: i32 = 34;
    pub const OT_MANCHAS: i32 = 35;
    pub const OT_PASAJES: i32 = 36;
    pub const OT_RUNA: i32 = 38;
    /// D-081: 38 en el VB6, igual que `otRuna`. Ningún código lo usa y ningún objeto de
    /// `obj.dat` es un mapa (los dos `ObjType=38`, 854 y 606, son runas), así que se le da el
    /// 37, libre, para que no se confunda con la runa.
    pub const OT_MAPAS: i32 = 37;
    pub const OT_BOLSAS: i32 = 39;
    pub const OT_POZOS: i32 = 40;
    pub const OT_ESPOSAS: i32 = 41;
    pub const OT_RAICES: i32 = 42;
    pub const OT_CADAVERES: i32 = 43;
    pub const OT_MONTURAS: i32 = 44;
    pub const OT_PUESTOS: i32 = 45;
    pub const OT_NUDILLOS: i32 = 46;
    pub const OT_ANILLOS: i32 = 47;
    pub const OT_CORREO: i32 = 48;
    pub const OT_REMUEVE: i32 = 49;
    pub const OT_POTS_INVI: i32 = 50;
    /// D-523: boleadoras (`InmovilizaMs`). No está en el VB6.
    pub const OT_BOLEADORAS: i32 = 52;
    /// D-641: Cofre de Pociones (`CofreMinimo`). No está en el VB6.
    pub const OT_COFRES: i32 = 53;
    pub const OT_CUALQUIERA: i32 = 1000;
}

/// `ListaClases` (General.bas:280-297), índice 1..=18.
pub const LISTA_CLASES: [&str; NUMCLASES as usize] = [
    "Clerigo",
    "Mago",
    "Guerrero",
    "Asesino",
    "Ladron",
    "Bardo",
    "Druida",
    "Gladiador",
    "Paladin",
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

/// `ListaRazas` (General.bas:273-278), índice 1..=6.
pub const LISTA_RAZAS: [&str; NUMRAZAS as usize] =
    ["Humano", "Elfo", "Drow", "Gnomo", "Enano", "Orco"];

/// `ListaAtributos` (General.bas:326-330), índice 1..=5.
pub const LISTA_ATRIBUTOS: [&str; NUMATRIBUTOS as usize] = [
    "Fuerza",
    "Agilidad",
    "Inteligencia",
    "Carisma",
    "Constitucion",
];

/// `SkillsNames` (General.bas:299-325), índice 1..=27.
pub const SKILLS_NAMES: [&str; NUMSKILLS as usize] = [
    "Tacticas de combate",
    "Combate con armas",
    "Artes Marciales",
    "Apuñalar",
    "Armas Arrojadizas",
    "Armas de proyectiles",
    "Defensa con escudos",
    "Magia",
    "Resistencia Magica",
    "Meditar",
    "Ocultarse",
    "Domar animales",
    "Musica",
    "Robar",
    "Comercio",
    "Supervivencia",
    "Liderazgo",
    "Pesca",
    "Mineria",
    "Talar arboles",
    "Botanica",
    "Herreria",
    "Carpinteria",
    "Alquimia",
    "Sastreria",
    "Navegacion",
    "Equitacion",
];

/// Nombre de clase por índice VB (1-based). Fuera de rango ⇒ `""`.
pub fn clase_nombre(i: u8) -> &'static str {
    LISTA_CLASES
        .get((i as usize).wrapping_sub(1))
        .copied()
        .unwrap_or("")
}

/// El nombre como se lee: en `LISTA_CLASES` están sin acentos, porque son claves de los datos.
pub fn clase_con_acento(i: u8) -> &'static str {
    match clase_nombre(i) {
        "Clerigo" => "Clérigo",
        "Ladron" => "Ladrón",
        "Paladin" => "Paladín",
        "" => "?",
        c => c,
    }
}

/// `ClaseToEnum` (GameLogic.bas:31): última coincidencia (el For no sale al encontrar).
pub fn clase_to_enum(clase: &str) -> u8 {
    let u = vb6compat::strings::ucase(clase);
    let mut r = 0;
    for (i, n) in LISTA_CLASES.iter().enumerate() {
        if vb6compat::strings::ucase(n) == u {
            r = (i + 1) as u8;
        }
    }
    r
}

/// `LevelSkill(n).LevelValue` (General.bas:221-270): máximo de skill por nivel.
pub fn level_skill(level: u8) -> i16 {
    const T: [i16; 50] = [
        3, 5, 7, 10, 13, 15, 17, 20, 23, 25, 27, 30, 33, 35, 37, 40, 43, 45, 47, 50, 53, 55, 57,
        60, 63, 65, 67, 70, 73, 75, 77, 80, 83, 85, 87, 90, 93, 95, 97, 100, 100, 100, 100, 100,
        100, 100, 100, 100, 100, 100,
    ];
    T.get((level as usize).wrapping_sub(1))
        .copied()
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn listas_coinciden_con_enums() {
        assert_eq!(clase_nombre(class::MAGO), "Mago");
        assert_eq!(clase_nombre(class::LENADOR), "Leñador");
        assert_eq!(clase_nombre(class::NIGROMANTE), "Nigromante");
        assert_eq!(clase_nombre(class::GLADIADOR), "Gladiador");
        assert_eq!(clase_nombre(0), "");
        assert_eq!(clase_to_enum("guerrero"), class::GUERRERO);
        assert_eq!(clase_to_enum("LEÑADOR"), class::LENADOR);
        assert_eq!(clase_to_enum("nada"), 0);
        assert_eq!(SKILLS_NAMES[(skill::NAVEGACION - 1) as usize], "Navegacion");
        assert_eq!(SKILLS_NAMES[(skill::APUNALAR - 1) as usize], "Apuñalar");
        assert_eq!(LISTA_RAZAS[(race::ORCO - 1) as usize], "Orco");
        assert_eq!(level_skill(1), 3);
        assert_eq!(level_skill(40), 100);
        assert_eq!(level_skill(12), 30);
        assert_eq!(level_skill(51), 0);
    }
}
