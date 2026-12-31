//! `/etc/coverao/web.toml` (lo arma `deploy/instalar-web.sh`).

use serde::Deserialize;
use std::net::SocketAddr;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    /// Siempre en la propia máquina: de afuera se entra por el túnel.
    #[serde(default = "escucha")]
    pub escucha: SocketAddr,
    /// Por ejemplo, `cuenta.midominio.com`. Vacío: para probar en esta máquina, sin https.
    #[serde(default)]
    pub dominio: String,
    /// La página principal, para los enlaces de arriba. Vacío: sin enlaces.
    #[serde(default)]
    pub sitio: String,
    /// El socket del servidor del juego.
    #[serde(default = "juego")]
    pub juego: PathBuf,
    /// Los archivos del cliente, para dibujar los personajes.
    #[serde(default = "actualizaciones")]
    pub actualizaciones: PathBuf,
}

fn escucha() -> SocketAddr {
    SocketAddr::from(([127, 0, 0, 1], 8088))
}

fn juego() -> PathBuf {
    "/run/legionao-web/juego.sock".into()
}

fn actualizaciones() -> PathBuf {
    "/opt/coverao/actualizaciones".into()
}

impl Config {
    pub fn leer(t: &str) -> Result<Self, String> {
        let mut c: Config = toml::from_str(t).map_err(|e| e.to_string())?;
        c.dominio = c.dominio.trim().to_ascii_lowercase();
        c.sitio = c.sitio.trim().trim_end_matches('/').to_string();
        if !c.escucha.ip().is_loopback() {
            return Err(format!("`escucha` tiene que ser de esta máquina (127.0.0.1), no {}", c.escucha));
        }
        if c.dominio.contains(['/', ':', ' ']) {
            return Err("`dominio` va sin https:// ni barras, por ejemplo cuenta.midominio.com".into());
        }
        if !c.sitio.is_empty() && !c.sitio.starts_with("https://") {
            return Err("`sitio` tiene que empezar con https://".into());
        }
        Ok(c)
    }

    pub fn local(&self) -> bool {
        self.dominio.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn se_lee() {
        let c = Config::leer("dominio = \" Cuenta.Ejemplo.com \"\nsitio = \"https://ejemplo.com/\"").unwrap();
        assert_eq!((c.dominio.as_str(), c.sitio.as_str(), c.escucha.port(), c.local()), ("cuenta.ejemplo.com", "https://ejemplo.com", 8088, false));
        assert!(Config::leer("").unwrap().local());
        for mal in ["escucha = \"0.0.0.0:80\"", "dominio = \"https://x.com\"", "sitio = \"javascript:alert(1)\"", "otra = 1"] {
            assert!(Config::leer(mal).is_err(), "{mal}");
        }
    }
}
