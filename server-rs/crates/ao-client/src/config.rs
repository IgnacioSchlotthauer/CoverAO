//! Configuración del jugador: `coverao.toml` junto al ejecutable.
//!
//! Si el archivo no existe se crea con los valores por defecto. Si tiene errores se avisa en el
//! registro y se usan los valores por defecto para lo que no se pudo leer (cada sección tiene
//! `#[serde(default)]`), así un archivo viejo o tocado a mano nunca impide abrir el juego.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const ARCHIVO: &str = "coverao.toml";
pub const SERVIDOR_POR_DEFECTO: &str = "153.76.114.208";
pub const PUERTO_POR_DEFECTO: u16 = 7666;
/// Puerto del battle, en la misma dirección que el mundo (C-220).
pub const PUERTO_BATTLE_POR_DEFECTO: u16 = 7667;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    /// Versión del archivo. Los archivos de antes de la interfaz clásica (versión 0/1) tenían
    /// WASD por defecto: al leerlos se pasan a las teclas del cliente viejo (ver [`Config::migrar`]).
    /// Si falta en el archivo vale 0 (no el `VERSION` de `Default`), para que se migre.
    #[serde(default)]
    pub version: u32,
    /// C-248: el conjunto de atajos en uso (desde 1); los otros están en [`Config::conjuntos`].
    #[serde(default = "primero", skip_serializing_if = "es_primero")]
    pub conjunto: u8,
    pub servidor: Servidor,
    pub cuenta: Cuenta,
    pub video: Video,
    pub sonido: Sonido,
    pub teclas: Teclas,
    /// Qué hace cada botón del mouse sobre el mapa (C-254).
    pub raton: crate::raton::Raton,
    pub juego: Juego,
    /// Chat de voz (C-238).
    pub voz: crate::voz::CfgVoz,
    /// Qué se muestra en la consola y la solapa elegida (P-90, P-91).
    pub consola: crate::mensajes::Consola,
    /// Macros de las teclas F1 a F11 (los cuadritos de abajo de la pantalla, `Macros.dat`).
    pub macros: Vec<Macro>,
    /// Barra de atajos de las teclas 1 a 0, por personaje (nombre en minúsculas); ver
    /// [`crate::atajos`].
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub atajos: Atajos,
    /// C-248: los conjuntos de atajos que no están en uso, por número.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub conjuntos: BTreeMap<String, Conjunto>,
}

/// La barra de atajos de cada personaje.
pub type Atajos = BTreeMap<String, Vec<crate::atajos::Atajo>>;

/// Un conjunto de atajos guardado: los macros y la barra de cada personaje.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Conjunto {
    pub macros: Vec<Macro>,
    pub atajos: Atajos,
}

fn primero() -> u8 {
    1
}

fn es_primero(n: &u8) -> bool {
    *n == 1
}

/// Versión actual de [`Config`].
pub const VERSION: u32 = 4;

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
    /// C-209: objeto de esa casilla al asignarlo. Si la casilla se vacía (se terminaron las
    /// pociones) el macro usa otra casilla con el mismo objeto.
    #[serde(default, skip_serializing_if = "es_cero")]
    pub obj: i16,
    /// Auto-usar: mientras se mantiene apretada la tecla (o el botón del mouse sobre el cuadro)
    /// la acción se repite (ver `clasica::atender_auto_usar`). Sin la clave en el archivo vale lo
    /// de fábrica: prendido en los macros 10 y 11 (ver [`Config::auto_usar`]).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto: Option<bool>,
}

fn es_cero(v: &i16) -> bool {
    *v == 0
}

impl Macro {
    /// ¿La acción se puede repetir manteniendo la tecla? Equipar no (alternaría puesto/sacado).
    pub fn repetible(&self) -> bool {
        matches!(self.accion, 1 | 2 | 4 | 5)
    }
}

/// Cantidad de macros (F1 a F11).
pub const MAX_MACROS: usize = 11;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Servidor {
    /// IP o nombre del servidor.
    pub ip: String,
    pub puerto: u16,
    /// C-220: puerto del battle y cuál de los dos servidores está elegido en la pantalla de
    /// entrada.
    pub puerto_battle: u16,
    pub battle: bool,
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
            raton: Default::default(),
            juego: Default::default(),
            voz: Default::default(),
            consola: Default::default(),
            macros: vec![Macro::default(); MAX_MACROS],
            atajos: Default::default(),
            conjunto: 1,
            conjuntos: Default::default(),
        }
    }
}

impl Default for Servidor {
    fn default() -> Self {
        Servidor {
            ip: SERVIDOR_POR_DEFECTO.into(),
            puerto: PUERTO_POR_DEFECTO,
            puerto_battle: PUERTO_BATTLE_POR_DEFECTO,
            battle: false,
        }
    }
}

impl Servidor {
    /// El puerto del servidor elegido (el que se ve y se edita en la pantalla de entrada).
    pub fn puerto_elegido(&mut self) -> &mut u16 {
        if self.battle {
            &mut self.puerto_battle
        } else {
            &mut self.puerto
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
    /// Con `pantalla_completa`: ventana sin bordes del tamaño del monitor en vez de la pantalla
    /// completa común, que al compartir pantalla (Discord, Meet) se ve congelada. Ver
    /// [`crate::pantalla`].
    pub sin_bordes: bool,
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
    /// Interfaz clásica *mejorada* (por defecto): el mismo dibujo y los mismos colores del
    /// cliente viejo, pero nítido a cualquier tamaño (imágenes reescaladas con Lanczos, el mundo
    /// con píxeles parejos, textos con sombra, barras con degradé y las ventanas con el estilo
    /// medieval del juego). `false` = *clásico exacto*: como se veía el viejo (imagen de 800×600
    /// estirada, textos planos y las ventanas grises de Windows).
    pub clasica_mejorada: bool,
    /// Cursores propios del juego (ver `cursores.rs`); `false` = el del sistema.
    pub cursor_propio: bool,
}

impl Default for Video {
    fn default() -> Self {
        Video {
            pantalla_completa: false,
            sin_bordes: true,
            vsync: true,
            fps_maximo: 0,
            ancho: 1024,
            alto: 768,
            suavizado: true,
            mostrar_fps: false,
            cursor_propio: true,
            clasica_mejorada: true,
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
    /// "Efecto de navegación" (`frmOpciones`): el ruido del agua en cada paso del barco.
    pub navegacion: bool,
}

impl Default for Sonido {
    fn default() -> Self {
        Sonido {
            efectos: true,
            volumen_efectos: 80,
            musica: true,
            volumen_musica: 50,
            navegacion: true,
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
    /// Mantener para hablar por voz (con Shift, gritar; con Alt, susurrar).
    pub voz: String,
    /// Mantener para hablarle por voz al clan y al grupo, estén donde estén (C-240).
    pub voz_clan: String,
    pub voz_grupo: String,
    /// Pasar al conjunto de atajos siguiente (C-248).
    pub otros_atajos: String,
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
            voz: s("V"),
            voz_clan: s("B"),
            voz_grupo: s("G"),
            otros_atajos: String::new(),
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
    /// C-243 (P-160): los de criaturas y vendedores, siempre; si no, sólo con el mouse encima.
    pub nombres_criaturas: bool,
    /// Pedir confirmación antes de tirar objetos.
    pub confirmar_tirar: bool,
    /// Líneas de la consola que se guardan.
    pub lineas_consola: usize,
    /// Buscar e instalar actualizaciones del juego al abrirlo.
    pub actualizar_al_iniciar: bool,
    /// `"clasica"` (la del cliente viejo, por defecto) o `"nueva"`.
    pub interfaz: String,
    /// Mostrar la barra de atajos (teclas 1 a 0) abajo de la vista del mundo.
    pub barra_atajos: bool,
    /// Mostrar un consejo al entrar al juego (`frmtip`, "Mostrar próxima vez").
    pub consejos: bool,
    /// "Nombre en el mapa" (`frmOpciones`): al entrar a un mapa se muestra su nombre arriba
    /// de la vista unos segundos.
    pub nombre_mapa: bool,
    /// C-210 (P-88): lo que dicen los personajes (diálogos, palabras mágicas, números de daño)
    /// entra subiendo y apareciendo de a poco, en vez de aparecer de golpe.
    pub textos_animados: bool,
    /// D-454 (P-89): cuánto le queda de parálisis a cada criatura, arriba de su cabeza.
    pub tiempo_paralisis: bool,
    /// C-272: las barras de vida y maná de los del grupo, sobre la vista.
    pub vida_grupo: bool,
    /// C-248: ver a los demás con lo que compraron en la tienda; si no, con su equipo de verdad.
    pub ver_aspectos: bool,
    /// Los 10 mensajes predefinidos (`frmMessageTxt`): Alt+Mayús+1 ... Alt+Mayús+0 los dicen.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mensajes: Vec<String>,
    /// Enlaces de la pantalla de conexión (los botones del `frmLauncher`): vacío = no se
    /// muestra (`web`: la del juego, ver [`Config::sitio`]).
    pub web: String,
    pub foro: String,
    pub manual: String,
}

impl Default for Juego {
    fn default() -> Self {
        Juego {
            carpeta_recursos: String::new(),
            nombres: true,
            nombres_criaturas: true,
            confirmar_tirar: false,
            lineas_consola: 300,
            actualizar_al_iniciar: true,
            interfaz: "clasica".into(),
            barra_atajos: true,
            consejos: true,
            nombre_mapa: true,
            textos_animados: true,
            tiempo_paralisis: true,
            vida_grupo: true,
            ver_aspectos: true,
            mensajes: Vec::new(),
            web: String::new(),
            foro: String::new(),
            manual: String::new(),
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
    /// C-248: pasa al conjunto de atajos `n` y guarda el que estaba. Uno que nunca se usó empieza como
    /// una copia del que estaba.
    pub fn usar_conjunto(&mut self, n: u8) {
        if n == self.conjunto || n == 0 {
            return;
        }
        let actual = Conjunto { macros: self.macros.clone(), atajos: self.atajos.clone() };
        if let Some(c) = self.conjuntos.remove(&n.to_string()) {
            (self.macros, self.atajos) = (c.macros, c.atajos);
            self.macros.resize(MAX_MACROS, Macro::default());
        }
        self.conjuntos.insert(self.conjunto.to_string(), actual);
        self.conjunto = n;
    }

    /// ¿El macro `i` se auto-usa al mantener su tecla? Por defecto sólo los dos últimos (10 y
    /// 11), como venían.
    pub fn auto_usar(&self, i: usize) -> bool {
        let m = self.macros.get(i);
        let fabrica = i >= MAX_MACROS - 2;
        m.and_then(|m| m.auto).unwrap_or(fabrica) && m.is_some_and(|m| m.repetible())
    }

    /// Valor de la casilla "Auto-usar" del macro `i` (aunque la acción no sea repetible).
    pub fn auto_marcado(&self, i: usize) -> bool {
        self.macros
            .get(i)
            .and_then(|m| m.auto)
            .unwrap_or(i >= MAX_MACROS - 2)
    }

    /// Modo de pantalla configurado.
    pub fn modo_pantalla(&self) -> crate::pantalla::Modo {
        crate::pantalla::Modo::de(self.video.pantalla_completa, self.video.sin_bordes)
    }

    /// ¿Interfaz del cliente viejo?
    pub fn clasica(&self) -> bool {
        !self.juego.interfaz.trim().eq_ignore_ascii_case("nueva")
    }

    /// La página del juego: la que haya puesto el jugador o la de siempre. Vacía = no hay.
    pub fn sitio(&self) -> &str {
        match self.juego.web.trim() {
            "" => crate::app::SITIO,
            w => w,
        }
    }

    /// Pasa un archivo viejo a la versión actual: las teclas por defecto de antes eran WASD;
    /// ahora son las del cliente viejo (flechas, A agarrar, D domar...). Si alguien ya había
    /// cambiado las teclas a mano se respetan, sólo se cambian las que estaban de fábrica.
    pub fn migrar(&mut self) {
        if self.version < 2 {
            let viejas = [
                ("W", "Arriba"),
                ("S", "Abajo"),
                ("A", "Izquierda"),
                ("D", "Derecha"),
            ];
            let t = &mut self.teclas;
            let era_wasd = [&t.arriba, &t.abajo, &t.izquierda, &t.derecha]
                .iter()
                .zip(viejas.iter())
                .all(|(v, (w, _))| v.eq_ignore_ascii_case(w));
            if era_wasd {
                let mut nuevas = Teclas {
                    wasd: true,
                    ..Teclas::default()
                };
                // Con WASD, agarrar y domar quedan en Q y Z (como estaban).
                nuevas.agarrar = "Q".into();
                nuevas.domar = "Z".into();
                *t = nuevas;
            }
            if t.macro_trabajo.is_empty() {
                t.macro_trabajo = "F8".into();
            }
        }
        if self.version < 3 {
            // Alt+Enter pasa a la pantalla completa sin bordes, que se ve igual pero se puede
            // compartir por Discord o Meet sin que se congele (C-146).
            self.video.sin_bordes = true;
        }
        if self.version < 4 {
            // C-239: la solapa Global ahora elige el canal donde se escribe.
            if self.consola.filtro() == Some(crate::app::Canal::Global) {
                self.consola.escribir = crate::mensajes::Destino::Global;
            }
            // C-240: dos teclas nuevas; si ya se usaban para otra cosa, quedan sin elegir.
            let t = &mut self.teclas;
            let otras = [
                &t.arriba, &t.abajo, &t.izquierda, &t.derecha, &t.atacar, &t.agarrar, &t.tirar, &t.usar, &t.equipar,
                &t.domar, &t.robar, &t.ocultarse, &t.modo_combate, &t.seguro, &t.seguro_resurreccion, &t.nombres,
                &t.actualizar_posicion, &t.meditar, &t.macro_trabajo, &t.hablar, &t.hablar_clan, &t.mostrar_fps,
                &t.opciones, &t.captura, &t.pantalla_completa, &t.musica, &t.salir, &t.voz,
            ];
            let usada = |k: &str| otras.iter().copied().chain(&t.macros).any(|o| o.eq_ignore_ascii_case(k));
            let (c, g) = (usada(&t.voz_clan), usada(&t.voz_grupo));
            if c {
                t.voz_clan.clear();
            }
            if g {
                t.voz_grupo.clear();
            }
        }
        // P-209: la que venía de fábrica es la página de otro servidor, el CoverAO original.
        if self.juego.web.contains("cover-ao.com.ar") {
            self.juego.web.clear();
        }
        self.version = VERSION;
        self.macros.resize(MAX_MACROS, Macro::default());
        // La acción 5 ("auto-usar ítem", sólo F10/F11) pasó a ser "usar ítem" con la casilla
        // Auto-usar, que ahora tiene cualquier macro.
        for m in &mut self.macros {
            if m.accion == 5 {
                m.accion = 4;
                m.auto = Some(true);
            }
        }
        self.teclas.normalizar_macros();
        self.raton.normalizar();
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
        let mut t = format!(
            "# Configuración del cliente de {}. Se puede editar con el juego cerrado.\n\
             # Las teclas usan nombres como \"W\", \"Arriba\", \"Control\", \"F5\", \"Enter\".\n\n",
            crate::app::NOMBRE_JUEGO
        );
        t.push_str(&toml::to_string_pretty(self).map_err(|e| e.to_string())?);
        let tmp = ruta.with_extension("toml.tmp");
        std::fs::write(&tmp, &t).map_err(|e| e.to_string())?;
        // En Windows el reemplazo puede fallar un instante si otro programa tiene el archivo
        // abierto (antivirus, OneDrive, el indexador): se reintenta y, si no hay caso, se
        // escribe directo encima.
        let mut ultimo = String::new();
        for intento in 0..4 {
            match std::fs::rename(&tmp, ruta) {
                Ok(()) => return Ok(()),
                Err(e) => ultimo = e.to_string(),
            }
            std::thread::sleep(std::time::Duration::from_millis(25 * (intento + 1)));
        }
        let _ = std::fs::remove_file(&tmp);
        std::fs::write(ruta, &t).map_err(|e| format!("{e} (antes: {ultimo})"))
    }

    /// Lo que se va a guardar cuando el archivo en disco (`disco`) cambió desde la última vez
    /// que este cliente lo leyó o escribió (`base`): por ejemplo otro cliente abierto en la
    /// misma carpeta. Gana lo que este cliente cambió (`mio` distinto de `base`, campo por
    /// campo; los atajos, por personaje) y del resto queda lo del disco. Así cerrar un segundo
    /// cliente no deshace lo que se cambió en el otro (C-005).
    pub fn fusionar(base: &Config, mio: &Config, disco: &Config) -> Config {
        let (Ok(b), Ok(m), Ok(d)) = (
            toml::Value::try_from(base),
            toml::Value::try_from(mio),
            toml::Value::try_from(disco),
        ) else {
            return mio.clone();
        };
        let mut c: Config = fusionar_valor(&b, &m, &d)
            .try_into()
            .unwrap_or_else(|_| mio.clone());
        c.migrar();
        c
    }

    /// Lee `ruta` sólo si existe y se entiende (para [`Config::fusionar`]).
    pub fn leer_si_esta(ruta: &Path) -> Option<Config> {
        let t = std::fs::read_to_string(ruta).ok()?;
        let mut c = toml::from_str::<Config>(&t).ok()?;
        c.migrar();
        Some(c)
    }

    /// `ip:puerto` para conectar.
    pub fn direccion(&self) -> String {
        let s = &self.servidor;
        let puerto = if s.battle { s.puerto_battle } else { s.puerto };
        format!("{}:{puerto}", s.ip.trim())
    }

    /// La del mundo, aunque esté elegido el battle: ahí están las cuentas y las actualizaciones.
    pub fn direccion_mundo(&self) -> String {
        format!("{}:{}", self.servidor.ip.trim(), self.servidor.puerto)
    }
}

/// Fusión de tres versiones de un valor TOML (ver [`Config::fusionar`]): las tablas se
/// recorren clave por clave; lo demás (números, textos, listas) se toma entero.
fn fusionar_valor(base: &toml::Value, mio: &toml::Value, disco: &toml::Value) -> toml::Value {
    use toml::Value as V;
    match (base, mio, disco) {
        (V::Table(b), V::Table(m), V::Table(d)) => {
            let mut r = d.clone();
            for (k, vm) in m {
                match (b.get(k), d.get(k)) {
                    (Some(vb), Some(vd)) => {
                        r.insert(k.clone(), fusionar_valor(vb, vm, vd));
                    }
                    // Lo borraron en el disco: sólo vuelve si este cliente lo cambió.
                    (Some(vb), None) => {
                        if vb != vm {
                            r.insert(k.clone(), vm.clone());
                        }
                    }
                    // Nuevo en este cliente.
                    (None, _) => {
                        r.insert(k.clone(), vm.clone());
                    }
                }
            }
            // Lo que este cliente borró (p. ej. vació los atajos de un personaje), si en el
            // disco seguía igual.
            // Una tabla que falta entera (los atajos vacíos no se escriben) es una tabla vacía.
            for (k, vb) in b {
                if m.contains_key(k) {
                    continue;
                }
                match (vb, d.get(k)) {
                    (V::Table(_), Some(vd @ V::Table(_))) => {
                        match fusionar_valor(vb, &V::Table(Default::default()), vd) {
                            V::Table(t) if t.is_empty() => r.remove(k),
                            t => r.insert(k.clone(), t),
                        };
                    }
                    (_, Some(vd)) if vd == vb => {
                        r.remove(k);
                    }
                    _ => {}
                }
            }
            V::Table(r)
        }
        _ => {
            if mio != base {
                mio.clone()
            } else {
                disco.clone()
            }
        }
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
    fn dos_clientes_no_se_pisan() {
        // Los dos clientes leyeron lo mismo al abrir.
        let mut base = Config::default();
        base.atajos.insert(
            "juan".into(),
            vec![crate::atajos::Atajo {
                tipo: 1,
                indice: 38,
                ..Default::default()
            }],
        );
        // El cliente B destilda "Mostrar próxima vez" y lo guarda.
        let mut b = base.clone();
        b.juego.consejos = false;
        b.atajos.insert(
            "pedro".into(),
            vec![crate::atajos::Atajo {
                tipo: 2,
                indice: 24,
                ..Default::default()
            }],
        );
        let disco = Config::fusionar(&base, &b, &base);
        assert!(!disco.juego.consejos);
        // El cliente A (abierto desde antes) cambió otra cosa y se cierra: no vuelve a prender
        // los consejos ni borra los atajos de pedro.
        let mut a = base.clone();
        a.video.fps_maximo = 60;
        a.atajos.remove("juan");
        let f = Config::fusionar(&base, &a, &disco);
        assert!(!f.juego.consejos);
        assert_eq!(f.video.fps_maximo, 60);
        assert!(f.atajos.contains_key("pedro"));
        assert!(!f.atajos.contains_key("juan"));
        // Si A cambió lo mismo, gana A (el último que guarda).
        let mut a2 = base.clone();
        a2.juego.consejos = true;
        a2.servidor.puerto = 9999;
        let f2 = Config::fusionar(&a, &a2, &f);
        assert_eq!(f2.servidor.puerto, 9999);
        assert!(
            !f2.juego.consejos,
            "A no tocó los consejos respecto de su base"
        );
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
    fn migra_a_sin_bordes() {
        let mut c: Config =
            toml::from_str("version = 2\n[video]\npantalla_completa = true\nsin_bordes = false\n")
                .unwrap();
        c.migrar();
        assert_eq!(c.version, VERSION);
        assert!(c.video.sin_bordes);
        assert_eq!(c.modo_pantalla(), crate::pantalla::Modo::SinBordes);
        assert!(Config::default().video.sin_bordes);
        // Ya migrado: si después eligió la pantalla completa común, se respeta.
        let mut c: Config = toml::from_str("version = 3\n[video]\nsin_bordes = false\n").unwrap();
        c.migrar();
        assert!(!c.video.sin_bordes);
    }

    #[test]
    fn auto_usar_de_fabrica_y_migracion() {
        let mut c: Config =
            toml::from_str("version = 2\n[[macros]]\naccion = 4\ncasilla = 3\n").unwrap();
        c.migrar();
        assert_eq!(c.macros.len(), MAX_MACROS);
        assert!(!c.auto_usar(0));
        assert!(!c.auto_usar(10), "sin acción no hay nada que repetir");
        c.macros[10] = Macro {
            accion: 5,
            casilla: 2,
            ..Default::default()
        };
        c.migrar();
        assert_eq!(c.macros[10].accion, 4);
        assert!(c.auto_usar(10));
        c.macros[9] = Macro {
            accion: 2,
            hechizo: 1,
            ..Default::default()
        };
        assert!(c.auto_usar(9), "10 y 11 vienen con auto-usar");
        c.macros[9].auto = Some(false);
        assert!(!c.auto_usar(9));
        c.macros[0] = Macro {
            accion: 3,
            casilla: 1,
            auto: Some(true),
            ..Default::default()
        };
        assert!(!c.auto_usar(0), "equipar no se repite");
        // Se guarda y se lee igual.
        let t = toml::to_string_pretty(&c).unwrap();
        let mut c2: Config = toml::from_str(&t).unwrap();
        c2.migrar();
        assert_eq!(c2.macros, c.macros);
        assert!(c2.video.clasica_mejorada);
    }

    #[test]
    fn por_defecto() {
        let c = Config::default();
        assert_eq!(c.direccion(), "153.76.114.208:7666");
        // C-220: el battle está en la misma dirección con otro puerto; los archivos de antes no
        // lo tienen y siguen en el mundo.
        let mut c: Config = toml::from_str("[servidor]\nip = \"10.0.0.5\"\npuerto = 7700\n").unwrap();
        assert_eq!(c.direccion(), "10.0.0.5:7700");
        c.servidor.battle = true;
        assert_eq!(c.direccion(), "10.0.0.5:7667");
        assert_eq!(c.direccion_mundo(), "10.0.0.5:7700");
        *c.servidor.puerto_elegido() = 9000;
        assert_eq!((c.servidor.puerto, c.servidor.puerto_battle), (7700, 9000));
    }
}

