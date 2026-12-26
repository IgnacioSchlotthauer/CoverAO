//! Editor web local de los datos del juego (`Servidor/Dat/*.dat`, `Server.ini`).
//!
//! Lee y escribe los archivos sin perder nada: comentarios, orden, mayúsculas, espacios, fines
//! de línea y codificación (Windows-1252 o UTF-16) se conservan; sólo cambian las líneas que
//! se editan. Ver `deploy/EDITOR-DATOS.md`.

pub mod api;
pub mod campos;
pub mod faccion;
pub mod fichas;
pub mod graficos;
pub mod herramientas;
pub mod inidoc;
pub mod personajes;
pub mod publicar;
pub mod store;
pub mod validar;
