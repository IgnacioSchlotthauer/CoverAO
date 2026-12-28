//! D-564: por acá habla `ao-web`, el programa de la página de la cuenta. Es un socket local
//! (`save_dir/Web/juego.sock`): no abre ningún puerto, y sólo entra quien tenga permiso sobre la carpeta.
//!
//! La carpeta la crea `deploy/instalar-web.sh`. Mientras no exista no pasa nada; apenas aparece se empieza a
//! atender, sin reiniciar el juego.
//!
//! Cada conexión es un pedido: un renglón de JSON ([`PedidoWeb`]) y otro de respuesta. Quién puede hacer qué lo
//! decide el juego (`ao-game/src/cuenta_web.rs`).

use crate::net::Event;
use ao_game::cuenta_web::PedidoWeb;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{mpsc, oneshot, Semaphore};

/// Lo más grande es un comprobante del mercado (D-565).
const MAX_PEDIDO: u64 = 1100 * 1024;
const A_LA_VEZ: usize = 32;
const ESPERA: Duration = Duration::from_secs(20);
const MIRAR_CADA: Duration = Duration::from_secs(5);

/// Atiende mientras exista `carpeta`.
pub(crate) async fn escuchar(carpeta: PathBuf, ev: mpsc::UnboundedSender<Event>) {
    let ruta = carpeta.join("juego.sock");
    let lugar = Arc::new(Semaphore::new(A_LA_VEZ));
    loop {
        if !carpeta.is_dir() {
            tokio::time::sleep(MIRAR_CADA).await;
            continue;
        }
        let _ = std::fs::remove_file(&ruta); // El de antes de reiniciar.
        let l = match abrir(&ruta) {
            Ok(l) => l,
            Err(e) => {
                tracing::error!("Cuenta en la web: no se pudo abrir {}: {e}", ruta.display());
                tokio::time::sleep(MIRAR_CADA * 6).await;
                continue;
            }
        };
        tracing::info!("Cuenta en la web: atendiendo en {}", ruta.display());
        loop {
            match tokio::time::timeout(MIRAR_CADA, l.accept()).await {
                Ok(Ok((s, _))) => {
                    let (ev, lugar) = (ev.clone(), lugar.clone());
                    tokio::spawn(async move {
                        let Ok(_uno) = lugar.acquire().await else { return };
                        if tokio::time::timeout(ESPERA, atender(s, ev)).await.is_err() {
                            tracing::debug!("Cuenta en la web: pedido sin terminar");
                        }
                    });
                }
                Ok(Err(e)) => {
                    tracing::warn!("Cuenta en la web: {e}");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
                // Si la desinstalaron (o borraron el socket), se empieza de nuevo.
                Err(_) if !ruta.exists() => break,
                Err(_) => {}
            }
        }
    }
}

/// Lo puede usar el grupo de la carpeta (el usuario de `ao-web`), y nadie más.
fn abrir(ruta: &std::path::Path) -> std::io::Result<UnixListener> {
    use std::os::unix::fs::PermissionsExt;
    let l = UnixListener::bind(ruta)?;
    std::fs::set_permissions(ruta, std::fs::Permissions::from_mode(0o660))?;
    Ok(l)
}

async fn atender(mut s: UnixStream, ev: mpsc::UnboundedSender<Event>) {
    let (rd, mut wr) = s.split();
    let mut linea = Vec::new();
    if BufReader::new(rd.take(MAX_PEDIDO)).read_until(b'\n', &mut linea).await.is_err() {
        return;
    }
    let r = match serde_json::from_slice::<PedidoWeb>(&linea) {
        Ok(p) => {
            let (tx, rx) = oneshot::channel();
            if ev.send(Event::Web(p, tx)).is_err() {
                return;
            }
            let Ok(r) = rx.await else { return };
            r
        }
        Err(e) => {
            tracing::debug!("Cuenta en la web: pedido que no se entiende: {e}");
            serde_json::json!({"ok": false, "error": "No se entiende."})
        }
    };
    let mut b = r.to_string().into_bytes();
    b.push(b'\n');
    let _ = wr.write_all(&b).await;
}
