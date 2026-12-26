//! Imágenes del cliente: `Graficos/*.bmp` (24 bits, el negro puro es transparente, como el
//! `D3DX.CreateTextureFromFileEx(..., ColorKey = &HFF000000)` del motor VB6) e `Interfaces/*.jpg`.

/// Imagen RGBA8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rgba {
    pub ancho: u32,
    pub alto: u32,
    pub px: Vec<u8>,
}

/// Decodifica cualquier formato soportado (BMP, JPEG, PNG) a RGBA.
pub fn decodificar(bytes: &[u8]) -> Result<Rgba, String> {
    let img = image::load_from_memory(bytes).map_err(|e| e.to_string())?;
    let rgba = img.to_rgba8();
    Ok(Rgba {
        ancho: rgba.width(),
        alto: rgba.height(),
        px: rgba.into_raw(),
    })
}

/// Como [`decodificar`], pero el negro puro (0,0,0) queda transparente.
pub fn decodificar_con_negro_transparente(bytes: &[u8]) -> Result<Rgba, String> {
    let mut r = decodificar(bytes)?;
    negro_a_transparente(&mut r.px);
    Ok(r)
}

/// Codifica en PNG (RGBA).
pub fn a_png(img: &Rgba) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::png::PngEncoder::new(&mut out)
        .write_image(&img.px, img.ancho, img.alto, image::ColorType::Rgba8)
        .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

/// Pone alfa 0 en los píxeles negros puros.
pub fn negro_a_transparente(px: &mut [u8]) {
    for p in px.chunks_exact_mut(4) {
        if p[0] == 0 && p[1] == 0 && p[2] == 0 {
            p[3] = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn negro_transparente() {
        let mut px = vec![0, 0, 0, 255, 1, 0, 0, 255];
        negro_a_transparente(&mut px);
        assert_eq!(px, vec![0, 0, 0, 0, 1, 0, 0, 255]);
    }

    #[test]
    fn bmp_real() {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cliente/Graficos/1.bmp");
        let Ok(b) = std::fs::read(&p) else {
            eprintln!("se omite: no está {}", p.display());
            return;
        };
        let r = decodificar_con_negro_transparente(&b).unwrap();
        assert_eq!((r.ancho, r.alto), (128, 128));
        assert_eq!(r.px.len(), 128 * 128 * 4);
    }
}
