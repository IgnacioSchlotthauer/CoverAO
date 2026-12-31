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
        (self.sin_bordes_en, self.tamano_en) = (0, 0);
        match modo {
            Modo::Ventana => {
                let (w, h) = (
                    self.cfg.video.ancho.clamp(640, 7680),
                    self.cfg.video.alto.clamp(480, 4320),
                );
                if antes == Modo::SinBordes && cfg!(windows) {
                    // miniquad no sabe que la ventana estaba sin bordes (se hizo a mano): su
                    // `set_fullscreen(false)` la dejaba en la esquina (0, 0). Se le devuelven
                    // el marco y su tamaño, centrada en el monitor donde está (C-146).
                    if let Err(e) = con_bordes_nativo() {
                        crate::registro::error(&format!("volver a la ventana: {e}"));
                        set_fullscreen(false);
                    }
                } else if antes != Modo::Ventana {
                    set_fullscreen(false);
                    // En Windows la salida de miniquad se atiende después y le pone su medida.
                    self.tamano_en = if cfg!(windows) { 3 } else { 0 };
                }
                if self.tamano_en == 0 {
                    poner_tamano(w, h);
                }
            }
            Modo::Completa => set_fullscreen(true),
            Modo::SinBordes => {
                if cfg!(windows) {
                    // Los pedidos a miniquad se atienden en su bucle de mensajes: el cambio
                    // directo se hace un par de cuadros después, para que no lo pisen. Desde la
                    // pantalla completa de miniquad primero se le avisa que sale de ella (si no,
                    // después calcula mal el marco de la ventana).
                    if antes == Modo::Completa {
                        set_fullscreen(false);
                    }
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
        if self.tamano_en > 0 {
            self.tamano_en -= 1;
            if self.tamano_en == 0 {
                poner_tamano(self.cfg.video.ancho, self.cfg.video.alto);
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

/// Antes del lanzador: la ventana con la medida guardada, o ya sin bordes. La crea miniquad, que no mira la escala de
/// Windows (125 %, 150 %...) ni si entra en el monitor (C-309).
pub fn acomodar_al_abrir(cfg: &crate::config::Config) {
    match cfg.modo_pantalla() {
        Modo::Ventana if cfg!(windows) || screen_dpi_scale() > 1.01 => poner_tamano(cfg.video.ancho, cfg.video.alto),
        Modo::SinBordes => {
            if let Err(e) = sin_bordes_nativo() {
                crate::registro::error(&format!("pantalla sin bordes: {e}"));
            }
        }
        _ => {}
    }
}

/// Le da a la ventana un área de dibujo de `ancho`×`alto` (por la escala de la pantalla). En Windows, si no entra en el
/// monitor la achica sin cambiarle la forma (se cortaba abajo) y la centra.
pub fn poner_tamano(ancho: u32, alto: u32) {
    let (w, h) = (ancho.clamp(640, 7680), alto.clamp(480, 4320));
    #[cfg(windows)]
    {
        let k = screen_dpi_scale().max(1.0);
        match win::poner_tamano((w as f32 * k) as i32, (h as f32 * k) as i32) {
            Ok(()) => return,
            Err(e) => crate::registro::error(&format!("tamaño de la ventana: {e}")),
        }
    }
    request_new_screen_size(w as f32, h as f32);
}

/// Dónde va (x, y, ancho, alto, marco incluido) una ventana con un área de dibujo de `area` para que entre centrada en el
/// área de trabajo (izquierda, arriba, derecha, abajo). `marco`: cuánto le suman el título y los bordes.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn rect_que_entra(trabajo: (i32, i32, i32, i32), area: (i32, i32), marco: (i32, i32)) -> (i32, i32, i32, i32) {
    let (izq, arriba, der, abajo) = trabajo;
    let (w, h) = (area.0.max(1), area.1.max(1));
    let (tw, th) = ((der - izq - marco.0).max(1), (abajo - arriba - marco.1).max(1));
    let k = (tw as f32 / w as f32).min(th as f32 / h as f32).min(1.0);
    rect_centrado(trabajo, (w as f32 * k) as i32 + marco.0, (h as f32 * k) as i32 + marco.1)
}

/// Le devuelve el marco a la ventana sin bordes; el tamaño se le da después.
#[cfg(windows)]
fn con_bordes_nativo() -> Result<(), String> {
    win::con_bordes()
}

#[cfg(not(windows))]
fn con_bordes_nativo() -> Result<(), String> {
    Ok(())
}

/// Posición (x, y, ancho, alto) de una ventana de `ancho`×`alto` (con el marco incluido)
/// centrada en el área de trabajo (izquierda, arriba, derecha, abajo) de un monitor, sin
/// salirse por arriba ni por la izquierda.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn rect_centrado(trabajo: (i32, i32, i32, i32), ancho: i32, alto: i32) -> (i32, i32, i32, i32) {
    let (izq, arriba, der, abajo) = trabajo;
    let x = izq + ((der - izq - ancho) / 2).max(0);
    let y = arriba + ((abajo - arriba - alto) / 2).max(0);
    (x, y, ancho, alto)
}

/// Rectángulo (x, y, ancho, alto) de la ventana sin bordes para un monitor con ese rectángulo
/// (izquierda, arriba, derecha, abajo): el monitor más una fila de píxeles.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn rect_sin_bordes(monitor: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (izq, arriba, der, abajo) = monitor;
    (izq, arriba, (der - izq).max(1), (abajo - arriba).max(1) + 1)
}

static ELIGIENDO: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// ¿Está abierta la ventana del sistema para elegir un archivo? El puntero propio se esconde: Windows
/// comparte si se ve o no entre el juego y esa ventana, y quedaba sin puntero (C-270).
pub fn eligiendo_archivo() -> bool {
    ELIGIENDO.load(std::sync::atomic::Ordering::Relaxed)
}

/// Pregunta por un archivo con la ventana del sistema (`None`: canceló). Espera la respuesta: va en otro hilo.
pub fn elegir_archivo(titulo: &str, que: &str, extensiones: &[&str]) -> Result<Option<std::path::PathBuf>, String> {
    ELIGIENDO.store(true, std::sync::atomic::Ordering::Relaxed);
    let r = preguntar_archivo(titulo, que, extensiones);
    ELIGIENDO.store(false, std::sync::atomic::Ordering::Relaxed);
    r
}

fn preguntar_archivo(titulo: &str, que: &str, extensiones: &[&str]) -> Result<Option<std::path::PathBuf>, String> {
    let filtro = extensiones.iter().map(|e| format!("*.{e}")).collect::<Vec<_>>();
    #[cfg(windows)]
    return win::elegir_archivo(titulo, que, &filtro.join(";"));
    #[cfg(not(windows))]
    {
        // La del escritorio que haya.
        let con_z = [format!("--title={titulo}"), format!("--file-filter={que} | {}", filtro.join(" "))];
        let zenity = std::process::Command::new("zenity").arg("--file-selection").args(con_z).output();
        let kdialog = || std::process::Command::new("kdialog").args(["--title", titulo, "--getopenfilename", ".", &filtro.join(" ")]).output();
        let o = zenity.or_else(|_| kdialog()).map_err(|_| "Acá no se puede abrir la ventana para elegir: arrastrá la foto hasta el juego.".to_string())?;
        let p = String::from_utf8_lossy(&o.stdout).trim_end_matches('\n').to_string();
        Ok((o.status.success() && !p.is_empty()).then(|| p.into()))
    }
}

/// ¿La ventana del juego es la que tiene el teclado? (Fuera de Windows no se sabe: sí.)
pub fn ventana_activa() -> bool {
    #[cfg(windows)]
    return win::activa();
    #[cfg(not(windows))]
    true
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
    const WS_CAPTION: isize = 0x00C0_0000;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_SIZEBOX: isize = 0x0004_0000;
    const GWL_EXSTYLE: i32 = -20;
    const SW_RESTORE: i32 = 9;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(h: Hwnd, pid: *mut u32) -> u32;
        fn IsWindowVisible(h: Hwnd) -> i32;
        fn GetClassNameW(h: Hwnd, buf: *mut u16, max: i32) -> i32;
        fn SetWindowLongPtrW(h: Hwnd, indice: i32, valor: isize) -> isize;
        fn SetWindowPos(
            h: Hwnd,
            despues: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn MonitorFromWindow(h: Hwnd, flags: u32) -> *mut c_void;
        fn GetMonitorInfoW(m: *mut c_void, info: *mut MonitorInfo) -> i32;
        fn GetWindowLongPtrW(h: Hwnd, indice: i32) -> isize;
        fn AdjustWindowRectEx(r: *mut Rect, estilo: u32, menu: i32, estilo_ex: u32) -> i32;
        fn IsZoomed(h: Hwnd) -> i32;
        fn ShowWindow(h: Hwnd, cmd: i32) -> i32;
        fn GetForegroundWindow() -> Hwnd;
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

    /// ¿La ventana de adelante es de este proceso?
    pub fn activa() -> bool {
        let mut pid = 0u32;
        // SAFETY: las dos llamadas sólo leen; con una ventana nula (ninguna adelante) `pid` queda en 0.
        unsafe {
            GetWindowThreadProcessId(GetForegroundWindow(), &mut pid);
            pid == GetCurrentProcessId()
        }
    }

    /// `OPENFILENAMEW` de `commdlg.h`.
    #[repr(C)]
    struct OpenFileName {
        largo: u32,
        duena: Hwnd,
        instancia: *mut c_void,
        filtro: *const u16,
        filtro_propio: *mut u16,
        max_filtro_propio: u32,
        indice_filtro: u32,
        archivo: *mut u16,
        max_archivo: u32,
        nombre: *mut u16,
        max_nombre: u32,
        carpeta: *const u16,
        titulo: *const u16,
        flags: u32,
        pos_nombre: u16,
        pos_extension: u16,
        extension: *const u16,
        dato: isize,
        gancho: *mut c_void,
        plantilla: *const u16,
        reservado: *mut c_void,
        reservado2: u32,
        flags_ex: u32,
    }

    #[link(name = "comdlg32")]
    extern "system" {
        fn GetOpenFileNameW(o: *mut OpenFileName) -> i32;
        fn CommDlgExtendedError() -> u32;
    }

    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reservado: *mut c_void, modo: u32) -> i32;
        fn CoUninitialize();
    }

    pub fn elegir_archivo(titulo: &str, que: &str, filtro: &str) -> Result<Option<std::path::PathBuf>, String> {
        use std::os::windows::ffi::OsStringExt;
        const COINIT_APARTMENTTHREADED: u32 = 2;
        // EXPLORER, FILEMUSTEXIST, PATHMUSTEXIST, NOCHANGEDIR (los recursos se leen por ruta relativa) y HIDEREADONLY.
        const FLAGS: u32 = 0x0008_0000 | 0x1000 | 0x0800 | 0x0008 | 0x0004;
        let ancho = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let filtro = [ancho(&format!("{que} ({filtro})")), ancho(filtro), vec![0]].concat();
        let titulo = ancho(titulo);
        let mut archivo = vec![0u16; 4096];
        let mut o = OpenFileName {
            largo: std::mem::size_of::<OpenFileName>() as u32,
            duena: ventana().unwrap_or(std::ptr::null_mut()),
            instancia: std::ptr::null_mut(),
            filtro: filtro.as_ptr(),
            filtro_propio: std::ptr::null_mut(),
            max_filtro_propio: 0,
            indice_filtro: 1,
            archivo: archivo.as_mut_ptr(),
            max_archivo: archivo.len() as u32,
            nombre: std::ptr::null_mut(),
            max_nombre: 0,
            carpeta: std::ptr::null(),
            titulo: titulo.as_ptr(),
            flags: FLAGS,
            pos_nombre: 0,
            pos_extension: 0,
            extension: std::ptr::null(),
            dato: 0,
            gancho: std::ptr::null_mut(),
            plantilla: std::ptr::null(),
            reservado: std::ptr::null_mut(),
            reservado2: 0,
            flags_ex: 0,
        };
        // SAFETY: `o` tiene la forma de `OPENFILENAMEW` y todo lo que apunta (con su cero al final) vive hasta que
        // la llamada vuelve; `archivo` es lo único que escribe, hasta `max_archivo`.
        let (bien, error) = unsafe {
            let com = CoInitializeEx(std::ptr::null_mut(), COINIT_APARTMENTTHREADED);
            let bien = GetOpenFileNameW(&mut o) != 0;
            let error = CommDlgExtendedError();
            if com >= 0 {
                CoUninitialize();
            }
            (bien, error)
        };
        if !bien {
            // Sin error: canceló.
            return if error == 0 { Ok(None) } else { Err("No se pudo abrir la ventana para elegir: arrastrá la foto hasta el juego.".into()) };
        }
        let n = archivo.iter().position(|c| *c == 0).unwrap_or(0);
        Ok(Some(std::ffi::OsString::from_wide(&archivo[..n]).into()))
    }

    /// La ventana principal de miniquad en este proceso.
    fn ventana() -> Option<Hwnd> {
        let mut h: Hwnd = std::ptr::null_mut();
        // SAFETY: `buscar` sólo escribe en `h`, que sigue vivo al volver `EnumWindows`.
        unsafe { EnumWindows(buscar, &mut h as *mut Hwnd as isize) };
        (!h.is_null()).then_some(h)
    }

    /// El monitor donde está la ventana `h`.
    fn monitor(h: Hwnd) -> Result<MonitorInfo, String> {
        let mut info = MonitorInfo {
            cb_size: std::mem::size_of::<MonitorInfo>() as u32,
            ..Default::default()
        };
        // SAFETY: `h` es una ventana válida de este proceso e `info` tiene el tamaño declarado
        // en `cb_size`.
        unsafe {
            let monitor = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
            if monitor.is_null() || GetMonitorInfoW(monitor, &mut info) == 0 {
                return Err("no se pudo leer el tamaño del monitor".into());
            }
        }
        Ok(info)
    }

    /// Le pone a la ventana el estilo de una común (el de miniquad con `window_resizable`).
    pub fn con_bordes() -> Result<(), String> {
        let h = ventana().ok_or("no se encontró la ventana del juego")?;
        let estilo = WS_VISIBLE
            | WS_CLIPSIBLINGS
            | WS_CLIPCHILDREN
            | WS_CAPTION
            | WS_SYSMENU
            | WS_MINIMIZEBOX
            | WS_MAXIMIZEBOX
            | WS_SIZEBOX;
        // SAFETY: `h` es una ventana válida de este proceso.
        unsafe { SetWindowLongPtrW(h, GWL_STYLE, estilo) };
        Ok(())
    }

    /// Ver [`super::poner_tamano`]; `ancho`×`alto` en píxeles reales.
    pub fn poner_tamano(ancho: i32, alto: i32) -> Result<(), String> {
        let h = ventana().ok_or("no se encontró la ventana del juego")?;
        // SAFETY: `h` es una ventana válida de este proceso y `r` vive durante la llamada.
        unsafe {
            // Una maximizada no cambia de tamaño bien: primero se restaura.
            if IsZoomed(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
            let t = monitor(h)?.rc_work;
            let mut r = Rect::default();
            let (estilo, ex) = (GetWindowLongPtrW(h, GWL_STYLE) as u32, GetWindowLongPtrW(h, GWL_EXSTYLE) as u32);
            if AdjustWindowRectEx(&mut r, estilo, 0, ex) == 0 {
                r = Rect::default();
            }
            let marco = (r.right - r.left, r.bottom - r.top);
            let (x, y, w, alto) = super::rect_que_entra((t.left, t.top, t.right, t.bottom), (ancho, alto), marco);
            if SetWindowPos(h, std::ptr::null_mut(), x, y, w, alto, SWP_FRAMECHANGED | SWP_NOZORDER | SWP_SHOWWINDOW) == 0 {
                return Err("SetWindowPos falló".into());
            }
        }
        Ok(())
    }

    pub fn sin_bordes() -> Result<(), String> {
        let h = ventana().ok_or("no se encontró la ventana del juego")?;
        // Una ventana maximizada queda maximizada por dentro aunque se le cambie el estilo (y
        // al volver a la ventana común aparecía maximizada y sin marco): primero se restaura.
        // SAFETY: `h` es una ventana válida de este proceso.
        unsafe {
            if IsZoomed(h) != 0 {
                ShowWindow(h, SW_RESTORE);
            }
        }
        let info = monitor(h)?;
        // SAFETY: `h` es una ventana válida de este proceso.
        unsafe {
            let m = info.rc_monitor;
            let (x, y, w, alto) = super::rect_sin_bordes((m.left, m.top, m.right, m.bottom));
            let estilo = WS_POPUP
                | WS_VISIBLE
                | WS_SYSMENU
                | WS_MINIMIZEBOX
                | WS_CLIPSIBLINGS
                | WS_CLIPCHILDREN;
            SetWindowLongPtrW(h, GWL_STYLE, estilo);
            if SetWindowPos(
                h,
                std::ptr::null_mut(),
                x,
                y,
                w,
                alto,
                SWP_FRAMECHANGED | SWP_NOZORDER | SWP_SHOWWINDOW,
            ) == 0
            {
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
        .map(|t| {
            chrono::DateTime::<chrono::Local>::from(t)
                .format("%d/%m/%Y")
                .to_string()
        });
    texto_parche(
        v.as_ref().map(|v| (v.version, v.version_texto.as_str())),
        fecha.as_deref(),
    )
}

/// C-284: si está abajo un botón del costado del mouse (0 atrás, 1 adelante), con el juego adelante.
/// miniquad no avisa de esos botones; sólo en Windows se le pueden preguntar al sistema.
#[cfg(windows)]
pub fn boton_del_costado(n: usize) -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetAsyncKeyState(tecla: i32) -> i16;
        fn GetForegroundWindow() -> *mut std::ffi::c_void;
        fn GetWindowThreadProcessId(ventana: *mut std::ffi::c_void, proceso: *mut u32) -> u32;
    }
    const VK_XBUTTON1: i32 = 5;
    // SAFETY: sólo consultan el estado; `proceso` es un u32 de esta función.
    unsafe {
        if GetAsyncKeyState(VK_XBUTTON1 + n as i32) >= 0 {
            return false;
        }
        let mut proceso = 0u32;
        GetWindowThreadProcessId(GetForegroundWindow(), &mut proceso);
        proceso == std::process::id()
    }
}

#[cfg(not(windows))]
pub fn boton_del_costado(_n: usize) -> bool {
    false
}

// ---------------------------------------------------------------------- Enlaces

/// ¿Es una dirección web que se puede abrir? Sólo `http://` o `https://`, sin espacios ni
/// comillas (se le pasa como argumento, sin intérprete de comandos, al programa del sistema
/// que abre el navegador).
pub fn url_valida(url: &str) -> bool {
    let u = url.trim();
    (u.starts_with("https://") || u.starts_with("http://"))
        && u.len() > 10
        && !u.chars().any(|c| {
            c.is_whitespace()
                || c.is_control()
                || matches!(c, '"' | '\'' | '`' | '<' | '>' | '|' | '^' | '\\')
        })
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
    cmd.stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// C-309: la del reporte, de 1600×1200 en un monitor de 1920×1080, se cortaba abajo.
    #[test]
    fn la_ventana_entra_en_el_monitor() {
        let trabajo = (0, 0, 1920, 1032);
        let marco = (16, 39);
        assert_eq!(rect_que_entra(trabajo, (1024, 768), marco), (440, 112, 1040, 807), "la que entra conserva su medida");
        // La de 1600×1200, y la de 1024×768 con la pantalla al 150 %.
        for area in [(1600, 1200), (1536, 1152)] {
            let (x, y, w, h) = rect_que_entra(trabajo, area, marco);
            assert!(x >= 0 && y >= 0 && x + w <= 1920 && y + h <= 1032, "{x} {y} {w} {h}");
            assert!(((w - 16) as f32 / (h - 39) as f32 - 4.0 / 3.0).abs() < 0.01, "misma forma");
        }
    }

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
        assert_eq!(
            rect_sin_bordes((-1280, 56, 0, 1080)),
            (-1280, 56, 1280, 1025)
        );
    }

    #[test]
    fn ventana_centrada_al_volver() {
        assert_eq!(
            rect_centrado((0, 0, 1920, 1040), 1040, 807),
            (440, 116, 1040, 807)
        );
        // Más grande que el monitor: arriba a la izquierda, sin salirse.
        assert_eq!(
            rect_centrado((0, 0, 1280, 720), 1600, 900),
            (0, 0, 1600, 900)
        );
        // Monitor a la izquierda del principal.
        assert_eq!(
            rect_centrado((-1280, 0, 0, 1000), 800, 600),
            (-1040, 200, 800, 600)
        );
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
