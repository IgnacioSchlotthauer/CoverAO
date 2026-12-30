//! Port de `TCP.bas` (alta y conexión de personajes, cierre de sockets y reseteo de slots),
//! `Cuentas.bas` y del mapeo charfile ↔ `UserList` de `FileIO.bas`
//! (`LoadUserInit`/`LoadUserStats`/`SaveUser`).

use crate::gamelogic::heading;
use crate::npc::FXWARP;
use crate::send::{font, to_u8, SendTarget};
use crate::user::{BancoInventario, Inventario, User, UserObj};
use crate::usuarios::VB_WHITE;
use crate::world::World;
use ao_data::accounts::{add_user_in_account, example_account, is_pj_of_account, normalize_name, num_pjs, valid_name};
use ao_data::charfile::{CharFile, Faccion, InvSlot, SaveExtra};
use ao_data::consts::{class, gender, obj_type, player_type, race, MAXMASCOTAS};
use ao_data::maps::{ObjSlot, WorldPos};
use ao_data::server_ini::{es_gm, GmList};
use ao_protocol::ServerPacket;
use vb6compat::ini::IniReader;
use vb6compat::num::{cbyte, cint, clng};
use vb6compat::strings::{cbyte_str, read_field, str_int, val};
use vb6compat::{VbError, VbResult};

/// D-646: el oro del que nace después de muchos otros (los demás, 39.700). Ver [`World::comienzo_completo`].
const ORO_INICIAL_MINIMO: i32 = 1_000;
/// `NingunArma`/`NingunEscudo`/`NingunCasco` (Declares.bas:158-160).
pub const NINGUN_ARMA: i16 = 2;
pub const NINGUN_ESCUDO: i16 = 2;
pub const NINGUN_CASCO: i16 = 2;
/// `iCuerpoMuerto` (Declares.bas:386).
pub const I_CUERPO_MUERTO: i16 = 8;
/// `iCabezaMuerto` (Declares.bas:387).
pub const I_CABEZA_MUERTO: i16 = 500;
/// Barcos (Declares.bas).
pub const I_BARCA: i16 = 84;
pub const I_GALERA: i16 = 85;
pub const I_GALEON: i16 = 86;
pub const I_BARCA_CIUDA: i16 = 84;
pub const I_GALERA_CIUDA: i16 = 397;
pub const I_GALEON_CIUDA: i16 = 399;
pub const I_FRAGATA_FANTASMAL: i16 = 87;
/// D-618: con cuánto maná nace el Paladín: lo mismo que el Clérigo o el Asesino.
const MANA_INICIAL_PALADIN: i16 = 50;
/// D-618: con qué hechizos nace el que tiene maná: Proyectil mágico y Curar veneno.
const HECHIZOS_INICIALES: [i16; 2] = [2, 1];
/// D-618: manzanas y botellas de agua para novatos.
const COMIDA_INICIAL: [(i16, i16); 2] = [(573, 100), (572, 50)];
/// `REDUCTOR_PRECIOVENTA` (Comercio.bas:31).
pub const REDUCTOR_PRECIOVENTA: f64 = 3.0;

/// `AsciiValidos` (TCP.bas:214): sólo `a`-`z`, espacio y `ÿ` (255) tras `LCase$`.
pub fn ascii_validos(cad: &str) -> bool {
    let low = vb6compat::strings::lcase(cad);
    vb6compat::encoding::encode_cp1252(&low)
        .iter()
        .all(|&c| (97..=122).contains(&c) || c == 255 || c == 32)
}

/// Espacios de más (en las puntas o dobles) o letras que no son ASCII.
pub(crate) fn nombre_mal_armado(name: &str) -> bool {
    name.trim() != name || name.contains("  ") || !name.is_ascii()
}

/// D-546: al entrar o recuperar una cuenta de `Servidor/Cuentas/`.
pub(crate) const MSG_CUENTA_DE_EJEMPLO: &str =
    "Esta cuenta es de los datos de ejemplo del juego y su contraseña es pública. Creá una cuenta nueva.";

pub(crate) const MSG_CUENTA_YA_EXISTE: &str = "Ya existe una cuenta con ese nombre. Elegí otro.";
pub(crate) const MSG_CLAVE_FACIL: &str =
    "La contraseña tiene que tener al menos 5 caracteres y no puede ser igual al nombre de la cuenta.";

/// D-555: ¿la contraseña de una cuenta nueva es de las que se adivinan? `cuenta` ya normalizada.
fn clave_facil(cuenta: &str, clave: &str) -> bool {
    clave.trim().chars().count() < 5 || normalize_name(clave) == cuenta
}

/// D-079: atributos de creación como los arma el cliente: cada uno entre 6 y 18 y la suma no
/// más de `5 × 6 + 40 = 70`. Ningún cliente obliga a gastar todos los puntos, así que una suma
/// menor es válida.
pub fn atributos_creacion_validos(a: &[u8; 5]) -> bool {
    ao_protocol::atributos::validos(a)
}

/// `RGB(r, g, b)`.
pub const fn rgb(r: i32, g: i32, b: i32) -> i32 {
    r | (g << 8) | (b << 16)
}

/// `SalePrice` (Comercio.bas:281): `Valor / REDUCTOR_PRECIOVENTA` como Single.
pub fn sale_price(valor: i32) -> f32 {
    (valor as f64 / REDUCTOR_PRECIOVENTA) as f32
}

/// `BodyIsBoat` (Modulo_UsUaRiOs.bas:1645).
pub fn body_is_boat(body: i16) -> bool {
    const BOATS: [i16; 9] = [
        I_FRAGATA_REAL,
        I_FRAGATA_CAOS,
        I_BARCA_PK,
        I_GALERA_PK,
        I_GALEON_PK,
        I_BARCA_CIUDA,
        I_GALERA_CIUDA,
        I_GALEON_CIUDA,
        I_FRAGATA_FANTASMAL,
    ];
    BOATS.contains(&body)
}

/// Más barcos (Declares.bas).
pub const I_FRAGATA_REAL: i16 = 190;
pub const I_FRAGATA_CAOS: i16 = 189;
pub const I_BARCA_PK: i16 = 396;
pub const I_GALERA_PK: i16 = 398;
pub const I_GALEON_PK: i16 = 400;

/// Convierte el estado en memoria al formato del charfile (lo que escribe `SaveUser`).
pub fn user_to_charfile(u: &User) -> CharFile {
    let f = &u.faccion;
    let mut c = CharFile {
        muerto: u.flags.muerto,
        escondido: u.flags.escondido,
        hambre: u.flags.hambre,
        sed: u.flags.sed,
        desnudo: u.flags.desnudo,
        ban: u.flags.ban,
        navegando: u.flags.navegando,
        montando: u.flags.montando,
        envenenado: u.flags.envenenado,
        paralizado: u.flags.paralizado,
        pertenece: u8::from(u.flags.privilegios & player_type::ROYAL_COUNCIL != 0),
        pertenece_caos: u8::from(u.flags.privilegios & player_type::CHAOS_COUNCIL != 0),
        pena: u.counters.pena,
        faccion: Faccion {
            armada_real: f.armada_real,
            ciudadano: f.ciudadano,
            fuerzas_caos: f.fuerzas_caos,
            renegado: f.renegado,
            milicia: f.milicia,
            republicano: f.republicano,
            ciudadanos_matados: f.ciudadanos_matados,
            renegados_matados: f.renegados_matados,
            republicanos_matados: f.republicanos_matados,
            milicianos_matados: f.milicianos_matados,
            armada_matados: f.armada_matados,
            caos_matados: f.caos_matados,
            rango: f.rango,
        },
        carrera: u.carrera.clone(),
        mercado: u.mercado.clone(),
        atributos: u.stats.user_atributos,
        skills: u.stats.user_skills,
        email: u.email.clone(),
        genero: u.genero,
        raza: u.raza,
        hogar: u.hogar,
        clase: u.clase,
        desc: u.desc.clone(),
        heading: u.ch.heading,
        head: u.orig_char.head,
        // D-145: transformado se guarda con el aspecto de antes de la metamorfosis.
        body: u.flags.meta_char.map_or(u.ch.body, |c| c.body),
        arma: u.flags.meta_char.map_or(u.ch.weapon_anim, |c| c.weapon_anim),
        escudo: u.flags.meta_char.map_or(u.ch.shield_anim, |c| c.shield_anim),
        casco: u.flags.meta_char.map_or(u.ch.casco_anim, |c| c.casco_anim),
        pos: u.pos,
        gld: u.stats.gld,
        banco: u.stats.banco,
        max_hp: u.stats.max_hp,
        min_hp: u.stats.min_hp,
        max_sta: u.stats.max_sta,
        min_sta: u.stats.min_sta,
        max_man: u.stats.max_man,
        min_man: u.stats.min_man,
        max_hit: u.stats.max_hit,
        min_hit: u.stats.min_hit,
        max_agu: u.stats.max_agu,
        min_agu: u.stats.min_agu,
        max_ham: u.stats.max_ham,
        min_ham: u.stats.min_ham,
        skill_pts: u.stats.skill_pts,
        exp: u.stats.exp,
        elu: u.stats.elu,
        elv: u.stats.elv,
        usuarios_matados: u.stats.usuarios_matados,
        npcs_muertos: u.stats.npcs_muertos,
        banco_nro_items: u.banco_invent.nro_items,
        nro_items: u.invent.nro_items,
        weapon_eqp_slot: u.invent.weapon_eqp_slot,
        armour_eqp_slot: u.invent.armour_eqp_slot,
        escudo_eqp_slot: u.invent.escudo_eqp_slot,
        casco_eqp_slot: u.invent.casco_eqp_slot,
        barco_slot: u.invent.barco_slot,
        municion_eqp_slot: u.invent.municion_eqp_slot,
        montura_slot: u.invent.montura_slot,
        anillo_eqp_slot: u.invent.anillo_eqp_slot,
        anillo_bonus: Some(u.invent.anillo_bonus),
        tecnica_caza: u.stats.tecnica_caza,
        hechizos: u.stats.user_hechizos,
        nro_mascotas: u.nro_mascotas,
        mascotas_type: u.mascotas_type,
        guild_index: u.guild_index,
        ..CharFile::default()
    };
    for (d, s) in c.banco_objs.iter_mut().zip(u.banco_invent.object.iter()) {
        *d = ObjSlot {
            obj_index: s.obj_index,
            amount: s.amount,
        };
    }
    for (d, s) in c.banco_nuevos.iter_mut().zip(&u.banco_invent.object[c.banco_objs.len()..]) {
        *d = ObjSlot { obj_index: s.obj_index, amount: s.amount };
    }
    // D-439: las 43 casillas físicas (las 26..=43 van a `objs_nuevos`).
    for (i, s) in u.invent.object.iter().enumerate() {
        if let Some(d) = c.obj_mut(i as u8 + 1) {
            *d = InvSlot {
                obj_index: s.obj_index,
                amount: s.amount,
                equipped: s.equipped,
            };
        }
    }
    c
}

impl World {
    /// `LoadUserInit` + `LoadUserStats` (FileIO.bas:966, :909) a partir del charfile ya
    /// parseado.
    pub fn apply_charfile(&mut self, ui: i16, c: &CharFile) -> VbResult<()> {
        let intervalo_paralizado = self.data.server_ini.intervalos.intervalo_paralizado;
        let u = &mut self.users[ui as usize];
        let f = &mut u.faccion;
        f.armada_real = c.faccion.armada_real;
        f.fuerzas_caos = c.faccion.fuerzas_caos;
        f.milicia = c.faccion.milicia;
        f.ciudadano = c.faccion.ciudadano;
        f.republicano = c.faccion.republicano;
        f.renegado = c.faccion.renegado;
        f.ciudadanos_matados = c.faccion.ciudadanos_matados;
        f.renegados_matados = c.faccion.renegados_matados;
        f.republicanos_matados = c.faccion.republicanos_matados;
        f.rango = c.faccion.rango;
        // R-011: el VB6 no lee los soldados matados (y los pisa con 0 al guardar). D-465.
        if self.opts.rangos_faccion_v2 {
            f.caos_matados = c.faccion.caos_matados;
            f.armada_matados = c.faccion.armada_matados;
            f.milicianos_matados = c.faccion.milicianos_matados;
        }
        u.carrera = c.carrera.clone();
        u.mercado = c.mercado.clone();
        u.flags.muerto = c.muerto;
        u.flags.escondido = c.escondido;
        u.flags.hambre = c.hambre;
        u.flags.sed = c.sed;
        u.flags.desnudo = c.desnudo;
        u.flags.navegando = c.navegando;
        u.flags.montando = c.montando;
        u.flags.envenenado = c.envenenado;
        u.flags.paralizado = c.paralizado;
        if u.flags.paralizado == 1 {
            u.counters.paralisis = intervalo_paralizado;
        }
        u.counters.pena = c.pena;
        u.email = c.email.clone();
        u.genero = c.genero;
        u.clase = c.clase;
        u.raza = c.raza;
        u.hogar = c.hogar;
        u.ch.heading = c.heading;
        // D-589: estas tres se podían elegir y no tienen dibujo; quien la tenía andaba sin cabeza.
        u.orig_char.head = match c.head {
            121 | 314 | 315 => *ao_protocol::tienda::cabezas(c.raza, c.genero).start(),
            h => h,
        };
        u.orig_char.body = c.body;
        u.orig_char.weapon_anim = c.arma;
        u.orig_char.shield_anim = c.escudo;
        u.orig_char.casco_anim = c.casco;
        u.orig_char.heading = heading::SOUTH;
        if u.flags.muerto == 0 {
            u.ch = u.orig_char;
        } else {
            u.ch.body = I_CUERPO_MUERTO;
            u.ch.head = I_CABEZA_MUERTO;
            u.ch.weapon_anim = NINGUN_ARMA;
            u.ch.shield_anim = NINGUN_ESCUDO;
            u.ch.casco_anim = NINGUN_CASCO;
        }
        u.desc = c.desc.clone();
        u.pos = c.pos;
        u.invent.nro_items = c.nro_items;
        u.banco_invent.nro_items = c.banco_nro_items;
        for (d, s) in u.banco_invent.object.iter_mut().zip(c.banco_objs.iter()) {
            d.obj_index = s.obj_index;
            d.amount = s.amount;
        }
        for (d, s) in u.banco_invent.object[c.banco_objs.len()..].iter_mut().zip(&c.banco_nuevos) {
            d.obj_index = s.obj_index;
            d.amount = s.amount;
        }
        // D-439: también las casillas 26..=43 del charfile (vacías en uno del VB6). Hasta
        // `inventario_al_entrar` se pueden leer todas (las `*EqpSlot` pueden apuntar ahí).
        for (i, d) in u.invent.object.iter_mut().enumerate() {
            let s = c.obj(i as u8 + 1);
            d.obj_index = s.obj_index;
            d.amount = s.amount;
            d.equipped = s.equipped;
        }
        u.invent.max_slots = ao_data::consts::INVENTARIO_SLOTS_TOTAL;
        u.invent.con_equipo = false;
        let inv = &mut u.invent;
        inv.weapon_eqp_slot = c.weapon_eqp_slot;
        if inv.weapon_eqp_slot > 0 {
            inv.weapon_eqp_obj_index = inv.slot(inv.weapon_eqp_slot as i32)?.obj_index;
        }
        inv.armour_eqp_slot = c.armour_eqp_slot;
        if inv.armour_eqp_slot > 0 {
            inv.armour_eqp_obj_index = inv.slot(inv.armour_eqp_slot as i32)?.obj_index;
            u.flags.desnudo = 0;
        } else {
            u.flags.desnudo = 1;
        }
        let inv = &mut u.invent;
        inv.escudo_eqp_slot = c.escudo_eqp_slot;
        if inv.escudo_eqp_slot > 0 {
            inv.escudo_eqp_obj_index = inv.slot(inv.escudo_eqp_slot as i32)?.obj_index;
        }
        inv.casco_eqp_slot = c.casco_eqp_slot;
        if inv.casco_eqp_slot > 0 {
            inv.casco_eqp_obj_index = inv.slot(inv.casco_eqp_slot as i32)?.obj_index;
        }
        inv.barco_slot = c.barco_slot;
        if inv.barco_slot > 0 {
            inv.barco_obj_index = inv.slot(inv.barco_slot as i32)?.obj_index;
        }
        inv.municion_eqp_slot = c.municion_eqp_slot;
        if inv.municion_eqp_slot > 0 {
            inv.municion_eqp_obj_index = inv.slot(inv.municion_eqp_slot as i32)?.obj_index;
        }
        inv.montura_slot = c.montura_slot;
        if inv.montura_slot > 0 {
            inv.montura_obj_index = inv.slot(inv.montura_slot as i32)?.obj_index;
        }
        inv.anillo_eqp_slot = c.anillo_eqp_slot;
        if inv.anillo_eqp_slot > 0 {
            inv.anillo_eqp_obj_index = inv.slot(inv.anillo_eqp_slot as i32)?.obj_index;
        }
        self.nudillos_al_cargar(ui);
        let u = &mut self.users[ui as usize];
        u.nro_mascotas = c.nro_mascotas;
        u.mascotas_type = c.mascotas_type;
        u.guild_index = c.guild_index;
        // LoadUserStats
        let s = &mut u.stats;
        s.user_atributos = c.atributos;
        s.user_atributos_backup = c.atributos;
        s.user_skills = c.skills;
        s.user_hechizos = c.hechizos;
        s.gld = c.gld;
        s.banco = c.banco;
        s.max_hp = c.max_hp;
        s.min_hp = c.min_hp;
        s.min_sta = c.min_sta;
        s.max_sta = c.max_sta;
        s.max_man = c.max_man;
        s.min_man = c.min_man;
        s.max_hit = c.max_hit;
        s.min_hit = c.min_hit;
        s.max_agu = c.max_agu;
        s.min_agu = c.min_agu;
        s.max_ham = c.max_ham;
        s.min_ham = c.min_ham;
        s.skill_pts = c.skill_pts;
        s.exp = c.exp;
        s.elu = c.elu;
        s.elv = c.elv;
        s.usuarios_matados = c.usuarios_matados;
        s.npcs_muertos = c.npcs_muertos;
        s.tecnica_caza = c.tecnica_caza;
        if c.pertenece != 0 {
            u.flags.privilegios |= player_type::ROYAL_COUNCIL;
        }
        if c.pertenece_caos != 0 {
            u.flags.privilegios |= player_type::CHAOS_COUNCIL;
        }
        // D-509: después de cargar skills, atributos y vida (antes se corregía y se pisaba).
        self.anillo_al_cargar(ui, c.anillo_bonus);
        self.reparar_vida_maxima(ui);
        self.recalcular_vida_por_constitucion(ui);
        self.reparar_mana_del_paladin(ui);
        self.reparar_elu(ui);
        Ok(())
    }

    /// D-618: los Paladines de antes nacieron sin maná; pasan a tener el inicial y lo que suma cada nivel, si es más.
    fn reparar_mana_del_paladin(&mut self, ui: i16) {
        if !self.opts.comienzo_con_mas || self.users[ui as usize].clase != class::PALADIN as i32 || self.en_battle() {
            return;
        }
        let niveles = (self.nivel_formulas(ui) as i32 - 1).max(0);
        let int = ao_data::consts::attr::INTELIGENCIA;
        let (efecto, cual, cant) = self.users[ui as usize].invent.anillo_bonus;
        let del_anillo = if efecto == ao_data::objs::efecto_magico::MODIFICA_ATRIBUTO && cual == int { cant } else { 0 };
        let s = &mut self.users[ui as usize].stats;
        let int = s.user_atributos[(int - 1) as usize].saturating_sub(del_anillo) as i32;
        let piso = (MANA_INICIAL_PALADIN as i32 + niveles * int).min(crate::consts::STAT_MAXMAN as i32) as i16;
        s.max_man = s.max_man.max(piso);
        if s.user_hechizos.iter().all(|&h| h == 0) {
            s.user_hechizos[..2].copy_from_slice(&HECHIZOS_INICIALES);
        }
    }

    /// D-076: con `[compat] constitucion_minima_vida`, los personajes que subieron de nivel con
    /// la Constitución baja (el promedio de vida del VB6 usa la Constitución real) pasan a tener
    /// `15 + (nivel-1) × promedio` (redondeado) con el promedio nuevo, **sólo si es más** que su
    /// vida máxima actual. La vida actual no pasa de la máxima y, si está vivo con 0 o menos, se
    /// llena (como `reparar_vida_maxima`).
    pub fn recalcular_vida_por_constitucion(&mut self, ui: i16) {
        let minima = self.opts.constitucion_minima_vida;
        if minima <= 0 {
            return;
        }
        let (clase, con, elv) = {
            let u = &self.users[ui as usize];
            (
                u.clase,
                u.stats.user_atributos[(ao_data::consts::attr::CONSTITUCION - 1) as usize],
                // D-450: del 51 al 60 no se gana vida.
                (self.nivel_formulas(ui) as i32).max(1),
            )
        };
        let Some(&mod_vida) = (clase >= 1)
            .then(|| self.data.balance.mod_vida.get((clase - 1) as usize))
            .flatten()
        else {
            return;
        };
        let prom = crate::niveles::promedio_vida(mod_vida, con as i16, minima);
        let nueva = (15.0 + (elv - 1) as f64 * prom).round();
        let nueva = nueva.clamp(1.0, crate::consts::STAT_MAXHP as f64) as i16 + self.vida_del_anillo(ui);
        let u = &mut self.users[ui as usize];
        if nueva > u.stats.max_hp {
            tracing::info!(
                "D-076: {} nivel {} vida máxima {} -> {}",
                u.name,
                elv,
                u.stats.max_hp,
                nueva
            );
            u.stats.max_hp = nueva;
            if u.flags.muerto == 0 && u.stats.min_hp <= 0 {
                u.stats.min_hp = nueva;
            }
        }
        if u.stats.min_hp > u.stats.max_hp {
            u.stats.min_hp = u.stats.max_hp;
        }
    }

    /// D-067: personajes que, con la fórmula del VB6, quedaron con la vida máxima por debajo
    /// de `15 + (nivel-1) * vida_minima_por_nivel` (por ejemplo magos con Constitución baja,
    /// incluso con vida máxima negativa) se reparan al entrar. Si está vivo y tiene la vida
    /// en 0 o menos, se la llena.
    pub fn reparar_vida_maxima(&mut self, ui: i16) {
        let min = self.opts.vida_minima_por_nivel as i32;
        if min <= 0 {
            return;
        }
        // D-450: del 51 al 60 no se gana vida.
        let elv = (self.nivel_formulas(ui) as i32).max(1);
        let anillo = self.vida_del_anillo(ui);
        let u = &mut self.users[ui as usize];
        let piso = (15 + (elv - 1) * min).min(crate::consts::STAT_MAXHP as i32) as i16 + anillo;
        if u.stats.max_hp < piso {
            tracing::info!(
                "D-067: {} nivel {} vida máxima {} -> {}",
                u.name,
                elv,
                u.stats.max_hp,
                piso
            );
            u.stats.max_hp = piso;
            if u.flags.muerto == 0 && u.stats.min_hp <= 0 {
                u.stats.min_hp = piso;
            }
        }
        if u.stats.min_hp > u.stats.max_hp {
            u.stats.min_hp = u.stats.max_hp;
        }
    }

    /// `SaveUser(UserIndex, UserFile, Account, Name)` (FileIO.bas:1699). `UserFile` es
    /// siempre `CharPath & UCase$(nombre) & ".chr"`.
    pub fn save_user(&mut self, ui: i16, file_name: &str, account: &str, name: &str) {
        let (cf, extra) = {
            let u = &self.users[ui as usize];
            let mut ex = SaveExtra {
                ip: u.ip.clone(),
                now: self.now(),
                tomo_pocion: u.flags.tomo_pocion,
                atributos_backup: u.stats.user_atributos_backup,
                mascota_invocada: [false; MAXMASCOTAS as usize],
            };
            for i in 0..MAXMASCOTAS as usize {
                let mi = u.mascotas_index[i];
                ex.mascota_invocada[i] = mi > 0
                    && self
                        .npcs
                        .get(mi as usize)
                        .is_some_and(|n| n.contadores.tiempo_existencia != 0);
            }
            let mut cf = user_to_charfile(u);
            // D-530: el que está en la sede de su clan se guarda donde entró.
            if self.sede_de(cf.pos.map).is_some() {
                cf.pos = self.sede_vuelta(ui);
            }
            // D-283: navegando se guarda el aspecto de a pie, no el barco.
            if let Some(c) = self.aspecto_para_guardar(ui) {
                cf.body = c.body;
                cf.arma = c.weapon_anim;
                cf.escudo = c.shield_anim;
                cf.casco = c.casco_anim;
            }
            (cf, ex)
        };
        if cf.clase == 0 || cf.elv == 0 {
            tracing::warn!(
                "Estoy intentantdo guardar un usuario nulo de nombre: {}",
                self.users[ui as usize].name
            );
            return;
        }
        let path = self.paths.charfile(file_name);
        if let Some(d) = path.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        match cf.save_to_path(&path, &extra) {
            Ok(out) => {
                if let Some(h) = out.char_head {
                    self.users[ui as usize].ch.head = h;
                }
                if out.error.is_some() {
                    tracing::error!("Error en SaveUser");
                    return;
                }
                // D-190: misiones en `[QUESTS]`.
                self.guardar_quests(ui, &path);
                self.guardar_tutorial(ui, &path);
                self.guardar_compras(ui, &path);
                // D-350: el familiar en `[FAMILIAR]`.
                self.guardar_familiar(ui, &path);
                self.guardar_premium(ui, &path);
                self.guardar_modos(ui, &path);
                self.battle_guardar(ui, &path);
                if !account.is_empty() {
                    if let Err(e) = add_user_in_account(&self.paths, name, account) {
                        tracing::error!("Error en SaveUser ({e})");
                    }
                }
            }
            Err(e) => tracing::error!("Error en SaveUser ({e})"),
        }
    }

    /// `WriteVar(CharPath & name & ".chr", "INIT", "Logged", v)`.
    fn write_logged(&self, name: &str, v: &str) {
        let path = self.paths.charfile(name);
        let mut f = vb6compat::ini::ProfileFile::load(&path);
        f.set("INIT", "Logged", Some(v));
        if let Err(e) = f.save(&path) {
            tracing::error!("No se pudo escribir Logged en {}: {e}", path.display());
        }
    }

    /// `DarCuerpoYCabeza` (TCP.bas:154).
    pub fn dar_cuerpo_y_cabeza(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let genero = cbyte(u.genero as f64)?;
        let raza = cbyte(u.raza as f64)?;
        let (rango, body): (Option<(i32, i32)>, i16) = match (genero, raza) {
            (gender::HOMBRE, race::HUMANO) => (Some((1, 40)), 1),
            (gender::HOMBRE, race::ELFO) => (Some((101, 112)), 2),
            (gender::HOMBRE, race::DROW) => (Some((200, 210)), 3),
            (gender::HOMBRE, race::ENANO) => (Some((300, 306)), 52),
            (gender::HOMBRE, race::ORCO) => (Some((501, 514)), 248),
            (gender::HOMBRE, race::GNOMO) => (Some((401, 406)), 52),
            (gender::MUJER, race::HUMANO) => (Some((70, 79)), 1),
            (gender::MUJER, race::ELFO) => (Some((170, 178)), 2),
            (gender::MUJER, race::DROW) => (Some((270, 278)), 3),
            (gender::MUJER, race::GNOMO) => (Some((370, 372)), 138),
            (gender::MUJER, race::ENANO) => (Some((470, 476)), 138),
            (gender::MUJER, race::ORCO) => (Some((570, 573)), 111),
            _ => (None, 0),
        };
        let head = match rango {
            Some((a, b)) => self.rng.random_number(a, b) as i16,
            None => 0,
        };
        let u = &mut self.users[ui as usize];
        u.ch.head = head;
        u.ch.body = body;
        Ok(())
    }

    /// `ConnectNewUser` (TCP.bas:284). Los errores suben al handler (⇒ `CloseSocket`).
    #[allow(clippy::too_many_arguments)]
    pub fn connect_new_user(
        &mut self,
        ui: i16,
        name: &str,
        account: &str,
        user_raza: u8,
        user_sexo: u8,
        user_clase: u8,
        skills: &[u8; 27],
        user_email: &str,
        hogar: u8,
        fuerza: u8,
        agilidad: u8,
        inteligencia: u8,
        carisma: u8,
        constitucion: u8,
        cabeza: i16,
    ) -> VbResult<()> {
        // D-645: con un espacio en la punta era otro archivo, pero en la cuenta se leía sin él.
        if !ascii_validos(name) || name.is_empty() || nombre_mal_armado(name) {
            self.write_error_msg(ui, "Nombre invalido.");
            return Ok(());
        }
        if self.users[ui as usize].flags.user_logged {
            let u = &self.users[ui as usize];
            tracing::warn!(target: "cheating",
                "El usuario {} ha intentado crear a {} desde la IP {}", u.name, name, u.ip);
            self.close_socket_sl(ui);
            self.cerrar_usuario(ui);
            return Ok(());
        }
        if self.paths.charfile(name).exists() {
            self.write_error_msg(ui, "Ya existe el personaje.");
            return Ok(());
        }
        // D-557: lo que no es del VB6 se lee del charfile al entrar, pero un personaje nuevo se guarda
        // antes de eso, y `ResetUserSlot` no lo limpia: se llevaba las misiones hechas, la mascota,
        // los aspectos y la cara del último que usó el lugar.
        {
            let u = &mut self.users[ui as usize];
            u.quests = Default::default();
            u.familiar = Default::default();
            u.premium = Default::default();
            u.mercado = Default::default();
            u.cara = Default::default();
            u.foto = Default::default();
            u.social = Default::default();
        }
        if self.en_battle() {
            let atributos = [fuerza, agilidad, inteligencia, carisma, constitucion];
            return self.battle_crear(ui, name, account, [user_raza, user_sexo, user_clase], cabeza, atributos);
        }
        // D-484 (`[compat] nombres_battle`): el nombre es de un personaje de batalla ajeno. D-550: o
        // lo dejó otro hace poco.
        if let Some(m) = self.nombre_no_disponible(name, account) {
            self.write_error_msg(ui, &m);
            return Ok(());
        }
        // D-545: el tope de personajes por cuenta, que en el VB6 sólo mira el cliente.
        let tope = self.tope_personajes(account);
        if tope > 0 && num_pjs(&self.paths, account) >= tope {
            self.write_error_msg(ui, &format!("Ya tenés {tope} personajes en esta cuenta."));
            return Ok(());
        }
        // D-626: hay caras que son de Premium o de la tienda.
        if let Some(m) = self.cara_reservada(account, cabeza) {
            self.write_error_msg(ui, m);
            return Ok(());
        }
        // ModRaza(UserRaza): índice fuera de 1..6 ⇒ error 9.
        if !(1..=6).contains(&user_raza) {
            return Err(VbError::SubscriptOutOfRange);
        }
        let m = *self.data.balance.mod_raza(user_raza);
        // D-079: el cliente reparte 40 puntos sobre una base de 6 con tope 18 por atributo
        // (frmCrearPersonaje.frm:1775-1789, ao-client pantallas.rs). El VB6 no lo valida.
        if self.opts.validar_atributos_creacion
            && !atributos_creacion_validos(&[fuerza, agilidad, inteligencia, carisma, constitucion])
        {
            tracing::warn!(target: "hack",
                "{name} intento crear un personaje con atributos invalidos: {fuerza}/{agilidad}/{inteligencia}/{carisma}/{constitucion}");
            self.write_error_msg(ui, "Atributos inválidos.");
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.flags.muerto = 0;
            u.flags.escondido = 0;
            u.name = name.to_string();
            u.clase = user_clase as i32;
            u.raza = user_raza as i32;
            u.genero = user_sexo as i32;
            u.email = Some(user_email.to_string());
            // D-106: con `alineacion` el cliente nuevo elige la ciudad; un número fuera de
            // Ciudades.Dat es Nix (el VB6 sólo conoce `cNix = 1` y no lo valida).
            u.hogar = if self.opts.alineacion
                && !(1..=self.data.ciudades.len() as i32).contains(&(hogar as i32))
            {
                1
            } else {
                hogar as i32
            };
            // Byte + Single ⇒ Single, asignado a Byte con CByte (redondeo bancario). D-571: nunca
            // menos de 1 (el VB6 corta con error 6 y el personaje no se crea).
            let minimo = if self.opts.validar_atributos_creacion { 1.0 } else { f32::MIN };
            let at = |b: u8, m: f32| cbyte((b as f32 + m).max(minimo) as f64);
            u.stats.user_atributos[0] = at(fuerza, m.fuerza)?;
            u.stats.user_atributos[1] = at(agilidad, m.agilidad)?;
            u.stats.user_atributos[2] = at(inteligencia, m.inteligencia)?;
            u.stats.user_atributos[3] = at(carisma, m.carisma)?;
            u.stats.user_atributos[4] = at(constitucion, m.constitucion)?;
        }
        if self.users[ui as usize].stats.user_atributos[0] == 0 {
            self.write_error_msg(ui, "Atributos inválidos.");
            return Ok(());
        }
        let mut total: i64 = 0;
        for (i, &s) in skills.iter().enumerate() {
            self.users[ui as usize].stats.user_skills[i] = s;
            total += s as i64;
        }
        if total > 10 {
            let uname = self.users[ui as usize].name.clone();
            tracing::warn!(target: "hack", "{uname} intento hackear los skills.");
            // BorrarUsuario (Admin.bas:221), On Error Resume Next.
            let _ = std::fs::remove_file(self.paths.charfile(&uname));
            self.close_socket(ui, true);
            return Ok(());
        }
        self.tutorial_nuevo(ui);
        self.users[ui as usize].ch.heading = heading::SOUTH;
        self.dar_cuerpo_y_cabeza(ui)?;
        {
            let u = &mut self.users[ui as usize];
            u.orig_char = u.ch;
            u.orig_char.head = ao_protocol::tienda::cara_de_nacimiento(u.raza, u.genero, u.clase, cabeza);
            u.ch.weapon_anim = NINGUN_ARMA;
            u.ch.shield_anim = NINGUN_ESCUDO;
            u.ch.casco_anim = NINGUN_CASCO;
        }
        let con = self.users[ui as usize].stats.user_atributos[4] as i32;
        let mi = self.rng.random_number(1, con / 3);
        {
            let s = &mut self.users[ui as usize].stats;
            s.max_hp = cint((15 + mi) as f64)?;
            s.min_hp = cint((15 + mi) as f64)?;
        }
        let agi = self.users[ui as usize].stats.user_atributos[1] as i32;
        let mut mi = self.rng.random_number(1, agi / 6);
        if mi == 1 {
            mi = 2;
        }
        let elu = self.elu_nivel(1);
        let completo = self.comienzo_completo(ui, account);
        let u = &mut self.users[ui as usize];
        u.stats.max_sta = cint((20 * mi) as f64)?;
        u.stats.min_sta = cint((20 * mi) as f64)?;
        u.stats.max_agu = 100;
        u.stats.min_agu = 100;
        u.stats.max_ham = 100;
        u.stats.min_ham = 100;
        if user_clase == class::MAGO {
            let v = cint(u.stats.user_atributos[2] as f64 * 3.0)?;
            u.stats.max_man = v;
            u.stats.min_man = v;
        } else if [
            class::CLERIGO,
            class::DRUIDA,
            class::BARDO,
            class::ASESINO,
            class::NIGROMANTE,
        ]
        .contains(&user_clase)
        {
            u.stats.max_man = 50;
            u.stats.min_man = 50;
        } else if user_clase == class::GUERRERO || user_clase == class::CAZADOR {
            u.stats.min_man = 0;
            u.stats.max_man = 0;
        }
        let con_mas = self.opts.comienzo_con_mas;
        if con_mas && user_clase == class::PALADIN {
            (u.stats.max_man, u.stats.min_man) = (MANA_INICIAL_PALADIN, MANA_INICIAL_PALADIN);
        }
        if [
            class::MAGO,
            class::CLERIGO,
            class::DRUIDA,
            class::BARDO,
            class::ASESINO,
            class::NIGROMANTE,
        ]
        .contains(&user_clase)
        {
            u.stats.user_hechizos[0] = 2;
        }
        if con_mas && u.stats.max_man > 0 {
            u.stats.user_hechizos[..2].copy_from_slice(&HECHIZOS_INICIALES);
        }
        u.stats.max_hit = 2;
        u.stats.min_hit = 1;
        u.stats.gld = if completo { 39700 } else { ORO_INICIAL_MINIMO };
        u.stats.exp = 0.0;
        u.stats.elu = elu;
        u.stats.elv = 1;
        let inv = &mut u.invent;
        inv.nro_items = 6;
        inv.object[0].obj_index = 854;
        inv.object[0].amount = 1;
        inv.object[1].obj_index = 879;
        inv.object[1].amount = 1;
        inv.object[2].obj_index = 574;
        inv.object[2].amount = 1;
        inv.object[2].equipped = 0;
        inv.object[5].obj_index = 38;
        inv.object[5].amount = 100;
        inv.object[5].equipped = 0;
        inv.object[4].obj_index = 37;
        inv.object[4].amount = 100;
        inv.object[4].equipped = 0;
        match user_raza {
            race::HUMANO => inv.object[3].obj_index = 463,
            race::ELFO => inv.object[3].obj_index = 464,
            race::DROW => inv.object[3].obj_index = 465,
            race::ENANO => inv.object[3].obj_index = 240,
            race::ORCO => inv.object[3].obj_index = 465,
            race::GNOMO => inv.object[3].obj_index = 240,
            _ => {}
        }
        inv.object[3].amount = 1;
        inv.object[3].equipped = 1;
        inv.armour_eqp_slot = 4;
        inv.armour_eqp_obj_index = inv.object[3].obj_index;
        inv.weapon_eqp_obj_index = inv.object[2].obj_index;
        inv.weapon_eqp_slot = 3;
        if con_mas {
            // D-618: rojas para todos; azules sólo al que tiene maná y, al que no, amarillas (agilidad).
            let pociones = if completo { 300 } else { 50 };
            inv.object[5].amount = pociones;
            let (oi, n) = if u.stats.max_man > 0 { (37, pociones) } else { (36, 50) };
            (inv.object[4].obj_index, inv.object[4].amount) = (oi, n);
            // La barca es el premio de la tarea que enseña a trabajar. El `.exe` viejo no ve las tareas: le viene.
            if u.tutorial.is_some() {
                inv.object[1] = UserObj::default();
                inv.nro_items -= 1;
            }
            for (o, (oi, n)) in inv.object[7..].iter_mut().zip(COMIDA_INICIAL) {
                (o.obj_index, o.amount) = (oi, n);
                inv.nro_items += 1;
            }
        }
        if self.opts.arma_inicial_por_clase {
            self.arma_inicial_v09(ui, user_clase);
            // D-501: el VB6 la pone en la mano sin marcarla en el inventario (`Equipped = 0`):
            // parecía guardada, y al Cazador el arco de dos manos que "no tenía" le rechazaba
            // los escudos. Los nudillos del Gladiador van en su lugar (`NudiEqpSlot`): como arma
            // pegaban con `ModDañoArmas` y nunca paralizaban.
            let arma = self.users[ui as usize].invent.object[2].obj_index;
            let nudillos = self.obj(arma).is_ok_and(|o| o.obj_type == obj_type::OT_NUDILLOS);
            let inv = &mut self.users[ui as usize].invent;
            inv.object[2].equipped = 1;
            if nudillos {
                inv.weapon_eqp_slot = 0;
                inv.weapon_eqp_obj_index = 0;
                inv.nudi_eqp_slot = 3;
                inv.nudi_eqp_index = arma;
            }
        }
        self.reset_facciones(ui);
        if self.opts.alineacion {
            // `ResetFacciones` no limpia el estado civil: el personaje nuevo hereda el del
            // último que usó el slot. Con D-094 nace limpio y `connect_user` le da el de su hogar.
            let f = &mut self.users[ui as usize].faccion;
            f.ciudadano = 0;
            f.republicano = 0;
            f.renegado = 0;
            // D-106: el que elige una ciudad neutral (Rinkel, Nueva Esperanza, Tiama) nace
            // renegado, la alineación que esas ciudades hospedan. Las demás las da
            // `connect_user` (D-094); los personajes viejos con hogar neutral siguen ciudadanos.
            let h = self.users[ui as usize].hogar;
            if self.faccion_de_hogar(h) == Some(ao_data::ciudades::Faccion::Neutral) {
                self.users[ui as usize].faccion.renegado = 1;
            }
        }
        let upper = name.to_uppercase();
        self.correo_apartar(&upper);
        self.save_user(ui, &upper, account, name);
        self.familiar_al_crear(ui);
        self.connect_user(ui, name, account)?;
        if !completo && self.users[ui as usize].flags.user_logged {
            self.info(ui, &format!("Desde tu cuenta o tu conexión ya se crearon muchos personajes: éste empieza con {ORO_INICIAL_MINIMO} monedas de oro y menos pociones."));
        }
        Ok(())
    }

    pub(crate) fn fail_login(&mut self, ui: i16, msg: &str) {
        self.write_error_msg(ui, msg);
        self.flush_buffer(ui);
        self.close_socket(ui, true);
    }

    /// `ConnectUser` (TCP.bas:809). Sin `On Error`: los errores suben al handler.
    pub fn connect_user(&mut self, ui: i16, name: &str, account: &str) -> VbResult<()> {
        if self.users[ui as usize].flags.user_logged {
            let u = &self.users[ui as usize];
            tracing::warn!(target: "cheating",
                "El usuario {} ha intentado loguear a {} desde la IP {}", u.name, name, u.ip);
            self.close_socket_sl(ui);
            self.cerrar_usuario(ui);
            return Ok(());
        }
        {
            let u = &mut self.users[ui as usize];
            u.flags.escondido = 0;
            u.flags.target_npc = 0;
            u.flags.target_npc_tipo = 0;
            u.flags.target_obj = 0;
            u.flags.target_user = 0;
            u.ch.fx = 0;
        }
        if self.num_users >= self.max_users as i32 {
            self.fail_login(
                ui,
                "El servidor ha alcanzado el maximo de usuarios soportado, por favor vuelva a intertarlo mas tarde.",
            );
            return Ok(());
        }
        if self.data.server_ini.allow_multi_logins == 0 {
            let ip = self.users[ui as usize].ip.clone();
            if self.check_for_same_ip(ui, &ip) {
                self.fail_login(
                    ui,
                    "No es posible usar mas de un personaje al mismo tiempo.",
                );
                return Ok(());
            }
        }
        // D-483: una sola sesión de batalla por cuenta.
        if !self.battle_puede_entrar(ui, name, account) {
            return Ok(());
        }
        let charpath = self.paths.charfile(name);
        if !charpath.exists() {
            self.fail_login(ui, "El personaje no existe.");
            return Ok(());
        }
        if !is_pj_of_account(&self.paths, name, account)? {
            self.fail_login(
                ui,
                "El personaje que con el que intenta conectarse no es de su cuenta.",
            );
            return Ok(());
        }
        // D-566: el que lo compre tiene que recibir lo que vio.
        if self.mercado_no_entra(name) {
            self.fail_login(ui, "Este personaje está en venta en el mercado. Si nadie lo reservó, podés retirarlo desde la web y volver a jugar con él.");
            return Ok(());
        }
        if self.check_for_same_name(name) {
            let other = self.name_index(name);
            if self.user(other as i32)?.counters.saliendo {
                self.write_error_msg(ui, "El usuario está saliendo.");
            } else {
                self.write_error_msg(ui, "Perdon, un usuario con el mismo nombre se ha logoeado.");
            }
            self.flush_buffer(ui);
            return Ok(());
        }
        let ini = self.paths.staff_ini();
        let ip = self.users[ui as usize].ip.clone();
        let mut priv_ = 0;
        if es_gm(&ini, GmList::Admin, name) {
            priv_ |= player_type::ADMIN;
            tracing::info!(target: "gm", "{name}: Se conecto con ip:{ip}");
        } else if es_gm(&ini, GmList::Dios, name) {
            priv_ |= player_type::DIOS;
            tracing::info!(target: "gm", "{name}: Se conecto con ip:{ip}");
        } else if es_gm(&ini, GmList::SemiDios, name) {
            priv_ |= player_type::SEMI_DIOS;
            tracing::info!(target: "gm", "{name}: Se conecto con ip:{ip}");
        } else if es_gm(&ini, GmList::Consejero, name) {
            priv_ |= player_type::CONSEJERO;
            tracing::info!(target: "gm", "{name}: Se conecto con ip:{ip}");
        } else {
            priv_ |= player_type::USER;
            self.users[ui as usize].flags.admin_perseguible = true;
        }
        if es_gm(&ini, GmList::RolesMaster, name) {
            priv_ |= player_type::ROLE_MASTER;
        }
        self.users[ui as usize].flags.privilegios = priv_;
        if self.data.server_ini.server_solo_gms > 0
            && priv_
                & (player_type::ADMIN
                    | player_type::DIOS
                    | player_type::SEMI_DIOS
                    | player_type::CONSEJERO)
                == 0
        {
            self.fail_login(
                ui,
                "Servidor restringido a administradores. Por favor reintente en unos momentos.",
            );
            return Ok(());
        }
        // Leer.Initialize + LoadUserInit + LoadUserStats (D-014: todo o nada).
        let cf = CharFile::load(&charpath)?;
        self.apply_charfile(ui, &cf)?;
        // D-439: 25 o 36 casillas y las ranuras de equipo según el cliente; acomoda lo guardado.
        self.inventario_al_entrar(ui);
        self.voz_al_entrar(ui);
        self.battle_al_cargar(ui, name)?;
        // D-464: un arma de dos manos con un escudo común.
        let sin_escudo = self.revisar_dos_manos_al_entrar(ui)?;
        // D-465: los soldados de antes de los rangos con méritos conservan el suyo.
        let aviso_rangos = self.carrera_al_entrar(ui);
        if !self.validate_chr(ui) {
            self.write_error_msg(ui, "Error en el personaje.");
            self.close_socket(ui, true);
            return Ok(());
        }
        // D-094: los personajes sin alineación reciben la de su hogar.
        self.alineacion_al_entrar(ui, name);
        if self.opts.arenas_duelo || self.opts.alineacion {
            // El VB6 nunca limpia estos flags (`ResetUserFlags`, TCP.bas:1340): el siguiente
            // usuario del slot heredaba el duelo del anterior.
            let f = &mut self.users[ui as usize].flags;
            f.en_duelo = 0;
            f.en_death = 0;
            f.retirar_pedido = 0;
        }
        if self.opts.arenas_duelo {
            // D-095: las salas no tienen salida. Si el personaje quedó guardado adentro (un
            // WorldSave con el duelo en curso y el servidor caído después), entra en su ciudad.
            let m = self.users[ui as usize].pos.map;
            if (m == self.opts.mapa_duelo || m == self.opts.mapa_death)
                && !self.data.ciudades_faccion.contains_key(&m)
            {
                self.users[ui as usize].pos = self.ciudad_hogar(ui);
            }
        }
        {
            let u = &mut self.users[ui as usize];
            if u.invent.escudo_eqp_slot == 0 {
                u.ch.shield_anim = NINGUN_ESCUDO;
            }
            if u.invent.casco_eqp_slot == 0 {
                u.ch.casco_anim = NINGUN_CASCO;
            }
            if u.invent.weapon_eqp_slot == 0 {
                u.ch.weapon_anim = NINGUN_ARMA;
            }
        }
        if self.users[ui as usize].flags.muerto == 0 {
            self.users[ui as usize].flags.seguro_resu = false;
            self.write(ui, &ServerPacket::ResuscitationSafeOff);
        } else {
            self.users[ui as usize].flags.seguro_resu = true;
            self.write(ui, &ServerPacket::ResuscitationSafeOn);
        }
        self.update_user_inv(true, ui, 0)?;
        self.update_user_hechizos(true, ui, 0)?;
        if self.users[ui as usize].flags.paralizado != 0 {
            self.write(ui, &ServerPacket::ParalizeOK);
        }
        if self.users[ui as usize].flags.estupidez == 0 {
            self.write(ui, &ServerPacket::DumbNoMore);
        }
        if self.users[ui as usize].pos.map == 0 {
            if self.users[ui as usize].hogar == 1 {
                let (m, x, y) = self.data.server_ini.nix;
                self.users[ui as usize].pos = WorldPos { map: m, x, y };
            } else if self.opts.alineacion {
                // D-094: el VB6 sólo conoce `cNix` (TCP.bas:961-964); con otro hogar el
                // personaje nuevo queda en el mapa 0 y la conexión se cae. Nace en su ciudad.
                self.users[ui as usize].pos = self.ciudad_hogar(ui);
            }
        } else if !self.mapa_valido(self.users[ui as usize].pos.map) {
            self.fail_login(ui, "EL PJ se encuenta en un mapa invalido.");
            return Ok(());
        }
        // D-422: no se entra en una baldosa bloqueada.
        self.corregir_posicion_al_entrar(ui)?;
        self.evitar_telefrag(ui)?;
        if self.users[ui as usize].flags.muerto == 1 {
            self.empollando(ui)?;
        }
        {
            let u = &mut self.users[ui as usize];
            u.name = name.to_string();
            u.account = account.to_string();
            u.show_name = true;
        }
        self.equipar_barco_al_conectar(ui)?;
        // D-283: en tierra entra a pie aunque se haya guardado navegando.
        self.navegacion_al_conectar(ui)?;
        self.aspecto_del_equipo(ui)?;
        self.premium_al_entrar(ui);
        self.write(ui, &ServerPacket::UserIndexInServer { user_index: ui });
        let pos = self.users[ui as usize].pos;
        let (ver, mname) = {
            let mi = self.map_info(pos.map)?;
            (mi.map_version, mi.name.clone())
        };
        self.write(
            ui,
            &ServerPacket::ChangeMap {
                map: pos.map,
                version: ver,
                map_name: mname,
            },
        );
        self.write_play_midi_map(ui, pos.map)?;
        let p = self.users[ui as usize].flags.privilegios;
        let u_ = player_type::USER;
        self.users[ui as usize].flags.chat_color = if p == player_type::DIOS {
            rgb(232, 225, 0)
        } else if p != u_
            && p != (u_ | player_type::CHAOS_COUNCIL)
            && p != (u_ | player_type::ROYAL_COUNCIL)
        {
            rgb(0, 255, 0)
        } else if p == (u_ | player_type::ROYAL_COUNCIL) {
            rgb(0, 255, 255)
        } else if p == (u_ | player_type::CHAOS_COUNCIL) {
            rgb(255, 128, 64)
        } else {
            VB_WHITE
        };
        self.make_user_char(true, pos.map, ui, pos.map, pos.x, pos.y)?;
        let ci = self.users[ui as usize].ch.char_index;
        self.write(ui, &ServerPacket::UserCharIndexInServer { char_index: ci });
        self.write_update_user_stats(ui)?;
        self.write_update_hunger_and_thirst(ui)?;
        self.send_motd(ui);
        if !self.en_battle() {
            // En el battle lo hace `battle_al_entrar`.
            self.vestir_ranuras(ui)?;
        }
        if let Some(m) = aviso_rangos {
            self.info(ui, &m);
        }
        if sin_escudo {
            self.write_console_msg(
                1,
                ui,
                "Tu arma es de dos manos: tu escudo quedó en el inventario. Sólo puedes usarla con un escudo para dos manos (broqueles, rodelas y égidas de madera).",
                font::INFO,
            );
        }
        if self.haciendo_bk {
            self.write(ui, &ServerPacket::PauseToggle);
            self.write_console_msg(
                1,
                ui,
                "Servidor> Por favor espera algunos segundos, WorldSave esta ejecutandose.",
                font::SERVER,
            );
        }
        if self.en_pausa {
            self.write(ui, &ServerPacket::PauseToggle);
            self.write_console_msg(
                1,
                ui,
                "Servidor> Lo sentimos mucho pero el servidor se encuentra actualmente detenido. Intenta ingresar más tarde.",
                font::SERVER,
            );
        }
        if self.data.server_ini.en_testing && self.users[ui as usize].stats.elv >= 18 {
            self.fail_login(
                ui,
                "Servidor en Testing por unos minutos, conectese con PJs de nivel menor a 18. No se conecte con Pjs que puedan resultar importantes por ahora pues pueden arruinarse.",
            );
            return Ok(());
        }
        self.num_users += 1;
        self.users[ui as usize].flags.user_logged = true;
        self.write_logged(name, "1");
        // D-175..D-179: estado social limpio y aviso de correo nuevo.
        self.sociales_al_entrar(ui);
        // D-190: misiones del charfile.
        self.quests_al_entrar(ui);
        self.tutorial_al_entrar(ui);
        self.compras_al_entrar(ui);
        // D-350: el familiar del charfile (y el hechizo para llamarlo).
        self.familiar_al_entrar(ui);
        self.map_info_mut(pos.map)?.num_users += 1;
        if self.users[ui as usize].stats.skill_pts > 0 {
            let skills = self.users[ui as usize].stats.user_skills;
            self.write(ui, &ServerPacket::SendSkills { skills });
        }
        if self.num_users > self.record_usuarios {
            let msg = format!(
                "Record de usuarios conectados simultaneamente.Hay {} usuarios.",
                self.num_users
            );
            self.send_data(
                SendTarget::ToAll,
                0,
                &ServerPacket::ConsoleMsg {
                    chat: msg,
                    console: 1,
                    font_index: font::INFO,
                },
            );
            self.record_usuarios = self.num_users;
            self.write_record();
        }
        if self.users[ui as usize].nro_mascotas > 0 && self.map_info(pos.map)?.pk {
            self.spawn_mascotas_al_conectar(ui)?;
        }
        if self.users[ui as usize].flags.navegando == 1 {
            self.write(ui, &ServerPacket::NavigateToggle);
        }
        if self.users[ui as usize].flags.montando == 1 {
            self.montura_de_su_raza_al_entrar(ui)?;
            self.write(ui, &ServerPacket::EquitateToggle);
        }
        if self.criminal(ui) {
            self.write(ui, &ServerPacket::SafeModeOff);
            self.users[ui as usize].flags.seguro = false;
        } else {
            self.users[ui as usize].flags.seguro = true;
            self.write(ui, &ServerPacket::SafeModeOn);
        }
        self.modos_al_entrar(ui);
        let gi = self.users[ui as usize].guild_index;
        if gi > 0 && !self.m_conectar_miembro_a_clan(ui, gi)? {
            self.write_console_msg(
                1,
                ui,
                "Tu estado no te permite entrar al clan.",
                crate::send::font::GUILD,
            );
        }
        self.clan_visto(ui)?;
        let ci = self.users[ui as usize].ch.char_index;
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CreateFX {
                char_index: ci,
                fx: FXWARP,
                fx_loops: 0,
            },
        );
        self.write(ui, &ServerPacket::Logged);
        self.send_guild_news(ui)?;
        if self.users[ui as usize].flags.no_actualizado {
            self.write(ui, &ServerPacket::UpdateNeeded);
        }
        if self.lloviendo {
            self.write(ui, &ServerPacket::RainToggle);
        }
        let uname = self.users[ui as usize].name.clone();
        let t = self.a_obtener_rechazo_de_char(&uname);
        if !t.is_empty() {
            self.write_show_message_box(
                ui,
                &format!(
                    "Tu solicitud de ingreso al clan ha sido rechazada. El clan te explica que: {t}"
                ),
            );
        }
        let (fu, ag) = {
            let s = &self.users[ui as usize].stats;
            (s.user_atributos[0], s.user_atributos[1])
        };
        self.write(ui, &ServerPacket::Fuerza { user_atributos: fu });
        self.write(ui, &ServerPacket::Agilidad { user_atributos: ag });
        self.battle_al_entrar(ui)?;
        self.premium_terminar_cambios(ui)?;
        self.devolver_esperas_habilidad(ui);
        let now = self.now();
        tracing::info!(target: "connect",
            "{} ha entrado al juego. UserIndex:{} {} {}", name, ui, now.time_str(), now.date_str());
        Ok(())
    }

    /// `WriteVar(IniPath & "Server.ini", "INIT", "Record", str(recordusuarios))`.
    fn write_record(&self) {
        match self.paths.state_write("Server.ini") {
            Ok(p) => {
                let mut f = vb6compat::ini::ProfileFile::load(&p);
                f.set(
                    "INIT",
                    "Record",
                    Some(&str_int(self.record_usuarios as i64)),
                );
                if let Err(e) = f.save(&p) {
                    tracing::error!("No se pudo grabar el record: {e}");
                }
            }
            Err(e) => tracing::error!("No se pudo grabar el record: {e}"),
        }
    }

    /// Mascotas al conectar (TCP.bas:1131). Se completa en la Fase 5.13.
    fn spawn_mascotas_al_conectar(&mut self, ui: i16) -> VbResult<()> {
        let pos = self.users[ui as usize].pos;
        for i in 0..MAXMASCOTAS as usize {
            let t = self.users[ui as usize].mascotas_type[i];
            if t > 0 {
                let idx = self.spawn_npc(t, pos, true, true)?;
                if idx > 0 {
                    self.users[ui as usize].mascotas_index[i] = idx;
                    self.npc_mut_checked(idx as i32)?.maestro_user = ui;
                    self.follow_amo(idx);
                } else {
                    self.users[ui as usize].mascotas_index[i] = 0;
                }
            }
        }
        Ok(())
    }

    /// Bloque "If in the water, and has a boat, equip it!" de `ConnectUser`.
    fn equipar_barco_al_conectar(&mut self, ui: i16) -> VbResult<()> {
        let u = &self.users[ui as usize];
        let boi = u.invent.barco_obj_index;
        if boi <= 0 {
            return Ok(());
        }
        let p = u.pos;
        // D-283: con `barco_consistente` sólo en el agua (el cuerpo del barco guardado por el VB6
        // subía al barco en tierra).
        let por_cuerpo = !self.opts.barco_consistente && body_is_boat(u.ch.body);
        if !(self.hay_agua(p.map, p.x, p.y) || por_cuerpo) {
            return Ok(());
        }
        let ropaje = self.data.objs.get(boi as i32)?.ropaje;
        let propia = self.cuerpo_de_la_barca(boi);
        let u = &mut self.users[ui as usize];
        u.ch.head = 0;
        if let (0, Some(b)) = (u.flags.muerto, propia) {
            u.ch.body = b;
        } else if u.flags.muerto == 0 {
            if ropaje == I_BARCA {
                u.ch.body = I_BARCA_CIUDA;
            }
            if ropaje == I_GALERA {
                u.ch.body = I_GALERA_CIUDA;
            }
            if ropaje == I_GALEON {
                u.ch.body = I_GALEON_CIUDA;
            }
        } else {
            u.ch.body = I_FRAGATA_FANTASMAL;
        }
        u.ch.shield_anim = NINGUN_ESCUDO;
        u.ch.weapon_anim = NINGUN_ARMA;
        u.ch.casco_anim = NINGUN_CASCO;
        u.flags.navegando = 1;
        Ok(())
    }

    /// D-236: el arma de nacimiento de cada clase como en `Dat/NACIMIENTO.ini` de CoverAO V0.9
    /// (slot 3): báculo para magos y nigromantes, daga para asesinos, ladrones, bardos y druidas,
    /// nudillos para el gladiador, arco y flechas para el cazador; el resto, el martillo 574 que
    /// el VB6 le da a todos. Un objeto que no existe en `obj.dat` deja el del VB6.
    fn arma_inicial_v09(&mut self, ui: i16, clase: u8) {
        let (arma, flechas) = match clase {
            class::MAGO | class::NIGROMANTE => (1356, 0),
            class::ASESINO | class::LADRON | class::BARDO | class::DRUIDA => (460, 0),
            class::GLADIADOR => (1354, 0),
            class::CAZADOR => (1355, 1357),
            _ => return,
        };
        if self.obj(arma).is_err() {
            return;
        }
        let inv = &mut self.users[ui as usize].invent;
        inv.object[2].obj_index = arma;
        inv.weapon_eqp_obj_index = arma;
        if flechas > 0 && self.obj(flechas).is_ok() {
            let inv = &mut self.users[ui as usize].invent;
            inv.object[6].obj_index = flechas;
            inv.object[6].amount = 500;
            inv.object[6].equipped = 1;
            inv.municion_eqp_slot = 7;
            inv.municion_eqp_obj_index = flechas;
            inv.nro_items += 1;
        }
    }

    /// D-501: el charfile no guarda `NudiEqpSlot`: al volver a entrar, los nudillos puestos
    /// seguían marcados en el inventario pero el personaje pegaba a mano limpia. Se toman de la
    /// casilla marcada. Un Gladiador creado antes los tiene en `WeaponEqpSlot` (pegaban como
    /// arma): pasan a su lugar.
    fn nudillos_al_cargar(&mut self, ui: i16) {
        if !self.opts.nudillos_guardados {
            return;
        }
        let es_nudillo = |w: &World, oi: i16| oi > 0 && w.obj(oi).is_ok_and(|o| o.obj_type == obj_type::OT_NUDILLOS);
        let inv = &self.users[ui as usize].invent;
        let slot = if es_nudillo(self, inv.weapon_eqp_obj_index) {
            inv.weapon_eqp_slot
        } else if inv.weapon_eqp_obj_index == 0 {
            let marcada = |o: &UserObj| o.equipped != 0 && es_nudillo(self, o.obj_index);
            inv.object.iter().position(marcada).map_or(0, |i| i as u8 + 1)
        } else {
            0
        };
        let inv = &mut self.users[ui as usize].invent;
        inv.nudi_eqp_slot = 0;
        inv.nudi_eqp_index = 0;
        if slot > 0 {
            let o = &mut inv.object[(slot - 1) as usize];
            o.equipped = 1;
            inv.nudi_eqp_index = o.obj_index;
            inv.nudi_eqp_slot = slot;
            inv.weapon_eqp_slot = 0;
            inv.weapon_eqp_obj_index = 0;
        }
    }

    /// Bloque anti "telefrag" de `ConnectUser` (TCP.bas:980).
    fn evitar_telefrag(&mut self, ui: i16) -> VbResult<()> {
        let p = self.users[ui as usize].pos;
        let t = self.tile(p.map, p.x, p.y)?;
        if t.user_index == 0 && t.npc_index == 0 {
            return Ok(());
        }
        let es_agua = self.hay_agua(p.map, p.x, p.y);
        let mut found = None;
        'outer: for ty in (p.y - 1)..=(p.y + 1) {
            for tx in (p.x - 1)..=(p.x + 1) {
                let ok = if es_agua {
                    self.legal_pos(p.map, tx, ty, true, false)?
                } else {
                    self.legal_pos(p.map, tx, ty, false, true)?
                };
                if ok {
                    found = Some((tx, ty));
                    break 'outer;
                }
            }
        }
        // D-230: con `entrada_sin_expulsar`, si el 3x3 está lleno se busca la casilla libre más
        // cercana con radio creciente (sin portales) en vez de echar al que está parado ahí.
        if found.is_none() && self.opts.entrada_sin_expulsar {
            found = self.casilla_libre_cercana(p, es_agua)?;
        }
        if let Some((x, y)) = found {
            let u = &mut self.users[ui as usize];
            u.pos.x = x;
            u.pos.y = y;
            return Ok(());
        }
        let other = self.tile(p.map, p.x, p.y)?.user_index;
        if other != 0 {
            let dest = self.user(other as i32)?.com_usu.dest_usu;
            if dest > 0 {
                if self.user(dest as i32)?.flags.user_logged {
                    self.fin_comerciar_usu(dest);
                    self.write_console_msg(
                        1,
                        dest,
                        "Comercio cancelado. El otro usuario se ha desconectado.",
                        font::TALK,
                    );
                    self.flush_buffer(dest);
                }
                if self.users[other as usize].flags.user_logged {
                    self.fin_comerciar_usu(other);
                    self.write_error_msg(
                        other,
                        "Alguien se ha conectado donde te encontrabas, por favor reconéctate...",
                    );
                    self.flush_buffer(other);
                }
            }
            self.close_socket(other, true);
        }
        Ok(())
    }

    /// D-230: la casilla legal más cercana a `p` (anillos de radio 2 en adelante, y dentro de
    /// cada anillo la de menor distancia euclídea), sin usuarios, NPCs ni portales.
    fn casilla_libre_cercana(&self, p: WorldPos, agua: bool) -> VbResult<Option<(i16, i16)>> {
        for r in 2..100i16 {
            let mut mejor: Option<(i32, i16, i16)> = None;
            for ty in (p.y - r)..=(p.y + r) {
                for tx in (p.x - r)..=(p.x + r) {
                    if (tx - p.x).abs() != r && (ty - p.y).abs() != r {
                        continue;
                    }
                    if !self.legal_pos(p.map, tx, ty, agua, !agua)? {
                        continue;
                    }
                    if self.tile(p.map, tx, ty)?.tile_exit.map != 0 {
                        continue;
                    }
                    let d = ((tx - p.x) as i32).pow(2) + ((ty - p.y) as i32).pow(2);
                    if mejor.map_or(true, |(m, _, _)| d < m) {
                        mejor = Some((d, tx, ty));
                    }
                }
            }
            if let Some((_, x, y)) = mejor {
                return Ok(Some((x, y)));
            }
        }
        Ok(None)
    }

    /// `FinComerciarUsu` (mdlCOmercioConUsuario.bas). Se completa en la Fase 5.7.
    pub fn fin_comerciar_usu(&mut self, ui: i16) {
        let u = &mut self.users[ui as usize];
        if u.com_usu.dest_usu > 0 {
            self.write(ui, &ServerPacket::UserCommerceEnd);
        }
        let c = &mut self.users[ui as usize].com_usu;
        c.acepto = false;
        c.cant = 0;
        c.dest_usu = 0;
        c.objeto = 0;
        c.obj_index = 0;
        c.dest_nick.clear();
        self.users[ui as usize].flags.comerciando = false;
    }

    /// `ValidateChr` (TCP.bas:801) + `ValidateSkills` (TCP.bas:269). Los skills son Byte:
    /// nunca son negativos, así que `ValidateSkills` siempre da True.
    pub fn validate_chr(&self, ui: i16) -> bool {
        let u = &self.users[ui as usize];
        u.ch.head != 0 && u.ch.body != 0
    }

    /// `SendMOTD` (TCP.bas:1217). C-195: `{JUEGO}` en una línea se cambia por `[INIT]
    /// NombreJuego` de `Server.ini` (el VB6 no lo tiene).
    pub fn send_motd(&mut self, ui: i16) {
        self.write(
            ui,
            &ServerPacket::GuildChat {
                chat: String::new(),
            },
        );
        let juego = self.data.server_ini.nombre_juego.clone();
        let lines: Vec<String> = self.data.motd.iter().map(|m| m.texto.replace("{JUEGO}", &juego)).collect();
        for l in lines {
            self.write(ui, &ServerPacket::GuildChat { chat: l });
        }
    }

    /// `WriteUpdateUserStats` (Protocol.bas:14497). Un error de conversión descarta el
    /// paquete (D-021).
    pub fn write_update_user_stats(&mut self, ui: i16) -> VbResult<()> {
        let s = &self.users[ui as usize].stats;
        let exp = match clng(s.exp) {
            Ok(e) => e,
            Err(e) => {
                tracing::error!("WriteUpdateUserStats: {e}");
                return Ok(());
            }
        };
        let p = ServerPacket::UpdateUserStats {
            max_hp: s.max_hp,
            min_hp: s.min_hp.max(0),
            max_man: s.max_man,
            min_man: s.min_man.max(0),
            max_sta: s.max_sta,
            min_sta: s.min_sta.max(0),
            gld: s.gld,
            elv: s.elv,
            elu: s.elu,
            exp,
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `WriteUpdateHungerAndThirst` (Protocol.bas:15041).
    pub fn write_update_hunger_and_thirst(&mut self, ui: i16) -> VbResult<()> {
        let s = &self.users[ui as usize].stats;
        let b = |v: i16| u8::try_from(v).map_err(|_| VbError::Overflow);
        let p = (|| {
            Ok::<_, VbError>(ServerPacket::UpdateHungerAndThirst {
                max_agu: b(s.max_agu)?,
                min_agu: b(s.min_agu)?,
                max_ham: b(s.max_ham)?,
                min_ham: b(s.min_ham)?,
            })
        })();
        match p {
            Ok(p) => self.write(ui, &p),
            Err(e) => tracing::error!("WriteUpdateHungerAndThirst: {e}"),
        }
        Ok(())
    }

    /// `UpdateUserInv` (InvUsuario.bas:281) + `ChangeUserInv`.
    pub fn update_user_inv(&mut self, all: bool, ui: i16, slot: u8) -> VbResult<()> {
        let slots: Vec<u8> = if all {
            self.users[ui as usize].invent.slots_activos()
        } else {
            vec![slot]
        };
        for s in slots {
            let o = *self.users[ui as usize].invent.slot(s as i32)?;
            let o = if o.obj_index > 0 {
                o
            } else {
                UserObj::default()
            };
            *self.users[ui as usize].invent.slot_mut(s as i32)? = o;
            self.write_change_inventory_slot(ui, s);
        }
        Ok(())
    }

    /// `WriteChangeInventorySlot` (Protocol.bas:14555).
    pub fn write_change_inventory_slot(&mut self, ui: i16, slot: u8) {
        // D-439: al `.exe` viejo nunca se le manda una casilla que no tiene (> 25).
        if !self.users[ui as usize].invent.valido(slot as i32) {
            return;
        }
        match self.build_change_inventory_slot(ui, slot) {
            Ok(p) => self.write(ui, &p),
            Err(e) => tracing::error!("WriteChangeInventorySlot: {e}"),
        }
    }

    fn build_change_inventory_slot(&self, ui: i16, slot: u8) -> VbResult<ServerPacket> {
        let u = &self.users[ui as usize];
        let o = *u.invent.slot(slot as i32)?;
        let oi = o.obj_index;
        let ob = if oi > 0 {
            Some(self.data.objs.get(oi as i32)?.clone())
        } else {
            None
        };
        let can_use = if oi != 0 {
            let sexo = self.sexo_puede_usar_item(ui, oi);
            let fac = self.faccion_puede_usar_item(ui, oi)?;
            let clase = self.clase_puede_usar_item(ui, oi);
            u8::from(sexo && fac && clase)
        } else {
            0
        };
        let d = ob.unwrap_or_default();
        Ok(ServerPacket::ChangeInventorySlot {
            slot,
            obj_index: oi,
            name: d.name,
            amount: o.amount,
            equipped: o.equipped == 1,
            grh_index: d.grh_index,
            obj_type: to_u8(d.obj_type),
            max_hit: d.max_hit,
            min_hit: d.min_hit,
            def: d.def,
            sale_price: self.precio_de_venta(oi, d.valor),
            can_use,
        })
    }

    /// `SexoPuedeUsarItem` (InvUsuario.bas:564). Error ⇒ False (Errhandler).
    pub fn sexo_puede_usar_item(&self, ui: i16, oi: i16) -> bool {
        if oi == 0 {
            return false;
        }
        let Ok(o) = self.data.objs.get(oi as i32) else {
            tracing::error!("SexoPuedeUsarItem");
            return false;
        };
        let g = self.users[ui as usize].genero;
        if o.mujer == 1 {
            g != gender::HOMBRE as i32
        } else if o.hombre == 1 {
            g != gender::MUJER as i32
        } else {
            true
        }
    }

    /// `FaccionPuedeUsarItem` (InvUsuario.bas:583). Sin `On Error`.
    pub fn faccion_puede_usar_item(&self, ui: i16, oi: i16) -> VbResult<bool> {
        if oi == 0 {
            return Ok(false);
        }
        let o = self.data.objs.get(oi as i32)?;
        let f = &self.users[ui as usize].faccion;
        Ok(if o.real == 1 {
            f.armada_real == 1
        } else if o.caos == 1 {
            f.fuerzas_caos == 1
        } else if o.milicia != 0 {
            f.milicia == 1
        } else {
            true
        })
    }

    /// `UpdateUserHechizos` (modHechizos.bas:1652) + `ChangeUserHechizo`.
    pub fn update_user_hechizos(&mut self, all: bool, ui: i16, slot: u8) -> VbResult<()> {
        let slots: Vec<u8> = if all {
            (1..=ao_data::consts::MAXUSERHECHIZOS).collect()
        } else {
            vec![slot]
        };
        for s in slots {
            let h = self.users[ui as usize].stats.hechizo(s as i32)?;
            let h = if h > 0 { h } else { 0 };
            self.users[ui as usize].stats.user_hechizos[(s - 1) as usize] = h;
            let name = if h > 0 {
                match self.data.spells.get(h as i32) {
                    Ok(sp) => sp.nombre.clone(),
                    Err(e) => {
                        tracing::error!("WriteChangeSpellSlot: {e}");
                        continue;
                    }
                }
            } else {
                "(None)".to_string()
            };
            self.write(
                ui,
                &ServerPacket::ChangeSpellSlot {
                    slot: s,
                    spell_index: h,
                    name,
                },
            );
        }
        Ok(())
    }

    // ------------------------------------------------------------------ cierre

    /// `CloseSocket` (TCP.bas:475, versión `UsarQueSocket = 1`).
    pub fn close_socket(&mut self, ui: i16, socket: bool) {
        if let Err(e) = self.close_socket_inner(ui, socket) {
            let u = &mut self.users[ui as usize];
            if let Some(c) = (u.conn_id != -1).then_some(u.conn_id) {
                self.sock_slots.remove(&c);
            }
            let u = &mut self.users[ui as usize];
            u.conn_id = -1;
            u.conn_id_valida = false;
            self.reset_user_slot(ui);
            tracing::error!(
                "CloseSocket - Error = {} - Descripción = {} - UserIndex = {}",
                e.number(),
                e,
                ui
            );
        }
    }

    fn close_socket_inner(&mut self, ui: i16, socket: bool) -> VbResult<()> {
        if ui == self.last_user {
            loop {
                if self.user(self.last_user as i32)?.flags.user_logged {
                    break;
                }
                self.last_user -= 1;
                if self.last_user < 1 {
                    break;
                }
            }
        }
        if self.users[ui as usize].conn_id != -1 && socket {
            self.close_socket_sl(ui);
        }
        // Antes de resetear, para poder loguear el nombre (TCP.bas:493).
        if self.centinela.revisando_user_index == ui {
            self.centinela_user_logout();
        }
        let dest = self.users[ui as usize].com_usu.dest_usu;
        if dest > 0
            && self.user(dest as i32)?.flags.user_logged
            && self.users[dest as usize].com_usu.dest_usu == ui
        {
            self.write_console_msg(
                1,
                dest,
                "Comercio cancelado por el otro usuario",
                font::TALK,
            );
            self.fin_comerciar_usu(dest);
            self.flush_buffer(dest);
        }
        if socket {
            self.users[ui as usize].incoming_data.clear();
        }
        if self.users[ui as usize].flags.user_logged {
            if self.num_users > 0 {
                self.num_users -= 1;
            }
            self.close_user(ui);
        } else {
            self.reset_user_slot(ui);
        }
        if socket {
            let u = &mut self.users[ui as usize];
            if u.conn_id != -1 {
                let c = u.conn_id;
                self.sock_slots.remove(&c);
            }
            let u = &mut self.users[ui as usize];
            u.conn_id = -1;
            u.conn_id_valida = false;
        }
        Ok(())
    }

    /// `CloseUser` (TCP.bas:1494).
    pub fn close_user(&mut self, ui: i16) {
        if let Err(e) = self.close_user_inner(ui) {
            tracing::error!(
                "Error en CloseUser. Número {} Descripción: {}",
                e.number(),
                e
            );
        }
    }

    fn close_user_inner(&mut self, ui: i16) -> VbResult<()> {
        // D-178: desconectarse en un reto es rendirse (antes de guardar la posición de origen).
        self.sociales_al_salir(ui);
        // D-195: el que se va peleando en un torneo pierde (y sale de la sala antes de guardar).
        self.torneo_abandono(ui);
        // D-510: el que se desconecta en una partida del battle la pierde, y sale de la cola.
        self.battle_al_salir(ui);
        // D-350: el familiar se retira solo al salir (antes de guardar su vida).
        self.familiar_al_salir(ui);
        self.guardar_esperas_habilidad(ui);
        let an = self.users[ui as usize].flags.atacado_por_npc;
        if an > 0 {
            self.npc_mut_checked(an as i32)?;
            self.restore_old_movement(an);
        }
        let an = self.users[ui as usize].flags.npc_atacado;
        if an > 0 {
            let name = self.users[ui as usize].name.clone();
            let n = self.npc_mut_checked(an as i32)?;
            if n.flags.attacked_first_by == name {
                n.flags.attacked_first_by.clear();
            }
        }
        // D-647: el que entre después en este lugar no hereda la pelea con las mascotas de otros.
        for ni in 1..=self.last_npc {
            let n = &self.npcs[ni as usize];
            if n.flags.npc_active && n.maestro_user > 0 && (n.flags.attacked_by == ui || n.target == ui as i32) {
                self.restore_old_movement(ni);
            }
        }
        let (map, name, ci) = {
            let u = &mut self.users[ui as usize];
            u.flags.atacado_por_npc = 0;
            u.flags.npc_atacado = 0;
            u.ch.fx = 0;
            u.ch.loops = 0;
            (u.pos.map, u.name.to_uppercase(), u.ch.char_index)
        };
        self.send_data(
            SendTarget::ToPCArea,
            ui,
            &ServerPacket::CreateFX {
                char_index: ci,
                fx: 0,
                fx_loops: 0,
            },
        );
        {
            let u = &mut self.users[ui as usize];
            u.flags.user_logged = false;
            u.counters.saliendo = false;
        }
        if self.users[ui as usize].flags.admin_invisible == 1 {
            self.do_admin_invisible(ui);
        }
        // Si está en party le devolvemos la experiencia (TCP.bas:1536).
        if self.users[ui as usize].party_index > 0 {
            self.salir_de_party(ui)?;
        }
        self.grupo_al_salir(ui); // D-584
        // Statistics.UserDisconnected: estadísticas de frmEstadisticas, no portadas.
        // D-095: quien se desconecta dentro de la sala de duelos o de deathmatch se guarda en
        // la posición desde la que entró (la sala no tiene salida).
        let en_sala = self.opts.arenas_duelo && {
            let f = &self.users[ui as usize].flags;
            f.en_duelo == 1 || f.en_death == 1
        };
        if en_sala {
            let real = self.users[ui as usize].pos;
            self.users[ui as usize].pos = self.users[ui as usize].aux_pos;
            self.save_user(ui, &name, "", "");
            self.users[ui as usize].pos = real;
        } else {
            self.save_user(ui, &name, "", "");
        }
        let uname = self.users[ui as usize].name.clone();
        self.write_logged(&uname, "0");
        if self.map_info(map)?.num_users > 0 {
            self.send_data(
                SendTarget::ToPCAreaButIndex,
                ui,
                &ServerPacket::RemoveCharDialog { char_index: ci },
            );
        }
        if self.users[ui as usize].ch.char_index > 0 {
            self.erase_user_char(ui);
        }
        for i in 0..MAXMASCOTAS as usize {
            let mi = self.users[ui as usize].mascotas_index[i];
            if mi > 0 && self.npc_mut_checked(mi as i32)?.flags.npc_active {
                self.quitar_npc(mi);
            }
        }
        let mi = self.map_info_mut(map)?;
        mi.num_users -= 1;
        if mi.num_users < 0 {
            mi.num_users = 0;
        }
        // Si el usuario había dejado un mensaje en la cola de GMs, se borra (TCP.bas:1580).
        let name = self.users[ui as usize].name.clone();
        if self.ayuda.existe(&name) {
            self.ayuda.quitar(&name);
        }
        self.reset_user_slot(ui);
        let now = self.now();
        tracing::info!(target: "connect",
            "{} ha dejado el juego. User Index:{} {} {}", name, ui, now.time_str(), now.date_str());
        Ok(())
    }

    /// `ResetFacciones` (TCP.bas:1226).
    pub fn reset_facciones(&mut self, ui: i16) {
        let f = &mut self.users[ui as usize].faccion;
        f.armada_real = 0;
        f.fuerzas_caos = 0;
        f.milicia = 0;
        f.rango = 0;
        f.ciudadanos_matados = 0;
        f.renegados_matados = 0;
        f.republicanos_matados = 0;
        self.users[ui as usize].carrera = Default::default();
    }

    /// `ResetUserSlot` (TCP.bas:1468).
    pub fn reset_user_slot(&mut self, ui: i16) {
        // LimpiarComercioSeguro
        let dest = self.users[ui as usize].com_usu.dest_usu;
        if dest > 0 {
            self.fin_comerciar_usu(dest);
            self.fin_comerciar_usu(ui);
        }
        self.reset_facciones(ui);
        // ResetGuildInfo (en el VB6 va después de ResetBasicUserInfo; no depende de ellos)
        self.reset_guild_info(ui);
        let limpiar_stats = self.opts.errores_combate;
        let nudillos_guardados = self.opts.nudillos_guardados;
        let u = &mut self.users[ui as usize];
        // ResetContadores
        let c = &mut u.counters;
        c.agua_counter = 0;
        c.attack_counter = 0;
        c.ceguera = 0;
        c.com_counter = 0;
        c.estupidez = 0;
        c.frio = 0;
        c.hp_counter = 0;
        c.idle_count = 0;
        c.invisibilidad = 0;
        c.paralisis = 0;
        c.pena = 0;
        c.piquete_c = 0;
        c.sta_counter = 0;
        c.veneno = 0;
        c.trabajando = 0;
        c.trabajo = None;
        c.trabajo_descansa = false;
        c.trabajo_resto = 0;
        c.trabajo_sin_comida = false;
        c.ocultando = 0;
        c.b_puede_meditar = false;
        c.lava = 0;
        c.mimetismo = 0;
        c.metamorfosis = 0;
        c.saliendo = false;
        c.salir = 0;
        c.tiempo_oculto = 0;
        c.timer_magia_golpe = 0;
        c.timer_golpe_magia = 0;
        c.timer_lanzar_spell = 0;
        c.timer_puede_atacar = 0;
        c.timer_puede_usar_arco = 0;
        c.timer_puede_trabajar = 0;
        c.timer_usar = 0;
        c.timer_pocion = 0;
        // ResetCharInfo (no toca Particles, CascoAnim sí)
        let ch = &mut u.ch;
        ch.body = 0;
        ch.casco_anim = 0;
        ch.char_index = 0;
        ch.fx = 0;
        ch.head = 0;
        ch.loops = 0;
        ch.heading = 0;
        ch.shield_anim = 0;
        ch.weapon_anim = 0;
        // ResetBasicUserInfo
        u.name.clear();
        u.desc = None;
        u.desc_rm.clear();
        u.pos = WorldPos::default();
        // La IP es de la conexión, que después de `/SALIR` sigue abierta (el VB6 la borra): la pisa `accept`.
        u.clase = 0;
        u.email = None;
        u.genero = 0;
        u.hogar = 0;
        u.raza = 0;
        u.empo_cont = 0;
        u.party_index = 0;
        u.party_solicitud = 0;
        let s = &mut u.stats;
        s.banco = 0;
        s.elv = 0;
        s.elu = 0;
        s.exp = 0.0;
        s.def = 0;
        s.npcs_muertos = 0;
        s.tecnica_caza = 0;
        s.usuarios_matados = 0;
        s.skill_pts = 0;
        s.gld = 0;
        s.user_atributos = [0; 5];
        s.user_atributos_backup = [0; 5];
        if limpiar_stats {
            // D-340: el VB6 no limpia vida, maná, energía, golpe, skills ni criminales matados;
            // `ConnectNewUser` no pone el maná de Paladín, Gladiador, Ladrón, Mercenario ni
            // trabajadores (TCP.bas:386-401) y el personaje nuevo heredaba el del anterior.
            *s = crate::user::UserStats::default();
        }
        // ResetUserFlags
        let f = &mut u.flags;
        f.comerciando = false;
        f.ban = 0;
        f.escondido = 0;
        f.duracion_efecto = 0;
        f.def_hechizo = 0;
        f.def_hechizo_cont = 0;
        f.rm_hechizo = 0;
        f.rm_hechizo_cont = 0;
        // Las esperas y los rivales son del que se fue, no del próximo que entra en el lugar.
        f.golpe_paraliza_hasta = 0;
        f.pelea = Default::default();
        f.npc_inv = 0;
        f.stats_changed = 0;
        f.target_npc = 0;
        f.target_npc_tipo = 0;
        f.target_obj = 0;
        f.target_obj_map = 0;
        f.target_obj_x = 0;
        f.target_obj_y = 0;
        f.target_user = 0;
        f.tipo_pocion = 0;
        f.tomo_pocion = false;
        f.descuento.clear();
        f.hambre = 0;
        f.sed = 0;
        f.descansar = false;
        f.modo_combate = false;
        f.vuela = 0;
        f.navegando = 0;
        f.montando = 0;
        f.oculto = 0;
        f.envenenado = 0;
        f.invisible = 0;
        f.paralizado = 0;
        f.inmovilizado = 0;
        f.maldicion = 0;
        f.bendicion = 0;
        f.meditando = false;
        f.privilegios = 0;
        f.puede_moverse = 0;
        f.old_body = 0;
        f.old_head = 0;
        f.metamorfosis = 0;
        f.meta_char = None;
        f.admin_invisible = 0;
        f.val_co_de = 0;
        f.hechizo = 0;
        f.times_walk = 0;
        f.start_walk = 0;
        f.count_sh = 0;
        f.esta_empo = 0;
        f.silenciado = 0;
        f.centinela_ok = false;
        f.admin_perseguible = false;
        f.velocidad_staff = 0;
        f.ultimo_combate = None;
        // D-648: lo estaba resucitando un sacerdote a él, no al que entra después en este lugar.
        f.resucitando = false;
        f.resucitar_completo = false;
        f.aviso_pergamino = 0;
        // LimpiarInventario (no toca NudiEqp*: el siguiente que usa el slot los hereda; con
        // `nudillos_guardados`, D-501, no).
        let keep_nudi = if nudillos_guardados { (0, 0) } else { (u.invent.nudi_eqp_slot, u.invent.nudi_eqp_index) };
        u.invent = Inventario::default();
        u.invent.nudi_eqp_slot = keep_nudi.0;
        u.invent.nudi_eqp_index = keep_nudi.1;
        // ResetUserSpells / ResetUserPets / ResetUserBanco
        u.stats.user_hechizos = [0; ao_data::consts::MAXUSERHECHIZOS as usize];
        u.nro_mascotas = 0;
        u.mascotas_index = [0; MAXMASCOTAS as usize];
        u.mascotas_type = [0; MAXMASCOTAS as usize];
        // D-430 (no existe en el VB6).
        u.invocacion = Default::default();
        u.habilidades = Default::default();
        u.banco_invent = BancoInventario::default();
        let cu = &mut u.com_usu;
        cu.acepto = false;
        cu.cant = 0;
        cu.dest_nick.clear();
        cu.dest_usu = 0;
        cu.objeto = 0;
    }

    // ------------------------------------------------------------------ cuentas

    /// `CrearCuenta` (Cuentas.bas:36).
    pub fn crear_cuenta(
        &mut self,
        ui: i16,
        name: &str,
        pass: &str,
        mail: &str,
        respuesta: &str,
        pregunta: u8,
    ) {
        if self.en_battle() {
            self.fail_login(ui, crate::battle::cuenta::MSG_CREAR_EN_EL_MUNDO);
            return;
        }
        // D-544: sin contraseña no se podría entrar nunca.
        if pass.trim().is_empty() {
            self.fail_login(ui, "Escribí una contraseña para la cuenta.");
            return;
        }
        // D-555: el VB6 corta sin decir nada si el nombre está ocupado o no sirve. El jugador creía que
        // la cuenta era suya, y si la contraseña coincidía entraba a la de otro.
        let cuenta = normalize_name(name);
        let ip = self.users[ui as usize].ip.clone();
        // El espacio duro (U+00A0) no se ve: una cuenta nueva con él se haría pasar por otra.
        if !valid_name(&cuenta) || cuenta.contains('\u{a0}') {
            self.fail_login(ui, "Ese nombre de cuenta no se puede usar. Elegí otro.");
            return;
        }
        if self.paths.account(&cuenta).exists() {
            self.anotar_cuenta(&format!("quiso crear la cuenta {cuenta}, que ya existe, desde {ip}"));
            self.fail_login(ui, MSG_CUENTA_YA_EXISTE);
            return;
        }
        // D-648: la pantalla de entrada no deja escribir más.
        let max = crate::cuentas_cliente::MAX_CLAVE;
        if cuenta.chars().count() > max || pass.chars().count() > max {
            self.fail_login(ui, "El nombre y la contraseña de la cuenta pueden tener hasta 30 letras.");
            return;
        }
        if clave_facil(&cuenta, pass) {
            self.fail_login(ui, MSG_CLAVE_FACIL);
            return;
        }
        let (pass, respuesta) = match (self.clave_para_guardar(pass), self.respuesta_para_guardar(respuesta)) {
            (Ok(p), Ok(r)) => (p, r),
            (Err(e), _) | (_, Err(e)) => {
                tracing::error!("CrearCuenta: {e}");
                self.fail_login(ui, "No se pudo crear la cuenta. Probá más tarde.");
                return;
            }
        };
        match ao_data::accounts::create_account(&self.paths, name, &pass, mail, &respuesta, pregunta) {
            Ok(false) => self.fail_login(ui, MSG_CUENTA_YA_EXISTE),
            Ok(true) => {
                self.anotar_cuenta(&format!("creó la cuenta {cuenta} desde {ip}"));
                self.write_show_message_box(ui, "La cuenta ha sido creada con exito.");
                self.flush_buffer(ui);
                self.close_socket(ui, true);
            }
            Err(e) => {
                // Un error de E/S en `Open ... For Append` sube al handler ⇒ CloseSocket.
                tracing::error!("CrearCuenta: {e}");
                self.fail_login(ui, "No se pudo crear la cuenta. Probá más tarde.");
            }
        }
    }

    /// Quién creó cada cuenta y cuándo (`logs/Cuentas.log`, D-555). Nunca la contraseña.
    fn anotar_cuenta(&self, que: &str) {
        self.append_log("Cuentas.log", &[format!("{} {que}", self.fecha_hora())]);
    }

    /// `ConectarCuenta` (Cuentas.bas:74). Devuelve `Err` si la conversión de `NumPjs` falla
    /// (el handler cierra el socket).
    pub fn conectar_cuenta(&mut self, ui: i16, name: &str, pass: &str) -> VbResult<()> {
        if self.en_battle() {
            return self.battle_conectar_cuenta(ui, name, pass);
        }
        let name = normalize_name(name);
        let path = self.paths.account(&name);
        if !valid_name(&name) || !path.exists() {
            self.fail_login(ui, "La cuenta no existe.");
            return Ok(());
        }
        let guardada = IniReader::load(&path).map_err(|_| VbError::FileNotFound)?.get_value(&name, "Password");
        let pass = self.separar_codigo(ui, &name, pass);
        self.comprobar_entrada(ui, name, guardada, pass)
    }

    /// D-546: ¿`pass` es la contraseña que la cuenta tiene en los datos de ejemplo (pública)?
    pub(crate) fn clave_de_ejemplo(&self, name: &str, pass: &str) -> bool {
        !self.opts.cuentas_de_ejemplo
            && example_account(&self.paths, name).is_some_and(|f| f.get(name, "Password") == pass)
    }

    /// La segunda mitad de `ConectarCuenta`: con la contraseña ya comprobada (o al volver al panel
    /// con `/SALIR`), la cuenta queda autenticada en la conexión y se manda su lista de personajes.
    /// `name` ya normalizado.
    pub(crate) fn mostrar_cuenta(&mut self, ui: i16, name: String) -> VbResult<()> {
        let leer = IniReader::load(&self.paths.account(&name)).map_err(|_| VbError::FileNotFound)?;
        let num_pjs = cbyte_str(&leer.get_value("PJS", "NumPjs"))?;
        self.write(ui, &ServerPacket::ShowAccount);
        self.write_beneficios(ui, &name);
        let u = &mut self.users[ui as usize];
        u.cuenta_autenticada = Some(name);
        // D-645: el tiempo esperando el código del mail no cuenta para lo que sigue.
        u.counters.idle_count = 0;
        for i in 1..=num_pjs {
            let pj = leer.get_value("PJS", &format!("PJ{i}"));
            self.write_add_pj(ui, &pj, i);
            self.write_cara_lista(ui, &pj, i);
        }
        self.flush_buffer(ui);
        Ok(())
    }

    /// `WriteAddPj` (Protocol.bas:16845). Un error descarta el paquete: falta ese personaje en la lista.
    pub fn write_add_pj(&mut self, ui: i16, name_user: &str, index: u8) {
        match self.build_add_pj(name_user, index) {
            Ok(p) => self.write(ui, &p),
            Err(e) => tracing::warn!("WriteAddPj({name_user}): {e}: no se ve en su cuenta"),
        }
    }

    fn build_add_pj(&self, name_user: &str, index: u8) -> VbResult<ServerPacket> {
        let leer =
            IniReader::load(&self.paths.charfile(name_user)).map_err(|_| VbError::FileNotFound)?;
        let g = |s: &str, k: &str| val(&leer.get_value(s, k));
        let head = cint(g("INIT", "Head"))?;
        let mut body = cint(g("INIT", "Body"))?;
        if ao_protocol::cuerpos::es_montura(body) {
            body = CharFile::load_from(&leer).map_or(body, |c| self.cuerpo_a_pie(&c));
        }
        // P-329: un dibujo que no entra en el byte se muestra sin él; antes faltaba el personaje entero.
        let byte = |k: &str| u8::try_from(g("INIT", k) as i64).unwrap_or(0);
        let (casco, weapon, shield) = (byte("Casco"), byte("Arma"), byte("Escudo"));
        let nivel = cbyte(g("STATS", "ELV"))?;
        let asd2 = cint(val(&read_field(
            1,
            &leer.get_value("INIT", "Position"),
            b'-',
        )))?;
        let clase = cbyte(g("INIT", "CLASE"))?;
        let color = self.user_type_color_acc(name_user)?;
        Ok(ServerPacket::AddPJ {
            index,
            name_user: name_user.to_string(),
            head,
            body,
            casco,
            weapon,
            shield,
            nivel,
            asd2,
            clase,
            color,
        })
    }

    /// `UserTypeColorAcc` (Modulo_UsUaRiOs.bas:1757). `CByte(GetVar(...))` da error 13 si
    /// la clave falta.
    pub fn user_type_color_acc(&self, name_user: &str) -> VbResult<u8> {
        let path = self.paths.charfile(name_user);
        if !path.exists() {
            return Ok(1);
        }
        let f = vb6compat::ini::ProfileFile::load(&path);
        let g = |k: &str| cbyte_str(&f.get("FACCIONES", k));
        let armada = g("EjercitoReal")?;
        let caos = g("EjercitoCaos")?;
        let mili = g("EjercitoMili")?;
        let impe = g("Ciudadano")?;
        let repu = g("Republicano")?;
        let renegado = g("Renegado")?;
        Ok(if renegado == 1 {
            1
        } else if armada == 1 || impe == 1 {
            2
        } else if caos == 1 {
            3
        } else if mili == 1 || repu == 1 {
            4
        } else {
            1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_validos_como_vb() {
        // TCP.bas:214
        assert!(ascii_validos("Pepe Argento"));
        assert!(!ascii_validos("pepe1"));
        assert!(!ascii_validos("ñandu"));
        assert!(ascii_validos(""));
    }

    #[test]
    fn precio_venta() {
        // Comercio.bas:286: Valor / 3 como Single.
        assert_eq!(sale_price(10), (10.0f64 / 3.0) as f32);
        assert_eq!(rgb(232, 225, 0), 0x00E1E8);
    }
}
