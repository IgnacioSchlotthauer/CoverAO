//! C-288 (P-257): el volumen y el largo de los efectos de sonido.
//!
//! Los del Argentum original vienen de muchas fuentes: algunos suenan cuatro veces más fuerte que el resto y otros
//! duran seis segundos, y en una pelea se amontonan. Al cargarlos se baja el que se pasa (ninguno se sube) y a los de
//! hechizos de pelea más largos se les apaga la cola. Los archivos no se tocan.

/// Lo más fuerte que puede sonar un efecto: el medio segundo más fuerte, en decibeles.
const TECHO: f32 = -13.0;
/// Los de hechizos que se tiran seguido y duran de más: Castigo Divino, Curar heridas críticas, Tormenta de fuego,
/// Terror, Juicio final, Furia de Uhkrul, Celeridad, Poder divino, Grito de Igôr y Lamento de la Banshee.
const LARGOS: [&str; 10] = ["8", "18", "27", "32", "66", "73", "76", "77", "80", "94"];
/// Segundos que quedan de ésos, y cuánto dura el fundido del final.
const QUEDAN: f32 = 2.8;
const FUNDIDO: f32 = 0.9;

/// Un `.wav` PCM de 8 o 16 bits: dónde están las muestras.
struct Pcm {
    canales: usize,
    hz: usize,
    bytes: usize,
    datos: std::ops::Range<usize>,
    /// Dónde está escrito el largo de los datos.
    largo: usize,
}

fn u32_en(b: &[u8], i: usize) -> Option<usize> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize)
}

fn u16_en(b: &[u8], i: usize) -> Option<usize> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as usize)
}

fn leer(b: &[u8]) -> Option<Pcm> {
    if b.get(0..4)? != b"RIFF" || b.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut i, mut formato) = (12, None);
    loop {
        let tam = u32_en(b, i + 4)?;
        match &b[i..i + 4] {
            b"fmt " => {
                let bytes = u16_en(b, i + 22)? / 8;
                formato = (u16_en(b, i + 8)? == 1).then_some((u16_en(b, i + 10)?, u32_en(b, i + 12)?, bytes));
            }
            b"data" => {
                let (canales, hz, bytes) = formato?;
                if !(1..=2).contains(&bytes) || !(1..=2).contains(&canales) || hz == 0 {
                    return None;
                }
                let hasta = (i + 8 + tam).min(b.len());
                return Some(Pcm { canales, hz, bytes, datos: i + 8..hasta, largo: i + 4 });
            }
            _ => {}
        }
        i += 8 + tam + (tam & 1);
    }
}

fn muestra(b: &[u8], p: &Pcm, k: usize) -> f32 {
    let i = p.datos.start + k * p.bytes;
    if p.bytes == 1 {
        (b[i] as f32 - 128.0) / 128.0
    } else {
        i16::from_le_bytes([b[i], b[i + 1]]) as f32 / 32768.0
    }
}

/// El medio segundo más fuerte, en decibeles.
fn fuerte(b: &[u8], p: &Pcm) -> f32 {
    let n = p.datos.len() / p.bytes;
    let ventana = (p.hz * p.canales / 2).max(1).min(n.max(1));
    let (mut suma, mut mayor) = (0.0f64, 0.0f64);
    for k in 0..n {
        suma += (muestra(b, p, k) as f64).powi(2);
        if k >= ventana {
            suma -= (muestra(b, p, k - ventana) as f64).powi(2);
        }
        mayor = mayor.max(suma);
    }
    10.0 * ((mayor / ventana as f64) as f32 + 1e-9).log10()
}

/// Por cuánto multiplicar el volumen de un efecto para que no pase del techo.
pub fn ganancia(b: &[u8]) -> f32 {
    leer(b).map_or(1.0, |p| 10f32.powf((TECHO - fuerte(b, &p)).min(0.0) / 20.0))
}

/// El sonido como se va a tocar: los de [`LARGOS`], con la cola apagada.
pub fn recortar(nombre: &str, mut b: Vec<u8>) -> Vec<u8> {
    let Some(p) = leer(&b).filter(|_| LARGOS.contains(&nombre)) else { return b };
    let cuadro = p.bytes * p.canales;
    let quedan = (QUEDAN * p.hz as f32) as usize;
    if p.datos.len() / cuadro <= quedan {
        return b;
    }
    let desde = quedan - (FUNDIDO * p.hz as f32) as usize;
    for k in desde * p.canales..quedan * p.canales {
        let v = muestra(&b, &p, k) * (quedan * p.canales - k) as f32 / ((quedan - desde) * p.canales) as f32;
        let i = p.datos.start + k * p.bytes;
        if p.bytes == 1 {
            b[i] = (v * 128.0 + 128.0) as u8;
        } else {
            b[i..i + 2].copy_from_slice(&((v * 32768.0) as i16).to_le_bytes());
        }
    }
    b.truncate(p.datos.start + quedan * cuadro);
    let (datos, todo) = ((quedan * cuadro) as u32, (b.len() - 8) as u32);
    b[p.largo..p.largo + 4].copy_from_slice(&datos.to_le_bytes());
    b[4..8].copy_from_slice(&todo.to_le_bytes());
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(bytes: u16, amplitud: f32, segundos: f32) -> Vec<u8> {
        let hz = 8000u32;
        let mut w = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        w.extend(16u32.to_le_bytes());
        w.extend([1, 0, 1, 0]);
        w.extend(hz.to_le_bytes());
        w.extend((hz * bytes as u32).to_le_bytes());
        w.extend(bytes.to_le_bytes());
        w.extend((bytes * 8).to_le_bytes());
        w.extend(b"data");
        let n = (hz as f32 * segundos) as usize;
        w.extend((n as u32 * bytes as u32).to_le_bytes());
        for k in 0..n {
            let v = if k % 2 == 0 { amplitud } else { -amplitud };
            if bytes == 1 {
                w.push((v * 127.0 + 128.0) as u8);
            } else {
                w.extend(((v * 32767.0) as i16).to_le_bytes());
            }
        }
        w
    }

    #[test]
    fn baja_los_que_se_pasan_y_no_sube_ninguno() {
        for bytes in [1, 2] {
            // -6 dB: se baja 7.
            let g = ganancia(&wav(bytes, 0.5, 1.0));
            assert!((g - 10f32.powf(-7.0 / 20.0)).abs() < 0.01, "{g}");
            assert_eq!(ganancia(&wav(bytes, 0.1, 1.0)), 1.0);
        }
        assert_eq!(ganancia(b"nada"), 1.0);
        assert_eq!(ganancia(&wav(2, 0.5, 1.0)[..30]), 1.0);
    }

    #[test]
    fn apaga_la_cola_de_los_largos() {
        for bytes in [1, 2] {
            let w = wav(bytes, 0.5, 6.0);
            assert_eq!(recortar("2", w.clone()), w);
            let r = recortar("27", w.clone());
            assert!((crate::sonido::duracion_wav(&r).unwrap() - QUEDAN as f64).abs() < 0.01);
            let p = leer(&r).unwrap();
            let ultima = p.datos.len() / p.bytes - 1;
            assert!(muestra(&r, &p, ultima).abs() < 0.02 && muestra(&r, &p, 100).abs() > 0.45);
            assert_eq!(u32_en(&r, 4), Some(r.len() - 8));
        }
        let corto = wav(2, 0.5, 1.0);
        assert_eq!(recortar("27", corto.clone()), corto);
    }
}
