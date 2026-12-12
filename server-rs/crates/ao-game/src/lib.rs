//! Lógica de juego de CoverAO portada del servidor VB6.
//!
//! El estado global vive en [`world::World`], que usa un único hilo (como el VB6).

pub mod acciones;
pub mod alineacion;
pub mod ai_npc;
pub mod areas;
pub mod arrojadizas;
pub mod ayuda;
pub mod banco;
pub mod centinela;
pub mod ciudades;
pub mod clan;
pub mod combate;
pub mod correo;
pub mod cuentas_cliente;
pub mod comercio;
pub mod consts;
pub mod efectos;
pub mod facciones;
pub mod gamelogic;
pub mod gm_a;
pub mod gm_b;
pub mod guardias;
pub mod guilds;
pub mod hechizos;
pub mod hechizos_objetos;
pub mod hechizos_portal;
pub mod hechizos_v09;
pub mod inv;
pub mod logs;
pub mod mascotas;
pub mod muerte;
pub mod niveles;
pub mod npc;
pub mod nuevotimer;
pub mod oficios;
pub mod oficios_v09;
pub mod party;
pub mod pathfinding;
pub mod retos;
pub mod protocol;
pub mod quests;
pub mod send;
pub mod sociales;
pub mod subastas;
pub mod tcp;
pub mod timers;
pub mod torneos;
pub mod trabajo;
pub mod user;
pub mod usercmds;
pub mod usuarios;
pub mod vinculos;
pub mod world;
pub mod worldsave;

pub use world::{GameOptions, NetCmd, World};
