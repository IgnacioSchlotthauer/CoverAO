//! Funciones de strings de VB6 (1-indexadas) y conversiones texto ↔ número.
//!
//! Los strings del juego vienen de Windows-1252, por lo que todos sus caracteres están en el
//! BMP y "un carácter" de VB6 (unidad UTF-16) equivale a un `char` de Rust.

use crate::error::{VbError, VbResult};

fn chars(s: &str) -> Vec<char> {
    s.chars().collect()
}

/// `Len(s)`.
pub fn len(s: &str) -> usize {
    s.chars().count()
}

/// `Mid$(s, start, length)` (start 1-based). `start < 1` ⇒ error 5, como VB6.
pub fn mid(s: &str, start: i64, length: Option<i64>) -> VbResult<String> {
    if start < 1 {
        return Err(VbError::InvalidProcedureCall);
    }
    if let Some(l) = length {
        if l < 0 {
            return Err(VbError::InvalidProcedureCall);
        }
    }
    let c = chars(s);
    let from = (start - 1) as usize;
    if from >= c.len() {
        return Ok(String::new());
    }
    let to = match length {
        Some(l) => (from + l as usize).min(c.len()),
        None => c.len(),
    };
    Ok(c[from..to].iter().collect())
}

/// `Left$(s, n)`. `n < 0` ⇒ error 5.
pub fn left(s: &str, n: i64) -> VbResult<String> {
    if n < 0 {
        return Err(VbError::InvalidProcedureCall);
    }
    Ok(s.chars().take(n as usize).collect())
}

/// `Right$(s, n)`. `n < 0` ⇒ error 5.
pub fn right(s: &str, n: i64) -> VbResult<String> {
    if n < 0 {
        return Err(VbError::InvalidProcedureCall);
    }
    let c = chars(s);
    let n = (n as usize).min(c.len());
    Ok(c[c.len() - n..].iter().collect())
}

/// `InStr(start, haystack, needle)` con comparación binaria. Devuelve la posición 1-based o 0.
/// `start < 1` ⇒ error 5. Needle vacío ⇒ `start` (si `start <= Len + 1`... VB6 devuelve
/// `start` si `start <= Len(haystack)`, si no 0).
pub fn instr(start: i64, haystack: &str, needle: &str) -> VbResult<i64> {
    if start < 1 {
        return Err(VbError::InvalidProcedureCall);
    }
    let h = chars(haystack);
    let n = chars(needle);
    let st = (start - 1) as usize;
    if n.is_empty() {
        return Ok(if st <= h.len() { start } else { 0 });
    }
    if st >= h.len() || n.len() > h.len() {
        return Ok(0);
    }
    for i in st..=(h.len() - n.len()) {
        if h[i..i + n.len()] == n[..] {
            return Ok(i as i64 + 1);
        }
    }
    Ok(0)
}

/// `InStr(haystack, needle)` (desde la posición 1).
pub fn instr1(haystack: &str, needle: &str) -> i64 {
    instr(1, haystack, needle).unwrap_or(0)
}

fn upper_char(c: char) -> char {
    if c == 'ß' {
        return c;
    }
    let mut it = c.to_uppercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

fn lower_char(c: char) -> char {
    let mut it = c.to_lowercase();
    match (it.next(), it.next()) {
        (Some(u), None) => u,
        _ => c,
    }
}

/// `UCase$(s)` (afecta también letras acentuadas de Windows-1252, p.ej. `ñ` → `Ñ`).
pub fn ucase(s: &str) -> String {
    s.chars().map(upper_char).collect()
}

/// `LCase$(s)`.
pub fn lcase(s: &str) -> String {
    s.chars().map(lower_char).collect()
}

/// `Trim$(s)`: quita sólo espacios (no tabs) de ambos extremos.
pub fn trim(s: &str) -> String {
    s.trim_matches(' ').to_string()
}

/// `LTrim$(s)`.
pub fn ltrim(s: &str) -> String {
    s.trim_start_matches(' ').to_string()
}

/// `RTrim$(s)`.
pub fn rtrim(s: &str) -> String {
    s.trim_end_matches(' ').to_string()
}

/// `Space$(n)`.
pub fn space(n: usize) -> String {
    " ".repeat(n)
}

/// `ReadField(Pos, Text, SepASCII)` de General.bas:501, tal cual.
pub fn read_field(pos: i32, text: &str, sep: u8) -> String {
    let delim = (sep as char).to_string();
    let mut last_pos: i64 = 0;
    let mut current_pos: i64 = 0;
    for _ in 1..=pos {
        last_pos = current_pos;
        current_pos = instr(last_pos + 1, text, &delim).unwrap_or(0);
    }
    let l = len(text) as i64;
    if current_pos == 0 {
        mid(text, last_pos + 1, Some((l - last_pos).max(0))).unwrap_or_default()
    } else {
        mid(text, last_pos + 1, Some(current_pos - last_pos - 1)).unwrap_or_default()
    }
}

fn is_blank(c: char) -> bool {
    c == ' ' || c == '\t' || c == '\n' || c == '\r'
}

/// `Val(s)`: interpreta el prefijo numérico de `s`, ignorando espacios, tabs y saltos de
/// línea en cualquier posición. Acepta signo, decimales con `.`, exponente `E`/`D` y los
/// prefijos `&H` (hex) y `&O` (octal). Nunca falla: si no hay número devuelve 0.
pub fn val(s: &str) -> f64 {
    let c: Vec<char> = s.chars().filter(|&c| !is_blank(c)).collect();
    if c.len() >= 2 && c[0] == '&' {
        let (radix, start) = match c[1].to_ascii_uppercase() {
            'H' => (16, 2),
            'O' => (8, 2),
            d if d.is_digit(8) => (8, 1),
            _ => return 0.0,
        };
        let digits: String = c[start..]
            .iter()
            .take_while(|ch| ch.is_digit(radix))
            .collect();
        if digits.is_empty() {
            return 0.0;
        }
        let v = u64::from_str_radix(&digits, radix).unwrap_or(u64::MAX);
        // VB6: hasta 16 bits se interpreta como Integer, si no como Long (con signo).
        return if v <= 0xFFFF && digits.len() <= if radix == 16 { 4 } else { 6 } {
            v as u16 as i16 as f64
        } else {
            (v as u32) as i32 as f64
        };
    }
    let mut out = String::new();
    let mut i = 0;
    if i < c.len() && (c[i] == '-' || c[i] == '+') {
        out.push(c[i]);
        i += 1;
    }
    let mut seen_digit = false;
    while i < c.len() && c[i].is_ascii_digit() {
        out.push(c[i]);
        i += 1;
        seen_digit = true;
    }
    if i < c.len() && c[i] == '.' {
        out.push('.');
        i += 1;
        while i < c.len() && c[i].is_ascii_digit() {
            out.push(c[i]);
            i += 1;
            seen_digit = true;
        }
    }
    if !seen_digit {
        return 0.0;
    }
    if i < c.len() && matches!(c[i], 'e' | 'E' | 'd' | 'D') {
        let mut exp = String::from("e");
        let mut j = i + 1;
        if j < c.len() && (c[j] == '-' || c[j] == '+') {
            exp.push(c[j]);
            j += 1;
        }
        let mut any = false;
        while j < c.len() && c[j].is_ascii_digit() {
            exp.push(c[j]);
            j += 1;
            any = true;
        }
        if any {
            out.push_str(&exp);
        }
    }
    out.parse::<f64>().unwrap_or(0.0)
}

/// Conversión implícita/explícita de String a número de VB6 (`CInt("..")`, `CLng("..")`,
/// asignación de String a variable numérica). A diferencia de `Val`, falla con error 13 si el
/// texto no es un número completo (p.ej. `""` o `"12abc"`). Acepta espacios alrededor, signo,
/// `&H`/`&O`, decimales y exponente.
///
/// ⚠ Locale: el servidor corría en Windows con configuración regional española (separador
/// decimal `,`). Los datos reales sólo tienen enteros; se acepta `,` como separador decimal y
/// `.` también (decisión documentada en MIGRATION_LOG D-008).
pub fn str_to_num(s: &str) -> VbResult<f64> {
    let t = s.trim_matches([' ', '\t']);
    if t.is_empty() {
        return Err(VbError::TypeMismatch);
    }
    if t.starts_with('&') {
        let v = val(t);
        return Ok(v);
    }
    let norm = t.replace(',', ".");
    let b = norm.as_bytes();
    let mut i = 0;
    if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
        i += 1;
    }
    let mut digits = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        i += 1;
        digits += 1;
    }
    if i < b.len() && b[i] == b'.' {
        i += 1;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return Err(VbError::TypeMismatch);
    }
    if i < b.len() && matches!(b[i], b'e' | b'E' | b'd' | b'D') {
        i += 1;
        if i < b.len() && (b[i] == b'+' || b[i] == b'-') {
            i += 1;
        }
        let s0 = i;
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        if s0 == i {
            return Err(VbError::TypeMismatch);
        }
    }
    if i != b.len() {
        return Err(VbError::TypeMismatch);
    }
    norm.replace(['d', 'D'], "e")
        .parse::<f64>()
        .map_err(|_| VbError::TypeMismatch)
}

/// `CInt(string)`.
pub fn cint_str(s: &str) -> VbResult<i16> {
    crate::num::cint(str_to_num(s)?)
}

/// `CLng(string)`.
pub fn clng_str(s: &str) -> VbResult<i32> {
    crate::num::clng(str_to_num(s)?)
}

/// `CByte(string)`.
pub fn cbyte_str(s: &str) -> VbResult<u8> {
    crate::num::cbyte(str_to_num(s)?)
}

/// `CDbl(string)`.
pub fn cdbl_str(s: &str) -> VbResult<f64> {
    str_to_num(s)
}

/// `IsNumeric(s)`.
pub fn is_numeric(s: &str) -> bool {
    str_to_num(s).is_ok()
}

static DECIMAL_SEP: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(',' as u32);

/// Separador decimal de la configuración regional que usan `CStr`/`Format` (D-008).
/// Por defecto `,` (Windows en español, donde corría el servidor original).
pub fn set_decimal_separator(c: char) {
    DECIMAL_SEP.store(c as u32, std::sync::atomic::Ordering::Relaxed);
}

/// Separador decimal actual (ver [`set_decimal_separator`]).
pub fn decimal_separator() -> char {
    char::from_u32(DECIMAL_SEP.load(std::sync::atomic::Ordering::Relaxed)).unwrap_or(',')
}

/// `CStr(n)` para un `Double`/`Single`: hasta 15 dígitos significativos, sin ceros finales,
/// notación científica (`1E+16`) fuera de rango, como VB6. Usa el separador decimal regional.
pub fn cstr_f64(x: f64) -> String {
    format_vb_float(x, 15, decimal_separator())
}

/// `CStr(n)` para un `Single` (7 dígitos significativos).
pub fn cstr_f32(x: f32) -> String {
    format_vb_float(x as f64, 7, decimal_separator())
}

fn format_vb_float(x: f64, sig: usize, dec: char) -> String {
    if x == 0.0 {
        return "0".into();
    }
    if !x.is_finite() {
        return if x.is_nan() {
            "NaN".into()
        } else {
            "Inf".into()
        };
    }
    // Redondeo a `sig` dígitos significativos.
    let s = format!("{:.*e}", sig - 1, x);
    let (mant, exp) = s.split_once('e').unwrap_or((&s, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let neg = mant.starts_with('-');
    let digits: String = mant.chars().filter(|c| c.is_ascii_digit()).collect();
    let digits = digits.trim_end_matches('0');
    let digits = if digits.is_empty() { "0" } else { digits };
    let mut out = String::new();
    if neg {
        out.push('-');
    }
    if exp >= sig as i32 || exp < -(sig as i32) {
        // Científica: d.dddE+xx
        out.push_str(&digits[..1]);
        if digits.len() > 1 {
            out.push(dec);
            out.push_str(&digits[1..]);
        }
        out.push('E');
        out.push(if exp < 0 { '-' } else { '+' });
        out.push_str(&format!("{:02}", exp.abs()));
    } else if exp >= 0 {
        let e = exp as usize;
        if digits.len() <= e + 1 {
            out.push_str(digits);
            out.push_str(&"0".repeat(e + 1 - digits.len()));
        } else {
            out.push_str(&digits[..e + 1]);
            out.push(dec);
            out.push_str(&digits[e + 1..]);
        }
    } else {
        out.push('0');
        out.push(dec);
        out.push_str(&"0".repeat((-exp - 1) as usize));
        out.push_str(digits);
    }
    out
}

/// `Str$(n)` para enteros: agrega un espacio delante de los no negativos.
pub fn str_int(n: i64) -> String {
    if n >= 0 {
        format!(" {n}")
    } else {
        n.to_string()
    }
}

/// `Str$(x)` para `Double` (siempre con `.`, no depende de la configuración regional).
pub fn str_f64(x: f64) -> String {
    let s = format_vb_float(x, 15, '.');
    if x >= 0.0 {
        format!(" {s}")
    } else {
        s
    }
}

/// `Chr$(n)` para códigos 0..255 (Windows-1252).
pub fn chr(code: u8) -> char {
    crate::encoding::cp1252_byte_to_char(code)
}

/// `Asc(s)` (Windows-1252). String vacío ⇒ error 5.
pub fn asc(s: &str) -> VbResult<u8> {
    let c = s.chars().next().ok_or(VbError::InvalidProcedureCall)?;
    Ok(crate::encoding::char_to_cp1252_byte(c).unwrap_or(b'?'))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mid_left_right() {
        assert_eq!(mid("Argentum", 1, Some(3)).unwrap(), "Arg");
        assert_eq!(mid("Argentum", 4, None).unwrap(), "entum");
        assert_eq!(mid("Argentum", 20, Some(3)).unwrap(), "");
        assert_eq!(mid("Argentum", 7, Some(10)).unwrap(), "um");
        assert_eq!(mid("x", 0, None), Err(VbError::InvalidProcedureCall));
        assert_eq!(left("Hola", 2).unwrap(), "Ho");
        assert_eq!(left("Hola", 10).unwrap(), "Hola");
        assert_eq!(right("Hola", 3).unwrap(), "ola");
        assert_eq!(right("Hola", 9).unwrap(), "Hola");
    }

    #[test]
    fn instr_vb6() {
        assert_eq!(instr(1, "1-58-45", "-").unwrap(), 2);
        assert_eq!(instr(3, "1-58-45", "-").unwrap(), 5);
        assert_eq!(instr(6, "1-58-45", "-").unwrap(), 0);
        assert_eq!(instr(1, "abc", "").unwrap(), 1);
        assert_eq!(instr(9, "abc", "x").unwrap(), 0);
        assert_eq!(instr1("ñandú", "dú"), 4);
    }

    #[test]
    fn mayusculas_latin1() {
        assert_eq!(ucase("ñandú"), "ÑANDÚ");
        assert_eq!(ucase("straße"), "STRAßE");
        assert_eq!(lcase("ÁRBOL"), "árbol");
    }

    #[test]
    fn trims() {
        assert_eq!(trim("  a b \t"), "a b \t");
        assert_eq!(ltrim("  x "), "x ");
        assert_eq!(rtrim("  x "), "  x");
    }

    #[test]
    fn read_field_general_bas() {
        assert_eq!(read_field(1, "1-58-45", b'-'), "1");
        assert_eq!(read_field(2, "1-58-45", b'-'), "58");
        assert_eq!(read_field(3, "1-58-45", b'-'), "45");
        // ⚠ RAREZA (R-009): pedir un campo de más "da la vuelta" porque InStr vuelve a 0.
        assert_eq!(read_field(4, "1-58-45", b'-'), "1");
        assert_eq!(read_field(5, "1-58-45", b'-'), "58");
        assert_eq!(read_field(1, "", b'-'), "");
        assert_eq!(read_field(2, "408-50", b'-'), "50");
        assert_eq!(read_field(3, "408-50", b'-'), "408");
        assert_eq!(read_field(2, "sinseparador", b'-'), "sinseparador");
    }

    #[test]
    fn val_vb6() {
        assert_eq!(val("180 'Cantidad de minutos"), 180.0);
        assert_eq!(val(" 1600"), 1600.0);
        assert_eq!(val("  1615 198th Street N.E."), 1615198.0);
        assert_eq!(val(""), 0.0);
        assert_eq!(val("abc"), 0.0);
        assert_eq!(val("+2"), 2.0);
        assert_eq!(val("-3.5x"), -3.5);
        assert_eq!(val("1.5E2"), 150.0);
        assert_eq!(val("2e"), 2.0);
        assert_eq!(val("&HFF"), 255.0);
        assert_eq!(val("&HFFFF"), -1.0);
        assert_eq!(val("&H10000"), 65536.0);
        assert_eq!(val("&O17"), 15.0);
        assert_eq!(val(".5"), 0.5);
    }

    #[test]
    fn conversion_estricta() {
        assert_eq!(cint_str("12").unwrap(), 12);
        assert_eq!(cint_str(" -7 ").unwrap(), -7);
        assert_eq!(cint_str(""), Err(VbError::TypeMismatch));
        assert_eq!(cint_str("12a"), Err(VbError::TypeMismatch));
        assert_eq!(cint_str("2,5").unwrap(), 2);
        assert_eq!(cint_str("40000"), Err(VbError::Overflow));
        assert_eq!(cbyte_str("0").unwrap(), 0);
        assert_eq!(clng_str("6136800").unwrap(), 6136800);
        assert!(is_numeric("3"));
        assert!(!is_numeric(""));
    }

    #[test]
    fn cstr_numeros() {
        assert_eq!(cstr_f64(0.0), "0");
        assert_eq!(cstr_f64(1234.0), "1234");
        // Separador regional por defecto: ',' (D-008).
        assert_eq!(cstr_f64(-0.5), "-0,5");
        assert_eq!(cstr_f64(0.1 + 0.2), "0,3");
        assert_eq!(cstr_f64(1e15), "1E+15");
        assert_eq!(cstr_f64(1.5e15), "1,5E+15");
        assert_eq!(cstr_f64(123456789012345.0), "123456789012345");
        assert_eq!(cstr_f64(0.000123), "0,000123");
        assert_eq!(cstr_f32(0.705_547_5), "0,7055475");
        assert_eq!(str_f64(0.5), " 0.5");
        assert_eq!(format_vb_float(-0.5, 15, '.'), "-0.5");
        assert_eq!(str_int(5), " 5");
        assert_eq!(str_int(-5), "-5");
    }
}
