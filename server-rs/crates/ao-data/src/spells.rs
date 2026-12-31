//! `Dat/Hechizos.dat`: port de `CargarHechizos` (FileIO.bas:252-386), con `clsIniReader`.
//! Ante un error, MsgBox y se deja de cargar (como `LoadOBJData`).

use crate::conv::{vb, vi, vl};
use crate::paths::DataPaths;
use vb6compat::ini::IniReader;
use vb6compat::strings::val;
use vb6compat::{VbError, VbResult};

/// `tHechizo` (Declares.bas:595). `Morph` no se lee del archivo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Hechizo {
    /// Su número en `Hechizos.dat`.
    pub numero: i16,
    pub nombre: String,
    pub desc: String,
    pub palabras_magicas: String,
    pub hechizero_msg: String,
    pub target_msg: String,
    pub propio_msg: String,
    /// `Tipo As TipoHechizo`
    pub tipo: i32,
    /// `WAV As Integer`
    pub wav: i16,
    /// `FXgrh As Integer`
    pub fx_grh: i16,
    /// `loops As Byte`
    pub loops: u8,
    /// `Particle As Integer`
    pub particle: i16,
    /// `SubeHP As Byte`
    pub sube_h_p: u8,
    /// `MinHP As Integer`
    pub min_h_p: i16,
    /// `MaxHP As Integer`
    pub max_h_p: i16,
    /// `SubeMana As Byte`
    pub sube_mana: u8,
    /// `MiMana As Integer`
    pub mi_mana: i16,
    /// `MaMana As Integer`
    pub ma_mana: i16,
    /// `SubeSta As Byte`
    pub sube_sta: u8,
    /// `MinSta As Integer`
    pub min_sta: i16,
    /// `MaxSta As Integer`
    pub max_sta: i16,
    /// `SubeHam As Byte`
    pub sube_ham: u8,
    /// `MinHam As Integer`
    pub min_ham: i16,
    /// `MaxHam As Integer`
    pub max_ham: i16,
    /// `SubeSed As Byte`
    pub sube_sed: u8,
    /// `MinSed As Integer`
    pub min_sed: i16,
    /// `MaxSed As Integer`
    pub max_sed: i16,
    /// `SubeAgilidad As Byte`
    pub sube_agilidad: u8,
    /// `MinAgilidad As Integer`
    pub min_agilidad: i16,
    /// `MaxAgilidad As Integer`
    pub max_agilidad: i16,
    /// `SubeFuerza As Byte`
    pub sube_fuerza: u8,
    /// `MinFuerza As Integer`
    pub min_fuerza: i16,
    /// `MaxFuerza As Integer`
    pub max_fuerza: i16,
    /// `SubeCarisma As Byte`
    pub sube_carisma: u8,
    /// `MinCarisma As Integer`
    pub min_carisma: i16,
    /// `MaxCarisma As Integer`
    pub max_carisma: i16,
    /// `Invisibilidad As Byte`
    pub invisibilidad: u8,
    /// `Paraliza As Byte`
    pub paraliza: u8,
    /// `Inmoviliza As Byte`
    pub inmoviliza: u8,
    /// `RemoverParalisis As Byte`
    pub remover_paralisis: u8,
    /// `RemoverEstupidez As Byte`
    pub remover_estupidez: u8,
    /// `RemueveInvisibilidadParcial As Byte`
    pub remueve_invisibilidad_parcial: u8,
    /// `CuraVeneno As Byte`
    pub cura_veneno: u8,
    /// `Envenena As Byte`
    pub envenena: u8,
    /// `Maldicion As Byte`
    pub maldicion: u8,
    /// `RemoverMaldicion As Byte`
    pub remover_maldicion: u8,
    /// `Bendicion As Byte`
    pub bendicion: u8,
    /// `Revivir As Byte`
    pub revivir: u8,
    /// `Ceguera As Byte`
    pub ceguera: u8,
    /// `Estupidez As Byte`
    pub estupidez: u8,
    /// `Invoca As Byte`
    pub invoca: u8,
    /// `NumNpc As Integer`
    pub num_npc: i16,
    /// `cant As Integer`
    pub cant: i16,
    /// `IndiceDeItem` de `Hechizos.dat`: objeto que crean los hechizos `Tipo = 7`
    /// ("Materializar"). El VB6 no lo lee (D-101).
    pub indice_de_item: i16,
    /// D-250: `TeleportMap`/`TeleportX`/`TeleportY`: adónde lleva el portal de un hechizo
    /// `Tipo=5` ("Portal planar"). V0.9 lleva siempre a Intermundia (`Ciudades.dat`); el VB6 no
    /// las lee.
    pub teleport_map: i16,
    pub teleport_x: i16,
    pub teleport_y: i16,
    /// `Mimetiza As Byte`
    pub mimetiza: u8,
    /// `MinSkill As Integer`
    pub min_skill: i16,
    /// `ManaRequerido As Integer`
    pub mana_requerido: i16,
    /// D-615 `ManaClase` ("2:450,18:395"): lo que le cuesta a cada clase, si no es [`Self::mana_requerido`]. Los hechizos
    /// que comparten varias clases gastan según la reserva de cada una. El VB6 no la lee.
    pub mana_clase: Vec<(u8, i16)>,
    /// `StaRequerido As Integer`
    pub sta_requerido: i16,
    /// `Target As TargetType`
    pub target: i32,
    /// `NeedAnillo As Integer`
    pub need_anillo: i16,
    /// `NeedStaff As Integer`
    pub need_staff: i16,
    pub staff_affected: bool,
    /// `Morph As Byte` (nunca se carga).
    pub morph: u8,
    /// D-145: claves de los datos de CoverAO que el VB6 no lee (las usa el juego con
    /// `[compat] hechizos_v09`). `HechizoDeArea`/`AreaEfecto` (diámetro del área).
    pub hechizo_de_area: u8,
    pub area_efecto: i16,
    /// `Sanacion`: quita veneno, parálisis, ceguera y estupidez.
    pub sanacion: u8,
    /// `Resucita`: resurrección completa (maná y energía llenos, V0.9 hechizo 54).
    pub resucita: u8,
    /// `Metamorfosis`/`Body`/`Head`: el lanzador toma el cuerpo `body` (InmortalAO).
    pub metamorfosis: u8,
    pub body: i16,
    pub head: i16,
    /// `Desencantar`: quita veneno, ceguera, estupidez y la metamorfosis (InmortalAO).
    pub desencantar: u8,
    /// `ResucitaFamiliar`.
    pub resucita_familiar: u8,
    /// D-261: `SubeTipo`/`MinDef`/`MaxDef` (82 "Intimidar al espíritu", 83 "Cobijo seguro de
    /// Leomundo"): defensa temporal contra golpes. El VB6 no las lee.
    pub sube_tipo: u8,
    pub min_def: i16,
    pub max_def: i16,
    /// D-453: `ResistenciaMagica`: resistencia mágica temporal (se resta del daño de los
    /// hechizos, como la de los objetos "(RM +N)"; con `[compat] resistencia_magica`). El VB6
    /// no la lee.
    pub resistencia_magica: i16,
    /// D-426: `AutoLanzar` (V0.9 Declares.bas:765): se lanza sobre uno mismo apenas se elige,
    /// sin pedir objetivo (con `[compat] invisibilidad_arcana`). El VB6 no la lee.
    pub auto_lanzar: u8,
    /// D-426: `InvisibilidadArcana` (con `Invisibilidad=1`): la invisibilidad de los magos, que
    /// dura el doble y no se rompe al lanzar hechizos (con `[compat] invisibilidad_arcana`).
    pub invisibilidad_arcana: u8,
    /// D-432: `Reemplaza` (lista separada por comas): al aprenderlo, ocupa el lugar de esos
    /// hechizos (y de los que ellos reemplazan) si el usuario ya los sabe, en vez de gastar
    /// otro lugar del libro; y no se aprende si ya sabe uno que lo reemplaza. El VB6 no la lee.
    pub reemplaza: Vec<i16>,
    /// D-523 `DuracionMs`: cuánto paraliza o inmoviliza (0 = `IntervaloParalizado`). El VB6 no
    /// la lee.
    pub duracion_ms: i32,
    /// D-578 `DuracionNpcMs`: lo mismo, cuando le cae a una criatura (0 = `DuracionMs`). El VB6 no lo lee.
    pub duracion_npc_ms: i32,
    /// D-523 `NivelMaximo`: último nivel que lo puede lanzar (0 = cualquiera). El VB6 no la lee.
    pub nivel_maximo: u8,
    /// D-637: cuánto hay que esperar, después de éste, para lanzar otro que dañe en área.
    pub espera_area_ms: i32,
    /// D-627: las habilidades. `EsperaMs` mayor que 0 dice que lo es; el VB6 no lee ninguna de estas claves.
    pub habilidad: Habilidad,
}

/// D-627: lo propio de una habilidad. Todo es en % de la vida o la energía máximas, o del daño final; 0 si falta.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Habilidad {
    /// Cuánto hay que esperar para usarla de nuevo.
    pub espera_ms: i32,
    /// Cuánto dura lo que hace.
    pub efecto_ms: i32,
    /// Lo que cuesta.
    pub vida_pct: i32,
    pub energia_pct: i32,
    /// Lo que cambia el daño de las armas propias.
    pub golpe_pct: i32,
    /// Cuánto menos daño se recibe (negativo: cuánto más).
    pub defensa_pct: i32,
    /// Cuántos de los próximos ataques no fallan.
    pub aciertos: u8,
    /// Puntos que pierde la puntería del que ataca.
    pub esquiva_pct: i32,
    /// Parte del daño hecho que vuelve en vida.
    pub robo_vida_pct: i32,
    /// Parte de la vida máxima que cura en el acto.
    pub cura_pct: i32,
    /// Después de soltarse, cuánto tiempo no lo pueden paralizar de nuevo.
    pub pausa_ms: i32,
}

impl Hechizo {
    /// Casillas que alcanza para cada lado del centro un hechizo de área.
    pub fn radio_de_area(&self) -> i16 {
        (self.area_efecto / 2).max(1)
    }

    /// D-627: se usa sobre uno mismo, sin maná, y tiene su propia espera.
    pub fn es_habilidad(&self) -> bool {
        self.habilidad.espera_ms > 0
    }

    /// D-615: el maná que le cuesta a la clase.
    pub fn mana_de(&self, clase: i32) -> i16 {
        self.mana_clase.iter().find(|x| x.0 as i32 == clase).map_or(self.mana_requerido, |x| x.1)
    }

    /// D-503: el hechizo le hace mal al que lo recibe.
    pub fn ofensivo(&self) -> bool {
        self.sube_h_p == 2
            || self.sube_agilidad == 2
            || self.sube_fuerza == 2
            || [self.paraliza, self.inmoviliza, self.envenena, self.maldicion, self.ceguera, self.estupidez]
                .iter()
                .any(|&x| x > 0)
    }
}

/// Resultado de `CargarHechizos`.
#[derive(Debug, Clone, Default)]
pub struct SpellDb {
    /// `Hechizos(1 To NumeroHechizos)`: índice 0 = hechizo 1.
    pub spells: Vec<Hechizo>,
    /// Error que cortó la carga (hechizo N, error).
    pub error: Option<(i32, VbError)>,
}

impl SpellDb {
    /// `NumeroHechizos`.
    pub fn num(&self) -> i16 {
        self.spells.len() as i16
    }
    /// `Hechizos(i)` con chequeo de límites.
    pub fn get(&self, i: i32) -> VbResult<&Hechizo> {
        if i < 1 {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.spells
            .get(i as usize - 1)
            .ok_or(VbError::SubscriptOutOfRange)
    }
}

/// `CargarHechizos`.
pub fn load_spells(paths: &DataPaths) -> std::io::Result<SpellDb> {
    let leer = IniReader::load(&paths.data("Dat/Hechizos.dat"))?;
    Ok(load_spells_from(&leer))
}

/// `CargarHechizos` sobre un lector ya inicializado.
pub fn load_spells_from(leer: &IniReader) -> SpellDb {
    let mut db = SpellDb::default();
    let n = match vi(&leer.get_value("INIT", "NumeroHechizos")) {
        Ok(n) => n,
        Err(e) => {
            db.error = Some((0, e));
            return db;
        }
    };
    if n < 1 {
        db.error = Some((0, VbError::SubscriptOutOfRange));
        return db;
    }
    db.spells = vec![Hechizo::default(); n as usize];
    for i in 1..=n as i32 {
        let mut h = Hechizo::default();
        let r = load_one(leer, i, &mut h);
        db.spells[i as usize - 1] = h;
        if let Err(e) = r {
            db.error = Some((i, e));
            break;
        }
    }
    db
}

fn load_one(leer: &IniReader, i: i32, h: &mut Hechizo) -> VbResult<()> {
    let sec = format!("Hechizo{i}");
    let sec_lc = format!("hechizo{i}");
    h.numero = i as i16;
    h.nombre = leer.get_value(&sec, "Nombre");
    h.desc = leer.get_value(&sec, "Desc");
    h.palabras_magicas = leer.get_value(&sec, "PalabrasMagicas");
    h.hechizero_msg = leer.get_value(&sec, "HechizeroMsg");
    h.target_msg = leer.get_value(&sec, "TargetMsg");
    h.propio_msg = leer.get_value(&sec, "PropioMsg");
    h.tipo = vl(&leer.get_value(&sec, "Tipo"))?;
    h.wav = vi(&leer.get_value(&sec, "WAV"))?;
    h.fx_grh = vi(&leer.get_value(&sec, "Fxgrh"))?;
    h.loops = vb(&leer.get_value(&sec, "Loops"))?;
    h.particle = vi(&leer.get_value(&sec, "Particle"))?;
    h.sube_h_p = vb(&leer.get_value(&sec, "SubeHP"))?;
    h.min_h_p = vi(&leer.get_value(&sec, "MinHP"))?;
    h.max_h_p = vi(&leer.get_value(&sec, "MaxHP"))?;
    h.sube_mana = vb(&leer.get_value(&sec, "SubeMana"))?;
    h.mi_mana = vi(&leer.get_value(&sec, "MinMana"))?;
    h.ma_mana = vi(&leer.get_value(&sec, "MaxMana"))?;
    h.sube_sta = vb(&leer.get_value(&sec, "SubeSta"))?;
    h.min_sta = vi(&leer.get_value(&sec, "MinSta"))?;
    h.max_sta = vi(&leer.get_value(&sec, "MaxSta"))?;
    h.sube_ham = vb(&leer.get_value(&sec, "SubeHam"))?;
    h.min_ham = vi(&leer.get_value(&sec, "MinHam"))?;
    h.max_ham = vi(&leer.get_value(&sec, "MaxHam"))?;
    h.sube_sed = vb(&leer.get_value(&sec, "SubeSed"))?;
    h.min_sed = vi(&leer.get_value(&sec, "MinSed"))?;
    h.max_sed = vi(&leer.get_value(&sec, "MaxSed"))?;
    h.sube_agilidad = vb(&leer.get_value(&sec, "SubeAG"))?;
    h.min_agilidad = vi(&leer.get_value(&sec, "MinAG"))?;
    h.max_agilidad = vi(&leer.get_value(&sec, "MaxAG"))?;
    h.sube_fuerza = vb(&leer.get_value(&sec, "SubeFU"))?;
    h.min_fuerza = vi(&leer.get_value(&sec, "MinFU"))?;
    h.max_fuerza = vi(&leer.get_value(&sec, "MaxFU"))?;
    h.sube_carisma = vb(&leer.get_value(&sec, "SubeCA"))?;
    h.min_carisma = vi(&leer.get_value(&sec, "MinCA"))?;
    h.max_carisma = vi(&leer.get_value(&sec, "MaxCA"))?;
    h.invisibilidad = vb(&leer.get_value(&sec, "Invisibilidad"))?;
    h.paraliza = vb(&leer.get_value(&sec, "Paraliza"))?;
    h.inmoviliza = vb(&leer.get_value(&sec, "Inmoviliza"))?;
    h.remover_paralisis = vb(&leer.get_value(&sec, "RemoverParalisis"))?;
    h.remover_estupidez = vb(&leer.get_value(&sec, "RemoverEstupidez"))?;
    h.remueve_invisibilidad_parcial = vb(&leer.get_value(&sec, "RemueveInvisibilidadParcial"))?;
    h.cura_veneno = vb(&leer.get_value(&sec, "CuraVeneno"))?;
    h.envenena = vb(&leer.get_value(&sec, "Envenena"))?;
    h.maldicion = vb(&leer.get_value(&sec, "Maldicion"))?;
    h.remover_maldicion = vb(&leer.get_value(&sec, "RemoverMaldicion"))?;
    h.bendicion = vb(&leer.get_value(&sec, "Bendicion"))?;
    h.revivir = vb(&leer.get_value(&sec, "Revivir"))?;
    h.ceguera = vb(&leer.get_value(&sec, "Ceguera"))?;
    h.estupidez = vb(&leer.get_value(&sec, "Estupidez"))?;
    h.invoca = vb(&leer.get_value(&sec, "Invoca"))?;
    h.num_npc = vi(&leer.get_value(&sec, "NumNpc"))?;
    h.cant = vi(&leer.get_value(&sec, "Cant"))?;
    h.indice_de_item = vi(&leer.get_value(&sec, "IndiceDeItem")).unwrap_or(0);
    h.teleport_map = vi(&leer.get_value(&sec, "TeleportMap")).unwrap_or(0);
    h.teleport_x = vi(&leer.get_value(&sec, "TeleportX")).unwrap_or(0);
    h.teleport_y = vi(&leer.get_value(&sec, "TeleportY")).unwrap_or(0);
    h.mimetiza = vb(&leer.get_value(&sec_lc, "Mimetiza"))?;
    h.min_skill = vi(&leer.get_value(&sec, "MinSkill"))?;
    h.mana_requerido = vi(&leer.get_value(&sec, "ManaRequerido"))?;
    h.sta_requerido = vi(&leer.get_value(&sec, "StaRequerido"))?;
    h.target = vl(&leer.get_value(&sec, "Target"))?;
    h.need_anillo = vi(&leer.get_value(&sec, "NeedAnillo"))?;
    h.need_staff = vi(&leer.get_value(&sec, "NeedStaff"))?;
    h.staff_affected = val(&leer.get_value(&sec, "StaffAffected")) != 0.0;
    // D-145: sin cortar la carga si traen basura (el VB6 no las lee).
    let byte = |k: &str| vb(&leer.get_value(&sec, k)).unwrap_or(0);
    let int = |k: &str| vi(&leer.get_value(&sec, k)).unwrap_or(0);
    h.hechizo_de_area = byte("HechizoDeArea");
    h.area_efecto = int("AreaEfecto");
    h.sanacion = byte("Sanacion");
    h.resucita = byte("Resucita");
    h.metamorfosis = byte("Metamorfosis");
    h.body = int("Body");
    h.head = int("Head");
    h.desencantar = byte("Desencantar");
    h.resucita_familiar = byte("ResucitaFamiliar");
    h.sube_tipo = byte("SubeTipo");
    h.min_def = int("MinDef");
    h.max_def = int("MaxDef");
    h.resistencia_magica = int("ResistenciaMagica");
    h.auto_lanzar = byte("AutoLanzar");
    h.invisibilidad_arcana = byte("InvisibilidadArcana");
    h.duracion_ms = val(&leer.get_value(&sec, "DuracionMs")).clamp(0.0, 600_000.0) as i32;
    h.duracion_npc_ms = val(&leer.get_value(&sec, "DuracionNpcMs")).clamp(0.0, 600_000.0) as i32;
    h.nivel_maximo = byte("NivelMaximo");
    let ms = |k: &str| val(&leer.get_value(&sec, k)).clamp(0.0, 600_000.0) as i32;
    let pct = |k: &str| val(&leer.get_value(&sec, k)).clamp(-90.0, 100.0) as i32;
    h.espera_area_ms = ms("EsperaAreaMs");
    h.habilidad = Habilidad {
        espera_ms: ms("EsperaMs"),
        efecto_ms: ms("EfectoMs"),
        vida_pct: pct("VidaPct").clamp(0, 90),
        energia_pct: pct("EnergiaPct").max(0),
        golpe_pct: pct("GolpePct"),
        defensa_pct: pct("DefensaPct").min(90),
        aciertos: byte("Aciertos"),
        esquiva_pct: pct("EsquivaPct").max(0),
        robo_vida_pct: pct("RoboVidaPct").max(0),
        cura_pct: pct("CuraPct").max(0),
        pausa_ms: ms("PausaMs"),
    };
    h.mana_clase = leer
        .get_value(&sec, "ManaClase")
        .split('\'')
        .next()
        .unwrap_or("")
        .split(',')
        .filter_map(|x| x.split_once(':'))
        .filter_map(|(c, m)| Some((c.trim().parse().ok()?, m.trim().parse::<i16>().ok().filter(|&m| m > 0)?)))
        .collect();
    h.reemplaza = leer
        .get_value(&sec, "Reemplaza")
        .split(',')
        .filter_map(|x| x.split('\'').next().unwrap_or("").trim().parse::<i16>().ok())
        .filter(|&x| x > 0)
        .collect();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hechizos_dat_real() {
        let p = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let db = load_spells(&p).unwrap();
        assert_eq!(db.error, None);
        assert_eq!(db.num(), 124);
        let h = db.get(1).unwrap();
        assert_eq!(h.nombre, "Curar veneno");
        assert_eq!(h.palabras_magicas, "Nihil Ved");
        assert_eq!((h.tipo, h.wav, h.fx_grh, h.loops), (2, 87, 2, 2));
        assert_eq!((h.cura_veneno, h.min_skill, h.mana_requerido), (1, 8, 10));
        assert_eq!((h.sta_requerido, h.target), (1, 1));
        let h2 = db.get(2).unwrap();
        assert_eq!(
            h2.palabras_magicas,
            "                                         Fi'Ge'Lain"
        );
        assert!(db.get(125).is_err());
    }
}
