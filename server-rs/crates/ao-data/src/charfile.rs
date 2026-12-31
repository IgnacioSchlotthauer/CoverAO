//! Charfiles `Charfile/NOMBRE.chr`.
//!
//! * Carga: port de `LoadUserInit` + `LoadUserStats` (FileIO.bas:966 y :909), en el orden en
//!   que los llama `ConnectUser` (TCP.bas:921-923), leyendo con `clsIniReader`. Usan
//!   `CInt`/`CByte`/`CLng`/`CDbl` sobre strings: una clave faltante (`""`) da error 13. Como
//!   `ConnectUser` no tiene `On Error`, cualquier error aborta el login; por eso la carga es
//!   todo-o-nada ([`CharFile::load`] devuelve `Err`).
//! * Guardado: port de `SaveUser` (FileIO.bas:1699): una secuencia de `WriteVar` en el mismo
//!   orden. Cada `WriteVar` del VB6 se persiste al instante, así que ante un error
//!   (`Errhandler` ⇒ `LogError`) lo escrito hasta ese punto queda en disco; acá también.
//!
//! Lo que no es persistido por estas rutinas (sección `[Guild]`, `Logged`, `[RESEARCH]`, `Ban`
//! al banear, etc.) lo escriben otros módulos con `WriteVar` directo y se conserva tal cual.

use crate::consts::{
    ranura_equipo, BOVEDA_SLOTS_TOTAL, INVENTARIO_SLOTS_TOTAL, MAXMASCOTAS, MAXUSERHECHIZOS, MAX_BANCOINVENTORY_SLOTS,
    MAX_INVENTORY_SLOTS, MAX_INVENTORY_SLOTS_NUEVO, NUMATRIBUTOS, NUMSKILLS,
};
use crate::conv::vi;
use crate::maps::{ObjSlot, WorldPos};
use std::path::Path;
use vb6compat::ini::{IniReader, ProfileFile};
use vb6compat::strings::{
    cbyte_str, cdbl_str, cint_str, clng_str, cstr_f64, instr, is_numeric, left, read_field,
};
use vb6compat::time::VbDateTime;
use vb6compat::{VbError, VbResult};

/// `tFacciones` (Declares.bas).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Faccion {
    pub armada_real: u8,
    pub ciudadano: u8,
    pub fuerzas_caos: u8,
    pub renegado: u8,
    pub milicia: u8,
    pub republicano: u8,
    pub ciudadanos_matados: i16,
    pub renegados_matados: i16,
    pub republicanos_matados: i16,
    pub milicianos_matados: i16,
    pub armada_matados: i16,
    pub caos_matados: i16,
    pub rango: u8,
}

/// D-465: la carrera en el ejército (claves nuevas de `[FACCIONES]`; el VB6 las ignora).
/// Sin ejército ni historia es [`Default`] y no se escribe nada.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CarreraFaccion {
    /// Enemigos derrotados que cuentan, desde que se enlistó (`Meritos`).
    pub meritos: i32,
    /// Cuándo se enlistó, en segundos Unix (`Enlistado`); 0 = sin ejército o de antes de D-465.
    pub enlistado: i64,
    /// Rango más alto que alcanzó en su vida (`RangoMaximo`).
    pub rango_max: u8,
    /// Méritos que tenía al irse (`MeritosPrevios`) y de qué ejército (`EjercitoPrevio`:
    /// 1 Armada, 2 Milicia, 3 Caos).
    pub meritos_previos: i32,
    pub ejercito_previo: u8,
    /// Veces que lo expulsaron (`Expulsiones`) y hasta cuándo no puede volver a enlistarse, en
    /// segundos Unix (`VetadoHasta`).
    pub expulsiones: u8,
    pub vetado_hasta: i64,
    /// Última propuesta de evento al staff, en segundos Unix (`UltimaPropuesta`, rango 10).
    pub ultima_propuesta: i64,
    /// Lo que ya le dieron por su rango (`RecompensasDadas`): 1 y 2, las armaduras de 1.ª y 2.ª; 4, 8 y 16, lo de los rangos 4, 7 y 8.
    pub entregado: u8,
    /// Víctimas que ya dieron un mérito hace poco: nombre en mayúsculas y segundos Unix
    /// (`VictimasRecientes=NOMBRE:123,OTRO:456`).
    pub victimas: Vec<(String, i64)>,
}

impl CarreraFaccion {
    fn leer(f: &IniReader) -> Self {
        let n = |k: &str| f.get_value("FACCIONES", k).trim().parse::<i64>().unwrap_or(0).max(0);
        let byte = |k: &str| n(k).min(u8::MAX as i64) as u8;
        let largo = |k: &str| n(k).min(i32::MAX as i64) as i32;
        CarreraFaccion {
            meritos: largo("Meritos"),
            enlistado: n("Enlistado"),
            rango_max: byte("RangoMaximo"),
            meritos_previos: largo("MeritosPrevios"),
            ejercito_previo: byte("EjercitoPrevio"),
            expulsiones: byte("Expulsiones"),
            vetado_hasta: n("VetadoHasta"),
            ultima_propuesta: n("UltimaPropuesta"),
            entregado: byte("RecompensasDadas"),
            victimas: f
                .get_value("FACCIONES", "VictimasRecientes")
                .split(',')
                .filter_map(|v| {
                    let (nombre, t) = v.trim().rsplit_once(':')?;
                    Some((nombre.to_string(), t.parse().ok()?))
                })
                .collect(),
        }
    }

    /// Escribe las claves (o las borra si valen 0).
    fn guardar(&self, f: &mut ProfileFile) {
        let mut w = |k: &str, v: i64| {
            let t = (v != 0).then(|| v.to_string());
            f.set("FACCIONES", k, t.as_deref());
        };
        w("Meritos", self.meritos as i64);
        w("Enlistado", self.enlistado);
        w("RangoMaximo", self.rango_max as i64);
        w("MeritosPrevios", self.meritos_previos as i64);
        w("EjercitoPrevio", self.ejercito_previo as i64);
        w("Expulsiones", self.expulsiones as i64);
        w("VetadoHasta", self.vetado_hasta);
        w("UltimaPropuesta", self.ultima_propuesta);
        w("RecompensasDadas", self.entregado as i64);
        let v: Vec<String> = self.victimas.iter().map(|(n, t)| format!("{n}:{t}")).collect();
        f.set("FACCIONES", "VictimasRecientes", (!v.is_empty()).then(|| v.join(",")).as_deref());
    }
}

/// `UserObj` del inventario (ObjIndex, Amount, Equipped).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InvSlot {
    pub obj_index: i16,
    pub amount: i16,
    pub equipped: u8,
}

/// Todo lo que `LoadUserInit`/`LoadUserStats` leen y `SaveUser` escribe.
///
/// Los campos de apariencia guardan lo que se **escribe** (`Head` = `OrigChar.Head`; `Body`,
/// `Arma`, `Escudo`, `Casco` y `Heading` = `Char.*`) y al cargar se leen en `OrigChar`.
#[derive(Debug, Clone, PartialEq)]
pub struct CharFile {
    // [FLAGS]
    pub muerto: u8,
    pub escondido: u8,
    pub hambre: u8,
    pub sed: u8,
    pub desnudo: u8,
    /// Sólo se escribe (lo lee `ConnectUser` aparte con `GetVar`).
    pub ban: u8,
    pub navegando: u8,
    pub montando: u8,
    pub envenenado: u8,
    pub paralizado: u8,
    // [CONSEJO]
    pub pertenece: u8,
    pub pertenece_caos: u8,
    // [COUNTERS]
    pub pena: i32,
    pub faccion: Faccion,
    /// D-465: méritos, fecha de enlistado e historia en los ejércitos.
    pub carrera: CarreraFaccion,
    /// D-565: `[MERCADO] Hechas=`, los movimientos del mercado que ya están en la bóveda. Se guarda junto con
    /// ella: por eso va acá y no en un guardado aparte.
    pub mercado: String,
    /// `UserAtributos(1 To 5) As Byte`.
    pub atributos: [u8; NUMATRIBUTOS as usize],
    /// `UserSkills(1 To 27) As Byte`.
    pub skills: [u8; NUMSKILLS as usize],
    // [CONTACTO]
    /// `None` = `vbNullString` (clave ausente): `SaveUser` la borra (D-009).
    pub email: Option<String>,
    // [INIT]
    /// `genero As eGenero` (Long).
    pub genero: i32,
    pub raza: i32,
    pub hogar: i32,
    pub clase: i32,
    /// `None` = `vbNullString` (clave ausente o nunca asignada).
    pub desc: Option<String>,
    /// `Char.heading As eHeading` (cargado con `CInt`).
    pub heading: i32,
    pub head: i16,
    pub body: i16,
    pub arma: i16,
    pub escudo: i16,
    pub casco: i16,
    pub pos: WorldPos,
    // [STATS]
    pub gld: i32,
    pub banco: i32,
    pub max_hp: i16,
    pub min_hp: i16,
    pub max_sta: i16,
    pub min_sta: i16,
    pub max_man: i16,
    pub min_man: i16,
    pub max_hit: i16,
    pub min_hit: i16,
    /// `MaxAGU As Integer`, pero se carga con `CByte` (FileIO.bas:943).
    pub max_agu: i16,
    pub min_agu: i16,
    pub max_ham: i16,
    pub min_ham: i16,
    pub skill_pts: i16,
    pub exp: f64,
    pub elu: i32,
    pub elv: u8,
    // [MUERTES]
    pub usuarios_matados: i32,
    pub npcs_muertos: i16,
    // [BancoInventory]
    pub banco_nro_items: i16,
    pub banco_objs: [ObjSlot; MAX_BANCOINVENTORY_SLOTS as usize],
    // [Inventory]
    pub nro_items: i16,
    pub objs: [InvSlot; MAX_INVENTORY_SLOTS as usize],
    pub weapon_eqp_slot: u8,
    pub armour_eqp_slot: u8,
    pub escudo_eqp_slot: u8,
    pub casco_eqp_slot: u8,
    pub barco_slot: u8,
    pub municion_eqp_slot: u8,
    /// `MonturaSlot As Byte` (cargado con `CInt`).
    pub montura_slot: u8,
    pub anillo_eqp_slot: u8,
    /// D-505: `[Equipo] AnilloBonus`: lo que el anillo puesto ya sumó a las skills o atributos
    /// guardados (`efecto-cuál-cuánto`). `None` si el archivo no lo tiene.
    pub anillo_bonus: Option<(u8, u8, u8)>,
    /// D-512: `[Caza] Tecnica`: último manual de caza aprendido (0 a 10). El VB6 no la lee.
    pub tecnica_caza: u8,
    /// D-439: casillas 26..=43 de `Invent.Object` (`objs_nuevos[i]` es la casilla `26 + i`): las
    /// 26..=36 del inventario 6×6 se guardan como `Obj26..Obj36` de `[Inventory]` y las ranuras
    /// de equipo 37..=43 en `[Equipo]` ([`CLAVES_EQUIPO`]). El VB6 lee sólo `Obj1..Obj25` y no
    /// conoce `[Equipo]`: las ignora. Los `*EqpSlot` de arriba pueden valer más de 25; en
    /// `[Inventory]` se escriben en 0 (el VB6 daría error 9) y el valor real va a `[Equipo]`.
    pub objs_nuevos: [InvSlot; (INVENTARIO_SLOTS_TOTAL - MAX_INVENTORY_SLOTS) as usize],
    /// D-550: casillas 41..=120 de la bóveda (las pestañas compradas), en `[BovedaExtra]` como
    /// `Obj41..Obj120`. El VB6 no la conoce.
    pub banco_nuevos: [ObjSlot; (BOVEDA_SLOTS_TOTAL - MAX_BANCOINVENTORY_SLOTS) as usize],
    // [HECHIZOS]
    pub hechizos: [i16; MAXUSERHECHIZOS as usize],
    // [MASCOTAS]
    pub nro_mascotas: i16,
    pub mascotas_type: [i16; MAXMASCOTAS as usize],
    // [Guild]
    pub guild_index: i16,
}

impl Default for CharFile {
    fn default() -> Self {
        Self {
            muerto: 0,
            escondido: 0,
            hambre: 0,
            sed: 0,
            desnudo: 0,
            ban: 0,
            navegando: 0,
            montando: 0,
            envenenado: 0,
            paralizado: 0,
            pertenece: 0,
            pertenece_caos: 0,
            pena: 0,
            faccion: Faccion::default(),
            carrera: CarreraFaccion::default(),
            mercado: String::new(),
            atributos: [0; NUMATRIBUTOS as usize],
            skills: [0; NUMSKILLS as usize],
            email: None,
            genero: 0,
            raza: 0,
            hogar: 0,
            clase: 0,
            desc: None,
            heading: 0,
            head: 0,
            body: 0,
            arma: 0,
            escudo: 0,
            casco: 0,
            pos: WorldPos::default(),
            gld: 0,
            banco: 0,
            max_hp: 0,
            min_hp: 0,
            max_sta: 0,
            min_sta: 0,
            max_man: 0,
            min_man: 0,
            max_hit: 0,
            min_hit: 0,
            max_agu: 0,
            min_agu: 0,
            max_ham: 0,
            min_ham: 0,
            skill_pts: 0,
            exp: 0.0,
            elu: 0,
            elv: 0,
            usuarios_matados: 0,
            npcs_muertos: 0,
            banco_nro_items: 0,
            banco_objs: [ObjSlot::default(); MAX_BANCOINVENTORY_SLOTS as usize],
            nro_items: 0,
            objs: [InvSlot::default(); MAX_INVENTORY_SLOTS as usize],
            weapon_eqp_slot: 0,
            armour_eqp_slot: 0,
            escudo_eqp_slot: 0,
            casco_eqp_slot: 0,
            barco_slot: 0,
            municion_eqp_slot: 0,
            montura_slot: 0,
            anillo_eqp_slot: 0,
            anillo_bonus: None,
            tecnica_caza: 0,
            objs_nuevos: [InvSlot::default(); (INVENTARIO_SLOTS_TOTAL - MAX_INVENTORY_SLOTS) as usize],
            banco_nuevos: [ObjSlot::default(); (BOVEDA_SLOTS_TOTAL - MAX_BANCOINVENTORY_SLOTS) as usize],
            hechizos: [0; MAXUSERHECHIZOS as usize],
            nro_mascotas: 0,
            mascotas_type: [0; MAXMASCOTAS as usize],
            guild_index: 0,
        }
    }
}

/// D-439: un `*EqpSlot` como lo puede leer el VB6 (las casillas nuevas, 26..=43, van en 0).
fn vb6_slot(s: u8) -> u8 {
    if s > MAX_INVENTORY_SLOTS {
        0
    } else {
        s
    }
}

fn int_to_byte(x: i16) -> VbResult<u8> {
    u8::try_from(x).map_err(|_| VbError::Overflow)
}
fn long_to_int(x: i32) -> VbResult<i16> {
    i16::try_from(x).map_err(|_| VbError::Overflow)
}

/// Datos extra que `SaveUser` toma del estado en memoria del usuario.
#[derive(Debug, Clone, Default)]
pub struct SaveExtra {
    /// `UserList.ip`.
    pub ip: String,
    /// `Date` y `Time` al momento de guardar.
    pub now: VbDateTime,
    /// `flags.TomoPocion`: si es `true` se guardan [`atributos_backup`](Self::atributos_backup).
    pub tomo_pocion: bool,
    /// `UserAtributosBackUP`.
    pub atributos_backup: [u8; NUMATRIBUTOS as usize],
    /// Por mascota: `MascotasIndex(i) > 0` y `Npclist(..).Contadores.TiempoExistencia <> 0`
    /// (invocada ⇒ se guarda `"0"` y se descuenta de `NroMascotas`).
    pub mascota_invocada: [bool; MAXMASCOTAS as usize],
}

/// Resultado de [`CharFile::save_to`].
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveOutcome {
    /// `Clase = 0 Or ELV = 0`: no se guardó nada (se loguea `LogCriticEvent`).
    pub skipped_null: bool,
    /// Error que cortó `SaveUser` (se loguea "Error en SaveUser").
    pub error: Option<VbError>,
    /// Nuevo valor de `Char.Head` si `SaveUser` lo cambió (muertos: la cabeza del archivo
    /// durante el guardado y `iCabezaMuerto` al terminar bien).
    pub char_head: Option<i16>,
}

/// D-439: claves de `[Equipo]` para las ranuras de equipo 37..=43, en orden.
pub const CLAVES_EQUIPO: [(u8, &str); 7] = [
    (ranura_equipo::ARMA, "Arma"),
    (ranura_equipo::ARMADURA, "Armadura"),
    (ranura_equipo::CASCO, "Casco"),
    (ranura_equipo::ESCUDO, "Escudo"),
    (ranura_equipo::BARCA, "Barca"),
    (ranura_equipo::MONTURA, "Montura"),
    (ranura_equipo::RUNA, "Runa"),
];

/// D-439: claves de los `*EqpSlot` (las de `[Inventory]`, repetidas en `[Equipo]` cuando el
/// valor real pasa de 25).
const CLAVES_EQP_SLOT: [&str; 8] = [
    "WeaponEqpSlot",
    "ArmourEqpSlot",
    "EscudoEqpSlot",
    "CascoEqpSlot",
    "BarcoSlot",
    "MunicionSlot",
    "MonturaSlot",
    "AnilloSlot",
];

/// `iCabezaMuerto` (Declares.bas:387).
pub const I_CABEZA_MUERTO: i16 = 500;

impl CharFile {
    /// Carga desde disco (`Leer.Initialize` + `LoadUserInit` + `LoadUserStats`).
    pub fn load(path: &Path) -> VbResult<Self> {
        let leer = IniReader::load(path).map_err(|_| VbError::FileNotFound)?;
        Self::load_from(&leer)
    }

    /// Carga desde un `clsIniReader` ya inicializado.
    pub fn load_from(f: &IniReader) -> VbResult<Self> {
        let mut c = CharFile::default();
        let g = |s: &str, k: &str| f.get_value(s, k);
        // ---- LoadUserInit (FileIO.bas:966)
        c.faccion.armada_real = cbyte_str(&g("FACCIONES", "EjercitoReal"))?;
        c.faccion.fuerzas_caos = cbyte_str(&g("FACCIONES", "EjercitoCaos"))?;
        c.faccion.milicia = cbyte_str(&g("FACCIONES", "EjercitoMili"))?;
        c.faccion.ciudadano = cbyte_str(&g("FACCIONES", "Ciudadano"))?;
        c.faccion.republicano = cbyte_str(&g("FACCIONES", "Republicano"))?;
        c.faccion.renegado = cbyte_str(&g("FACCIONES", "Renegado"))?;
        c.faccion.ciudadanos_matados = long_to_int(clng_str(&g("FACCIONES", "CiudMatados"))?)?;
        c.faccion.renegados_matados = long_to_int(clng_str(&g("FACCIONES", "ReneMatados"))?)?;
        c.faccion.republicanos_matados = long_to_int(clng_str(&g("FACCIONES", "RepuMatados"))?)?;
        c.faccion.rango = cbyte_str(&g("FACCIONES", "RANGO"))?;
        // R-011: `LoadUserInit` no lee estas tres (el que carga decide si las usa, D-465).
        let soldados = |k: &str| g("FACCIONES", k).trim().parse::<i16>().unwrap_or(0).max(0);
        c.faccion.caos_matados = soldados("CaosMatados");
        c.faccion.armada_matados = soldados("ArmiMatados");
        c.faccion.milicianos_matados = soldados("MiliMatados");
        c.carrera = CarreraFaccion::leer(f);
        c.mercado = g("MERCADO", "Hechas").trim().to_string();

        c.muerto = cbyte_str(&g("FLAGS", "Muerto"))?;
        c.escondido = cbyte_str(&g("FLAGS", "Escondido"))?;
        c.hambre = cbyte_str(&g("FLAGS", "Hambre"))?;
        c.sed = cbyte_str(&g("FLAGS", "Sed"))?;
        c.desnudo = cbyte_str(&g("FLAGS", "Desnudo"))?;
        c.navegando = cbyte_str(&g("FLAGS", "Navegando"))?;
        c.montando = cbyte_str(&g("FLAGS", "Montando"))?;
        c.envenenado = cbyte_str(&g("FLAGS", "Envenenado"))?;
        c.paralizado = cbyte_str(&g("FLAGS", "Paralizado"))?;

        c.pena = clng_str(&g("COUNTERS", "Pena"))?;
        c.email = f.get_value_opt("CONTACTO", "Email");
        // Asignación implícita String → Long (enum): CLng estricto.
        c.genero = clng_str(&g("INIT", "Genero"))?;
        c.clase = clng_str(&g("INIT", "Clase"))?;
        c.raza = clng_str(&g("INIT", "Raza"))?;
        c.hogar = clng_str(&g("INIT", "Hogar"))?;
        c.heading = cint_str(&g("INIT", "Heading"))? as i32;
        c.head = cint_str(&g("INIT", "Head"))?;
        c.body = cint_str(&g("INIT", "Body"))?;
        c.arma = cint_str(&g("INIT", "Arma"))?;
        c.escudo = cint_str(&g("INIT", "Escudo"))?;
        c.casco = cint_str(&g("INIT", "Casco"))?;
        c.desc = f.get_value_opt("INIT", "Desc");
        let pos = g("INIT", "Position");
        c.pos = WorldPos {
            map: cint_str(&read_field(1, &pos, 45))?,
            x: cint_str(&read_field(2, &pos, 45))?,
            y: cint_str(&read_field(3, &pos, 45))?,
        };
        c.nro_items = cint_str(&g("Inventory", "CantidadItems"))?;
        c.banco_nro_items = cint_str(&g("BancoInventory", "CantidadItems"))?;
        for i in 0..MAX_BANCOINVENTORY_SLOTS as usize {
            let ln = g("BancoInventory", &format!("Obj{}", i + 1));
            c.banco_objs[i].obj_index = cint_str(&read_field(1, &ln, 45))?;
            c.banco_objs[i].amount = cint_str(&read_field(2, &ln, 45))?;
        }
        for i in 0..MAX_INVENTORY_SLOTS as usize {
            let ln = g("Inventory", &format!("Obj{}", i + 1));
            c.objs[i].obj_index = cint_str(&read_field(1, &ln, 45))?;
            c.objs[i].amount = cint_str(&read_field(2, &ln, 45))?;
            c.objs[i].equipped = cbyte_str(&read_field(3, &ln, 45))?;
        }
        // Los `*EqpObjIndex = Invent.Object(slot).ObjIndex` dan error 9 si slot > 25.
        let chk = |s: u8| -> VbResult<u8> {
            if s as usize > MAX_INVENTORY_SLOTS as usize {
                Err(VbError::SubscriptOutOfRange)
            } else {
                Ok(s)
            }
        };
        c.weapon_eqp_slot = chk(cbyte_str(&g("Inventory", "WeaponEqpSlot"))?)?;
        c.armour_eqp_slot = chk(cbyte_str(&g("Inventory", "ArmourEqpSlot"))?)?;
        c.escudo_eqp_slot = chk(cbyte_str(&g("Inventory", "EscudoEqpSlot"))?)?;
        c.casco_eqp_slot = chk(cbyte_str(&g("Inventory", "CascoEqpSlot"))?)?;
        c.barco_slot = chk(cbyte_str(&g("Inventory", "BarcoSlot"))?)?;
        c.municion_eqp_slot = chk(cbyte_str(&g("Inventory", "MunicionSlot"))?)?;
        c.montura_slot = chk(int_to_byte(cint_str(&g("Inventory", "MonturaSlot"))?)?)?;
        c.anillo_eqp_slot = chk(cbyte_str(&g("Inventory", "AnilloSlot"))?)?;
        c.cargar_inventario_nuevo(f);
        c.nro_mascotas = cint_str(&g("MASCOTAS", "NroMascotas"))?;
        for i in 0..MAXMASCOTAS as usize {
            c.mascotas_type[i] = vi(&g("MASCOTAS", &format!("MAS{}", i + 1)))?;
        }
        let ln = g("Guild", "GUILDINDEX");
        c.guild_index = if is_numeric(&ln) { cint_str(&ln)? } else { 0 };

        // ---- LoadUserStats (FileIO.bas:909)
        for i in 0..NUMATRIBUTOS as usize {
            c.atributos[i] = int_to_byte(cint_str(&g("ATRIBUTOS", &format!("AT{}", i + 1)))?)?;
        }
        for i in 0..NUMSKILLS as usize {
            c.skills[i] = int_to_byte(cint_str(&g("SKILLS", &format!("SK{}", i + 1)))?)?;
        }
        for i in 0..MAXUSERHECHIZOS as usize {
            c.hechizos[i] = cint_str(&g("Hechizos", &format!("H{}", i + 1)))?;
        }
        c.gld = clng_str(&g("STATS", "GLD"))?;
        c.banco = clng_str(&g("STATS", "BANCO"))?;
        c.max_hp = cint_str(&g("STATS", "MaxHP"))?;
        c.min_hp = cint_str(&g("STATS", "MinHP"))?;
        c.min_sta = cint_str(&g("STATS", "MinSTA"))?;
        c.max_sta = cint_str(&g("STATS", "MaxSTA"))?;
        c.max_man = cint_str(&g("STATS", "MaxMAN"))?;
        c.min_man = cint_str(&g("STATS", "MinMAN"))?;
        c.max_hit = cint_str(&g("STATS", "MaxHIT"))?;
        c.min_hit = cint_str(&g("STATS", "MinHIT"))?;
        c.max_agu = cbyte_str(&g("STATS", "MaxAGU"))? as i16;
        c.min_agu = cbyte_str(&g("STATS", "MinAGU"))? as i16;
        c.max_ham = cbyte_str(&g("STATS", "MaxHAM"))? as i16;
        c.min_ham = cbyte_str(&g("STATS", "MinHAM"))? as i16;
        c.skill_pts = cint_str(&g("STATS", "SkillPtsLibres"))?;
        c.exp = cdbl_str(&g("STATS", "EXP"))?;
        c.elu = clng_str(&g("STATS", "ELU"))?;
        c.elv = cbyte_str(&g("STATS", "ELV"))?;
        c.usuarios_matados = clng_str(&g("MUERTES", "UserMuertes"))?;
        c.npcs_muertos = cint_str(&g("MUERTES", "NpcsMuertes"))?;
        c.pertenece = cbyte_str(&g("CONSEJO", "PERTENECE"))?;
        c.pertenece_caos = cbyte_str(&g("CONSEJO", "PERTENECECAOS"))?;
        Ok(c)
    }

    /// D-439: casilla `slot` (1..=43) del inventario guardado.
    pub fn obj(&self, slot: u8) -> InvSlot {
        match slot {
            1..=MAX_INVENTORY_SLOTS => self.objs[slot as usize - 1],
            s if s <= INVENTARIO_SLOTS_TOTAL => self.objs_nuevos[(s - MAX_INVENTORY_SLOTS - 1) as usize],
            _ => InvSlot::default(),
        }
    }

    /// D-439: versión mutable de [`obj`](Self::obj) (`None` fuera de 1..=43).
    pub fn obj_mut(&mut self, slot: u8) -> Option<&mut InvSlot> {
        match slot {
            1..=MAX_INVENTORY_SLOTS => Some(&mut self.objs[slot as usize - 1]),
            s if s <= INVENTARIO_SLOTS_TOTAL && s > 0 => {
                Some(&mut self.objs_nuevos[(s - MAX_INVENTORY_SLOTS - 1) as usize])
            }
            _ => None,
        }
    }

    fn eqp_slots_mut(&mut self) -> [&mut u8; 8] {
        [
            &mut self.weapon_eqp_slot,
            &mut self.armour_eqp_slot,
            &mut self.escudo_eqp_slot,
            &mut self.casco_eqp_slot,
            &mut self.barco_slot,
            &mut self.municion_eqp_slot,
            &mut self.montura_slot,
            &mut self.anillo_eqp_slot,
        ]
    }

    /// D-439: lee `Obj26..Obj36` de `[Inventory]` y `[Equipo]` sin cortar la carga (un charfile
    /// del VB6 no las tiene: quedan vacías).
    fn cargar_inventario_nuevo(&mut self, f: &IniReader) {
        let objeto = |ln: &str| InvSlot {
            obj_index: vi(&read_field(1, ln, 45)).unwrap_or(0).max(0),
            amount: vi(&read_field(2, ln, 45)).unwrap_or(0).max(0),
            equipped: u8::from(vi(&read_field(3, ln, 45)).unwrap_or(0) == 1),
        };
        for s in MAX_INVENTORY_SLOTS + 1..=MAX_INVENTORY_SLOTS_NUEVO {
            if let Some(ln) = f.get_value_opt("Inventory", &format!("Obj{s}")) {
                if let Some(o) = self.obj_mut(s) {
                    *o = objeto(&ln);
                }
            }
        }
        for (s, k) in CLAVES_EQUIPO {
            if let Some(ln) = f.get_value_opt("Equipo", k) {
                if let Some(o) = self.obj_mut(s) {
                    *o = objeto(&ln);
                }
            }
        }
        for (i, k) in CLAVES_EQP_SLOT.iter().enumerate() {
            if let Some(v) = f.get_value_opt("Equipo", k) {
                let v = vi(&v).unwrap_or(0);
                if v > MAX_INVENTORY_SLOTS as i16 && v <= INVENTARIO_SLOTS_TOTAL as i16 {
                    *self.eqp_slots_mut()[i] = v as u8;
                }
            }
        }
        self.anillo_bonus = f.get_value_opt("Equipo", "AnilloBonus").map(|ln| {
            let n = |i| vi(&read_field(i, &ln, 45)).unwrap_or(0).clamp(0, 255) as u8;
            (n(1), n(2), n(3))
        });
        self.tecnica_caza = f.get_value_opt("Caza", "Tecnica").and_then(|v| vi(&v).ok()).unwrap_or(0).clamp(0, 255) as u8;
        for (i, o) in self.banco_nuevos.iter_mut().enumerate() {
            let ln = f.get_value_opt("BovedaExtra", &format!("Obj{}", MAX_BANCOINVENTORY_SLOTS as usize + 1 + i)).unwrap_or_default();
            let n = |c| vi(&read_field(c, &ln, 45)).unwrap_or(0);
            let (obj_index, amount) = (n(1), n(2));
            *o = if obj_index > 0 && amount > 0 { ObjSlot { obj_index, amount } } else { ObjSlot::default() };
        }
        for o in self.objs_nuevos.iter_mut() {
            if o.obj_index <= 0 || o.amount <= 0 {
                *o = InvSlot::default();
            }
        }
    }

    /// D-439: escribe (o borra si están vacías) las casillas 26..=43 y los `*EqpSlot` reales.
    fn guardar_inventario_nuevo(&self, f: &mut ProfileFile) {
        let txt = |o: InvSlot| {
            (o.obj_index > 0).then(|| format!("{}-{}-{}", o.obj_index, o.amount, o.equipped))
        };
        for s in MAX_INVENTORY_SLOTS + 1..=MAX_INVENTORY_SLOTS_NUEVO {
            f.set("Inventory", &format!("Obj{s}"), txt(self.obj(s)).as_deref());
        }
        for (s, k) in CLAVES_EQUIPO {
            f.set("Equipo", k, txt(self.obj(s)).as_deref());
        }
        let reales = [
            self.weapon_eqp_slot,
            self.armour_eqp_slot,
            self.escudo_eqp_slot,
            self.casco_eqp_slot,
            self.barco_slot,
            self.municion_eqp_slot,
            self.montura_slot,
            self.anillo_eqp_slot,
        ];
        for (k, v) in CLAVES_EQP_SLOT.iter().zip(reales) {
            let v = (v > MAX_INVENTORY_SLOTS).then(|| v.to_string());
            f.set("Equipo", k, v.as_deref());
        }
        let bonus = self.anillo_bonus.filter(|b| b.0 > 0).map(|(e, q, n)| format!("{e}-{q}-{n}"));
        f.set("Equipo", "AnilloBonus", bonus.as_deref());
        for (i, o) in self.banco_nuevos.iter().enumerate() {
            let v = (o.obj_index > 0).then(|| format!("{}-{}", o.obj_index, o.amount));
            f.set("BovedaExtra", &format!("Obj{}", MAX_BANCOINVENTORY_SLOTS as usize + 1 + i), v.as_deref());
        }
        let tecnica = (self.tecnica_caza > 0).then(|| self.tecnica_caza.to_string());
        f.set("Caza", "Tecnica", tecnica.as_deref());
    }

    /// `SaveUser` sobre un archivo en memoria. `exists` = `FileExist(UserFile)`.
    pub fn save_to(&self, f: &mut ProfileFile, exists: bool, x: &SaveExtra) -> SaveOutcome {
        let mut out = SaveOutcome::default();
        if self.clase == 0 || self.elv == 0 {
            out.skipped_null = true;
            return out;
        }
        if let Err(e) = self.save_inner(f, exists, x, &mut out) {
            out.error = Some(e);
        }
        out
    }

    fn save_inner(
        &self,
        f: &mut ProfileFile,
        exists: bool,
        x: &SaveExtra,
        out: &mut SaveOutcome,
    ) -> VbResult<()> {
        if exists && self.muerto == 1 {
            // Char.Head = GetVar(UserFile, "INIT", "Head") (String → Integer).
            out.char_head = Some(cint_str(&f.get("INIT", "Head"))?);
        }
        let mut w = |s: &str, k: &str, v: String| f.set(s, k, Some(&v));
        w("FLAGS", "Muerto", self.muerto.to_string());
        w("FLAGS", "Escondido", self.escondido.to_string());
        w("FLAGS", "Hambre", self.hambre.to_string());
        w("FLAGS", "Sed", self.sed.to_string());
        w("FLAGS", "Desnudo", self.desnudo.to_string());
        w("FLAGS", "Ban", self.ban.to_string());
        w("FLAGS", "Navegando", self.navegando.to_string());
        w("FLAGS", "Montando", self.montando.to_string());
        w("FLAGS", "Envenenado", self.envenenado.to_string());
        w("FLAGS", "Paralizado", self.paralizado.to_string());
        w(
            "CONSEJO",
            "PERTENECE",
            if self.pertenece != 0 { "1" } else { "0" }.into(),
        );
        w(
            "CONSEJO",
            "PERTENECECAOS",
            if self.pertenece_caos != 0 { "1" } else { "0" }.into(),
        );
        w("COUNTERS", "Pena", self.pena.to_string());
        let fc = &self.faccion;
        w("FACCIONES", "EjercitoReal", fc.armada_real.to_string());
        w("FACCIONES", "EjercitoCaos", fc.fuerzas_caos.to_string());
        w("FACCIONES", "EjercitoMili", fc.milicia.to_string());
        w("FACCIONES", "Republicano", fc.republicano.to_string());
        w("FACCIONES", "Ciudadano", fc.ciudadano.to_string());
        w("FACCIONES", "Republicano", fc.republicano.to_string());
        w("FACCIONES", "Rango", fc.rango.to_string());
        w("FACCIONES", "Renegado", fc.renegado.to_string());
        w(
            "FACCIONES",
            "CiudMatados",
            fc.ciudadanos_matados.to_string(),
        );
        w("FACCIONES", "ReneMatados", fc.renegados_matados.to_string());
        w(
            "FACCIONES",
            "RepuMatados",
            fc.republicanos_matados.to_string(),
        );
        w("FACCIONES", "CaosMatados", fc.caos_matados.to_string());
        w("FACCIONES", "ArmiMatados", fc.armada_matados.to_string());
        w(
            "FACCIONES",
            "MiliMatados",
            fc.milicianos_matados.to_string(),
        );
        let at = if x.tomo_pocion {
            &x.atributos_backup
        } else {
            &self.atributos
        };
        for (i, a) in at.iter().enumerate() {
            w("ATRIBUTOS", &format!("AT{}", i + 1), a.to_string());
        }
        for (i, s) in self.skills.iter().enumerate() {
            w("SKILLS", &format!("SK{}", i + 1), s.to_string());
        }
        f.set("CONTACTO", "Email", self.email.as_deref());
        let mut w = |s: &str, k: &str, v: String| f.set(s, k, Some(&v));
        w("INIT", "Genero", self.genero.to_string());
        w("INIT", "Raza", self.raza.to_string());
        w("INIT", "Hogar", self.hogar.to_string());
        w("INIT", "Clase", self.clase.to_string());
        f.set("INIT", "Desc", self.desc.as_deref());
        let mut w = |s: &str, k: &str, v: String| f.set(s, k, Some(&v));
        w("INIT", "Heading", self.heading.to_string());
        w("INIT", "Head", self.head.to_string());
        if self.muerto == 0 {
            w("INIT", "Body", self.body.to_string());
        }
        w("INIT", "Arma", self.arma.to_string());
        w("INIT", "Escudo", self.escudo.to_string());
        w("INIT", "Casco", self.casco.to_string());

        let stamp = format!("{} - {}:{}", x.ip, x.now.date_str(), x.now.time_str());
        let last1 = f.get("INIT", "LastIP1");
        if last1.is_empty() {
            f.set("INIT", "LastIP1", Some(&stamp));
        } else {
            // Left$(LastIP1, InStr(1, LastIP1, " ") - 1): sin espacio ⇒ Left(-1) ⇒ error 5.
            let p = instr(1, &last1, " ")?;
            let prev_ip = left(&last1, p - 1)?;
            if x.ip != prev_ip {
                for i in (2..=5).rev() {
                    let v = f.get("INIT", &format!("LastIP{}", i - 1));
                    // WriteVar con "" escribe la clave vacía (no es vbNullString).
                    f.set("INIT", &format!("LastIP{i}"), Some(&v));
                }
            }
            f.set("INIT", "LastIP1", Some(&stamp));
        }
        let mut w = |s: &str, k: &str, v: String| f.set(s, k, Some(&v));
        w(
            "INIT",
            "Position",
            format!("{}-{}-{}", self.pos.map, self.pos.x, self.pos.y),
        );
        w("STATS", "GLD", self.gld.to_string());
        w("STATS", "BANCO", self.banco.to_string());
        w("STATS", "MaxHP", self.max_hp.to_string());
        w("STATS", "MinHP", self.min_hp.to_string());
        w("STATS", "MaxSTA", self.max_sta.to_string());
        w("STATS", "MinSTA", self.min_sta.to_string());
        w("STATS", "MaxMAN", self.max_man.to_string());
        w("STATS", "MinMAN", self.min_man.to_string());
        w("STATS", "MaxHIT", self.max_hit.to_string());
        w("STATS", "MinHIT", self.min_hit.to_string());
        w("STATS", "MaxAGU", self.max_agu.to_string());
        w("STATS", "MinAGU", self.min_agu.to_string());
        w("STATS", "MaxHAM", self.max_ham.to_string());
        w("STATS", "MinHAM", self.min_ham.to_string());
        w("STATS", "SkillPtsLibres", self.skill_pts.to_string());
        w("STATS", "EXP", cstr_f64(self.exp));
        w("STATS", "ELV", self.elv.to_string());
        w("STATS", "ELU", self.elu.to_string());
        w("MUERTES", "UserMuertes", self.usuarios_matados.to_string());
        w("MUERTES", "NpcsMuertes", self.npcs_muertos.to_string());
        w(
            "BancoInventory",
            "CantidadItems",
            self.banco_nro_items.to_string(),
        );
        for (i, o) in self.banco_objs.iter().enumerate() {
            w(
                "BancoInventory",
                &format!("Obj{}", i + 1),
                format!("{}-{}", o.obj_index, o.amount),
            );
        }
        w("Inventory", "CantidadItems", self.nro_items.to_string());
        for (i, o) in self.objs.iter().enumerate() {
            w(
                "Inventory",
                &format!("Obj{}", i + 1),
                format!("{}-{}-{}", o.obj_index, o.amount, o.equipped),
            );
        }
        w(
            "Inventory",
            "WeaponEqpSlot",
            vb6_slot(self.weapon_eqp_slot).to_string(),
        );
        w(
            "Inventory",
            "ArmourEqpSlot",
            vb6_slot(self.armour_eqp_slot).to_string(),
        );
        w("Inventory", "CascoEqpSlot", vb6_slot(self.casco_eqp_slot).to_string());
        w(
            "Inventory",
            "EscudoEqpSlot",
            vb6_slot(self.escudo_eqp_slot).to_string(),
        );
        w("Inventory", "MonturaSlot", vb6_slot(self.montura_slot).to_string());
        w("Inventory", "BarcoSlot", vb6_slot(self.barco_slot).to_string());
        w(
            "Inventory",
            "MunicionSlot",
            vb6_slot(self.municion_eqp_slot).to_string(),
        );
        w("Inventory", "AnilloSlot", vb6_slot(self.anillo_eqp_slot).to_string());
        self.guardar_inventario_nuevo(f);
        self.carrera.guardar(f);
        f.set("MERCADO", "Hechas", (!self.mercado.is_empty()).then_some(self.mercado.as_str()));
        let mut w = |s: &str, k: &str, v: String| f.set(s, k, Some(&v));
        for (i, h) in self.hechizos.iter().enumerate() {
            w("HECHIZOS", &format!("H{}", i + 1), h.to_string());
        }
        // NroMascotas As Long local.
        let mut nro = self.nro_mascotas as i32;
        for i in 0..MAXMASCOTAS as usize {
            let cad = if x.mascota_invocada[i] {
                nro -= 1;
                "0".to_string()
            } else {
                self.mascotas_type[i].to_string()
            };
            w("MASCOTAS", &format!("MAS{}", i + 1), cad);
        }
        w("MASCOTAS", "NroMascotas", nro.to_string());
        if self.muerto == 1 {
            out.char_head = Some(I_CABEZA_MUERTO);
        }
        Ok(())
    }

    /// `SaveUser(UserIndex, path)`: lee el archivo si existe, aplica y graba (incluso si hubo
    /// error a mitad, como el VB6 que escribía clave por clave).
    pub fn save_to_path(&self, path: &Path, x: &SaveExtra) -> std::io::Result<SaveOutcome> {
        let exists = path.exists();
        let mut f = ProfileFile::load(path);
        let out = self.save_to(&mut f, exists, x);
        if !out.skipped_null {
            f.save(path)?;
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paths::DataPaths;

    fn data() -> DataPaths {
        DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        )
    }

    fn tmpdir(tag: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("ao-data-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn eter_valores_puntuales() {
        let c = CharFile::load(&data().data("Charfile/ETER.chr")).unwrap();
        assert_eq!((c.genero, c.raza, c.hogar, c.clase), (1, 4, 1, 8));
        assert_eq!((c.heading, c.head, c.body), (3, 27, 135));
        assert_eq!((c.arma, c.escudo, c.casco), (24, 13, 40));
        assert_eq!(
            c.pos,
            WorldPos {
                map: 1,
                x: 46,
                y: 82
            }
        );
        assert_eq!(c.gld, 6136800);
        assert_eq!((c.max_hp, c.max_man, c.elv), (5000, 25000, 60));
        assert_eq!(c.skill_pts, 135);
        assert_eq!(c.envenenado, 1);
        assert_eq!(c.atributos, [16, 15, 19, 6, 20]);
        assert_eq!(c.skills, [100; 27]);
        assert_eq!(c.banco_nro_items, 7);
        assert_eq!(
            c.banco_objs[2],
            ObjSlot {
                obj_index: 408,
                amount: 50
            }
        );
        assert_eq!(
            c.objs[1],
            InvSlot {
                obj_index: 1147,
                amount: 1,
                equipped: 1
            }
        );
        assert_eq!(
            c.objs[22],
            InvSlot {
                obj_index: 1081,
                amount: 635,
                equipped: 0
            }
        );
        assert_eq!(
            (
                c.weapon_eqp_slot,
                c.armour_eqp_slot,
                c.casco_eqp_slot,
                c.escudo_eqp_slot
            ),
            (2, 4, 11, 14)
        );
        assert_eq!(
            (c.montura_slot, c.barco_slot, c.anillo_eqp_slot),
            (17, 18, 8)
        );
        assert_eq!(&c.hechizos[..3], &[2, 10, 13]);
        assert_eq!(c.guild_index, 0);
        assert_eq!(c.npcs_muertos, 54);
    }

    /// Carga los charfiles reales, los guarda en una copia y vuelve a cargar: los datos deben
    /// ser idénticos y el archivo no debe perder claves ajenas a `SaveUser`.
    #[test]
    fn ida_y_vuelta_charfiles_reales() {
        let p = data();
        let dir = tmpdir("chr");
        let mut ok = 0;
        let mut failed = Vec::new();
        for e in std::fs::read_dir(p.data("Charfile")).unwrap().flatten() {
            let path = e.path();
            let name = e.file_name().to_string_lossy().to_string();
            match CharFile::load(&path) {
                Ok(c) => {
                    let dst = dir.join(&name);
                    std::fs::copy(&path, &dst).unwrap();
                    let x = SaveExtra {
                        ip: "127.0.0.1".into(),
                        now: VbDateTime::from_unix(1_700_000_000, 0),
                        ..Default::default()
                    };
                    let out = c.save_to_path(&dst, &x).unwrap();
                    assert_eq!(out.error, None, "{name}");
                    let c2 = CharFile::load(&dst).unwrap();
                    // Body no se escribe si está muerto: misma comparación igual.
                    assert_eq!(c, c2, "{name}");
                    // Claves que SaveUser no toca se conservan.
                    let before = ProfileFile::load(&path);
                    let after = ProfileFile::load(&dst);
                    assert_eq!(before.get("INIT", "Logged"), after.get("INIT", "Logged"));
                    assert_eq!(
                        before.get("RESEARCH", "TrainningTime"),
                        after.get("RESEARCH", "TrainningTime")
                    );
                    assert_eq!(
                        before.get_opt("INIT", "Desc"),
                        after.get_opt("INIT", "Desc")
                    );
                    ok += 1;
                }
                Err(e) => failed.push((name, e)),
            }
        }
        // kezetorz.chr está incompleto (sólo Head/Body): falla la carga como en el VB6.
        assert_eq!(failed.len(), 1, "{failed:?}");
        assert_eq!(failed[0].0, "kezetorz.chr");
        assert_eq!(failed[0].1, VbError::TypeMismatch);
        assert_eq!(ok, 18);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn guardado_nuevo_y_lastip() {
        let dir = tmpdir("new");
        let path = dir.join("NUEVO.chr");
        let mut c = CharFile {
            clase: 2,
            elv: 1,
            genero: 1,
            raza: 1,
            hogar: 1,
            exp: 1234.5,
            ..Default::default()
        };
        c.pos = WorldPos {
            map: 1,
            x: 50,
            y: 50,
        };
        let mut x = SaveExtra {
            ip: "1.2.3.4".into(),
            now: VbDateTime::from_unix(0, 0),
            ..Default::default()
        };
        assert_eq!(c.save_to_path(&path, &x).unwrap().error, None);
        let f = ProfileFile::load(&path);
        assert_eq!(f.get("INIT", "LastIP1"), "1.2.3.4 - 01/01/1970:00:00:00");
        assert_eq!(f.get("STATS", "EXP"), "1234,5");
        let txt = std::fs::read_to_string(&path).unwrap();
        assert!(txt.starts_with("[FLAGS]\r\nMuerto=0\r\n"));
        // Misma IP: sólo se actualiza LastIP1.
        x.now = VbDateTime::from_unix(60, 0);
        c.save_to_path(&path, &x).unwrap();
        let f = ProfileFile::load(&path);
        assert_eq!(f.get("INIT", "LastIP2"), "");
        // IP distinta: rota.
        x.ip = "5.6.7.8".into();
        c.save_to_path(&path, &x).unwrap();
        let f = ProfileFile::load(&path);
        assert_eq!(f.get("INIT", "LastIP2"), "1.2.3.4 - 01/01/1970:00:01:00");
        assert_eq!(f.get_opt("INIT", "LastIP3").as_deref(), Some(""));
        // Usuario nulo: no se guarda.
        let nulo = CharFile::default();
        assert!(
            nulo.save_to_path(&dir.join("NULO.chr"), &x)
                .unwrap()
                .skipped_null
        );
        assert!(!dir.join("NULO.chr").exists());
        // Mascota invocada.
        c.nro_mascotas = 2;
        c.mascotas_type = [10, 20, 0];
        x.mascota_invocada = [false, true, false];
        c.save_to_path(&path, &x).unwrap();
        let f = ProfileFile::load(&path);
        assert_eq!(f.get("MASCOTAS", "MAS1"), "10");
        assert_eq!(f.get("MASCOTAS", "MAS2"), "0");
        assert_eq!(f.get("MASCOTAS", "NroMascotas"), "1");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
