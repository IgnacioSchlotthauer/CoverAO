//! Constantes de lógica de juego de Declares.bas (y algunos módulos) que no están en
//! `ao_data::consts`.

/// `MAX_INVENTORY_OBJS` (Declares.bas:493).
pub const MAX_INVENTORY_OBJS: i16 = 10000;
/// `iORO` (Declares.bas:390).
pub const I_ORO: i16 = 12;
/// `SACRI` (Declares.bas:164): pendiente del sacrificio.
pub const SACRI: i16 = 1081;
/// `MAXATRIBUTOS` (Declares.bas:276).
pub const MAXATRIBUTOS: u8 = 35;
/// `MINATRIBUTOS` (Declares.bas:277).
pub const MINATRIBUTOS: u8 = 6;
/// `LAUDMAGICO` (Declares.bas:163).
pub const LAUDMAGICO: i16 = 696;
/// `FLAUTAMAGICA` (Declares.bas:165).
pub const FLAUTAMAGICA: i16 = 208;
/// D-142: "Laúd" y "Flauta" (instrumentos, `ObjType = 26`) del `obj.dat` de CoverAO V0.9, que
/// hacen de laúd/flauta mágicos con `[compat] instrumentos_v09`.
pub const LAUD_V09: i16 = 469;
pub const FLAUTA_V09: i16 = 540;
/// `SUPERANILLO` (modHechizos.bas:34).
pub const SUPERANILLO: i16 = 700;
/// `RANGO_VISION_X`/`RANGO_VISION_Y` (AI_NPC.bas:48).
pub const RANGO_VISION_X: i16 = 8;
pub const RANGO_VISION_Y: i16 = 6;
/// `MAXSKILLPOINTS` (Declares.bas:356).
pub const MAXSKILLPOINTS: u8 = 100;
/// `MIN_APUÑALAR` (Declares.bas:334).
pub const MIN_APUNALAR: u8 = 10;
/// `INFINITE_LOOPS` (Declares.bas:47).
pub const INFINITE_LOOPS: i16 = -1;
/// `MAXEXP` (Declares.bas:272).
pub const MAXEXP: f64 = 199_999_999.0;
/// `EspadaMataDragonesIndex` (Declares.bas:162).
pub const ESPADA_MATA_DRAGONES_INDEX: i16 = 402;
/// `FXSANGRE` (Declares.bas:48).
pub const FXSANGRE: i16 = 14;

/// `STAT_*` (Declares.bas:579).
pub const STAT_MAXELV: u8 = 50;
pub const STAT_MAXHP: i16 = 999;
pub const STAT_MAXSTA: i16 = 999;
pub const STAT_MAXMAN: i16 = 9999;
pub const STAT_MAXHIT_UNDER36: i16 = 99;
pub const STAT_MAXHIT_OVER36: i16 = 999;
pub const STAT_MAXDEF: u8 = 99;

/// `AumentoST*` (Declares.bas:444).
pub const AUMENTO_ST_DEF: i16 = 15;
pub const AUMENTO_ST_LADRON: i16 = AUMENTO_ST_DEF + 3;
pub const AUMENTO_ST_MAGO: i16 = AUMENTO_ST_DEF - 1;
pub const AUMENTO_ST_LENADOR: i16 = AUMENTO_ST_DEF + 23;
pub const AUMENTO_ST_PESCADOR: i16 = AUMENTO_ST_DEF + 20;
pub const AUMENTO_ST_MINERO: i16 = AUMENTO_ST_DEF + 25;

/// Sonidos (Declares.bas:466).
pub mod snd {
    pub const SWING: u8 = 2;
    pub const WARP: u8 = 3;
    pub const PUERTA: u8 = 5;
    pub const NIVEL: u8 = 6;
    pub const USERMUERTE: u8 = 11;
    pub const IMPACTO: u8 = 10;
    pub const IMPACTO2: u8 = 12;
    pub const TALAR: u8 = 13;
    pub const PESCAR: u8 = 14;
    pub const MINERO: u8 = 15;
    pub const SACARARMA: u8 = 25;
    pub const ESCUDO: u8 = 37;
    pub const BEBER: u8 = 46;
    /// `SND_Dm20 As Integer = 243`.
    pub const DM20: u8 = 243;
}

/// `e_SoundIndex` (clsMapSoundManager.cls:51).
pub mod sound_index {
    pub const MUERTE_HOMBRE: u8 = 11;
    pub const MUERTE_MUJER: u8 = 74;
    pub const FLECHA_IMPACTO: u8 = 65;
    pub const CONVERSION_BARCO: u8 = 55;
    pub const MORFAR_MANZANA: u8 = 82;
    pub const SOUND_COMIDA: u8 = 7;
}

/// `e_ObjetosCriticos` (Declares.bas:1534).
pub mod obj_critico {
    pub const MANZANA: i16 = 1;
    pub const MANZANA2: i16 = 2;
    pub const MANZANA_NEWBIE: i16 = 467;
}

/// Herramientas (Declares.bas:282-301).
pub mod herramienta {
    pub const LENA: i16 = 58;
    pub const DAGA: i16 = 15;
    pub const HACHA_LENADOR: i16 = 127;
    pub const PIQUETE_MINERO: i16 = 187;
    pub const MARTILLO_HERRERO: i16 = 389;
    pub const SERRUCHO_CARPINTERO: i16 = 198;
    pub const RED_PESCA: i16 = 543;
    pub const CANA_PESCA: i16 = 138;
    /// "Caña de Pesca" de los datos de CoverAO (V0.9 `CAÑA_PESCA`); sólo con
    /// `[compat] cana_de_pesca` (D-108).
    pub const CANA_PESCA_COVERAO: i16 = 881;
}

/// `FundirMetal` (Declares.bas:431): "skill" pedido por `WorkRequestTarget`.
pub const FUNDIR_METAL: u8 = 88;

/// Barcos (Declares.bas:62-73).
pub mod barco {
    pub const FRAGATA_FANTASMAL: i16 = 87;
    pub const FRAGATA_REAL: i16 = 190;
    pub const FRAGATA_CAOS: i16 = 189;
    pub const BARCA: i16 = 84;
    pub const GALERA: i16 = 85;
    pub const GALEON: i16 = 86;
    pub const BARCA_CIUDA: i16 = 84;
    pub const BARCA_PK: i16 = 396;
    pub const GALERA_CIUDA: i16 = 397;
    pub const GALERA_PK: i16 = 398;
    pub const GALEON_CIUDA: i16 = 399;
    pub const GALEON_PK: i16 = 400;
}

/// `PartesCuerpo` (Declares.bas:259).
pub mod partes_cuerpo {
    pub const CABEZA: i32 = 1;
    pub const BRAZO_DERECHO: i32 = 4;
    pub const BRAZO_IZQUIERDO: i32 = 5;
    pub const TORSO: i32 = 6;
}

/// `eTrigger6` (Declares.bas:211).
pub mod trigger6 {
    pub const PERMITE: u8 = 1;
    pub const PROHIBE: u8 = 2;
    pub const AUSENTE: u8 = 3;
}

/// Pretorianos (praetorians.bas:30).
pub mod pretoriano {
    pub const PRCLER: i16 = 900;
    pub const PRGUER: i16 = 901;
    pub const PRMAGO: i16 = 902;
    pub const PRCAZA: i16 = 903;
    pub const PRKING: i16 = 904;
}

/// `ELEMENTALFUEGO`/`ELEMENTALTIERRA` (Declares.bas).
pub const ELEMENTALFUEGO: i16 = 93;
pub const ELEMENTALTIERRA: i16 = 94;

/// `MAXORO` (Declares.bas:271).
pub const MAXORO: i32 = 90_000_000;
