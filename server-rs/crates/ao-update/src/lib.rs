//! Actualizador automático del cliente de CoverAO.
//!
//! El servidor del juego publica, en el mismo puerto del juego (HTTP), una carpeta con:
//!
//! ```text
//! manifiesto.json          lista firmada (ed25519) de archivos con tamaño y SHA-256
//! objetos/<sha256>         cada archivo, nombrado por su hash
//! ```
//!
//! Al abrir el cliente se llama a [`actualizar`] (o a [`Tarea::iniciar`] para hacerlo en
//! segundo plano mientras se dibuja una barra de progreso). Pasos:
//!
//! 1. [`preparar_arranque`]: borra el `.exe.old` de la actualización anterior y termina o
//!    deshace una aplicación que se haya cortado a mitad (corte de luz, proceso matado).
//! 2. Baja `manifiesto.json` y verifica la firma con la clave pública embebida. Si la
//!    versión no es mayor que la local, no hay nada que hacer.
//! 3. Compara cada archivo local con el manifiesto (tamaño y SHA-256) y baja sólo los que
//!    difieren a `.parche/v<versión>/`, con reintentos y reanudación (`Range`).
//! 4. Verifica TODO lo bajado. Recién ahí aplica: cada archivo viejo se mueve a un respaldo y
//!    el nuevo ocupa su lugar, con un diario (`aplicando.json`) que permite deshacer si algo
//!    falla. El ejecutable en uso se renombra a `.old` (Windows lo permite aunque esté abierto)
//!    y se escribe el nuevo: el resultado pide reiniciar.
//!
//! Si el servidor no responde, el resultado lo dice y el juego arranca igual con lo que tiene.
//! Guía de integración: `crates/ao-update/INTEGRACION.md`.

pub mod http;
pub mod manifiesto;

mod aplicar;
mod descarga;

pub use aplicar::{guardar_version, preparar_arranque, version_local, VersionLocal};
pub use ed25519_dalek::SigningKey;
pub use manifiesto::{Archivo, Contenido, Manifiesto};

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Nombre del manifiesto en la carpeta publicada.
pub const NOMBRE_MANIFIESTO: &str = "manifiesto.json";
/// Subcarpeta con los archivos, nombrados por su SHA-256.
pub const DIR_OBJETOS: &str = "objetos";
/// Carpeta temporal de descargas dentro de la carpeta del cliente.
pub const DIR_PARCHE: &str = ".parche";
/// Archivo con la versión instalada, dentro de la carpeta del cliente.
pub const ARCHIVO_VERSION: &str = "version-cliente.json";

/// Errores del actualizador.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// No se pudo hablar con el servidor.
    #[error("no se pudo conectar con el servidor de actualizaciones ({0})")]
    Red(String),
    /// El servidor mandó algo que no corresponde (p. ej. un archivo más grande que el publicado).
    #[error("el servidor mandó una respuesta inválida ({0})")]
    RespuestaInvalida(String),
    /// Uso interno: la conexión reutilizada se cayó antes de responder.
    #[error("el servidor no respondió ({0})")]
    SinRespuesta(String),
    /// La firma del manifiesto no corresponde a la clave del cliente.
    #[error("la firma de la actualización no es válida: puede estar adulterada, no se instala")]
    Firma,
    /// El manifiesto no se puede usar.
    #[error("la lista de archivos de la actualización es inválida: {0}")]
    Manifiesto(String),
    /// Un archivo bajado no coincide con el manifiesto.
    #[error("el archivo {ruta} bajado no coincide con el publicado")]
    Hash {
        /// Ruta del archivo.
        ruta: String,
    },
    /// Error de disco.
    #[error("error de disco: {0}")]
    Io(#[from] std::io::Error),
    /// El cliente se compiló sin clave pública: no puede verificar nada.
    #[error("este cliente se compiló sin la clave del actualizador")]
    SinClave,
    /// El servidor publica una versión más vieja que la instalada.
    #[error("el servidor publica la versión {servidor}, más vieja que la tuya ({local})")]
    VersionVieja {
        /// Versión del servidor.
        servidor: u64,
        /// Versión local.
        local: u64,
    },
}

/// Clave pública embebida al compilar: variable de entorno `COVERAO_CLAVE_PUBLICA` (base64).
/// El pipeline la calcula a partir del secreto `CLIENTE_CLAVE_FIRMA`.
pub fn clave_publica_embebida() -> Option<[u8; 32]> {
    option_env!("COVERAO_CLAVE_PUBLICA").and_then(manifiesto::clave_publica_desde_base64)
}

/// Parámetros del actualizador.
#[derive(Debug, Clone)]
pub struct Opciones {
    /// Servidor de actualizaciones, `host:puerto` (el mismo del juego).
    pub servidor: String,
    /// Carpeta del cliente (donde están `Graficos/`, `Init/`, etc.).
    pub dir: PathBuf,
    /// Ejecutable en uso. El archivo marcado como `ejecutable` en el manifiesto se escribe acá.
    /// `None`: se trata como un archivo más (`dir/ruta`).
    pub exe_actual: Option<PathBuf>,
    /// Clave pública ed25519 con la que se verifica el manifiesto.
    pub clave_publica: Option<[u8; 32]>,
    /// Tiempo máximo de conexión y de espera de datos.
    pub timeout: Duration,
    /// Reintentos por archivo (sin contar los que avanzan: una descarga que progresa no gasta
    /// intentos).
    pub reintentos: u32,
    /// Pausa entre reintentos.
    pub espera_reintento: Duration,
    /// Revisa todos los archivos aunque la versión sea la misma y baja los que falten o estén dañados.
    pub reparar: bool,
    /// Archivo (ruta del manifiesto) que se baja antes que los demás, para mostrarlo mientras tanto
    /// ([`Progreso::adelanto`]).
    pub primero: Option<String>,
    /// Cuánto espera a otro juego abierto que está actualizando la misma carpeta.
    pub espera_otro: Duration,
}

impl Opciones {
    /// Opciones para el ejecutable en uso: carpeta = la del `.exe`, clave = la embebida.
    pub fn para_este_ejecutable(servidor: impl Into<String>) -> std::io::Result<Self> {
        let exe = std::env::current_exe()?;
        let dir = exe
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| PathBuf::from("."));
        Ok(Self {
            servidor: servidor.into(),
            dir,
            exe_actual: Some(exe),
            clave_publica: clave_publica_embebida(),
            timeout: Duration::from_secs(10),
            reintentos: 5,
            espera_reintento: Duration::from_secs(2),
            reparar: false,
            primero: None,
            espera_otro: Duration::from_secs(10),
        })
    }

    /// Opciones para una carpeta cualquiera (tests, herramientas).
    pub fn para_carpeta(
        servidor: impl Into<String>,
        dir: impl Into<PathBuf>,
        clave: [u8; 32],
    ) -> Self {
        Self {
            servidor: servidor.into(),
            dir: dir.into(),
            exe_actual: None,
            clave_publica: Some(clave),
            timeout: Duration::from_secs(10),
            reintentos: 5,
            espera_reintento: Duration::from_millis(500),
            reparar: false,
            primero: None,
            espera_otro: Duration::from_secs(10),
        }
    }
}

/// Etapa en curso.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Fase {
    /// Pidiendo el manifiesto.
    #[default]
    Buscando,
    /// Comparando los archivos locales con el manifiesto.
    Comparando,
    /// Bajando archivos.
    Descargando,
    /// Verificando lo bajado.
    Verificando,
    /// Reemplazando archivos.
    Aplicando,
    /// Terminado.
    Listo,
}

impl Fase {
    /// Texto para mostrar.
    pub fn texto(self) -> &'static str {
        match self {
            Fase::Buscando => "Buscando actualizaciones...",
            Fase::Comparando => "Revisando tus archivos...",
            Fase::Descargando => "Descargando actualización...",
            Fase::Verificando => "Verificando la descarga...",
            Fase::Aplicando => "Instalando actualización...",
            Fase::Listo => "Listo",
        }
    }
}

/// Estado del progreso, para dibujar una barra.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Progreso {
    /// Etapa.
    pub fase: Fase,
    /// Archivo en curso (ruta del manifiesto).
    pub archivo: String,
    /// Archivos terminados en esta etapa.
    pub archivos_hechos: usize,
    /// Archivos de esta etapa.
    pub archivos_total: usize,
    /// Bytes terminados en esta etapa.
    pub bytes_hechos: u64,
    /// Bytes de esta etapa.
    pub bytes_total: u64,
    /// Dónde quedó [`Opciones::primero`] una vez bajado (todavía sin instalar).
    pub adelanto: Option<PathBuf>,
}

impl Progreso {
    /// Fracción completada de la etapa (0..=1).
    pub fn fraccion(&self) -> f32 {
        if self.bytes_total > 0 {
            (self.bytes_hechos as f64 / self.bytes_total as f64).min(1.0) as f32
        } else if self.archivos_total > 0 {
            (self.archivos_hechos as f64 / self.archivos_total as f64).min(1.0) as f32
        } else {
            0.0
        }
    }
}

/// Resultado final. Ninguno impide jugar: si no se pudo actualizar, se juega con lo que hay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Resultado {
    /// Ya estaba en la última versión.
    AlDia {
        /// Versión instalada (0 si no se conoce).
        version: u64,
    },
    /// El servidor no publica actualizaciones (no tiene `manifiesto.json`).
    SinActualizaciones,
    /// Se instaló una versión nueva.
    Actualizado {
        /// Versión instalada.
        version: u64,
        /// Texto de la versión.
        version_texto: String,
        /// Se reemplazó el ejecutable: hay que cerrar y volver a abrir (ver [`reiniciar`]).
        reiniciar: bool,
    },
    /// Se revisaron todos los archivos ([`Opciones::reparar`]) y se arreglaron los que hacía falta.
    Reparado {
        /// Archivos que se bajaron de nuevo.
        arreglados: usize,
        /// Archivos revisados.
        revisados: usize,
        /// Se reemplazó el ejecutable: hay que cerrar y volver a abrir.
        reiniciar: bool,
    },
    /// No se pudo contactar al servidor.
    SinServidor(String),
    /// Otro problema (firma, disco, archivo corrupto...). No se cambió nada.
    Fallo(String),
}

impl Resultado {
    /// Mensaje para el jugador.
    pub fn mensaje(&self) -> String {
        match self {
            Resultado::AlDia { .. } => "Tu cliente está actualizado.".into(),
            Resultado::SinActualizaciones => "El servidor no publica actualizaciones.".into(),
            Resultado::Actualizado {
                version_texto,
                reiniciar: true,
                ..
            } => format!("Se instaló la versión {version_texto}. El juego se va a reiniciar."),
            Resultado::Actualizado { version_texto, .. } => {
                format!("Se instaló la versión {version_texto}.")
            }
            Resultado::Reparado { arreglados: 0, revisados, .. } => {
                format!("Se revisaron {revisados} archivos y están todos bien.")
            }
            Resultado::Reparado { arreglados: 1, revisados, .. } => {
                format!("Se revisaron {revisados} archivos y se arregló uno.")
            }
            Resultado::Reparado { arreglados, revisados, .. } => {
                format!("Se revisaron {revisados} archivos y se arreglaron {arreglados}.")
            }
            Resultado::SinServidor(m) => format!(
                "No se pudo buscar actualizaciones ({m}). Podés jugar igual con la versión que tenés."
            ),
            Resultado::Fallo(m) => format!(
                "No se pudo actualizar: {m}. Podés jugar igual; se vuelve a intentar la próxima vez que abras el juego."
            ),
        }
    }
}

/// Qué hay publicado en el servidor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Busqueda {
    /// El servidor no tiene `manifiesto.json`.
    SinPublicar,
    /// La versión publicada es la instalada.
    AlDia,
    /// Hay una versión más nueva (firma ya verificada).
    Nueva(Manifiesto),
}

/// Baja y verifica el manifiesto y lo compara con `version_local`.
pub fn buscar_actualizacion(
    cliente: &mut http::Cliente,
    clave_publica: &[u8; 32],
    version_local: u64,
) -> Result<Busqueda, Error> {
    let Some(bytes) = cliente.get_todo(NOMBRE_MANIFIESTO, manifiesto::MAX_BYTES_MANIFIESTO)? else {
        return Ok(Busqueda::SinPublicar);
    };
    let m = manifiesto::verificar(&bytes, clave_publica)?;
    if m.contenido.version < version_local {
        return Err(Error::VersionVieja {
            servidor: m.contenido.version,
            local: version_local,
        });
    }
    if m.contenido.version == version_local {
        return Ok(Busqueda::AlDia);
    }
    Ok(Busqueda::Nueva(m))
}

/// Un solo juego por vez actualiza la carpeta. Se suelta al cerrar el archivo, también si el proceso muere. `Err`: lo tiene
/// otro. `Ok(None)`: no se pudo usar (carpeta de sólo lectura, por ejemplo) y se sigue como si no estuviera.
#[allow(clippy::incompatible_msrv)] // `File::try_lock` es de Rust 1.89 y el pipeline usa 1.97
fn candado(dir: &Path, espera: Duration) -> Result<Option<std::fs::File>, ()> {
    use std::fs::TryLockError;
    let Ok(f) = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(dir.join("actualizando.lock")) else {
        return Ok(None);
    };
    let hasta = std::time::Instant::now() + espera;
    loop {
        match f.try_lock() {
            Ok(()) => return Ok(Some(f)),
            Err(TryLockError::Error(_)) => return Ok(None),
            Err(TryLockError::WouldBlock) if std::time::Instant::now() >= hasta => return Err(()),
            Err(TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(200)),
        }
    }
}

/// Hace todo el proceso (ver la documentación del crate). Nunca entra en pánico: cualquier
/// problema termina en [`Resultado::SinServidor`] o [`Resultado::Fallo`] y el juego sigue.
pub fn actualizar(opc: &Opciones, progreso: &mut dyn FnMut(&Progreso)) -> Resultado {
    let antes = version_local(&opc.dir).map(|v| v.version);
    let Ok(_candado) = candado(&opc.dir, opc.espera_otro) else {
        return Resultado::Fallo("hay otro juego abierto que se está actualizando".into());
    };
    // Otro juego actualizó mientras se esperaba: éste todavía es el programa viejo.
    if let Some(v) = version_local(&opc.dir).filter(|v| Some(v.version) != antes) {
        return Resultado::Actualizado { version: v.version, version_texto: v.version_texto, reiniciar: true };
    }
    if let Err(e) = preparar_arranque(&opc.dir, opc.exe_actual.as_deref()) {
        return Resultado::Fallo(format!(
            "no se pudo terminar la actualización anterior: {e}"
        ));
    }
    let Some(clave) = opc.clave_publica else {
        return Resultado::Fallo(Error::SinClave.to_string());
    };
    let local = version_local(&opc.dir).map(|v| v.version).unwrap_or(0);
    progreso(&Progreso::default());
    let mut cliente = http::Cliente::new(opc.servidor.clone(), opc.timeout);
    let desde = if opc.reparar { 0 } else { local };
    let m = match buscar_actualizacion(&mut cliente, &clave, desde) {
        // Reparar no vuelve a una versión anterior a la instalada.
        Ok(Busqueda::Nueva(m)) if m.contenido.version < local => {
            return Resultado::Fallo(Error::VersionVieja { servidor: m.contenido.version, local }.to_string())
        }
        Ok(Busqueda::Nueva(m)) => m,
        Ok(Busqueda::AlDia) => return Resultado::AlDia { version: local },
        Ok(Busqueda::SinPublicar) => return Resultado::SinActualizaciones,
        Err(Error::Red(m)) => return Resultado::SinServidor(m),
        Err(e) => return Resultado::Fallo(e.to_string()),
    };
    match descarga::descargar_y_aplicar(opc, &mut cliente, &m.contenido, progreso) {
        Ok((reiniciar, arreglados)) => {
            progreso(&Progreso {
                fase: Fase::Listo,
                ..Default::default()
            });
            if m.contenido.version == local {
                return Resultado::Reparado { arreglados, revisados: m.contenido.archivos.len(), reiniciar };
            }
            Resultado::Actualizado {
                version: m.contenido.version,
                version_texto: m.contenido.version_texto.clone(),
                reiniciar,
            }
        }
        Err(Error::Red(m)) => Resultado::SinServidor(m),
        Err(e) => Resultado::Fallo(e.to_string()),
    }
}

/// Actualización corriendo en un hilo aparte: el juego consulta [`Tarea::progreso`] cada
/// cuadro para dibujar la barra y [`Tarea::resultado`] para saber si terminó.
pub struct Tarea {
    progreso: Arc<Mutex<Progreso>>,
    resultado: Arc<Mutex<Option<Resultado>>>,
}

impl Tarea {
    /// Arranca la actualización en un hilo nuevo.
    pub fn iniciar(opc: Opciones) -> Self {
        let progreso = Arc::new(Mutex::new(Progreso::default()));
        let resultado = Arc::new(Mutex::new(None));
        let (p, r) = (progreso.clone(), resultado.clone());
        std::thread::Builder::new()
            .name("actualizador".into())
            .spawn(move || {
                let res = actualizar(&opc, &mut |pr| {
                    if let Ok(mut g) = p.lock() {
                        *g = pr.clone();
                    }
                });
                if let Ok(mut g) = r.lock() {
                    *g = Some(res);
                }
            })
            .map(|_| ())
            .unwrap_or_else(|e| {
                if let Ok(mut g) = resultado.lock() {
                    *g = Some(Resultado::Fallo(format!("no se pudo crear el hilo: {e}")));
                }
            });
        Self {
            progreso,
            resultado,
        }
    }

    /// Último progreso informado.
    pub fn progreso(&self) -> Progreso {
        self.progreso.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// `Some` cuando terminó.
    pub fn resultado(&self) -> Option<Resultado> {
        self.resultado.lock().ok().and_then(|g| g.clone())
    }
}

/// Vuelve a abrir `exe` con los mismos argumentos. Quien llama tiene que salir enseguida
/// (`std::process::exit(0)`) para liberar la ventana y el `.exe.old`.
pub fn reiniciar(exe: &Path) -> std::io::Result<()> {
    std::process::Command::new(exe)
        .args(std::env::args_os().skip(1))
        .spawn()
        .map(|_| ())
}

/// SHA-256 (hex) de un archivo.
pub fn sha256_archivo(p: &Path) -> std::io::Result<String> {
    use sha2::Digest;
    use std::io::Read;
    let mut f = std::fs::File::open(p)?;
    let mut h = sha2::Sha256::new();
    let mut buf = vec![0u8; 256 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex(&h.finalize()))
}

/// SHA-256 (hex) de un buffer.
pub fn sha256_bytes(b: &[u8]) -> String {
    use sha2::Digest;
    hex(&sha2::Sha256::digest(b))
}

fn hex(b: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(b.len() * 2);
    for &x in b {
        s.push(H[(x >> 4) as usize] as char);
        s.push(H[(x & 15) as usize] as char);
    }
    s
}
