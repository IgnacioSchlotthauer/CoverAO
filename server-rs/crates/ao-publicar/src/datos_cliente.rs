//! `coverao-datos.json`: datos del juego que muestra el cliente (mapa del mundo, criaturas de
//! cada mapa, oro, experiencia y drops con su probabilidad, descripción de los objetos).
//!
//! Se arma con los datos del servidor (`Servidor/`) y, encima, los editados (`datos-editados/`,
//! misma forma que `Servidor/`): un archivo editado reemplaza al original (los nombres de los
//! mapas se comparan sin distinguir mayúsculas, como hace el despliegue).
//!
//! Cómo se calcula lo que se muestra (igual que el servidor):
//!
//! - **Experiencia**: `GiveEXP × 200` (`OpenNPC`, MODULO_NPCs.bas:774; `ao-game/src/npc.rs`), o
//!   por `[INIT] MultiplicadorExperiencia` de Server.ini (D-504).
//!   Es el total que da la criatura: se reparte por golpe según el daño
//!   (`CalcularDarExp`, SistemaCombate.bas:1367) y lo que queda se da al matarla
//!   (`MuereNpc`, MODULO_NPCs.bas:129). En party se reparte entre los miembros.
//! - **Oro**: `GiveGLD × 40` (MODULO_NPCs.bas, `OpenNPC`; FileIO.bas:2015 en el backup), o el
//!   `[INIT] MultiplicadorOro` de Server.ini (D-506; el límite de abajo baja en proporción). Al
//!   morir, `NPCTirarOro` (MODULO_NPCs.bas:691) lo tira al piso si está entre 1 y 100000 y se lo
//!   da directo al que la mató si es mayor que 100001 (con exactamente 100001 no da nada).
//! - **Drops**: cada objeto `ObjN=obj-cantidad` del NPC (hasta `NROITEMS`) tiene
//!   `ProbTirar = 9` (MODULO_NPCs.bas:803) y al morir se tira si
//!   `RandomNumber(1, 100) <= ProbTirar` (`NPC_TIRAR_ITEMS`, Modulo_InventANDobj.bas:72), con
//!   `RandomNumber = Fix(Rnd * (Upper - Lower + 1)) + Lower` (Matematicas.bas:55), o sea un
//!   entero parejo de 1 a 100: **9 de 100 = 9 %** por objeto, cada uno por separado. Con
//!   `[compat] drop_probabilidad_por_objeto` (D-080, activada por defecto) un tercer campo
//!   `ObjN=obj-cantidad-prob` da la probabilidad en % de ese objeto (`prob / 100`). Sólo
//!   sueltan cosas las criaturas que se pueden matar (`Attackable=1`) y no las mascotas o
//!   invocadas de un jugador (`MaestroUser`, MODULO_NPCs.bas:144).
//! - **Modificadores de raza**: `Balance.dat [MODRAZA]` (`LoadBalance`, FileIO.bas:605), los que
//!   el servidor suma a los atributos al crear el personaje (`ConnectNewUser`, TCP.bas:332-336).
//!   El formulario de creación del cliente los muestra al lado de cada atributo.

use anyhow::Context;
use ao_data::consts::{clase_nombre, obj_type::*, trigger, LISTA_RAZAS};
use ao_data::maps::load_map_with_dat;
use ao_data::objs::{load_objs_from, ObjData};
use ao_data::paths::DataPaths;
use ao_data::spells::load_spells_from;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use vb6compat::ini::IniReader;
use vb6compat::path::resolve_ci;
use vb6compat::strings::{read_field, val};

/// Versión del formato de `coverao-datos.json`.
pub const VERSION: u32 = 1;

/// `ProbTirar` de cada objeto del inventario de un NPC (MODULO_NPCs.bas:803).
pub const PROB_TIRAR: u32 = 9;

/// Probabilidad de que el objeto de la línea `ObjN` caiga al morir: `RandomNumber(1, 100) <=
/// ProbTirar`, con `ProbTirar` = el tercer campo (D-080, en %, 0 a 100; igual que
/// `ao_game::npc::prob_tirar_dat`) o 9 si no está.
pub fn probabilidad_drop(ln: &str) -> f64 {
    let prob = match ln.splitn(3, '-').nth(2) {
        Some(c) => val(c).round().clamp(0.0, 100.0),
        None => PROB_TIRAR as f64,
    };
    prob / 100.0
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Objeto {
    pub nombre: String,
    /// `ObjType`.
    pub tipo: i32,
    pub tipo_nombre: String,
    pub grh: i32,
    pub valor: i64,
    pub min_hit: i32,
    pub max_hit: i32,
    pub min_def: i32,
    pub max_def: i32,
    /// Nivel mínimo (`MinELV`).
    pub nivel: i32,
    pub clases_prohibidas: Vec<String>,
    pub descripcion: String,
    pub efecto: String,
    pub newbie: bool,
    /// D-413: quién puede vestir la ropa (sólo cuerpo, `CheckRazaUsaRopa`): "" (todos),
    /// "altas" (Humano, Elfo, Drow, Orco), "bajas" (Enano, Gnomo) u "orcos".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub razas: String,
    /// D-413: "Mujer" u "Hombre" si sólo la puede vestir uno (sólo cuerpo, `SexoPuedeUsarItem`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub sexo: String,
    /// D-413: "Armada Real", "Caos" o "Milicia" si es de facción (`FaccionPuedeUsarItem`).
    #[serde(skip_serializing_if = "String::is_empty")]
    pub faccion: String,
    /// D-413: `ResistenciaMagica` (los "(RM +N)").
    #[serde(skip_serializing_if = "es_cero")]
    pub resistencia_magica: i32,
    /// D-413: daño mágico que suma el arma (`EfectoMagico=14`, `CuantoAumento`).
    #[serde(skip_serializing_if = "es_cero")]
    pub dano_magico: i32,
}

fn es_cero(n: &i32) -> bool {
    *n == 0
}

/// D-413: razas que pueden vestir una ropa de cuerpo o usar una montura (como `CheckRazaUsaRopa`, ao-game/src/inv.rs).
fn razas_ropa(o: &ObjData) -> String {
    if o.obj_type != OT_MONTURAS && (o.obj_type != OT_ARMADURA || o.sub_tipo != 0) {
        return String::new();
    }
    match (o.raza_tipo, o.raza_enana) {
        (1, _) | (0, 0) => "altas".into(),
        (2, _) | (0, _) => "bajas".into(),
        (3, _) => "orcos".into(), // D-658
        _ => "ninguna".into(),
    }
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Drop {
    pub obj: i32,
    pub nombre: String,
    pub cantidad: i32,
    /// De 0 a 1.
    pub probabilidad: f64,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Npc {
    pub nombre: String,
    pub vida: i64,
    pub exp: i64,
    pub oro: i64,
    pub hostil: bool,
    pub atacable: bool,
    /// `NpcType`.
    pub tipo: i32,
    pub min_hit: i32,
    pub max_hit: i32,
    pub defensa: i32,
    /// `PoderAtaque` y `PoderEvasion` (0 si no están).
    pub poder_ataque: i32,
    pub poder_evasion: i32,
    /// `Body` y `Head`: para dibujar la criatura en el cliente (cuerpo y cabeza mirando al sur).
    pub cuerpo: i32,
    pub cabeza: i32,
    /// Con `ReapareceMin`: se pelea en grupo (D-524).
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub jefe: bool,
    /// Lo que hace con las criaturas que llama en la pelea (D-535); vacío si no llama a ninguna.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub pelea: String,
    pub drops: Vec<Drop>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct NpcEnMapa {
    pub npc: i32,
    pub cantidad: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Mapa {
    pub nombre: String,
    /// `ciudad`, `campo`, `dungeon` (de la cabecera del `.csm`), en minúsculas.
    pub zona: String,
    pub terreno: String,
    /// `true`: se puede pelear con otros jugadores (`MapInfo.Pk`, Pk=0 o sin `MapaN.dat`).
    pub pk: bool,
    /// Tiene baldosas de zona segura (trigger 4), p. ej. el centro de una ciudad.
    pub zona_segura: bool,
    /// Facción de la ciudad (`Real`, `Milicia`, `Caos`, `Neutral`) según
    /// `Dat/CiudadesFaccion.dat` (D-075); vacío si el mapa no es de ninguna.
    pub faccion: String,
    /// Nombre de la ciudad a la que pertenece el mapa (misma tabla); vacío si no es de ninguna.
    pub ciudad: String,
    /// `false` en las zonas de una facción que no protegen del PvP (`Segura=0`); `true` en el
    /// resto de los mapas de ciudad. Sin facción, `false`.
    pub ciudad_segura: bool,
    pub npcs: Vec<NpcEnMapa>,
    /// Puertas que traen a este mapa desde otros: `(mapa, x, y)`, una por puerta. No cuentan los
    /// pasos por el borde entre mapas vecinos.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub entradas: Vec<(i32, i32, i32)>,
}

/// Puertas de un mapa: junta las casillas de salida pegadas que llevan al mismo lugar y devuelve
/// `(destino, x, y)` del medio de cada una, sin los pasos por el borde.
fn puertas(salidas: &[(i32, i32, i32)]) -> Vec<(i32, i32, i32)> {
    let mut grupos: Vec<Vec<(i32, i32, i32)>> = Vec::new();
    for &(d, x, y) in salidas {
        if !(12..=89).contains(&x) || !(10..=91).contains(&y) {
            continue;
        }
        let toca = |g: &Vec<(i32, i32, i32)>| g.iter().any(|&(e, a, b)| e == d && (a - x).abs().max((b - y).abs()) <= 2);
        let (mut juntos, otros): (Vec<_>, Vec<_>) = grupos.into_iter().partition(toca);
        juntos.push(vec![(d, x, y)]);
        grupos = otros;
        grupos.push(juntos.concat());
    }
    let mut r: Vec<_> = grupos
        .iter()
        .map(|g| {
            let n = g.len() as i32;
            (g[0].0, g.iter().map(|c| c.1).sum::<i32>() / n, g.iter().map(|c| c.2).sum::<i32>() / n)
        })
        .collect();
    r.sort();
    r
}

/// Modificadores de una raza (`Balance.dat [MODRAZA]`).
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Raza {
    /// Como en `ListaRazas` (`Humano`, `Elfo`, `Drow`, `Gnomo`, `Enano`, `Orco`).
    pub nombre: String,
    /// Fuerza, agilidad, inteligencia, carisma y constitución, ya redondeados como los suma el
    /// servidor (`Single` → `Byte`, redondeo bancario).
    pub modificadores: [i32; 5],
}

/// D-627: lo que hace falta para dibujar una habilidad.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Habilidad {
    /// `GrhIndex` del pergamino que la enseña (0: ninguno).
    pub grh: i32,
    /// No la frena la espera común entre una habilidad y otra: la que saca la parálisis.
    pub sin_comun: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Datos {
    pub version: u32,
    pub objetos: BTreeMap<i32, Objeto>,
    pub npcs: BTreeMap<i32, Npc>,
    pub mapas: BTreeMap<i32, Mapa>,
    /// Vacío si no hay `Balance.dat` o no se pudo leer (el cliente usa los de fábrica).
    pub razas: Vec<Raza>,
    /// D-579: la ficha de cada hechizo, una línea por renglón.
    pub hechizos: BTreeMap<i32, String>,
    /// D-627: cuáles de esos son habilidades.
    pub habilidades: BTreeMap<i32, Habilidad>,
}

/// Datos del servidor con los editados encima.
pub struct Origen {
    pub servidor: PathBuf,
    pub editados: Option<PathBuf>,
}

impl Origen {
    /// Carpeta de donde sale `rel`: la de editados si lo tiene, si no la del servidor.
    fn base(&self, rel: &str) -> &Path {
        if let Some(e) = &self.editados {
            if resolve_ci(e, rel).is_file() {
                return e;
            }
        }
        &self.servidor
    }
    fn ruta(&self, rel: &str) -> PathBuf {
        resolve_ci(self.base(rel), rel)
    }
}

fn tipo_nombre(t: i32) -> &'static str {
    match t {
        OT_USE_ONCE => "Comida",
        OT_WEAPON => "Arma",
        OT_ARMADURA => "Armadura",
        OT_ARBOLES => "Árbol",
        OT_GUITA => "Oro",
        OT_PUERTAS => "Puerta",
        OT_CONTENEDORES => "Contenedor",
        OT_CARTELES => "Cartel",
        OT_LLAVES => "Llave",
        OT_FOROS => "Foro",
        OT_POCIONES => "Poción",
        OT_LIBROS => "Libro",
        OT_BEBIDAS => "Bebida",
        OT_LENA => "Leña",
        OT_FUEGO => "Fuego",
        OT_ESCUDO => "Escudo",
        OT_CASCO => "Casco",
        OT_ANILLO => "Anillo",
        OT_TELEPORT => "Teleport",
        OT_MUEBLES => "Mueble",
        OT_ITEMS_MAGICOS => "Objeto mágico",
        OT_YACIMIENTO => "Yacimiento",
        OT_MINERALES => "Mineral",
        OT_PERGAMINOS => "Pergamino",
        OT_INSTRUMENTOS => "Instrumento",
        OT_YUNQUE => "Yunque",
        OT_FRAGUA => "Fragua",
        OT_LINGOTES => "Lingote",
        OT_PIELES => "Piel",
        OT_BARCOS => "Barca",
        OT_FLECHAS => "Flecha",
        OT_BOTELLA_VACIA => "Botella vacía",
        OT_BOTELLA_LLENA => "Botella llena",
        OT_MANCHAS => "Mancha",
        OT_PASAJES => "Pasaje",
        OT_RUNA => "Runa",
        OT_BOLSAS => "Bolsa",
        OT_POZOS => "Pozo",
        OT_ESPOSAS => "Esposas",
        OT_RAICES => "Raíz",
        OT_CADAVERES => "Cadáver",
        OT_MONTURAS => "Montura",
        OT_PUESTOS => "Puesto",
        OT_NUDILLOS => "Nudillos",
        OT_ANILLOS => "Anillo",
        OT_CORREO => "Correo",
        OT_REMUEVE => "Remueve",
        OT_POTS_INVI => "Poción",
        OT_BOLEADORAS => "Boleadoras",
        OT_COFRES => "Cofre",
        _ => "Objeto",
    }
}

fn rango(a: i32, b: i32) -> String {
    if a == b {
        a.to_string()
    } else {
        format!("{a}-{b}")
    }
}

/// Qué hace el `EfectoMagico` de un anillo, orbe o amuleto (D-251 y D-505).
fn efecto_magico(o: &ObjData) -> Option<String> {
    use ao_data::objs::efecto_magico as em;
    if o.obj_type != ao_data::consts::obj_type::OT_ANILLO {
        return None;
    }
    let n = o.cuanto_aumento;
    Some(match o.efecto_magico {
        em::MODIFICA_ATRIBUTO => {
            format!("+{n} de {} mientras está puesto", ao_data::consts::LISTA_ATRIBUTOS.get((o.que_atributo as usize).wrapping_sub(1))?)
        }
        em::MODIFICA_SKILL => {
            format!("+{n} a la skill {} mientras está puesto (cuenta hasta 100)", ao_data::consts::SKILLS_NAMES.get((o.que_skill as usize).wrapping_sub(1))?)
        }
        em::ACELERA_VIDA => "Recuperás la vida más seguido".into(),
        em::ACELERA_MANA => "Meditando recuperás 40% más de maná".into(),
        em::AUMENTA_GOLPE => format!("+{n} al golpe contra criaturas"),
        em::DISMINUYE_GOLPE => format!("Los hechizos te hacen {n}% menos de daño"),
        em::MAGICAS_NO_ATACAN => "Deshace 35 de cada 100 hechizos que te tiran las criaturas, menos los de los jefes".into(),
        em::INCINERA => "15 de cada 100 golpes queman: 40 más de daño".into(),
        em::PARALIZA => "5 de cada 100 golpes paralizan, menos a los jefes".into(),
        em::CARRO_MINERALES => format!("Si morís, conservás {n} de cada 100 minerales que lleves"),
        em::CAMINA_OCULTO => "Durás oculto el triple".into(),
        em::SACRIFICIO => "Si morís, se rompe y no se te cae ningún objeto (el oro sí)".into(),
        em::SILENCIO => "No se ven las palabras mágicas de tus hechizos".into(),
        em::NADIE_DETECTA => "Invisible, no te detectan con hechizos".into(),
        em::EXPERTO => format!("Tus skills suben {n}% más seguido"),
        em::ENVENENA => "10 de cada 100 golpes envenenan, menos a los jefes".into(),
        em::SOSTIENE_INVISIBILIDAD => "Invisible con un hechizo o una poción, seguís invisible hasta que lances un hechizo, golpees o trabajes. Los jefes te ven igual".into(),
        em::VIDA_MAXIMA => format!("+{n} de vida máxima mientras está puesto"),
        em::MANA_MAXIMO => format!("+{n} de maná máximo mientras está puesto"),
        em::DEFENSA => format!("Cada golpe o flecha te hace {n} menos de daño"),
        em::GOLPE => format!("+{n} a cada golpe o flecha"),
        em::PODER_MAGICO => format!("+{n} al daño de cada hechizo"),
        _ => return None,
    })
}

/// Qué hace el objeto, siguiendo `UseInvItem` y `EquiparInvItem` (InvUsuario.bas:904 y 600).
/// "pide 40 de Navegación, desde el nivel 16" (D-552): el nivel sale del tope de skills (`LevelSkill`).
fn pide_skill(puntos: i32, skill: &str) -> String {
    match (1..=50u8).find(|&n| ao_data::consts::level_skill(n) as i32 >= puntos) {
        Some(n) if n > 1 => format!("pide {puntos} de {skill}, desde el nivel {n}"),
        _ => format!("pide {puntos} de {skill}"),
    }
}

pub fn efecto(
    o: &ObjData,
    hechizo: &dyn Fn(i32) -> Option<String>,
    mapa: &dyn Fn(i32) -> Option<String>,
) -> String {
    let (mn, mx) = (o.min_modificador as i32, o.max_modificador as i32);
    let mut partes: Vec<String> = Vec::new();
    match o.obj_type {
        OT_USE_ONCE if o.min_ham > 0 => partes.push(format!("Quita {} de hambre", o.min_ham)),
        OT_BEBIDAS | OT_BOTELLA_LLENA if o.min_sed > 0 => {
            partes.push(format!("Quita {} de sed", o.min_sed))
        }
        OT_BOTELLA_VACIA => partes.push("Se llena con agua".into()),
        OT_COFRES if !o.reliquias.is_empty() => partes.push("Se abre con doble clic desde el nivel 30 y trae un arma para tu clase, mejor al 40 y al 50. Las clases de trabajo no lo pueden abrir".into()),
        OT_COFRES => partes.extend(o.cofre.as_ref().map(|c| {
            format!("Se abre con doble clic y trae entre {} y {} pociones, según tu clase: rojas y azules si usás maná, o rojas, amarillas y verdes si no", c.minimo, c.maximo)
        })),
        OT_WEAPON => {
            // Herramientas (UseInvItem, InvUsuario.bas:1054), reconocidas por el nombre.
            match o.name.trim() {
                n if n.starts_with("Caña de Pesca") || n.starts_with("Red de Pesca") => {
                    partes.push("Herramienta para pescar".into())
                }
                n if n.starts_with("Hacha de Leñador") => {
                    partes.push("Herramienta para talar".into())
                }
                n if n.starts_with("Piquete de Minero") => {
                    partes.push("Herramienta para minar".into())
                }
                n if n.starts_with("Martillo de Herrero") => {
                    partes.push("Herramienta de herrería".into())
                }
                n if n.starts_with("Serrucho") => partes.push("Herramienta de carpintería".into()),
                _ => {}
            }
            if o.max_hit > 0 {
                partes.push(format!(
                    "Golpe {}",
                    rango(o.min_hit as i32, o.max_hit as i32)
                ));
            }
            if o.proyectil == 1 {
                partes.push("a distancia".into());
            } else if o.obj_type == OT_WEAPON && o.sub_tipo == 5 {
                partes.push("se lanza".into());
            }
            if o.dos_manos == 1 {
                partes.push("a dos manos (sólo con un escudo para dos manos)".into());
            }
            if o.apunala == 1 {
                partes.push("apuñala".into());
            }
            if o.alcance > 1 {
                partes.push(format!("en manos de un Guerrero o un Mercenario llega a {} casillas", o.alcance));
            }
            if o.golpe_en_area > 0 && o.obj_type == OT_WEAPON {
                partes.push(format!(
                    "en manos de un Guerrero, un Mercenario o un Gladiador, el {} % del golpe alcanza a las criaturas de al lado",
                    o.golpe_en_area
                ));
            }
            if o.envenena == 1 {
                partes.push("envenena".into());
            }
            if o.staff_power > 0 {
                partes.push(format!("poder mágico {}", o.staff_power));
            }
        }
        OT_NUDILLOS | OT_FLECHAS if o.max_hit > 0 => {
            partes.push(format!(
                "Golpe {}",
                rango(o.min_hit as i32, o.max_hit as i32)
            ));
            let veces = match o.prob_efecto {
                0 | 100 => String::new(),
                p => format!("{p} de cada 100 que aciertan "),
            };
            let segundos = o.duracion_efecto / 1000;
            if o.envenena > 0 {
                partes.push(format!("{veces}envenena"));
            }
            if o.quema > 0 {
                partes.push(format!("{veces}prende fuego: saca {} por segundo durante {segundos} s", o.quema));
            }
            if o.paraliza > 0 {
                partes.push(format!("{veces}paraliza {segundos} s a una criatura o inmoviliza a un jugador"));
            }
            if o.golpe_en_area > 0 {
                partes.push(format!("tirada por un Cazador, el {} % del golpe alcanza a las criaturas de al lado", o.golpe_en_area));
            }
        }
        OT_ARMADURA | OT_ESCUDO | OT_CASCO if o.max_def > 0 => {
            partes.push(format!(
                "Defensa {}",
                rango(o.min_def as i32, o.max_def as i32)
            ));
            if o.dos_manos == 1 {
                partes.push("sirve con armas de dos manos".into());
            }
        }
        OT_ARMADURA if o.ropaje > 0 => partes.push("Vestimenta, sin defensa".into()),
        OT_GUITA => partes.push("Monedas de oro".into()),
        OT_POCIONES => match o.tipo_pocion {
            1 => partes.push(format!("Aumenta la agilidad {} por un rato", rango(mn, mx))),
            2 => partes.push(format!("Aumenta la fuerza {} por un rato", rango(mn, mx))),
            3 => partes.push(format!("Cura {} de vida", rango(mn, mx))),
            4 => partes.push("Restaura maná (4% del máximo + nivel/2 + 40/nivel)".into()),
            // Como el servidor desplegado (`pocion_violeta_cura_veneno` y
            // `pocion_anti_estupidez` encendidas, D-072/D-083): la 5 cura el veneno, salvo la
            // "Poción de Remover Parálisis" (obj 893), que por el nombre es la 7.
            5 if o.name.to_lowercase().contains("remover par") => {
                partes.push("Quita la parálisis".into())
            }
            5 => partes.push("Cura el veneno".into()),
            6 => partes.push("Sube Liderazgo a 100".into()),
            7 => partes.push("Quita la parálisis".into()),
            9 => partes.push("Quita la estupidez".into()),
            _ => {}
        },
        OT_POTS_INVI => partes.push("Te vuelve invisible".into()),
        OT_BOLEADORAS => partes.push(format!(
            "Se tiran sin equiparlas: no deja caminar a un jugador por {} segundos y a una criatura por {}",
            o.inmoviliza_ms / 1000,
            o.inmoviliza_npc_ms.max(o.inmoviliza_ms) / 1000
        )),
        OT_LLAVES => partes.push("Abre y cierra puertas con llave".into()),
        OT_PERGAMINOS => match hechizo(o.hechizo_index as i32) {
            Some(h) => partes.push(format!("Enseña el hechizo {h}")),
            None => partes.push("Enseña un hechizo".into()),
        },
        OT_LIBROS if o.tecnica_caza > 0 => partes.push(format!(
            "Enseña a cazar: {} % más de daño contra criaturas",
            o.tecnica_caza as i32 * 2
        )),
        OT_MINERALES if o.min_skill > 0 => partes.push(format!("Se funde en lingotes: pide {} de Minería", o.min_skill)),
        OT_MINERALES => partes.push("Se funde en lingotes".into()),
        OT_BARCOS => partes.push(format!(
            "Sirve para navegar, a la misma velocidad que a pie: {}; pescadores y mercenarios, {}",
            pide_skill(o.min_skill as i32, "Navegación"),
            o.min_skill as i32 * 3 / 4
        )),
        // D-657
        OT_MONTURAS => partes.push(format!(
            "Montura {}: corre un {} % más que a pie; {}",
            ["común", "reforzada", "de guerra"][ao_protocol::cuerpos::nivel_montura(o.ropaje).clamp(1, 3) as usize - 1],
            ao_protocol::cuerpos::velocidad(o.ropaje, 0) - ao_protocol::cuerpos::A_PIE,
            pide_skill(o.min_skill as i32, "Equitación")
        )),
        OT_RUNA => partes.push("Te lleva a tu ciudad de hogar (desde una ciudad, sin haber peleado hace 10 segundos)".into()),
        OT_PASAJES => match mapa(o.hasta_map) {
            Some(m) if !m.is_empty() => partes.push(format!("Viaje a {m}")),
            _ => partes.push(format!("Viaje al mapa {}", o.hasta_map)),
        },
        OT_INSTRUMENTOS => partes.push("Toca música".into()),
        _ => {}
    }
    if let Some(t) = efecto_magico(o) {
        partes.push(t);
    }
    if let Some((p, cuanto)) = o.potenciador {
        partes.push(p.texto(cuanto, o)); // D-644
    }
    if o.defensa_magica_max > 0 {
        partes.push(format!(
            "defensa mágica {}",
            rango(o.defensa_magica_min as i32, o.defensa_magica_max as i32)
        ));
    }
    let mut s = partes.join(", ");
    if let Some(c) = s.get(0..1) {
        s = c.to_uppercase() + &s[1..];
    }
    // D-663: van aparte de lo que hace, cada una en su frase.
    for t in [(o.queda_al_morir, "No se cae al morir."), (o.sin_mercado, "No se vende por plata.")].iter().filter(|x| x.0).map(|x| x.1) {
        s += match s.chars().last() {
            None => "",
            Some('.') => " ",
            _ => ". ",
        };
        s += t;
    }
    s
}

fn texto(s: &str) -> String {
    s.trim().to_string()
}

/// Valor de `Val(x) * k` como lo convierte el servidor (`CLng`, redondeo bancario).
fn por(s: &str, k: f64) -> i64 {
    vb6compat::num::clng(val(s) * k).map(i64::from).unwrap_or(0)
}

fn leer_npc(leer: &IniReader, n: i32, objetos: &BTreeMap<i32, Objeto>, mult_exp: f64, mult_oro: f64) -> Option<Npc> {
    let sec = format!("NPC{n}");
    if !leer.key_exists(&sec) {
        return None;
    }
    let g = |k: &str| leer.get_value(&sec, k);
    let atacable = val(&g("Attackable")) != 0.0;
    let oro = por(&g("GiveGLD"), mult_oro);
    // NPCTirarOro (MODULO_NPCs.bas:691): nada si es <= 0 o exactamente 100001 (con el × 40).
    let oro = if oro <= 0 || oro as f64 == ao_data::server_ini::oro_directo(mult_oro) { 0 } else { oro };
    let mut drops = Vec::new();
    let nro = val(&g("NROITEMS")).max(0.0) as i32;
    if atacable {
        for i in 1..=nro.min(ao_data::consts::MAX_INVENTORY_SLOTS as i32) {
            let ln = g(&format!("Obj{i}"));
            let obj = val(&read_field(1, &ln, 45)) as i32;
            let cantidad = val(&read_field(2, &ln, 45)) as i32;
            if obj <= 0 || cantidad <= 0 {
                continue;
            }
            let Some(o) = objetos.get(&obj) else { continue };
            drops.push(Drop {
                obj,
                nombre: o.nombre.clone(),
                cantidad,
                probabilidad: probabilidad_drop(&ln),
            });
        }
    }
    Some(Npc {
        nombre: texto(&g("Name")),
        vida: val(&g("MaxHP")) as i64,
        exp: por(&g("GiveEXP"), mult_exp).max(0),
        oro,
        hostil: val(&g("Hostile")) != 0.0,
        atacable,
        tipo: val(&g("NpcType")) as i32,
        min_hit: val(&g("MinHIT")) as i32,
        max_hit: val(&g("MaxHIT")) as i32,
        defensa: val(&g("DEF")) as i32,
        poder_ataque: val(&g("PoderAtaque")) as i32,
        poder_evasion: val(&g("PoderEvasion")) as i32,
        cuerpo: val(&g("Body")) as i32,
        cabeza: val(&g("Head")) as i32,
        jefe: val(&g("ReapareceMin")) > 0.0,
        pelea: como_pelea(leer, &sec),
        drops,
    })
}

/// Cómo pelea la criatura según `NPCs.dat` (`invocadores`, `zonas` y `astutas` de `ao_game`), contado
/// para el jugador.
fn como_pelea(leer: &IniReader, sec: &str) -> String {
    let v = |k: &str| val(&leer.get_value(sec, k)) as i32;
    let jefe = v("ReapareceMin") > 0;
    let mut t: Vec<String> = Vec::new();
    let npc = v("InvocaNpc");
    if jefe && npc > 0 {
        let nombre = texto(&leer.get_value(&format!("NPC{npc}"), "Name"));
        let cuando = match v("InvocaCada") {
            0 => "al bajar a 75, 50 y 25 % de vida".to_string(),
            s => format!("al empezar y {s} segundos después de que mates a la última"),
        };
        t.push(format!("Llama {} criaturas ({nombre}) {cuando}.", v("InvocaCuantos")));
        for (clave, dice) in [
            ("InvocaProtege", "Mientras le quede una viva no se le puede hacer daño."),
            ("InvocaCura", "Las que están vivas le devuelven vida."),
            ("InvocaLibera", "De vez en cuando les saca la parálisis."),
        ] {
            if v(clave) > 0 {
                t.push(dice.into());
            }
        }
    }
    if jefe && v("ZonaTipo") > 0 {
        let que = match v("ZonaTipo") {
            1 => "veneno",
            2 => "un destello que ciega",
            3 => "fuego",
            _ => "un temblor",
        };
        let donde = match v("ZonaForma") {
            2 => "a su alrededor",
            3 => "en una franja hacia el que ataca",
            4 => "a los pies de cada uno",
            _ => "a los pies del que ataca",
        };
        t.push(format!("Cada {} segundos marca el piso {donde} y cae {que}: salí de lo marcado.", v("ZonaCada")));
        if v("ZonaFuria") > 0 {
            t.push(format!("Con menos de {} % de vida lo hace más seguido.", v("ZonaFuria")));
        }
    }
    if !jefe {
        for (clave, dice) in [
            ("Manada", "Si le pegás llama a otras de su especie.".to_string()),
            ("GuardaDistancia", "Pelea de lejos y retrocede si te acercás.".to_string()),
            ("Huye", "Con poca vida escapa un momento.".to_string()),
            ("SeSuelta", format!("Se suelta sola de la parálisis a los {} segundos, más o menos.", v("SeSuelta"))),
            ("CuraAliados", "Cura a las que pelean con ella.".to_string()),
        ] {
            if v(clave) > 0 {
                t.push(dice);
            }
        }
    }
    t.join(" ")
}

/// `Single` → entero como lo convierte VB6 al sumarlo a un `Byte` (redondeo bancario).
fn redondeo_vb(v: f64) -> i32 {
    (v as f32 as f64).round_ties_even() as i32
}

/// Modificadores de raza de `Balance.dat [MODRAZA]`, leídos como `LoadBalance`
/// (`Val(GetVar(...))`, FileIO.bas:605; `ao_data::balance`); vacío si no está el archivo.
pub fn razas(ruta_balance: &Path) -> Vec<Raza> {
    if !ruta_balance.is_file() {
        return Vec::new();
    }
    let p = vb6compat::ini::ProfileFile::load(ruta_balance);
    LISTA_RAZAS
        .iter()
        .map(|n| Raza {
            nombre: n.to_string(),
            modificadores: [
                "Fuerza",
                "Agilidad",
                "Inteligencia",
                "Carisma",
                "Constitucion",
            ]
            .map(|a| redondeo_vb(val(&p.get("MODRAZA", &format!("{n}{a}"))))),
        })
        .collect()
}

/// Arma los datos.
pub fn armar(origen: &Origen) -> anyhow::Result<Datos> {
    let ruta_obj = origen.ruta("Dat/obj.dat");
    let objs = load_objs_from(
        &IniReader::load(&ruta_obj).with_context(|| format!("leyendo {}", ruta_obj.display()))?,
    );
    let hechizos = IniReader::load(&origen.ruta("Dat/Hechizos.dat"))
        .map(|r| load_spells_from(&r))
        .unwrap_or_default();
    let ruta_npcs = origen.ruta("Dat/NPCs.dat");
    let npcs_dat =
        IniReader::load(&ruta_npcs).with_context(|| format!("leyendo {}", ruta_npcs.display()))?;

    // D-504, D-506: lo que da cada criatura con los multiplicadores del servidor.
    let server_ini = vb6compat::ini::ProfileFile::load(&origen.ruta("Server.ini"));
    let mult_exp = ao_data::server_ini::multiplicador_experiencia(&server_ini);
    let mult_oro = ao_data::server_ini::multiplicador_oro(&server_ini);

    // Mapas: `NumMaps` de Dat/Map.dat; cada `.csm` del lugar que corresponda.
    let map_dat = vb6compat::ini::ProfileFile::load(&origen.ruta("Dat/Map.dat"));
    let num_maps = val(&map_dat.get("INIT", "NumMaps")).max(0.0) as i32;
    let faccion_ciudades =
        ao_data::ciudades::load_ciudades_faccion_from(&origen.ruta("Dat/CiudadesFaccion.dat"));
    let mut mapas = BTreeMap::new();
    let mut entradas: BTreeMap<i32, Vec<(i32, i32, i32)>> = BTreeMap::new();
    for m in 1..=num_maps {
        let rel = format!("Maps/Mapa{m}.csm");
        let paths = DataPaths::new(origen.base(&rel), origen.servidor.clone());
        let dat = origen.ruta(&format!("Maps/Mapa{m}.dat"));
        let lm = load_map_with_dat(&paths, &dat, m);
        if !lm.exists {
            continue;
        }
        let mut cuenta: BTreeMap<i32, u32> = BTreeMap::new();
        for s in &lm.npc_spawns {
            *cuenta.entry(s.npc_number as i32).or_default() += 1;
        }
        let salidas: Vec<(i32, i32, i32)> = (1..=100)
            .flat_map(|y| (1..=100).map(move |x| (x, y)))
            .filter_map(|(x, y)| {
                let d = lm.tiles.at(x, y).tile_exit.map as i32;
                (d > 0 && d != m).then_some((d, x as i32, y as i32))
            })
            .collect();
        for (d, x, y) in puertas(&salidas) {
            entradas.entry(d).or_default().push((m, x, y));
        }
        let zona_segura = (1..=100)
            .any(|y| (1..=100).any(|x| lm.tiles.at(x, y).trigger == trigger::ZONASEGURA as i32));
        // La cabecera del .csm (zona, terreno) aunque el mapa haya cortado la carga.
        let cab = std::fs::read(paths.data(&rel))
            .ok()
            .and_then(|b| ao_data::maps::CsmFile::parse(&b).ok());
        let (zona, terreno) = cab
            .map(|c| {
                (
                    texto(&c.dat.zone).to_lowercase(),
                    texto(&c.dat.terrain).to_lowercase(),
                )
            })
            .unwrap_or_default();
        let fc = i16::try_from(m).ok().and_then(|k| faccion_ciudades.get(&k));
        let zona = zona.trim_matches('\0').to_string();
        let terreno = terreno.trim_matches('\0').to_string();
        mapas.insert(
            m,
            Mapa {
                nombre: texto(&lm.info.name),
                zona,
                terreno,
                pk: lm.info.pk,
                zona_segura,
                faccion: fc
                    .map(|c| c.faccion.nombre().to_string())
                    .unwrap_or_default(),
                ciudad: fc.map(|c| c.ciudad.clone()).unwrap_or_default(),
                ciudad_segura: fc.is_some_and(|c| c.segura),
                npcs: cuenta
                    .into_iter()
                    .map(|(npc, cantidad)| NpcEnMapa { npc, cantidad })
                    .collect(),
                entradas: Vec::new(),
            },
        );
    }
    for (n, e) in entradas {
        if let Some(m) = mapas.get_mut(&n) {
            m.entradas = e;
        }
    }
    let nombre_mapa = |n: i32| mapas.get(&n).map(|m: &Mapa| m.nombre.clone());
    // D-579: lo que muestra la ayuda del libro de hechizos.
    let fichas: BTreeMap<i32, String> = {
        use ao_data::ficha_hechizo as ficha;
        let iv = |k: &str, d: i32| server_ini.get("INTERVALOS", k).trim().parse().unwrap_or(d);
        // 60 s: `[compat] paralisis_criaturas_segundos` de fábrica (D-578).
        let d = ficha::Duraciones::de(iv("IntervaloParalizado", 500) as i16, iv("IntervaloInvisible", 500) as i16, iv("IntervaloNpcAI", 380), 60_000);
        let npc = |n: i32| Some(npcs_dat.get_value(&format!("NPC{n}"), "Name")).filter(|s| !s.is_empty());
        let obj = |n: i32| objs.get(n).ok().map(|o| texto(&o.name));
        (1..=hechizos.num() as i32)
            .filter_map(|n| Some((n, hechizos.get(n).ok()?)))
            .filter(|(_, h)| !h.nombre.trim().is_empty() && !h.desc.contains("Hechizo de NPC"))
            .map(|(n, h)| {
                let mut l = vec![texto(&h.desc)];
                l.extend(ficha::efectos(h, &d, 0, &npc, &obj).into_iter().map(|e| format!("{e}.")));
                l.push(format!("Se lanza sobre {}.", ficha::objetivo(h)));
                l.push(format!("{}.", ficha::costo(h, None)));
                (n, l.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n"))
            })
            .collect()
    };
    let habilidades = (1..=hechizos.num() as i32)
        .filter_map(|n| Some((n, hechizos.get(n).ok().filter(|h| h.es_habilidad())?)))
        .map(|(n, h)| {
            let pergamino = objs.objs.iter().find(|o| o.obj_type == OT_PERGAMINOS && o.hechizo_index as i32 == n);
            (n, Habilidad { grh: pergamino.map_or(0, |o| o.grh_index as i32), sin_comun: h.remover_paralisis > 0 })
        })
        .collect();
    let nombre_hechizo = |n: i32| {
        hechizos
            .get(n)
            .ok()
            .map(|h| (texto(&h.nombre), h.min_skill as i32))
            .filter(|(s, _)| !s.is_empty())
            .map(|(s, min)| if min > 0 { format!("{s} ({})", pide_skill(min, "Magia")) } else { s })
    };

    let mut objetos = BTreeMap::new();
    for (i, o) in objs.objs.iter().enumerate() {
        let nombre = texto(&o.name);
        if nombre.is_empty() {
            continue;
        }
        objetos.insert(
            i as i32 + 1,
            Objeto {
                nombre,
                tipo: o.obj_type,
                // D-413: los cascos y escudos son `ObjType=3` con `SubTipo` 1 o 2.
                tipo_nombre: match (o.obj_type, o.sub_tipo) {
                    (OT_ARMADURA, 1) => "Casco",
                    (OT_ARMADURA, 2) => "Escudo",
                    _ => tipo_nombre(o.obj_type),
                }
                .to_string(),
                grh: o.grh_index as i32,
                valor: o.valor as i64,
                min_hit: o.min_hit as i32,
                max_hit: o.max_hit as i32,
                min_def: o.min_def as i32,
                max_def: o.max_def as i32,
                nivel: o.min_elv as i32,
                // D-143: como las aplica el servidor desplegado (`clases_prohibidas_v09`).
                clases_prohibidas: o
                    .clase_prohibida_v09
                    .iter()
                    .filter(|&&c| c > 0 && o.clase_tipo == 0)
                    .map(|&c| clase_nombre(c).to_string())
                    .collect(),
                descripcion: match fichas.get(&(o.hechizo_index as i32)) {
                    Some(f) if o.obj_type == OT_PERGAMINOS => f.clone(), // D-579
                    _ => texto(&o.texto),
                },
                efecto: efecto(o, &nombre_hechizo, &nombre_mapa),
                newbie: o.newbie != 0,
                razas: razas_ropa(o),
                sexo: match (o.obj_type == OT_ARMADURA && o.sub_tipo == 0, o.mujer, o.hombre) {
                    (true, 1, _) => "Mujer".into(),
                    (true, _, 1) => "Hombre".into(),
                    _ => String::new(),
                },
                faccion: if o.real == 1 {
                    "Armada Real".into()
                } else if o.caos == 1 {
                    "Caos".into()
                } else if o.milicia != 0 {
                    "Milicia".into()
                } else {
                    String::new()
                },
                resistencia_magica: o.resistencia_magica as i32,
                dano_magico: if o.efecto_magico == ao_data::objs::efecto_magico::DANO_MAGICO {
                    o.cuanto_aumento as i32
                } else {
                    0
                },
            },
        );
    }

    let mut npcs = BTreeMap::new();
    for m in mapas.values() {
        for e in &m.npcs {
            if let std::collections::btree_map::Entry::Vacant(v) = npcs.entry(e.npc) {
                if let Some(n) = leer_npc(&npcs_dat, e.npc, &objetos, mult_exp, mult_oro) {
                    v.insert(n);
                }
            }
        }
    }
    // Los NPCs que no existen en NPCs.dat no aparecen en el juego (OpenNPC devuelve 0).
    for m in mapas.values_mut() {
        m.npcs.retain(|e| npcs.contains_key(&e.npc));
    }
    Ok(Datos {
        version: VERSION,
        objetos,
        npcs,
        mapas,
        razas: razas(&origen.ruta("Dat/Balance.dat")),
        hechizos: fichas,
        habilidades,
    })
}

/// Arma los datos y los escribe en `salida` (crea la carpeta si hace falta).
pub fn escribir(origen: &Origen, salida: &Path) -> anyhow::Result<Datos> {
    let d = armar(origen)?;
    if let Some(dir) = salida.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir).with_context(|| format!("creando {}", dir.display()))?;
        }
    }
    let json = serde_json::to_string(&d)?;
    std::fs::write(salida, json).with_context(|| format!("escribiendo {}", salida.display()))?;
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn servidor() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Servidor")
    }

    /// D-080: tercer campo `ObjN=idx-cant-prob` en %; sin él, 9 % (MODULO_NPCs.bas:803).
    #[test]
    fn probabilidad_por_objeto() {
        assert_eq!(probabilidad_drop("414-1"), 0.09);
        assert_eq!(probabilidad_drop("414-1-10"), 0.10);
        assert_eq!(probabilidad_drop("27-1-20"), 0.20);
        assert_eq!(probabilidad_drop("27-1-150"), 1.0);
        let editados = servidor().join("../datos-editados");
        if !servidor().join("Dat").is_dir() || !editados.join("Dat/NPCs.dat").is_file() {
            return;
        }
        let d = armar(&Origen {
            servidor: servidor(),
            editados: Some(editados),
        })
        .unwrap();
        // datos-editados [NPC501] Lobo: Obj1=414-1-30, Obj2=27-1-20.
        let lobo = &d.npcs[&501];
        let v: Vec<(i32, i32, f64)> = lobo
            .drops
            .iter()
            .map(|x| (x.obj, x.cantidad, x.probabilidad))
            .collect();
        assert_eq!(v, vec![(414, 1, 0.30), (27, 1, 0.20)]);
    }

    /// D-663: que no se cae y que no se vende se leen en el cartel, solos o después de lo que hace.
    #[test]
    fn lo_que_no_se_cae_ni_se_vende() {
        let arma = |queda_al_morir, sin_mercado, max_hit| ObjData { obj_type: OT_WEAPON, min_hit: 1, max_hit, queda_al_morir, sin_mercado, ..Default::default() };
        let texto = |o: &ObjData| efecto(o, &|_| None, &|_| None);
        assert_eq!(texto(&arma(true, true, 9)), "Golpe 1-9. No se cae al morir. No se vende por plata.");
        assert_eq!(texto(&arma(false, true, 9)), "Golpe 1-9. No se vende por plata.");
        assert_eq!(texto(&arma(true, false, 0)), "No se cae al morir.");
        assert_eq!(texto(&arma(false, false, 9)), "Golpe 1-9");
    }

    /// D-413: lo que el cliente muestra de quién puede usar un objeto (datos editados).
    #[test]
    fn razas_sexo_faccion_y_magia_de_los_objetos() {
        let editados = servidor().join("../datos-editados");
        if !servidor().join("Dat").is_dir() || !editados.join("Dat/obj.dat").is_file() {
            return;
        }
        let d = armar(&Origen {
            servidor: servidor(),
            editados: Some(editados),
        })
        .unwrap();
        let o = |i: i32| &d.objetos[&i];
        // Armadura de Placas Completa (195) y su versión (Bajos) (243, RazaEnana=1).
        assert_eq!(o(195).razas, "altas");
        assert_eq!(o(243).razas, "bajas");
        assert_eq!((o(195).min_def, o(195).max_def, o(195).nivel), (31, 35, 25));
        // Cota de Mallas (Mujer) (499) y un casco (sin raza ni sexo).
        assert_eq!(o(499).sexo, "Mujer");
        assert_eq!((o(601).razas.as_str(), o(601).sexo.as_str()), ("", ""));
        // Báculo de Cristal (DM +5) (1611, nuevo en D-413) y Báculo de Garveloth (DM +20) (antes "de Hechicero", D-440).
        assert_eq!((o(1611).dano_magico, o(1611).nivel), (5, 40));
        assert_eq!((o(1147).min_hit, o(1147).max_hit, o(1147).dano_magico), (17, 22, 20));
        assert!(d.objetos.values().any(|x| x.resistencia_magica > 0));
        // Las monturas reforzadas las usa cualquier clase (`ClaseTipo` anula la lista); la de Nigromante, no.
        assert!((1345..=1348).all(|i| o(i).clases_prohibidas.is_empty()) && o(1350).clases_prohibidas.len() > 10);
        // D-524, D-526: los jefes se marcan, y la Cripta se entra por el Bosque Desconocido.
        assert!(d.npcs[&597].jefe && d.npcs[&633].jefe && !d.npcs[&500].jefe);
        assert_eq!(d.mapas[&853].entradas[0].0, 72);
        // D-535: cómo pelea el que llama criaturas.
        let bruja = &d.npcs[&646].pelea;
        assert!(bruja.starts_with("Llama 3 criaturas (Esqueleto Alzado)") && bruja.contains("no se le puede"), "{bruja}");
        // D-536 y D-537: lo que marca en el piso y cómo pelean las comunes.
        assert!(d.npcs[&597].pelea.starts_with("Cada 20 segundos marca el piso en una franja"), "{}", d.npcs[&597].pelea);
        assert_eq!(d.npcs[&580].pelea, "Si le pegás llama a otras de su especie.");
        assert!(d.npcs[&500].pelea.is_empty());
        assert!(d.objetos.values().any(|x| !x.faccion.is_empty()));
        // D-627: cada habilidad con el dibujo de su pergamino, y sólo la que suelta se saltea la espera común.
        assert_eq!(d.habilidades.keys().copied().collect::<Vec<_>>(), (156..=177).collect::<Vec<_>>());
        for (n, h) in &d.habilidades {
            let p = d.objetos.values().find(|o| o.descripcion == d.hechizos[n]).unwrap_or_else(|| panic!("nadie enseña {n}"));
            assert_eq!((h.grh, h.sin_comun), (p.grh, *n == 156), "{n}");
            assert!(h.grh > 0 && p.descripcion.contains("sin maná"), "{n}: {}", p.descripcion);
        }
    }

    /// Valores sacados a mano de `Servidor/Dat/NPCs.dat` y `Servidor/Dat/obj.dat`.
    #[test]
    fn datos_del_servidor() {
        if !servidor().join("Dat").is_dir() {
            return;
        }
        let d = armar(&Origen {
            servidor: servidor(),
            editados: None,
        })
        .unwrap();
        // [NPC501] Lobo: GiveEXP=115, GiveGLD=3, MaxHP=75, NROITEMS=1, Obj1=414-1.
        let lobo = &d.npcs[&501];
        assert_eq!(lobo.nombre, "Lobo");
        assert_eq!(lobo.vida, 75);
        assert_eq!(lobo.exp, 115 * 200);
        assert_eq!(lobo.oro, 3 * 40);
        assert!(lobo.hostil);
        // Head=0, Body=10, MinHIT=12, MaxHIT=18, DEF=8, PoderAtaque=80, PoderEvasion=50.
        assert_eq!((lobo.cuerpo, lobo.cabeza), (10, 0));
        assert_eq!((lobo.min_hit, lobo.max_hit, lobo.defensa), (12, 18, 8));
        assert_eq!((lobo.poder_ataque, lobo.poder_evasion), (80, 50));
        assert_eq!(
            lobo.drops,
            vec![Drop {
                obj: 414,
                nombre: "Piel de Lobo".into(),
                cantidad: 1,
                probabilidad: 0.09
            }]
        );
        // [OBJ38] Poción Roja: TipoPocion=3, MinModificador=30, MaxModificador=30.
        assert_eq!(d.objetos[&38].nombre, "Poción Roja");
        assert_eq!(d.objetos[&38].efecto, "Cura 30 de vida");
        assert_eq!(d.objetos[&38].valor, 20);
        // [OBJ26] Pollo: ObjType=1, MinHam=75.
        assert_eq!(d.objetos[&26].efecto, "Quita 75 de hambre");
        // Mapa 1: Ullathorpe, ciudad, Pk=0 en mapa1.dat ⇒ se puede pelear.
        let m1 = &d.mapas[&1];
        assert_eq!(m1.nombre, "Ullathorpe");
        assert_eq!(m1.zona, "ciudad");
        assert!(m1.pk);
        // P-134: por dónde se entra a cada lugar.
        assert!(d.mapas[&40].entradas.iter().any(|e| e.0 == 1), "{:?}", d.mapas[&40].entradas);
        // Los mapas vecinos se pasan por el borde: no son puertas.
        assert!(d.mapas[&30].entradas.is_empty(), "{:?}", d.mapas[&30].entradas);
        // Map.dat (el original) tiene NumMaps=851: el mapa 859 (Pk=1) no lo carga el servidor.
        assert!(!d.mapas.contains_key(&859));
        // Balance.dat [MODRAZA] (Servidor/Dat/Balance.dat:1-31).
        let m: Vec<(&str, [i32; 5])> = d
            .razas
            .iter()
            .map(|r| (r.nombre.as_str(), r.modificadores))
            .collect();
        assert_eq!(
            m,
            vec![
                ("Humano", [2, 1, 1, 0, 2]),
                ("Elfo", [0, 3, 3, 2, 0]),
                ("Drow", [1, 0, 2, -1, 1]),
                ("Gnomo", [-5, 2, 4, 0, -1]),
                ("Enano", [3, -1, -7, -1, 4]),
                ("Orco", [5, -2, -6, -4, 3]),
            ]
        );
    }

    /// Un `Balance.dat` editado reemplaza al del servidor; sin archivo no hay razas.
    #[test]
    fn razas_de_balance() {
        let tmp = std::env::temp_dir().join(format!("coverao-balance-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let ruta = tmp.join("Balance.dat");
        assert!(razas(&ruta).is_empty());
        std::fs::write(
            &ruta,
            "[MODRAZA]\r\nHumanoFuerza=+3\r\nHumanoAgilidad=-2\r\nHumanoConstitucion=2.5\r\nOrcoCarisma=-1.5\r\n",
        )
        .unwrap();
        let r = razas(&ruta);
        let _ = std::fs::remove_dir_all(&tmp);
        assert_eq!(r.len(), 6);
        assert_eq!(r[0].nombre, "Humano");
        // 2,5 → 2 (redondeo bancario, como VB6).
        assert_eq!(r[0].modificadores, [3, -2, 0, 0, 2]);
        assert_eq!(r[5].nombre, "Orco");
        assert_eq!(r[5].modificadores, [0, 0, 0, -2, 0]);
    }

    /// Los editados reemplazan al original; los mapas sin distinguir mayúsculas.
    #[test]
    fn editados_encima() {
        if !servidor().join("Dat").is_dir() {
            return;
        }
        let tmp = std::env::temp_dir().join(format!("coverao-datos-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(tmp.join("Dat")).unwrap();
        std::fs::create_dir_all(tmp.join("Maps")).unwrap();
        // NPCs.dat editado: el Lobo da GiveGLD=10 y tira 2 objetos.
        std::fs::write(
            tmp.join("Dat/npcs.DAT"),
            "[NPC501]\r\nName=Lobo Editado\r\nAttackable=1\r\nHostile=1\r\nGiveEXP=1.5\r\nGiveGLD=10\r\nMaxHP=80\r\nNROITEMS=2\r\nObj1=414-3\r\nObj2=38-5\r\n",
        )
        .unwrap();
        // El mapa 2 editado (con otro nombre de archivo en mayúsculas) es una copia del 1.
        std::fs::copy(
            servidor().join("Maps/mapa1.csm"),
            tmp.join("Maps/MAPA2.CSM"),
        )
        .unwrap();
        let d = armar(&Origen {
            servidor: servidor(),
            editados: Some(tmp.clone()),
        })
        .unwrap();
        let _ = std::fs::remove_dir_all(&tmp);
        let lobo = &d.npcs[&501];
        assert_eq!(lobo.nombre, "Lobo Editado");
        assert_eq!(lobo.exp, 300);
        assert_eq!(lobo.oro, 400);
        assert_eq!(lobo.drops.len(), 2);
        assert_eq!((lobo.drops[1].obj, lobo.drops[1].cantidad), (38, 5));
        assert_eq!(d.mapas[&2].nombre, "Ullathorpe");
        // Con el NPCs.dat editado, los NPCs que no están ahí no aparecen.
        assert!(d.mapas[&2].npcs.iter().all(|e| d.npcs.contains_key(&e.npc)));
    }

    /// D-075: `faccion`, `ciudad` y `ciudad_segura` salen de `datos-editados/Dat/CiudadesFaccion.dat`.
    #[test]
    fn faccion_de_las_ciudades() {
        let editados = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        if !servidor().join("Dat").is_dir() || !editados.join("Dat").is_dir() {
            return;
        }
        let d = armar(&Origen {
            servidor: servidor(),
            editados: Some(editados),
        })
        .unwrap();
        let m = |n: i32| {
            let m = &d.mapas[&n];
            (m.faccion.as_str(), m.ciudad.as_str(), m.ciudad_segura)
        };
        assert_eq!(m(1), ("Real", "Ullathorpe", true));
        assert_eq!(m(151), ("Real", "Arghâl", true));
        assert_eq!(m(184), ("Milicia", "Suramei", true));
        assert_eq!(m(815), ("Milicia", "Avanzada Republicana", true));
        assert_eq!(m(806), ("Milicia", "Avanzada Republicana", false));
        assert_eq!(m(180), ("Caos", "Orac", true));
        assert_eq!(m(218), ("Neutral", "Tiama", true));
        // D-235: el Newbie Dungeon es zona segura neutral.
        assert_eq!(m(37), ("Neutral", "Newbie Dungeon", true));
        assert_eq!(m(68), ("", "", false));
        // Sin el archivo (sólo Servidor/) ningún mapa tiene facción.
        let s = armar(&Origen {
            servidor: servidor(),
            editados: None,
        })
        .unwrap();
        assert!(s.mapas.values().all(|m| m.faccion.is_empty()));
    }

    #[test]
    fn efecto_de_armas_y_armaduras() {
        let nada = |_: i32| None;
        let arma = ObjData {
            obj_type: OT_WEAPON,
            min_hit: 4,
            max_hit: 8,
            ..Default::default()
        };
        assert_eq!(efecto(&arma, &nada, &nada), "Golpe 4-8");
        let casco = ObjData {
            obj_type: OT_ARMADURA,
            min_def: 2,
            max_def: 5,
            ..Default::default()
        };
        let anillo = ObjData { obj_type: 18, efecto_magico: 3, que_skill: 6, cuanto_aumento: 40, ..Default::default() };
        assert_eq!(
            efecto(&anillo, &nada, &nada),
            "+40 a la skill Armas de proyectiles mientras está puesto (cuenta hasta 100)"
        );
        assert_eq!(efecto(&casco, &nada, &nada), "Defensa 2-5");
        let roja = ObjData {
            obj_type: OT_POCIONES,
            tipo_pocion: 3,
            min_modificador: 30,
            max_modificador: 50,
            ..Default::default()
        };
        assert_eq!(efecto(&roja, &nada, &nada), "Cura 30-50 de vida");
    }
}
