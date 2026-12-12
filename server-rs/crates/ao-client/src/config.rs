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
pub struct Config {
    /// Versión del archivo. Los archivos de antes de la interfaz clásica (versión 0/1) tenían
    /// WASD por defecto: al leerlos se pasan a las teclas del cliente viejo (ver [`Config::migrar`]).
    /// Si falta en el archivo vale 0 (no el `VERSION` de `Default`), para que se migre.
    #[serde(default)]
    pub version: u32,
    pub servidor: Servidor,
    pub cuenta: Cuenta,
    pub video: Video,
    pub sonido: Sonido,
    pub teclas: Teclas,
    pub juego: Juego,
    /// Macros de las teclas F1 a F11 (los cuadritos de abajo de la pantalla, `Macros.dat`).
    pub macros: Vec<Macro>,
}

/// Versión actual de [`Config`].
pub const VERSION: u32 = 2;

/// Macro de una tecla F (`MacroKeys` / `frmBindKey` del cliente viejo).
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Macro {
    /// 0 = sin asignar, 1 = enviar comando, 2 = lanzar hechizo, 3 = equipar ítem, 4 = usar ítem
    /// (los números de `TipoAccion`), 5 = auto-usar ítem mientras se mantiene la tecla (sólo F10 y
    /// F11; agregado de CoverAO, ver `clasica::AUTO_USAR_*`).
    pub accion: u8,
    /// Comando sin la barra (por ejemplo `MEDITAR`).
    pub comando: String,
    /// Posición en la lista de hechizos (1..).
    pub hechizo: u8,
    /// Casilla del inventario (1..).
    pub casilla: u8,
}

/// Cantidad de macros (F1 a F11).
pub const MAX_MACROS: usize = 11;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Servidor {
    /// IP o nombre del servidor.
    pub ip: String,
    pub puerto: u16,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            version: VERSION,
            servidor: Default::default(),
            cuenta: Default::default(),
            video: Default::default(),
            sonido: Default::default(),
            teclas: Default::default(),
            juego: Default::default(),
            macros: vec![Macro::default(); MAX_MACROS],
        }
    }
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
    /// W A S D también mueven (además de las flechas). Como en el cliente viejo A es agarrar y
    /// D domar, con WASD prendido esas dos pasan a Q y Z.
    pub wasd: bool,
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
    /// Macro de trabajo (usa el ítem elegido cada 0,9 s).
    pub macro_trabajo: String,
    pub hablar: String,
    pub hablar_clan: String,
    pub mostrar_fps: String,
    pub opciones: String,
    pub captura: String,
    pub pantalla_completa: String,
    pub musica: String,
    pub salir: String,
    /// Tecla de cada macro (cuadros de abajo, de izquierda a derecha). Por defecto F1..F11 como
    /// el viejo.
    pub macros: Vec<String>,
}

impl Teclas {
    /// Deja exactamente [`MAX_MACROS`] teclas de macro (un `.toml` viejo no las tiene).
    pub fn normalizar_macros(&mut self) {
        let d = Teclas::default().macros;
        while self.macros.len() < MAX_MACROS {
            self.macros.push(d[self.macros.len()].clone());
        }
        self.macros.truncate(MAX_MACROS);
    }
}

impl Default for Teclas {
    /// Las del cliente viejo (`clsCustomKeys.LoadDefaults`).
    fn default() -> Self {
        let s = |x: &str| x.to_string();
        Teclas {
            arriba: s("Arriba"),
            abajo: s("Abajo"),
            izquierda: s("Izquierda"),
            derecha: s("Derecha"),
            flechas_tambien: true,
            wasd: false,
            atacar: s("Control"),
            agarrar: s("A"),
            tirar: s("T"),
            usar: s("U"),
            equipar: s("E"),
            domar: s("D"),
            robar: s("R"),
            ocultarse: s("O"),
            modo_combate: s("C"),
            seguro: s("NumPor"),
            seguro_resurreccion: s("Fin"),
            nombres: s("N"),
            actualizar_posicion: s("L"),
            meditar: s("F6"),
            macro_trabajo: s("F8"),
            hablar: s("Enter"),
            hablar_clan: s("Suprimir"),
            mostrar_fps: s("F4"),
            opciones: s("F5"),
            captura: s("F12"),
            pantalla_completa: s("F11"),
            musica: s("M"),
            salir: String::new(),
            macros: (1..=MAX_MACROS).map(|i| format!("F{i}")).collect(),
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
    /// `"clasica"` (la del cliente viejo, por defecto) o `"nueva"`.
    pub interfaz: String,
}

impl Default for Juego {
    fn default() -> Self {
        Juego {
            carpeta_recursos: String::new(),
            nombres: true,
            confirmar_tirar: false,
            lineas_consola: 300,
            actualizar_al_iniciar: true,
            interfaz: "clasica".into(),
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
    /// ¿Interfaz del cliente viejo?
    pub fn clasica(&self) -> bool {
        !self.juego.interfaz.trim().eq_ignore_ascii_case("nueva")
    }

    /// Pasa un archivo viejo a la versión actual: las teclas por defecto de antes eran WASD;
    /// ahora son las del cliente viejo (flechas, A agarrar, D domar...). Si alguien ya había
    /// cambiado las teclas a mano se respetan, sólo se cambian las que estaban de fábrica.
    pub fn migrar(&mut self) {
        if self.version < VERSION {
            let viejas = [("W", "Arriba"), ("S", "Abajo"), ("A", "Izquierda"), ("D", "Derecha")];
            let t = &mut self.teclas;
            let era_wasd = [&t.arriba, &t.abajo, &t.izquierda, &t.derecha]
                .iter()
                .zip(viejas.iter())
                .all(|(v, (w, _))| v.eq_ignore_ascii_case(w));
            if era_wasd {
                let mut nuevas = Teclas { wasd: true, ..Teclas::default() };
                // Con WASD, agarrar y domar quedan en Q y Z (como estaban).
                nuevas.agarrar = "Q".into();
                nuevas.domar = "Z".into();
                *t = nuevas;
            }
            if t.macro_trabajo.is_empty() {
                t.macro_trabajo = "F8".into();
            }
            self.version = VERSION;
        }
        self.macros.resize(MAX_MACROS, Macro::default());
    }

    /// Lee `ruta`. Devuelve la configuración y, si hubo un problema, el aviso para el registro.
    pub fn leer(ruta: &Path) -> (Config, Option<String>) {
        match std::fs::read_to_string(ruta) {
            Ok(t) => match toml::from_str::<Config>(&t) {
                Ok(mut c) => {
                    c.migrar();
                    (c, None)
                }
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
        assert_eq!(c.teclas.arriba, "Arriba");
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
    fn migra_wasd_viejo() {
        let mut c: Config = toml::from_str("[teclas]\narriba = \"W\"\nabajo = \"S\"\nizquierda = \"A\"\nderecha = \"D\"\nagarrar = \"Q\"\n").unwrap();
        assert_eq!(c.version, 0);
        c.migrar();
        assert_eq!(c.version, VERSION);
        assert!(c.teclas.wasd);
        assert_eq!(c.teclas.arriba, "Arriba");
        assert_eq!(c.teclas.agarrar, "Q");
        assert_eq!(c.macros.len(), MAX_MACROS);
        assert!(c.clasica());
    }

    #[test]
    fn por_defecto() {
        let c = Config::default();
        assert_eq!(c.direccion(), "153.76.114.208:7666");
    }
}
