//! Modos de pantalla (ventana, pantalla completa, pantalla completa sin bordes), versión del
//! parche instalado y enlaces de la pantalla de conexión.
//!
//! # Pantalla completa sin bordes (ventana)
//!
//! macroquad 0.4 / miniquad 0.4.11 sólo tienen `set_fullscreen(bool)`; no hay un modo "sin
//! bordes" ni se puede pedir una ventana sin decoración desde `Conf`:
//!
//! - **Windows** (`native/windows.rs`): la pantalla completa de miniquad ya es una ventana
//!   `WS_POPUP` del tamaño **exacto** del monitor principal (no cambia la resolución). Justamente
//!   por cubrir el monitor al píxel, Windows y el controlador de video la tratan como pantalla
//!   completa exclusiva (presentación directa, sin pasar por el compositor), y por eso al
//!   compartirla por Discord o Meet se ve congelada o negra. El modo sin bordes de acá usa la
//!   misma ventana sin decoración pero **un píxel más alta** que el monitor donde está (la fila
//!   de más queda fuera de la pantalla): al no coincidir con el monitor el compositor la sigue
//!   tratando como una ventana común y la captura anda. Se hace con la API de Windows
//!   directamente (miniquad no da el `HWND`: se busca la ventana `MINIQUADAPP` de este proceso).
//!   Además usa el monitor donde está la ventana, no siempre el principal.
//! - **Linux/X11** (`native/linux_x11.rs`): la pantalla completa de miniquad es el estado
//!   `_NET_WM_STATE_FULLSCREEN` del gestor de ventanas, que ya es una ventana sin bordes del
//!   tamaño del monitor (X11 no tiene modo exclusivo). No hay nada más "sin bordes" que eso, así
//!   que los dos modos hacen lo mismo. miniquad tampoco da el `Display`/`Window` para quitar la
//!   decoración a mano.
//!
//! Límite: el modo de Windows no se pudo probar en un Windows real desde el entorno de
//! desarrollo (compila para `x86_64-pc-windows-gnu`, pero el Wine de ese entorno no arranca
//! ningún programa, así que no se llegó a ejecutar); si en alguna máquina la captura sigue congelada,
//! queda el modo ventana maximizada.

use macroquad::prelude::*;

use crate::app::App;

/// Modo de pantalla (`[video] pantalla_completa` + `[video] sin_bordes`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modo {
    Ventana,
    /// La pantalla completa de miniquad.
    Completa,
    /// Ventana sin decoración del tamaño del monitor.
    SinBordes,
}

impl Modo {
    pub fn de(pantalla_completa: bool, sin_bordes: bool) -> Modo {
        match (pantalla_completa, sin_bordes) {
            (false, _) => Modo::Ventana,
            (true, false) => Modo::Completa,
            (true, true) => Modo::SinBordes,
        }
    }

    /// Valor de `Conf::fullscreen` al crear la ventana: en Windows el modo sin bordes arranca
    /// como ventana y se acomoda en el primer cuadro.
    pub fn completa_al_crear(self) -> bool {
        match self {
            Modo::Ventana => false,
            Modo::Completa => true,
            Modo::SinBordes => !cfg!(windows),
        }
    }
}

impl App {
    /// Cambia el modo de pantalla.
    pub fn poner_modo_pantalla(&mut self, modo: Modo) {
        let antes = self.modo_pantalla.unwrap_or(Modo::Ventana);
        self.modo_pantalla = Some(modo);
        self.sin_bordes_en = 0;
        match modo {
            Modo::Ventana => {
                if antes != Modo::Ventana {
                    set_fullscreen(false);
                }
                request_new_screen_size(self.cfg.video.ancho as f32, self.cfg.video.alto as f32);
            }
            Modo::Completa => set_fullscreen(true),
            Modo::SinBordes => {
                if cfg!(windows) {
                    // Los pedidos a miniquad se atienden en su bucle de mensajes: el cambio
                    // directo se hace un par de cuadros después, para que no lo pisen.
                    self.sin_bordes_en = 3;
                } else if antes == Modo::Ventana {
                    set_fullscreen(true);
                }
            }
        }
    }

    /// Una vez por cuadro: aplica el modo de arranque y el cambio diferido a sin bordes.
    pub fn atender_pantalla(&mut self) {
        if self.modo_pantalla.is_none() {
            let modo = self.cfg.modo_pantalla();
            self.modo_pantalla = Some(modo);
            if modo == Modo::SinBordes && cfg!(windows) {
                self.sin_bordes_en = 3;
            }
        }
        if self.sin_bordes_en > 0 {
            self.sin_bordes_en -= 1;
            if self.sin_bordes_en == 0 {
                if let Err(e) = sin_bordes_nativo() {
                    crate::registro::error(&format!("pantalla sin bordes: {e}"));
                    set_fullscreen(true);
                }
            }
        }
    }
}

/// Deja la ventana del juego sin decoración, cubriendo el monitor donde está (más un píxel de
/// alto; ver la documentación del módulo).
#[cfg(windows)]
fn sin_bordes_nativo() -> Result<(), String> {
    win::sin_bordes()
}

#[cfg(not(windows))]
fn sin_bordes_nativo() -> Result<(), String> {
    Ok(())
}

/// Rectángulo (x, y, ancho, alto) de la ventana sin bordes para un monitor con ese rectángulo
/// (izquierda, arriba, derecha, abajo): el monitor más una fila de píxeles.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn rect_sin_bordes(monitor: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (izq, arriba, der, abajo) = monitor;
    (izq, arriba, (der - izq).max(1), (abajo - arriba).max(1) + 1)
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    type Hwnd = *mut c_void;

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    #[repr(C)]
    #[derive(Default)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        flags: u32,
    }

    const GWL_STYLE: i32 = -16;
    const WS_POPUP: isize = 0x8000_0000;
    const WS_VISIBLE: isize = 0x1000_0000;
    const WS_SYSMENU: isize = 0x0008_0000;
    const WS_MINIMIZEBOX: isize = 0x0002_0000;
    const WS_CLIPSIBLINGS: isize = 0x0400_0000;
    const WS_CLIPCHILDREN: isize = 0x0200_0000;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_SHOWWINDOW: u32 = 0x0040;
    const MONITOR_DEFAULTTONEAREST: u32 = 2;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
        fn IsWindowVisible(h: Hwnd) -> i32;
        fn GetClassNameW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn SetWindowLongPtrW(h: Hwnd, indice: i32, valor: isize) -> isize;
        fn SetWindowPos(h: Hwnd, despues: Hwnd, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
        fn MonitorFromWindow(h: Hwnd, flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(m: *mut c_void, info: *mut MonitorInfo) -> i32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
    }

    extern "system" fn buscar(h: Hwnd, lparam: isize) -> i32 {
        // SAFETY: `lparam` es el puntero a `Hwnd` que pasa `ventana()` y vive durante toda la
        // enumeración; las demás llamadas sólo leen de la ventana `h` que da el sistema.
        unsafe {
            let mut pid = 0u32;
            GetWindowThreadProcessId(h, &mut pid);
            if pid != GetCurrentProcessId() || IsWindowVisible(h) == 0 {
                return 1;
            }
            let mut clase = [0u16; 32];
            let n = GetClassNameW(h, clase.as_mut_ptr(), clase.len() as i32).max(0) as usize;
            if String::from_utf16_lossy(&clase[..n]) == "MINIQUADAPP" {
                *(lparam as *mut Hwnd) = h;
                return 0;
            }
        }
        1
    }

    /// La ventana principal de miniquad en este proceso.
    fn ventana() -> Option<Hwnd> {
        let mut h: Hwnd = std::ptr::null_mut();
        // SAFETY: `buscar` sólo escribe en `h`, que sigue vivo al volver `EnumWindows`.
        unsafe { EnumWindows(buscar, &mut h as *mut Hwnd as isize) };
        (!h.is_null()).then_some(h)
    }

    pub fn sin_bordes() -> Result<(), String> {
        let h = ventana().ok_or("no se encontró la ventana del juego")?;
        let mut info = MonitorInfo { cb_size: std::mem::size_of::<MonitorInfo>() as u32, ..Default::default() };
        // SAFETY: `h` es una ventana válida de este proceso e `info` tiene el tamaño declarado
        // en `cb_size`.
        unsafe {
            let monitor = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
            if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
                return Err("no se pudo leer el tamaño del monitor".into());
            }
            let m = info.rc_monitor;
            let (x, y, w, alto) = super::rect_sin_bordes((m.left, m.top, m.right, m.bottom));
            let estilo = WS_POPUP | WS_VISIBLE | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPSIBLINGS | WS_CLIPCHILDREN;
            SetWindowLongPtrW(h, GWL_STYLE, estilo);
            if SetWindowPos(h, std::ptr::null_mut(), x, y, w, alto, SWP_FRAMECHANGED | SWP_NOZORDER | SWP_SHOWWINDOW) == 0 {
                return Err("SetWindowPos falló".into());
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------- Versión del parche

/// Versión del parche instalado por el actualizador (`version-cliente.json`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Parche {
    /// Línea para mostrar ("Parche 2026-12-12 abc1234 (n.º 1765...)").
    pub texto: String,
    /// Explicación para la ayuda emergente.
    pub ayuda: String,
}

/// Arma el texto del parche: `version` = (número, texto del manifiesto) e `instalado` = fecha en
/// que se instaló (la del archivo de versión).
pub fn texto_parche(version: Option<(u64, &str)>, instalado: Option<&str>) -> Parche {
    match version {
        Some((n, t)) => {
            let t = t.trim();
            let texto = if t.is_empty() || t == n.to_string() { format!("Parche n.º {n}") } else { format!("Parche {t} (n.º {n})") };
            let ayuda = match instalado {
                Some(f) => format!("Versión instalada por el actualizador el {f}. Si es más vieja que la del servidor, el juego se actualiza al abrirlo."),
                None => "Versión instalada por el actualizador.".to_string(),
            };
            Parche { texto, ayuda }
        }
        None => Parche {
            texto: "Parche: sin datos".to_string(),
            ayuda: "No está el archivo version-cliente.json del actualizador (copia manual o de desarrollo): no se puede saber qué parche tiene.".to_string(),
        },
    }
}

/// Lee la versión instalada en la carpeta `dir` (la del ejecutable).
pub fn leer_parche(dir: &std::path::Path) -> Parche {
    let v = ao_update::version_local(dir);
    let fecha = std::fs::metadata(dir.join(ao_update::ARCHIVO_VERSION))
        .and_then(|m| m.modified())
        .ok()
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%d/%m/%Y").to_string());
    texto_parche(v.as_ref().map(|v| (v.version, v.version_texto.as_str())), fecha.as_deref())
}

// ---------------------------------------------------------------------- Enlaces

/// ¿Es una dirección web que se puede abrir? Sólo `http://` o `https://`, sin espacios ni
/// comillas (se le pasa como argumento, sin intérprete de comandos, al programa del sistema
/// que abre el navegador).
pub fn url_valida(url: &str) -> bool {
    let u = url.trim();
    (u.starts_with("https://") || u.starts_with("http://"))
        && u.len() > 10
        && !u.chars().any(|c| c.is_whitespace() || c.is_control() || matches!(c, '"' | '\'' | '`' | '<' | '>' | '|' | '^' | '\\'))
}

/// Abre `url` en el navegador del sistema (los botones del `frmLauncher`).
pub fn abrir_url(url: &str) -> Result<(), String> {
    let url = url.trim();
    if !url_valida(url) {
        return Err(format!("dirección no válida: {url}"));
    }
    let mut cmd;
    #[cfg(windows)]
    {
        cmd = std::process::Command::new("rundll32");
        cmd.args(["url.dll,FileProtocolHandler", url]);
    }
    #[cfg(target_os = "macos")]
    {
        cmd = std::process::Command::new("open");
        cmd.arg(url);
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        cmd = std::process::Command::new("xdg-open");
        cmd.arg(url);
    }
    cmd.stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modos() {
        assert_eq!(Modo::de(false, false), Modo::Ventana);
        assert_eq!(Modo::de(false, true), Modo::Ventana);
        assert_eq!(Modo::de(true, false), Modo::Completa);
        assert_eq!(Modo::de(true, true), Modo::SinBordes);
        assert!(!Modo::Ventana.completa_al_crear());
        assert!(Modo::Completa.completa_al_crear());
    }

    #[test]
    fn ventana_sin_bordes_un_pixel_mas_alta() {
        assert_eq!(rect_sin_bordes((0, 0, 1920, 1080)), (0, 0, 1920, 1081));
        // Segundo monitor a la izquierda del principal.
        assert_eq!(rect_sin_bordes((-1280, 56, 0, 1080)), (-1280, 56, 1280, 1025));
    }

    #[test]
    fn version_del_parche() {
        let p = texto_parche(Some((1765500000, "2026-12-12 a62e4fc")), Some("12/12/2026"));
        assert_eq!(p.texto, "Parche 2026-12-12 a62e4fc (n.º 1765500000)");
        assert!(p.ayuda.contains("12/12/2026"));
        assert_eq!(texto_parche(Some((7, "7")), None).texto, "Parche n.º 7");
        assert_eq!(texto_parche(None, None).texto, "Parche: sin datos");
    }

    #[test]
    fn enlaces_validos() {
        assert!(url_valida("https://www.cover-ao.com.ar"));
        assert!(url_valida("http://foro.ejemplo.com/f8/"));
        assert!(!url_valida("www.cover-ao.com.ar"));
        assert!(!url_valida("file:///etc/passwd"));
        assert!(!url_valida("https://a.com & calc"));
        assert!(!url_valida("https://a.com\" x"));
        assert!(!url_valida(""));
    }
}
