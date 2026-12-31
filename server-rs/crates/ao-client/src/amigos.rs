//! Ventana de amigos (D-205) con la pareja (D-206).
//!
//! El servidor manda `PaqueteExtra::ListaAmigos` al entrar, con `/AMIGOS` y cada vez que algo
//! cambia (un amigo entra o sale, se agrega o se quita, un casamiento o un divorcio); la
//! ventana sólo la muestra y manda los comandos (`ADDAMIGO`, `DELAMIGO`, `AMSG`, `DIVORCIO`) en
//! `PaqueteExtraCliente::Comando`. Se abre con `/AMIGOS`, con el botón *Amigos* de la interfaz
//! nueva o desde el menú de la pluma del chat en la clásica.

use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::{centrado, sub, FILA};
use crate::ui::{self, OpcCampo};

/// Lo último que mandó el servidor.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DatosAmigos {
    pub amigos: Vec<ao_protocol::extra::Amigo>,
    pub pedidos: Vec<String>,
    pub pareja: String,
    pub pareja_conectada: bool,
    /// Llegó al menos una lista (si no, el servidor no tiene amigos).
    pub recibida: bool,
}

/// La ventana abierta.
#[derive(Debug, Clone, Default)]
pub struct VAmigos {
    pub sel: Option<usize>,
    pub scroll: usize,
    pub nick: String,
    pub mensaje: String,
}

/// El texto de una fila de la lista.
pub fn fila_amigo(a: &ao_protocol::extra::Amigo) -> String {
    if a.conectado {
        let lugar = if a.mapa_nombre.trim().is_empty() {
            format!("mapa {}", a.mapa)
        } else {
            a.mapa_nombre.trim().to_string()
        };
        format!("● {} (nivel {}) — {lugar}", a.nombre, a.nivel)
    } else {
        format!("○ {} — desconectado", a.nombre)
    }
}

/// El comando para agregar a alguien, o por qué no.
pub fn comando_agregar(nick: &str) -> Result<String, &'static str> {
    let n = nick.trim();
    if n.is_empty() {
        return Err("Escribí el nombre del personaje.");
    }
    if n.chars().any(|c| !(c.is_ascii_alphabetic() || c == ' ')) {
        return Err("El nombre sólo puede tener letras y espacios.");
    }
    Ok(format!("ADDAMIGO {n}"))
}

impl App {
    pub fn abrir_amigos(&mut self) {
        if self.v.amigos.is_none() {
            self.v.amigos = Some(VAmigos::default());
        }
        // Pide la lista actualizada (dónde está cada uno).
        self.comando_extra("AMIGOS");
    }

    pub fn v_amigos(&mut self) {
        use crate::ui::r;
        let Some(mut v) = self.v.amigos.take() else {
            return;
        };
        let a = centrado(380.0, 400.0);
        let d = self.v.datos_amigos.clone();
        let titulo = format!("Amigos ({}/5)", d.amigos.len());
        if self.ventana(a, &titulo) || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        // Pareja.
        let f = sub(a, 8.0, 0.0, a.w - 16.0, 40.0);
        self.ui.marco(f, "Pareja");
        if d.pareja.is_empty() {
            self.ui.texto(
                "No estás casado. /CASAR NICK frente a un sacerdote.",
                f.x + 10.0,
                f.y + 19.0,
                11.0,
                ui::C_GRIS,
            );
        } else {
            let estado = if d.pareja_conectada {
                "conectada"
            } else {
                "desconectada"
            };
            self.ui.texto(
                &format!("{} ({estado})", d.pareja),
                f.x + 10.0,
                f.y + 19.0,
                12.0,
                BLACK,
            );
            let b = r(f.x + f.w - 96.0, f.y + 14.0, 88.0, 21.0);
            if self.ui.boton(b, "Divorciarse") {
                self.v.confirmar = Some((
                    format!("¿Divorciarte de {}?", d.pareja),
                    AlConfirmar::Extra("DIVORCIO".into()),
                ));
            }
        }
        // Lista.
        let f = sub(a, 8.0, 46.0, a.w - 16.0, 196.0);
        self.ui.marco(f, "Lista de amigos");
        let filas: Vec<String> = d.amigos.iter().map(fila_amigo).collect();
        let lista = sub(f, 8.0, 16.0, f.w - 16.0, 140.0);
        if let Some((i, _)) = self
            .ui
            .lista(lista, &filas, v.sel, &mut v.scroll, FILA + 3.0)
        {
            v.sel = Some(i);
        }
        if d.amigos.is_empty() {
            let t = if d.recibida {
                "Todavía no agregaste a nadie."
            } else {
                "Esperando la lista del servidor..."
            };
            self.ui
                .texto(t, lista.x + 6.0, lista.y + 6.0, 11.0, ui::C_GRIS);
        }
        let elegido = v.sel.and_then(|i| d.amigos.get(i)).cloned();
        let b = sub(f, 8.0, 162.0, 110.0, 24.0);
        if self.ui.boton_ex(b, "Quitar", elegido.is_some()) {
            if let Some(e) = &elegido {
                self.v.confirmar = Some((
                    format!("¿Quitar a {} de tu lista de amigos?", e.nombre),
                    AlConfirmar::Extra(format!("DELAMIGO {}", e.nombre)),
                ));
                v.sel = None;
            }
        }
        let b = sub(f, 124.0, 162.0, 110.0, 24.0);
        // El susurro sólo le llega a quien se tiene a la vista (C-308).
        let cerca = elegido.as_ref().is_some_and(|e| e.conectado && self.a_la_vista(&e.nombre.to_uppercase()).is_some());
        if self.ui.boton_ex(b, "Susurrar", cerca) {
            if let Some(e) = &elegido {
                self.escribiendo = true;
                self.texto_chat = format!("\\{} ", e.nombre.replace(' ', "+"));
                self.ui.foco = Some(ui::id("chat"));
            }
        }
        if self
            .ui
            .boton(sub(f, f.w - 118.0, 162.0, 110.0, 24.0), "Actualizar")
        {
            self.comando_extra("AMIGOS");
        }
        // Pedidos.
        let mut y = 248.0;
        if let Some(p) = d.pedidos.first().cloned() {
            let f = sub(a, 8.0, y, a.w - 16.0, 40.0);
            self.ui.marco(f, "Pedido de amistad");
            self.ui.texto(
                &format!("{p} quiere ser tu amigo."),
                f.x + 10.0,
                f.y + 19.0,
                12.0,
                BLACK,
            );
            if self
                .ui
                .boton(r(f.x + f.w - 178.0, f.y + 14.0, 84.0, 21.0), "Aceptar")
            {
                self.comando_extra(format!("ADDAMIGO {p}"));
            }
            if self
                .ui
                .boton(r(f.x + f.w - 90.0, f.y + 14.0, 82.0, 21.0), "Rechazar")
            {
                self.comando_extra(format!("DELAMIGO {p}"));
            }
            y += 46.0;
        }
        // Agregar y mensaje.
        let f = sub(a, 8.0, y, a.w - 16.0, 92.0);
        self.ui.marco(f, "Agregar y hablar");
        self.ui
            .texto("Nombre:", f.x + 10.0, f.y + 22.0, 11.0, BLACK);
        let enter = self.ui.campo(
            "amigos.nick",
            sub(f, 70.0, 18.0, 170.0, 20.0),
            &mut v.nick,
            OpcCampo {
                clave: false,
                max: 30,
                solo_numeros: false,
            },
        );
        if self
            .ui
            .boton(sub(f, f.w - 110.0, 17.0, 102.0, 22.0), "Pedir amistad")
            || (enter && !v.nick.trim().is_empty())
        {
            match comando_agregar(&v.nick) {
                Ok(c) => {
                    self.comando_extra(c);
                    v.nick.clear();
                    self.ui.foco = None;
                }
                Err(e) => self.mensaje(e),
            }
        }
        self.ui
            .texto("Mensaje:", f.x + 10.0, f.y + 52.0, 11.0, BLACK);
        let enter = self.ui.campo(
            "amigos.msg",
            sub(f, 70.0, 48.0, 170.0, 20.0),
            &mut v.mensaje,
            OpcCampo {
                clave: false,
                max: 200,
                solo_numeros: false,
            },
        );
        let hay = d.amigos.iter().any(|a| a.conectado);
        if self.ui.boton_ex(
            sub(f, f.w - 110.0, 47.0, 102.0, 22.0),
            "A los amigos",
            hay && !v.mensaje.trim().is_empty(),
        ) || (enter && hay && !v.mensaje.trim().is_empty())
        {
            self.comando_extra(format!("AMSG {}", v.mensaje.trim()));
            v.mensaje.clear();
        }
        self.ui.texto(
            "● conectado  ○ desconectado · /AMSG texto desde el chat",
            f.x + 10.0,
            f.y + 74.0,
            10.0,
            ui::C_GRIS,
        );
        if self.v.amigos.is_none() {
            self.v.amigos = Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filas_y_comandos() {
        let a = ao_protocol::extra::Amigo {
            nombre: "Pepe".into(),
            conectado: true,
            mapa: 1,
            mapa_nombre: "Ullathorpe ".into(),
            nivel: 12,
        };
        assert_eq!(fila_amigo(&a), "● Pepe (nivel 12) — Ullathorpe");
        let b = ao_protocol::extra::Amigo {
            nombre: "Ana".into(),
            ..Default::default()
        };
        assert_eq!(fila_amigo(&b), "○ Ana — desconectado");
        assert_eq!(
            comando_agregar("  Juan Carlos "),
            Ok("ADDAMIGO Juan Carlos".into())
        );
        assert!(comando_agregar("").is_err());
        assert!(comando_agregar("pepe1").is_err());
    }
}
