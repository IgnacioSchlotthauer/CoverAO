//! Familiares por clase (D-350..D-355, `[compat] familiares`), como en CoverAO Expansiones.
//!
//! Fuentes: `Documentos/Notas de version.txt` de Expansiones ("[ FAMILIARES ]": casteo de 3 s,
//! panel con barras, EXP propia, hasta 550 de vida al nivel 50, la tormenta del elemental de
//! fuego cada 6 s pegado al objetivo, click derecho sobre un NPC lo manda a atacar, canal
//! MASCOTA, la veterinaria lo cura y lo revive, se retira solo al salir), su wiki
//! (`wiki_domarmascotas.jpg`: magos, cazadores y druidas tienen mascota "desde el nacimiento";
//! el mago elige entre elementales de fuego, tierra y agua, Ely y Fuego fatuo; cazador y druida
//! entre lobo, oso pardo, ent y tigre), sus textos (`locale_smg_es.ind`, `locale_spl_es.ind`:
//! hechizo "Llamado al familiar" que "llama o retira tu familiar", color `FONTTYPE_FAMILIAR`
//! 132,219,130 en negrita) y nuestros datos: el hechizo 59 "Llamado al familiar" (`Tipo=6`) y
//! las plantillas de familiar de `NPCs.dat` (`[NPC126]`..`[NPC133]`, `[NPC145]`, marcadas
//! `'FAMILIAR`). Ni el VB6 ni V0.9 los implementan (V0.9 sólo declara `uFamiliar = 6`).
//!
//! - El familiar no es una mascota del VB6: no ocupa `MascotasIndex` (no se guarda en
//!   `[MASCOTAS]` ni lo mueve `WarpMascotas`), pero su NPC tiene `MaestroUser` = el dueño, así
//!   que la IA de mascotas (seguir al amo, `AiNpcAtacaNpc`, `SeguirAgresor`) lo maneja.
//! - Se guarda en una sección nueva `[FAMILIAR]` del charfile; el resto queda como en el VB6.
//! - El cliente viejo lo llama con el hechizo (no tiene el panel).
//!
//! D-351: varias clases eligen entre los tres elementales y la Ely (más el Fuego fatuo el mago y
//! las bestias druida y cazador), una sola vez y con el familiar retirado (`/FAMILIAR TIPO n`
//! o el panel). Cada criatura tiene habilidades que se suman o mejoran en los niveles 1, 15, 30
//! y 39 ([`habilidades_activas`]), con hechizos de `Hechizos.dat` por número (daño, curación, FX y
//! sonido del juego). Las descripciones son las de Expansiones (`locale_gui_es.ind`).
//!
//! D-352: las habilidades mejoran cada 3 niveles ([`mejoras`], [`Paso`]): en el 1, en cada
//! múltiplo de 3 hasta el 48 y en el 50 cada criatura recibe algo concreto.
//!
//! D-424 (pedido del dueño del juego: "que puedas levear todas las mascotas, y que vos tengas
//! forma de seleccionar cuál castear"): el personaje tiene **todas** las criaturas de su clase,
//! cada una con su propio nivel, experiencia, vida, nombre y estado ([`Progreso`]); elige cuál
//! llama "Llamado al familiar" (`/FAMILIAR ELEGIR n`, alias `TIPO`, o el panel). Cambiar con el
//! familiar afuera lo retira primero; entre cambios hay [`ESPERA_CAMBIO_MS`]. La experiencia va
//! sólo al que pelea. Se guardan todas en `[FAMILIARES]` (el elegido sigue en `[FAMILIAR]`,
//! como antes: un charfile viejo pasa su familiar al lugar de esa criatura).

use crate::inv::distancia;
use crate::npc::tipo_ai;
use crate::send::{font, SendTarget};
use crate::sociales::NO_HABILITADO;
use crate::usuarios::{chat_over_head, VB_WHITE};
use crate::world::World;
use ao_data::consts::{class, trigger};
use ao_data::maps::WorldPos;
use ao_data::spells::Hechizo;
use ao_protocol::extra::{estado_familiar, FamiliarPropio, HabilidadFamiliar, InfoFamiliar, OpcionFamiliar};
use ao_protocol::{PaqueteExtra, ServerPacket};
use vb6compat::ini::ProfileFile;
use vb6compat::VbResult;

/// `Tipo` de `Hechizos.dat` de "Llamado al familiar" (59) y "Señal a tu mascota" (61); V0.9 lo
/// declara como `uFamiliar = 6` (Declares.bas:303).
pub const TIPO_HECHIZO_FAMILIAR: i32 = 6;
/// Hechizo "Llamado al familiar" si no se encuentra por nombre.
pub const HECHIZO_FAMILIAR: i16 = 59;
/// Nivel máximo del familiar.
pub const NIVEL_MAX: u8 = 50;
/// Vida al nivel máximo (Expansiones: "hasta 550 de HP al nivel 50").
pub const VIDA_NIVEL_MAX: i32 = 550;
/// Casteo de la invocación.
pub const TIEMPO_INVOCACION_MS: i32 = 3000;
/// Tormenta del elemental de fuego.
pub const INTERVALO_TORMENTA_MS: i32 = 6000;
/// Tras recibir daño no se lo puede retirar durante este tiempo ("No puedes desinvocar a tu
/// familiar en este momento.").
pub const RETIRO_TRAS_GOLPE_MS: i32 = 5000;
/// Plantilla del elemental de fuego familiar (`[NPC128] 'FAMILIAR`).
pub const NPC_ELEMENTAL_FUEGO: i16 = 128;
/// Distancia más allá de la cual el familiar se trae junto al dueño (se teletransportó).
pub const DISTANCIA_PERDIDO: i32 = 14;
/// Distancia máxima a la que sale a pelear contra lo que ataca o atacó el dueño.
pub const DISTANCIA_PELEA: i32 = 10;
/// Alcance de los hechizos del familiar (D-351) y de "Provocar".
pub const DISTANCIA_HECHIZO: i32 = 8;
/// Aviso a una clase sin familiar.
pub const SIN_FAMILIAR: &str = "Tu clase no tiene familiar: lo tienen magos, clérigos, bardos, nigromantes, druidas y cazadores.";
/// Largo máximo del nombre.
pub const MAX_NOMBRE: usize = 20;
/// D-424: espera entre dos cambios de familiar elegido (que no se pueda cambiar en medio de
/// una pelea para tener siempre uno sano).
pub const ESPERA_CAMBIO_MS: i32 = 10_000;
/// Color del canal MASCOTA (`FONTTYPE_FAMILIAR` de Expansiones, en negrita).
pub const COLOR_MASCOTA: &str = "~132~219~130~1~0";

/// Plantillas de `NPCs.dat` de los familiares (`'FAMILIAR`).
pub const NPC_FUEGO_FATUO: i16 = 126;
pub const NPC_ELEMENTAL_AGUA: i16 = 127;
pub const NPC_ELEMENTAL_TIERRA: i16 = 129;
pub const NPC_TIGRE: i16 = 130;
pub const NPC_OSO_PARDO: i16 = 131;
pub const NPC_ELY: i16 = 132;
pub const NPC_LOBO: i16 = 133;
pub const NPC_ENT: i16 = 145;

/// Todas las plantillas de familiar (las de `[FAMILIARES]` del charfile, D-424).
pub const TODAS_LAS_CRIATURAS: [i16; 9] =
    [NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_TIERRA, NPC_ELY, NPC_FUEGO_FATUO, NPC_TIGRE, NPC_LOBO, NPC_OSO_PARDO, NPC_ENT];

/// Los tres elementales y la Ely, en el orden de la pantalla de Expansiones
/// (`locale_gui_es.ind`: Elemental De Fuego, De Agua, De Tierra, Ely).
const MAGICOS: [i16; 4] = [NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_TIERRA, NPC_ELY];

/// Familiares que puede tener una clase; el primero es el que recibe al empezar (D-351).
///
/// La wiki de Expansiones (`wiki_domarmascotas.jpg`) da al mago los tres elementales, la Ely y
/// el Fuego fatuo, y a cazador y druida lobo, oso pardo, ent y tigre; el dueño del juego
/// recuerda que "varias clases" elegían entre los tres elementales y la Ely: se los damos
/// también a las otras clases mágicas (clérigo, bardo, nigromante) y al druida además de sus
/// bestias.
pub fn tipos_de_clase(clase: u8) -> &'static [i16] {
    match clase {
        class::MAGO => &[NPC_ELEMENTAL_FUEGO, NPC_ELEMENTAL_AGUA, NPC_ELEMENTAL_TIERRA, NPC_ELY, NPC_FUEGO_FATUO],
        class::CLERIGO | class::BARDO | class::NIGROMANTE => &MAGICOS,
        class::DRUIDA => &[
            NPC_OSO_PARDO,
            NPC_LOBO,
            NPC_ENT,
            NPC_TIGRE,
            NPC_ELEMENTAL_FUEGO,
            NPC_ELEMENTAL_AGUA,
            NPC_ELEMENTAL_TIERRA,
            NPC_ELY,
        ],
        class::CAZADOR => &[NPC_LOBO, NPC_TIGRE, NPC_OSO_PARDO, NPC_ENT],
        _ => &[],
    }
}

/// Descripción de la criatura en la pantalla de elegir familiar de Expansiones
/// (`locale_gui_es.ind`, renglones 271-288).
pub fn descripcion_tipo(tipo: i16) -> &'static str {
    match tipo {
        NPC_ELEMENTAL_FUEGO => "Hecho de puro fuego, lanzará tormentas sobre tus contrincantes.",
        NPC_ELEMENTAL_AGUA => "Con su cuerpo acuoso paralizará a tus enemigos.",
        NPC_ELEMENTAL_TIERRA => "Sus fuertes brazos inmovilizarán cualquier criatura viviente.",
        NPC_ELY => "Te protegerá constantemente con sus conjuros defensivos.",
        NPC_FUEGO_FATUO => "Débil pero con gran poder mágico, siempre estará a tu lado.",
        NPC_TIGRE => "Poseen grandes y filosas garras para atacar a tus oponentes.",
        NPC_LOBO => "Astutos y arrogantes, su mordedura causa estragos en sus víctimas.",
        NPC_OSO_PARDO => "Se caracterizan por ser territoriales y muy resistentes.",
        NPC_ENT => "¡Esta robusta criatura te defenderá cual muro de piedra!",
        _ => "",
    }
}

/// Qué hace una habilidad del familiar (D-351).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Efecto {
    /// Lanza el hechizo de daño a la criatura con la que pelea (la suya o la del dueño).
    Dano,
    /// Paraliza o inmoviliza (según el hechizo) a esa criatura, si no es inmune
    /// (`AfectaParalisis`).
    Paraliza,
    /// Cura al dueño cuando tiene menos de `umbral` % de vida.
    Cura { umbral: i32 },
    /// Le quita la parálisis al dueño.
    QuitaParalisis,
    /// Le quita el veneno al dueño.
    CuraVeneno,
    /// Tormenta de fuego pegado a su objetivo: un golpe del familiar a cada criatura a
    /// `radio` baldosas del objetivo.
    Tormenta { radio: i16 },
    /// Atrae hacia el familiar a las criaturas que atacan al dueño: la última que lo atacó y,
    /// con `radio` > 0, todas las que lo tienen de objetivo a `radio` baldosas.
    Provoca { radio: i16 },
    /// Pasiva: defensa extra.
    Defensa { extra: i16 },
    /// Pasiva: golpe cuerpo a cuerpo `pct` % más fuerte.
    Golpe { pct: i32 },
}

/// Una habilidad que el familiar usa, ya con las mejoras de su nivel (D-351).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Habilidad {
    /// Nivel desde el que la tiene.
    pub nivel: u8,
    /// Las mejoras nombran la habilidad por su clave.
    pub clave: &'static str,
    pub nombre: &'static str,
    pub desc: &'static str,
    pub efecto: Efecto,
    /// Hechizo de `Hechizos.dat` cuyo daño o curación, FX y sonido usa (0: ninguno).
    pub hechizo: i16,
    /// Cada cuánto la usa.
    pub cada_ms: i32,
    /// Daño o curación en % del del hechizo (o del golpe del familiar en la tormenta).
    pub potencia: i32,
    /// Parálisis en % de `IntervaloParalizado`.
    pub duracion: i32,
}

const fn hab(clave: &'static str, nombre: &'static str, desc: &'static str, efecto: Efecto, hechizo: i16, cada_ms: i32) -> Habilidad {
    Habilidad { nivel: 0, clave, nombre, desc, efecto, hechizo, cada_ms, potencia: 100, duracion: 60 }
}

/// Una mejora del familiar (D-351, "cada 3 niveles mejora", pedido del dueño del juego).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Paso {
    /// Habilidad nueva.
    Aprende(Habilidad),
    /// La habilidad pasa al hechizo siguiente de su familia (la potencia vuelve a 100 %).
    Hechizo(&'static str, i16, &'static str),
    /// La usa más seguido (ms).
    Cada(&'static str, i32),
    /// Más daño o curación (% del hechizo).
    Potencia(&'static str, i32),
    /// Cura antes (% de vida del dueño).
    Umbral(&'static str, i32),
    /// Más área (tormenta) o alcance (provocar).
    Radio(&'static str, i16),
    /// Parálisis más larga (% de `IntervaloParalizado`).
    Duracion(&'static str, i32),
    /// Defensa extra (total).
    Defensa(i16),
    /// Golpe cuerpo a cuerpo extra (total, %).
    Golpe(i32),
}

/// Una mejora y el nivel en que llega.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Mejora {
    pub nivel: u8,
    pub paso: Paso,
}

const fn m(nivel: u8, paso: Paso) -> Mejora {
    Mejora { nivel, paso }
}

/// Hechizos de `Hechizos.dat` que usan los familiares.
pub mod hechizo {
    pub const CURAR_VENENO: i16 = 1;
    pub const PROYECTIL_MAGICO: i16 = 2;
    pub const CURAR_GRAVES: i16 = 5;
    pub const SAETA_IGNEA: i16 = 6;
    pub const PROYECTIL_ELECTRICO: i16 = 7;
    pub const PARALIZAR: i16 = 9;
    pub const REMOVER_PARALISIS: i16 = 10;
    pub const TORMENTA_DE_FUEGO: i16 = 15;
    pub const INMOVILIZAR: i16 = 24;
    pub const INCINERAR: i16 = 56;
    pub const TORNADO: i16 = 65;
    pub const CURAR_CRITICAS: i16 = 67;
    pub const MISIL_MAGICO: i16 = 92;
    pub const DESCARGA_ELECTRICA: i16 = 93;
}

/// Cada cuántos niveles mejora (y el 50, el último).
pub const CADA_NIVELES: u8 = 3;

use Paso::*;

const ELY: &[Mejora] = &[
    m(1, Aprende(hab("ataque", "Proyectil mágico", "Lanza Proyectil mágico a la criatura con la que peleás.", Efecto::Dano, hechizo::PROYECTIL_MAGICO, 4000))),
    m(3, Potencia("ataque", 115)),
    m(6, Cada("ataque", 3500)),
    m(9, Potencia("ataque", 130)),
    m(12, Hechizo("ataque", hechizo::MISIL_MAGICO, "Misil mágico")),
    m(15, Aprende(hab("cura", "Curar heridas graves", "Te cura cuando te queda poca vida.", Efecto::Cura { umbral: 50 }, hechizo::CURAR_GRAVES, 6000))),
    m(18, Umbral("cura", 60)),
    m(21, Cada("cura", 5000)),
    m(24, Cada("ataque", 3000)),
    m(27, Potencia("cura", 120)),
    m(30, Aprende(hab("control", "Paralizar", "Paraliza a la criatura con la que peleás.", Efecto::Paraliza, hechizo::PARALIZAR, 20000))),
    m(33, Duracion("control", 80)),
    m(36, Cada("control", 16000)),
    m(39, Hechizo("cura", hechizo::CURAR_CRITICAS, "Curar heridas críticas")),
    m(39, Aprende(hab("paralisis", "Remover parálisis", "Te quita la parálisis.", Efecto::QuitaParalisis, hechizo::REMOVER_PARALISIS, 4000))),
    m(42, Aprende(hab("veneno", "Curar veneno", "Te quita el veneno.", Efecto::CuraVeneno, hechizo::CURAR_VENENO, 4000))),
    m(42, Umbral("cura", 70)),
    m(45, Duracion("control", 100)),
    m(45, Potencia("ataque", 115)),
    m(48, Umbral("cura", 75)),
    m(48, Cada("cura", 4000)),
    m(50, Cada("control", 12000)),
    m(50, Potencia("ataque", 130)),
];

const FUEGO: &[Mejora] = &[
    m(1, Aprende(hab("tormenta", "Tormenta de fuego", "Pegado a su objetivo, quema a las criaturas de alrededor con su golpe.", Efecto::Tormenta { radio: 1 }, hechizo::TORMENTA_DE_FUEGO, 6000))),
    m(3, Potencia("tormenta", 110)),
    m(6, Cada("tormenta", 5500)),
    m(9, Potencia("tormenta", 120)),
    m(12, Cada("tormenta", 5000)),
    m(15, Aprende(hab("ataque", "Saeta ígnea", "Lanza Saeta ígnea a la criatura con la que pelea, aunque esté lejos.", Efecto::Dano, hechizo::SAETA_IGNEA, 5000))),
    m(18, Potencia("ataque", 115)),
    m(21, Cada("ataque", 4500)),
    m(24, Potencia("tormenta", 130)),
    m(27, Hechizo("ataque", hechizo::INCINERAR, "Incinerar")),
    m(30, Cada("tormenta", 4000)),
    m(33, Potencia("ataque", 115)),
    m(36, Cada("ataque", 4000)),
    m(39, Radio("tormenta", 2)),
    m(42, Potencia("tormenta", 140)),
    m(45, Potencia("ataque", 130)),
    m(48, Cada("tormenta", 3500)),
    m(50, Cada("ataque", 3500)),
];

const AGUA: &[Mejora] = &[
    m(1, Aprende(hab("control", "Paralizar", "Paraliza a la criatura con la que peleás.", Efecto::Paraliza, hechizo::PARALIZAR, 20000))),
    m(3, Duracion("control", 70)),
    m(6, Cada("control", 18000)),
    m(9, Duracion("control", 80)),
    m(12, Cada("control", 16000)),
    m(15, Aprende(hab("ataque", "Proyectil eléctrico", "Lanza Proyectil eléctrico a la criatura con la que pelea.", Efecto::Dano, hechizo::PROYECTIL_ELECTRICO, 8000))),
    m(18, Potencia("ataque", 115)),
    m(21, Cada("ataque", 7000)),
    m(24, Duracion("control", 90)),
    m(27, Cada("ataque", 6000)),
    m(30, Aprende(hab("paralisis", "Remover parálisis", "Te quita la parálisis.", Efecto::QuitaParalisis, hechizo::REMOVER_PARALISIS, 8000))),
    m(33, Cada("paralisis", 6000)),
    m(36, Hechizo("ataque", hechizo::DESCARGA_ELECTRICA, "Descarga eléctrica")),
    m(39, Hechizo("control", hechizo::TORNADO, "Tornado")),
    m(39, Cada("control", 14000)),
    m(42, Duracion("control", 100)),
    m(45, Potencia("ataque", 115)),
    m(48, Cada("ataque", 5000)),
    m(50, Cada("control", 12000)),
    m(50, Duracion("control", 110)),
];

const TIERRA: &[Mejora] = &[
    m(1, Aprende(hab("control", "Inmovilizar", "Inmoviliza a la criatura con la que peleás.", Efecto::Paraliza, hechizo::INMOVILIZAR, 20000))),
    m(3, Defensa(1)),
    m(6, Duracion("control", 70)),
    m(9, Cada("control", 18000)),
    m(12, Defensa(2)),
    m(15, Aprende(hab("provoca", "Provocar", "La criatura que te ataca pasa a atacarlo a él.", Efecto::Provoca { radio: 0 }, 0, 10000))),
    m(18, Cada("provoca", 9000)),
    m(21, Defensa(3)),
    m(24, Duracion("control", 80)),
    m(27, Cada("provoca", 8000)),
    m(30, Defensa(5)),
    m(30, Cada("control", 14000)),
    m(33, Duracion("control", 90)),
    m(36, Cada("provoca", 7000)),
    m(39, Radio("provoca", 4)),
    m(42, Defensa(6)),
    m(45, Radio("provoca", 6)),
    m(45, Duracion("control", 100)),
    m(48, Radio("provoca", 8)),
    m(48, Defensa(7)),
    m(50, Cada("control", 12000)),
    m(50, Cada("provoca", 6000)),
];

const FATUO: &[Mejora] = &[
    m(1, Aprende(hab("ataque", "Proyectil mágico", "Lanza Proyectil mágico a la criatura con la que pelea.", Efecto::Dano, hechizo::PROYECTIL_MAGICO, 4000))),
    m(3, Potencia("ataque", 115)),
    m(6, Cada("ataque", 3750)),
    m(9, Potencia("ataque", 130)),
    m(12, Hechizo("ataque", hechizo::MISIL_MAGICO, "Misil mágico")),
    m(15, Potencia("ataque", 110)),
    m(18, Cada("ataque", 3500)),
    m(21, Potencia("ataque", 120)),
    m(24, Hechizo("ataque", hechizo::DESCARGA_ELECTRICA, "Descarga eléctrica")),
    m(27, Potencia("ataque", 110)),
    m(30, Cada("ataque", 3250)),
    m(33, Potencia("ataque", 120)),
    m(36, Cada("ataque", 3000)),
    m(39, Potencia("ataque", 130)),
    m(42, Cada("ataque", 2900)),
    m(45, Potencia("ataque", 140)),
    m(48, Cada("ataque", 2800)),
    m(50, Potencia("ataque", 150)),
];

/// Las bestias (lobo, tigre, oso pardo, ent) pelean cuerpo a cuerpo: mejoran el golpe y la
/// defensa.
const BESTIA: &[Mejora] = &[
    m(3, Golpe(4)),
    m(6, Defensa(1)),
    m(9, Golpe(8)),
    m(12, Defensa(2)),
    m(15, Golpe(12)),
    m(18, Defensa(3)),
    m(21, Golpe(16)),
    m(24, Defensa(4)),
    m(27, Golpe(20)),
    m(30, Defensa(5)),
    m(33, Golpe(24)),
    m(36, Defensa(6)),
    m(39, Golpe(28)),
    m(42, Defensa(7)),
    m(45, Golpe(32)),
    m(48, Defensa(8)),
    m(50, Golpe(36)),
];

/// Todas las mejoras de una criatura, de menor a mayor nivel.
pub fn mejoras(tipo: i16) -> &'static [Mejora] {
    match tipo {
        NPC_ELY => ELY,
        NPC_ELEMENTAL_FUEGO => FUEGO,
        NPC_ELEMENTAL_AGUA => AGUA,
        NPC_ELEMENTAL_TIERRA => TIERRA,
        NPC_FUEGO_FATUO => FATUO,
        NPC_TIGRE | NPC_LOBO | NPC_OSO_PARDO | NPC_ENT => BESTIA,
        _ => &[],
    }
}

fn aplicar(v: &mut Vec<Habilidad>, paso: &Paso, nivel: u8) {
    let buscar = |v: &mut Vec<Habilidad>, c: &str| v.iter_mut().position(|h| h.clave == c);
    match *paso {
        Aprende(h) => {
            let h = Habilidad { nivel, ..h };
            match buscar(v, h.clave) {
                Some(i) => v[i] = h,
                None => v.push(h),
            }
        }
        Defensa(extra) => match buscar(v, "defensa") {
            Some(i) => v[i].efecto = Efecto::Defensa { extra },
            None => v.push(Habilidad { nivel, ..hab("defensa", "Piel dura", "Defensa extra.", Efecto::Defensa { extra }, 0, 0) }),
        },
        Golpe(pct) => match buscar(v, "golpe") {
            Some(i) => v[i].efecto = Efecto::Golpe { pct },
            None => v.push(Habilidad { nivel, ..hab("golpe", "Golpe feroz", "Golpe más fuerte.", Efecto::Golpe { pct }, 0, 0) }),
        },
        _ => {
            let c = match *paso {
                Hechizo(c, ..) | Cada(c, _) | Potencia(c, _) | Umbral(c, _) | Radio(c, _) | Duracion(c, _) => c,
                _ => return,
            };
            let Some(i) = buscar(v, c) else { return };
            let h = &mut v[i];
            match *paso {
                Hechizo(_, n, nombre) => {
                    h.hechizo = n;
                    h.nombre = nombre;
                    h.potencia = 100;
                }
                Cada(_, ms) => h.cada_ms = ms,
                Potencia(_, p) => h.potencia = p,
                Duracion(_, p) => h.duracion = p,
                Umbral(_, u) => {
                    if let Efecto::Cura { umbral } = &mut h.efecto {
                        *umbral = u;
                    }
                }
                Radio(_, r) => match &mut h.efecto {
                    Efecto::Tormenta { radio } | Efecto::Provoca { radio } => *radio = r,
                    _ => {}
                },
                _ => {}
            }
        }
    }
}

/// Las habilidades que usa a `nivel`, con todas las mejoras hasta ese nivel.
pub fn habilidades_activas(tipo: i16, nivel: u8) -> Vec<Habilidad> {
    let mut v = Vec::new();
    for x in mejoras(tipo).iter().filter(|x| x.nivel <= nivel) {
        aplicar(&mut v, &x.paso, x.nivel);
    }
    v
}

/// Las mejoras de un nivel exacto.
pub fn mejoras_del_nivel(tipo: i16, nivel: u8) -> impl Iterator<Item = &'static Mejora> {
    mejoras(tipo).iter().filter(move |x| x.nivel == nivel)
}

/// El próximo nivel con mejora después de `nivel`.
pub fn proximo_nivel_mejora(tipo: i16, nivel: u8) -> Option<u8> {
    mejoras(tipo).iter().map(|x| x.nivel).find(|&n| n > nivel)
}

fn segundos(ms: i32) -> String {
    let s = format!("{:.2}", ms as f64 / 1000.0);
    s.trim_end_matches('0').trim_end_matches('.').replace('.', ",")
}

/// Título y descripción de una mejora, para el panel y el aviso al subir de nivel.
pub fn texto_mejora(tipo: i16, x: &Mejora) -> (String, String) {
    let antes = habilidades_activas(tipo, x.nivel.saturating_sub(1));
    let nombre = |c: &'static str| antes.iter().find(|h| h.clave == c).map(|h| h.nombre).unwrap_or(c);
    let previa = |c: &str| antes.iter().find(|h| h.clave == c).copied();
    match x.paso {
        Aprende(h) => (h.nombre.to_string(), format!("{} {}", h.desc, resumen_valores(&Habilidad { nivel: x.nivel, ..h }))),
        Hechizo(c, _, n) => (n.to_string(), format!("{} pasa a ser {n}.", nombre(c))),
        Cada(c, ms) => (
            format!("{}: cada {} s", nombre(c), segundos(ms)),
            format!("La usa más seguido (antes cada {} s).", previa(c).map(|h| segundos(h.cada_ms)).unwrap_or_default()),
        ),
        Potencia(c, p) => {
            let antes = previa(c).map(|h| h.potencia).unwrap_or(100);
            let que = if previa(c).is_some_and(|h| matches!(h.efecto, Efecto::Cura { .. })) { "Cura" } else { "Daño" };
            (format!("{}: {p}% de potencia", nombre(c)), format!("{que} {p}% del hechizo (antes {antes}%)."))
        }
        Umbral(c, u) => (format!("{}: bajo el {u}% de vida", nombre(c)), format!("Te cura cuando tenés menos del {u}% de vida.")),
        Radio(c, r) => match previa(c).map(|h| h.efecto) {
            Some(Efecto::Tormenta { .. }) => {
                let b = (2 * r + 1) * (2 * r + 1);
                (format!("{}: {b} baldosas", nombre(c)), format!("Quema las {b} baldosas alrededor del objetivo."))
            }
            _ => (format!("{}: a {r} baldosas", nombre(c)), format!("Provoca a todas las criaturas que te atacan a {r} baldosas.")),
        },
        Duracion(c, p) => (format!("{}: parálisis más larga", nombre(c)), format!("Dura el {p}% de la de un hechizo de jugador.")),
        Defensa(d) => (format!("Defensa +{d}"), format!("Tiene {d} de defensa extra.")),
        Golpe(p) => (format!("Golpe +{p}%"), format!("Su golpe es un {p}% más fuerte.")),
    }
}

/// Cómo está una habilidad (cada cuánto, potencia, umbral...), en pocas palabras.
pub fn resumen_valores(h: &Habilidad) -> String {
    let cada = if h.cada_ms > 0 { format!("cada {} s", segundos(h.cada_ms)) } else { String::new() };
    let extra = match h.efecto {
        Efecto::Dano => format!("{}%", h.potencia),
        Efecto::Cura { umbral } => format!("bajo el {umbral}%, {}%", h.potencia),
        Efecto::Paraliza => format!("dura {}%", h.duracion),
        Efecto::Tormenta { radio } => format!("{} baldosas, {}% del golpe", (2 * radio + 1) * (2 * radio + 1), h.potencia),
        Efecto::Provoca { radio } if radio > 0 => format!("a {radio} baldosas"),
        Efecto::Defensa { extra } => format!("+{extra} de defensa"),
        Efecto::Golpe { pct } => format!("+{pct}% de golpe"),
        _ => String::new(),
    };
    let partes: Vec<String> = [cada, extra].into_iter().filter(|s| !s.is_empty()).collect();
    if partes.is_empty() {
        String::new()
    } else {
        format!("({})", partes.join(", "))
    }
}

/// Defensa extra de las pasivas.
pub fn defensa_extra(tipo: i16, nivel: u8) -> i16 {
    habilidades_activas(tipo, nivel)
        .iter()
        .map(|h| if let Efecto::Defensa { extra } = h.efecto { extra } else { 0 })
        .sum()
}

/// Golpe extra (%) de las pasivas.
pub fn golpe_extra(tipo: i16, nivel: u8) -> i32 {
    habilidades_activas(tipo, nivel)
        .iter()
        .map(|h| if let Efecto::Golpe { pct } = h.efecto { pct } else { 0 })
        .sum()
}

/// Experiencia para pasar del nivel `nivel` al siguiente (0 en el máximo). D-513: era
/// `20 * n * n`, de cuando se subía mucho más rápido; llegaba al 50 en unas 15 horas de pelea.
pub fn exp_siguiente(nivel: u8) -> i32 {
    if nivel >= NIVEL_MAX {
        0
    } else {
        let n = nivel.max(1) as i32;
        100 * n * n
    }
}

/// Valores de la plantilla de `NPCs.dat` (nivel 1).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BaseFamiliar {
    pub nombre: String,
    pub cuerpo: i16,
    pub cabeza: i16,
    pub max_hp: i32,
    pub min_hit: i16,
    pub max_hit: i16,
    pub ataque: i32,
    pub evasion: i32,
}

/// Lo que mejora con el nivel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StatsFamiliar {
    pub max_hp: i32,
    pub min_hit: i16,
    pub max_hit: i16,
    pub ataque: i32,
    pub evasion: i32,
    pub def: i16,
}

/// Stats a un nivel: la vida sube pareja de la de la plantilla a 550 en el 50; el golpe sube
/// 1 y 1,5 por nivel, el poder de ataque 3, la evasión 2 y la defensa 1 cada 5 niveles.
pub fn stats_nivel(b: &BaseFamiliar, nivel: u8) -> StatsFamiliar {
    let n = nivel.clamp(1, NIVEL_MAX) as i32 - 1;
    let base_hp = b.max_hp.clamp(1, VIDA_NIVEL_MAX);
    StatsFamiliar {
        max_hp: base_hp + (VIDA_NIVEL_MAX - base_hp) * n / (NIVEL_MAX as i32 - 1),
        min_hit: (b.min_hit as i32 + n) as i16,
        max_hit: (b.max_hit.max(b.min_hit) as i32 + n * 3 / 2) as i16,
        ataque: b.ataque + n * 3,
        evasion: b.evasion + n * 2,
        def: (n / 5) as i16,
    }
}

/// Habilidades especiales para el panel (en texto, también lo lee el cliente de versión 5):
/// lo que usa ahora y la próxima mejora, con su nivel.
pub fn habilidad(tipo: i16, nivel: u8) -> String {
    let activas = habilidades_activas(tipo, nivel);
    let mut t = if activas.is_empty() {
        "Ninguna todavía: pelea cuerpo a cuerpo. Ataca lo que te ataca y lo que atacás; click derecho sobre una criatura lo manda a atacarla.".to_string()
    } else {
        let v: Vec<String> = activas.iter().map(|h| format!("{} {}", h.nombre, resumen_valores(h))).collect();
        format!("Ahora: {}.", v.join("; "))
    };
    if let Some(n) = proximo_nivel_mejora(tipo, nivel) {
        let v: Vec<String> = mejoras_del_nivel(tipo, n).map(|x| texto_mejora(tipo, x).0).collect();
        t.push_str(&format!(" Próxima mejora, en el nivel {n}: {}.", v.join(" y ")));
    }
    t
}

/// Nombre aceptable para un familiar: letras y espacios.
pub fn nombre_valido(n: &str) -> bool {
    let n = n.trim();
    !n.is_empty() && n.chars().count() <= MAX_NOMBRE && n.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
}

/// Una invocación en curso.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Invocacion {
    pub inicio: i32,
    pub pos: WorldPos,
    /// Vida del dueño al empezar (si baja, lo golpearon y se corta).
    pub hp: i16,
}

/// D-424: el progreso de una criatura que no es la elegida (la elegida vive en los campos de
/// [`Familiar`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progreso {
    pub tipo: i16,
    pub nombre: String,
    pub nombre_elegido: bool,
    pub nivel: u8,
    pub exp: i32,
    pub min_hp: i32,
    pub muerto: bool,
}

impl Progreso {
    /// `Nivel|Exp|MinHP|Muerto|NombreElegido|Nombre` (el nombre es sólo letras y espacios).
    fn texto(&self) -> String {
        let b = |v: bool| if v { 1 } else { 0 };
        format!("{}|{}|{}|{}|{}|{}", self.nivel, self.exp, self.min_hp, b(self.muerto), b(self.nombre_elegido), self.nombre)
    }

    fn de_texto(tipo: i16, t: &str) -> Option<Progreso> {
        let v: Vec<&str> = t.trim().splitn(6, '|').collect();
        if v.len() < 6 {
            return None;
        }
        let num = |i: usize| v[i].trim().parse::<i64>().unwrap_or(0);
        Some(Progreso {
            tipo,
            nivel: num(0).clamp(0, NIVEL_MAX as i64) as u8,
            exp: num(1).clamp(0, i32::MAX as i64) as i32,
            min_hp: num(2).clamp(0, i32::MAX as i64) as i32,
            muerto: num(3) == 1,
            nombre_elegido: num(4) == 1,
            nombre: v[5].trim().to_string(),
        })
    }
}

/// El familiar de un personaje.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Familiar {
    /// Número de la plantilla de `NPCs.dat` de la criatura elegida (0: la clase no tiene
    /// familiar). Los campos de progreso de acá son los de esa criatura; las demás están en
    /// [`Familiar::otros`] (D-424).
    pub tipo: i16,
    pub nombre: String,
    /// El jugador ya le puso nombre (sólo se cambia una vez).
    pub nombre_elegido: bool,
    /// El jugador ya eligió alguna vez (D-351; desde D-424 puede volver a elegir).
    pub tipo_elegido: bool,
    pub nivel: u8,
    pub exp: i32,
    /// Vida guardada (la del NPC mientras está invocado).
    pub min_hp: i32,
    pub muerto: bool,
    /// Índice del NPC en el mundo (0: retirado).
    pub npc: i16,
    pub invocando: Option<Invocacion>,
    /// Se retiró solo (zona segura, barco): vuelve cuando el dueño sale.
    pub volver: bool,
    pub ultimo_golpe: Option<i32>,
    /// Cuándo usó por última vez cada habilidad (por clave).
    pub usos: Vec<(&'static str, i32)>,
    /// Se leyó del charfile al entrar: sólo entonces se escribe al guardar.
    pub cargado: bool,
    /// Lo último que se le mandó al panel (para no repetirlo).
    pub enviado: Option<InfoFamiliar>,
    /// Lo último de `FamiliarTipos` que se le mandó: (puede elegir, tipo).
    pub enviado_tipos: Option<(bool, i16)>,
    /// D-424: las otras criaturas de la clase, cada una con su progreso.
    pub otros: Vec<Progreso>,
    /// D-424: cuándo cambió de criatura por última vez ([`ESPERA_CAMBIO_MS`]; no se guarda).
    pub ultimo_cambio: Option<i32>,
    /// D-424: lo último de `FamiliaresPropios` que se le mandó.
    pub enviado_propios: Option<(i16, Vec<FamiliarPropio>)>,
}

impl Familiar {
    /// Si la habilidad `clave` se puede usar (pasaron `cada_ms` desde la última vez).
    pub fn lista(&self, clave: &str, cada_ms: i32, ahora: i32) -> bool {
        !self.usos.iter().any(|(c, t)| *c == clave && ahora.wrapping_sub(*t) < cada_ms)
    }

    /// Anota que usó la habilidad `clave`.
    pub fn usar(&mut self, clave: &'static str, ahora: i32) {
        match self.usos.iter_mut().find(|(c, _)| *c == clave) {
            Some(x) => x.1 = ahora,
            None => self.usos.push((clave, ahora)),
        }
    }

    /// El progreso de la criatura elegida.
    pub fn progreso(&self) -> Progreso {
        Progreso {
            tipo: self.tipo,
            nombre: self.nombre.clone(),
            nombre_elegido: self.nombre_elegido,
            nivel: self.nivel,
            exp: self.exp,
            min_hp: self.min_hp,
            muerto: self.muerto,
        }
    }

    /// Pone `p` como la criatura elegida (sin tocar lo del mundo: NPC, invocación).
    fn poner_progreso(&mut self, p: Progreso) {
        self.tipo = p.tipo;
        self.nombre = p.nombre;
        self.nombre_elegido = p.nombre_elegido;
        self.nivel = p.nivel;
        self.exp = p.exp;
        self.min_hp = p.min_hp;
        self.muerto = p.muerto;
    }

    /// Todas las criaturas (la elegida y las otras), cada una con su progreso.
    pub fn todos(&self) -> Vec<Progreso> {
        let mut v = vec![self.progreso()];
        v.extend(self.otros.iter().cloned());
        v
    }

    /// D-424: pasa a ser elegida la criatura `tipo` (que tiene que estar en `otros`); la que
    /// estaba elegida vuelve a `otros` con su progreso. `false` si no la tiene.
    pub fn cambiar_a(&mut self, tipo: i16) -> bool {
        let Some(i) = self.otros.iter().position(|p| p.tipo == tipo) else { return false };
        let nuevo = self.otros.remove(i);
        let viejo = self.progreso();
        self.otros.push(viejo);
        self.poner_progreso(nuevo);
        self.usos.clear();
        self.volver = false;
        self.ultimo_golpe = None;
        true
    }

    /// Lee `[FAMILIAR]` (`Tipo`, `Nombre`, `NombreElegido`, `TipoElegido`, `Nivel`, `Exp`,
    /// `MinHP`, `Muerto`: la criatura elegida) y `[FAMILIARES]` (D-424: `T<tipo>=` el progreso
    /// de cada criatura, ver [`Progreso`]). La elegida es la de `[FAMILIAR]` aunque también esté
    /// en `[FAMILIARES]`; un charfile de antes de D-424 no tiene `[FAMILIARES]`.
    pub fn leer(f: &ProfileFile) -> Familiar {
        let num = |k: &str| f.get("FAMILIAR", k).trim().parse::<i64>().unwrap_or(0);
        let tipo = num("Tipo").clamp(0, i16::MAX as i64) as i16;
        let otros = TODAS_LAS_CRIATURAS
            .iter()
            .filter(|&&t| t != tipo)
            .filter_map(|&t| Progreso::de_texto(t, &f.get_opt("FAMILIARES", &format!("T{t}"))?))
            .collect();
        Familiar {
            tipo,
            otros,
            nombre: f.get("FAMILIAR", "Nombre").trim().to_string(),
            nombre_elegido: num("NombreElegido") == 1,
            tipo_elegido: num("TipoElegido") == 1,
            nivel: num("Nivel").clamp(0, NIVEL_MAX as i64) as u8,
            exp: num("Exp").clamp(0, i32::MAX as i64) as i32,
            min_hp: num("MinHP").clamp(0, i32::MAX as i64) as i32,
            muerto: num("Muerto") == 1,
            ..Default::default()
        }
    }

    /// Escribe `[FAMILIAR]`.
    pub fn escribir(&self, f: &mut ProfileFile) {
        let b = |v: bool| if v { "1" } else { "0" };
        f.set("FAMILIAR", "Tipo", Some(&self.tipo.to_string()));
        f.set("FAMILIAR", "Nombre", Some(&self.nombre));
        f.set("FAMILIAR", "NombreElegido", Some(b(self.nombre_elegido)));
        f.set("FAMILIAR", "TipoElegido", Some(b(self.tipo_elegido)));
        f.set("FAMILIAR", "Nivel", Some(&self.nivel.to_string()));
        f.set("FAMILIAR", "Exp", Some(&self.exp.to_string()));
        f.set("FAMILIAR", "MinHP", Some(&self.min_hp.to_string()));
        f.set("FAMILIAR", "Muerto", Some(b(self.muerto)));
        for p in self.todos().iter().filter(|p| p.tipo > 0) {
            f.set("FAMILIARES", &format!("T{}", p.tipo), Some(&p.texto()));
        }
    }
}

impl World {
    /// Valores de nivel 1 de la plantilla `tipo` de `NPCs.dat`.
    pub fn base_familiar(&self, tipo: i16) -> BaseFamiliar {
        let Some(ini) = self.data.npcs_dat.as_ref() else { return BaseFamiliar::default() };
        let sec = format!("NPC{tipo}");
        let v = |k: &str| vb6compat::strings::val(&ini.get_value(&sec, k)) as i64;
        BaseFamiliar {
            nombre: ini.get_value(&sec, "Name").trim().to_string(),
            cuerpo: v("Body") as i16,
            cabeza: v("Head") as i16,
            max_hp: v("MaxHP") as i32,
            min_hit: v("MinHIT") as i16,
            max_hit: v("MaxHIT") as i16,
            ataque: v("PoderAtaque") as i32,
            evasion: v("PoderEvasion") as i32,
        }
    }

    /// Stats del familiar de `ui` a su nivel.
    pub fn stats_familiar(&self, ui: i16) -> StatsFamiliar {
        let f = &self.users[ui as usize].familiar;
        let mut st = stats_nivel(&self.base_familiar(f.tipo), f.nivel);
        st.def += defensa_extra(f.tipo, f.nivel);
        let g = golpe_extra(f.tipo, f.nivel);
        st.min_hit = (st.min_hit as i32 * (100 + g) / 100) as i16;
        st.max_hit = (st.max_hit as i32 * (100 + g) / 100) as i16;
        st
    }

    /// Mensaje por el canal MASCOTA (con el color de Expansiones; el cliente viejo también
    /// entiende `texto~r~g~b~negrita~itálica`).
    pub fn msg_familiar(&mut self, ui: i16, texto: &str) {
        self.write_console_msg(1, ui, &format!("MASCOTA> {texto}{COLOR_MASCOTA}"), font::INFO);
    }

    /// Número del hechizo "Llamado al familiar".
    pub fn hechizo_familiar(&self) -> i16 {
        self.data
            .spells
            .spells
            .iter()
            .position(|h| h.tipo == TIPO_HECHIZO_FAMILIAR && h.nombre.to_lowercase().contains("familiar"))
            .map(|i| i as i16 + 1)
            .unwrap_or(HECHIZO_FAMILIAR)
    }

    fn zona_segura(&self, p: WorldPos) -> bool {
        match (self.map_info(p.map), self.tile(p.map, p.x, p.y)) {
            (Ok(m), Ok(t)) => !m.pk || t.trigger == trigger::ZONASEGURA as i32,
            _ => true,
        }
    }

    /// El NPC del familiar sigue siendo suyo (no murió ni lo sacaron por otro lado).
    fn npc_familiar_valido(&self, ui: i16) -> bool {
        let f = &self.users[ui as usize].familiar;
        f.npc > 0
            && self.npcs.get(f.npc as usize).is_some_and(|n| n.flags.npc_active && n.maestro_user == ui && n.numero == f.tipo)
    }

    /// Dueño del NPC `ni` si es un familiar.
    pub fn duenio_familiar(&self, ni: i16) -> Option<i16> {
        let n = self.npcs.get(ni as usize)?;
        let ui = n.maestro_user;
        (ui > 0 && self.users.get(ui as usize).is_some_and(|u| u.familiar.npc == ni && u.familiar.tipo == n.numero)).then_some(ui)
    }

    // ------------------------------------------------------------------ entrar, guardar, salir

    /// Al entrar: lee `[FAMILIAR]`; a un mago, druida o cazador le da su familiar y el hechizo
    /// "Llamado al familiar" si no lo tiene.
    pub fn familiar_al_entrar(&mut self, ui: i16) {
        self.users[ui as usize].familiar = Familiar::default();
        if !self.opts.familiares {
            return;
        }
        let path = self.paths.charfile(&self.users[ui as usize].name);
        let mut f = Familiar { cargado: true, ..Familiar::leer(&ProfileFile::load(&path)) };
        let tipos = tipos_de_clase(self.users[ui as usize].clase as u8);
        if tipos.is_empty() {
            f.tipo = 0;
            self.users[ui as usize].familiar = f;
            return;
        }
        if !tipos.contains(&f.tipo) {
            // Nuevo (o de otra clase): el primero de la clase que tenga guardado (D-424) o el
            // primero de la clase, en nivel 1 y sano.
            let cargado = f.cargado;
            let elegido = tipos.iter().find_map(|t| f.otros.iter().find(|p| p.tipo == *t)).cloned();
            let otros = std::mem::take(&mut f.otros);
            f = Familiar { tipo: tipos[0], cargado, otros, ..Default::default() };
            if let Some(p) = elegido {
                f.otros.retain(|x| x.tipo != p.tipo);
                f.poner_progreso(p);
            }
        }
        let mut actual = f.progreso();
        self.normalizar_progreso(&mut actual);
        f.poner_progreso(actual);
        // D-424: una entrada por cada otra criatura de la clase (las que faltan, nuevas).
        let mut otros = Vec::new();
        for &t in tipos.iter().filter(|&&t| t != f.tipo) {
            let mut p = f.otros.iter().find(|p| p.tipo == t).cloned().unwrap_or(Progreso { tipo: t, ..Default::default() });
            self.normalizar_progreso(&mut p);
            otros.push(p);
        }
        f.otros = otros;
        self.users[ui as usize].familiar = f;
        self.dar_hechizo_familiar(ui);
        self.enviar_panel_familiar(ui, false);
    }

    /// Un progreso leído del charfile, sano: nivel 1 si no tenía, nombre de la criatura si el
    /// suyo no vale, vida dentro del máximo de su nivel (0: incapacitado).
    fn normalizar_progreso(&self, p: &mut Progreso) {
        let base = self.base_familiar(p.tipo);
        if p.nivel == 0 {
            p.nivel = 1;
            p.exp = 0;
            p.min_hp = stats_nivel(&base, 1).max_hp;
            p.muerto = false;
        }
        if !nombre_valido(&p.nombre) {
            p.nombre = base.nombre.clone();
            p.nombre_elegido = false;
        }
        let max = stats_nivel(&base, p.nivel).max_hp;
        p.min_hp = p.min_hp.clamp(0, max);
        if p.min_hp == 0 {
            p.muerto = true;
        }
        if p.muerto {
            p.min_hp = 0;
        }
    }

    /// C-195: después de guardar un personaje nuevo, el familiar que eligió en la pantalla de
    /// crear personaje del cliente nuevo ([`ao_protocol::PaqueteExtraCliente::FamiliarInicial`])
    /// va a `[FAMILIAR]` con las reglas de `/FAMILIAR TIPO` y `NOMBRE`: la criatura tiene que
    /// ser de su clase y queda elegida (D-424: es la que llama el hechizo; las otras criaturas de
    /// la clase empiezan en nivel 1 y se pueden elegir en el juego); el nombre, si es válido
    /// (letras y espacios, hasta 20, distinto del personaje), queda puesto (`NombreElegido`). Lo
    /// que no vale se ignora y se elige en el juego, como hace el cliente viejo.
    pub fn familiar_al_crear(&mut self, ui: i16) {
        let Some((tipo, nombre)) = self.users[ui as usize].familiar_inicial.take() else { return };
        if !self.opts.familiares || !tipos_de_clase(self.users[ui as usize].clase as u8).contains(&tipo) {
            return;
        }
        let limpio: String = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
        let personaje = self.users[ui as usize].name.clone();
        let con_nombre = nombre_valido(&limpio) && limpio.to_lowercase() != personaje.to_lowercase();
        let f = Familiar {
            tipo,
            tipo_elegido: true,
            nombre: if con_nombre { limpio } else { self.base_familiar(tipo).nombre },
            nombre_elegido: con_nombre,
            ..Default::default()
        };
        let path = self.paths.charfile(&personaje);
        let mut ini = ProfileFile::load(&path);
        f.escribir(&mut ini);
        if let Err(e) = ini.save(&path) {
            tracing::error!("No se pudo guardar el familiar inicial de {personaje}: {e}");
        }
    }

    /// Pone "Llamado al familiar" en el primer lugar libre del libro de hechizos.
    fn dar_hechizo_familiar(&mut self, ui: i16) {
        let h = self.hechizo_familiar();
        if h <= 0 || h > self.data.spells.num() || self.users[ui as usize].stats.user_hechizos.contains(&h) {
            return;
        }
        let libre = self.users[ui as usize].stats.user_hechizos.iter().position(|&x| x == 0);
        match libre {
            Some(i) => {
                self.users[ui as usize].stats.user_hechizos[i] = h;
                if let Err(e) = self.update_user_hechizos(false, ui, i as u8 + 1) {
                    tracing::error!("dar_hechizo_familiar: {e}");
                }
                self.msg_familiar(ui, "Aprendiste \"Llamado al familiar\": lanzalo para llamar o retirar a tu familiar.");
            }
            None => self.msg_familiar(ui, "¡No tienes espacio para el hechizo de invocación!"),
        }
    }

    /// Después de `SaveUser`: escribe `[FAMILIAR]`.
    pub fn guardar_familiar(&mut self, ui: i16, path: &std::path::Path) {
        if !self.opts.familiares || !self.users[ui as usize].familiar.cargado {
            return;
        }
        self.sincronizar_familiar(ui);
        let mut f = ProfileFile::load(path);
        self.users[ui as usize].familiar.escribir(&mut f);
        if let Err(e) = f.save(path) {
            tracing::error!("No se pudo guardar el familiar de {}: {e}", self.users[ui as usize].name);
        }
    }

    /// Al salir (antes de guardar): se retira solo.
    pub fn familiar_al_salir(&mut self, ui: i16) {
        if !self.opts.familiares {
            return;
        }
        self.users[ui as usize].familiar.invocando = None;
        self.users[ui as usize].familiar.volver = false;
        self.retirar_familiar(ui);
    }

    /// Copia la vida del NPC al familiar y suelta el índice si el NPC ya no es suyo.
    fn sincronizar_familiar(&mut self, ui: i16) {
        let ni = self.users[ui as usize].familiar.npc;
        if ni <= 0 {
            return;
        }
        if !self.npc_familiar_valido(ui) {
            self.users[ui as usize].familiar.npc = 0;
            return;
        }
        let hp = self.npcs[ni as usize].stats.min_hp.max(0);
        let ahora = self.tactual();
        let f = &mut self.users[ui as usize].familiar;
        if hp < f.min_hp {
            f.ultimo_golpe = Some(ahora);
        }
        f.min_hp = hp;
    }

    /// Lo saca del mundo guardando su vida.
    pub fn retirar_familiar(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        let ni = self.users[ui as usize].familiar.npc;
        if ni > 0 {
            self.users[ui as usize].familiar.npc = 0;
            self.quitar_npc(ni);
        }
    }

    // ------------------------------------------------------------------ invocar

    /// El hechizo "Llamado al familiar": llama o retira.
    pub fn familiar_hechizo(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        if self.users[ui as usize].familiar.tipo == 0 {
            self.msg_familiar(ui, SIN_FAMILIAR);
            return Ok(());
        }
        if let Ok(sp) = self.data.spells.get(uh as i32) {
            let palabras = sp.palabras_magicas.clone();
            self.decir_palabras_magicas(&palabras, ui);
        }
        if self.npc_familiar_valido(ui) {
            self.familiar_retirar_pedido(ui);
        } else {
            self.familiar_empezar_invocacion(ui);
        }
        Ok(())
    }

    /// Retirar a pedido del jugador.
    pub fn familiar_retirar_pedido(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        if self.users[ui as usize].familiar.npc <= 0 {
            self.msg_familiar(ui, "Tu familiar no está a tu lado.");
            self.enviar_panel_familiar(ui, false);
            return;
        }
        let ahora = self.tactual();
        if let Some(t) = self.users[ui as usize].familiar.ultimo_golpe {
            if ahora.wrapping_sub(t) < RETIRO_TRAS_GOLPE_MS {
                self.msg_familiar(ui, "No puedes desinvocar a tu familiar en este momento.");
                return;
            }
        }
        self.retirar_familiar(ui);
        self.users[ui as usize].familiar.volver = false;
        let n = self.users[ui as usize].familiar.nombre.clone();
        self.msg_familiar(ui, &format!("{n} se retira a descansar."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Empieza el casteo de 3 segundos.
    pub fn familiar_empezar_invocacion(&mut self, ui: i16) {
        let (tipo, muerto, invocando, nav, vivo, pos, hp) = {
            let u = &self.users[ui as usize];
            let f = &u.familiar;
            (f.tipo, f.muerto, f.invocando.is_some(), u.flags.navegando == 1, u.flags.muerto == 0, u.pos, u.stats.min_hp)
        };
        if tipo == 0 {
            self.msg_familiar(ui, SIN_FAMILIAR);
            return;
        }
        if !vivo {
            self.msg_familiar(ui, "Estás muerto.");
            return;
        }
        if muerto {
            self.msg_familiar(ui, "Tu familiar está muerto. Llévalo lo antes posible a la Veterinaria para que sea resucitado.");
            return;
        }
        if invocando {
            return;
        }
        if self.npc_familiar_valido(ui) {
            self.msg_familiar(ui, "Tu familiar ya está a tu lado.");
            return;
        }
        if nav {
            self.msg_familiar(ui, "No puedes llamar a tu familiar navegando.");
            return;
        }
        if self.zona_segura(pos) {
            self.msg_familiar(ui, "En zona segura no puedes invocar a tu familiar.");
            return;
        }
        // D-430: no mientras invoca otra cosa, ni antes de la espera tras una muerte.
        if !self.puede_llamar_familiar(ui) {
            return;
        }
        let inicio = self.tactual();
        self.users[ui as usize].familiar.invocando = Some(Invocacion { inicio, pos, hp });
        self.users[ui as usize].familiar.volver = false;
        let ci = self.users[ui as usize].ch.char_index;
        let (fx, wav) = self
            .data
            .spells
            .get(self.hechizo_familiar() as i32)
            .map(|h| (h.fx_grh, h.wav))
            .unwrap_or((0, 0));
        if fx > 0 {
            self.send_data(SendTarget::ToPCArea, ui, &ServerPacket::CreateFX { char_index: ci, fx, fx_loops: 0 });
        }
        if wav > 0 {
            self.play_wave(SendTarget::ToPCArea, ui, wav as i32, pos.x, pos.y);
        }
        let m = format!(
            "Llamando a tu familiar... ({} segundos; moverte o recibir daño lo interrumpe)",
            self.tiempo_llamado_familiar() / 1000
        );
        self.msg_familiar(ui, &m);
        self.enviar_panel_familiar(ui, false);
    }

    /// Cada tic del juego: termina o corta las invocaciones en curso.
    pub fn familiares_juego(&mut self) {
        if !self.opts.familiares {
            return;
        }
        let ahora = self.tactual();
        for ui in 1..=self.last_user {
            let Some(inv) = self.users[ui as usize].familiar.invocando else { continue };
            let u = &self.users[ui as usize];
            if !u.flags.user_logged {
                self.users[ui as usize].familiar.invocando = None;
                continue;
            }
            let cortada = if u.flags.muerto != 0 {
                Some("Tu invocación se interrumpió.")
            } else if u.pos != inv.pos {
                Some("Te moviste: la invocación de tu familiar se interrumpió.")
            } else if u.stats.min_hp < inv.hp {
                Some("Te golpearon: la invocación de tu familiar se interrumpió.")
            } else {
                None
            };
            if let Some(m) = cortada {
                self.users[ui as usize].familiar.invocando = None;
                self.msg_familiar(ui, m);
                self.enviar_panel_familiar(ui, false);
                continue;
            }
            // Si se curó mientras tanto, el umbral sube.
            let hp = u.stats.min_hp;
            if let Some(i) = self.users[ui as usize].familiar.invocando.as_mut() {
                i.hp = i.hp.max(hp);
            }
            if ahora.wrapping_sub(inv.inicio) >= self.tiempo_llamado_familiar() {
                self.users[ui as usize].familiar.invocando = None;
                if self.aparecer_familiar(ui, true) {
                    let n = self.users[ui as usize].familiar.nombre.clone();
                    self.msg_familiar(ui, &format!("¡{n} acude a tu llamado!"));
                } else {
                    self.msg_familiar(ui, "No hay lugar para tu familiar acá.");
                }
                self.enviar_panel_familiar(ui, false);
            }
        }
    }

    /// Pone al familiar junto al dueño con las stats de su nivel.
    fn aparecer_familiar(&mut self, ui: i16, fx: bool) -> bool {
        let (tipo, pos) = (self.users[ui as usize].familiar.tipo, self.users[ui as usize].pos);
        let ni = match self.spawn_npc(tipo, pos, fx, false) {
            Ok(ni) if ni > 0 => ni,
            Ok(_) => return false,
            Err(e) => {
                tracing::error!("aparecer_familiar: {e}");
                return false;
            }
        };
        let st = self.stats_familiar(ui);
        let f = &mut self.users[ui as usize].familiar;
        f.npc = ni;
        f.min_hp = f.min_hp.clamp(1, st.max_hp);
        let (nombre, hp) = (f.nombre.clone(), f.min_hp);
        let n = &mut self.npcs[ni as usize];
        n.name = nombre;
        n.maestro_user = ui;
        n.stats.max_hp = st.max_hp;
        n.stats.min_hp = hp;
        n.stats.min_hit = st.min_hit;
        n.stats.max_hit = st.max_hit;
        n.stats.def = st.def;
        n.stats.alineacion = 0;
        n.poder_ataque = st.ataque;
        n.poder_evasion = st.evasion;
        n.give_exp = 0;
        n.give_gld = 0;
        n.attackable = 1;
        n.contadores.tiempo_existencia = 0;
        n.flags.old_movement = tipo_ai::SIGUE_AMO;
        n.flags.old_hostil = 0;
        self.follow_amo(ni);
        true
    }

    // ------------------------------------------------------------------ cada segundo

    /// Cada segundo: sigue al dueño entre mapas, se retira en zona segura o navegando (y vuelve
    /// después), sale a pelear contra lo que ataca o atacó el dueño, tira la tormenta del
    /// elemental de fuego y actualiza el panel.
    pub fn familiares_segundo(&mut self) {
        if !self.opts.familiares {
            return;
        }
        for ui in 1..=self.last_user {
            let u = &self.users[ui as usize];
            if !u.flags.user_logged || u.familiar.tipo == 0 {
                continue;
            }
            self.familiar_segundo(ui);
            self.enviar_panel_familiar(ui, false);
        }
    }

    fn familiar_segundo(&mut self, ui: i16) {
        self.sincronizar_familiar(ui);
        let (pos, muerto, nav) = {
            let u = &self.users[ui as usize];
            (u.pos, u.flags.muerto != 0, u.flags.navegando == 1)
        };
        let ni = self.users[ui as usize].familiar.npc;
        if ni <= 0 {
            let f = &self.users[ui as usize].familiar;
            if f.volver && !f.muerto && !muerto && !nav && !self.zona_segura(pos) {
                self.users[ui as usize].familiar.volver = false;
                if self.aparecer_familiar(ui, true) {
                    let n = self.users[ui as usize].familiar.nombre.clone();
                    self.msg_familiar(ui, &format!("{n} vuelve a tu lado."));
                }
            }
            return;
        }
        if muerto {
            self.retirar_familiar(ui);
            return;
        }
        if nav || self.zona_segura(pos) {
            self.retirar_familiar(ui);
            self.users[ui as usize].familiar.volver = true;
            let m = if nav { "Tu familiar te esperará en tierra firme." } else { "Tu familiar te esperará fuera de la zona segura." };
            self.msg_familiar(ui, m);
            return;
        }
        let npos = self.npcs[ni as usize].pos;
        if distancia(npos, pos) > DISTANCIA_PERDIDO {
            // Se teletransportó o cambió de mapa: lo trae.
            self.retirar_familiar(ui);
            self.aparecer_familiar(ui, true);
            return;
        }
        self.familiar_buscar_pelea(ui, ni);
        self.familiar_habilidades(ui, ni);
    }

    /// NPC al que puede atacar un familiar.
    fn objetivo_valido(&self, fam: i16, t: i16) -> bool {
        t > 0
            && t != fam
            && self
                .npcs
                .get(t as usize)
                .is_some_and(|n| n.flags.npc_active && n.maestro_user == 0 && n.attackable != 0 && n.pos.map > 0)
    }

    fn familiar_ocupado(&self, ni: i16) -> bool {
        let n = &self.npcs[ni as usize];
        (n.movement == tipo_ai::NPC_ATACA_NPC && self.objetivo_valido(ni, n.target_npc as i16))
            || (n.movement == tipo_ai::NPC_DEFENSA && n.flags.attacked_by > 0)
    }

    /// Lo manda contra `t`.
    fn familiar_atacar(&mut self, ni: i16, t: i16) {
        let n = &mut self.npcs[ni as usize];
        n.target = 0;
        n.target_npc = t as i32;
        n.flags.follow = false;
        n.movement = tipo_ai::NPC_ATACA_NPC;
    }

    /// Si está libre: primero lo que ataca al dueño, después lo que el dueño atacó. Con
    /// `familiar_sigue_objetivo` (D-429), al revés: lo que ataca el dueño primero.
    fn familiar_buscar_pelea(&mut self, ui: i16, ni: i16) {
        if self.familiar_ocupado(ni) {
            return;
        }
        let (atacante, atacado) = {
            let f = &self.users[ui as usize].flags;
            (f.atacado_por_npc, f.npc_atacado)
        };
        let npos = self.npcs[ni as usize].pos;
        let cerca = |w: &World, t: i16| distancia(w.npcs[t as usize].pos, npos) <= DISTANCIA_PELEA;
        let ataca_al_duenio = |w: &World| w.objetivo_valido(ni, atacante) && w.npcs[atacante as usize].target == ui as i32 && cerca(w, atacante);
        let atacada = |w: &World| w.objetivo_valido(ni, atacado) && w.npcs[atacado as usize].flags.attacked_by == ui && cerca(w, atacado);
        if self.opts.familiar_sigue_objetivo && atacada(self) {
            self.familiar_atacar(ni, atacado);
        } else if ataca_al_duenio(self) {
            self.familiar_atacar(ni, atacante);
        } else if atacada(self) {
            self.familiar_atacar(ni, atacado);
        }
    }

    /// D-351: las habilidades de su nivel. Primero ayuda al dueño (parálisis, veneno, curar),
    /// después controla a la criatura (paralizar o inmovilizar), provoca, y el hechizo de daño.
    /// Un hechizo por segundo como mucho; la tormenta y provocar no gastan ese turno.
    fn familiar_habilidades(&mut self, ui: i16, ni: i16) {
        let (tipo, nivel) = {
            let f = &self.users[ui as usize].familiar;
            (f.tipo, f.nivel)
        };
        let mut activas = habilidades_activas(tipo, nivel);
        if activas.is_empty() {
            return;
        }
        let npos = self.npcs[ni as usize].pos;
        if self.map_info(npos.map).map(|m| m.magia_sin_efecto > 0).unwrap_or(true) {
            return;
        }
        let prioridad = |e: &Efecto| match e {
            Efecto::QuitaParalisis | Efecto::CuraVeneno => 0,
            Efecto::Cura { .. } => 1,
            Efecto::Paraliza => 2,
            Efecto::Provoca { .. } => 3,
            Efecto::Dano => 4,
            Efecto::Tormenta { .. } | Efecto::Defensa { .. } | Efecto::Golpe { .. } => 5,
        };
        activas.sort_by_key(|h| prioridad(&h.efecto));
        let ahora = self.tactual();
        let mut lanzo = false;
        for h in &activas {
            if !self.npc_familiar_valido(ui) || !self.users[ui as usize].familiar.lista(h.clave, h.cada_ms, ahora) {
                continue;
            }
            let (hecho, gasta) = match h.efecto {
                Efecto::Defensa { .. } | Efecto::Golpe { .. } => (false, false),
                Efecto::Tormenta { radio } => (self.familiar_tormenta(ui, ni, h, radio), false),
                Efecto::Provoca { radio } => (self.familiar_provoca(ui, ni, radio), false),
                _ if lanzo => (false, false),
                Efecto::QuitaParalisis | Efecto::CuraVeneno | Efecto::Cura { .. } => (self.familiar_ayuda_duenio(ui, ni, h), true),
                Efecto::Paraliza => (self.familiar_paraliza(ui, ni, h), true),
                Efecto::Dano => (self.familiar_hechizo_dano(ui, ni, h), true),
            };
            if hecho {
                self.users[ui as usize].familiar.usar(h.clave, ahora);
                lanzo |= gasta;
            }
        }
    }

    /// La criatura con la que pelea el familiar, si está al alcance de sus hechizos.
    fn objetivo_hechizo(&self, ni: i16) -> Option<i16> {
        let n = &self.npcs[ni as usize];
        let t = n.target_npc as i16;
        (n.movement == tipo_ai::NPC_ATACA_NPC && self.objetivo_valido(ni, t) && distancia(self.npcs[t as usize].pos, n.pos) <= DISTANCIA_HECHIZO)
            .then_some(t)
    }

    fn hechizo_familiar_de(&self, h: &Habilidad) -> Option<Hechizo> {
        self.data.spells.get(h.hechizo as i32).ok().cloned()
    }

    /// Sonido, FX y partícula de un hechizo sobre una criatura.
    fn fx_hechizo_npc(&mut self, t: i16, sp: &Hechizo) {
        let (ci, p) = (self.npcs[t as usize].ch.char_index, self.npcs[t as usize].pos);
        if sp.wav > 0 {
            self.play_wave(SendTarget::ToNPCArea, t, sp.wav as i32, p.x, p.y);
        }
        if sp.fx_grh > 0 {
            self.send_data(SendTarget::ToNPCArea, t, &ServerPacket::CreateFX { char_index: ci, fx: sp.fx_grh, fx_loops: sp.loops as i16 });
        }
        if sp.particle > 0 {
            self.send_data(SendTarget::ToNPCArea, t, &ServerPacket::CharParticleCreate { particle: sp.particle, char_index: ci });
        }
    }

    /// El familiar le hace `dano` a la criatura `v`: si no peleaba con nadie, se le vuelve en
    /// contra; la experiencia es del familiar y, si muere, del dueño (como `MuereNpc`).
    fn familiar_dana(&mut self, ui: i16, ni: i16, v: i16, dano: i32) {
        if self.mascota_contra_protegido(ni, v) {
            return; // D-535
        }
        {
            let n = &mut self.npcs[v as usize];
            n.stats.min_hp -= dano;
            if n.target_npc == 0 && n.target == 0 {
                n.target_npc = ni as i32;
                n.movement = tipo_ai::NPC_ATACA_NPC;
            }
        }
        self.familiar_sumar_exp(ui, dano);
        if self.npcs[v as usize].stats.min_hp < 1 {
            self.npcs[v as usize].stats.min_hp = 0;
            self.muere_npc(v, ui);
        }
    }

    /// Hechizo de daño (`Efecto::Dano`) a la criatura con la que pelea.
    fn familiar_hechizo_dano(&mut self, ui: i16, ni: i16, h: &Habilidad) -> bool {
        let (Some(t), Some(sp)) = (self.objetivo_hechizo(ni), self.hechizo_familiar_de(h)) else { return false };
        let dano = self.rng.random_number(sp.min_h_p as i32, (sp.max_h_p as i32).max(sp.min_h_p as i32)) * h.potencia / 100;
        self.fx_hechizo_npc(t, &sp);
        self.familiar_dana(ui, ni, t, dano);
        true
    }

    /// Paraliza o inmoviliza (según el hechizo) a la criatura con la que pelea, si no lo está
    /// ya y no es inmune (`AfectaParalisis`, como los hechizos de los jugadores). Sólo
    /// criaturas: en PvP el familiar defiende como las mascotas del VB6.
    fn familiar_paraliza(&mut self, ui: i16, ni: i16, h: &Habilidad) -> bool {
        let (Some(t), Some(sp)) = (self.objetivo_hechizo(ni), self.hechizo_familiar_de(h)) else { return false };
        {
            let f = &self.npcs[t as usize].flags;
            if f.paralizado != 0 || f.inmovilizado != 0 || self.npc_inmune_a_paralisis(t) || (sp.paraliza != 1 && sp.inmoviliza != 1) {
                return false;
            }
        }
        self.fx_hechizo_npc(t, &sp);
        let ip = self.data.server_ini.intervalos.intervalo_paralizado;
        let n = &mut self.npcs[t as usize];
        let verbo = if sp.paraliza == 1 {
            n.flags.paralizado = 1;
            "paralizó"
        } else {
            n.flags.inmovilizado = 1;
            "inmovilizó"
        };
        n.contadores.paralisis = (ip as i32 * h.duracion / 100).clamp(1, i16::MAX as i32) as i16;
        let c = n.name.clone();
        let nombre = self.users[ui as usize].familiar.nombre.clone();
        self.msg_familiar(ui, &format!("{nombre} {verbo} a {c}."));
        self.avisar_estado_npc(t);
        true
    }

    /// Ayuda al dueño: le quita la parálisis o el veneno, o lo cura si está bajo el umbral.
    fn familiar_ayuda_duenio(&mut self, ui: i16, ni: i16, h: &Habilidad) -> bool {
        let (vivo, upos, paralizado, envenenado, hp, max) = {
            let u = &self.users[ui as usize];
            (u.flags.muerto == 0, u.pos, u.flags.paralizado != 0, u.flags.envenenado != 0, u.stats.min_hp as i32, u.stats.max_hp as i32)
        };
        let npos = self.npcs[ni as usize].pos;
        if !vivo || upos.map != npos.map || distancia(upos, npos) > DISTANCIA_HECHIZO {
            return false;
        }
        let Some(sp) = self.hechizo_familiar_de(h) else { return false };
        let nombre = self.users[ui as usize].familiar.nombre.clone();
        match h.efecto {
            Efecto::QuitaParalisis if paralizado => {
                let u = &mut self.users[ui as usize];
                u.flags.paralizado = 0;
                u.flags.inmovilizado = 0;
                u.counters.paralisis = 0;
                self.write(ui, &ServerPacket::ParalizeOK);
                self.fx_y_particula_pc(ui, &sp);
                self.msg_familiar(ui, &format!("{nombre} te quitó la parálisis."));
            }
            Efecto::CuraVeneno if envenenado => {
                self.users[ui as usize].flags.envenenado = 0;
                self.fx_y_particula_pc(ui, &sp);
                self.msg_familiar(ui, &format!("{nombre} te curó el veneno."));
            }
            Efecto::Cura { umbral } if max > 0 && hp * 100 < max * umbral => {
                let d = (self.rng.random_number(sp.min_h_p as i32, (sp.max_h_p as i32).max(sp.min_h_p as i32)) * h.potencia / 100).max(1);
                {
                    let st = &mut self.users[ui as usize].stats;
                    st.min_hp = (hp + d).min(max) as i16;
                }
                self.fx_y_particula_pc(ui, &sp);
                self.msg_familiar(ui, &format!("{nombre} te curó {d} puntos de vida."));
                if let Err(e) = self.write_update_user_stats(ui) {
                    tracing::error!("familiar_ayuda_duenio: {e}");
                }
            }
            _ => return false,
        }
        true
    }

    /// Provocar del elemental de tierra: las criaturas que atacan al dueño pasan a atacar al
    /// familiar: la última que lo atacó (a 8 baldosas) y, con `radio` > 0, todas las que lo
    /// tienen de objetivo a `radio` baldosas.
    fn familiar_provoca(&mut self, ui: i16, ni: i16, radio: i16) -> bool {
        let upos = self.users[ui as usize].pos;
        let mut atacantes: Vec<i16> = Vec::new();
        let ataca = |w: &World, t: i16| {
            w.objetivo_valido(ni, t) && w.npcs[t as usize].target == ui as i32 && w.npcs[t as usize].pos.map == upos.map && distancia(w.npcs[t as usize].pos, upos) <= DISTANCIA_HECHIZO
        };
        if radio > 0 {
            let r = radio.min(DISTANCIA_HECHIZO as i16);
            for y in upos.y - r..=upos.y + r {
                for x in upos.x - r..=upos.x + r {
                    if !self.in_map_bounds(upos.map, x, y) {
                        continue;
                    }
                    let t = self.tile(upos.map, x, y).map(|b| b.npc_index).unwrap_or(0);
                    if ataca(self, t) && !atacantes.contains(&t) {
                        atacantes.push(t);
                    }
                }
            }
        }
        let ultimo = self.users[ui as usize].flags.atacado_por_npc;
        if ataca(self, ultimo) && !atacantes.contains(&ultimo) {
            atacantes.push(ultimo);
        }
        if atacantes.is_empty() {
            return false;
        }
        let nombre = self.users[ui as usize].familiar.nombre.clone();
        for &t in &atacantes {
            let n = &mut self.npcs[t as usize];
            n.target = 0;
            n.target_npc = ni as i32;
            n.movement = tipo_ai::NPC_ATACA_NPC;
            n.flags.follow = false;
            let c = n.name.clone();
            self.msg_familiar(ui, &format!("{nombre} provoca a {c}."));
        }
        if !self.familiar_ocupado(ni) {
            self.familiar_atacar(ni, atacantes[0]);
        }
        let ci = self.npcs[ni as usize].ch.char_index;
        self.send_data(SendTarget::ToNPCArea, ni, &chat_over_head("¡Grrr!", ci, VB_WHITE));
        true
    }

    /// Tormenta de fuego del elemental: pegado a su objetivo, un golpe del familiar a cada
    /// criatura atacable a `radio` baldosas del objetivo, con el FX del hechizo.
    fn familiar_tormenta(&mut self, ui: i16, ni: i16, h: &Habilidad, radio: i16) -> bool {
        if !self.familiar_ocupado(ni) {
            return false;
        }
        let t = self.npcs[ni as usize].target_npc as i16;
        if self.npcs[ni as usize].movement != tipo_ai::NPC_ATACA_NPC || !self.objetivo_valido(ni, t) {
            return false;
        }
        let (npos, tpos) = (self.npcs[ni as usize].pos, self.npcs[t as usize].pos);
        if distancia(npos, tpos) > 1 {
            return false;
        }
        let sp = self.hechizo_familiar_de(h);
        let mut victimas = Vec::new();
        for y in tpos.y - radio..=tpos.y + radio {
            for x in tpos.x - radio..=tpos.x + radio {
                if !self.in_map_bounds(tpos.map, x, y) {
                    continue;
                }
                let v = self.tile(tpos.map, x, y).map(|b| b.npc_index).unwrap_or(0);
                if self.objetivo_valido(ni, v) {
                    victimas.push(v);
                }
            }
        }
        let (min, max) = (self.npcs[ni as usize].stats.min_hit as i32, self.npcs[ni as usize].stats.max_hit as i32);
        for v in victimas {
            if !self.npcs[v as usize].flags.npc_active {
                continue;
            }
            let dano = self.rng.random_number(min, max.max(min)) * h.potencia / 100;
            if let Some(sp) = &sp {
                self.fx_hechizo_npc(v, sp);
            }
            self.familiar_dana(ui, ni, v, dano);
        }
        true
    }

    // ------------------------------------------------------------------ ganchos de combate

    /// Gancho de `NpcDañoNpc`: el familiar `atacante` hizo `dano` a un NPC.
    pub fn familiar_dano_hecho(&mut self, atacante: i16, dano: i32) {
        if !self.opts.familiares || dano <= 0 {
            return;
        }
        if let Some(ui) = self.duenio_familiar(atacante) {
            self.familiar_sumar_exp(ui, dano);
        }
    }

    /// Suma experiencia y sube de nivel. D-513: no pasa del nivel de su dueño; ahí junta la
    /// experiencia de un nivel y sube con el próximo golpe después de que suba el dueño.
    pub fn familiar_sumar_exp(&mut self, ui: i16, cant: i32) {
        let mut subio = false;
        let mut lleno = false;
        let tope = self.users[ui as usize].stats.elv.clamp(1, NIVEL_MAX);
        let nivel_antes = self.users[ui as usize].familiar.nivel;
        {
            let f = &mut self.users[ui as usize].familiar;
            if f.tipo == 0 || f.nivel >= NIVEL_MAX {
                return;
            }
            f.exp = f.exp.saturating_add(cant.max(0));
            while f.nivel < tope && f.exp >= exp_siguiente(f.nivel) {
                f.exp -= exp_siguiente(f.nivel);
                f.nivel += 1;
                subio = true;
            }
            if f.nivel >= NIVEL_MAX {
                f.exp = 0;
            } else if f.nivel >= tope && f.exp >= exp_siguiente(f.nivel) {
                lleno = f.exp - cant.max(0) < exp_siguiente(f.nivel);
                f.exp = exp_siguiente(f.nivel);
            }
        }
        if lleno {
            let n = self.users[ui as usize].familiar.nombre.clone();
            self.msg_familiar(ui, &format!("{n} no puede pasar tu nivel: va a subir cuando subas vos."));
        }
        if !subio {
            return;
        }
        let st = self.stats_familiar(ui);
        let tipo = self.users[ui as usize].familiar.tipo;
        let (nivel, nombre, ni) = {
            let f = &mut self.users[ui as usize].familiar;
            f.min_hp = st.max_hp;
            (f.nivel, f.nombre.clone(), f.npc)
        };
        if ni > 0 && self.npc_familiar_valido(ui) {
            let n = &mut self.npcs[ni as usize];
            n.stats.max_hp = st.max_hp;
            n.stats.min_hp = st.max_hp;
            n.stats.min_hit = st.min_hit;
            n.stats.max_hit = st.max_hit;
            n.stats.def = st.def;
            n.poder_ataque = st.ataque;
            n.poder_evasion = st.evasion;
            let ci = n.ch.char_index;
            self.send_data(SendTarget::ToNPCArea, ni, &chat_over_head("¡Nivel!", ci, VB_WHITE));
        }
        self.msg_familiar(ui, &format!("¡{nombre} subió al nivel {nivel}! Ahora tiene {} de vida.", st.max_hp));
        // D-351: lo que aprendió en estos niveles.
        for x in mejoras(tipo).iter().filter(|x| x.nivel > nivel_antes && x.nivel <= nivel) {
            let (t, d) = texto_mejora(tipo, x);
            let verbo = if matches!(x.paso, Paso::Aprende(_)) { "aprendió" } else { "mejoró" };
            self.msg_familiar(ui, &format!("¡{nombre} {verbo}: {t}! {d}"));
        }
    }

    /// Gancho de `MuereNpc`: si era un familiar, queda incapacitado.
    pub fn familiar_npc_muerto(&mut self, ni: i16) {
        if !self.opts.familiares {
            return;
        }
        let Some(ui) = self.duenio_familiar(ni) else { return };
        let f = &mut self.users[ui as usize].familiar;
        f.npc = 0;
        f.min_hp = 0;
        f.muerto = true;
        f.volver = false;
        let n = f.nombre.clone();
        self.msg_familiar(ui, &format!("{n} fue incapacitado. Llévalo lo antes posible a la Veterinaria para que lo cure."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Gancho de `AllMascotasAtacanUser`: el familiar de `maestro` defiende contra `victima`
    /// (la IA de `SeguirAgresor` decide si puede, según el bando y el seguro).
    pub fn familiar_defiende(&mut self, maestro: i16, victima: i16) {
        if !self.opts.familiares || maestro <= 0 || !self.npc_familiar_valido(maestro) {
            return;
        }
        let ni = self.users[maestro as usize].familiar.npc;
        let n = &mut self.npcs[ni as usize];
        n.flags.attacked_by = victima;
        n.movement = tipo_ai::NPC_DEFENSA;
        n.hostile = 1;
    }

    /// Click derecho (doble clic) sobre un NPC: si es una criatura atacable y el familiar está,
    /// lo manda a atacarla. `true` si lo mandó.
    pub fn familiar_mandar_atacar(&mut self, ui: i16, t: i16) -> bool {
        if !self.opts.familiares || !self.npc_familiar_valido(ui) {
            return false;
        }
        let ni = self.users[ui as usize].familiar.npc;
        let ok = self.objetivo_valido(ni, t) && self.npcs[t as usize].hostile != 0 && self.npcs[t as usize].comercia == 0;
        if !ok {
            return false;
        }
        if distancia(self.npcs[t as usize].pos, self.npcs[ni as usize].pos) > DISTANCIA_PELEA + 5 {
            self.msg_familiar(ui, "Tu familiar está demasiado lejos de esa criatura.");
            return true;
        }
        self.familiar_atacar(ni, t);
        let (n, c) = (self.users[ui as usize].familiar.nombre.clone(), self.npcs[t as usize].name.clone());
        self.msg_familiar(ui, &format!("{n} ataca a {c}."));
        true
    }

    // ------------------------------------------------------------------ curar y revivir

    /// Doble clic en la Veterinaria: revive o cura al familiar. `true` si el personaje tiene
    /// familiar (la veterinaria ya habló).
    pub fn familiar_veterinaria(&mut self, ui: i16, npc_char: i16) -> bool {
        if !self.opts.familiares || self.users[ui as usize].familiar.tipo == 0 {
            return false;
        }
        self.sincronizar_familiar(ui);
        let max = self.stats_familiar(ui).max_hp;
        let f = &mut self.users[ui as usize].familiar;
        let (dice, aviso) = if f.muerto {
            f.muerto = false;
            f.min_hp = max;
            ("Listo, tu familiar está de pie otra vez.", Some("¡Tu familiar ha sido resucitado!"))
        } else if f.min_hp < max {
            f.min_hp = max;
            ("Listo, tu familiar está como nuevo.", Some("¡Tu familiar ha sido curado!"))
        } else {
            ("Tu familiar está sano.", None)
        };
        let ni = f.npc;
        if ni > 0 && self.npc_familiar_valido(ui) {
            self.npcs[ni as usize].stats.min_hp = max;
        }
        // D-424: también cura y revive a las otras criaturas.
        let mut otros = std::mem::take(&mut self.users[ui as usize].familiar.otros);
        let mut curados = 0;
        for p in otros.iter_mut() {
            let max = stats_nivel(&self.base_familiar(p.tipo), p.nivel).max_hp;
            if p.muerto || p.min_hp < max {
                p.muerto = false;
                p.min_hp = max;
                curados += 1;
            }
        }
        self.users[ui as usize].familiar.otros = otros;
        let dice = if aviso.is_none() && curados > 0 { "Listo, tus familiares están como nuevos." } else { dice };
        self.write(ui, &chat_over_head(dice, npc_char, VB_WHITE));
        if let Some(a) = aviso {
            self.msg_familiar(ui, a);
        }
        if curados > 0 {
            self.msg_familiar(ui, "La Veterinaria también atendió a tus otros familiares.");
        }
        self.enviar_panel_familiar(ui, false);
        true
    }

    /// Hechizo con `ResucitaFamiliar=1` (79 "Resucitar familiar o mascota") sobre un usuario
    /// (o uno mismo): revive a su familiar con la mitad de la vida.
    pub fn familiar_hechizo_resucitar(&mut self, ui: i16, uh: i16) -> VbResult<()> {
        let tu = match self.users[ui as usize].flags.target_user {
            0 => ui,
            t => t,
        };
        if !self.users.get(tu as usize).is_some_and(|u| u.flags.user_logged) {
            self.write_console_msg(1, ui, "Este hechizo actúa solo sobre usuarios.", font::INFO);
            return Ok(());
        }
        if distancia(self.users[tu as usize].pos, self.users[ui as usize].pos) > 10 {
            self.write_console_msg(1, ui, "Estas demasiado lejos para lanzar este hechizo.", font::WARNING);
            return Ok(());
        }
        let tu_nombre = self.users[tu as usize].name.clone();
        if self.users[tu as usize].familiar.tipo == 0 {
            self.write_console_msg(1, ui, &format!("¡{tu_nombre} no tiene familiar!"), font::INFO);
            return Ok(());
        }
        if !self.users[tu as usize].familiar.muerto {
            self.write_console_msg(1, ui, "Ese familiar no necesita ser resucitado.", font::INFO);
            return Ok(());
        }
        let sp = self.data.spells.get(uh as i32)?.clone();
        let max = self.stats_familiar(tu).max_hp;
        {
            let f = &mut self.users[tu as usize].familiar;
            f.muerto = false;
            f.min_hp = (max / 2).max(1);
        }
        self.decir_palabras_magicas(&sp.palabras_magicas, ui);
        let ci = self.users[tu as usize].ch.char_index;
        if sp.fx_grh > 0 {
            self.send_data(SendTarget::ToPCArea, tu, &ServerPacket::CreateFX { char_index: ci, fx: sp.fx_grh, fx_loops: sp.loops as i16 });
        }
        let p = self.users[tu as usize].pos;
        if sp.wav > 0 {
            self.play_wave(SendTarget::ToPCArea, tu, sp.wav as i32, p.x, p.y);
        }
        {
            let st = &mut self.users[ui as usize].stats;
            st.min_man = (st.min_man - sp.mana_requerido).max(0);
            st.min_sta = (st.min_sta - sp.sta_requerido).max(0);
        }
        self.subir_skill(ui, ao_data::consts::skill::MAGIA)?;
        self.write_update_user_stats(ui)?;
        if tu == ui {
            self.msg_familiar(ui, "Has resucitado tu familiar.");
        } else {
            let yo = self.users[ui as usize].name.clone();
            self.write_console_msg(1, ui, &format!("Has resucitado al familiar de {tu_nombre}."), font::INFO);
            self.msg_familiar(tu, &format!("{yo} ha resucitado tu familiar."));
        }
        self.msg_familiar(tu, "¡Tu familiar ha sido resucitado!");
        self.enviar_panel_familiar(tu, false);
        Ok(())
    }

    // ------------------------------------------------------------------ comando y panel

    /// `/FAMILIAR [INVOCAR|RETIRAR|NOMBRE n|ELEGIR n (o TIPO n)|LISTA|INFO n]`. Sin argumentos abre el
    /// panel (o escribe el estado si el cliente no lo tiene).
    pub fn familiar_comando(&mut self, ui: i16, args: &str) {
        if !self.opts.familiares {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let (sub, resto) = match args.trim().split_once(' ') {
            Some((s, r)) => (s.to_uppercase(), r.trim()),
            None => (args.trim().to_uppercase(), ""),
        };
        if self.users[ui as usize].flags.muerto != 0 && !sub.is_empty() {
            self.msg_familiar(ui, "Estás muerto.");
            return;
        }
        match sub.as_str() {
            "" => {
                if self.cliente_con_panel_familiar(ui) {
                    self.enviar_panel_familiar(ui, true);
                } else {
                    let t = self.texto_estado_familiar(ui);
                    self.msg_familiar(ui, &t);
                }
            }
            "INVOCAR" | "LLAMAR" => self.familiar_empezar_invocacion(ui),
            "RETIRAR" => self.familiar_retirar_pedido(ui),
            "NOMBRE" => self.familiar_nombre(ui, resto),
            "TIPO" | "ELEGIR" => self.familiar_tipo(ui, resto),
            "LISTA" => self.familiar_tipo(ui, ""),
            "INFO" | "HABILIDADES" => self.familiar_info_tipo(ui, resto),
            _ => self.msg_familiar(ui, "Uso: /FAMILIAR [INVOCAR | RETIRAR | NOMBRE nombre | ELEGIR criatura | LISTA | INFO criatura]"),
        }
    }

    fn familiar_nombre(&mut self, ui: i16, nombre: &str) {
        let f = &self.users[ui as usize].familiar;
        if f.tipo == 0 {
            self.msg_familiar(ui, "No tienes familiar.");
            return;
        }
        if f.nombre_elegido {
            self.msg_familiar(ui, "Tu familiar ya tiene nombre: no se puede cambiar.");
            return;
        }
        let limpio: String = nombre.split_whitespace().collect::<Vec<_>>().join(" ");
        let tuyo = self.users[ui as usize].name.to_lowercase();
        if !nombre_valido(&limpio) || limpio.to_lowercase() == tuyo {
            self.msg_familiar(ui, "Nombre del familiar inválido: sólo letras y espacios, hasta 20, y distinto del tuyo.");
            return;
        }
        let ni = f.npc;
        {
            let f = &mut self.users[ui as usize].familiar;
            f.nombre = limpio.clone();
            f.nombre_elegido = true;
        }
        if ni > 0 && self.npc_familiar_valido(ui) {
            self.npcs[ni as usize].name = limpio.clone();
        }
        self.msg_familiar(ui, &format!("Tu familiar ahora se llama {limpio}."));
        self.enviar_panel_familiar(ui, false);
    }

    /// Índice (en `tipos_de_clase`) de lo que escribió el jugador: número desde 1 o el
    /// principio del nombre.
    fn elegir_de_lista(&self, tipos: &[i16], que: &str) -> Option<usize> {
        let q = que.trim().to_lowercase();
        if q.is_empty() {
            return None;
        }
        q.parse::<usize>().ok().and_then(|i| i.checked_sub(1)).filter(|&i| i < tipos.len()).or_else(|| {
            tipos.iter().position(|&t| {
                let n = self.base_familiar(t).nombre.to_lowercase();
                n.starts_with(&q) || n.split_whitespace().last().is_some_and(|w| w.starts_with(&q))
            })
        })
    }

    /// `/FAMILIAR ELEGIR n` (alias `TIPO`; D-351, D-424): elige cuál de sus criaturas llama
    /// "Llamado al familiar". Cada una conserva su nivel, experiencia, vida y nombre; si la
    /// elegida está afuera (o acudiendo) se retira primero (no si la acaban de golpear, como
    /// `RETIRAR`). Entre cambios hay [`ESPERA_CAMBIO_MS`]. Sin argumento, lista las criaturas
    /// con su nivel.
    fn familiar_tipo(&mut self, ui: i16, que: &str) {
        let tipos = tipos_de_clase(self.users[ui as usize].clase as u8);
        if tipos.is_empty() || self.users[ui as usize].familiar.tipo == 0 {
            self.msg_familiar(ui, SIN_FAMILIAR);
            return;
        }
        let Some(i) = self.elegir_de_lista(tipos, que) else {
            self.sincronizar_familiar(ui);
            let todos = self.users[ui as usize].familiar.todos();
            let actual = self.users[ui as usize].familiar.tipo;
            for (i, &t) in tipos.iter().enumerate() {
                let n = self.base_familiar(t).nombre;
                let p = todos.iter().find(|p| p.tipo == t);
                let detalle = p
                    .map(|p| {
                        let estado = if p.muerto { ", incapacitado" } else { "" };
                        format!(" ({}, nivel {}{estado})", p.nombre, p.nivel)
                    })
                    .unwrap_or_default();
                let marca = if t == actual { " [elegido]" } else { "" };
                self.msg_familiar(ui, &format!("{} {n}{detalle}{marca}: {}", i + 1, descripcion_tipo(t)));
            }
            self.msg_familiar(
                ui,
                "Cada criatura sube de nivel por su cuenta. Elegí cuál llamar con /FAMILIAR ELEGIR número. /FAMILIAR INFO número muestra las habilidades por nivel.",
            );
            return;
        };
        let nuevo = tipos[i];
        if nuevo == self.users[ui as usize].familiar.tipo {
            let n = self.users[ui as usize].familiar.nombre.clone();
            self.msg_familiar(ui, &format!("{n} ya es tu familiar elegido."));
            return;
        }
        let ahora = self.tactual();
        if let Some(t) = self.users[ui as usize].familiar.ultimo_cambio {
            let pasaron = ahora.wrapping_sub(t);
            if (0..ESPERA_CAMBIO_MS).contains(&pasaron) {
                let falta = (ESPERA_CAMBIO_MS - pasaron + 999) / 1000;
                self.msg_familiar(ui, &format!("Acabás de cambiar de familiar: esperá {falta} segundos."));
                return;
            }
        }
        // Afuera: se retira primero (o no se puede cambiar si lo acaban de golpear).
        self.users[ui as usize].familiar.invocando = None;
        self.sincronizar_familiar(ui);
        if self.npc_familiar_valido(ui) {
            if let Some(t) = self.users[ui as usize].familiar.ultimo_golpe {
                if ahora.wrapping_sub(t) < RETIRO_TRAS_GOLPE_MS {
                    self.msg_familiar(ui, "No puedes desinvocar a tu familiar en este momento.");
                    return;
                }
            }
            self.retirar_familiar(ui);
            let n = self.users[ui as usize].familiar.nombre.clone();
            self.msg_familiar(ui, &format!("{n} se retira a descansar."));
        }
        {
            let f = &mut self.users[ui as usize].familiar;
            if !f.otros.iter().any(|p| p.tipo == nuevo) {
                // No debería pasar (familiar_al_entrar las crea todas): una nueva.
                f.otros.push(Progreso { tipo: nuevo, ..Default::default() });
            }
            f.cambiar_a(nuevo);
            f.tipo_elegido = true;
            f.ultimo_cambio = Some(ahora);
        }
        let mut p = self.users[ui as usize].familiar.progreso();
        self.normalizar_progreso(&mut p);
        self.users[ui as usize].familiar.poner_progreso(p);
        let (nombre, nivel, muerto) = {
            let f = &self.users[ui as usize].familiar;
            (f.nombre.clone(), f.nivel, f.muerto)
        };
        let criatura = self.base_familiar(nuevo).nombre;
        self.msg_familiar(ui, &format!("Elegiste: {nombre} ({criatura}), nivel {nivel}. {}", descripcion_tipo(nuevo)));
        if muerto {
            self.msg_familiar(ui, "Está incapacitado: llévalo a la Veterinaria.");
        }
        let t = habilidad(nuevo, nivel);
        self.msg_familiar(ui, &format!("Habilidades: {t}"));
        self.enviar_panel_familiar(ui, false);
    }

    /// `/FAMILIAR INFO n`: las habilidades por nivel de una criatura (para el cliente viejo).
    fn familiar_info_tipo(&mut self, ui: i16, que: &str) {
        let tipos = tipos_de_clase(self.users[ui as usize].clase as u8);
        if tipos.is_empty() {
            self.msg_familiar(ui, SIN_FAMILIAR);
            return;
        }
        let t = match self.elegir_de_lista(tipos, que) {
            Some(i) => tipos[i],
            None => self.users[ui as usize].familiar.tipo,
        };
        let n = self.base_familiar(t).nombre;
        self.msg_familiar(ui, &format!("{n}: {}", descripcion_tipo(t)));
        if !mejoras(t).iter().any(|x| matches!(x.paso, Paso::Aprende(_))) {
            self.msg_familiar(ui, "Sin hechizos: pelea cuerpo a cuerpo y mejora el golpe y la defensa.");
        }
        let mut niveles: Vec<u8> = mejoras(t).iter().map(|x| x.nivel).collect();
        niveles.dedup();
        for n in niveles {
            let v: Vec<String> = mejoras_del_nivel(t, n).map(|x| texto_mejora(t, x).0).collect();
            self.msg_familiar(ui, &format!("Nivel {n}: {}.", v.join(" y ")));
        }
    }

    /// Las criaturas de la clase para el panel (D-351).
    pub fn opciones_familiar(&self, ui: i16) -> Vec<OpcionFamiliar> {
        tipos_de_clase(self.users[ui as usize].clase as u8)
            .iter()
            .map(|&t| {
                let b = self.base_familiar(t);
                OpcionFamiliar {
                    numero: t,
                    nombre: b.nombre,
                    cuerpo: b.cuerpo,
                    cabeza: b.cabeza,
                    desc: descripcion_tipo(t).to_string(),
                    habilidades: mejoras(t)
                        .iter()
                        .map(|x| {
                            let (nombre, desc) = texto_mejora(t, x);
                            HabilidadFamiliar { nivel: x.nivel, nombre, desc }
                        })
                        .collect(),
                }
            })
            .collect()
    }

    fn cliente_con_panel_familiar(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.cliente_nuevo && u.cliente_nuevo_version >= PaqueteExtra::Familiar { abrir: false, info: InfoFamiliar::default() }.version_minima()
    }

    /// Lo que muestra el panel.
    pub fn info_familiar(&self, ui: i16) -> InfoFamiliar {
        let f = &self.users[ui as usize].familiar;
        if f.tipo == 0 {
            return InfoFamiliar::default();
        }
        let base = self.base_familiar(f.tipo);
        let st = stats_nivel(&base, f.nivel);
        let estado = if f.muerto {
            estado_familiar::MUERTO
        } else if f.invocando.is_some() {
            estado_familiar::INVOCANDO
        } else if self.npc_familiar_valido(ui) {
            estado_familiar::INVOCADO
        } else {
            estado_familiar::RETIRADO
        };
        let hp = if self.npc_familiar_valido(ui) { self.npcs[f.npc as usize].stats.min_hp.max(0) } else { f.min_hp };
        InfoFamiliar {
            estado,
            nombre: f.nombre.clone(),
            tipo: base.nombre,
            cuerpo: base.cuerpo,
            cabeza: base.cabeza,
            nivel: f.nivel,
            exp: f.exp,
            exp_siguiente: exp_siguiente(f.nivel),
            min_hp: hp,
            max_hp: st.max_hp,
            min_hit: st.min_hit,
            max_hit: st.max_hit,
            habilidad: habilidad(f.tipo, f.nivel),
        }
    }

    /// D-424: todas las criaturas del personaje con su progreso, en el orden de la clase.
    pub fn familiares_propios(&self, ui: i16) -> Vec<FamiliarPropio> {
        let f = &self.users[ui as usize].familiar;
        if f.tipo == 0 {
            return vec![];
        }
        let actual = self.info_familiar(ui);
        let todos = f.todos();
        tipos_de_clase(self.users[ui as usize].clase as u8)
            .iter()
            .filter_map(|&t| {
                let p = todos.iter().find(|p| p.tipo == t)?;
                let base = self.base_familiar(t);
                let max_hp = stats_nivel(&base, p.nivel).max_hp;
                let (min_hp, estado) = if t == f.tipo {
                    (actual.min_hp, actual.estado)
                } else if p.muerto {
                    (0, estado_familiar::MUERTO)
                } else {
                    (p.min_hp, estado_familiar::RETIRADO)
                };
                Some(FamiliarPropio {
                    tipo: t,
                    nombre: p.nombre.clone(),
                    cuerpo: base.cuerpo,
                    cabeza: base.cabeza,
                    nivel: p.nivel,
                    exp: p.exp,
                    exp_siguiente: exp_siguiente(p.nivel),
                    min_hp,
                    max_hp,
                    estado,
                })
            })
            .collect()
    }

    /// Estado en una línea (para `/FAMILIAR` sin el panel).
    pub fn texto_estado_familiar(&self, ui: i16) -> String {
        let i = self.info_familiar(ui);
        if i.estado == estado_familiar::SIN_FAMILIAR {
            return SIN_FAMILIAR.into();
        }
        let estado = match i.estado {
            estado_familiar::INVOCADO => "a tu lado",
            estado_familiar::INVOCANDO => "acudiendo",
            estado_familiar::MUERTO => "incapacitado (llévalo a la Veterinaria)",
            _ => "descansando",
        };
        format!(
            "{} ({}), nivel {}, vida {}/{}, golpe {}-{}, experiencia {}/{}: {estado}.",
            i.nombre, i.tipo, i.nivel, i.min_hp, i.max_hp, i.min_hit, i.max_hit, i.exp, i.exp_siguiente
        )
    }

    /// Manda el panel si el cliente lo entiende y algo cambió (o si hay que abrirlo).
    pub fn enviar_panel_familiar(&mut self, ui: i16, abrir: bool) {
        if !self.opts.familiares || !self.cliente_con_panel_familiar(ui) {
            return;
        }
        let info = self.info_familiar(ui);
        // D-351: las criaturas para elegir y sus habilidades, antes del panel (que lo abre).
        let u = &self.users[ui as usize];
        let tipos = PaqueteExtra::FamiliarTipos { puede_elegir: false, actual: 0, opciones: vec![] };
        if u.cliente_nuevo_version >= tipos.version_minima() {
            // D-424: se puede elegir otra siempre que la clase tenga más de una criatura.
            let clave = (u.familiar.tipo != 0 && tipos_de_clase(u.clase as u8).len() > 1, u.familiar.tipo);
            if abrir || u.familiar.enviado_tipos != Some(clave) {
                self.users[ui as usize].familiar.enviado_tipos = Some(clave);
                let opciones = if clave.1 != 0 { self.opciones_familiar(ui) } else { vec![] };
                self.write_raw(ui, &PaqueteExtra::FamiliarTipos { puede_elegir: clave.0, actual: clave.1, opciones }.bytes());
            }
        }
        // D-424: todas las criaturas con su progreso.
        if self.users[ui as usize].cliente_nuevo_version >= (PaqueteExtra::FamiliaresPropios { seleccionado: 0, familiares: vec![] }).version_minima() {
            let clave = (self.users[ui as usize].familiar.tipo, self.familiares_propios(ui));
            if abrir || self.users[ui as usize].familiar.enviado_propios.as_ref() != Some(&clave) {
                let p = PaqueteExtra::FamiliaresPropios { seleccionado: clave.0, familiares: clave.1.clone() };
                self.users[ui as usize].familiar.enviado_propios = Some(clave);
                self.write_raw(ui, &p.bytes());
            }
        }
        if !abrir && self.users[ui as usize].familiar.enviado.as_ref() == Some(&info) {
            return;
        }
        self.users[ui as usize].familiar.enviado = Some(info.clone());
        self.write_raw(ui, &PaqueteExtra::Familiar { abrir, info }.bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charfile_ida_y_vuelta() {
        let f = Familiar {
            tipo: 128,
            nombre: "Chispa".into(),
            nombre_elegido: true,
            nivel: 12,
            exp: 345,
            min_hp: 99,
            muerto: false,
            ..Default::default()
        };
        let mut p = ProfileFile::parse("[INIT]\nClase=2\n[MASCOTAS]\nNroMascotas=0\n");
        f.escribir(&mut p);
        assert_eq!(Familiar::leer(&p), f);
        // Las secciones del VB6 quedan como estaban.
        assert_eq!(p.get("INIT", "Clase"), "2");
        assert_eq!(p.get("MASCOTAS", "NroMascotas"), "0");
        assert_eq!(Familiar::leer(&ProfileFile::parse("")), Familiar::default());
    }

    /// D-424: cada criatura con su progreso en `[FAMILIARES]`; la elegida sigue en `[FAMILIAR]`.
    #[test]
    fn charfile_con_varias_criaturas() {
        let mut f = Familiar { tipo: NPC_ELY, nombre: "Luz".into(), nombre_elegido: true, tipo_elegido: true, nivel: 9, exp: 5, min_hp: 40, ..Default::default() };
        f.otros = vec![
            Progreso { tipo: NPC_ELEMENTAL_FUEGO, nombre: "Chispa de Fuego".into(), nombre_elegido: true, nivel: 21, exp: 77, min_hp: 0, muerto: true },
            Progreso { tipo: NPC_ELEMENTAL_AGUA, nombre: "Elemental de agua".into(), nivel: 1, min_hp: 12, ..Default::default() },
        ];
        let mut p = ProfileFile::parse("[INIT]\nClase=1\n");
        f.escribir(&mut p);
        assert_eq!(p.get("FAMILIAR", "Tipo"), NPC_ELY.to_string());
        assert_eq!(p.get("FAMILIARES", &format!("T{NPC_ELEMENTAL_FUEGO}")), "21|77|0|1|1|Chispa de Fuego");
        let mut l = Familiar::leer(&p);
        l.otros.sort_by_key(|x| x.tipo);
        let mut esperado = f.clone();
        esperado.otros.sort_by_key(|x| x.tipo);
        assert_eq!(l, esperado);
        // Cambiar y volver deja todo como estaba.
        let mut g = f.clone();
        assert!(g.cambiar_a(NPC_ELEMENTAL_FUEGO));
        assert_eq!((g.tipo, g.nivel, g.exp, g.muerto, g.nombre.as_str()), (NPC_ELEMENTAL_FUEGO, 21, 77, true, "Chispa de Fuego"));
        assert!(!g.cambiar_a(NPC_LOBO));
        assert!(g.cambiar_a(NPC_ELY));
        assert_eq!(g.progreso(), f.progreso());
        // Un charfile de antes de D-424 (sólo `[FAMILIAR]`): esa criatura y nada más.
        let viejo = ProfileFile::parse("[FAMILIAR]\nTipo=128\nNombre=Chispa\nNombreElegido=1\nTipoElegido=1\nNivel=12\nExp=3\nMinHP=50\nMuerto=0\n");
        let l = Familiar::leer(&viejo);
        assert_eq!((l.tipo, l.nivel, l.nombre.as_str(), l.otros.len()), (128, 12, "Chispa", 0));
        // Una entrada rota se ignora.
        let roto = ProfileFile::parse("[FAMILIAR]\nTipo=128\n[FAMILIARES]\nT132=basura\nT127=3|1|10|0|0|Agua\n");
        assert_eq!(Familiar::leer(&roto).otros.iter().map(|p| p.tipo).collect::<Vec<_>>(), [NPC_ELEMENTAL_AGUA]);
    }

    #[test]
    fn vida_hasta_550_en_el_50() {
        let b = BaseFamiliar { max_hp: 10, min_hit: 5, max_hit: 15, ataque: 20, evasion: 20, ..Default::default() };
        assert_eq!(stats_nivel(&b, 1).max_hp, 10);
        assert_eq!(stats_nivel(&b, 50).max_hp, 550);
        let mut prev = 0;
        for n in 1..=50 {
            let s = stats_nivel(&b, n);
            assert!(s.max_hp > prev && s.max_hit >= s.min_hit);
            prev = s.max_hp;
        }
        assert_eq!(exp_siguiente(1), 100);
        assert_eq!(exp_siguiente(NIVEL_MAX), 0);
        assert!(nombre_valido("Chispa") && !nombre_valido("") && !nombre_valido("x1") && !nombre_valido(&"a".repeat(21)));
        assert_eq!(tipos_de_clase(class::MAGO)[0], NPC_ELEMENTAL_FUEGO);
        assert!(tipos_de_clase(class::GUERRERO).is_empty());
    }

    /// Criaturas con familiar en alguna clase.
    fn todas_las_criaturas() -> Vec<i16> {
        let mut v: Vec<i16> = (1..=18u8).flat_map(|c| tipos_de_clase(c).iter().copied()).collect();
        v.sort();
        v.dedup();
        v
    }

    #[test]
    fn mejora_cada_3_niveles_y_nunca_empeora() {
        let ts = todas_las_criaturas();
        assert_eq!(ts.len(), 9);
        for &t in &ts {
            assert!(!descripcion_tipo(t).is_empty(), "{t}");
            let ms = mejoras(t);
            assert!(ms.windows(2).all(|w| w[0].nivel <= w[1].nivel), "{t}: en orden");
            assert!(ms.iter().all(|x| x.nivel == 1 || x.nivel == NIVEL_MAX || x.nivel % CADA_NIVELES == 0), "{t}: niveles 1, múltiplos de 3 y 50");
            // Una mejora concreta en cada múltiplo de 3 hasta el 48 y en el 50.
            for n in (CADA_NIVELES..=48).step_by(CADA_NIVELES as usize).chain([NIVEL_MAX]) {
                assert!(mejoras_del_nivel(t, n).next().is_some(), "{t}: sin mejora en el {n}");
                assert_ne!(habilidades_activas(t, n - 1), habilidades_activas(t, n), "{t}: la mejora del {n} no cambia nada");
                for x in mejoras_del_nivel(t, n) {
                    let (titulo, desc) = texto_mejora(t, x);
                    assert!(!titulo.is_empty() && !desc.is_empty());
                }
            }
            // Nada empeora al subir: cooldown, potencia, umbral, área, duración, defensa y golpe.
            for n in 2..=NIVEL_MAX {
                let (a, b) = (habilidades_activas(t, n - 1), habilidades_activas(t, n));
                assert!(defensa_extra(t, n) >= defensa_extra(t, n - 1) && golpe_extra(t, n) >= golpe_extra(t, n - 1));
                for h in &a {
                    let Some(g) = b.iter().find(|x| x.clave == h.clave) else { panic!("{t}: perdió {} en el {n}", h.clave) };
                    assert!(g.cada_ms <= h.cada_ms, "{t} {} {n}: cooldown", h.clave);
                    assert!(g.duracion >= h.duracion, "{t} {} {n}: duración", h.clave);
                    if g.hechizo == h.hechizo {
                        assert!(g.potencia >= h.potencia, "{t} {} {n}: potencia", h.clave);
                    }
                    match (h.efecto, g.efecto) {
                        (Efecto::Cura { umbral: u0 }, Efecto::Cura { umbral: u1 }) => assert!(u1 >= u0),
                        (Efecto::Tormenta { radio: r0 }, Efecto::Tormenta { radio: r1 }) | (Efecto::Provoca { radio: r0 }, Efecto::Provoca { radio: r1 }) => assert!(r1 >= r0),
                        (x, y) => assert_eq!(std::mem::discriminant(&x), std::mem::discriminant(&y)),
                    }
                }
            }
            // Tope para que un familiar de nivel 50 no supere a un jugador.
            for h in habilidades_activas(t, NIVEL_MAX) {
                assert!(h.potencia <= 150 && h.duracion <= 110, "{t} {}", h.clave);
                assert!(h.cada_ms == 0 || h.cada_ms >= 2500, "{t} {}", h.clave);
            }
            assert!(defensa_extra(t, NIVEL_MAX) <= 8 && golpe_extra(t, NIVEL_MAX) <= 40);
        }
    }

    #[test]
    fn habilidades_por_nivel() {
        let claves = |t: i16, n: u8| habilidades_activas(t, n).iter().map(|h| (h.clave, h.hechizo)).collect::<Vec<_>>();
        // Ely: ataca; desde el 15 cura; desde el 30 paraliza; desde el 39 cura más y quita la
        // parálisis, desde el 42 el veneno.
        assert_eq!(claves(NPC_ELY, 1), [("ataque", hechizo::PROYECTIL_MAGICO)]);
        assert_eq!(claves(NPC_ELY, 14), [("ataque", hechizo::MISIL_MAGICO)]);
        assert_eq!(claves(NPC_ELY, 15), [("ataque", hechizo::MISIL_MAGICO), ("cura", hechizo::CURAR_GRAVES)]);
        assert_eq!(claves(NPC_ELY, 30).len(), 3);
        assert_eq!(claves(NPC_ELY, 42).len(), 5);
        assert_eq!(claves(NPC_ELY, 50)[1], ("cura", hechizo::CURAR_CRITICAS));
        let ely = |n| habilidades_activas(NPC_ELY, n);
        assert_eq!((ely(3)[0].potencia, ely(6)[0].cada_ms), (115, 3500));
        assert_eq!(ely(18)[1].efecto, Efecto::Cura { umbral: 60 });
        assert_eq!(proximo_nivel_mejora(NPC_ELY, 14), Some(15));
        assert_eq!(proximo_nivel_mejora(NPC_ELY, 50), None);
        // Fuego: tormenta desde el 1 cada 6 s (Expansiones), 25 baldosas en el 39.
        let tormenta = |n| habilidades_activas(NPC_ELEMENTAL_FUEGO, n).into_iter().find(|h| h.clave == "tormenta").unwrap();
        assert_eq!((tormenta(1).cada_ms, tormenta(1).efecto), (INTERVALO_TORMENTA_MS, Efecto::Tormenta { radio: 1 }));
        assert_eq!(tormenta(39).efecto, Efecto::Tormenta { radio: 2 });
        // Tierra: inmoviliza (`Sp1=24` de la plantilla), provoca desde el 15 y a todas desde el 39.
        assert_eq!(claves(NPC_ELEMENTAL_TIERRA, 1), [("control", hechizo::INMOVILIZAR)]);
        assert!(claves(NPC_ELEMENTAL_TIERRA, 15).contains(&("provoca", 0)));
        assert_eq!(defensa_extra(NPC_ELEMENTAL_TIERRA, 29), 3);
        assert_eq!(defensa_extra(NPC_ELEMENTAL_TIERRA, 30), 5);
        // Agua: paraliza desde el 1; Tornado en el 39.
        assert_eq!(claves(NPC_ELEMENTAL_AGUA, 1), [("control", hechizo::PARALIZAR)]);
        assert_eq!(claves(NPC_ELEMENTAL_AGUA, 39)[0], ("control", hechizo::TORNADO));
        // Las bestias: golpe y defensa.
        assert_eq!((golpe_extra(NPC_LOBO, 2), golpe_extra(NPC_LOBO, 3), defensa_extra(NPC_LOBO, 6)), (0, 4, 1));
        assert!(habilidad(NPC_LOBO, 1).starts_with("Ninguna") && habilidad(NPC_LOBO, 1).contains("nivel 3: Golpe +4%"));
        // Textos.
        assert!(habilidad(NPC_ELY, 14).contains("Próxima mejora, en el nivel 15: Curar heridas graves"), "{}", habilidad(NPC_ELY, 14));
        let m12 = mejoras_del_nivel(NPC_ELY, 12).next().unwrap();
        assert_eq!(texto_mejora(NPC_ELY, m12), ("Misil mágico".into(), "Proyectil mágico pasa a ser Misil mágico.".into()));
        let m6 = mejoras_del_nivel(NPC_ELY, 6).next().unwrap();
        assert_eq!(texto_mejora(NPC_ELY, m6).0, "Proyectil mágico: cada 3,5 s");
    }
}
