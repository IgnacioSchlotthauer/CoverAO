//! Sonidos (`Recursos/WAV/<n>.wav`) y música opcional (`Musica/<n>.ogg|.wav`).
//!
//! Cargar un sonido en macroquad es `async`, así que los pedidos se encolan y se atienden una
//! vez por cuadro desde el bucle principal ([`Sonido::atender`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::audio::{self, PlaySoundParams, Sound};

use crate::registro;

/// Se pone en `true` si el hilo de audio se cayó (por ejemplo, una PC sin placa de sonido o sin
/// dispositivo predeterminado): el juego sigue, sin sonido. Lo marca el registro de errores.
pub static AUDIO_ROTO: AtomicBool = AtomicBool::new(false);

/// Carga un sonido sin dejar que un archivo dañado cierre el juego: el decodificador de
/// macroquad entra en pánico con datos inválidos. En escritorio la carga termina en la primera
/// vuelta del `Future`, así que se la sondea una vez dentro de `catch_unwind`.
fn cargar_seguro(bytes: &[u8]) -> Option<Sound> {
    use std::future::Future;
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    fn nada(_: *const ()) {}
    fn clonar(p: *const ()) -> RawWaker {
        RawWaker::new(p, &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clonar, nada, nada, nada);
    // SAFETY: las funciones del vtable no hacen nada y no usan el puntero.
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut f = std::pin::pin!(audio::load_sound_from_bytes(bytes));
        let mut cx = Context::from_waker(&waker);
        match f.as_mut().poll(&mut cx) {
            Poll::Ready(Ok(s)) => Some(s),
            _ => None,
        }
    }))
    .ok()
    .flatten()
}

pub struct Sonido {
    dir: PathBuf,
    pub efectos: bool,
    pub volumen_efectos: f32,
    pub musica: bool,
    pub volumen_musica: f32,
    cache: HashMap<String, Option<Sound>>,
    pendientes: Vec<(String, f32, bool)>,
    musica_actual: Option<(i32, Sound)>,
    musica_pedida: Option<i32>,
    /// Si el audio falló al iniciar, no se intenta más.
    roto: bool,
}

impl Sonido {
    pub fn new(dir: &Path, cfg: &crate::config::Sonido) -> Sonido {
        Sonido {
            dir: dir.to_path_buf(),
            efectos: cfg.efectos,
            volumen_efectos: cfg.volumen_efectos.min(100) as f32 / 100.0,
            musica: cfg.musica,
            volumen_musica: cfg.volumen_musica.min(100) as f32 / 100.0,
            cache: HashMap::new(),
            pendientes: Vec::new(),
            musica_actual: None,
            musica_pedida: None,
            roto: false,
        }
    }

    /// Pide reproducir `Recursos/WAV/<n>.wav`. `distancia` (en baldosas) baja el volumen.
    pub fn wav(&mut self, n: i32, distancia: i32) {
        if n > 0 {
            self.wav_nombre(&n.to_string(), distancia);
        }
    }

    /// Pide reproducir `Recursos/WAV/<nombre>.wav`.
    pub fn wav_nombre(&mut self, nombre: &str, distancia: i32) {
        if !self.efectos || self.roto {
            return;
        }
        let vol = if distancia > 14 { 0.0 } else { 1.0 - distancia.max(0) as f32 / 18.0 };
        if vol <= 0.0 {
            return;
        }
        if self.pendientes.len() < 16 {
            self.pendientes.push((nombre.to_string(), vol, false));
        }
    }

    /// Pide la música `n` (0 = silencio).
    pub fn pedir_musica(&mut self, n: i32) {
        self.musica_pedida = Some(n);
    }

    pub fn aplicar_config(&mut self, cfg: &crate::config::Sonido) {
        self.efectos = cfg.efectos;
        self.volumen_efectos = cfg.volumen_efectos.min(100) as f32 / 100.0;
        let cambia = self.musica != cfg.musica;
        self.musica = cfg.musica;
        self.volumen_musica = cfg.volumen_musica.min(100) as f32 / 100.0;
        if let Some((_, s)) = &self.musica_actual {
            audio::set_sound_volume(s, if self.musica { self.volumen_musica } else { 0.0 });
        }
        if cambia && self.musica {
            if let Some((n, _)) = self.musica_actual.take() {
                self.musica_pedida = Some(n);
            }
        }
    }

    fn ruta_wav(&self, nombre: &str) -> Option<PathBuf> {
        let p = ao_recursos::buscar(&self.dir, &format!("Recursos/WAV/{nombre}.wav"));
        p.is_file().then_some(p)
    }

    fn ruta_musica(&self, n: i32) -> Option<PathBuf> {
        for ext in ["ogg", "wav"] {
            for carpeta in ["Musica", "Recursos/Musica", "Recursos/MP3"] {
                let p = ao_recursos::buscar(&self.dir, &format!("{carpeta}/{n}.{ext}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    }

    fn cargar(&mut self, nombre: &str, ruta: Option<PathBuf>) -> Option<Sound> {
        if let Some(s) = self.cache.get(nombre) {
            return s.clone();
        }
        let s = match ruta.and_then(|r| std::fs::read(r).ok()) {
            Some(bytes) => {
                let s = cargar_seguro(&bytes);
                if s.is_none() {
                    registro::error(&format!("no se pudo cargar el sonido {nombre} (archivo dañado o formato no soportado)"));
                }
                s
            }
            None => None,
        };
        if self.cache.len() > 200 {
            self.cache.clear();
        }
        self.cache.insert(nombre.to_string(), s.clone());
        s
    }

    /// Atiende los pedidos encolados. Se llama una vez por cuadro.
    pub fn atender(&mut self) {
        if !self.roto && AUDIO_ROTO.load(Ordering::Relaxed) {
            self.roto = true;
            self.parar_musica();
        }
        if self.roto {
            self.pendientes.clear();
            return;
        }
        let pend = std::mem::take(&mut self.pendientes);
        for (nombre, vol, _) in pend {
            let ruta = self.ruta_wav(&nombre);
            if let Some(s) = self.cargar(&nombre, ruta) {
                audio::play_sound(&s, PlaySoundParams { looped: false, volume: vol * self.volumen_efectos });
            }
        }
        if let Some(n) = self.musica_pedida.take() {
            if self.musica_actual.as_ref().map(|(m, _)| *m) != Some(n) {
                if let Some((_, s)) = self.musica_actual.take() {
                    audio::stop_sound(&s);
                }
                if n > 0 && self.musica {
                    if let Some(ruta) = self.ruta_musica(n) {
                        let clave = format!("musica-{n}");
                        if let Some(s) = self.cargar(&clave, Some(ruta)) {
                            audio::play_sound(&s, PlaySoundParams { looped: true, volume: self.volumen_musica });
                            self.musica_actual = Some((n, s));
                        }
                    }
                }
            }
        }
    }

    /// Para la música (al desconectar).
    pub fn parar_musica(&mut self) {
        if let Some((_, s)) = self.musica_actual.take() {
            audio::stop_sound(&s);
        }
    }
}
