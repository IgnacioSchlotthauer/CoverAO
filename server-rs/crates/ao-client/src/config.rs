//! Configuración del jugador: `coverao.toml` junto al ejecutable.
//!
//! Si el archivo no existe se crea con los valores por defecto. Si tiene errores se avisa en el
//! registro y se usan los valores por defecto para lo que no se pudo leer (cada sección tiene
//! `#[serde(default)]`), así un archivo viejo o tocado a mano nunca impide abrir el juego.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const ARCHIVO: &str = "coverao.toml";
pub const SERVIDOR_POR_DEFECTO: &str = "153.76.114.208";
pub const PUERTO_POR_DEFECTO: u16 = 7666;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
#[derive(Default)]
pub struct Config {
    pub servidor: Servidor,
    pub cuenta: Cuenta,
    pub video: Video,
    pub sonido: Sonido,
    pub teclas: Teclas,
    pub juego: Juego,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Servidor {
    /// IP o nombre del servidor.
    pub ip: String,
    pub puerto: u16,
}

impl Default for Servidor {
    fn default() -> Self {
        Servidor {
            ip: SERVIDOR_POR_DEFECTO.into(),
            puerto: PUERTO_POR_DEFECTO,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Cuenta {
    /// Recordar el nombre de la cuenta (nunca se guarda la contraseña).
    pub recordar: bool,
    pub nombre: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Video {
    pub pantalla_completa: bool,
    /// Sincronizar con el monitor (sin cortes; limita los FPS a los Hz del monitor).
    pub vsync: bool,
    /// Tope de cuadros por segundo; 0 = sin tope.
    pub fps_maximo: u32,
    /// Tamaño de la ventana al abrir (en modo ventana).
    pub ancho: u32,
    pub alto: u32,
    /// Suavizar al agrandar la imagen (si no, píxeles nítidos).
    pub suavizado: bool,
    /// Mostrar los FPS en pantalla.
    pub mostrar_fps: bool,
}

impl Default for Video {
    fn default() -> Self {
        Video {
            pantalla_completa: false,
            vsync: true,
            fps_maximo: 0,
            ancho: 1024,
            alto: 768,
            suavizado: true,
            mostrar_fps: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sonido {
    pub efectos: bool,
    /// 0 a 100.
    pub volumen_efectos: u8,
    pub musica: bool,
    pub volumen_musica: u8,
}

impl Default for Sonido {
    fn default() -> Self {
        Sonido {
            efectos: true,
            volumen_efectos: 80,
            musica: true,
            volumen_musica: 50,
        }
    }
}

/// Teclas. Los nombres son los de [`crate::teclas::nombre_a_tecla`] (`"W"`, `"Arriba"`,
/// `"Control"`, `"F5"`...). Vacío = sin asignar.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Teclas {
    pub arriba: String,
    pub abajo: String,
    pub izquierda: String,
    pub derecha: String,
    /// Las flechas también mueven, además de las teclas de arriba.
    pub flechas_tambien: bool,
    pub atacar: String,
    pub agarrar: String,
    pub tirar: String,
    pub usar: String,
    pub equipar: String,
    pub domar: String,
    pub robar: String,
    pub ocultarse: String,
    pub modo_combate: String,
    pub seguro: String,
    pub seguro_resurreccion: String,
    pub nombres: String,
    pub actualizar_posicion: String,
    pub meditar: String,
    pub hablar: String,
    pub hablar_clan: String,
    pub mostrar_fps: String,
    pub opciones: String,
    pub captura: String,
    pub pantalla_completa: String,
    pub musica: String,
    pub salir: String,
}

impl Default for Teclas {
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        Teclas {
            arriba: s("W"),
            abajo: s("S"),
            izquierda: s("A"),
            derecha: s("D"),
            flechas_tambien: true,
            atacar: s("Control"),
            agarrar: s("Q"),
            tirar: s("T"),
            usar: s("U"),
            equipar: s("E"),
            domar: s("Z"),
            robar: s("R"),
            ocultarse: s("O"),
            modo_combate: s("C"),
            seguro: s("X"),
            seguro_resurreccion: s("Fin"),
            nombres: s("N"),
            actualizar_posicion: s("L"),
            meditar: s("F6"),
            hablar: s("Enter"),
            hablar_clan: s("Suprimir"),
            mostrar_fps: s("F4"),
            opciones: s("F5"),
            captura: s("F2"),
            pantalla_completa: s("F11"),
            musica: s("M"),
            salir: s("F10"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Juego {
    /// Carpeta de los recursos (Graficos, Init, Recursos, Interfaces). Vacío = junto al
    /// ejecutable.
    pub carpeta_recursos: String,
    /// Mostrar los nombres sobre los personajes.
    pub nombres: bool,
    /// Pedir confirmación antes de tirar objetos.
    pub confirmar_tirar: bool,
    /// Líneas de la consola que se guardan.
    pub lineas_consola: usize,
    /// Buscar e instalar actualizaciones del juego al abrirlo.
    pub actualizar_al_iniciar: bool,
}

impl Default for Juego {
    fn default() -> Self {
        Juego {
            carpeta_recursos: String::new(),
            nombres: true,
            confirmar_tirar: false,
            lineas_consola: 300,
            actualizar_al_iniciar: true,
        }
    }
}


/// Carpeta del ejecutable (donde va la configuración y el registro).
pub fn carpeta_exe() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from("."))
}

impl Config {
    /// Lee `ruta`. Devuelve la configuración y, si hubo un problema, el aviso para el registro.
    pub fn leer(ruta: &Path) -> (Config, Option<String>) {
        match std::fs::read_to_string(ruta) {
            Ok(t) => match toml::from_str::<Config>(&t) {
                Ok(c) => (c, None),
                Err(e) => (
                    Config::default(),
                    Some(format!(
                        "{} tiene un error y se usan los valores por defecto: {e}",
                        ruta.display()
                    )),
                ),
            },
            Err(_) => (Config::default(), None),
        }
    }

    pub fn guardar(&self, ruta: &Path) -> Result<(), String> {
        let mut t = String::from(
            "# Configuración del cliente de CoverAO. Se puede editar con el juego cerrado.\n\
             # Las teclas usan nombres como \"W\", \"Arriba\", \"Control\", \"F5\", \"Enter\".\n\n",
        );
        t.push_str(&toml::to_string_pretty(self).map_err(|e| e.to_string())?);
        let tmp = ruta.with_extension("toml.tmp");
        std::fs::write(&tmp, t).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, ruta).map_err(|e| e.to_string())
    }

    /// `ip:puerto` para conectar.
    pub fn direccion(&self) -> String {
        format!("{}:{}", self.servidor.ip.trim(), self.servidor.puerto)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        let d = std::env::temp_dir().join(format!("coverao-cfg-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(ARCHIVO);
        let mut c = Config::default();
        c.video.fps_maximo = 144;
        c.teclas.arriba = "Arriba".into();
        c.guardar(&p).unwrap();
        let (c2, aviso) = Config::leer(&p);
        assert!(aviso.is_none());
        assert_eq!(c2, c);
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn parcial_y_roto() {
        let c: Config = toml::from_str("[servidor]\npuerto = 7700\n").unwrap();
        assert_eq!(c.servidor.puerto, 7700);
        assert_eq!(c.servidor.ip, SERVIDOR_POR_DEFECTO);
        assert_eq!(c.teclas.arriba, "W");
        let d = std::env::temp_dir().join(format!("coverao-cfg2-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join(ARCHIVO);
        std::fs::write(&p, "esto no es toml [[[").unwrap();
        let (c, aviso) = Config::leer(&p);
        assert!(aviso.is_some());
        assert_eq!(c, Config::default());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn por_defecto() {
        let c = Config::default();
        assert_eq!(c.direccion(), "153.76.114.208:7666");
    }
}
