//! Servidor de CoverAO en Rust.
//!
//! Uso: `ao-server [ruta/a/server.toml]` (por defecto `server.toml` en el directorio actual).

use anyhow::Context;
use ao_server::config::Config;
use ao_server::net;
use std::path::{Path, PathBuf};
use tracing_subscriber::EnvFilter;

/// Logs a stdout y, si `[log] dir` está configurado, también a `dir/ao-server.log.AAAA-MM-DD`
/// (un archivo por día). El guard devuelto tiene que vivir hasta el final de `main` para que
/// se vacíe el buffer del escritor en segundo plano.
fn init_logging(
    cfg: &Config,
    avisos: std::sync::Arc<ao_server::estado::Avisos>,
) -> anyhow::Result<Option<tracing_appender::non_blocking::WorkerGuard>> {
    use tracing_subscriber::layer::SubscriberExt;
    use tracing_subscriber::util::SubscriberInitExt;
    use tracing_subscriber::Layer;
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(cfg.log.level.clone()));
    let stdout = tracing_subscriber::fmt::layer().boxed();
    let (archivo, guard) = match &cfg.log.dir {
        Some(dir) => {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("creando carpeta de logs {}", dir.display()))?;
            let (nb, guard) = tracing_appender::non_blocking(tracing_appender::rolling::daily(
                dir,
                "ao-server.log",
            ));
            let capa = tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(nb)
                .boxed();
            (Some(capa), Some(guard))
        }
        None => (None, None),
    };
    tracing_subscriber::registry()
        .with(filter)
        .with(stdout)
        .with(archivo)
        // D-449: los WARN/ERROR también quedan en memoria para el panel de estado.
        .with(ao_server::estado::CapaAvisos(avisos))
        .init();
    Ok(guard)
}

async fn wait_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        let mut term = signal(SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

/// `ao-server balance battle.toml [días] [parejo]`: el reporte de balance del battle en la consola.
fn imprimir_balance() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(2).collect();
    let path = args.first().map_or("/etc/coverao/battle.toml", String::as_str);
    let cfg = Config::load(Path::new(path)).with_context(|| format!("cargando {path}"))?;
    let dias = args.iter().skip(1).find_map(|a| a.parse().ok()).unwrap_or(7);
    let parejo = args.iter().any(|a| a == "parejo");
    use std::io::Write;
    // Con `| head` la salida se corta antes: no es un error.
    let _ = write!(std::io::stdout(), "{}", ao_server::balance::reporte(&cfg.battle_logs(), dias, parejo));
    Ok(())
}

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).is_some_and(|a| a == "balance") {
        return imprimir_balance();
    }
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("server.toml"));
    let cfg = Config::load(&path).with_context(|| format!("cargando {}", path.display()))?;
    let avisos = ao_server::estado::Avisos::new();
    let _log_guard = init_logging(&cfg, avisos.clone())?;
    tracing::info!(
        data_dir = %cfg.data_dir.display(),
        save_dir = %cfg.save_dir().display(),
        "CoverAO server (Rust) iniciando"
    );
    let t0 = std::time::Instant::now();
    let world = ao_server::build_world(&cfg)?;
    let port = cfg
        .network
        .port
        .unwrap_or(world.data.server_ini.puerto as u16);
    tracing::info!(
        "Mundo cargado en {:?}: {} mapas, {} NPCs",
        t0.elapsed(),
        world.num_maps(),
        world.num_npcs
    );
    let listener = net::bind(&format!("{}:{}", cfg.network.bind, port)).await?;
    world.log_server_iniciado();
    match cfg.http() {
        Some(h) => tracing::info!(
            "Actualizaciones del cliente: sirviendo {} por HTTP en el puerto del juego",
            h.dir.display()
        ),
        None => tracing::info!("Actualizaciones del cliente: desactivadas (no hay carpeta)"),
    }
    // D-449: panel de estado en /estado (el token nunca se loguea).
    let panel = cfg
        .panel()
        .map(|p| ao_server::estado::Panel::new(p, avisos.clone()));
    if panel.is_some() {
        tracing::info!("Panel de estado: /estado en el puerto del juego (con el token de [admin])");
    } else if !cfg.admin.token.trim().is_empty() {
        tracing::warn!(
            "Panel de estado apagado: el token de [admin] tiene que tener al menos {} caracteres",
            ao_server::estado::TOKEN_MINIMO
        );
    }
    let http = cfg.http_servidor();
    // D-531: la voz va por UDP en el mismo número de puerto. Sin ella, el juego anda igual.
    let voz = if cfg.voz.activo {
        match tokio::net::UdpSocket::bind((cfg.network.bind.as_str(), port)).await {
            Ok(s) => {
                tracing::info!("Chat de voz: UDP {port}");
                Some((s, cfg.voz.clone()))
            }
            Err(e) => {
                tracing::warn!("Sin chat de voz: no se pudo abrir el puerto UDP {port}: {e}");
                None
            }
        }
    } else {
        None
    };
    let mut handle =
        net::start_con_voz(world, listener, net::Timers::default(), http, panel, voz)?;
    tracing::info!("Escuchando en {}", handle.local_addr);
    tokio::select! {
        _ = wait_signal() => {}
        _ = handle.stopped() => {}
    }
    tracing::info!("Apagando...");
    let _world = handle.shutdown().await;
    // Deja que las tareas de escritura manden los últimos paquetes y cierren los sockets.
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    tracing::info!("Servidor detenido");
    Ok(())
}
