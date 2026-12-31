//! Parsers de los datos originales de CoverAO (mapas `.csm`, `.dat`, `.ini`, charfiles,
//! cuentas). Cada loader cita la rutina VB6 que porta.
//!
//! Los datos se leen de la carpeta `Servidor/` original **sin modificarla**; lo que el servidor
//! escribe (charfiles, cuentas, clanes) va a [`paths::DataPaths::save`].

pub mod accounts;
pub mod balance;
pub mod battle;
pub mod charfile;
pub mod claves;
pub mod ciudades;
pub mod clanes;
pub mod trabajo;
pub mod consts;
pub mod maps;
pub mod misc;
pub mod cofre_legion;
pub mod drop_global;
pub mod ficha_hechizo;
pub mod niveles;
pub mod objs;
pub mod paths;
pub mod quests;
pub mod tutorial;
pub mod server_ini;
pub mod spells;
pub mod tienda;
pub mod world;

pub mod conv;

pub use paths::DataPaths;
