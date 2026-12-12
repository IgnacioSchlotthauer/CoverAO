//! Windows-1252 ↔ `String`, como `StrConv(..., vbFromUnicode/vbUnicode)` en un Windows con
//! página de códigos ANSI 1252 (configuración regional española/latinoamericana).

use encoding_rs::WINDOWS_1252;

/// Decodifica bytes Windows-1252 a `String`. Nunca falla (los 256 bytes tienen mapeo; los 5
/// indefinidos de 1252 se mapean a sus códigos C1 como hace Windows).
pub fn decode_cp1252(bytes: &[u8]) -> String {
    let (s, _, _) = WINDOWS_1252.decode(bytes);
    s.into_owned()
}

/// Codifica un `String` a Windows-1252. Caracteres no representables se reemplazan por `?`
/// (como `StrConv` con el carácter por defecto de Windows).
pub fn encode_cp1252(s: &str) -> Vec<u8> {
    s.chars()
        .map(|c| char_to_cp1252_byte(c).unwrap_or(b'?'))
        .collect()
}

/// Byte Windows-1252 → `char`.
pub fn cp1252_byte_to_char(b: u8) -> char {
    let buf = [b];
    let (s, _, _) = WINDOWS_1252.decode(&buf);
    s.chars().next().unwrap_or('?')
}

/// `char` → byte Windows-1252 (si es representable).
pub fn char_to_cp1252_byte(c: char) -> Option<u8> {
    let cp = c as u32;
    if cp < 0x80 || (0xA0..=0xFF).contains(&cp) {
        return Some(cp as u8);
    }
    // Rango 0x80..0x9F: buscar en la tabla.
    (0x80u8..=0x9F).find(|&b| cp1252_byte_to_char(b) == c)
}

/// Decodifica el contenido de un archivo de texto de datos: si tiene BOM UTF-16LE/BE o UTF-8
/// lo respeta (ver MIGRATION_LOG D-004, `obj.dat`), si no lo trata como Windows-1252.
pub fn decode_text_file(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let (s, _, _) = encoding_rs::UTF_16LE.decode(&bytes[2..]);
        return s.into_owned();
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let (s, _, _) = encoding_rs::UTF_16BE.decode(&bytes[2..]);
        return s.into_owned();
    }
    if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(&bytes[3..]).into_owned();
    }
    decode_cp1252(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta_1252() {
        let s = "Contraseña ¡Bienvenido! €ÁÉÍÓÚ";
        let b = encode_cp1252(s);
        assert_eq!(b[8], 0xF1); // ñ
        assert!(b.contains(&0x80)); // €
        assert_eq!(decode_cp1252(&b), s);
        for i in 0..=255u8 {
            let c = cp1252_byte_to_char(i);
            if let Some(back) = char_to_cp1252_byte(c) {
                assert_eq!(back, i);
            }
        }
    }

    #[test]
    fn no_representables() {
        assert_eq!(encode_cp1252("a漢b"), b"a?b");
    }

    #[test]
    fn archivos_con_bom() {
        let mut v = vec![0xFF, 0xFE];
        for c in "[INIT]".encode_utf16() {
            v.extend_from_slice(&c.to_le_bytes());
        }
        assert_eq!(decode_text_file(&v), "[INIT]");
        assert_eq!(decode_text_file(&[0xEF, 0xBB, 0xBF, b'a']), "a");
        assert_eq!(decode_text_file(&[0xE1]), "á");
    }
}
