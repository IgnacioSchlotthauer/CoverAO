//! Servidor de CoverAO en Rust.
//!
//! Uso: `ao-server [ruta/a/server.toml]` (por defecto `server.toml` en el directorio actual).

use anyhow::Context;
use ao_server::config::Config;
use ao_server::net;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

fn init_logging(cfg: &Config) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(cfg.log.level.clone()));
    tracing_subscriber::fmt().with_env_filter(filter).init();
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

#[tokio::main(flavor = "multi_thread", worker_threads = 2)]
async fn main() -> anyhow::Result<()> {
    let path = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("server.toml"));
    let cfg = Config::load(&path).with_context(|| format!("cargando {}", path.display()))?;
    init_logging(&cfg);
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
    let mut handle = net::start(world, listener, net::Timers::default())?;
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
