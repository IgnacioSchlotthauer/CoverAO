//! Panel de estado del servidor (D-449): una página (`/estado`) y un JSON (`/estado.json`)
//! servidos por el HTTP del puerto del juego (ver [`crate::http`]), protegidos con el token de
//! `[admin] token` de `server.toml`. Sin token configurado no existen (404).
//!
//! Costo en el loop de juego: una vez por segundo arma una [`Instantanea`] (jugadores, mapas,
//! tiempos del loop y tráfico) y la publica reemplazando un `Arc` (un `Mutex` que se toma una vez
//! por segundo desde el juego y una vez por pedido desde el HTTP; nunca en el camino de cada
//! paquete). CPU y memoria se leen de `/proc/self` al atender el pedido, fuera del juego. Los
//! avisos y errores recientes del log los junta una capa de `tracing` ([`Avisos`]) que sólo se
//! activa con eventos WARN o ERROR.

use ao_game::World;
use serde::Serialize;
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Largo mínimo del token: uno más corto se ignora (el panel queda apagado) para no exponerlo
/// con una contraseña adivinable.
pub const TOKEN_MINIMO: usize = 12;

/// Avisos y errores que se guardan para el panel.
pub const MAX_AVISOS: usize = 60;

/// Comparación en tiempo constante (no corta en el primer byte distinto). El largo del token
/// configurado no se oculta, sólo su contenido.
pub fn token_igual(dado: &str, esperado: &str) -> bool {
    let (a, b) = (dado.as_bytes(), esperado.as_bytes());
    let mut dif = (a.len() ^ b.len()) as u64;
    for (i, &y) in b.iter().enumerate() {
        let x = a.get(i).copied().unwrap_or(0);
        dif |= (x ^ y) as u64;
    }
    dif == 0 && !b.is_empty()
}

/// Un jugador conectado.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Jugador {
    pub nombre: String,
    pub mapa: i16,
    pub x: i16,
    pub y: i16,
    pub nivel: u8,
    pub clase: String,
    /// `true` si es GM (cualquier rango).
    pub gm: bool,
}

/// Tiempos del loop de juego en la última ventana (~1 s).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Loop {
    /// Vueltas del loop por segundo (eventos de red + timers).
    pub vueltas_seg: f64,
    /// Ticks de `GameTimer` (40 ms) por segundo: ~25 si el servidor da abasto.
    pub ticks_juego_seg: f64,
    /// Tiempo promedio de proceso de una vuelta, en ms.
    pub ms_promedio: f64,
    /// La vuelta más lenta de la ventana, en ms.
    pub ms_max: f64,
    /// La vuelta más lenta desde que arrancó, en ms.
    pub ms_max_historico: f64,
    /// Porcentaje del tiempo que el loop estuvo trabajando (no esperando).
    pub ocupado_pct: f64,
}

/// Tráfico del juego en la última ventana (~1 s). "Lecturas" son lecturas del socket (cada una
/// puede traer uno o varios paquetes del protocolo).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Red {
    pub lecturas_seg: f64,
    pub bytes_entrada_seg: f64,
    pub envios_seg: f64,
    pub bytes_salida_seg: f64,
    pub conexiones: usize,
}

/// Lo que arma el loop de juego una vez por segundo.
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Instantanea {
    /// Momento en que se armó (segundos Unix).
    pub generado_unix: i64,
    pub jugadores: Vec<Jugador>,
    /// Mapa → jugadores conectados en él.
    pub por_mapa: BTreeMap<i16, usize>,
    pub npcs_vivos: i32,
    pub record_usuarios: i32,
    pub loop_juego: Loop,
    pub red: Red,
}

/// Mediciones del loop entre dos instantáneas. Vive dentro del task de juego (sin locks).
#[derive(Debug)]
pub struct Medidor {
    desde: Instant,
    vueltas: u64,
    ticks_juego: u64,
    ocupado: Duration,
    max: Duration,
    max_historico: Duration,
    lecturas: u64,
    bytes_in: u64,
    envios: u64,
    bytes_out: u64,
}

impl Default for Medidor {
    fn default() -> Self {
        Self::new()
    }
}

impl Medidor {
    pub fn new() -> Self {
        Self {
            desde: Instant::now(),
            vueltas: 0,
            ticks_juego: 0,
            ocupado: Duration::ZERO,
            max: Duration::ZERO,
            max_historico: Duration::ZERO,
            lecturas: 0,
            bytes_in: 0,
            envios: 0,
            bytes_out: 0,
        }
    }

    /// Una vuelta del loop que tardó `d` en procesarse.
    pub fn vuelta(&mut self, d: Duration, tick_juego: bool) {
        self.vueltas += 1;
        self.ticks_juego += tick_juego as u64;
        self.ocupado += d;
        self.max = self.max.max(d);
        self.max_historico = self.max_historico.max(d);
    }

    pub fn entrada(&mut self, bytes: usize) {
        self.lecturas += 1;
        self.bytes_in += bytes as u64;
    }

    pub fn salida(&mut self, bytes: usize) {
        self.envios += 1;
        self.bytes_out += bytes as u64;
    }

    /// Cierra la ventana: devuelve tiempos y tráfico por segundo y empieza otra.
    pub fn cerrar(&mut self, conexiones: usize) -> (Loop, Red) {
        let seg = self.desde.elapsed().as_secs_f64().max(1e-3);
        let ms = |d: Duration| d.as_secs_f64() * 1000.0;
        let l = Loop {
            vueltas_seg: self.vueltas as f64 / seg,
            ticks_juego_seg: self.ticks_juego as f64 / seg,
            ms_promedio: if self.vueltas > 0 {
                ms(self.ocupado) / self.vueltas as f64
            } else {
                0.0
            },
            ms_max: ms(self.max),
            ms_max_historico: ms(self.max_historico),
            ocupado_pct: (self.ocupado.as_secs_f64() / seg * 100.0).min(100.0),
        };
        let r = Red {
            lecturas_seg: self.lecturas as f64 / seg,
            bytes_entrada_seg: self.bytes_in as f64 / seg,
            envios_seg: self.envios as f64 / seg,
            bytes_salida_seg: self.bytes_out as f64 / seg,
            conexiones,
        };
        let hist = self.max_historico;
        *self = Self::new();
        self.max_historico = hist;
        (l, r)
    }
}

/// Arma la instantánea del mundo (una vez por segundo desde el loop de juego).
pub fn instantanea(world: &World, loop_juego: Loop, red: Red) -> Instantanea {
    let mut jugadores = Vec::new();
    let mut por_mapa = BTreeMap::new();
    let ultimo = (world.last_user.max(0) as usize).min(world.users.len().saturating_sub(1));
    for u in world.users.iter().take(ultimo + 1).skip(1) {
        if !u.flags.user_logged {
            continue;
        }
        *por_mapa.entry(u.pos.map).or_insert(0) += 1;
        jugadores.push(Jugador {
            nombre: u.name.clone(),
            mapa: u.pos.map,
            x: u.pos.x,
            y: u.pos.y,
            nivel: u.stats.elv,
            clase: ao_data::consts::clase_nombre(u.clase.clamp(0, 255) as u8).to_string(),
            gm: {
                use ao_data::consts::player_type as pt;
                u.flags.privilegios & (pt::CONSEJERO | pt::SEMI_DIOS | pt::DIOS | pt::ADMIN | pt::ROLE_MASTER) != 0
            },
        });
    }
    jugadores.sort_by(|a, b| a.nombre.cmp(&b.nombre));
    Instantanea {
        generado_unix: chrono::Utc::now().timestamp(),
        jugadores,
        por_mapa,
        npcs_vivos: world.num_npcs,
        record_usuarios: world.record_usuarios,
        loop_juego,
        red,
    }
}

/// Un aviso o error del log.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Aviso {
    /// Hora local `AAAA-MM-DD HH:MM:SS`.
    pub hora: String,
    pub nivel: &'static str,
    pub origen: String,
    pub mensaje: String,
}

/// Los últimos [`MAX_AVISOS`] avisos y errores del log (capa de `tracing`).
#[derive(Debug, Default)]
pub struct Avisos {
    lista: Mutex<VecDeque<Aviso>>,
}

impl Avisos {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn agregar(&self, a: Aviso) {
        if let Ok(mut l) = self.lista.lock() {
            if l.len() >= MAX_AVISOS {
                l.pop_front();
            }
            l.push_back(a);
        }
    }

    /// Del más nuevo al más viejo.
    pub fn recientes(&self) -> Vec<Aviso> {
        self.lista
            .lock()
            .map(|l| l.iter().rev().cloned().collect())
            .unwrap_or_default()
    }
}

/// Capa de `tracing` que guarda los WARN y ERROR en [`Avisos`].
pub struct CapaAvisos(pub Arc<Avisos>);

struct Texto(String);

impl tracing::field::Visit for Texto {
    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
        use std::fmt::Write;
        if field.name() == "message" {
            let _ = write!(self.0, "{value:?}");
        } else {
            let _ = write!(self.0, " {}={value:?}", field.name());
        }
    }
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        if field.name() == "message" {
            self.0.push_str(value);
        } else {
            self.0.push_str(&format!(" {}={value}", field.name()));
        }
    }
}

impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for CapaAvisos {
    fn on_event(
        &self,
        ev: &tracing::Event<'_>,
        _ctx: tracing_subscriber::layer::Context<'_, S>,
    ) {
        let m = ev.metadata();
        let nivel = match *m.level() {
            tracing::Level::ERROR => "ERROR",
            tracing::Level::WARN => "WARN",
            _ => return,
        };
        let mut t = Texto(String::new());
        ev.record(&mut t);
        let mut mensaje = t.0.trim().to_string();
        if mensaje.len() > 500 {
            let mut corte = 500;
            while !mensaje.is_char_boundary(corte) {
                corte -= 1;
            }
            mensaje.truncate(corte);
            mensaje.push('…');
        }
        self.0.agregar(Aviso {
            hora: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            nivel,
            origen: m.target().to_string(),
            mensaje,
        });
    }
}

/// Uso del proceso (Linux: `/proc/self`).
#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Proceso {
    /// CPU desde el pedido anterior (o promedio desde que arrancó), en % de un núcleo.
    pub cpu_pct: Option<f64>,
    /// CPU promedio desde que arrancó, en % de un núcleo.
    pub cpu_pct_promedio: Option<f64>,
    /// Memoria residente, en MB.
    pub rss_mb: Option<f64>,
    pub hilos: Option<u32>,
}

/// Segundos de CPU (usuario + sistema) del proceso. Supone `CLK_TCK = 100` (el de todos los
/// Linux de escritorio y servidor).
fn cpu_segundos() -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/stat").ok()?;
    // El nombre del proceso va entre paréntesis y puede tener espacios: se corta después del ')'.
    let resto = &s[s.rfind(')')? + 2..];
    let campos: Vec<&str> = resto.split_whitespace().collect();
    // Después del ')': estado (3), ... utime es el campo 14 y stime el 15 del total.
    let ut: f64 = campos.get(11)?.parse().ok()?;
    let st: f64 = campos.get(12)?.parse().ok()?;
    Some((ut + st) / 100.0)
}

fn status_campo(nombre: &str) -> Option<f64> {
    let s = std::fs::read_to_string("/proc/self/status").ok()?;
    let l = s.lines().find(|l| l.starts_with(nombre))?;
    l[nombre.len()..].split_whitespace().next()?.parse().ok()
}

/// Versión compilada: la del paquete y, si se compiló en GitHub Actions, el commit.
pub fn version_compilada() -> String {
    let base = env!("CARGO_PKG_VERSION");
    match option_env!("GITHUB_SHA") {
        Some(sha) if sha.len() >= 7 => format!("{base} ({})", &sha[..7]),
        _ => base.to_string(),
    }
}

/// Configuración del panel.
#[derive(Clone)]
pub struct PanelConfig {
    pub token: String,
    /// `deploys.log` que escribe `coverao-deploy` (último despliegue).
    pub deploys_log: Option<PathBuf>,
    /// Sólo en el battle: la carpeta de los registros, para `/balance.json` (D-518).
    pub battle_logs: Option<PathBuf>,
}

impl std::fmt::Debug for PanelConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PanelConfig")
            .field("token", &"***")
            .field("deploys_log", &self.deploys_log)
            .finish()
    }
}

/// Estado compartido entre el loop de juego (escribe) y el HTTP (lee).
pub struct Panel {
    cfg: PanelConfig,
    inicio: Instant,
    inicio_unix: i64,
    snap: Mutex<Arc<Instantanea>>,
    avisos: Arc<Avisos>,
    cpu_prev: Mutex<Option<(Instant, f64)>>,
}

/// Todo lo que muestra el panel (lo que devuelve `/estado.json`).
#[derive(Debug, Clone, Serialize)]
pub struct Estado {
    pub version: String,
    pub inicio_unix: i64,
    pub uptime_seg: u64,
    pub ultimo_despliegue: Option<String>,
    pub proceso: Proceso,
    #[serde(flatten)]
    pub juego: Instantanea,
    pub avisos: Vec<Aviso>,
    /// Si es el battle: el panel muestra además el reporte de balance.
    pub battle: bool,
}

impl std::fmt::Debug for Panel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Nunca mostrar el token.
        f.debug_struct("Panel").finish_non_exhaustive()
    }
}

impl Panel {
    pub fn new(cfg: PanelConfig, avisos: Arc<Avisos>) -> Arc<Self> {
        Arc::new(Self {
            cfg,
            inicio: Instant::now(),
            inicio_unix: chrono::Utc::now().timestamp(),
            snap: Mutex::new(Arc::new(Instantanea::default())),
            avisos,
            cpu_prev: Mutex::new(None),
        })
    }

    /// `true` si `dado` es el token configurado.
    pub fn autorizado(&self, dado: &str) -> bool {
        token_igual(dado, &self.cfg.token)
    }

    /// La publica el loop de juego.
    pub fn publicar(&self, s: Instantanea) {
        if let Ok(mut g) = self.snap.lock() {
            *g = Arc::new(s);
        }
    }

    fn proceso(&self) -> Proceso {
        let ahora = Instant::now();
        let cpu = cpu_segundos();
        let vivo = self.inicio.elapsed().as_secs_f64().max(1e-3);
        let promedio = cpu.map(|c| c / vivo * 100.0);
        let reciente = match (cpu, self.cpu_prev.lock()) {
            (Some(c), Ok(mut prev)) => {
                let r = match *prev {
                    Some((t, c0)) if ahora.duration_since(t) >= Duration::from_millis(500) => {
                        Some((c - c0) / ahora.duration_since(t).as_secs_f64() * 100.0)
                    }
                    _ => promedio,
                };
                let renovar = match *prev {
                    Some((t, _)) => ahora.duration_since(t) >= Duration::from_millis(500),
                    None => true,
                };
                if renovar {
                    *prev = Some((ahora, c));
                }
                r
            }
            _ => None,
        };
        let r1 = |x: f64| (x * 10.0).round() / 10.0;
        Proceso {
            cpu_pct: reciente.map(r1),
            cpu_pct_promedio: promedio.map(r1),
            rss_mb: status_campo("VmRSS:").map(|kb| r1(kb / 1024.0)),
            hilos: status_campo("Threads:").map(|n| n as u32),
        }
    }

    fn ultimo_despliegue(&self) -> Option<String> {
        let p = self.cfg.deploys_log.as_ref()?;
        let t = std::fs::read_to_string(p).ok()?;
        t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string())
    }

    /// Todo el estado (para el JSON y la página).
    pub fn estado(&self) -> Estado {
        let juego = self
            .snap
            .lock()
            .map(|g| (**g).clone())
            .unwrap_or_default();
        Estado {
            version: version_compilada(),
            inicio_unix: self.inicio_unix,
            uptime_seg: self.inicio.elapsed().as_secs(),
            ultimo_despliegue: self.ultimo_despliegue(),
            proceso: self.proceso(),
            juego,
            avisos: self.avisos.recientes(),
            battle: self.cfg.battle_logs.is_some(),
        }
    }

    /// `/balance.json` del battle: el reporte de los últimos `dias`. En el mundo, `None`. Lee los
    /// registros en un hilo aparte: con meses de peleas son varios MB.
    pub async fn balance(&self, dias: u32, parejo: bool) -> Option<Vec<u8>> {
        let logs = self.cfg.battle_logs.clone()?;
        let armar = move || serde_json::to_vec(&crate::balance::reporte(&logs, dias, parejo)).ok();
        tokio::task::spawn_blocking(armar).await.ok()?
    }

    pub fn json(&self) -> Vec<u8> {
        serde_json::to_vec_pretty(&self.estado()).unwrap_or_else(|_| b"{}".to_vec())
    }
}

/// Página del panel: se actualiza sola pidiendo `/estado.json` con el mismo token.
pub const PAGINA: &str = include_str!("estado.html");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn token_en_tiempo_constante() {
        assert!(token_igual("secreto-largo-123", "secreto-largo-123"));
        assert!(!token_igual("secreto-largo-12", "secreto-largo-123"));
        assert!(!token_igual("secreto-largo-1234", "secreto-largo-123"));
        assert!(!token_igual("Secreto-largo-123", "secreto-largo-123"));
        assert!(!token_igual("", "secreto-largo-123"));
        // Un token vacío nunca autoriza (aunque no debería llegar acá: vacío = panel apagado).
        assert!(!token_igual("", ""));
    }

    #[test]
    fn medidor_por_segundo() {
        let mut m = Medidor::new();
        m.vuelta(Duration::from_millis(2), true);
        m.vuelta(Duration::from_millis(6), false);
        m.entrada(50);
        m.salida(40);
        m.salida(60);
        std::thread::sleep(Duration::from_millis(20));
        let (l, r) = m.cerrar(3);
        assert!(l.vueltas_seg > 0.0 && l.ticks_juego_seg > 0.0);
        assert!((l.ms_promedio - 4.0).abs() < 0.01);
        assert!((l.ms_max - 6.0).abs() < 0.01);
        assert_eq!(r.conexiones, 3);
        assert!(r.bytes_salida_seg > r.bytes_entrada_seg);
        // La ventana nueva empieza vacía pero se acuerda del máximo histórico.
        let (l2, _) = m.cerrar(0);
        assert_eq!(l2.ms_max, 0.0);
        assert!((l2.ms_max_historico - 6.0).abs() < 0.01);
    }

    #[test]
    fn avisos_acotados() {
        let a = Avisos::new();
        for i in 0..MAX_AVISOS + 5 {
            a.agregar(Aviso {
                hora: String::new(),
                nivel: "WARN",
                origen: "x".into(),
                mensaje: i.to_string(),
            });
        }
        let r = a.recientes();
        assert_eq!(r.len(), MAX_AVISOS);
        assert_eq!(r[0].mensaje, (MAX_AVISOS + 4).to_string());
    }
}
