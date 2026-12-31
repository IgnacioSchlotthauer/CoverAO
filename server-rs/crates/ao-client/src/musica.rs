//! Música de fondo (P-100, C-214): qué pista suena en cada mapa y el hilo que la toca.
//!
//! `Musica/pistas.txt` (lo escribe `tools/musica/pistas.py`) dice la pista de cada número de
//! música y la de los mapas con pista propia. Sin ese archivo suena `Musica/<número>.ogg|.wav`,
//! como antes.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};

use crate::registro;

/// Segundos que tarda en irse la pista anterior y en aparecer la nueva.
const FUNDIDO: f32 = 2.5;

#[derive(Default, Debug)]
pub struct Pistas {
    inicio: Option<String>,
    numeros: HashMap<i32, String>,
    mapas: HashMap<i32, String>,
}

impl Pistas {
    pub fn cargar(dir: &Path) -> Pistas {
        std::fs::read_to_string(ao_recursos::buscar(dir, "Musica/pistas.txt"))
            .map(|t| Pistas::leer(&t))
            .unwrap_or_default()
    }

    fn leer(texto: &str) -> Pistas {
        let mut p = Pistas::default();
        for l in texto.lines() {
            let l = l.split('#').next().unwrap_or("");
            let Some((clave, pista)) = l.split_once('=') else {
                continue;
            };
            let pista = pista.trim().to_string();
            let mut c = clave.split_whitespace();
            match (c.next(), c.next().and_then(|n| n.parse().ok())) {
                (Some("inicio"), None) => p.inicio = Some(pista),
                (Some("numero"), Some(n)) => drop(p.numeros.insert(n, pista)),
                (Some("mapa"), Some(n)) => drop(p.mapas.insert(n, pista)),
                _ => {}
            }
        }
        p
    }

    /// La pista del menú (`frmConnect` tocaba 7.mid).
    pub fn de_inicio(&self) -> String {
        self.inicio.clone().unwrap_or_else(|| "7".into())
    }

    /// La pista de un número de música y, al entrar a un mapa, la propia del mapa. `None` =
    /// silencio.
    pub fn de(&self, numero: i32, mapa: Option<i32>) -> Option<String> {
        if let Some(p) = mapa.and_then(|m| self.mapas.get(&m)) {
            return Some(p.clone());
        }
        match self.numeros.get(&numero) {
            Some(p) => Some(p.clone()),
            None => (numero > 0).then(|| numero.to_string()),
        }
    }
}

/// Archivo de una pista, si está.
pub fn ruta(dir: &Path, pista: &str) -> Option<PathBuf> {
    for ext in ["ogg", "wav"] {
        for carpeta in ["Musica", "Recursos/Musica", "Recursos/MP3"] {
            let p = ao_recursos::buscar(dir, &format!("{carpeta}/{pista}.{ext}"));
            if p.is_file() {
                return Some(p);
            }
        }
    }
    None
}

/// Lo que tiene que sonar: la pista con su archivo (`None` = silencio) y el volumen (0 a 1).
#[derive(Clone, PartialEq, Debug)]
struct Orden {
    pista: Option<(String, PathBuf)>,
    volumen: f32,
}

/// La música suena desde un hilo propio, con su propia salida de sonido: leer y decodificar una
/// pista de un minuto y medio tarda cerca de medio segundo, y en el hilo del juego se notaría
/// como un tirón al cambiar de mapa.
pub struct Motor {
    tx: Sender<Orden>,
    ultima: Orden,
}

impl Motor {
    pub fn nuevo() -> Motor {
        let (tx, rx) = channel();
        std::thread::spawn(move || hilo(rx));
        Motor {
            tx,
            ultima: Orden { pista: None, volumen: 0.0 },
        }
    }

    /// Se puede llamar en cada cuadro: sólo avisa si algo cambió.
    pub fn sonar(&mut self, pista: Option<(String, PathBuf)>, volumen: f32) {
        let o = Orden { pista, volumen };
        if o != self.ultima {
            self.ultima = o.clone();
            let _ = self.tx.send(o);
        }
    }
}

/// Una pista cargada, sonando en bucle con su nivel de fundido.
struct Sonando {
    pista: String,
    sonido: quad_snd::Sound,
    nivel: f32,
}

fn hilo(rx: Receiver<Orden>) {
    let ctx = quad_snd::AudioContext::new();
    let mut orden = Orden { pista: None, volumen: 0.0 };
    let mut actual: Option<Sonando> = None;
    let mut saliente: Option<Sonando> = None;
    let mut fallo: Option<String> = None;
    let mut antes = Instant::now();
    loop {
        // Mientras hay un fundido, de a pasos; si no, espera la próxima orden.
        let quieto = saliente.is_none() && actual.as_ref().map_or(true, |a| a.nivel >= 1.0);
        let r = if quieto {
            rx.recv().map_err(|_| RecvTimeoutError::Disconnected)
        } else {
            rx.recv_timeout(Duration::from_millis(30))
        };
        match r {
            Ok(o) => orden = rx.try_iter().last().unwrap_or(o),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
        let dt = antes.elapsed().as_secs_f32();
        antes = Instant::now();
        let quiere = orden.pista.as_ref().map(|(p, _)| p);
        if actual.as_ref().is_some_and(|a| Some(&a.pista) != quiere) {
            if let Some(v) = std::mem::replace(&mut saliente, actual.take()) {
                v.sonido.delete(&ctx);
            }
        }
        if let Some(mut v) = saliente.take() {
            v.nivel = fundir(v.nivel, false, dt);
            v.sonido.set_volume(&ctx, v.nivel * orden.volumen);
            if v.nivel > 0.0 {
                saliente = Some(v);
            } else {
                v.sonido.delete(&ctx);
            }
        }
        if let Some(a) = &mut actual {
            a.nivel = fundir(a.nivel, true, dt);
            a.sonido.set_volume(&ctx, a.nivel * orden.volumen);
        } else if let Some((pista, ruta)) = &orden.pista {
            if fallo.as_ref() == Some(pista) {
                continue;
            }
            let sonido = std::fs::read(ruta).ok().and_then(|b| cargar(&ctx, &b));
            if let Some(sonido) = sonido {
                registro::info(&format!("música: {pista}"));
                sonido.play(&ctx, quad_snd::PlaySoundParams { looped: true, volume: 0.0 });
                actual = Some(Sonando { pista: pista.clone(), sonido, nivel: 0.0 });
            } else {
                registro::error(&format!("no se pudo cargar la música {pista}"));
                fallo = Some(pista.clone());
            }
            antes = Instant::now();
        }
    }
}

/// El decodificador entra en pánico con un archivo dañado: en ese caso no hay música y listo.
fn cargar(ctx: &quad_snd::AudioContext, b: &[u8]) -> Option<quad_snd::Sound> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| quad_snd::Sound::load(ctx, b))).ok()
}

/// El volumen (0 a 1) de un fundido después de `dt` segundos.
fn fundir(nivel: f32, sube: bool, dt: f32) -> f32 {
    let paso = dt.clamp(0.0, 0.1) / FUNDIDO;
    if sube {
        (nivel + paso).min(1.0)
    } else {
        (nivel - paso).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editado() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cliente-editado")
    }

    #[test]
    fn pistas_por_mapa_y_numero() {
        let p = Pistas::leer("# nota\ninicio = menu\nnumero 9 = mar\nmapa 34 = nix  # Nix\nmal\n");
        assert_eq!(p.de_inicio(), "menu");
        assert_eq!(p.de(9, Some(34)).as_deref(), Some("nix"), "le gana al número");
        assert_eq!(p.de(9, Some(35)).as_deref(), Some("mar"));
        // `/FORCEMIDI` no es de ningún mapa.
        assert_eq!(p.de(9, None).as_deref(), Some("mar"));
        assert_eq!(p.de(77, None).as_deref(), Some("77"));
        assert_eq!(p.de(0, None), None);
        let sin = Pistas::default();
        assert_eq!((sin.de_inicio().as_str(), sin.de(5, Some(1)).as_deref()), ("7", Some("5")));
    }

    /// Las pistas que se publican: están todas, cada ciudad tiene la suya y pesan poco.
    #[test]
    fn pistas_publicadas() {
        let dir = editado();
        let p = Pistas::cargar(&dir);
        let mut todas: Vec<String> = p.mapas.values().chain(p.numeros.values()).cloned().collect();
        todas.push(p.de_inicio());
        todas.sort();
        todas.dedup();
        assert!(todas.len() >= 20, "{todas:?}");
        for t in &todas {
            let r = ruta(&dir, t).unwrap_or_else(|| panic!("falta Musica/{t}.ogg"));
            assert!(std::fs::metadata(&r).unwrap().len() < 1_500_000, "{t}");
        }
        // Ullathorpe, Nix, Banderbill, Arghâl, Illiandor, Suramei, Lindos, Rinkel, Orac, Nueva
        // Esperanza y Tiama, con el número de música de su mapa.
        let ciudades = [(1, 5), (34, 5), (59, 8), (151, 5), (194, 6), (184, 6), (62, 6), (20, 16), (180, 7), (112, 6), (218, 6)];
        let mut c: Vec<String> = ciudades.iter().map(|&(m, n)| p.de(n, Some(m)).unwrap()).collect();
        c.sort();
        c.dedup();
        assert_eq!(c.len(), ciudades.len(), "{c:?}");
        for t in &todas {
            let b = std::fs::read(ruta(&dir, t).unwrap()).unwrap();
            assert!(b.starts_with(b"OggS"), "{t}");
        }
    }

    #[test]
    fn fundido() {
        assert_eq!(fundir(1.0, true, 0.05), 1.0);
        assert_eq!(fundir(0.0, false, 0.05), 0.0);
        let mut v = 0.0;
        for _ in 0..25 {
            v = fundir(v, true, 0.05);
        }
        assert!((v - 0.5).abs() < 0.01, "{v}");
    }
}
