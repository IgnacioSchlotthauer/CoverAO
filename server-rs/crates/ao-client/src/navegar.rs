//! C-198: elegir con las flechas en las listas y grillas de las ventanas (comercio con NPC,
//! bóveda, herrería y carpintería). Pedido del dueño: "si estoy en un desplegable de un mercader
//! que con las flechas baje y suba para seleccionar que comprar".
//!
//! Sólo la ventana de arriba, sin el chat abierto ni otra ventana que tome el teclado, y con el
//! foco en ningún campo o en el de la cantidad de esa ventana. Mantener la flecha repite. Enter
//! hace lo principal (comprar, retirar...) sólo si lo último que se eligió fue con las flechas:
//! si no, Enter sigue abriendo el chat.

use macroquad::prelude::*;

use crate::app::{App, Vid};

/// Espera antes de repetir y entre repeticiones al mantener una flecha (segundos).
const REPETIR_DESDE: f64 = 0.35;
const REPETIR_CADA: f64 = 0.06;

/// Elegido después de moverse `delta` en una lista de `total` (sin elegido: el primero o, para
/// arriba, el último).
pub fn mover_sel(sel: Option<usize>, delta: i32, total: usize) -> Option<usize> {
    if total == 0 {
        return None;
    }
    let n = match sel {
        None if delta < 0 => total as i64 - 1,
        None => 0,
        Some(s) => s as i64 + delta as i64,
    };
    Some(n.clamp(0, total as i64 - 1) as usize)
}

/// Primera fila visible para que `sel` se vea con `visibles` filas.
pub fn scroll_para(sel: usize, scroll: usize, visibles: usize) -> usize {
    let visibles = visibles.max(1);
    if sel < scroll {
        sel
    } else if sel >= scroll + visibles {
        sel + 1 - visibles
    } else {
        scroll
    }
}

impl App {
    /// ¿La ventana `id` recibe las flechas ahora? `campo`: el campo de cantidad de la ventana
    /// (con el foco ahí también).
    pub fn flechas_para(&self, id: Vid, campo: &str) -> bool {
        !self.escribiendo
            && !self.v.alguna_modal()
            && self.mensajes.is_empty()
            && self.v.orden.last() == Some(&id)
            && !matches!(self.ui.foco, Some(f) if f != crate::ui::id(campo))
    }

    /// Flecha apretada en este cuadro (con repetición al mantenerla): (dx, dy).
    pub fn flecha(&mut self) -> (i32, i32) {
        let teclas = [
            (KeyCode::Up, (0, -1)),
            (KeyCode::Down, (0, 1)),
            (KeyCode::Left, (-1, 0)),
            (KeyCode::Right, (1, 0)),
        ];
        let t = get_time();
        for (k, d) in teclas {
            if is_key_pressed(k) {
                self.flecha_rep = Some((k, t + REPETIR_DESDE));
                return d;
            }
        }
        if let Some((k, prox)) = self.flecha_rep {
            if !is_key_down(k) {
                self.flecha_rep = None;
            } else if t >= prox {
                self.flecha_rep = Some((k, t + REPETIR_CADA));
                return teclas
                    .iter()
                    .find(|(x, _)| *x == k)
                    .map(|(_, d)| *d)
                    .unwrap_or((0, 0));
            }
        }
        (0, 0)
    }

    /// Enter apretado para la acción principal de una ventana con las flechas: se lo quita al
    /// juego (no abre el chat en este cuadro).
    pub fn enter_lista(&mut self) -> bool {
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) {
            self.chat_cerrado = true;
            self.ui.enter = false;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mover_en_la_lista() {
        assert_eq!(mover_sel(None, 1, 10), Some(0));
        assert_eq!(mover_sel(None, -1, 10), Some(9));
        assert_eq!(mover_sel(Some(3), 1, 10), Some(4));
        assert_eq!(mover_sel(Some(9), 1, 10), Some(9));
        assert_eq!(mover_sel(Some(0), -1, 10), Some(0));
        assert_eq!(mover_sel(Some(2), 5, 10), Some(7));
        assert_eq!(mover_sel(Some(2), 1, 0), None);
    }

    #[test]
    fn el_elegido_queda_a_la_vista() {
        // 20 filas visibles.
        assert_eq!(scroll_para(5, 0, 20), 0);
        assert_eq!(scroll_para(20, 0, 20), 1);
        assert_eq!(scroll_para(49, 0, 20), 30);
        assert_eq!(scroll_para(3, 10, 20), 3);
        assert_eq!(scroll_para(15, 10, 20), 10);
    }
}
