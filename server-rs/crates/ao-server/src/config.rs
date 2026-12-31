//! Configuración propia del servidor Rust (`server.toml`).
//!
//! Los parámetros de juego (intervalos, MaxUsers, GMs, etc.) se leen de `Server.ini` original
//! dentro de `data_dir`, como el VB6. Este archivo sólo agrega lo que el VB6 no tenía (ruta de
//! datos, dirección de escucha, logs) y overrides opcionales.

use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Configuración completa.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Ruta a la carpeta `Servidor/` original de CoverAO (datos sin modificar).
    pub data_dir: PathBuf,
    /// Carpeta donde se escriben charfiles, cuentas, clanes, logs y backups. Si se omite se usa
    /// `data_dir` (igual que el VB6, que escribía sobre su propia carpeta).
    #[serde(default)]
    pub save_dir: Option<PathBuf>,
    /// Red.
    #[serde(default)]
    pub network: Network,
    /// Logs.
    #[serde(default)]
    pub log: Log,
    /// Compatibilidad con comportamientos dudosos del original (ver MIGRATION_LOG D-007).
    #[serde(default)]
    pub compat: Compat,
    /// Overrides de `[INTERVALOS]` de Server.ini (clave igual a la del .ini, valor en las mismas
    /// unidades). Vacío = usar Server.ini tal cual.
    #[serde(default)]
    pub intervals: BTreeMap<String, i64>,
    /// Actualizaciones del cliente servidas por HTTP en el puerto del juego.
    #[serde(default)]
    pub actualizaciones: Actualizaciones,
    /// Herramientas de administración (D-449): panel de estado.
    #[serde(default)]
    pub admin: Admin,
    /// Chat de voz por cercanía (D-531).
    #[serde(default)]
    pub voz: Voz,
    /// La tienda por créditos (D-550).
    #[serde(default)]
    pub premium: Premium,
    #[serde(default)]
    pub mercado: Mercado,
    /// Modo Battlemap (D-482). Apagado por defecto: el mundo no cambia en nada.
    #[serde(default)]
    pub battle: Battle,
}

/// `[voz]` (opcional): chat de voz por cercanía (D-531), por UDP en el mismo número de puerto del
/// juego. Mientras el firewall no deje pasar ese puerto UDP, nadie se conecta a la voz y lo demás
/// anda igual (`deploy/VOZ.md`).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Voz {
    pub activo: bool,
    /// A cuántos tiles se oye susurrar, hablar y gritar.
    pub alcances: [u8; 3],
    /// Cuántas voces oye cada uno a la vez, como mucho (las más cercanas).
    pub max_voces: u8,
}

impl Default for Voz {
    fn default() -> Self {
        Self {
            activo: true,
            alcances: ao_protocol::voz::ALCANCES,
            max_voces: ao_protocol::voz::MAX_VOCES,
        }
    }
}

/// `[premium]` (opcional): la Tienda Legión (D-550), que vende apariencia y comodidad por créditos.
/// Qué vende y a cuánto está en `Dat/Tienda.dat`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Premium {
    /// `false`: la tienda no existe y todos se ven con su equipo. Lo comprado no se pierde.
    pub activo: bool,
    /// Créditos que un GM puede dar por día antes de que se le avise al resto del staff (0: nunca).
    pub tope_diario_staff: i64,
    /// D-663: el Cofre de la Legión, que trae un premio al azar (`Dat/Cofres.dat`). `false`: no se abren ni se juntan fragmentos; lo ganado
    /// queda guardado.
    pub cofres: bool,
    /// Se paga sólo con créditos de regalo, no con los comprados con plata.
    pub cofres_solo_regalo: bool,
}

impl Default for Premium {
    fn default() -> Self {
        Self { activo: true, tope_diario_staff: 5000, cofres: true, cofres_solo_regalo: true }
    }
}

/// `[mercado]` (opcional): las ventas entre jugadores desde la página de la cuenta (D-565). Usa el libro de
/// créditos, así que con `[premium] activo = false` tampoco anda.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct Mercado {
    /// `false`: no se publica ni se reserva, y lo que nadie reservó vuelve a su dueño. Las ventas ya pagadas se
    /// terminan igual.
    pub activo: bool,
    /// Créditos por publicar. Si no se vende, vuelven.
    pub comision: i64,
    /// Publicaciones abiertas por cuenta.
    pub por_cuenta: usize,
    /// D-566: vender personajes enteros. `false`: no se publica ninguno más; los que están en venta siguen.
    pub personajes: bool,
    /// Créditos por poner en venta un personaje. Si no se vende, vuelven.
    pub comision_personaje: i64,
    /// Desde qué nivel se puede vender.
    pub nivel_personaje: u8,
    /// Días que tienen que pasar para vender uno que se compró.
    pub reventa_dias: i64,
    /// Días sin poder usarlo después de confirmar o cambiar el mail de la cuenta. Antes de que haya plata de
    /// verdad tiene que ser 7.
    pub espera_dias: i64,
    /// D-569: días sin poder vender después de cambiar la contraseña o el mail. Lo que ya estaba en venta queda en
    /// pausa.
    pub freno_dias: i64,
    /// La página avisa que todavía no se transfiere plata de verdad.
    pub prueba: bool,
}

impl Default for Mercado {
    fn default() -> Self {
        Self {
            activo: true,
            comision: 30,
            por_cuenta: 10,
            personajes: true,
            comision_personaje: 150,
            nivel_personaje: 25,
            reventa_dias: 30,
            espera_dias: 0,
            freno_dias: 7,
            prueba: true,
        }
    }
}

/// `[battle]` (opcional): este proceso es el modo Battlemap y no el mundo (D-482). Ver
/// `deploy/battle.toml` y `docs-migracion/PLAN-BATTLEMAP.md`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Battle {
    /// `true` sólo en el segundo proceso (`coverao-battle.service`).
    #[serde(default)]
    pub activo: bool,
    /// Carpeta de guardado del mundo (`save_dir` de `server.toml`): de ahí se lee, sin escribir
    /// nunca, la contraseña de la cuenta y los nombres de personaje usados.
    #[serde(default)]
    pub mundo: Option<PathBuf>,
    /// Personajes de batalla por cuenta.
    #[serde(default = "d_max_personajes")]
    pub max_personajes: u8,
    /// Matar a alguien de la misma IP o cuenta no paga ni cuenta.
    #[serde(default = "yes")]
    pub misma_ip_cuenta: bool,
    /// Un solo personaje conectado por IP (por cuenta siempre es uno solo).
    #[serde(default = "yes")]
    pub un_personaje_por_ip: bool,
    /// IPs a las que no se les aplica ninguna de las dos anteriores (D-495).
    #[serde(default)]
    pub ip_sin_control: Vec<String>,
    /// Versión mínima del saludo del cliente nuevo; el cliente viejo nunca entra.
    #[serde(default = "d_cliente_minimo")]
    pub cliente_minimo: u8,
    /// Página pública `/ranking` en el puerto del battle (D-493).
    #[serde(default = "yes")]
    pub ranking_web: bool,
}

fn d_max_personajes() -> u8 {
    3
}
fn d_cliente_minimo() -> u8 {
    ao_protocol::extra::VERSION_BATTLE
}

impl Default for Battle {
    fn default() -> Self {
        Self {
            activo: false,
            mundo: None,
            max_personajes: d_max_personajes(),
            misma_ip_cuenta: true,
            un_personaje_por_ip: true,
            ip_sin_control: Vec::new(),
            cliente_minimo: d_cliente_minimo(),
            ranking_web: true,
        }
    }
}

/// `[admin]` (opcional). Ver `deploy/EDITAR.md`, "Panel de estado".
#[derive(Clone, Default, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Admin {
    /// Token del panel de estado (`/estado?token=...` en el puerto del juego). Vacío = panel
    /// apagado; uno de menos de [`crate::estado::TOKEN_MINIMO`] caracteres también lo apaga.
    /// **No** va en el `server.toml` del repo: va en `/etc/coverao/server.toml` del VPS.
    #[serde(default)]
    pub token: String,
}

impl std::fmt::Debug for Admin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // El token nunca se muestra (ni en logs ni en mensajes de error).
        f.debug_struct("Admin")
            .field("token", &if self.token.is_empty() { "" } else { "***" })
            .finish()
    }
}

/// Servidor de actualizaciones del cliente (`[actualizaciones]`, opcional). Ver
/// `deploy/ACTUALIZACIONES.md`.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Actualizaciones {
    /// `false` apaga el servicio aunque exista la carpeta.
    #[serde(default = "yes")]
    pub habilitado: bool,
    /// Carpeta armada por `ao-publicar`. Si se omite se usa `actualizaciones/` al lado de
    /// `data_dir` (en el VPS, `/opt/coverao/actualizaciones`) **sólo si existe**; si no existe,
    /// el servidor se comporta exactamente como sin esta función.
    #[serde(default)]
    pub dir: Option<PathBuf>,
    /// Conexiones HTTP simultáneas en total.
    #[serde(default = "d_max_conexiones")]
    pub max_conexiones: usize,
    /// Conexiones HTTP simultáneas por IP.
    #[serde(default = "d_max_por_ip")]
    pub max_por_ip: usize,
    /// Segundos sin actividad antes de cortar una conexión HTTP.
    #[serde(default = "d_inactividad")]
    pub inactividad_seg: u64,
    /// Duración máxima de una conexión HTTP, en segundos.
    #[serde(default = "d_duracion")]
    pub duracion_max_seg: u64,
}

fn d_max_conexiones() -> usize {
    32
}
fn d_max_por_ip() -> usize {
    4
}
fn d_inactividad() -> u64 {
    20
}
fn d_duracion() -> u64 {
    3600
}

impl Default for Actualizaciones {
    fn default() -> Self {
        Self {
            habilitado: true,
            dir: None,
            max_conexiones: d_max_conexiones(),
            max_por_ip: d_max_por_ip(),
            inactividad_seg: d_inactividad(),
            duracion_max_seg: d_duracion(),
        }
    }
}

/// Parámetros de red.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Network {
    /// Dirección IP en la que escuchar.
    #[serde(default = "default_bind")]
    pub bind: String,
    /// Puerto. Si se omite se usa `StartPort` de Server.ini (7666 en CoverAO).
    #[serde(default)]
    pub port: Option<u16>,
}

fn default_bind() -> String {
    "0.0.0.0".into()
}

impl Default for Network {
    fn default() -> Self {
        Self {
            bind: default_bind(),
            port: None,
        }
    }
}

/// Parámetros de logging.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Log {
    /// Filtro de `tracing` (p.ej. `"info"`, `"ao_game=debug"`).
    #[serde(default = "default_level")]
    pub level: String,
    /// Carpeta para logs rotados diariamente (opcional; sin ella sólo stdout).
    #[serde(default)]
    pub dir: Option<PathBuf>,
}

fn default_level() -> String {
    "info".into()
}

impl Default for Log {
    fn default() -> Self {
        Self {
            level: default_level(),
            dir: None,
        }
    }
}

fn diez_personajes() -> usize {
    10
}

/// Flags de compatibilidad. Por defecto se comporta **igual que el original**.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Compat {
    /// Sin efecto desde D-544: la contraseña maestra del original (abría cualquier cuenta) se sacó
    /// del código. Se sigue aceptando para que arranquen los `server.toml` que ya la tienen.
    #[serde(default)]
    pub master_password_enabled: bool,
    /// Atiende el paquete `Beta` (nivel 50 instantáneo, Protocol.bas `HandleBeta`). Sin la clave,
    /// apagado (D-544); `true` = VB6.
    #[serde(default)]
    pub beta_packet_enabled: bool,
    /// Exige que el login de personajes use la cuenta autenticada con contraseña en la misma
    /// conexión (MIGRATION_LOG D-020). Sin la clave, prendido (D-544): el original no lo exige y
    /// alcanza con saber el nombre de la cuenta para entrar con sus personajes.
    #[serde(default = "yes")]
    pub login_estricto: bool,
    /// Le ofrece al cliente nuevo mandar las contraseñas cifradas (D-549). La clave del servidor
    /// queda en `save_dir/clave-servidor.key`.
    #[serde(default = "yes")]
    pub entrada_cifrada: bool,
    /// Guarda las contraseñas y las respuestas secretas con hash y convierte las que están como
    /// texto (D-547). `false` = VB6; las que ya tengan hash se siguen reconociendo.
    #[serde(default = "yes")]
    pub claves_con_hash: bool,
    /// Espera creciente después de varias contraseñas mal, y aviso al dueño (D-548).
    #[serde(default = "yes")]
    pub limite_intentos_entrada: bool,
    /// Pide un código que llega por mail al entrar desde una computadora nueva (D-561). Sólo si está
    /// andando el servicio de `deploy/instalar-correo.sh`; cada jugador lo puede apagar en su cuenta.
    #[serde(default = "yes")]
    pub codigo_por_mail: bool,
    /// Atiende a la página de la cuenta (D-564). Sólo si se instaló con `deploy/instalar-web.sh`.
    #[serde(default = "yes")]
    pub cuenta_web: bool,
    /// Deja entrar a las cuentas de ejemplo de `Servidor/Cuentas/` con la contraseña que tienen en
    /// el repositorio público (D-546). Sin la clave, no: una de ellas tiene un personaje Dios.
    #[serde(default)]
    pub cuentas_de_ejemplo: bool,
    /// Personajes que entran en una cuenta (D-545). El VB6 sólo lo controla en el cliente;
    /// 0 = sin tope.
    #[serde(default = "diez_personajes")]
    pub max_personajes_cuenta: usize,
    /// Corrige la fuga de `NumUsers` al volver al panel de cuenta tras `/salir` (R-022). Prendida
    /// por defecto desde D-222: con la fuga, tras `MaxUsers` salidas el servidor rechaza todo login.
    #[serde(default = "yes")]
    pub corregir_fuga_numusers: bool,
    /// Evita el error 6 de `MakeUserChar` que expulsa a los renegados (R-023).
    #[serde(default = "yes")]
    pub corregir_overflow_criminal: bool,
    /// `SecurityIp`: una conexión nueva por IP por segundo (SecurityIp.bas:99).
    #[serde(default = "yes")]
    pub limite_conexiones_ip: bool,
    /// El `Hunter AO.exe` distribuido no tiene el paquete `Hogar` y manda los IDs de 74 en
    /// adelante corridos en uno (D-064). `false` solo con un cliente compilado del fuente.
    #[serde(default = "yes")]
    pub cliente_sin_hogar: bool,
    /// Manda el panel de cuenta un segundo después del `Disconnect` de `/SALIR` (D-065).
    #[serde(default = "yes")]
    pub cuenta_diferida_al_salir: bool,
    /// Al cambiar de mapa manda el nombre del mapa nuevo (el VB6 manda el del viejo, D-066).
    #[serde(default = "yes")]
    pub corregir_nombre_mapa: bool,
    /// Vida mínima ganada por nivel (D-067). `0` = fórmula del VB6 (puede bajar la vida).
    #[serde(default = "uno")]
    pub vida_minima_por_nivel: i16,
    /// La runa se puede usar muerto (desde cualquier mapa) y con `UseItem` (D-071). El VB6
    /// sólo la atiende al equiparla, y equipar está prohibido a los muertos.
    #[serde(default = "yes")]
    pub runa_muerto: bool,
    /// La poción violeta cura el veneno como en AO y la de Remover Parálisis saca la parálisis (D-072).
    #[serde(default = "yes")]
    pub pocion_violeta_cura_veneno: bool,
    /// Sin efecto desde D-074 (lo reemplaza `hogar_sacerdote`). Se sigue aceptando para que
    /// un `server.toml` viejo no impida arrancar.
    #[serde(default = "yes")]
    pub corregir_hogar: bool,
    /// `/HOGAR` con un sacerdote seleccionado (a 10 baldosas o menos) hace de su ciudad el hogar
    /// del personaje; la runa lleva ahí (D-074). El VB6 movía al usuario 1 a otro mapa por
    /// argumentos corridos (R-067) y el hogar era siempre Nix.
    #[serde(default = "yes")]
    pub hogar_sacerdote: bool,
    /// Ciudades por facción según `Dat/CiudadesFaccion.dat` (D-075): sin PvP contra los de la
    /// facción de la ciudad (contra nadie en las neutrales) y los guardias atacan a las
    /// facciones enemigas. Sin el archivo no cambia nada.
    #[serde(default = "yes")]
    pub ciudades_faccion: bool,
    /// Constitución mínima para el promedio de vida por nivel (D-076): `ModVida - (21 - max(Con,
    /// N)) * 0.5`. Al entrar sube la vida máxima de los personajes que quedaron por debajo.
    /// `0` = fórmula del VB6.
    #[serde(default = "dieciseis")]
    pub constitucion_minima_vida: i16,
    /// Resucitar con el sacerdote sin fallas (D-078): el clic sobre la cabeza del sacerdote
    /// también cuenta, volver a hacer clic no reinicia la espera y revive con la vida llena.
    #[serde(default = "yes")]
    pub corregir_resucitar: bool,
    /// `/CONTRASEÑA` guarda la contraseña nueva como se escribió, no en mayúsculas (D-091).
    #[serde(default = "yes")]
    pub contrasena_respeta_mayusculas: bool,
    /// Para bajarse del barco hay que estar al lado de tierra (D-092).
    #[serde(default = "yes")]
    pub desembarcar_en_costa: bool,
    /// Montar en tierra, no sólo al lado del agua (D-107).
    #[serde(default = "yes")]
    pub montar_en_tierra: bool,
    /// La "Caña de Pesca" (objeto 881) pesca (D-108).
    #[serde(default = "yes")]
    pub cana_de_pesca: bool,
    /// Los yacimientos de los datos de CoverAO (`ObjType=20` con `MineralIndex`) se minan (D-109).
    #[serde(default = "yes")]
    pub yacimientos_por_mineral: bool,
    /// Clic derecho sobre un pozo (`ObjType=40`) llena el maná o la sed, como en V0.9 (D-461).
    #[serde(default = "yes")]
    pub pozos: bool,
    /// Avisos claros al trabajar: herramienta sin equipar o equivocada, y "no conseguiste nada"
    /// en cada intento (cada 3 s como mucho) (D-110).
    #[serde(default = "yes")]
    pub avisos_trabajo: bool,
    /// El herrero y el carpintero listan sólo lo que se puede construir (D-111).
    #[serde(default = "yes")]
    pub recetas_validas: bool,
    /// El cliente nuevo ve a los miembros de su party en el minimapa y el mapa (D-112).
    #[serde(default = "yes")]
    pub posiciones_party: bool,
    /// D-584: el grupo simple: se invita con un botón y la experiencia llega en el momento.
    #[serde(default = "yes")]
    pub grupo_simple: bool,
    /// Guardias y comerciantes de las ciudades con el nombre del color de su facción (D-093).
    #[serde(default = "yes")]
    pub colores_npc: bool,
    /// Valida los atributos de creación: cada uno 6..18 y suma no más de 70 (D-079). El VB6
    /// acepta lo que mande el cliente.
    #[serde(default = "yes")]
    pub validar_atributos_creacion: bool,
    /// `NPCs.dat`: `ObjN=idx-cant-prob` con probabilidad por objeto en %; sin el tercer campo,
    /// 9 % como el VB6 (D-080).
    #[serde(default = "yes")]
    pub drop_probabilidad_por_objeto: bool,
    /// Vida por nivel con la corrección de AO 0.13: `DistribucionEnteraVida(1)` y sin el caso
    /// especial del mago (D-082).
    #[serde(default = "yes")]
    pub distribucion_vida_013: bool,
    /// La Poción Anti-Estupidez (`TipoPocion = 9`) cura la estupidez (D-083).
    #[serde(default = "yes")]
    pub pocion_anti_estupidez: bool,
    /// Fuerza y agilidad con efectos: tope en el doble del atributo propio, como 0.13. Apagado, 35
    /// para todos, como el original (D-573). Las dos que siguen sólo cuentan con ésta prendida.
    #[serde(default)]
    pub tope_atributo_doble: bool,
    /// El tope del doble, en las pociones (D-084).
    #[serde(default = "yes")]
    pub tope_pociones_atributo: bool,
    /// El tope del doble, en los hechizos (D-453).
    #[serde(default = "yes")]
    pub tope_hechizos_atributo: bool,
    /// El oro de más de 100.001 de un NPC muerto sin usuario cae al piso (D-085); el VB6 da
    /// error 9.
    #[serde(default = "yes")]
    pub oro_npc_sin_usuario_al_piso: bool,
    /// Al enlistarse: tope de 4 reenlistadas y sin muertes de la propia facción, como 0.13 (D-086).
    #[serde(default = "yes")]
    pub facciones_013: bool,
    /// Ignora el fin de comercio entre usuarios sin comercio abierto (D-087); el VB6 desconecta
    /// con error 9.
    #[serde(default = "yes")]
    pub ignorar_fin_comercio_sin_comercio: bool,
    /// Con ciudades por facción, el sacerdote no atiende (resucitar, curar, `/HOGAR`) a los
    /// enemigos de su ciudad (D-088).
    #[serde(default = "yes")]
    pub sacerdotes_faccion: bool,
    /// Los comerciantes y la veterinaria de una ciudad de facción no atienden a sus enemigos
    /// (D-463).
    #[serde(default = "yes")]
    pub comerciantes_faccion: bool,
    /// Los piratas sólo llevan a ciudades de la facción del usuario o neutrales (D-463).
    #[serde(default = "yes")]
    pub pasajes_faccion: bool,
    /// Con un arma de dos manos sólo se lleva un escudo para dos manos (D-464).
    #[serde(default = "yes")]
    pub armas_dos_manos: bool,
    /// Los tres ejércitos tienen 10 rangos que se ganan con méritos, nivel y días de servicio
    /// (D-465).
    #[serde(default = "yes")]
    pub rangos_faccion_v2: bool,
    /// Hogar inválido para la facción (o de una ciudad enemiga): la runa lleva a la ciudad de la
    /// facción (renegado Rinkel, Sagrada Orden Nix, Milicia Illiandor, Caos Orac) (D-089).
    #[serde(default = "yes")]
    pub hogar_por_faccion: bool,
    /// Alineación como Imperium / CoverAO V0.9 (D-094): nacer ciudadano o republicano según el
    /// hogar, contar todas las muertes, perdón por oro con el NPC convertidor, `/RETIRAR` a renegado,
    /// no atacar al propio bando y requisitos de V0.9 para enlistarse.
    #[serde(default = "yes")]
    pub alineacion: bool,
    /// `/DUELO` y `/DEATH` en salas propias (`mapa_duelo`, `mapa_death`) y no en Ullathorpe (D-095).
    #[serde(default = "yes")]
    pub arenas_duelo: bool,
    /// Mapa de la sala de duelos (D-095). Por defecto 840.
    #[serde(default = "d_mapa_duelo")]
    pub mapa_duelo: i16,
    /// Mapa de la sala de deathmatch (D-095). Por defecto 841.
    #[serde(default = "d_mapa_death")]
    pub mapa_death: i16,
    /// `/APOSTAR` con el Timbero (`NpcType = 12`) y no con los piratas (D-096).
    #[serde(default = "yes")]
    pub timbero_apuestas: bool,
    /// Errores de ropa y recompensas de las facciones (D-097).
    #[serde(default = "yes")]
    pub corregir_facciones: bool,
    /// El newbie que deja de serlo en el dungeon va a su ciudad y no siempre a Nix (D-098).
    #[serde(default = "yes")]
    pub newbie_a_su_ciudad: bool,
    /// `/HOGAR` muerto y sin sacerdote seleccionado lleva al sacerdote del hogar (D-099).
    #[serde(default = "yes")]
    pub hogar_muerto_regresa: bool,
    /// La runa deja en el medio de la ciudad de hogar (D-380).
    #[serde(default = "yes")]
    pub runa_centro_ciudad: bool,
    /// Equitación y Navegación suben por uso (D-100).
    #[serde(default = "yes")]
    pub skills_montar_navegar: bool,
    /// Los hechizos "Materializar" (`Tipo = 7`) crean su objeto (D-101).
    #[serde(default = "yes")]
    pub hechizo_materializar: bool,
    /// La Veterinaria cura a las mascotas del usuario (D-102).
    #[serde(default = "yes")]
    pub veterinaria_cura: bool,
    /// No se tira el inventario al morir en una ciudad que protege al muerto (D-103).
    #[serde(default = "yes")]
    pub sin_drop_en_ciudad_propia: bool,
    /// Los pasajes sólo sirven con el pirata (`NpcType = 7`) de su puerto de salida (D-104).
    #[serde(default = "yes")]
    pub pasajes_validar_puerto: bool,
    /// Guardias defensores en las ciudades por facción (D-120): detectan al intruso en su área
    /// de visión, se suman los cercanos, lo persiguen sin alejarse de su puesto, tiran hechizos
    /// y vuelven al puesto. Valores en `[DEFENSA]` de `Dat/CiudadesFaccion.dat`.
    #[serde(default = "yes")]
    pub guardias_defensores: bool,
    /// Un NPC hostil no hace de sacerdote y el resucitador newbie sólo cura newbies (D-141).
    #[serde(default = "yes")]
    pub sacerdotes_no_hostiles: bool,
    /// Bardos y druidas resucitan sin instrumento; laúd 469 y flauta 540 de V0.9 (D-142).
    #[serde(default = "yes")]
    pub instrumentos_v09: bool,
    /// Clases prohibidas de los objetos como V0.9: Cazarecompensas, Drakkar, `CP=` (D-143).
    #[serde(default = "yes")]
    pub clases_prohibidas_v09: bool,
    /// Susurrar a un NPC no desconecta (D-144).
    #[serde(default = "yes")]
    pub susurro_sin_destino: bool,
    /// Hechizos de área, Sanación, Resurrección, Metamorfosis, Desencantar (D-145).
    #[serde(default = "yes")]
    pub hechizos_v09: bool,
    /// Resistencia mágica de objetos "(RM)" y skill Resistencia Mágica (D-146).
    #[serde(default = "yes")]
    pub resistencia_magica: bool,
    /// Herramientas reconocidas por la clave `Herramienta=` de obj.dat (D-161).
    #[serde(default = "yes")]
    pub herramientas_por_propiedad: bool,
    /// Botánica, Alquimia y Sastrería de CoverAO V0.9 (D-162..D-164).
    #[serde(default = "yes")]
    pub alquimia_sastreria: bool,
    /// Armas arrojadizas (`SubTipo=5`) a distancia con la skill Armas Arrojadizas (D-165).
    #[serde(default = "yes")]
    pub arrojadizas: bool,
    /// `EfectoMagico`/`QueSkill`/`QueAtributo` de los anillos y báculos como V0.9 (D-251).
    #[serde(default = "yes")]
    pub efecto_magico: bool,
    /// Hechizo 53 "Portal planar": portal a Intermundia como V0.9 (D-250).
    #[serde(default = "yes")]
    pub portal_planar: bool,
    /// Montar y navegar como V0.9: skill de la montura, sin montar en dungeons, el barco baja
    /// de la montura (D-252).
    #[serde(default = "yes")]
    pub montar_navegar_v09: bool,
    /// Chat global y de facción para jugadores (D-175).
    #[serde(default = "yes")]
    pub chat_global: bool,
    /// `/TRANSFERIR` oro de banco a banco (D-176).
    #[serde(default = "yes")]
    pub transferir_oro: bool,
    /// Correo de V0.9 con el cliente nuevo (D-177).
    #[serde(default = "yes")]
    pub correo: bool,
    /// `/RETAR` 1 contra 1 en la sala de duelos (D-178).
    #[serde(default = "yes")]
    pub retos: bool,
    /// Subastas con el Subastador (D-179).
    #[serde(default = "yes")]
    pub subastas: bool,
    /// Casa de subastas con muchos lotes y ventana en el cliente nuevo (D-445).
    #[serde(default = "yes")]
    pub casa_subastas: bool,
    /// Clanes con roles, oro, bóveda, registro, mejoras y sede (D-530).
    #[serde(default = "yes")]
    pub clanes_con_roles: bool,
    /// Los clanes son de los ejércitos: Armada Real, Milicia o Caos (D-612). Antes del nivel para enlistarse alcanza con ser de ese
    /// bando (D-665). Necesita `clanes_con_roles`.
    #[serde(default = "yes")]
    pub clanes_de_faccion: bool,
    /// Nivel para entrar a la Sagrada Orden y a la Milicia (D-651). El original pide 25; el Caos, siempre 40.
    #[serde(default = "cuarenta")]
    pub nivel_enlistarse: u8,
    /// Sonidos propios (número > 255) para el cliente nuevo; el VB6 oye el original (D-448).
    #[serde(default = "yes")]
    pub sonidos_ext: bool,
    /// Un efecto propio por hechizo en el cliente nuevo; el VB6 ve el de siempre (D-597).
    #[serde(default = "yes")]
    pub conjuros: bool,
    /// Cuenta regresiva de la parálisis de las criaturas en el cliente nuevo (D-454).
    #[serde(default = "yes")]
    pub timers_paralisis: bool,
    /// Misiones de `Dat/Quests.dat` con los gobernadores y la ventana del cliente nuevo (D-190).
    #[serde(default = "yes")]
    pub quests: bool,
    /// Tutorial guiado de `Dat/Tutorial.dat` para los personajes nuevos (D-562).
    #[serde(default = "yes")]
    pub tutorial: bool,
    /// Familiar por clase como en Expansiones (D-350).
    #[serde(default = "yes")]
    pub familiares: bool,
    /// Torneos 1 contra 1 en la sala de duelos (D-195).
    #[serde(default = "yes")]
    pub torneos: bool,
    /// Cada cuántos minutos se abre solo un torneo; 0 = sólo los que arma un GM (D-196).
    #[serde(default = "d_torneo_cada_minutos")]
    pub torneo_cada_minutos: i32,
    /// Lista de amigos de V0.9 (D-205).
    #[serde(default = "yes")]
    pub amigos: bool,
    /// Casamiento de V0.9 (D-206).
    #[serde(default = "yes")]
    pub casamiento: bool,
    /// Borrar personajes desde la cuenta del cliente nuevo (D-207).
    #[serde(default = "yes")]
    pub borrar_personaje: bool,
    /// Recuperar la contraseña con la respuesta secreta (D-208).
    #[serde(default = "yes")]
    pub recuperar_cuenta: bool,
    /// Oro depositado en la ventana de la bóveda del cliente nuevo (D-210).
    #[serde(default = "yes")]
    pub oro_boveda: bool,
    /// Entrar sin expulsar al que está parado en el lugar (D-230, R-103).
    #[serde(default = "yes")]
    pub entrada_sin_expulsar: bool,
    /// El que pidió entrar a una party recibe el motivo del rechazo (D-231).
    #[serde(default = "yes")]
    pub party_aviso_rechazo: bool,
    /// Arma inicial por clase como CoverAO V0.9 (D-236).
    #[serde(default = "yes")]
    pub arma_inicial_por_clase: bool,
    /// Más pociones al empezar, maná para el Paladín y la barca como premio de la tarea de talar (D-618).
    #[serde(default = "yes")]
    pub comienzo_con_mas: bool,
    /// El chat dice en dorado cuánto oro se agarró del piso (D-619).
    #[serde(default = "yes")]
    pub aviso_oro: bool,
    /// La criatura va contra el primero que le pegó (D-621).
    #[serde(default = "yes")]
    pub foco_al_primero: bool,
    /// El oro de las criaturas va directo al bolsillo, repartido en el grupo (D-622).
    #[serde(default = "yes")]
    pub oro_al_bolsillo: bool,
    /// El sacerdote cura con efecto y cada tanto (D-623).
    #[serde(default = "yes")]
    pub sacerdote_con_espera: bool,
    /// El clic sobre un portal dice a dónde lleva (D-624).
    #[serde(default = "yes")]
    pub clic_en_portal: bool,
    /// Los mercaderes reponen lo que se les acaba (D-625).
    #[serde(default = "yes")]
    pub mercaderes_reponen: bool,
    /// Hechizos de ayuda sólo sobre el propio bando (`PuedeAyudar` de V0.9, D-260).
    #[serde(default = "yes")]
    pub ayuda_por_bando: bool,
    /// `SubeTipo`/`MinDef`/`MaxDef` de los hechizos 82 y 83: defensa temporal (D-261).
    #[serde(default = "yes")]
    pub hechizo_defensa: bool,
    /// `/BUSCADOS` y `/OFRECER` con el Cazarecompensas; recompensa al matar al buscado (D-267).
    #[serde(default = "yes")]
    pub buscados: bool,
    /// Armaduras de facción a la venta para el ejército y el rango; no se venden a NPC (D-268).
    #[serde(default = "yes")]
    pub armaduras_faccion_venta: bool,
    /// Golpe y hechizo no se saltean el intervalo del otro (D-280).
    #[serde(default = "yes")]
    pub combo_estricto: bool,
    /// Guardias de facción enemiga se atacan sin seguro y tardan en reaparecer (D-281).
    #[serde(default = "yes")]
    pub guardias_matables: bool,
    /// Hordas de orcos automáticas contra ciudades (D-282). Apagado por defecto: en CoverAO las
    /// invasiones las hacen los jugadores (atacar una ciudad enemiga), no un evento programado.
    #[serde(default)]
    pub invasiones: bool,
    /// Navegación consistente al viajar, guardar y entrar (D-283).
    #[serde(default = "yes")]
    pub barco_consistente: bool,
    /// Cada embarcación se ve como es (D-634).
    #[serde(default = "yes")]
    pub barcas_propias: bool,
    /// Subir y bajar del barco caminando (D-284).
    #[serde(default = "yes")]
    pub navegacion_automatica: bool,
    /// Control de velocidad de caminata; montado se camina más rápido (D-285).
    #[serde(default = "yes")]
    pub control_velocidad: bool,
    /// `/VELOCIDAD x` para el staff (caminar más rápido para probar; D-417).
    #[serde(default = "yes")]
    pub velocidad_staff: bool,
    /// D-425: runa en cualquier ciudad sin combate en los últimos 10 s.
    #[serde(default = "yes")]
    pub runa_cualquier_ciudad: bool,
    /// D-437: `/SALIR` sin espera en una ciudad segura para uno mismo.
    #[serde(default = "yes")]
    pub salir_directo_zona_segura: bool,
    /// D-452: no se puede cerrar una puerta con alguien parado en ella.
    #[serde(default = "yes")]
    pub puerta_no_cierra_ocupada: bool,
    /// D-556: el aspecto sale del equipo puesto; lo de las ranuras se lleva puesto.
    #[serde(default = "yes")]
    pub vestir_con_equipo: bool,
    /// D-428: Comercio sube 5 veces más seguido.
    #[serde(default = "yes")]
    pub comercio_sube_rapido: bool,
    /// D-552: los puntos libres respetan el tope del nivel, salvo en los oficios.
    #[serde(default = "yes")]
    pub skills_tope_nivel: bool,
    /// D-552: los puntos de pelea y magia de cada nivel llevan un tercio de lo que dura.
    #[serde(default = "yes")]
    pub skills_al_ritmo_del_nivel: bool,
    /// D-552: los barcos piden una Navegación que se puede tener.
    #[serde(default = "yes")]
    pub navegacion_alcanzable: bool,
    /// D-426: invisibilidad arcana de los magos (automática, dura el doble, no se rompe al
    /// lanzar); la común se rompe al lanzar y cualquiera al atacar.
    #[serde(default = "yes")]
    pub invisibilidad_arcana: bool,
    /// D-427: arrastrar objetos para acomodar el inventario y la bóveda (cliente nuevo).
    #[serde(default = "yes")]
    pub mover_objetos: bool,
    /// D-439: inventario 6×6 (36 casillas) para el cliente nuevo.
    #[serde(default = "yes")]
    pub inventario_6x6: bool,
    /// D-439: ranuras de equipo fuera del inventario (arma, armadura, casco, escudo, barca,
    /// montura, runa) para el cliente nuevo.
    #[serde(default = "yes")]
    pub ranuras_equipo: bool,
    /// Bajar de la montura al entrar bajo techo o a un dungeon (D-286).
    #[serde(default = "yes")]
    pub desmontar_automatico: bool,
    /// Posición y estados del cliente sincronizados durante la pelea (D-330).
    #[serde(default = "yes")]
    pub combate_sincronizado: bool,
    /// Errores del VB6 en la pelea: escudo 0/0, stats del slot anterior, hechizo 36 (D-340).
    #[serde(default = "yes")]
    pub errores_combate: bool,
    /// No echar al cliente nuevo por usos de objetos adelantados (D-341).
    #[serde(default = "yes")]
    pub usar_sin_expulsar: bool,
    /// El golpe con nudillos puede paralizar; el Bardo con más probabilidad (D-411).
    #[serde(default = "yes")]
    pub nudillos_paralizan: bool,
    /// Ya no hace nada: el golpe crítico se sacó (D-594). Queda para que arranquen los `server.toml` que lo nombran.
    #[serde(default)]
    pub golpe_critico: bool,
    /// El golpe entre jugadores hace más en la cabeza y menos en las piernas (D-594).
    #[serde(default = "yes")]
    pub dano_por_parte: bool,
    /// El Guerrero y el Mercenario pegan a dos casillas con las armas de `Alcance=2` (D-595).
    #[serde(default = "yes")]
    pub armas_largas: bool,
    /// Hachas y Flecha Eléctrica: parte del golpe a las criaturas de al lado (D-635).
    #[serde(default = "yes")]
    pub golpe_en_area: bool,
    /// Las flechas envenenante, incendiaria y paralizante hacen lo que dice su nombre (D-649).
    #[serde(default = "yes")]
    pub flechas_con_efecto: bool,
    /// Espera entre dos hechizos que dañan en área (D-637).
    #[serde(default = "yes")]
    pub espera_hechizos_area: bool,
    /// La puñalada a un jugador suma entre un 70 y un 90 % del golpe (D-575).
    #[serde(default = "yes")]
    pub apunalada_suave: bool,
    /// D-578: segundos que una criatura queda paralizada o inmovilizada como máximo (0 = como el original).
    #[serde(default = "sesenta")]
    pub paralisis_criaturas_segundos: i32,
    /// D-523: límite de nivel para atacar hasta el 24, parálisis según el nivel y con pausa,
    /// experiencia por matar a un rival y boleadoras.
    #[serde(default = "yes")]
    pub pelea_niveles_bajos: bool,
    /// D-524: los jefes no se paralizan, ven a los invisibles, no los frenan las orbes y atacan
    /// al que más daño les hizo.
    #[serde(default = "yes")]
    pub jefes_para_grupos: bool,
    /// D-593: a un jefe Paralizar e Inmovilizar lo frenan 3 segundos, una vez por minuto.
    #[serde(default = "yes")]
    pub jefes_se_paralizan: bool,
    /// D-593: la criatura inmovilizada lanza hechizos y pega a quien tenga al lado, mire donde mire.
    #[serde(default = "yes")]
    pub inmovilizada_se_defiende: bool,
    /// D-535: los jefes con `InvocaNpc=` en `NPCs.dat` llaman criaturas en la pelea.
    #[serde(default = "yes")]
    pub jefes_que_invocan: bool,
    /// D-536: ataques de los jefes que se marcan en el piso (`ZonaTipo=` en NPCs.dat).
    #[serde(default = "yes")]
    pub jefes_ataques_zona: bool,
    /// D-537: criaturas que guardan distancia, llaman a las suyas, escapan, curan o se sueltan.
    #[serde(default = "yes")]
    pub criaturas_astutas: bool,
    /// D-655: las criaturas buscan el camino hasta su objetivo en vez del `FindDirection` del VB6.
    #[serde(default = "yes")]
    pub caminan_bien: bool,
    /// D-540: energía, descanso y límites del trabajo, y `/TRABAJADORES` (`Dat/Trabajo.dat`).
    #[serde(default = "yes")]
    pub trabajo_continuo: bool,
    /// D-542: fabricar en la ciudad también usa los materiales de la bóveda.
    #[serde(default = "yes")]
    pub fabricar_con_boveda: bool,
    /// D-501: los nudillos equipados siguen puestos al volver a entrar y no los hereda el
    /// siguiente personaje que usa el mismo slot.
    #[serde(default = "yes")]
    pub nudillos_guardados: bool,
    /// D-502: avisar (y no dejar aprender) los hechizos que piden más maná del que el personaje
    /// va a tener nunca.
    #[serde(default = "yes")]
    pub avisar_hechizo_sin_mana: bool,
    /// D-511 y D-512: daño por clase sólo contra criaturas y manuales de caza.
    #[serde(default = "yes")]
    pub caza_por_clase: bool,
    /// D-503: el hechizo o la flecha van al que está en la baldosa del clic y no a uno mismo ni
    /// al fantasma que esté justo debajo.
    #[serde(default = "yes")]
    pub clic_al_blanco: bool,
    /// D-505: los anillos, orbes y amuletos que en V0.9 no hacían nada tienen efecto.
    #[serde(default = "yes")]
    pub efectos_anillos: bool,
    /// Nadie en baldosas bloqueadas ni debajo de una criatura; respawn y warps a la libre más
    /// cercana (D-422).
    #[serde(default = "yes")]
    pub posiciones_validas: bool,
    /// Las criaturas lanzan sobre todo hechizos de daño y controlan poco (D-423).
    #[serde(default = "yes")]
    pub hechizos_npc_variados: bool,
    /// `/MOD ORO` hasta MAXORO (90 millones) en vez de menos de 5 millones (D-416).
    #[serde(default = "yes")]
    pub mod_oro_hasta_maxoro: bool,
    /// El familiar ataca lo que ataca el dueño y no persigue índices reusados (D-429).
    #[serde(default = "yes")]
    pub familiar_sigue_objetivo: bool,
    /// Llamado al familiar 5 s, invocaciones 3 s, duran 60 s, 15 s tras una muerte (D-430).
    #[serde(default = "yes")]
    pub invocaciones_con_tiempos: bool,
    /// Las habilidades de las clases guerreras (D-627).
    #[serde(default = "yes")]
    pub habilidades: bool,
    /// Un NPC no pega dos veces en menos de `IntervaloNpcPuedeAtacar` (D-431).
    #[serde(default = "yes")]
    pub npc_golpe_sin_doble: bool,
    /// "Viajar ya" en la ventana del pirata del puerto: paga el pasaje y viaja sin que pase por
    /// el inventario (cliente nuevo, D-438).
    #[serde(default = "yes")]
    pub pasaje_viaje_directo: bool,
    /// Armas y báculos cazadores (`MataFamilia=` en obj.dat) pegan más a su familia de
    /// criaturas (`Familia=` en NPCs.dat); la Espada Mata Dragones es una de ellas (D-440).
    #[serde(default = "yes")]
    pub armas_contra_familias: bool,
    /// Un comerciante con más de 25 objetos en NPCs.dat vende hasta 50: un solo herrero,
    /// sastre y carpintero por ciudad (D-441).
    #[serde(default = "yes")]
    pub tiendas_de_50: bool,
    /// Nivel máximo 60: del 51 al 60 no se gana nada al subir y en PvP el de más nivel pega un
    /// poco más y recibe un poco menos contra los de menor nivel (D-450).
    #[serde(default = "yes")]
    pub nivel_maximo_60: bool,
    /// % de daño extra (y de daño menos recibido) por nivel de diferencia por encima del 50
    /// entre usuarios (D-450).
    #[serde(default = "uno")]
    pub ventaja_nivel_pct: i16,
    /// Tope en % de esa ventaja (D-450).
    #[serde(default = "diez")]
    pub ventaja_nivel_tope: i16,
    /// Carpeta de guardado del modo Battlemap (D-484): el mundo no deja crear un personaje con
    /// el nombre de uno de batalla de otra cuenta. Sin esta clave, no se mira nada.
    #[serde(default)]
    pub nombres_battle: Option<PathBuf>,
}

fn d_torneo_cada_minutos() -> i32 {
    240
}

fn d_mapa_duelo() -> i16 {
    840
}

fn d_mapa_death() -> i16 {
    841
}

fn dieciseis() -> i16 {
    16
}

fn uno() -> i16 {
    1
}

fn diez() -> i16 {
    10
}

fn sesenta() -> i32 {
    60
}
fn cuarenta() -> u8 {
    40
}
fn yes() -> bool {
    true
}

impl Default for Compat {
    fn default() -> Self {
        Self {
            master_password_enabled: false,
            beta_packet_enabled: false,
            login_estricto: true,
            entrada_cifrada: true,
            claves_con_hash: true,
            limite_intentos_entrada: true,
            codigo_por_mail: true,
            cuenta_web: true,
            cuentas_de_ejemplo: false,
            max_personajes_cuenta: diez_personajes(),
            corregir_fuga_numusers: true,
            corregir_overflow_criminal: true,
            limite_conexiones_ip: true,
            cliente_sin_hogar: true,
            cuenta_diferida_al_salir: true,
            corregir_nombre_mapa: true,
            vida_minima_por_nivel: 1,
            runa_muerto: true,
            pocion_violeta_cura_veneno: true,
            corregir_hogar: true,
            hogar_sacerdote: true,
            ciudades_faccion: true,
            constitucion_minima_vida: 16,
            corregir_resucitar: true,
            contrasena_respeta_mayusculas: true,
            desembarcar_en_costa: true,
            montar_en_tierra: true,
            cana_de_pesca: true,
            yacimientos_por_mineral: true,
            pozos: true,
            avisos_trabajo: true,
            recetas_validas: true,
            posiciones_party: true,
            grupo_simple: true,
            colores_npc: true,
            validar_atributos_creacion: true,
            drop_probabilidad_por_objeto: true,
            distribucion_vida_013: true,
            pocion_anti_estupidez: true,
            tope_atributo_doble: false,
            tope_pociones_atributo: true,
            tope_hechizos_atributo: true,
            oro_npc_sin_usuario_al_piso: true,
            facciones_013: true,
            ignorar_fin_comercio_sin_comercio: true,
            sacerdotes_faccion: true,
            comerciantes_faccion: true,
            pasajes_faccion: true,
            armas_dos_manos: true,
            rangos_faccion_v2: true,
            hogar_por_faccion: true,
            alineacion: true,
            arenas_duelo: true,
            mapa_duelo: d_mapa_duelo(),
            mapa_death: d_mapa_death(),
            timbero_apuestas: true,
            corregir_facciones: true,
            newbie_a_su_ciudad: true,
            hogar_muerto_regresa: true,
            runa_centro_ciudad: true,
            skills_montar_navegar: true,
            hechizo_materializar: true,
            veterinaria_cura: true,
            sin_drop_en_ciudad_propia: true,
            pasajes_validar_puerto: true,
            guardias_defensores: true,
            sacerdotes_no_hostiles: true,
            instrumentos_v09: true,
            clases_prohibidas_v09: true,
            susurro_sin_destino: true,
            hechizos_v09: true,
            resistencia_magica: true,
            herramientas_por_propiedad: true,
            alquimia_sastreria: true,
            arrojadizas: true,
            efecto_magico: true,
            portal_planar: true,
            montar_navegar_v09: true,
            chat_global: true,
            transferir_oro: true,
            correo: true,
            retos: true,
            subastas: true,
            casa_subastas: true,
            clanes_con_roles: true,
            clanes_de_faccion: true,
            nivel_enlistarse: cuarenta(),
            sonidos_ext: true,
            conjuros: true,
            timers_paralisis: true,
            quests: true,
            tutorial: true,
            familiares: true,
            torneos: true,
            torneo_cada_minutos: d_torneo_cada_minutos(),
            amigos: true,
            casamiento: true,
            borrar_personaje: true,
            recuperar_cuenta: true,
            oro_boveda: true,
            entrada_sin_expulsar: true,
            party_aviso_rechazo: true,
            arma_inicial_por_clase: true,
            comienzo_con_mas: true,
            aviso_oro: true,
            foco_al_primero: true,
            oro_al_bolsillo: true,
            sacerdote_con_espera: true,
            clic_en_portal: true,
            mercaderes_reponen: true,
            ayuda_por_bando: true,
            hechizo_defensa: true,
            buscados: true,
            armaduras_faccion_venta: true,
            combo_estricto: true,
            guardias_matables: true,
            invasiones: false,
            barco_consistente: true,
            barcas_propias: true,
            navegacion_automatica: true,
            control_velocidad: true,
            velocidad_staff: true,
            runa_cualquier_ciudad: true,
            salir_directo_zona_segura: true,
            puerta_no_cierra_ocupada: true,
            vestir_con_equipo: true,
            comercio_sube_rapido: true,
            skills_tope_nivel: true,
            skills_al_ritmo_del_nivel: true,
            navegacion_alcanzable: true,
            invisibilidad_arcana: true,
            mover_objetos: true,
            inventario_6x6: true,
            ranuras_equipo: true,
            desmontar_automatico: true,
            combate_sincronizado: true,
            errores_combate: true,
            usar_sin_expulsar: true,
            nudillos_paralizan: true,
            golpe_critico: false,
            dano_por_parte: true,
            armas_largas: true,
            golpe_en_area: true,
            flechas_con_efecto: true,
            espera_hechizos_area: true,
            apunalada_suave: true,
            paralisis_criaturas_segundos: sesenta(),
            pelea_niveles_bajos: true,
            jefes_para_grupos: true,
            jefes_se_paralizan: true,
            inmovilizada_se_defiende: true,
            jefes_que_invocan: true,
            jefes_ataques_zona: true,
            criaturas_astutas: true,
            caminan_bien: true,
            trabajo_continuo: true,
            fabricar_con_boveda: true,
            nudillos_guardados: true,
            avisar_hechizo_sin_mana: true,
            caza_por_clase: true,
            clic_al_blanco: true,
            efectos_anillos: true,
            posiciones_validas: true,
            hechizos_npc_variados: true,
            mod_oro_hasta_maxoro: true,
            familiar_sigue_objetivo: true,
            invocaciones_con_tiempos: true,
            habilidades: true,
            npc_golpe_sin_doble: true,
            pasaje_viaje_directo: true,
            armas_contra_familias: true,
            tiendas_de_50: true,
            nivel_maximo_60: true,
            ventaja_nivel_pct: 1,
            ventaja_nivel_tope: 10,
            nombres_battle: None,
        }
    }
}

impl Config {
    /// Parsea TOML.
    pub fn from_toml(s: &str) -> anyhow::Result<Self> {
        Ok(toml::from_str(s)?)
    }

    /// Lee y parsea un archivo; rutas relativas se resuelven respecto del archivo.
    pub fn load(path: &Path) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("no se pudo leer {}: {e}", path.display()))?;
        let mut c = Self::from_toml(&text)?;
        let base = path.parent().unwrap_or(Path::new("."));
        let fix = |p: &mut PathBuf| {
            if p.is_relative() {
                *p = base.join(&*p);
            }
        };
        fix(&mut c.data_dir);
        if let Some(s) = c.save_dir.as_mut() {
            fix(s);
        }
        if let Some(d) = c.log.dir.as_mut() {
            fix(d);
        }
        if let Some(d) = c.actualizaciones.dir.as_mut() {
            fix(d);
        }
        if let Some(d) = c.battle.mundo.as_mut() {
            fix(d);
        }
        if let Some(d) = c.compat.nombres_battle.as_mut() {
            fix(d);
        }
        Ok(c)
    }

    /// Carpeta de actualizaciones a servir, o `None` si el servicio no corre.
    pub fn actualizaciones_dir(&self) -> Option<PathBuf> {
        let a = &self.actualizaciones;
        if !a.habilitado {
            return None;
        }
        if let Some(d) = &a.dir {
            return Some(d.clone());
        }
        let d = self.data_dir.parent()?.join("actualizaciones");
        d.is_dir().then_some(d)
    }

    /// Configuración del servidor HTTP de actualizaciones, si corre.
    pub fn http(&self) -> Option<crate::http::HttpConfig> {
        let a = &self.actualizaciones;
        Some(crate::http::HttpConfig {
            dir: self.actualizaciones_dir()?,
            max_conexiones: a.max_conexiones.max(1),
            max_por_ip: a.max_por_ip.max(1),
            inactividad: std::time::Duration::from_secs(a.inactividad_seg.max(1)),
            duracion_max: std::time::Duration::from_secs(a.duracion_max_seg.max(1)),
        })
    }

    /// Donde el battle anota las muertes y las partidas.
    pub fn battle_logs(&self) -> PathBuf {
        self.save_dir().join("logs")
    }

    /// Configuración del panel de estado, o `None` si está apagado (sin token o token corto).
    pub fn panel(&self) -> Option<crate::estado::PanelConfig> {
        let t = self.admin.token.trim();
        if t.chars().count() < crate::estado::TOKEN_MINIMO {
            return None;
        }
        Some(crate::estado::PanelConfig {
            token: t.to_string(),
            deploys_log: self.log.dir.as_ref().map(|d| d.join("deploys.log")),
            battle_logs: self.battle.activo.then(|| self.battle_logs()),
        })
    }

    /// HTTP del puerto del juego: el de actualizaciones si corre; si no, y el panel está
    /// prendido (o es el battle, con `/ranking`), uno sin archivos (todo 404 salvo eso).
    pub fn http_servidor(&self) -> Option<crate::http::HttpConfig> {
        if let Some(h) = self.http() {
            return Some(h);
        }
        let battle = self.battle.activo;
        if !(battle && self.battle.ranking_web) {
            self.panel()?;
        }
        let a = &self.actualizaciones;
        Some(crate::http::HttpConfig {
            dir: self
                .data_dir
                .parent()
                .filter(|_| !battle)
                .map(|p| p.join("actualizaciones"))
                .unwrap_or_else(|| PathBuf::from("actualizaciones-inexistente")),
            max_conexiones: a.max_conexiones.max(1),
            max_por_ip: a.max_por_ip.max(1),
            inactividad: std::time::Duration::from_secs(a.inactividad_seg.max(1)),
            duracion_max: std::time::Duration::from_secs(a.duracion_max_seg.max(1)),
        })
    }

    /// Carpeta de escritura efectiva.
    pub fn save_dir(&self) -> &Path {
        self.save_dir.as_deref().unwrap_or(&self.data_dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ejemplo_completo() {
        let c = Config::from_toml(include_str!("../../../server.toml.example")).unwrap();
        assert_eq!(c.data_dir, PathBuf::from("../Servidor"));
        assert_eq!(c.save_dir(), Path::new("run-data"));
        assert_eq!(c.network.bind, "0.0.0.0");
        assert_eq!(c.network.port, None);
        assert!(!c.compat.beta_packet_enabled && c.compat.login_estricto);
        assert_eq!(c.log.level, "info");
        assert!(c.compat.hogar_sacerdote && c.compat.ciudades_faccion);
        assert_eq!(c.compat.constitucion_minima_vida, 16);
    }

    /// D-074..D-076: un `server.toml` viejo (sin las claves nuevas y con `corregir_hogar`) sigue
    /// arrancando y toma los valores nuevos por defecto; el de despliegue también.
    #[test]
    fn opciones_nuevas_por_defecto() {
        let c = Config::from_toml("data_dir = \"x\"\n[compat]\ncorregir_hogar = true\n").unwrap();
        assert!(c.compat.hogar_sacerdote && c.compat.ciudades_faccion);
        assert_eq!(c.compat.constitucion_minima_vida, 16);
        let d = Config::from_toml(include_str!("../../../deploy/server.toml")).unwrap();
        assert!(d.compat.hogar_sacerdote && d.compat.ciudades_faccion);
        assert_eq!(d.compat.constitucion_minima_vida, 16);
        // D-079..D-089: activadas por defecto (sin la clave, en el ejemplo y en el despliegue).
        for x in [&c.compat, &d.compat, &Compat::default()] {
            assert!(x.validar_atributos_creacion && x.drop_probabilidad_por_objeto);
            assert!(x.distribucion_vida_013 && x.pocion_anti_estupidez);
            assert!(!x.tope_atributo_doble && x.oro_npc_sin_usuario_al_piso);
            assert!(x.facciones_013 && x.ignorar_fin_comercio_sin_comercio);
            assert!(x.sacerdotes_faccion && x.hogar_por_faccion);
            // D-544: sin contraseña no se entra, aunque el server.toml no diga nada.
            assert!(x.login_estricto && !x.beta_packet_enabled && !x.cuentas_de_ejemplo);
        }
    }

    #[test]
    fn minimo_y_overrides() {
        let c = Config::from_toml(
            "data_dir = \"/srv/ao\"\n[network]\nport = 8000\n[intervals]\nIntervaloNpcAI = 400\n[compat]\nbeta_packet_enabled = false\n",
        )
        .unwrap();
        assert_eq!(c.network.port, Some(8000));
        assert_eq!(c.intervals.get("IntervaloNpcAI"), Some(&400));
        assert!(!c.compat.beta_packet_enabled);
        assert_eq!(c.save_dir(), Path::new("/srv/ao"));
        assert!(Config::from_toml("data_dir=\"x\"\nfoo=1\n").is_err());
    }

    #[test]
    fn actualizaciones() {
        // Sin sección y sin carpeta al lado de data_dir: apagado.
        let c = Config::from_toml("data_dir = \"/no/existe/data\"\n").unwrap();
        assert_eq!(c.actualizaciones_dir(), None);
        assert!(c.http().is_none());
        // Carpeta explícita.
        let c = Config::from_toml(
            "data_dir = \"/x\"\n[actualizaciones]\ndir = \"/srv/act\"\nmax_por_ip = 2\n",
        )
        .unwrap();
        let h = c.http().unwrap();
        assert_eq!(h.dir, PathBuf::from("/srv/act"));
        assert_eq!(h.max_por_ip, 2);
        assert_eq!(h.max_conexiones, 32);
        // Por defecto: `actualizaciones/` al lado de data_dir, sólo si existe.
        let base = std::env::temp_dir().join(format!("ao-cfg-act-{}", std::process::id()));
        std::fs::create_dir_all(base.join("data")).unwrap();
        let toml = format!("data_dir = {:?}\n", base.join("data"));
        assert_eq!(
            Config::from_toml(&toml).unwrap().actualizaciones_dir(),
            None
        );
        std::fs::create_dir_all(base.join("actualizaciones")).unwrap();
        assert_eq!(
            Config::from_toml(&toml).unwrap().actualizaciones_dir(),
            Some(base.join("actualizaciones"))
        );
        let apagado = format!("{toml}[actualizaciones]\nhabilitado = false\n");
        assert_eq!(
            Config::from_toml(&apagado).unwrap().actualizaciones_dir(),
            None
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    /// D-449: `[admin] token`: vacío o corto = panel apagado; el token no aparece en `Debug`.
    #[test]
    fn admin_token() {
        let c = Config::from_toml("data_dir = \"/no/existe/data\"\n").unwrap();
        assert!(c.panel().is_none() && c.http_servidor().is_none());
        let c = Config::from_toml("data_dir = \"/x/data\"\n[admin]\ntoken = \"corto\"\n").unwrap();
        assert!(c.panel().is_none());
        let c = Config::from_toml(
            "data_dir = \"/no/existe/data\"\n[log]\ndir = \"/var/log/coverao\"\n[admin]\ntoken = \"un-token-bien-largo\"\n",
        )
        .unwrap();
        let p = c.panel().unwrap();
        assert_eq!(p.token, "un-token-bien-largo");
        assert_eq!(p.deploys_log, Some(PathBuf::from("/var/log/coverao/deploys.log")));
        // Sin carpeta de actualizaciones igual hay HTTP (sólo para el panel).
        assert!(c.http().is_none() && c.http_servidor().is_some());
        assert!(!format!("{c:?}").contains("un-token-bien-largo"));
        // El server.toml del repo no trae token (va en el del VPS).
        let d = Config::from_toml(include_str!("../../../deploy/server.toml")).unwrap();
        assert!(d.admin.token.is_empty());
    }
}
