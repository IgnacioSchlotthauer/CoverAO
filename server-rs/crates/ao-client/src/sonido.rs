//! Sonidos (`Recursos/WAV/<n>.wav`) y música opcional (`Musica/<n>.ogg|.wav`).
//!
//! Cargar un sonido en macroquad es `async`, así que los pedidos se encolan y se atienden una
//! vez por cuadro desde el bucle principal ([`Sonido::atender`]).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use macroquad::audio::{self, PlaySoundParams, Sound};

use crate::musica::{self, Motor, Pistas};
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

/// Duración en segundos de un `.wav` PCM (chunks `fmt ` y `data`). `None` si no se entiende.
#[cfg(test)]
pub fn duracion_wav(b: &[u8]) -> Option<f64> {
    if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
        return None;
    }
    let mut i = 12;
    let mut byte_rate = 0u32;
    while i + 8 <= b.len() {
        let id = &b[i..i + 4];
        let tam = u32::from_le_bytes([b[i + 4], b[i + 5], b[i + 6], b[i + 7]]) as usize;
        let cuerpo = i + 8;
        if id == b"fmt " && cuerpo + 12 <= b.len() {
            byte_rate =
                u32::from_le_bytes([b[cuerpo + 8], b[cuerpo + 9], b[cuerpo + 10], b[cuerpo + 11]]);
        } else if id == b"data" {
            if byte_rate == 0 {
                return None;
            }
            let tam = tam.min(b.len().saturating_sub(cuerpo));
            return Some(tam as f64 / byte_rate as f64);
        }
        i = cuerpo + tam + (tam & 1);
    }
    None
}

/// 50 = `SND_NAVEGANDO`, que el cliente pide en cada paso del barco (`DoPasosFx`). El `50.wav` de
/// los recursos es un oleaje de 7,6 s: aturdía y seguía sonando después de bajar de la barca. Acá
/// es un golpe de remo de medio segundo, bajo y espaciado (P-104).
const NAVEGANDO: &str = "50";
/// Segundos entre dos golpes de remo y su volumen respecto del resto de los efectos.
const REMO_CADA: f64 = 1.5;
const REMO_VOLUMEN: f32 = 0.8;

/// Sonidos que el cliente trae adentro y usa en lugar del archivo de `Recursos/WAV`.
///
/// 14 = `SND_PESCAR` (el servidor lo manda en cada intento de pesca). El `14.wav` de los recursos
/// de CoverAO no es un chapoteo sino un estruendo grave de 5 s que crece (y se apila en cada
/// intento): suena "nada que ver". Se usa el chapoteo de 1,1 s del Argentum original (el 14.wav
/// clásico, PCM 8 bits 22 kHz). V0.9 no tocaba ningún sonido al pescar.
fn incorporado(nombre: &str) -> Option<&'static [u8]> {
    match nombre {
        "14" => Some(include_bytes!("../assets/sonidos/pescar.wav")),
        NAVEGANDO => Some(include_bytes!("../assets/sonidos/remo.wav")),
        _ => None,
    }
}

/// El mismo efecto no arranca dos veces en menos de esto (segundos).
const SEPARACION_MINIMA: f64 = 0.08;

pub struct Sonido {
    dir: PathBuf,
    pub efectos: bool,
    pub volumen_efectos: f32,
    pub musica: bool,
    pub volumen_musica: f32,
    /// Ruido del barco (`SND_NAVEGANDO`); ver [`crate::config::Sonido::navegacion`].
    pub navegacion: bool,
    cache: HashMap<String, Option<Sound>>,
    /// C-288: por cuánto se baja cada efecto cargado ([`crate::nivel`]).
    ganancias: HashMap<String, f32>,
    ultimo_inicio: HashMap<String, f64>,
    pendientes: Vec<(String, f32, bool)>,
    pistas: Pistas,
    /// La pista que tiene que sonar (`None` = silencio).
    musica_pedida: Option<String>,
    /// Su archivo (`None` si no está), buscado una sola vez por pista.
    musica_archivo: Option<(String, Option<PathBuf>)>,
    motor: Option<Motor>,
    /// Mapa recién cargado: el `PlayMidi` que sigue es el suyo (los demás son de `/FORCEMIDI`).
    musica_mapa: Option<i32>,
    /// Sonidos ambientales en bucle que están sonando (lluvia, fogata) y los que se pidieron
    /// en este cuadro, con su volumen (ver [`Sonido::ambiente`]).
    bucles: HashMap<String, Sound>,
    bucles_pedidos: Vec<(String, f32)>,
    /// Si el audio falló al iniciar, no se intenta más.
    roto: bool,
    /// Si están los cascos de la montura ([`CASCOS_MONTURA`]); se mira la primera vez.
    hay_cascos: Option<bool>,
}

/// Pasos a pie (`SND_PASOS1`/`SND_PASOS2` del cliente viejo).
pub const PASOS_PIE: [i32; 2] = [23, 24];
/// Cascos de la montura (D-436: `cliente-editado/WAV/374.wav` y `375.wav`, llegan en el
/// parche; el cliente VB6 no los tiene).
pub const CASCOS_MONTURA: [i32; 2] = [374, 375];

/// El sonido de un paso: alterna los dos de cada par con `pie`. Montado suenan los cascos si
/// están; si no, los pasos de siempre (nunca silencio: `DoPasosFx` del VB6 siempre sonaba).
pub fn sonido_paso(montado: bool, pie: bool, hay_cascos: bool) -> i32 {
    let par = if montado && hay_cascos {
        CASCOS_MONTURA
    } else {
        PASOS_PIE
    };
    par[if pie { 0 } else { 1 }]
}

impl Sonido {
    pub fn new(dir: &Path, cfg: &crate::config::Sonido) -> Sonido {
        Sonido {
            dir: dir.to_path_buf(),
            efectos: cfg.efectos,
            volumen_efectos: cfg.volumen_efectos.min(100) as f32 / 100.0,
            musica: cfg.musica,
            volumen_musica: cfg.volumen_musica.min(100) as f32 / 100.0,
            navegacion: cfg.navegacion,
            cache: HashMap::new(),
            ganancias: HashMap::new(),
            ultimo_inicio: HashMap::new(),
            pendientes: Vec::new(),
            pistas: Pistas::cargar(dir),
            musica_pedida: None,
            musica_archivo: None,
            motor: None,
            musica_mapa: None,
            bucles: HashMap::new(),
            bucles_pedidos: Vec::new(),
            roto: false,
            hay_cascos: None,
        }
    }

    /// Si están los dos sonidos de cascos de la montura en `Recursos/WAV/`.
    pub fn hay_cascos(&mut self) -> bool {
        if self.hay_cascos.is_none() {
            let hay = CASCOS_MONTURA
                .iter()
                .all(|n| self.ruta_wav(&n.to_string()).is_some());
            self.hay_cascos = Some(hay);
        }
        self.hay_cascos == Some(true)
    }

    /// Pide reproducir `Recursos/WAV/<n>.wav`. `distancia` (en baldosas) baja el volumen.
    pub fn wav(&mut self, n: i32, distancia: i32) {
        if n > 0 {
            self.wav_nombre(&n.to_string(), distancia);
        }
    }

    /// Pide reproducir `Recursos/WAV/<nombre>.wav`.
    pub fn wav_nombre(&mut self, nombre: &str, distancia: i32) {
        if !self.efectos || self.roto || (!self.navegacion && nombre == NAVEGANDO) {
            return;
        }
        let vol = if distancia > 14 {
            0.0
        } else {
            1.0 - distancia.max(0) as f32 / 18.0
        };
        if vol <= 0.0 {
            return;
        }
        let vol = if nombre == NAVEGANDO { vol * REMO_VOLUMEN } else { vol };
        if self.pendientes.len() < 16 {
            self.pendientes.push((nombre.to_string(), vol, false));
        }
    }

    /// Sonidos ambientales que tienen que estar sonando en bucle (`RenderSounds` del cliente
    /// viejo: la lluvia adentro o afuera, el fuego de una fogata cerca), con su volumen de 0 a
    /// 1. Se llama una vez por cuadro; los que no se piden se cortan.
    pub fn ambiente(&mut self, pedidos: Vec<(String, f32)>) {
        self.bucles_pedidos = pedidos;
    }

    /// Se cargó un mapa: la próxima música que mande el servidor es la de ese mapa.
    pub fn mapa_nuevo(&mut self, mapa: i32) {
        self.musica_mapa = Some(mapa);
    }

    /// Pide la música `n` del servidor (0 = silencio, salvo que el mapa tenga pista propia).
    pub fn pedir_musica(&mut self, n: i32) {
        self.musica_pedida = self.pistas.de(n, self.musica_mapa.take());
    }

    /// Música de la pantalla de inicio.
    pub fn musica_inicio(&mut self) {
        self.musica_pedida = Some(self.pistas.de_inicio());
    }

    /// Corta el remo al bajar de la barca.
    pub fn dejar_de_navegar(&mut self) {
        self.pendientes.retain(|(n, ..)| n != NAVEGANDO);
        if let Some(Some(s)) = self.cache.get(NAVEGANDO) {
            audio::stop_sound(s);
        }
    }

    pub fn aplicar_config(&mut self, cfg: &crate::config::Sonido) {
        self.efectos = cfg.efectos;
        self.navegacion = cfg.navegacion;
        self.volumen_efectos = cfg.volumen_efectos.min(100) as f32 / 100.0;
        self.musica = cfg.musica;
        self.volumen_musica = cfg.volumen_musica.min(100) as f32 / 100.0;
    }

    fn ruta_wav(&self, nombre: &str) -> Option<PathBuf> {
        let p = ao_recursos::buscar(&self.dir, &format!("Recursos/WAV/{nombre}.wav"));
        p.is_file().then_some(p)
    }

    fn cargar(&mut self, nombre: &str, ruta: Option<PathBuf>) -> Option<Sound> {
        if let Some(s) = self.cache.get(nombre) {
            return s.clone();
        }
        let bytes = match incorporado(nombre) {
            Some(b) => Some(b.to_vec()),
            None => ruta.and_then(|r| std::fs::read(r).ok()),
        };
        let s = match bytes {
            Some(mut bytes) => {
                if !nombre.starts_with("bucle-") {
                    bytes = crate::nivel::recortar(nombre, bytes);
                    self.ganancias.insert(nombre.to_string(), crate::nivel::ganancia(&bytes));
                }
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
            self.motor = None;
        }
        if self.roto {
            self.pendientes.clear();
            self.bucles_pedidos.clear();
            return;
        }
        self.atender_bucles();
        let pend = std::mem::take(&mut self.pendientes);
        let ahora = macroquad::time::get_time();
        for (nombre, vol, _) in pend {
            if !self.puede_sonar(&nombre, ahora) {
                continue;
            }
            let ruta = self.ruta_wav(&nombre);
            if let Some(s) = self.cargar(&nombre, ruta) {
                let vol = vol * self.ganancias.get(&nombre).copied().unwrap_or(1.0);
                audio::play_sound(
                    &s,
                    PlaySoundParams {
                        looped: false,
                        volume: vol * self.volumen_efectos,
                    },
                );
                self.ultimo_inicio.insert(nombre, ahora);
            }
        }
        self.atender_musica();
    }

    /// Le dice al hilo de la música qué tiene que sonar (cambia de pista con un fundido; si el
    /// mapa nuevo tiene la misma, sigue sin cortarse).
    fn atender_musica(&mut self) {
        let mut pista = None;
        if let Some(p) = self.musica_pedida.as_ref().filter(|_| self.musica) {
            if self.musica_archivo.as_ref().map(|(n, _)| n) != Some(p) {
                self.musica_archivo = Some((p.clone(), musica::ruta(&self.dir, p)));
            }
            pista = self.musica_archivo.clone().and_then(|(p, r)| Some((p, r?)));
        }
        if pista.is_some() && self.motor.is_none() {
            self.motor = Some(Motor::nuevo());
        }
        if let Some(m) = &mut self.motor {
            m.sonar(pista, self.volumen_musica);
        }
    }

    /// Arranca, corta o cambia el volumen de los sonidos ambientales en bucle.
    fn atender_bucles(&mut self) {
        let pedidos: Vec<(String, f32)> = if self.efectos {
            self.bucles_pedidos
                .iter()
                .filter(|(_, v)| *v > 0.0)
                .cloned()
                .collect()
        } else {
            Vec::new()
        };
        let sobran: Vec<String> = self
            .bucles
            .keys()
            .filter(|k| !pedidos.iter().any(|(n, _)| n == *k))
            .cloned()
            .collect();
        for k in sobran {
            if let Some(s) = self.bucles.remove(&k) {
                audio::stop_sound(&s);
                registro::info(&format!("sonido ambiental: termina {k}"));
            }
        }
        for (nombre, vol) in pedidos {
            let vol = vol * self.volumen_efectos;
            if let Some(s) = self.bucles.get(&nombre) {
                audio::set_sound_volume(s, vol);
                continue;
            }
            let clave = format!("bucle-{nombre}");
            let ruta = self.ruta_wav(&nombre);
            if let Some(s) = self.cargar(&clave, ruta) {
                audio::play_sound(
                    &s,
                    PlaySoundParams {
                        looped: true,
                        volume: vol,
                    },
                );
                registro::info(&format!("sonido ambiental: empieza {nombre}"));
                self.bucles.insert(nombre, s);
            }
        }
    }

    /// Evita que un efecto se apile consigo mismo: ninguno arranca dos veces en menos de 80 ms y
    /// el remo va espaciado.
    fn puede_sonar(&self, nombre: &str, ahora: f64) -> bool {
        let Some(&t) = self.ultimo_inicio.get(nombre) else {
            return true;
        };
        ahora - t >= if nombre == NAVEGANDO { REMO_CADA } else { SEPARACION_MINIMA }
    }

    /// Para la música y los sonidos ambientales (al desconectar).
    pub fn parar_musica(&mut self) {
        self.musica_pedida = None;
        self.musica_mapa = None;
        self.bucles_pedidos.clear();
        for (_, s) in self.bucles.drain() {
            audio::stop_sound(&s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{duracion_wav, incorporado, sonido_paso};

    /// Montado suenan los cascos alternados; sin los archivos, los pasos de siempre.
    #[test]
    fn pasos_de_la_montura() {
        assert_eq!(
            [
                sonido_paso(false, true, true),
                sonido_paso(false, false, true)
            ],
            [23, 24]
        );
        assert_eq!(
            [
                sonido_paso(true, true, true),
                sonido_paso(true, false, true)
            ],
            [374, 375]
        );
        assert_eq!(
            [
                sonido_paso(true, true, false),
                sonido_paso(true, false, false)
            ],
            [23, 24]
        );
        let raiz =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cliente-editado/WAV");
        if raiz.is_dir() {
            for n in super::CASCOS_MONTURA {
                assert!(
                    raiz.join(format!("{n}.wav")).is_file(),
                    "falta cliente-editado/WAV/{n}.wav"
                );
            }
        }
    }

    /// El chapoteo de pesca incorporado es un WAV corto que se entiende (el de los recursos
    /// dura más de 5 s).
    #[test]
    fn sonido_de_pesca_incorporado() {
        let b = incorporado("14").expect("14 viene incorporado");
        let d = duracion_wav(b).expect("PCM");
        assert!((1.0..1.3).contains(&d), "{d}");
        assert!(incorporado("13").is_none());
    }

    /// P-104: el remo es corto (el `50.wav` de los recursos dura 7,6 s y seguía sonando al bajar
    /// de la barca) y no llega a taparse con el siguiente.
    #[test]
    fn sonido_de_navegar_incorporado() {
        let d = duracion_wav(incorporado("50").expect("50 viene incorporado")).expect("PCM");
        assert!((0.3..0.8).contains(&d) && d < super::REMO_CADA, "{d}");
    }

    #[test]
    fn duracion_de_los_wav_del_cliente() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../Cliente/Recursos/WAV/50.wav");
        if let Ok(b) = std::fs::read(&p) {
            let d = duracion_wav(&b).expect("50.wav es PCM");
            assert!(d > 0.2 && d < 30.0, "{d}");
        }
        // WAV mínimo: 8000 bytes/s, 4000 bytes de datos = 0.5 s.
        let mut w = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        w.extend_from_slice(&16u32.to_le_bytes());
        w.extend_from_slice(&[1, 0, 1, 0]);
        w.extend_from_slice(&8000u32.to_le_bytes());
        w.extend_from_slice(&8000u32.to_le_bytes());
        w.extend_from_slice(&[1, 0, 8, 0]);
        w.extend_from_slice(b"data");
        w.extend_from_slice(&4000u32.to_le_bytes());
        w.extend(std::iter::repeat(0u8).take(4000));
        assert_eq!(duracion_wav(&w), Some(0.5));
    }
}
