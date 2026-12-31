//! `ao-web /etc/coverao/web.toml`

use ao_web::{app, config::Config, Web};
use std::net::SocketAddr;

#[tokio::main]
async fn main() -> Result<(), String> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with_ansi(false)
        .init();
    let ruta = std::env::args().nth(1).ok_or("Uso: ao-web web.toml")?;
    let cfg = Config::leer(&std::fs::read_to_string(&ruta).map_err(|e| format!("{ruta}: {e}"))?).map_err(|e| format!("{ruta}: {e}"))?;
    let l = tokio::net::TcpListener::bind(cfg.escucha).await.map_err(|e| format!("{}: {e}", cfg.escucha))?;
    tracing::info!("Página de la cuenta en {} ({})", cfg.escucha, if cfg.local() { "sin dominio: sólo para probar" } else { &cfg.dominio });
    let app = app(Web::new(cfg)).into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(l, app).with_graceful_shutdown(apagar()).await.map_err(|e| e.to_string())
}

async fn apagar() {
    #[cfg(unix)]
    {
        let mut t = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = t.recv() => {}
            _ = tokio::signal::ctrl_c() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}
