//! Un pedido al servidor del juego: un renglón de JSON por su socket local (`ao-server/src/web.rs`).

use serde_json::Value;
use std::path::Path;

/// Lo más grande es un comprobante del mercado.
const MAX_RESPUESTA: u64 = 2 * 1024 * 1024;

#[cfg(unix)]
pub async fn pedir(socket: &Path, pedido: &Value) -> std::io::Result<Value> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut s = tokio::net::UnixStream::connect(socket).await?;
    s.write_all(format!("{pedido}\n").as_bytes()).await?;
    let mut b = Vec::new();
    s.take(MAX_RESPUESTA).read_to_end(&mut b).await?;
    Ok(serde_json::from_slice(&b)?)
}

#[cfg(not(unix))]
pub async fn pedir(_: &Path, _: &Value) -> std::io::Result<Value> {
    let _ = MAX_RESPUESTA;
    Err(std::io::ErrorKind::Unsupported.into())
}
