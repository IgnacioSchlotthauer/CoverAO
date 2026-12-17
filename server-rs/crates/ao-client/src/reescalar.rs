//! Reescalado de calidad de las imágenes de la interfaz (clásica mejorada).
//!
//! Las imágenes del cliente viejo están hechas para 800×600. Estiradas por la placa de video con
//! filtro lineal se ven borrosas; reescaladas una vez con Lanczos al tamaño exacto en píxeles en
//! que se dibujan (y dibujadas 1:1) quedan nítidas a cualquier tamaño de ventana.

use image::{imageops, ImageBuffer, Rgba};

/// D-418: reescalados hechos desde que arrancó el cliente (prueba de rendimiento, `bench.rs`).
pub static REESCALADOS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Reescala una imagen RGBA8 con Lanczos (3 lóbulos). `None` si los tamaños no cierran.
pub fn reescalar(
    px: &[u8],
    ancho: u32,
    alto: u32,
    nuevo_ancho: u32,
    nuevo_alto: u32,
) -> Option<Vec<u8>> {
    REESCALADOS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let img: ImageBuffer<Rgba<u8>, &[u8]> = ImageBuffer::from_raw(ancho, alto, px)?;
    if nuevo_ancho == ancho && nuevo_alto == alto {
        return Some(px.to_vec());
    }
    let r = imageops::resize(
        &img,
        nuevo_ancho,
        nuevo_alto,
        imageops::FilterType::Lanczos3,
    );
    Some(r.into_raw())
}

/// Desenfoque gaussiano (para el fondo de las ventanas).
pub fn desenfocar(px: &[u8], ancho: u32, alto: u32, sigma: f32) -> Option<Vec<u8>> {
    let img: ImageBuffer<Rgba<u8>, Vec<u8>> = ImageBuffer::from_raw(ancho, alto, px.to_vec())?;
    Some(imageops::blur(&img, sigma).into_raw())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tamanos() {
        let px: Vec<u8> = (0..4 * 4 * 4).map(|i| (i * 7 % 256) as u8).collect();
        let r = reescalar(&px, 4, 4, 9, 7).unwrap();
        assert_eq!(r.len(), 9 * 7 * 4);
        assert_eq!(reescalar(&px, 4, 4, 4, 4).unwrap(), px);
        assert!(reescalar(&px, 5, 4, 8, 8).is_none());
        assert_eq!(desenfocar(&px, 4, 4, 1.0).unwrap().len(), px.len());
    }

    /// Un color parejo sigue parejo (Lanczos no inventa bordes donde no hay).
    #[test]
    fn color_parejo() {
        let px: Vec<u8> = [200u8, 100, 50, 255].repeat(10 * 10);
        let r = reescalar(&px, 10, 10, 23, 17).unwrap();
        for p in r.chunks_exact(4) {
            assert!(
                (p[0] as i32 - 200).abs() <= 1 && (p[1] as i32 - 100).abs() <= 1,
                "{p:?}"
            );
        }
    }
}
