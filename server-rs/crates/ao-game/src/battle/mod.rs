//! Modo Battlemap (PvP a nivel máximo con personajes aparte), D-482 en adelante. No existe en
//! el VB6. Diseño: `docs-migracion/PLAN-BATTLEMAP.md`.
//!
//! Corre en un **segundo proceso** del mismo `ao-server` con `[battle] activo = true`: ahí
//! `World::battle` es `Some` y todo lo de este módulo se enciende. En el mundo es `None` y cada
//! gancho de los archivos compartidos vuelve sin hacer nada.
//!
//! Las monedas son el oro del personaje (`stats.gld`) del proceso del battle.

pub mod abuso;
pub mod adornos;
pub mod bandos;
pub mod base;
pub mod clanes;
pub mod cobros;
pub mod cola;
pub mod coliseo;
pub mod creacion;
mod criaturas;
pub mod cuenta;
pub mod desafios;
pub mod emparejar;
pub mod eventos;
pub mod gm;
pub mod marca;
pub mod monedas;
pub mod objetivos;
pub mod pagos;
pub mod partidas;
pub mod permitido;
pub mod poder;
pub mod ranking;
pub mod stats;
pub mod temporada;
pub mod semana;
pub mod tienda;
pub mod torneo;

use crate::world::{GameOptions, World};
use ao_data::battle::BattleDat;
use ao_data::paths::DataPaths;
use ao_protocol::battle::Modo;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// Poción azul: sólo le sirve a quien tiene maná.
pub const POCION_AZUL: i16 = 37;

/// `[battle]` de `battle.toml`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opciones {
    /// Carpeta de guardado del mundo (cuentas y personajes). Sólo se lee.
    pub mundo: PathBuf,
    /// Personajes de batalla por cuenta.
    pub max_personajes: u8,
    /// Matar a alguien de la misma IP o cuenta no paga ni cuenta.
    pub misma_ip_cuenta: bool,
    /// Un solo personaje conectado por IP.
    pub un_personaje_por_ip: bool,
    /// IPs a las que no se les controla ninguna de las dos (un ciber conocido, la casa de un GM).
    pub ip_sin_control: Vec<String>,
    /// Versión mínima del saludo del cliente nuevo.
    pub cliente_minimo: u8,
    /// Página pública `/ranking` en el puerto del battle.
    pub ranking_web: bool,
}

/// Lo que el battle sabe de un personaje mientras el proceso corre. Se guarda por nombre (en
/// mayúsculas) y no por `UserIndex` para que salir y volver a entrar no reinicie nada.
#[derive(Debug, Clone, Default)]
pub struct Jugador {
    /// Quién es, para el ranking.
    pub ficha: ranking::Ficha,
    /// Objetos que hay que ponerle en cuanto esté vivo y adentro: el kit del recién creado o lo
    /// que llevaba puesto al morir.
    pub por_equipar: Vec<i16>,
    /// Cuándo entró al Coliseo y si todavía no atacó (protección al aparecer).
    pub aparecio: Option<u32>,
    pub protegido: bool,
    /// Cuándo murió, mientras es un fantasma.
    pub fantasma: Option<u32>,
    /// Lo último que se le dijo de cuántos hay en la arena (D-567).
    pub otros: i16,
    /// Quién le pegó en esta vida, para saber de quién es la muerte y las asistencias.
    pub danos: Vec<Dano>,
    /// El último que lo lastimó (en mayúsculas): curarlo él mismo no cuenta como curación.
    pub hirio: String,
    /// Quién lo curó o le sacó la parálisis, y cuándo.
    pub ayudas: Vec<(String, u32)>,
    /// El que le dio el golpe final (`ActStats`), hasta que `UserDie` lo cobra.
    pub mato: Option<String>,
    /// El último que lo mató y cuándo, para la venganza.
    pub ultimo_asesino: Option<(String, u32)>,
    /// Por quiénes cobró hace poco (rendimiento por repetir víctima).
    pub victimas: Vec<Victima>,
    /// Con quiénes se turnó para morir y qué día: entre ellos no se cobra.
    pub marcados: Vec<(String, i32)>,
    /// Lo que hizo desde que entró a pelear.
    pub vida: abuso::Vida,
    /// Última vez que se movió o atacó, y última que hizo algo.
    pub se_movio: Option<u32>,
    pub actuo: Option<u32>,
    /// Día y cuántas veces volvió a la base por ausente.
    pub ausente: (i32, i32),
    /// Cuándo hizo cada denuncia de la última hora.
    pub denuncias: Vec<u32>,
    /// Hasta cuándo no puede anotarse en una cola, por abandonar (D-510).
    pub pena_cola: Option<u32>,
    /// Con quiénes jugó arenas: rival, modo, día y cuántas.
    pub rivales: Vec<(String, Modo, i32, i32)>,
    /// Lo que sigue se guarda en `[BATTLE]` del charfile. `cargado`: ya se leyó.
    pub cargado: bool,
    /// Muertes seguidas sin morir.
    pub racha: i32,
    /// Al entrar se le cambiaron los atributos y todavía no se le avisó (D-571).
    pub atributos_nuevos: bool,
    /// Un GM lo congeló: juega, pero no gana monedas ni aparece en el ranking.
    pub congelado: bool,
    /// Último día en el que un GM no lo deja jugar arenas.
    pub vetado: i32,
    /// Monedas que se le deben, porque no estaba conectado, y lo que pagó por el torneo que está
    /// jugando (D-519).
    pub por_cobrar: Vec<cobros::Cobro>,
    pub inscripcion: i32,
    /// Títulos y colores del nombre (D-516).
    pub adornos: adornos::Adornos,
    /// Su bando de la temporada y lo que aportó (D-521).
    pub bando: bandos::Bando,
    /// Lo que aportó a su clan (D-522).
    pub clan_aporte: bandos::Aporte,
    /// Estadísticas (`stats.rs`).
    pub registro: stats::Registro,
    /// Día del battle al que corresponde `monedas_dia`.
    pub dia: i32,
    pub monedas_dia: i32,
}

/// Una muerte o asistencia cobrada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Victima {
    pub quien: String,
    pub cuando: u32,
    pub asistencia: bool,
    /// Casi no se defendió (`abuso.rs`).
    pub floja: bool,
}

/// Un golpe recibido de otro jugador.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dano {
    pub quien: String,
    pub cuanto: i32,
    pub cuando: u32,
}

/// Estado del modo Battlemap.
pub struct Battle {
    pub opciones: Opciones,
    pub datos: Arc<BattleDat>,
    /// Archivos del mundo (cuentas y charfiles), sólo lectura.
    pub mundo: DataPaths,
    pub jugadores: HashMap<String, Jugador>,
    /// Día en que ya hubo primera sangre.
    pub primera_sangre: i32,
    /// La temporada en curso y las fotos de las que ya terminaron (D-515).
    pub temporada: temporada::Temporada,
    pub pasadas: Vec<Arc<ranking::Foto>>,
    /// Colas y partidas de las arenas y de los equipos (D-510).
    pub colas: cola::Colas,
    pub partidas: Vec<partidas::Partida>,
    pub ultima_partida: u32,
    /// El evento anunciado, y cuándo empezaba el último del horario que se anunció (D-517).
    pub evento: Option<eventos::Evento>,
    pub ultimo_evento: i64,
    /// El torneo anunciado, en juego o el último que se jugó, y cuándo empezaba el último del horario
    /// que se anunció (D-519).
    pub torneo: Option<torneo::Torneo>,
    pub ultimo_torneo: i64,
    /// La última semana que se cerró (D-520); 0 = todavía ninguna.
    pub semana_cerrada: i32,
    /// Cómo va la guerra de bandos, sin lo que aportó cada uno (D-521).
    pub guerra: bandos::Guerra,
    /// Los clanes, con sus desafíos (D-522).
    pub clanes: clanes::Clanes,
}

/// Opciones del mundo que no van en el battle (PLAN-BATTLEMAP 3.5). `battle.toml` también las
/// trae apagadas; esto cubre un archivo editado a mano al que le quede alguna prendida.
pub fn apagar_opciones(o: &mut GameOptions) {
    // Facciones, alineación y todo lo que depende de la ciudad.
    o.alineacion = false;
    o.ciudades_faccion = false;
    o.sacerdotes_faccion = false;
    o.comerciantes_faccion = false;
    o.pasajes_faccion = false;
    o.hogar_por_faccion = false;
    o.hogar_sacerdote = false;
    o.hogar_muerto_regresa = false;
    o.newbie_a_su_ciudad = false;
    o.armaduras_faccion_venta = false;
    o.guardias_defensores = false;
    o.guardias_matables = false;
    o.invasiones = false;
    o.ayuda_por_bando = false;
    o.rangos_faccion_v2 = false; // D-465: méritos, ascensos e insignias
    // Los clanes del battle son otros (D-522): acá no hay Maestre, bóveda ni sede (D-530).
    o.clanes_con_roles = false;
    o.clanes_de_faccion = false; // D-612
    // Economía del mundo.
    o.correo = false;
    o.subastas = false;
    o.casa_subastas = false;
    o.transferir_oro = false;
    o.timbero_apuestas = false;
    o.buscados = false;
    o.quests = false;
    // Otras peleas y compañía.
    o.arenas_duelo = false;
    o.retos = false;
    o.torneos = false;
    o.casamiento = false;
    o.familiares = false;
    // Viajes.
    o.portal_planar = false;
    o.hechizo_materializar = false;
    o.navegacion_automatica = false;
    o.pasaje_viaje_directo = false;
    // La contraseña es la del mundo: se recupera allá.
    o.recuperar_cuenta = false;
    // Todos tienen el nivel máximo.
    o.ventaja_nivel_pct = 0;
    // La cuenta se comprueba siempre en la misma conexión y sin puertas traseras.
    o.login_estricto = true;
    o.beta_packet = false;
    o.nombres_battle = None;
}

impl Battle {
    /// Lo que se sabe de `nombre` (se crea si es la primera vez).
    pub fn jugador(&mut self, nombre: &str) -> &mut Jugador {
        self.jugadores.entry(nombre.to_uppercase()).or_default()
    }
}

impl World {
    /// Enciende el battle en un mundo recién creado (`build_world`).
    pub fn battle_iniciar(&mut self, opciones: Opciones, datos: BattleDat) {
        tracing::info!(
            "Modo Battlemap: base en el mapa {}, coliseo en el mapa {}, cuentas de {}",
            datos.base_mapa,
            datos.coliseo.mapa,
            opciones.mundo.display()
        );
        self.battle = Some(Box::new(Battle {
            mundo: DataPaths::new(&opciones.mundo, &opciones.mundo),
            opciones,
            datos: Arc::new(datos),
            jugadores: HashMap::new(),
            primera_sangre: 0,
            temporada: Default::default(),
            pasadas: Vec::new(),
            colas: Default::default(),
            partidas: Vec::new(),
            ultima_partida: 0,
            evento: None,
            ultimo_evento: 0,
            torneo: None,
            ultimo_torneo: 0,
            semana_cerrada: 0,
            guerra: Default::default(),
            clanes: Default::default(),
        }));
        self.battle_leer_temporada();
        self.battle_leer_semana();
        self.battle_leer_guerra();
        self.battle_leer_clanes();
        self.battle_leer_primera_sangre();
        self.battle_cargar_ranking();
    }

    /// Lo que se sabe del personaje conectado en `ui` (`None` en el mundo).
    pub(crate) fn battle_jugador(&mut self, ui: i16) -> Option<&mut Jugador> {
        let nombre = &self.users[ui as usize].name;
        self.battle.as_mut().map(|b| b.jugador(nombre))
    }

    /// ¿Este proceso es el modo Battlemap?
    pub fn en_battle(&self) -> bool {
        self.battle.is_some()
    }
}
