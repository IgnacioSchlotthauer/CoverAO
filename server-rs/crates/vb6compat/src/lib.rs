//! Semántica de Visual Basic 6 necesaria para portar fielmente el servidor de CoverAO.
//!
//! Todo el código de `ao-game` que porta lógica del VB6 debe usar estas funciones en lugar de
//! las operaciones nativas de Rust cuando la semántica difiera (redondeo bancario, división
//! entera, `Mod`, `Val`, `Rnd`, strings 1-indexadas, INI de Windows, etc.).
//!
//! Tipos VB6 ⇒ Rust: `Integer` = `i16`, `Long` = `i32`, `Byte` = `u8`, `Single` = `f32`,
//! `Double` = `f64`, `Boolean` = `bool` (numéricamente -1/0, ver [`num::bool_to_vb`]).

pub mod array;
pub mod encoding;
pub mod error;
pub mod ini;
pub mod num;
pub mod path;
pub mod rnd;
pub mod strings;
pub mod time;

pub use error::{VbError, VbResult};
