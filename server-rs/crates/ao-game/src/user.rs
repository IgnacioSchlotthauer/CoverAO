//! Tipo `User` y sus sub-tipos (Declares.bas:686-1234), con los tipos VB6 originales:
//! `Integer`=i16, `Long`=i32, `Byte`=u8, `Boolean`=bool, `Double`=f64.
//!
//! Los arrays VB con base 1 se guardan como arrays Rust con base 0; los accesos por índice
//! VB se hacen con los helpers `slot()`/`slot_mut()` que devuelven error 9 fuera de rango.

use crate::areas::AreaInfo;
use ao_data::consts::{
    ranura_equipo, FLAGORO_NUEVO, INVENTARIO_SLOTS_TOTAL, MAXMASCOTAS, MAXUSERHECHIZOS,
    BOVEDA_SLOTS_TOTAL, MAX_BANCOINVENTORY_SLOTS, MAX_INVENTORY_SLOTS, NUMATRIBUTOS, NUMSKILLS,
};
use ao_data::maps::WorldPos;
use ao_protocol::ByteQueue;
use vb6compat::{VbError, VbResult};

/// `UserObj` (Declares.bas:686).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UserObj {
    pub obj_index: i16,
    pub amount: i16,
    pub equipped: u8,
    pub prob_tirar: u8,
}

/// `Inventario` (Declares.bas:693).
///
/// D-439: `object` tiene las 43 casillas físicas (`INVENTARIO_SLOTS_TOTAL`): 1..=25 las del VB6,
/// 26..=36 las del inventario 6×6 del cliente nuevo y 37..=43 las ranuras de equipo
/// ([`ranura_equipo`]). Qué casillas ve y usa la conexión lo dicen [`max_slots`](Self::max_slots)
/// y [`con_equipo`](Self::con_equipo) (25 y `false` como el VB6 salvo con el cliente nuevo y las
/// opciones `inventario_6x6` / `ranuras_equipo`). Las demás quedan guardadas sin tocar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventario {
    pub object: [UserObj; INVENTARIO_SLOTS_TOTAL as usize],
    /// D-439: casillas del inventario que usa esta conexión (25 o 36).
    pub max_slots: u8,
    /// D-439: la conexión tiene las ranuras de equipo 37..=43.
    pub con_equipo: bool,
    pub weapon_eqp_obj_index: i16,
    pub weapon_eqp_slot: u8,
    pub nudi_eqp_slot: u8,
    pub nudi_eqp_index: i16,
    pub armour_eqp_obj_index: i16,
    pub armour_eqp_slot: u8,
    pub escudo_eqp_obj_index: i16,
    pub escudo_eqp_slot: u8,
    pub casco_eqp_obj_index: i16,
    pub casco_eqp_slot: u8,
    pub municion_eqp_obj_index: i16,
    pub municion_eqp_slot: u8,
    pub montura_obj_index: i16,
    pub montura_slot: u8,
    pub anillo_eqp_obj_index: i16,
    pub anillo_eqp_slot: u8,
    /// D-505: lo que el anillo puesto sumó: (`EfectoMagico` 2 o 3, atributo o skill, cuánto).
    pub anillo_bonus: (u8, u8, u8),
    pub barco_obj_index: i16,
    pub barco_slot: u8,
    pub nro_items: i16,
}

impl Default for Inventario {
    fn default() -> Self {
        Self {
            object: [UserObj::default(); INVENTARIO_SLOTS_TOTAL as usize],
            max_slots: MAX_INVENTORY_SLOTS,
            con_equipo: false,
            weapon_eqp_obj_index: 0,
            weapon_eqp_slot: 0,
            nudi_eqp_slot: 0,
            nudi_eqp_index: 0,
            armour_eqp_obj_index: 0,
            armour_eqp_slot: 0,
            escudo_eqp_obj_index: 0,
            escudo_eqp_slot: 0,
            casco_eqp_obj_index: 0,
            casco_eqp_slot: 0,
            municion_eqp_obj_index: 0,
            municion_eqp_slot: 0,
            montura_obj_index: 0,
            montura_slot: 0,
            anillo_eqp_obj_index: 0,
            anillo_eqp_slot: 0,
            anillo_bonus: (0, 0, 0),
            barco_obj_index: 0,
            barco_slot: 0,
            nro_items: 0,
        }
    }
}

impl Inventario {
    /// D-439: ¿la conexión ve y usa la casilla `slot`? (1..=`max_slots` y, con las ranuras de
    /// equipo, 37..=43). Con las opciones apagadas o el `.exe` viejo: 1..=25, como el VB6.
    pub fn valido(&self, slot: i32) -> bool {
        (1..=self.max_slots as i32).contains(&slot)
            || (self.con_equipo
                && (ranura_equipo::PRIMERA as i32..=ranura_equipo::ULTIMA as i32).contains(&slot))
    }

    /// D-439: las casillas que usa la conexión, en orden (inventario y ranuras de equipo).
    pub fn slots_activos(&self) -> Vec<u8> {
        let mut v: Vec<u8> = (1..=self.max_slots).collect();
        if self.con_equipo {
            v.extend(ranura_equipo::PRIMERA..=ranura_equipo::ULTIMA);
        }
        v
    }

    /// D-439: ¿`slot` es una ranura de equipo?
    pub fn es_ranura(slot: u8) -> bool {
        (ranura_equipo::PRIMERA..=ranura_equipo::ULTIMA).contains(&slot)
    }

    /// D-439: el `FLAGORO` (oro en `Drop` y `UserCommerceOffer`) de esta conexión: 26 como el
    /// VB6 o [`FLAGORO_NUEVO`] con 36 casillas.
    pub fn flag_oro(&self) -> u8 {
        if self.max_slots > MAX_INVENTORY_SLOTS {
            FLAGORO_NUEVO
        } else {
            MAX_INVENTORY_SLOTS + 1
        }
    }

    /// `Invent.Object(slot)` (casillas de [`valido`](Self::valido), error 9 fuera de rango).
    pub fn slot(&self, slot: i32) -> VbResult<&UserObj> {
        if self.valido(slot) {
            Ok(&self.object[(slot - 1) as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }
    /// Versión mutable de [`slot`](Self::slot).
    pub fn slot_mut(&mut self, slot: i32) -> VbResult<&mut UserObj> {
        if self.valido(slot) {
            Ok(&mut self.object[(slot - 1) as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }
}

/// `BancoInventario` (Declares.bas:916).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BancoInventario {
    /// D-550: las 40 de siempre y las dos pestañas que se compran.
    pub object: [UserObj; BOVEDA_SLOTS_TOTAL as usize],
    pub nro_items: i16,
    /// Cuántas puede usar ahora: 40, 80 o 120 (el `.exe` viejo, siempre 40).
    pub max_slots: u8,
}

impl Default for BancoInventario {
    fn default() -> Self {
        Self {
            object: [UserObj::default(); BOVEDA_SLOTS_TOTAL as usize],
            nro_items: 0,
            max_slots: MAX_BANCOINVENTORY_SLOTS,
        }
    }
}

/// `Char` (Declares.bas:740).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Char {
    pub char_index: i16,
    pub head: i16,
    pub body: i16,
    pub particles: [i16; 15],
    pub weapon_anim: i16,
    pub shield_anim: i16,
    pub casco_anim: i16,
    pub fx: i16,
    pub loops: i16,
    /// `eHeading` (Long).
    pub heading: i32,
}

/// `UserStats` (Declares.bas:944).
#[derive(Debug, Clone, PartialEq)]
pub struct UserStats {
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
    pub max_ham: i16,
    pub min_ham: i16,
    pub max_agu: i16,
    pub min_agu: i16,
    pub def: i16,
    pub exp: f64,
    pub elv: u8,
    pub elu: i32,
    pub user_skills: [u8; NUMSKILLS as usize],
    pub user_atributos: [u8; NUMATRIBUTOS as usize],
    pub user_atributos_backup: [u8; NUMATRIBUTOS as usize],
    pub user_hechizos: [i16; MAXUSERHECHIZOS as usize],
    pub usuarios_matados: i32,
    pub criminales_matados: i32,
    pub npcs_muertos: i16,
    pub skill_pts: i16,
    /// D-512: técnica de caza aprendida (0 a 10).
    pub tecnica_caza: u8,
}

impl Default for UserStats {
    fn default() -> Self {
        Self {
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
            max_ham: 0,
            min_ham: 0,
            max_agu: 0,
            min_agu: 0,
            def: 0,
            exp: 0.0,
            elv: 0,
            elu: 0,
            user_skills: [0; NUMSKILLS as usize],
            user_atributos: [0; NUMATRIBUTOS as usize],
            user_atributos_backup: [0; NUMATRIBUTOS as usize],
            user_hechizos: [0; MAXUSERHECHIZOS as usize],
            usuarios_matados: 0,
            criminales_matados: 0,
            npcs_muertos: 0,
            skill_pts: 0,
            tecnica_caza: 0,
        }
    }
}

impl UserStats {
    /// `UserAtributos(i)`, i en 1..=5.
    pub fn atributo(&self, i: u8) -> u8 {
        self.user_atributos[(i - 1) as usize]
    }
    /// `UserSkills(i)`, i en 1..=27.
    pub fn skill(&self, i: u8) -> u8 {
        self.user_skills[(i - 1) as usize]
    }
    /// `UserHechizos(slot)` con chequeo de rango (error 9).
    pub fn hechizo(&self, slot: i32) -> VbResult<i16> {
        if (1..=MAXUSERHECHIZOS as i32).contains(&slot) {
            Ok(self.user_hechizos[(slot - 1) as usize])
        } else {
            Err(VbError::SubscriptOutOfRange)
        }
    }
}

/// `UserFlags` (Declares.bas:981).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UserFlags {
    /// D-425: tick (`get_tick_count`) del último golpe o hechizo dado o recibido, para la runa
    /// (`runa_cualquier_ciudad`: no se usa con combate en los últimos 10 s). `None` sin combate.
    pub ultimo_combate: Option<u32>,
    /// D-502: pergamino que nunca va a poder lanzar y del que ya se le avisó al comprarlo; si
    /// lo compra de nuevo se le vende (puede ser para otro).
    pub aviso_pergamino: i16,
    /// D-417: velocidad de caminata de `/VELOCIDAD` en centésimas (0 = normal, 100). Sólo staff;
    /// `ResetUserFlags` la vuelve a 0 al salir.
    pub velocidad_staff: i16,
    /// D-411: `GetTickCount` desde el que un golpe con nudillos puede volver a paralizarlo.
    pub golpe_paraliza_hasta: u32,
    /// D-523: protección por nivel, pausa entre parálisis y boleadoras.
    pub pelea: crate::pelea_bajos::Pelea,
    pub esta_empo: u8,
    pub muerto: u8,
    pub escondido: u8,
    pub comerciando: bool,
    pub user_logged: bool,
    pub meditando: bool,
    pub modo_combate: bool,
    pub descuento: String,
    pub hambre: u8,
    pub sed: u8,
    pub puede_moverse: u8,
    pub entrenando: u8,
    pub timer_lanzar_spell: i32,
    pub puede_trabajar: u8,
    pub resucitando: bool,
    /// D-078: lo está resucitando un sacerdote; `DarVida` le da la vida llena.
    pub resucitar_completo: bool,
    /// D-623: tic desde el que un sacerdote lo puede volver a curar.
    pub sacerdote_desde: u32,
    pub envenenado: u8,
    pub paralizado: u8,
    pub inmovilizado: u8,
    pub estupidez: u8,
    pub ceguera: u8,
    pub invisible: u8,
    /// D-426: la invisibilidad actual es la arcana de los magos (`InvisibilidadArcana`): dura
    /// el doble y no se rompe al lanzar hechizos. Sólo vale con `invisible == 1`.
    pub invisible_arcana: bool,
    pub maldicion: u8,
    pub bendicion: u8,
    pub oculto: u8,
    pub desnudo: u8,
    pub descansar: bool,
    pub hechizo: i16,
    pub tomo_pocion: bool,
    pub tipo_pocion: u8,
    pub vuela: u8,
    pub navegando: u8,
    pub montando: u8,
    pub seguro: bool,
    pub seguro_resu: bool,
    pub duracion_efecto: i32,
    /// D-261: defensa de un hechizo `SubeTipo` (positiva o negativa) y cuántos ciclos le quedan.
    pub def_hechizo: i16,
    pub def_hechizo_cont: i32,
    /// D-453: resistencia mágica de un hechizo (`ResistenciaMagica`) y cuántos ciclos le quedan.
    pub rm_hechizo: i16,
    pub rm_hechizo_cont: i32,
    pub target_npc: i16,
    pub target_npc_tipo: i32,
    pub npc_inv: i16,
    pub ban: u8,
    pub administrative_ban: u8,
    pub target_user: i16,
    pub target_obj: i16,
    pub target_obj_map: i16,
    pub target_obj_x: i16,
    pub target_obj_y: i16,
    pub target_map: i16,
    pub target_x: i16,
    pub target_y: i16,
    pub target_obj_inv_index: i16,
    pub target_obj_inv_slot: i16,
    pub atacado_por_npc: i16,
    pub atacado_por_user: i16,
    pub npc_atacado: i16,
    pub stats_changed: u8,
    /// `PlayerType` (Long, bitmask).
    pub privilegios: i32,
    pub val_co_de: i16,
    pub last_crim_matado: String,
    pub last_ciud_matado: String,
    pub old_body: i16,
    pub old_head: i16,
    pub admin_invisible: u8,
    pub admin_perseguible: bool,
    pub chat_color: i32,
    pub md5_reportado: String,
    pub times_walk: i32,
    pub start_walk: i32,
    pub count_sh: i32,
    pub ultimo_mensaje: u8,
    /// Tick del último aviso de trabajo sin resultado (D-110, `avisos_trabajo`).
    pub ultimo_mensaje_t: i32,
    pub en_duelo: u8,
    pub en_death: u8,
    /// Tick del primer `/RETIRAR` a renegado, a la espera de la confirmación (D-094). 0 = no hay.
    pub retirar_pedido: i32,
    pub no_actualizado: bool,
    pub silenciado: u8,
    pub centinela_ok: bool,
    /// D-145: transformado por un hechizo `Metamorfosis`; `meta_char` es el aspecto de antes
    /// (para volver y para guardar el personaje con su cuerpo de verdad).
    pub metamorfosis: u8,
    pub meta_char: Option<Char>,
}

/// `UserCounters` (Declares.bas:1084).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UserCounters {
    pub idle_count: i32,
    pub attack_counter: i16,
    pub hp_counter: i16,
    pub sta_counter: i16,
    pub frio: i16,
    pub lava: i16,
    pub com_counter: i16,
    pub agua_counter: i16,
    pub veneno: i16,
    pub paralisis: i16,
    pub ceguera: i16,
    /// D-536: segundos que le quedan de veneno fuerte (`zonas.rs`).
    pub veneno_fuerte: i16,
    pub estupidez: i16,
    pub invisibilidad: i16,
    pub tiempo_oculto: i16,
    pub mimetismo: i16,
    pub piquete_c: i32,
    pub pena: i32,
    pub send_map_counter: WorldPos,
    pub saliendo: bool,
    pub salir: i16,
    pub intervalo_meditar: i32,
    pub b_puede_meditar: bool,
    pub intervalo_revive: i32,
    pub timer_lanzar_spell: i32,
    pub timer_puede_atacar: i32,
    pub timer_puede_usar_arco: i32,
    pub timer_puede_trabajar: i32,
    pub timer_usar: i32,
    /// D-361: `tactual()` de la última poción tomada (`IntervaloPociones`).
    pub timer_pocion: i32,
    pub timer_magia_golpe: i32,
    pub timer_golpe_magia: i32,
    pub timer_golpe_usar: i32,
    pub trabajando: i32,
    pub ocultando: i32,
    pub failed_usage_attempts: i32,
    /// `tactual()` del último aviso de "estás invadiendo" de los guardias defensores (D-120).
    pub aviso_guardias: i32,
    /// D-145: pasos del timer con la metamorfosis puesta (dura `IntervaloInvisible * 2`).
    pub metamorfosis: i32,
    /// D-285: crédito en ms del control de velocidad de caminata y `tactual()` del último paso.
    pub paso_credito: i32,
    pub paso_ultimo: i32,
    /// `tactual()` del último "no sabés usar tu barco" al caminar hacia el agua (D-290).
    pub aviso_barco: i32,
    /// D-540 (`trabajo_continuo.rs`): `get_tick_count()` del último intento de trabajo, si se quedó sin energía y
    /// descansa para seguir, las milésimas de energía pendientes y si ya se avisó que no lleva comida.
    pub trabajo: Option<u32>,
    pub trabajo_descansa: bool,
    pub trabajo_resto: i32,
    pub trabajo_sin_comida: bool,
}

/// `tFacciones` (Declares.bas:1134).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Facciones {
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

/// `tCOmercioUsuario` (mdlCOmercioConUsuario.bas:28).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ComercioUsuario {
    pub dest_usu: i16,
    pub dest_nick: String,
    pub objeto: i16,
    /// D-645: qué objeto era al ofrecerlo; si en la casilla hay otro, no hay trato.
    pub obj_index: i16,
    pub cant: i32,
    pub acepto: bool,
}

/// `User` (Declares.bas:1156) más el estado de conexión de `wskapiAO`.
#[derive(Debug, Clone)]
pub struct User {
    pub name: String,
    pub id: i32,
    pub account: String,
    pub show_name: bool,
    pub ch: Char,
    pub orig_char: Char,
    pub desc: Option<String>,
    pub desc_rm: String,
    /// `eClass`, `eRaza`, `eGenero`, `eCiudad` (Long).
    pub clase: i32,
    pub raza: i32,
    pub genero: i32,
    pub email: Option<String>,
    pub hogar: i32,
    pub invent: Inventario,
    pub pos: WorldPos,
    pub aux_pos: WorldPos,
    /// D-530: desde dónde entró a la sede de su clan.
    pub volver_de_sede: WorldPos,
    pub conn_id_valida: bool,
    /// Socket (en Rust: id de conexión de la capa de red); -1 = libre.
    pub conn_id: i32,
    pub banco_invent: BancoInventario,
    pub counters: UserCounters,
    pub mascotas_index: [i16; MAXMASCOTAS as usize],
    pub mascotas_type: [i16; MAXMASCOTAS as usize],
    pub nro_mascotas: i16,
    pub stats: UserStats,
    pub flags: UserFlags,
    pub faccion: Facciones,
    /// D-465: méritos y servicio en los ejércitos.
    pub carrera: ao_data::charfile::CarreraFaccion,
    /// D-565: movimientos del mercado que ya están en la bóveda.
    pub mercado: String,
    pub ip: String,
    pub com_usu: ComercioUsuario,
    pub empo_cont: u8,
    pub guild_index: i16,
    pub fundando_guild_alineacion: i32,
    pub escuche_clan: i16,
    pub party_index: i16,
    pub party_solicitud: i16,
    pub key_crypt: i16,
    pub areas_info: AreaInfo,
    pub outgoing_data: ByteQueue,
    pub incoming_data: ByteQueue,
    /// Cuenta autenticada con contraseña en esta conexión (sólo para `login_estricto`,
    /// MIGRATION_LOG D-020). El VB6 no tiene este campo.
    pub cuenta_autenticada: Option<String>,
    /// D-547: su contraseña se está comprobando en el hilo de `claves`; lo que mande espera.
    pub esperando_clave: bool,
    /// D-561: el código por mail que se le está pidiendo, y el que escribió junto con la contraseña.
    pub codigo: Option<crate::codigos::Pedido>,
    pub codigo_dado: Option<String>,
    /// D-549: el reto que se le mandó con la clave del servidor.
    pub reto: Option<ao_protocol::sellado::Reto>,
    /// La conexión se presentó como el cliente nuevo (`ao-client`) con el saludo
    /// `ao_protocol::ID_HOLA_CLIENTE_NUEVO`: usa la numeración del fuente aunque
    /// `cliente_sin_hogar` esté activo y recibe `CharParticleCreate` en el formato que lee.
    /// El VB6 no tiene este campo.
    pub cliente_nuevo: bool,
    /// Versión que mandó el cliente nuevo en el saludo (0 si no saludó). Decide qué paquetes
    /// de `ao_protocol::extra` puede recibir.
    pub cliente_nuevo_version: u8,
    /// D-531: clave del chat de voz de esta sesión (0: no tiene) y los que no quiere oír.
    pub voz_token: u64,
    pub voz_callados: Vec<String>,
    /// D-439: el último `EquipItem` pasó lo de la casilla `.0` a la ranura `.1` (en el tick
    /// `.2`): el `UseItem` del doble clic sobre `.0` usa la ranura.
    pub redir_uso: Option<(u8, u8, u32)>,
    /// C-195: familiar (tipo, nombre) elegido en la pantalla de crear personaje del cliente
    /// nuevo, a la espera del `LoginNewChar`. El VB6 no tiene este campo.
    pub familiar_inicial: Option<(i16, String)>,
    /// Última lista de `PosicionesParty` que se le mandó (`None`: nunca), para no repetirla
    /// si nada cambió (D-112).
    pub posiciones_party_enviadas: Option<Vec<ao_protocol::MiembroParty>>,
    /// Invitaciones al grupo (D-584).
    pub grupo: crate::grupo::GrupoUsuario,
    /// D-585: las listas de compras del Proveedor.
    pub compras: Vec<crate::compras::Lista>,
    /// D-175..D-179: estado del chat global, del correo abierto y de los retos.
    pub social: crate::sociales::EstadoSocial,
    /// D-190: misiones aceptadas y cobradas (`[QUESTS]` del charfile).
    pub quests: crate::quests::EstadoQuests,
    /// D-562: dónde va del tutorial guiado; `None` = no lo tiene.
    pub tutorial: Option<crate::tutorial::EstadoTutorial>,
    /// D-350: familiar de la clase (`[FAMILIAR]` del charfile).
    pub familiar: crate::familiares::Familiar,
    /// D-550: aspectos de la tienda (`[ASPECTOS]` del charfile).
    pub premium: crate::premium::EstadoPremium,
    /// D-553: la cara propia.
    pub cara: crate::caras::EstadoCara,
    /// D-602: la pestaña de la bóveda que está viendo (desde 0). `None`: el cliente no la dice y se deposita donde haya lugar.
    pub boveda_pestania: Option<u8>,
    /// D-591 y D-604: los últimos efectos de fondo que se avisaron, el del arma y el del colgante.
    pub brillo_enviado: [ao_protocol::brillo::Brillo; 2],
    /// D-642: la ropa y su skin que se avisaron de cuando va montado.
    pub jinete_enviado: (i16, i16),
    /// D-644: la velocidad del arma con la que se le avisó cada cuánto pega, lanza y tira.
    pub velocidad_enviada: (f64, f64, f64),
    /// D-554: la foto con la que la está haciendo.
    pub foto: crate::fotos::EstadoFoto,
    /// D-430: invocación en curso, esperas y criaturas invocadas (no se guarda).
    pub invocacion: crate::invocaciones::EstadoInvocaciones,
    /// D-627: la habilidad que tiene activa y las esperas.
    pub habilidades: crate::habilidades::EstadoHabilidades,
}

impl Default for User {
    fn default() -> Self {
        Self {
            name: String::new(),
            id: 0,
            account: String::new(),
            show_name: false,
            ch: Char::default(),
            orig_char: Char::default(),
            desc: None,
            desc_rm: String::new(),
            clase: 0,
            raza: 0,
            genero: 0,
            email: None,
            hogar: 0,
            invent: Inventario::default(),
            pos: WorldPos::default(),
            aux_pos: WorldPos::default(),
            volver_de_sede: WorldPos::default(),
            conn_id_valida: false,
            conn_id: -1,
            banco_invent: BancoInventario::default(),
            counters: UserCounters::default(),
            mascotas_index: [0; MAXMASCOTAS as usize],
            mascotas_type: [0; MAXMASCOTAS as usize],
            nro_mascotas: 0,
            stats: UserStats::default(),
            flags: UserFlags::default(),
            faccion: Facciones::default(),
            carrera: Default::default(),
            mercado: String::new(),
            ip: String::new(),
            com_usu: ComercioUsuario::default(),
            empo_cont: 0,
            guild_index: 0,
            fundando_guild_alineacion: 0,
            escuche_clan: 0,
            party_index: 0,
            party_solicitud: 0,
            key_crypt: 0,
            areas_info: AreaInfo::default(),
            outgoing_data: ByteQueue::new(),
            incoming_data: ByteQueue::new(),
            cuenta_autenticada: None,
            esperando_clave: false,
            codigo: None,
            codigo_dado: None,
            reto: None,
            cliente_nuevo: false,
            cliente_nuevo_version: 0,
            voz_token: 0,
            voz_callados: Vec::new(),
            redir_uso: None,
            familiar_inicial: None,
            posiciones_party_enviadas: None,
            grupo: Default::default(),
            compras: Default::default(),
            social: Default::default(),
            quests: Default::default(),
            tutorial: None,
            familiar: Default::default(),
            premium: Default::default(),
            cara: Default::default(),
            boveda_pestania: None,
            brillo_enviado: Default::default(),
            jinete_enviado: (0, 0),
            velocidad_enviada: (1.0, 1.0, 1.0),
            foto: Default::default(),
            invocacion: Default::default(),
            habilidades: Default::default(),
        }
    }
}
