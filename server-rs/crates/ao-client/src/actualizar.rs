//! Actualización automática al abrir el juego (crate `ao-update`).
//!
//! Corre antes de cargar los recursos. Sólo se intenta si:
//! - el ejecutable trae la clave pública de firma (los builds del pipeline la traen; uno local
//!   no, y entonces no se busca nada),
//! - `[juego] actualizar_al_iniciar` está activado, y
//! - los recursos son los de la carpeta del ejecutable (si `carpeta_recursos` apunta a otro
//!   lado, por ejemplo al desarrollar, no se toca nada).
//!
//! Nunca impide jugar: si el servidor no responde o algo falla, el lanzador lo dice y se entra con lo que hay.

use std::path::PathBuf;

use macroquad::prelude::*;

use crate::config::{self, Config};
use crate::lanzador::{Lanzador, Pedido};
use crate::novedades;
use crate::registro;

/// Con este argumento se revisan todos los archivos al abrir (el botón Reparar del inicio, C-283).
const REPARAR: &str = "--reparar";

/// Los recursos son los de la carpeta del programa: los únicos que se actualizan.
fn carpeta_propia(cfg: &Config) -> bool {
    let otra = cfg.juego.carpeta_recursos.trim();
    otra.is_empty() || std::fs::canonicalize(otra).ok() == std::fs::canonicalize(config::carpeta_exe()).ok()
}

/// ¿Sirve de algo el botón Reparar?
pub fn puede_reparar(cfg: &Config) -> bool {
    ao_update::clave_publica_embebida().is_some() && carpeta_propia(cfg)
}

/// Vuelve a abrir el juego (`exe`) y cierra éste. Sólo vuelve si no se pudo.
fn reabrir(exe: std::io::Result<PathBuf>, con: Option<&str>) -> std::io::Result<()> {
    // `--reparar` vale una vez.
    let mut args: Vec<_> = std::env::args_os().skip(1).filter(|a| a != REPARAR).collect();
    args.extend(con.map(Into::into));
    std::process::Command::new(exe?).args(args).spawn()?;
    std::process::exit(0)
}

/// Cierra el juego y lo vuelve a abrir revisando los archivos. Sólo vuelve si no se pudo.
pub fn reparar() -> std::io::Result<()> {
    reabrir(std::env::current_exe(), Some(REPARAR))
}

/// Con qué sigue el juego después del lanzador.
#[derive(Default)]
pub struct Salida {
    /// Algo que contarle al jugador.
    pub aviso: Option<String>,
    /// Tocó "Crear cuenta".
    pub crear_cuenta: bool,
}

/// Muestra el lanzador ([`crate::lanzador`]) mientras busca e instala actualizaciones, hasta que se toca Jugar.
pub async fn al_iniciar(cfg: &mut Config) -> Salida {
    if std::env::var_os("COVERAO_DEMO_LANZADOR").is_some() {
        return demo(cfg).await;
    }
    let mut reparar = std::env::args_os().any(|a| a == REPARAR);
    let mut buscar = cfg.juego.actualizar_al_iniciar || reparar;
    if !carpeta_propia(cfg) {
        registro::info("actualizaciones: los recursos están en otra carpeta; no se buscan");
        return Salida::default();
    }
    if ao_update::clave_publica_embebida().is_none() {
        registro::info("actualizaciones: ejecutable sin clave de firma; no se buscan");
        return Salida::default();
    }
    let dir = config::carpeta_exe();
    // Antes de reemplazarlo: en Linux, después, `current_exe` da el viejo.
    let mut exe = Some(std::env::current_exe());
    // La versión de este programa. Si cambia sola la instaló otro juego abierto, y éste quedó viejo.
    let mut instalada = ao_update::version_local(&dir);
    let Some(mut l) = Lanzador::nuevo(novedades::de_la_carpeta(&dir), &novedades::vistas(&dir), version(&dir), cfg) else {
        registro::error("lanzador: no se pudieron abrir las letras");
        return Salida::default();
    };
    // Cada vuelta es una búsqueda: la del comienzo, y las de Reparar y Reintentar.
    loop {
        let mut opc = match ao_update::Opciones::para_este_ejecutable(cfg.direccion_mundo()) {
            Ok(o) => o,
            Err(e) => {
                registro::error(&format!("actualizaciones: {e}"));
                return Salida::default();
            }
        };
        opc.timeout = std::time::Duration::from_secs(5);
        opc.reparar = reparar;
        // Las novedades se bajan primero, para leerlas mientras llega lo demás.
        opc.primero = Some(novedades::ARCHIVO.to_string());
        let mut p = ao_update::Progreso::default();
        let resultado = if buscar {
            let tarea = ao_update::Tarea::iniciar(opc);
            loop {
                let r = tarea.resultado();
                p = tarea.progreso();
                if let Some(r) = r {
                    break r;
                }
                l.cuadro(&p, None, cfg, false);
                l.siguiente(cfg).await;
            }
        } else {
            ao_update::Resultado::SinActualizaciones
        };
        registro::info(&format!("actualizaciones: {}", resultado.mensaje()));
        use ao_update::Resultado as Res;
        let mut aviso = None;
        if let Res::Actualizado { reiniciar: true, .. } | Res::Reparado { reiniciar: true, .. } = resultado {
            // Se reemplazó el ejecutable: se abre el nuevo y se cierra éste.
            if let Err(e) = reabrir(exe.take().unwrap_or_else(std::env::current_exe), None) {
                aviso = Some(format!("Se instaló una versión nueva pero no se pudo volver a abrir el juego ({e}). Cerralo y abrilo de nuevo."));
            }
        }
        l.poner_version(version(&dir));
        let directo = cfg.juego.entrar_directo && !reparar && !matches!(resultado, Res::SinServidor(_) | Res::Fallo(_));
        if matches!(resultado, Res::Actualizado { .. } | Res::Reparado { .. }) {
            instalada = ao_update::version_local(&dir);
        }
        let pedido = if directo || aviso.is_some() { Pedido::Jugar } else { l.esperar(&p, &resultado, cfg).await };
        match pedido {
            Pedido::Jugar | Pedido::CrearCuenta => {
                if aviso.is_none() && ao_update::version_local(&dir) != instalada {
                    registro::info("actualizaciones: las instaló otro juego abierto; se vuelve a abrir");
                    if let Err(e) = reabrir(exe.take().unwrap_or_else(std::env::current_exe), None) {
                        aviso = Some(format!("Otro juego abierto instaló una versión nueva y no se pudo volver a abrir éste ({e}). Cerralo y abrilo de nuevo."));
                    }
                }
                // Este cuadro queda a la vista mientras se abren los recursos.
                l.cuadro(&p, Some(&resultado), cfg, true);
                next_frame().await;
                novedades::marcar_vistas(&dir);
                return Salida { aviso, crear_cuenta: pedido == Pedido::CrearCuenta };
            }
            Pedido::Reparar => (buscar, reparar) = (true, true),
            Pedido::Reintentar => buscar = true,
        }
    }
}

/// La versión instalada, para el pie del lanzador.
fn version(dir: &std::path::Path) -> String {
    format!("{} {}  ·  {}", crate::app::NOMBRE_JUEGO, env!("CARGO_PKG_VERSION"), crate::pantalla::leer_parche(dir).texto)
}

/// Sólo para desarrollo: `COVERAO_DEMO_LANZADOR=buscando|comparando|bajando|listo|apagado|fallo|sinred` muestra esa etapa con las
/// novedades de `COVERAO_DEMO_NOVEDADES` (un archivo) y espera a que se toque Jugar.
async fn demo(cfg: &mut Config) -> Salida {
    use ao_update::{Fase, Progreso, Resultado};
    let etapa = std::env::var("COVERAO_DEMO_LANZADOR").unwrap_or_default();
    let texto = std::env::var_os("COVERAO_DEMO_NOVEDADES").and_then(|r| std::fs::read_to_string(r).ok()).unwrap_or_default();
    let Some(mut l) = Lanzador::nuevo(novedades::leer(&texto), &[], format!("{} {}  ·  Parche de prueba", crate::app::NOMBRE_JUEGO, env!("CARGO_PKG_VERSION")), cfg) else {
        return Salida::default();
    };
    let desde = get_time();
    let res = match etapa.as_str() {
        "listo" => Some(Resultado::AlDia { version: 1 }),
        "apagado" => Some(Resultado::SinActualizaciones),
        "fallo" => Some(Resultado::Fallo("error de disco: no hay espacio".into())),
        "sinred" => Some(Resultado::SinServidor("tiempo agotado".into())),
        _ => None,
    };
    loop {
        let t = get_time() - desde;
        let p = match etapa.as_str() {
            "comparando" => Progreso { fase: Fase::Comparando, archivos_hechos: 4170, archivos_total: 5393, ..Default::default() },
            "bajando" => {
                let total = 88u64 << 20;
                Progreso { fase: Fase::Descargando, bytes_hechos: ((30.0 + t * 1.8) * 1_048_576.0) as u64 % total, bytes_total: total, archivos_total: 300, ..Default::default() }
            }
            _ => Progreso::default(),
        };
        if let Some(q @ (Pedido::Jugar | Pedido::CrearCuenta)) = l.cuadro(&p, res.as_ref(), cfg, false) {
            return Salida { aviso: None, crear_cuenta: q == Pedido::CrearCuenta };
        }
        l.siguiente(cfg).await;
    }
}
