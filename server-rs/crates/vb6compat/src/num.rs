//! Aritmética y conversiones numéricas con semántica VB6.
//!
//! Reglas relevantes de VB6 que se replican:
//! - `CInt`/`CLng`/`CByte` y la asignación implícita de un número con decimales a una variable
//!   entera usan **redondeo bancario** (mitades al par) y fallan con error 6 si no entra.
//! - `Int(x)` = piso, `Fix(x)` = truncar hacia cero.
//! - `a \ b`: ambos operandos se redondean (bancario) a entero ANTES de dividir; luego se trunca.
//! - `a Mod b`: idem, el resultado tiene el signo del dividendo.
//! - `Integer op Integer` da `Integer` (y desborda a 32767); `Byte op Byte` da `Byte`.
//!   Para eso están los métodos `vb_add`/`vb_sub`/`vb_mul` del trait [`VbInt`].
//! - `/` siempre da `Double`.

use crate::error::{VbError, VbResult};

/// Redondeo bancario (mitades al par), como `CInt`/`CLng`/`Round` de VB6.
pub fn round_bankers(x: f64) -> f64 {
    x.round_ties_even()
}

fn to_range(x: f64, min: f64, max: f64) -> VbResult<f64> {
    if x.is_nan() {
        return Err(VbError::Overflow);
    }
    let r = round_bankers(x);
    if r < min || r > max {
        Err(VbError::Overflow)
    } else {
        Ok(r)
    }
}

/// `CInt(x)`: redondeo bancario a `Integer`; error 6 fuera de [-32768, 32767].
pub fn cint(x: f64) -> VbResult<i16> {
    Ok(to_range(x, i16::MIN as f64, i16::MAX as f64)? as i16)
}

/// `CLng(x)`: redondeo bancario a `Long`; error 6 fuera de rango.
pub fn clng(x: f64) -> VbResult<i32> {
    Ok(to_range(x, i32::MIN as f64, i32::MAX as f64)? as i32)
}

/// `CByte(x)`: redondeo bancario a `Byte`; error 6 fuera de [0, 255].
pub fn cbyte(x: f64) -> VbResult<u8> {
    Ok(to_range(x, 0.0, 255.0)? as u8)
}

/// `CSng(x)`: conversión a `Single` (error 6 si es infinito tras convertir).
pub fn csng(x: f64) -> VbResult<f32> {
    let f = x as f32;
    if f.is_infinite() && !x.is_infinite() {
        Err(VbError::Overflow)
    } else {
        Ok(f)
    }
}

/// `Int(x)`: el mayor entero ≤ x.
pub fn int(x: f64) -> f64 {
    x.floor()
}

/// `Fix(x)`: trunca hacia cero.
pub fn fix(x: f64) -> f64 {
    x.trunc()
}

/// `Round(x, digitos)` de VB6 (redondeo bancario en la posición decimal pedida).
pub fn round(x: f64, digits: i32) -> f64 {
    if digits <= 0 {
        return round_bankers(x);
    }
    let m = 10f64.powi(digits);
    round_bankers(x * m) / m
}

/// Operador `\` con resultado `Long`: redondea ambos operandos y trunca el cociente.
pub fn idiv(a: f64, b: f64) -> VbResult<i32> {
    let a = clng(a)?;
    let b = clng(b)?;
    if b == 0 {
        return Err(VbError::DivisionByZero);
    }
    a.checked_div(b).ok_or(VbError::Overflow)
}

/// Operador `\` entre dos `Integer` (resultado `Integer`).
pub fn idiv_i16(a: i16, b: i16) -> VbResult<i16> {
    if b == 0 {
        return Err(VbError::DivisionByZero);
    }
    a.checked_div(b).ok_or(VbError::Overflow)
}

/// Operador `Mod` con resultado `Long`: redondea ambos operandos; signo del dividendo.
pub fn vb_mod(a: f64, b: f64) -> VbResult<i32> {
    let a = clng(a)?;
    let b = clng(b)?;
    if b == 0 {
        return Err(VbError::DivisionByZero);
    }
    Ok(a.wrapping_rem(b))
}

/// Valor numérico de un `Boolean` de VB6: `True` = -1, `False` = 0.
pub fn bool_to_vb(b: bool) -> i16 {
    if b {
        -1
    } else {
        0
    }
}

/// Conversión de número a `Boolean` (cualquier valor distinto de 0 es `True`).
pub fn vb_to_bool(x: f64) -> bool {
    x != 0.0
}

/// Enteros de VB6 con aritmética que falla con error 6 al desbordar, como el VB6 compilado
/// con los chequeos de overflow activos (ver INVENTARIO.md).
pub trait VbInt: Sized + Copy {
    /// Suma con chequeo de desborde.
    fn vb_add(self, o: Self) -> VbResult<Self>;
    /// Resta con chequeo de desborde.
    fn vb_sub(self, o: Self) -> VbResult<Self>;
    /// Producto con chequeo de desborde.
    fn vb_mul(self, o: Self) -> VbResult<Self>;
    /// Asignación desde un `Double` (redondeo bancario + chequeo de rango).
    fn from_f64(x: f64) -> VbResult<Self>;
}

macro_rules! impl_vbint {
    ($t:ty, $conv:ident) => {
        impl VbInt for $t {
            fn vb_add(self, o: Self) -> VbResult<Self> {
                self.checked_add(o).ok_or(VbError::Overflow)
            }
            fn vb_sub(self, o: Self) -> VbResult<Self> {
                self.checked_sub(o).ok_or(VbError::Overflow)
            }
            fn vb_mul(self, o: Self) -> VbResult<Self> {
                self.checked_mul(o).ok_or(VbError::Overflow)
            }
            fn from_f64(x: f64) -> VbResult<Self> {
                $conv(x)
            }
        }
    };
}
impl_vbint!(i16, cint);
impl_vbint!(i32, clng);
impl_vbint!(u8, cbyte);

/// Asigna un `Long` a una variable `Integer` (error 6 si no entra).
pub fn long_to_int(x: i32) -> VbResult<i16> {
    i16::try_from(x).map_err(|_| VbError::Overflow)
}

/// Asigna un `Long` a una variable `Byte` (error 6 si no entra).
pub fn long_to_byte(x: i32) -> VbResult<u8> {
    u8::try_from(x).map_err(|_| VbError::Overflow)
}

/// `Abs` para `Long` (error 6 con `Abs(-2147483648)`).
pub fn abs_long(x: i32) -> VbResult<i32> {
    x.checked_abs().ok_or(VbError::Overflow)
}

/// `Sgn(x)`.
pub fn sgn(x: f64) -> i16 {
    if x > 0.0 {
        1
    } else if x < 0.0 {
        -1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cint_redondeo_bancario() {
        assert_eq!(cint(0.5).unwrap(), 0);
        assert_eq!(cint(1.5).unwrap(), 2);
        assert_eq!(cint(2.5).unwrap(), 2);
        assert_eq!(cint(3.5).unwrap(), 4);
        assert_eq!(cint(-0.5).unwrap(), 0);
        assert_eq!(cint(-1.5).unwrap(), -2);
        assert_eq!(cint(-2.5).unwrap(), -2);
        assert_eq!(cint(2.6).unwrap(), 3);
        assert_eq!(cint(32767.4).unwrap(), 32767);
        assert_eq!(cint(32767.5), Err(VbError::Overflow));
        assert_eq!(cint(-32768.5).unwrap(), -32768);
        assert_eq!(cint(-32768.6), Err(VbError::Overflow));
    }

    #[test]
    fn clng_y_cbyte() {
        assert_eq!(clng(2147483647.0).unwrap(), i32::MAX);
        assert_eq!(clng(2147483647.5), Err(VbError::Overflow));
        assert_eq!(clng(-7.5).unwrap(), -8);
        assert_eq!(cbyte(255.4).unwrap(), 255);
        assert_eq!(cbyte(255.5), Err(VbError::Overflow));
        assert_eq!(cbyte(-0.4).unwrap(), 0);
        assert_eq!(cbyte(-0.6), Err(VbError::Overflow));
    }

    #[test]
    fn int_y_fix() {
        assert_eq!(int(2.7), 2.0);
        assert_eq!(int(-2.3), -3.0);
        assert_eq!(fix(2.7), 2.0);
        assert_eq!(fix(-2.7), -2.0);
    }

    #[test]
    fn division_entera_vb6() {
        // 7.5 \ 2 => CLng(7.5)=8, 8\2 = 4
        assert_eq!(idiv(7.5, 2.0).unwrap(), 4);
        // 6.5 \ 2 => CLng(6.5)=6, 6\2 = 3
        assert_eq!(idiv(6.5, 2.0).unwrap(), 3);
        assert_eq!(idiv(-7.0, 2.0).unwrap(), -3);
        assert_eq!(idiv(5.0, 0.4), Err(VbError::DivisionByZero)); // CLng(0.4)=0
        assert_eq!(idiv_i16(i16::MIN, -1), Err(VbError::Overflow));
        assert_eq!(idiv_i16(17, 5).unwrap(), 3);
    }

    #[test]
    fn mod_vb6() {
        assert_eq!(vb_mod(10.0, 3.0).unwrap(), 1);
        assert_eq!(vb_mod(-10.0, 3.0).unwrap(), -1);
        assert_eq!(vb_mod(10.0, -3.0).unwrap(), 1);
        assert_eq!(vb_mod(12.5, 5.0).unwrap(), 2); // CLng(12.5)=12
        assert_eq!(vb_mod(1.0, 0.0), Err(VbError::DivisionByZero));
    }

    #[test]
    fn enteros_con_desborde() {
        assert_eq!(32767i16.vb_add(1), Err(VbError::Overflow));
        assert_eq!(200u8.vb_add(56), Err(VbError::Overflow));
        assert_eq!(200u8.vb_add(55).unwrap(), 255);
        assert_eq!(0u8.vb_sub(1), Err(VbError::Overflow));
        assert_eq!(300i16.vb_mul(200), Err(VbError::Overflow));
        assert_eq!(<i16 as VbInt>::from_f64(10.5).unwrap(), 10);
        assert_eq!(long_to_int(40000), Err(VbError::Overflow));
        assert_eq!(long_to_byte(256), Err(VbError::Overflow));
    }

    #[test]
    fn booleanos() {
        assert_eq!(bool_to_vb(true), -1);
        assert_eq!(bool_to_vb(false), 0);
        assert!(vb_to_bool(-1.0));
        assert!(!vb_to_bool(0.0));
    }

    #[test]
    fn round_digitos() {
        assert_eq!(round(2.5, 0), 2.0);
        assert_eq!(round(1.25, 1), 1.2);
        assert_eq!(round(1.35, 1), 1.4);
    }
}
