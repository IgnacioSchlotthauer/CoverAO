//! Chat de voz por cercanía del cliente (P-144, `docs-migracion/PLAN-VOZ.md`).
//!
//! - [`codec`], Opus.
//! - [`dispositivo`], micrófono y parlantes de Windows.
//! - [`mezcla`], orden, pérdidas y volumen de lo que llega.
//! - [`motor`], el hilo que une todo. Es lo que usa el juego.

pub mod codec;
pub mod dispositivo;
pub mod mezcla;
pub mod motor;

pub use motor::{Ajustes, Estado, Habla, Motor, Orden};
