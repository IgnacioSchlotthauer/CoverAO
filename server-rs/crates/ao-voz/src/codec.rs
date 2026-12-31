//! Opus: voz mono a 48 kHz en cuadros de 40 ms. Todo el `unsafe` del códec queda acá.

use unsafe_libopus as unsafe_opus;

/// Frecuencia con la que se trabaja adentro.
pub const HZ: usize = 48_000;
/// Muestras de un cuadro (40 ms).
pub const CUADRO: usize = HZ / 25;
/// Lo más grande que puede salir de [`Codificador::codificar`].
pub const MAX_CUADRO_BYTES: usize = 400;
/// Bits por segundo: el rango recomendado para voz es de 16 a 20 kbps (RFC 7587).
const BITS: i32 = 20_000;

pub struct Codificador(*mut unsafe_opus::OpusEncoder);

// SAFETY: el puntero es de uso exclusivo de esta estructura (no se comparte ni se clona) y libopus
// no guarda nada atado al hilo que lo creó.
unsafe impl Send for Codificador {}

impl Codificador {
    pub fn nuevo() -> Option<Self> {
        let mut err = 0;
        // SAFETY: parámetros válidos (48 kHz, mono, VOIP); si falla devuelve nulo.
        unsafe {
            let st = unsafe_opus::opus_encoder_create(HZ as i32, 1, unsafe_opus::OPUS_APPLICATION_VOIP, &mut err);
            if st.is_null() || err != unsafe_opus::OPUS_OK {
                return None;
            }
            unsafe_opus::opus_encoder_ctl!(st, unsafe_opus::OPUS_SET_BITRATE_REQUEST, BITS);
            unsafe_opus::opus_encoder_ctl!(st, unsafe_opus::OPUS_SET_SIGNAL_REQUEST, unsafe_opus::OPUS_SIGNAL_VOICE);
            unsafe_opus::opus_encoder_ctl!(st, unsafe_opus::OPUS_SET_COMPLEXITY_REQUEST, 5);
            // Cada cuadro lleva una copia chica del anterior, por si ese se pierde.
            unsafe_opus::opus_encoder_ctl!(st, unsafe_opus::OPUS_SET_INBAND_FEC_REQUEST, 1);
            unsafe_opus::opus_encoder_ctl!(st, unsafe_opus::OPUS_SET_PACKET_LOSS_PERC_REQUEST, 5);
            Some(Self(st))
        }
    }

    /// Codifica un cuadro de [`CUADRO`] muestras.
    pub fn codificar(&mut self, pcm: &[f32; CUADRO]) -> Option<Vec<u8>> {
        let mut out = vec![0u8; MAX_CUADRO_BYTES];
        // SAFETY: `pcm` tiene las CUADRO muestras que se declaran y `out`, los bytes que se declaran.
        let n = unsafe {
            unsafe_opus::opus_encode_float(self.0, pcm.as_ptr(), CUADRO as i32, out.as_mut_ptr(), out.len() as i32)
        };
        (n > 0).then(|| {
            out.truncate(n as usize);
            out
        })
    }
}

impl Drop for Codificador {
    fn drop(&mut self) {
        // SAFETY: lo creó `nuevo` y no se vuelve a usar.
        unsafe { unsafe_opus::opus_encoder_destroy(self.0) }
    }
}

pub struct Decodificador(*mut unsafe_opus::OpusDecoder);

// SAFETY: igual que `Codificador`.
unsafe impl Send for Decodificador {}

impl Decodificador {
    pub fn nuevo() -> Option<Self> {
        let mut err = 0;
        // SAFETY: parámetros válidos; si falla devuelve nulo.
        let st = unsafe { unsafe_opus::opus_decoder_create(HZ as i32, 1, &mut err) };
        (!st.is_null() && err == unsafe_opus::OPUS_OK).then_some(Self(st))
    }

    /// Decodifica un cuadro. `None`: se perdió, y Opus inventa algo parecido a lo anterior.
    /// `rescate`: `datos` es el cuadro **siguiente** al perdido y se usa la copia que trae.
    /// Si los datos están rotos o no son un cuadro de 40 ms, devuelve silencio.
    pub fn decodificar(&mut self, datos: Option<&[u8]>, rescate: bool) -> [f32; CUADRO] {
        let mut pcm = [0f32; CUADRO];
        let (p, n) = match datos {
            Some(d) if !d.is_empty() && d.len() <= MAX_CUADRO_BYTES => (d.as_ptr(), d.len() as i32),
            Some(_) => return pcm,
            None => (std::ptr::null(), 0),
        };
        // SAFETY: `p` apunta a `n` bytes (o es nulo con 0) y `pcm` tiene CUADRO muestras.
        let r = unsafe {
            unsafe_opus::opus_decode_float(self.0, p, n, pcm.as_mut_ptr(), CUADRO as i32, rescate as i32)
        };
        if r != CUADRO as i32 {
            return [0f32; CUADRO];
        }
        for v in &mut pcm {
            *v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        }
        pcm
    }
}

impl Drop for Decodificador {
    fn drop(&mut self) {
        // SAFETY: lo creó `nuevo` y no se vuelve a usar.
        unsafe { unsafe_opus::opus_decoder_destroy(self.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tono con armónicos, parecido a una vocal.
    fn vocal(n: usize) -> Vec<f32> {
        (0..n)
            .map(|i| {
                let t = i as f32 / HZ as f32 * std::f32::consts::TAU;
                0.25 * (t * 150.0).sin() + 0.12 * (t * 450.0).sin() + 0.06 * (t * 1200.0).sin()
            })
            .collect()
    }

    fn rms(x: &[f32]) -> f32 {
        (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt()
    }

    #[test]
    fn ida_y_vuelta() {
        let x = vocal(CUADRO * 25);
        let (mut c, mut d) = (Codificador::nuevo().unwrap(), Decodificador::nuevo().unwrap());
        let (mut bytes, mut sale) = (0, Vec::new());
        for q in x.chunks_exact(CUADRO) {
            let b = c.codificar(q.try_into().unwrap()).unwrap();
            bytes += b.len();
            sale.extend(d.decodificar(Some(&b), false));
        }
        // Un segundo a ~20 kbps son ~2.500 bytes.
        assert!((1_000..4_000).contains(&bytes), "{bytes}");
        let (a, b) = (rms(&x), rms(&sale[CUADRO * 5..]));
        assert!((b / a - 1.0).abs() < 0.25, "{a} {b}");
    }

    #[test]
    fn un_cuadro_perdido_se_disimula() {
        let x = vocal(CUADRO * 12);
        let (mut c, mut d) = (Codificador::nuevo().unwrap(), Decodificador::nuevo().unwrap());
        let q: Vec<Vec<u8>> = x.chunks_exact(CUADRO).map(|q| c.codificar(q.try_into().unwrap()).unwrap()).collect();
        for b in &q[..8] {
            d.decodificar(Some(b), false);
        }
        let inventado = d.decodificar(None, false);
        assert!(rms(&inventado) > rms(&x) * 0.3);
        let normal = d.decodificar(Some(&q[9]), false);
        assert!(rms(&normal) > rms(&x) * 0.5);
    }

    #[test]
    fn datos_rotos_no_rompen_nada() {
        let mut d = Decodificador::nuevo().unwrap();
        assert!(d.decodificar(Some(&[]), false).iter().all(|v| *v == 0.0));
        assert!(d.decodificar(Some(&[0; MAX_CUADRO_BYTES + 1]), false).iter().all(|v| *v == 0.0));
        // Basura al azar (LCG): ni pánico, ni muestras fuera de rango.
        let mut s = 12345u32;
        for i in 0..3_000 {
            let b: Vec<u8> = (0..1 + i % 120)
                .map(|_| {
                    s = s.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                    (s >> 16) as u8
                })
                .collect();
            let p = d.decodificar(Some(&b), i % 7 == 0);
            assert!(p.iter().all(|v| (-1.0..=1.0).contains(v)));
        }
    }
}
