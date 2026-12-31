//! Conversiones usadas por los loaders: `campo = Val(texto)` asigna un `Double` a una variable
//! entera ⇒ redondeo bancario y error 6 si no entra (ver vb6compat::num).

use vb6compat::num::{cbyte, cint, clng};
use vb6compat::strings::val;
use vb6compat::VbResult;

/// `Integer = Val(s)`.
pub fn vi(s: &str) -> VbResult<i16> {
    cint(val(s))
}
/// `Long = Val(s)`.
pub fn vl(s: &str) -> VbResult<i32> {
    clng(val(s))
}
/// `Byte = Val(s)`.
pub fn vb(s: &str) -> VbResult<u8> {
    cbyte(val(s))
}
