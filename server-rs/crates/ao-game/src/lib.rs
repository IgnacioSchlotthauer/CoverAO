//! Lógica de juego de CoverAO portada del servidor VB6.
//!
//! El estado global vive en [`world::World`], que usa un único hilo (como el VB6).

pub mod areas;
pub mod gamelogic;
pub mod npc;
pub mod protocol;
pub mod send;
pub mod tcp;
pub mod timers;
pub mod user;
pub mod usuarios;
pub mod world;

pub use world::{GameOptions, NetCmd, World};
