//! Lo que se escucha: ordena los cuadros de cada persona, disimula los que faltan y los mezcla con el
//! volumen y el lado que les toca según dónde está el que habla.

use crate::codec::{Decodificador, CUADRO};
use ao_protocol::voz::{Alcances, Cuadro};
use std::collections::{BTreeMap, HashMap, VecDeque};

/// Cuadros que se juntan antes de empezar a sonar (80 ms): tapan la irregularidad de la red.
const COLCHON: usize = 2;
/// Si no se juntaron en este tiempo, suena con lo que haya.
const ESPERA_MS: u64 = 120;
/// Con más cuadros que estos en espera se saltea uno, para no quedar atrasado.
const DE_MAS: usize = 5;
/// Cuadros que se inventan antes de dar por terminado lo que se decía.
const INVENTADOS: u32 = 3;
/// Un salto más grande que este en la numeración es otra conversación.
const SALTO: i64 = 50;

/// Volumen de cada oído (izquierdo, derecho) para una voz a `dx`, `dy` tiles.
pub fn volumen(alcances: &Alcances, modo: u8, dx: i8, dy: i8) -> (f32, f32) {
    let alcance = f32::from(alcances.get(modo as usize).copied().unwrap_or(1).max(1));
    let (x, y) = (f32::from(dx), f32::from(dy));
    let d = (x * x + y * y).sqrt();
    // Pegado, entero; en el borde queda un 15 %, para que se note que hay alguien.
    let lejos = ((d - 1.0) / alcance).clamp(0.0, 1.0);
    let base = 0.15 + 0.85 * (1.0 - lejos).powf(1.5);
    // Con el balance nunca se apaga del todo un oído: se hace raro con auriculares.
    let lado = (x / 8.0).clamp(-1.0, 1.0) * 0.7;
    let ang = (lado + 1.0) * std::f32::consts::FRAC_PI_4;
    let r = std::f32::consts::SQRT_2;
    ((base * ang.cos() * r).min(1.0), (base * ang.sin() * r).min(1.0))
}

/// Una persona que se está escuchando.
pub struct Hablante {
    dec: Decodificador,
    /// Cuadros por sonar, con la numeración sin vueltas.
    cola: BTreeMap<i64, Vec<u8>>,
    ultimo: Option<i64>,
    proximo: i64,
    sonando: bool,
    /// Llegó el último cuadro de lo que decía.
    fin: Option<i64>,
    /// Cuándo empezó a juntarse la cola (ms).
    desde: u64,
    /// Cuándo llegó el último cuadro (ms).
    pub visto: u64,
    pub modo: u8,
    inventados: u32,
    pcm: VecDeque<f32>,
    vol: (f32, f32),
    objetivo: (f32, f32),
}

impl Hablante {
    pub fn nuevo() -> Option<Self> {
        Some(Self {
            dec: Decodificador::nuevo()?,
            cola: BTreeMap::new(),
            ultimo: None,
            proximo: 0,
            sonando: false,
            fin: None,
            desde: 0,
            visto: 0,
            modo: 0,
            inventados: 0,
            pcm: VecDeque::new(),
            vol: (0.0, 0.0),
            objetivo: (0.0, 0.0),
        })
    }

    pub fn recibir(&mut self, ahora: u64, c: &Cuadro, vol: (f32, f32)) {
        let mut n = i64::from(c.sec);
        if let Some(u) = self.ultimo {
            // La vuelta de los 65.536 más cercana al último que llegó.
            n += (u - n + 32_768).div_euclid(65_536) * 65_536;
            if (n - u).abs() > SALTO {
                self.cola.clear();
                self.sonando = false;
                self.fin = None;
            } else if self.sonando && n < self.proximo {
                return; // Llegó tarde: ya se disimuló.
            }
        }
        if !self.sonando && self.cola.is_empty() {
            self.desde = ahora;
            self.fin = None;
            if self.pcm.is_empty() {
                self.vol = vol;
            }
        }
        self.ultimo = Some(self.ultimo.map_or(n, |u| if (n - u).abs() > SALTO { n } else { u.max(n) }));
        self.visto = ahora;
        self.modo = c.modo;
        self.objetivo = vol;
        if c.fin {
            self.fin = Some(n);
        } else if self.fin.is_some_and(|f| n > f) {
            self.fin = None; // Volvió a hablar antes de que terminara de sonar lo anterior.
        }
        self.cola.insert(n, c.audio.to_vec());
        while self.cola.len() > DE_MAS * 3 {
            self.cola.pop_first();
        }
    }

    /// Suma `n` muestras a cada oído de `sale` (intercalado). `false`: no tiene nada que decir.
    pub fn sumar(&mut self, ahora: u64, sale: &mut [f32]) -> bool {
        let n = sale.len() / 2;
        let listo = self.cola.len() >= COLCHON
            || (!self.cola.is_empty() && (self.fin.is_some() || ahora >= self.desde + ESPERA_MS));
        if !self.sonando && listo {
            self.sonando = true;
            self.inventados = 0;
            self.proximo = *self.cola.keys().next().expect("no está vacía");
        }
        while self.sonando && self.pcm.len() < n {
            self.decodificar_uno();
        }
        if self.pcm.is_empty() {
            return false;
        }
        // El volumen cambia de a poco en el bloque: sin chasquidos al caminar.
        let (di, dd) = (
            (self.objetivo.0 - self.vol.0) / n as f32,
            (self.objetivo.1 - self.vol.1) / n as f32,
        );
        for par in sale.chunks_exact_mut(2) {
            let v = self.pcm.pop_front().unwrap_or(0.0);
            self.vol = (self.vol.0 + di, self.vol.1 + dd);
            par[0] += v * self.vol.0;
            par[1] += v * self.vol.1;
        }
        self.vol = self.objetivo;
        true
    }

    fn decodificar_uno(&mut self) {
        while self.cola.len() > DE_MAS {
            self.cola.pop_first();
            self.proximo = *self.cola.keys().next().expect("quedan");
        }
        let pcm: [f32; CUADRO] = if let Some(d) = self.cola.remove(&self.proximo) {
            self.inventados = 0;
            self.dec.decodificar(Some(&d), false)
        } else if let Some(sig) = self.cola.get(&(self.proximo + 1)) {
            self.dec.decodificar(Some(sig), true)
        } else if !self.cola.is_empty() {
            self.dec.decodificar(None, false)
        } else if self.fin.is_some_and(|f| self.proximo > f) || self.inventados >= INVENTADOS {
            self.sonando = false;
            return;
        } else {
            // No llegó a tiempo. No se avanza: si aparece, suena, con 40 ms más de colchón.
            self.inventados += 1;
            self.pcm.extend(self.dec.decodificar(None, false));
            return;
        };
        self.proximo += 1;
        self.pcm.extend(pcm);
    }

    fn callado(&self) -> bool {
        !self.sonando && self.cola.is_empty() && self.pcm.is_empty()
    }
}

/// Todas las voces que se oyen.
#[derive(Default)]
pub struct Mezcla {
    pub hablantes: HashMap<i16, Hablante>,
}

/// Un hablante callado se olvida después de esto (ms).
const OLVIDAR: u64 = 10_000;

impl Mezcla {
    pub fn recibir(&mut self, ahora: u64, char_index: i16, c: &Cuadro, vol: (f32, f32)) {
        let h = match self.hablantes.entry(char_index) {
            std::collections::hash_map::Entry::Occupied(e) => e.into_mut(),
            std::collections::hash_map::Entry::Vacant(e) => match Hablante::nuevo() {
                Some(h) => e.insert(h),
                None => return,
            },
        };
        h.recibir(ahora, c, vol);
    }

    /// Hay algo sonando o por sonar.
    pub fn activa(&self) -> bool {
        self.hablantes.values().any(|h| !h.callado())
    }

    /// Llena `sale` (estéreo intercalado) con la mezcla.
    pub fn mezclar(&mut self, ahora: u64, general: f32, sale: &mut [f32]) {
        sale.fill(0.0);
        for h in self.hablantes.values_mut() {
            h.sumar(ahora, sale);
        }
        for v in sale.iter_mut() {
            // Hasta 0,7 igual; de ahí se aplana, para que varias voces juntas no saturen.
            let x = *v * general;
            *v = if x.abs() <= 0.7 { x } else { x.signum() * (0.7 + 0.3 * ((x.abs() - 0.7) / 0.3).tanh()) };
        }
        self.hablantes.retain(|_, h| !h.callado() || ahora < h.visto + OLVIDAR);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::codec::{Codificador, HZ};
    use ao_protocol::voz::{modo, ALCANCES};

    fn cuadros(n: usize) -> Vec<Vec<u8>> {
        let mut c = Codificador::nuevo().unwrap();
        (0..n)
            .map(|k| {
                let q: Vec<f32> = (0..CUADRO)
                    .map(|i| 0.3 * ((k * CUADRO + i) as f32 / HZ as f32 * 200.0 * std::f32::consts::TAU).sin())
                    .collect();
                c.codificar(q.as_slice().try_into().unwrap()).unwrap()
            })
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    /// Pasa `q` por la mezcla en bloques de 10 ms; `llega(k)` = ms en que llega el cuadro `k`.
    fn pasar(q: &[Vec<u8>], primero: u16, llega: impl Fn(usize) -> Option<u64>, ms: u64) -> Vec<f32> {
        let mut m = Mezcla::default();
        let mut sale = Vec::new();
        let mut b = vec![0f32; HZ / 100 * 2];
        for t in (0..ms).step_by(10) {
            for (k, d) in q.iter().enumerate() {
                if llega(k).is_some_and(|l| l / 10 * 10 == t) {
                    let c = Cuadro {
                        sec: primero.wrapping_add(k as u16),
                        modo: modo::HABLAR,
                        fin: k + 1 == q.len(),
                        audio: d,
                    };
                    m.recibir(t, 7, &c, (1.0, 1.0));
                }
            }
            m.mezclar(t, 1.0, &mut b);
            sale.extend(b.iter().step_by(2));
        }
        assert!(!m.activa(), "tiene que terminar callado");
        sale
    }

    /// Tramos de 20 ms casi en silencio entre el primero y el último que suenan.
    fn huecos(x: &[f32]) -> usize {
        let v: Vec<bool> = x.chunks(HZ / 50).map(|c| rms(c) > 0.03).collect();
        let (a, b) = (v.iter().position(|s| *s).unwrap(), v.iter().rposition(|s| *s).unwrap());
        v[a..=b].iter().filter(|s| !**s).count()
    }

    #[test]
    fn con_la_red_perfecta() {
        let x = pasar(&cuadros(25), 65_530, |k| Some(k as u64 * 40), 1_500);
        assert_eq!(huecos(&x), 0);
        // Un segundo de voz, y arranca antes de 150 ms.
        let suena = x.iter().filter(|v| v.abs() > 0.001).count() as f32 / HZ as f32;
        assert!((0.9..1.1).contains(&suena), "{suena}");
        assert!(rms(&x[..HZ * 15 / 100]) > 0.01);
    }

    #[test]
    fn con_la_red_mala() {
        // Hasta 60 ms de demora despareja, uno de cada 12 perdido y dos cruzados.
        let x = pasar(
            &cuadros(50),
            3,
            |k| (k % 12 != 5).then(|| k as u64 * 40 + [0, 60, 20, 50, 0, 30, 10][k % 7] + u64::from(k == 20) * 45),
            3_000,
        );
        assert!(huecos(&x) <= 3, "{}", huecos(&x));
        let suena = x.iter().filter(|v| v.abs() > 0.001).count() as f32 / HZ as f32;
        assert!((1.8..2.3).contains(&suena), "{suena}");
    }

    #[test]
    fn todo_junto_no_queda_atrasado() {
        // La red se tilda 400 ms y después llega todo junto: se recupera salteando.
        let x = pasar(&cuadros(40), 0, |k| Some(if (5..15).contains(&k) { 600 } else { k as u64 * 40 }), 2_600);
        let ultimo = x.iter().rposition(|v| v.abs() > 0.01).unwrap() * 1000 / HZ;
        assert!(ultimo < 39 * 40 + 350, "termina a los {ultimo} ms");
    }

    #[test]
    fn el_volumen_depende_de_la_distancia() {
        let v = |m, dx, dy| volumen(&ALCANCES, m, dx, dy);
        let (i, d) = v(modo::HABLAR, 0, 1);
        assert!((i - d).abs() < 1e-3 && i > 0.95);
        let total = |(i, d): (f32, f32)| i + d;
        assert!(total(v(modo::HABLAR, 0, 3)) > total(v(modo::HABLAR, 0, 6)));
        assert!(total(v(modo::GRITAR, 0, 6)) > total(v(modo::HABLAR, 0, 6)));
        let (i, d) = v(modo::HABLAR, 6, 0);
        assert!(d > i * 1.5 && i > 0.0, "a la derecha se oye más del derecho: {i} {d}");
        let (i, d) = v(modo::GRITAR, -12, 0);
        assert!(i > d && d > 0.0);
    }

    #[test]
    fn varias_voces_no_saturan() {
        let q = cuadros(10);
        let mut m = Mezcla::default();
        let mut b = vec![0f32; HZ / 100 * 2];
        let mut pico = 0f32;
        for t in (0..600u64).step_by(10) {
            if t % 40 == 0 && t < 400 {
                for quien in 0..6 {
                    let k = (t / 40) as usize;
                    m.recibir(t, quien, &Cuadro { sec: k as u16, modo: 2, fin: k == 9, audio: &q[k] }, (1.0, 1.0));
                }
            }
            m.mezclar(t, 1.5, &mut b);
            pico = b.iter().fold(pico, |a, v| a.max(v.abs()));
        }
        assert!(pico > 0.7 && pico <= 1.0, "{pico}");
        assert!(!m.activa());
        m.mezclar(20_000, 1.0, &mut b);
        assert!(m.hablantes.is_empty(), "los callados se olvidan");
    }
}
