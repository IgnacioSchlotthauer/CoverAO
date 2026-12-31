//! `Dat/obj.dat`: port de `LoadOBJData` (FileIO.bas:664-908), leído con `clsIniReader`.
//!
//! Cada campo es `ObjData(i).Campo = Val(Leer.GetValue(...))`, o sea `Val` + redondeo bancario al
//! tipo del campo, con error 6 si no entra. Ante cualquier error el VB6 muestra un MsgBox y
//! **deja de cargar** (los objetos siguientes quedan en cero); [`load_objs`] devuelve el error y
//! los objetos cargados hasta ahí.

use vb6compat::strings::val;
use crate::consts::{clase_to_enum, obj_type::*, NUMCLASES};
use crate::conv::{vb, vi, vl};
use crate::paths::DataPaths;
use vb6compat::ini::IniReader;
use vb6compat::num::cint;
use vb6compat::strings::len;
use vb6compat::{VbError, VbResult};

/// `ObjData` (Declares.bas:758). Tipos según la declaración VB6.
/// `eMagicType` de V0.9 (`Declares.bas:862`), valores de `EfectoMagico=` (D-251). V0.9 sólo
/// implementa los marcados; los demás andan con `[compat] efectos_anillos` (D-505).
pub mod efecto_magico {
    /// Usado como `ResistenciaMagica` (sin uso en los datos).
    pub const RESISTENCIA_MAGICA: u8 = 1;
    /// Implementado: suma `CuantoAumento` a `QueAtributo` mientras está equipado.
    pub const MODIFICA_ATRIBUTO: u8 = 2;
    /// Implementado: suma `CuantoAumento` a `QueSkill` mientras está equipado.
    pub const MODIFICA_SKILL: u8 = 3;
    pub const ACELERA_VIDA: u8 = 4;
    pub const ACELERA_MANA: u8 = 5;
    /// Implementado: suma `CuantoAumento` al golpe contra NPC.
    pub const AUMENTA_GOLPE: u8 = 6;
    pub const DISMINUYE_GOLPE: u8 = 7;
    pub const NADA: u8 = 8;
    pub const MAGICAS_NO_ATACAN: u8 = 9;
    pub const INCINERA: u8 = 10;
    pub const PARALIZA: u8 = 11;
    pub const CARRO_MINERALES: u8 = 12;
    pub const CAMINA_OCULTO: u8 = 13;
    /// Implementado (en el arma): suma `CuantoAumento` al daño de los hechizos.
    pub const DANO_MAGICO: u8 = 14;
    pub const SACRIFICIO: u8 = 15;
    /// Implementado: no se dicen las palabras mágicas.
    pub const SILENCIO: u8 = 16;
    pub const NADIE_DETECTA: u8 = 17;
    pub const EXPERTO: u8 = 18;
    pub const ENVENENA: u8 = 19;
    // Los de acá abajo no existen en V0.9 (D-509).
    /// La invisibilidad de hechizo o poción no se termina por tiempo.
    pub const SOSTIENE_INVISIBILIDAD: u8 = 20;
    /// Suma `CuantoAumento` a la vida máxima mientras está equipado.
    pub const VIDA_MAXIMA: u8 = 21;
    /// Suma `CuantoAumento` al maná máximo (a quien tiene maná) mientras está equipado.
    pub const MANA_MAXIMO: u8 = 22;
    /// Resta `CuantoAumento` a cada golpe o flecha que se recibe.
    pub const DEFENSA: u8 = 23;
    /// Suma `CuantoAumento` a cada golpe o flecha, contra criaturas y usuarios.
    pub const GOLPE: u8 = 24;
    /// Suma `CuantoAumento` al daño de cada hechizo, contra criaturas y usuarios.
    pub const PODER_MAGICO: u8 = 25;
}

/// D-644: lo que tienen de más las armas del Cofre de Reliquias. `Potenciador=Velocidad,8` en obj.dat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Potenciador {
    /// Pega, tira o (los báculos) lanza hechizos más seguido.
    Velocidad,
    /// Lo que cura del daño que hace.
    RoboVida,
    /// Cuánto de la armadura del otro no cuenta.
    Perfora,
    /// Cuánto más daño a las criaturas.
    Cazadora,
    /// Cuánto menos maná cuestan los hechizos.
    AhorraMana,
    /// D-663: cuántos golpes de cada 100 dejan quieto al otro [`Potenciador::PARALIZA_MS`].
    Paraliza,
}

impl Potenciador {
    pub const PARALIZA_MS: i32 = 4000;

    pub const TODOS: [(&'static str, Potenciador); 6] = [
        ("Velocidad", Potenciador::Velocidad),
        ("RoboVida", Potenciador::RoboVida),
        ("Perfora", Potenciador::Perfora),
        ("Cazadora", Potenciador::Cazadora),
        ("AhorraMana", Potenciador::AhorraMana),
        ("Paraliza", Potenciador::Paraliza),
    ];

    /// `Velocidad,8`: cuál y cuánto, en %. Nunca más de 50.
    pub fn leer(t: &str) -> Option<(Potenciador, i32)> {
        let (cual, cuanto) = t.split_once(',')?;
        let p = Self::TODOS.iter().find(|p| p.0.eq_ignore_ascii_case(cual.trim()))?.1;
        let n = val(cuanto) as i32;
        (1..=50).contains(&n).then_some((p, n))
    }

    /// Lo que dice el objeto.
    pub fn texto(self, cuanto: i32, o: &ObjData) -> String {
        match self {
            Potenciador::Velocidad if o.efecto_magico == efecto_magico::DANO_MAGICO => format!("los hechizos salen un {cuanto} % más seguido"),
            Potenciador::Velocidad if o.proyectil == 1 => format!("dispara un {cuanto} % más seguido"),
            Potenciador::Velocidad => format!("pega un {cuanto} % más seguido"),
            Potenciador::RoboVida => format!("te cura el {cuanto} % del daño que hacés (no con los jefes)"),
            Potenciador::Perfora => format!("el {cuanto} % de la armadura del otro no cuenta"),
            Potenciador::Cazadora => format!("{cuanto} % más de daño a las criaturas (no a los jefes)"),
            Potenciador::AhorraMana => format!("los hechizos cuestan un {cuanto} % menos de maná"),
            Potenciador::Paraliza => format!("{cuanto} de cada 100 golpes paralizan {} segundos (no a los jefes)", Self::PARALIZA_MS / 1000),
        }
    }
}

/// Lo que trae un cofre (D-641): entre `minimo` y `maximo` pociones, repartidas según si la clase usa maná.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cofre {
    pub minimo: i16,
    pub maximo: i16,
    /// `ConMana=37-67,38-33`: (objeto, de cada 100) para quien tiene maná.
    pub con_mana: Vec<(i16, i32)>,
    pub sin_mana: Vec<(i16, i32)>,
}

impl Cofre {
    fn leer(g: &dyn Fn(&str) -> String) -> Option<Cofre> {
        let partes = |clave: &str| -> Vec<(i16, i32)> {
            g(clave)
                .split(',')
                .filter_map(|p| p.split_once('-').map(|(o, c)| (val(o) as i16, val(c) as i32)))
                .filter(|&(o, c)| o > 0 && c > 0)
                .collect()
        };
        let c = Cofre {
            minimo: (val(&g("CofreMinimo")) as i16).max(1),
            maximo: val(&g("CofreMaximo")) as i16,
            con_mana: partes("ConMana"),
            sin_mana: partes("SinMana"),
        };
        (c.maximo >= c.minimo && !c.con_mana.is_empty() && !c.sin_mana.is_empty()).then_some(c)
    }

    /// Cuánto de cada poción cuando salen `total`: lo que sobra de redondear va a la primera.
    pub fn repartir(&self, total: i16, con_mana: bool) -> Vec<(i16, i16)> {
        let partes = if con_mana { &self.con_mana } else { &self.sin_mana };
        let suma: i32 = partes.iter().map(|p| p.1).sum();
        let mut out: Vec<(i16, i16)> =
            partes.iter().map(|&(o, c)| (o, (total as i32 * c / suma.max(1)) as i16)).collect();
        let falta = total - out.iter().map(|p| p.1).sum::<i16>();
        if let Some(p) = out.first_mut() {
            p.1 += falta;
        }
        out.retain(|p| p.1 > 0);
        out
    }
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct ObjData {
    pub name: String,
    /// `OBJType As eOBJType` (Long).
    pub obj_type: i32,
    pub grh_index: i16,
    pub grh_secundario: i16,
    pub apunala: u8,
    pub hechizo_index: i16,
    pub foro_id: String,
    pub min_hp: i16,
    pub max_hp: i16,
    pub sub_tipo: u8,
    pub mineral_index: i16,
    pub proyectil: i16,
    /// `DosManos` (no lo lee el VB6 de este repo; sí CoverAO V0.9, FileIO.bas:852 y 888): arma de
    /// dos manos o escudo que se puede llevar con una (D-464).
    pub dos_manos: u8,
    /// D-595: `Alcance=` (no está en el VB6): casillas a las que llega un arma de mano; 0 y 1, a la de adelante.
    pub alcance: u8,
    /// D-635: qué parte del golpe, en %, les llega a las criaturas pegadas a la golpeada.
    pub golpe_en_area: i16,
    /// D-649, flechas: vida por segundo que saca el fuego durante `duracion_efecto` milisegundos.
    pub quema: i16,
    /// D-649, flechas: cuántas de cada 100 que aciertan hacen su efecto; 0, todas.
    pub prob_efecto: u8,
    pub municion: i16,
    pub crucial: u8,
    pub newbie: i16,
    pub desde_map: i32,
    pub hasta_map: i32,
    pub hasta_y: u8,
    pub hasta_x: u8,
    pub tipo_pocion: u8,
    pub max_modificador: i16,
    pub min_modificador: i16,
    pub duracion_efecto: i32,
    pub min_skill: i16,
    pub lingote_index: i16,
    pub min_hit: i16,
    pub max_hit: i16,
    pub min_ham: i16,
    pub min_sed: i16,
    pub def: i16,
    pub min_def: i16,
    pub max_def: i16,
    pub ropaje: i16,
    pub weapon_anim: i16,
    pub shield_anim: i16,
    pub casco_anim: i16,
    pub valor: i32,
    pub cerrada: i16,
    pub llave: u8,
    pub clave: i32,
    pub index_abierta: i16,
    pub index_cerrada: i16,
    pub index_cerrada_llave: i16,
    pub raza_tipo: u8,
    pub raza_enana: u8,
    pub min_elv: u8,
    /// D-523 `NivelMaximo`: último nivel que lo puede usar (0 = cualquiera). El VB6 no la lee.
    pub nivel_maximo: u8,
    /// D-523 `EsperaMs`: milisegundos entre un uso y otro (pociones). El VB6 no la lee.
    pub espera_ms: i32,
    /// D-641: lo que trae un cofre que se abre con doble clic. El VB6 no lo lee.
    pub cofre: Option<Cofre>,
    /// D-644: el cofre trae una de estas armas (`Reliquias=2091,2092`), según quién lo abre. El VB6 no lo lee.
    pub reliquias: Vec<i16>,
    /// D-644: `Potenciador=`. El VB6 no lo lee.
    pub potenciador: Option<(Potenciador, i32)>,
    /// D-663: no se cae al morir ni se roba (`QuedaAlMorir=1`), pero se comercia, a diferencia de `NoSeCae`.
    pub queda_al_morir: bool,
    /// D-663: no se vende por plata en la web, ni suelto ni con el personaje (`SinMercado=1`).
    pub sin_mercado: bool,
    /// D-658 `OtraRaza=1342,1343`: una montura de una sola raza que ya tenía alguien de otra se le cambia, al usarla, por la
    /// primera (razas altas) o la segunda (bajas). El VB6 no la lee.
    pub otra_raza: Vec<i16>,
    /// D-523 `InmovilizaMs`: boleadoras, milisegundos que inmovilizan al acertar. El VB6 no la lee.
    pub inmoviliza_ms: i32,
    /// D-578 `InmovilizaNpcMs`: lo mismo, contra criaturas (0 = `InmovilizaMs`). El VB6 no la lee.
    pub inmoviliza_npc_ms: i32,
    pub cuanto_agrega: i16,
    pub mujer: u8,
    pub hombre: u8,
    pub envenena: u8,
    pub paraliza: u8,
    pub agarrable: u8,
    pub ling_h: i16,
    pub ling_o: i16,
    pub ling_p: i16,
    pub madera: i16,
    pub sk_herreria: i16,
    pub sk_carpinteria: i16,
    pub texto: String,
    /// `ClaseProhibida(1 To NUMCLASES) As eClass` (índice 0 = posición 1).
    pub clase_prohibida: [u8; NUMCLASES as usize],
    /// D-143: las clases prohibidas leídas como las entiende CoverAO V0.9 (sin cortar en el
    /// primer `CPn` que falta, con los nombres de clase de V0.9 `CAZARECOMPENSAS` = Gladiador y
    /// `DRAKKAR` = Mercenario, números sueltos como índice de clase, y `CP=Clase` sin número
    /// como "sólo esa clase"). Lo usa el juego con `[compat] clases_prohibidas_v09`.
    pub clase_prohibida_v09: [u8; NUMCLASES as usize],
    pub clase_tipo: u8,
    pub snd1: i16,
    pub snd2: i16,
    pub snd3: i16,
    pub real: i16,
    pub caos: i16,
    pub milicia: i16,
    pub staff_power: i16,
    pub no_se_cae: i16,
    /// D-268: `Jerarquia=` (1 o 2) de las armaduras de facción: qué rango hace falta para
    /// comprarlas con `[compat] armaduras_faccion_venta`. El VB6 no la lee.
    pub jerarquia: u8,
    /// D-465: `RangoFaccion=` de las armas, cascos y escudos de facción: el rango que los da y
    /// con el que se pueden comprar. El VB6 no la lee.
    pub rango_faccion: u8,
    pub anillo_power: i16,
    pub staff_damage_bonus: i16,
    pub defensa_magica_max: i16,
    pub defensa_magica_min: i16,
    /// D-146: `ResistenciaMagica` (los objetos "(RM +N)"). El VB6 no la lee; V0.9 la resta del
    /// daño de los hechizos (`[compat] resistencia_magica`).
    pub resistencia_magica: i16,
    /// D-251: `EfectoMagico` de V0.9 (`eMagicType`, ver [`efecto_magico`]). El VB6 no lo lee.
    pub efecto_magico: u8,
    /// D-251: `CuantoAumento`: cuánto suma el efecto mágico.
    pub cuanto_aumento: i16,
    /// D-251: `QueSkill`: la skill (1..27) de `EfectoMagico=3`.
    pub que_skill: u8,
    /// D-251: `QueAtributo`: el atributo (1 Fuerza .. 5 Constitución) de `EfectoMagico=2`.
    pub que_atributo: u8,
    /// D-512: `TecnicaCaza=n` (1 a 10): manual que enseña la técnica de caza `n` (ver
    /// `ao-game/src/caza.rs`). 0 = no es un manual. El VB6 no la lee.
    pub tecnica_caza: u8,
    pub dano_magico: i16,
    pub refuerzo: u8,
    pub log: u8,
    pub no_log: u8,
    /// D-161: `Herramienta=` (clave nueva de CoverAO): qué trabajo hace el objeto equipado
    /// (ver [`herramienta`]). 0 = no es herramienta (o se reconoce por su número, como el VB6).
    pub herramienta: u8,
    /// D-163: `SkPociones` (skill de Alquimia que pide) y `Raices` (raíces que gasta), como V0.9.
    pub sk_pociones: i16,
    pub raices: i16,
    /// D-164: `SkSastreria` y las pieles que gasta (`PielLobo`, `PielOsoPardo`,
    /// `PielOsoPolar`), como V0.9 (que lee las dos de oso cruzadas; acá se leen por su nombre).
    pub sk_sastreria: i16,
    pub piel_lobo: i16,
    pub piel_oso_pardo: i16,
    pub piel_oso_polar: i16,
    /// D-440: `MataFamilia=` (Dragon, Demonio, NoMuerto, Gigante; ver
    /// [`crate::consts::familia`]): armas y báculos "cazadores" que pegan más a esa familia de
    /// criaturas (`[compat] armas_contra_familias`). 0 = ninguna.
    pub mata_familia: u8,
    /// D-440: `MultiplicadorFamilia=`: en %, cuánto multiplica el golpe (o el daño de los
    /// hechizos, en un báculo) contra la familia de `MataFamilia`. 0 o vacío = 100.
    pub multiplicador_familia: i16,
    /// D-591: `Brillo=nivel,figura,RRGGBB`, el efecto de fondo del arma (nivel 0: ninguno). Lo pone
    /// `tools/brillo_armas.py` según lo que rinde.
    pub brillo: ao_protocol::brillo::Brillo,
    /// D-610: `AnimViejo`, la animación de `weapon_anim` para el `.exe` viejo. 0 = la misma.
    pub anim_viejo: i16,
}

/// Valores de `Herramienta=` en `obj.dat` (D-161). Un objeto nuevo con una de estas claves hace
/// ese trabajo equipado, sin depender de su número.
pub mod herramienta {
    /// Talar árboles (leña).
    pub const HACHA: u8 = 1;
    /// Minar yacimientos.
    pub const PIQUETE: u8 = 2;
    /// Pescar de a un pez.
    pub const CANA: u8 = 3;
    /// Pescar con red (varios peces, al lado del agua).
    pub const RED: u8 = 4;
    /// Herrería en el yunque (y fundir en la fragua).
    pub const MARTILLO: u8 = 5;
    /// Carpintería.
    pub const SERRUCHO: u8 = 6;
    /// Botánica: juntar raíces de los árboles.
    pub const TIJERAS: u8 = 7;
    /// Alquimia: preparar pociones con raíces.
    pub const OLLA: u8 = 8;
    /// Sastrería: coser ropa con pieles.
    pub const COSTURERO: u8 = 9;
    /// Nombre para mensajes y el editor.
    pub fn nombre(h: u8) -> &'static str {
        match h {
            HACHA => "hacha de leñador",
            PIQUETE => "piquete de minero",
            CANA => "caña de pescar",
            RED => "red de pesca",
            MARTILLO => "martillo de herrero",
            SERRUCHO => "serrucho",
            TIJERAS => "tijeras",
            OLLA => "olla",
            COSTURERO => "costurero",
            _ => "",
        }
    }
}

/// Resultado de `LoadOBJData`.
#[derive(Debug, Clone, Default)]
pub struct ObjDb {
    /// `ObjData(1 To NumObjDatas)`: índice 0 = objeto 1.
    pub objs: Vec<ObjData>,
    /// Error que cortó la carga (objeto N, error).
    pub error: Option<(i32, VbError)>,
    /// D-610: por número de arma en la mano, el que ve el `.exe` viejo (`AnimViejo`).
    pub armas_exe: std::collections::HashMap<i16, i16>,
}

/// Las armas de `Cliente/Init/armas.dat`. Con un número mayor, el `.exe` viejo corta la lectura del paquete.
pub const ARMAS_DEL_EXE: i16 = 32;

impl ObjDb {
    /// D-610: el arma `n` para el `.exe` viejo. La que no tiene equivalente no se ve (2 = `NingunArma`).
    pub fn arma_del_exe(&self, n: i16) -> i16 {
        if n <= ARMAS_DEL_EXE {
            return n;
        }
        self.armas_exe.get(&n).copied().unwrap_or(2)
    }
    /// `NumObjDatas`.
    pub fn num(&self) -> i16 {
        self.objs.len() as i16
    }
    /// `ObjData(i)` con chequeo de límites (error 9).
    pub fn get(&self, i: i32) -> VbResult<&ObjData> {
        if i < 1 {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.objs
            .get(i as usize - 1)
            .ok_or(VbError::SubscriptOutOfRange)
    }
}

/// `LoadOBJData`.
pub fn load_objs(paths: &DataPaths) -> std::io::Result<ObjDb> {
    let leer = IniReader::load(&paths.data("Dat/obj.dat"))?;
    Ok(load_objs_from(&leer))
}

/// `LoadOBJData` sobre un `clsIniReader` ya inicializado.
pub fn load_objs_from(leer: &IniReader) -> ObjDb {
    let mut db = ObjDb::default();
    let n = match vi(&leer.get_value("INIT", "NumObjs")) {
        Ok(n) => n,
        Err(e) => {
            db.error = Some((0, e));
            return db;
        }
    };
    // ReDim Preserve ObjData(1 To NumObjDatas): con n < 1 ⇒ error 9.
    if n < 1 {
        db.error = Some((0, VbError::SubscriptOutOfRange));
        return db;
    }
    db.objs = vec![ObjData::default(); n as usize];
    for i in 1..=n as i32 {
        let mut o = ObjData::default();
        let r = load_one(leer, i, &mut o);
        db.objs[i as usize - 1] = o;
        if let Err(e) = r {
            db.error = Some((i, e));
            break;
        }
    }
    db.armas_exe = db.objs.iter().filter(|o| o.anim_viejo > 0).map(|o| (o.weapon_anim, o.anim_viejo)).collect();
    db
}

/// Clase de un `CPn=` como lo entiende CoverAO V0.9 (D-143): los nombres de `LISTA_CLASES`,
/// los de V0.9 (`CAZARECOMPENSAS` = Gladiador, `DRAKKAR` = Mercenario, V0.9 Declares.bas:132 y
/// :141) y un número de clase suelto (`CP1=9`). 0 si no se reconoce.
pub fn clase_v09(s: &str) -> u8 {
    let c = clase_to_enum(s);
    if c > 0 {
        return c;
    }
    let u = vb6compat::strings::ucase(s.trim());
    match u.as_str() {
        "CAZARECOMPENSAS" => crate::consts::class::GLADIADOR,
        "DRAKKAR" => crate::consts::class::MERCENARIO,
        _ => match u.parse::<u8>() {
            Ok(n) if (1..=NUMCLASES).contains(&n) => n,
            _ => 0,
        },
    }
}

/// D-143: `ClaseProhibida` como en V0.9 (`ClasesProhibidas=` con números, convertido acá a
/// `CPn=` con nombres). Lee `CP1..CP30` sin cortar en el primero que falta (hay objetos con
/// huecos, p.ej. el 9 sin `CP9` o el 1347 sin `CP1`) y `CP=Clase` sin número significa "sólo
/// esa clase" (pergaminos de clase: en V0.9 prohíben todas las demás).
fn clases_prohibidas_v09(g: &dyn Fn(&str) -> String) -> [u8; NUMCLASES as usize] {
    let mut v: Vec<u8> = Vec::new();
    let unica = clase_v09(&g("CP"));
    if unica > 0 {
        v.extend((1..=NUMCLASES).filter(|&c| c != unica));
    }
    for i in 1..=30 {
        let c = clase_v09(&g(&format!("CP{i}")));
        if c > 0 && !v.contains(&c) {
            v.push(c);
        }
    }
    let mut out = [0u8; NUMCLASES as usize];
    for (o, c) in out.iter_mut().zip(v) {
        *o = c;
    }
    out
}

fn load_one(leer: &IniReader, object: i32, o: &mut ObjData) -> VbResult<()> {
    let sec = format!("OBJ{object}");
    let g = |k: &str| leer.get_value(&sec, k);
    o.name = g("Name");
    o.log = vb(&g("Log"))?;
    o.no_log = vb(&g("NoLog"))?;
    o.grh_index = vi(&g("GrhIndex"))?;
    o.obj_type = vl(&g("ObjType"))?;
    o.newbie = vi(&g("Newbie"))?;
    o.sub_tipo = vb(&g("SubTipo"))?;

    match o.obj_type {
        OT_ARMADURA => {
            if o.sub_tipo == 1 {
                o.casco_anim = vi(&g("Anim"))?;
            } else if o.sub_tipo == 2 {
                o.shield_anim = vi(&g("Anim"))?;
                o.dos_manos = vb(&g("DosManos"))?;
            }
            o.real = vi(&g("Real"))?;
            o.caos = vi(&g("Caos"))?;
            o.milicia = vi(&g("Milicia"))?;
            o.ling_h = vi(&g("LingH"))?;
            o.ling_p = vi(&g("LingP"))?;
            o.ling_o = vi(&g("LingO"))?;
            o.sk_herreria = vi(&g("SkHerreria"))?;
            o.anillo_power = vi(&leer.get_value(&format!("obj{object}"), "AnilloPower"))?;
        }
        OT_NUDILLOS => {
            o.ling_h = vi(&g("LingH"))?;
            o.ling_p = vi(&g("LingP"))?;
            o.ling_o = vi(&g("LingO"))?;
            o.sk_herreria = vi(&g("SkHerreria"))?;
            o.max_hit = vi(&g("MaxHIT"))?;
            o.min_hit = vi(&g("MinHIT"))?;
            o.weapon_anim = vi(&g("Anim"))?;
        }
        OT_WEAPON => {
            o.weapon_anim = vi(&g("Anim"))?;
            o.apunala = vb(&g("Apuñala"))?;
            o.envenena = vb(&g("Envenena"))?;
            o.max_hit = vi(&g("MaxHIT"))?;
            o.min_hit = vi(&g("MinHIT"))?;
            o.proyectil = vi(&g("Proyectil"))?;
            o.dos_manos = vb(&g("DosManos"))?;
            o.alcance = vb(&g("Alcance"))?;
            o.municion = vi(&g("Municiones"))?;
            o.staff_power = vi(&g("StaffPower"))?;
            o.staff_damage_bonus = vi(&g("StaffDamageBonus"))?;
            // Se pisa inmediatamente con CuantoAumento (FileIO.bas:753).
            o.staff_damage_bonus = vi(&g("CuantoAumento"))?;
            o.refuerzo = vb(&g("Refuerzo"))?;
            o.ling_h = vi(&g("LingH"))?;
            o.ling_p = vi(&g("LingP"))?;
            o.ling_o = vi(&g("LingO"))?;
            o.sk_herreria = vi(&g("SkHerreria"))?;
            o.real = vi(&g("Real"))?;
            o.caos = vi(&g("Caos"))?;
        }
        OT_INSTRUMENTOS => {
            o.snd1 = vi(&g("SND1"))?;
            o.snd2 = vi(&g("SND2"))?;
            o.snd3 = vi(&g("SND3"))?;
            o.real = vi(&g("Real"))?;
            o.caos = vi(&g("Caos"))?;
            o.milicia = vi(&g("Milicia"))?;
        }
        OT_MINERALES => {
            o.min_skill = vi(&g("MinSkill"))?;
        }
        OT_PUERTAS | OT_BOTELLA_VACIA | OT_BOTELLA_LLENA => {
            o.index_abierta = vi(&g("IndexAbierta"))?;
            o.index_cerrada = vi(&g("IndexCerrada"))?;
            o.index_cerrada_llave = vi(&g("IndexCerradaLlave"))?;
        }
        OT_POCIONES => {
            o.tipo_pocion = vb(&g("TipoPocion"))?;
            o.max_modificador = vi(&g("MaxModificador"))?;
            o.min_modificador = vi(&g("MinModificador"))?;
            o.duracion_efecto = vl(&g("DuracionEfecto"))?;
        }
        // D-252: V0.9 (`FileIO.bas` `Case otMonturas`) lee la skill de Equitación que pide la
        // montura; el VB6 de este repo no (el juego sólo la usa con `[compat] montar_navegar_v09`).
        OT_MONTURAS => {
            o.min_skill = vi(&g("MinSkill"))?;
        }
        OT_BARCOS => {
            o.min_skill = vi(&g("MinSkill"))?;
            o.max_hit = vi(&g("MaxHIT"))?;
            o.min_hit = vi(&g("MinHIT"))?;
        }
        OT_FLECHAS => {
            o.max_hit = vi(&g("MaxHIT"))?;
            o.min_hit = vi(&g("MinHIT"))?;
            o.envenena = vb(&g("Envenena"))?;
            o.paraliza = vb(&g("Paraliza"))?;
            // D-649. `DuracionEfecto` estaba en la Paralizante y el VB6 no lo lee en las flechas.
            o.quema = vi(&g("Quema")).unwrap_or(0).max(0);
            o.prob_efecto = vi(&g("ProbEfecto")).unwrap_or(0).clamp(0, 100) as u8;
            o.duracion_efecto = vl(&g("DuracionEfecto")).unwrap_or(0).max(0);
        }
        OT_ANILLO => {
            o.ling_h = vi(&g("LingH"))?;
            o.ling_p = vi(&g("LingP"))?;
            o.ling_o = vi(&g("LingO"))?;
            o.sk_herreria = vi(&g("SkHerreria"))?;
        }
        OT_PASAJES => {
            o.desde_map = vl(&g("Desde"))?;
            o.hasta_map = vl(&g("Map"))?;
            o.hasta_x = vb(&g("X"))?;
            o.hasta_y = vb(&g("Y"))?;
        }
        OT_CONTENEDORES => {
            o.cuanto_agrega = vi(&g("CuantoAgrega"))?;
        }
        _ => {}
    }

    o.ropaje = vi(&g("NumRopaje"))?;
    o.hechizo_index = vi(&g("HechizoIndex"))?;
    o.lingote_index = vi(&g("LingoteIndex"))?;
    o.mineral_index = vi(&g("MineralIndex"))?;
    o.max_hp = vi(&g("MaxHP"))?;
    o.min_hp = vi(&g("MinHP"))?;
    o.mujer = vb(&g("Mujer"))?;
    o.hombre = vb(&g("Hombre"))?;
    o.min_ham = vi(&g("MinHam"))?;
    o.min_sed = vi(&g("MinAgu"))?;
    o.min_def = vi(&g("MINDEF"))?;
    o.max_def = vi(&g("MAXDEF"))?;
    // (Integer + Integer) puede desbordar (error 6); luego `/` es Double ⇒ CInt bancario.
    let suma = o.min_def.checked_add(o.max_def).ok_or(VbError::Overflow)?;
    o.def = cint(suma as f64 / 2.0)?;
    o.raza_tipo = vb(&g("RazaTipo"))?;
    o.raza_enana = vb(&g("RazaEnana"))?;
    o.min_elv = vb(&g("MinELV"))?;
    o.nivel_maximo = vb(&g("NivelMaximo")).unwrap_or(0);
    o.espera_ms = vl(&g("EsperaMs")).unwrap_or(0);
    o.inmoviliza_ms = vl(&g("InmovilizaMs")).unwrap_or(0);
    if o.obj_type == OT_COFRES {
        o.cofre = Cofre::leer(&g);
    }
    o.inmoviliza_npc_ms = vl(&g("InmovilizaNpcMs")).unwrap_or(0);
    o.no_se_cae = vi(&g("NoSeCae"))?;
    o.jerarquia = vb(&g("Jerarquia")).unwrap_or(0);
    o.rango_faccion = vb(&g("RangoFaccion")).unwrap_or(0);
    if o.rango_faccion > 0 {
        // `LoadOBJData` lee `Milicia` sólo en las armaduras (FileIO.bas:737 y 780), no en las armas.
        o.milicia = vi(&g("Milicia"))?;
    }
    o.valor = vl(&g("Valor"))?;
    o.crucial = vb(&g("Crucial"))?;
    o.cerrada = vi(&g("abierta"))?;
    if o.cerrada == 1 {
        o.llave = vb(&g("Llave"))?;
        o.clave = vl(&g("Clave"))?;
    }
    o.clave = vl(&g("Clave"))?;
    o.texto = g("Texto");
    o.grh_secundario = vi(&g("VGrande"))?;
    o.agarrable = vb(&g("Agarrable"))?;
    o.foro_id = g("ID");

    let mut i = 1;
    let mut n = 1usize;
    let mut s = g(&format!("CP{i}"));
    while len(&s) > 0 {
        let c = clase_to_enum(&s);
        if c > 0 {
            o.clase_prohibida[n - 1] = c;
        }
        if n == NUMCLASES as usize {
            break;
        }
        n += 1;
        i += 1;
        s = g(&format!("CP{i}"));
    }
    o.clase_prohibida_v09 = clases_prohibidas_v09(&g);
    o.clase_tipo = vb(&g("ClaseTipo"))?;
    o.defensa_magica_max = vi(&g("DefensaMagicaMax"))?;
    o.defensa_magica_min = vi(&g("DefensaMagicaMin"))?;
    o.resistencia_magica = vi(&g("ResistenciaMagica")).unwrap_or(0);
    o.efecto_magico = vb(&g("EfectoMagico")).unwrap_or(0);
    o.cuanto_aumento = vi(&g("CuantoAumento")).unwrap_or(0);
    o.que_skill = vb(&g("QueSkill")).unwrap_or(0);
    o.que_atributo = vb(&g("QueAtributo")).unwrap_or(0);
    o.tecnica_caza = vb(&g("TecnicaCaza")).unwrap_or(0);
    o.sk_carpinteria = vi(&g("SkCarpinteria"))?;
    o.dano_magico = vi(&g("CuantoAumenta"))?;
    if o.sk_carpinteria > 0 {
        o.madera = vi(&g("Madera"))?;
    }
    // Claves de CoverAO V0.9 / D-161 que el VB6 no lee: un valor raro vale 0 (no corta la carga).
    let n = |k: &str| vi(&g(k)).unwrap_or(0);
    o.golpe_en_area = n("GolpeEnArea").clamp(0, 100); // D-635
    o.potenciador = Potenciador::leer(&g("Potenciador"));
    o.queda_al_morir = n("QuedaAlMorir") == 1;
    o.sin_mercado = n("SinMercado") == 1;
    let lista = |k: &str| g(k).split(',').map(|x| val(x) as i16).filter(|&x| x > 0).collect::<Vec<_>>();
    o.reliquias = lista("Reliquias");
    o.otra_raza = lista("OtraRaza");
    o.herramienta = n("Herramienta").clamp(0, 255) as u8;
    o.sk_pociones = n("SkPociones");
    o.raices = n("Raices");
    o.sk_sastreria = n("SkSastreria");
    o.piel_lobo = n("PielLobo");
    o.piel_oso_pardo = n("PielOsoPardo");
    o.piel_oso_polar = n("PielOsoPolar");
    o.mata_familia = crate::consts::familia::desde_texto(&g("MataFamilia"));
    o.multiplicador_familia = n("MultiplicadorFamilia");
    o.brillo = ao_protocol::brillo::Brillo::desde_texto(&g("Brillo"));
    o.anim_viejo = n("AnimViejo");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obj_dat_real() {
        let p = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let db = load_objs(&p).unwrap();
        assert_eq!(db.error, None);
        assert_eq!(db.num(), 1596);
        let o1 = db.get(1).unwrap();
        assert_eq!(o1.name, "Manzana Roja");
        assert_eq!(o1.grh_index, 506);
        assert_eq!(o1.obj_type, OT_USE_ONCE);
        assert_eq!(o1.min_ham, 10);
        assert_eq!(o1.valor, 2);
        assert_eq!(o1.crucial, 1);
        assert_eq!(o1.no_se_cae, 1);
        assert_eq!(db.get(573).unwrap().name, "Manzana Roja (Newbies)");
        assert!(db.get(0).is_err());
        assert!(db.get(1597).is_err());
    }

    #[test]
    fn clases_prohibidas_v09_del_obj_dat() {
        use crate::consts::class;
        let p = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let db = load_objs(&p).unwrap();
        let v09 = |i: i32| db.get(i).unwrap().clase_prohibida_v09;
        // Túnica de Absorción Mágica (RM +5): CP2=DRAKKAR ⇒ Mercenario.
        assert!(v09(1091).contains(&class::MERCENARIO));
        assert!(!db.get(1091).unwrap().clase_prohibida.contains(&class::MERCENARIO));
        // Objeto 9: sin CP9; CP13=CAZARECOMPENSAS ⇒ Gladiador (el VB6 corta en CP8).
        assert!(v09(9).contains(&class::GLADIADOR));
        assert!(v09(9).contains(&class::NIGROMANTE));
        // Pergamino "Sanar (Clérigos)": CP=CLERIGO ⇒ todas menos el clérigo.
        let sanar = v09(566);
        assert!(!sanar.contains(&class::CLERIGO));
        assert_eq!(sanar.iter().filter(|&&c| c > 0).count(), 17);
        assert_eq!(db.get(992).unwrap().resistencia_magica, 10);
        assert_eq!(clase_v09("Drakkar"), class::MERCENARIO);
        assert_eq!(clase_v09("9"), class::PALADIN);
        assert_eq!(clase_v09("nada"), 0);
    }

    #[test]
    fn def_es_promedio_bancario() {
        let r = IniReader::parse(
            "[INIT]\r\nNumObjs=2\r\n[OBJ1]\r\nObjType=3\r\nMINDEF=1\r\nMAXDEF=4\r\nCP1=Mago\r\nCP2=Nada\r\nCP3=Guerrero\r\n[OBJ2]\r\nMINDEF=1\r\nMAXDEF=2\r\n",
        );
        let db = load_objs_from(&r);
        assert_eq!(db.error, None);
        assert_eq!(db.objs[0].def, 2); // 2.5 ⇒ 2
        assert_eq!(db.objs[1].def, 2); // 1.5 ⇒ 2
                                       // CP2 inválida no escribe pero avanza N.
        assert_eq!(db.objs[0].clase_prohibida[0], crate::consts::class::MAGO);
        assert_eq!(db.objs[0].clase_prohibida[1], 0);
        assert_eq!(
            db.objs[0].clase_prohibida[2],
            crate::consts::class::GUERRERO
        );
    }

    #[test]
    fn error_corta_la_carga() {
        let r = IniReader::parse("[INIT]\r\nNumObjs=3\r\n[OBJ1]\r\nName=a\r\n[OBJ2]\r\nName=b\r\nGrhIndex=40000\r\n[OBJ3]\r\nName=c\r\n");
        let db = load_objs_from(&r);
        assert_eq!(db.error, Some((2, VbError::Overflow)));
        assert_eq!(db.objs[0].name, "a");
        assert_eq!(db.objs[1].name, "b");
        assert_eq!(db.objs[2].name, "");
    }
}
