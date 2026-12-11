//! Servidor de CoverAO en Rust.
//!
//! Uso: `ao-server [ruta/a/server.toml]` (por defecto `server.toml` en el directorio actual).

mod config;

use anyhow::Context;
use config::Config;
use std::path::PathBuf;
use tracing_subscriber::EnvFilter;

fn init_logging(cfg: &Config) {
    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(cfg.log.level.clone()));
    tracing_subscriber::fmt().with_env_filter(filter).init();
}

fn main() -> anyhow::Result<()> {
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
    Ok(())
}
