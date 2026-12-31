//! Errores de runtime de VB6 que tienen efecto real en el juego.
//!
//! En el VB6 original estos errores los atrapa el `On Error` de cada rutina. El código portado
//! los propaga con `?` hasta el punto equivalente y reproduce allí lo que hacía el original.

use thiserror::Error;

/// Errores de runtime VB6 (con su número original).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum VbError {
    /// Error 5: llamada a procedimiento o argumento no válido.
    #[error("error 5: argumento no válido")]
    InvalidProcedureCall,
    /// Error 6: desbordamiento.
    #[error("error 6: desbordamiento")]
    Overflow,
    /// Error 9: subíndice fuera del intervalo.
    #[error("error 9: subíndice fuera del intervalo")]
    SubscriptOutOfRange,
    /// Error 11: división por cero.
    #[error("error 11: división por cero")]
    DivisionByZero,
    /// Error 13: no coinciden los tipos.
    #[error("error 13: no coinciden los tipos")]
    TypeMismatch,
    /// Error 53: no se ha encontrado el archivo.
    #[error("error 53: archivo no encontrado")]
    FileNotFound,
    /// Error 28: espacio de pila insuficiente (recursión infinita).
    #[error("error 28: espacio de pila insuficiente")]
    OutOfStack,
    /// Error 91: variable de objeto no establecida.
    #[error("error 91: variable de objeto no establecida")]
    ObjectNotSet,
    /// `clsByteQueue.NotEnoughDataErrCode` (vbObjectError + 9).
    #[error("clsByteQueue: no hay datos suficientes")]
    NotEnoughData,
    /// `clsByteQueue.NotEnoughSpaceErrCode` (vbObjectError + 10).
    #[error("clsByteQueue: no hay espacio suficiente")]
    NotEnoughSpace,
}

impl VbError {
    /// Número de error de VB6 (`Err.Number`).
    pub fn number(self) -> i32 {
        match self {
            VbError::InvalidProcedureCall => 5,
            VbError::Overflow => 6,
            VbError::SubscriptOutOfRange => 9,
            VbError::DivisionByZero => 11,
            VbError::TypeMismatch => 13,
            VbError::FileNotFound => 53,
            VbError::OutOfStack => 28,
            VbError::ObjectNotSet => 91,
            VbError::NotEnoughData => -2147221495,
            VbError::NotEnoughSpace => -2147221494,
        }
    }
}

/// Resultado de una operación con semántica VB6.
pub type VbResult<T> = Result<T, VbError>;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numeros_de_error() {
        assert_eq!(VbError::Overflow.number(), 6);
        assert_eq!(VbError::SubscriptOutOfRange.number(), 9);
        assert_eq!(VbError::TypeMismatch.number(), 13);
        assert_eq!(VbError::DivisionByZero.number(), 11);
    }
}
