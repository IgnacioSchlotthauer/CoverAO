//! Grillas de casilleros como la del inventario (C-170): los drops de una criatura en el mapa
//! del mundo y lo que se fabrica (y sus materiales) en herrería, carpintería y los oficios.
//!
//! Cada casillero es un cuadrado oscuro de 32×32 con el ícono del objeto, la cantidad arriba a
//! la izquierda con letra chica y contorno (como `DrawInventory`) y, si hace falta, un dato en la
//! esquina de abajo a la derecha. El elegido lleva el marco del gráfico 2, igual que en el
//! inventario de la interfaz clásica.

use macroquad::prelude::*;

use crate::app::App;
use crate::ui::{self, r, R};

/// Lado de un casillero con su borde (el gráfico va en los 32 de adentro).
pub const LADO: f32 = 34.0;
/// Ancho de la barra de desplazamiento a la derecha de la grilla.
pub const BARRA: f32 = 6.0;

/// Color de la cantidad: blanca si alcanza, roja si no (pedido del dueño).
pub const BLANCO: Color = Color::new(1.0, 1.0, 1.0, 1.0);
pub const ROJO: Color = Color::new(1.0, 0.25, 0.20, 1.0);
/// Color del dato de la esquina (porcentaje de drop).
pub const AMARILLO: Color = Color::new(1.0, 0.86, 0.1, 1.0);

/// Lo que pasó con el mouse en una grilla.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Grilla {
    /// Casilleros visibles: (índice del elemento, rectángulo).
    pub celdas: Vec<(usize, R)>,
    /// Elemento bajo el mouse.
    pub encima: Option<usize>,
    /// Elemento clickeado (y si fue doble clic).
    pub click: Option<(usize, bool)>,
}

/// Tamaño de una grilla de `cols` × `filas` casilleros (con lugar para la barra).
pub fn tamano(cols: usize, filas: usize) -> (f32, f32) {
    (cols as f32 * LADO + BARRA + 2.0, filas as f32 * LADO)
}

/// Fila de arriba válida para `total` elementos en `cols` columnas con `filas` visibles.
pub fn scroll_max(total: usize, cols: usize, filas: usize) -> usize {
    total.div_ceil(cols.max(1)).saturating_sub(filas)
}

impl App {
    /// Dibuja el fondo de una grilla de `cols` × `filas` en (`x`, `y`) con `total` elementos
    /// desde la fila `scroll` (la ruedita la mueve) y atiende el mouse. Los íconos los dibuja
    /// quien llama, con [`App::casillero`], en las celdas que devuelve.
    pub fn grilla(
        &mut self,
        x: f32,
        y: f32,
        cols: usize,
        filas: usize,
        total: usize,
        scroll: &mut usize,
    ) -> Grilla {
        let (w, h) = tamano(cols, filas);
        let area = r(x, y, w, h);
        let max = scroll_max(total, cols, filas);
        if area.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            *scroll = if self.ui.rueda > 0.0 {
                scroll.saturating_sub(1)
            } else {
                (*scroll + 1).min(max)
            };
        }
        *scroll = (*scroll).min(max);
        let mut g = Grilla::default();
        for k in 0..cols * filas {
            let c = r(
                x + (k % cols) as f32 * LADO,
                y + (k / cols) as f32 * LADO,
                LADO,
                LADO,
            );
            self.fondo_casillero(c);
            let i = *scroll * cols + k;
            if i >= total {
                continue;
            }
            g.celdas.push((i, c));
            if c.contiene(self.ui.mouse) {
                g.encima = Some(i);
                if self.ui.click && !self.ui.click_usado {
                    self.ui.click_usado = true;
                    g.click = Some((i, self.ui.doble_click));
                }
            }
        }
        if max > 0 {
            let barra = r(x + cols as f32 * LADO + 2.0, y, BARRA, h);
            self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.5));
            let filas_total = (max + filas) as f32;
            let alto = (h * filas as f32 / filas_total).max(12.0);
            let by = y + (h - alto) * (*scroll as f32 / max as f32);
            self.ui.rect(r(barra.x, by, BARRA, alto), ui::C_BORDE);
        }
        g
    }

    /// Cuadrado vacío de un casillero, hundido como los de la ventana.
    pub(crate) fn fondo_casillero(&mut self, c: R) {
        self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.72));
        if self.ui.medieval {
            self.ui.bisel(c, false);
        } else if self.ui.windows {
            self.ui.borde3d(c, false);
        } else {
            self.ui.borde(c, Color::from_rgba(60, 50, 36, 255));
        }
    }

    /// Ícono `grh` en el casillero `c` con la cantidad arriba a la izquierda (en `color`) y el
    /// texto `esquina` abajo a la derecha. Sin gráfico (datos del juego viejos) se ven las
    /// iniciales de `nombre`.
    #[allow(clippy::too_many_arguments)]
    pub fn casillero(
        &mut self,
        c: R,
        grh: i32,
        nombre: &str,
        cantidad: Option<(&str, Color)>,
        esquina: Option<&str>,
        elegido: bool,
    ) {
        let icono = r(c.x + 1.0, c.y + 1.0, 32.0, 32.0);
        if elegido {
            self.ui.rect(icono, ui::C_SELEC);
        }
        if grh > 0 && self.r.graficos.get(grh).is_some() {
            self.grh_ui(grh, icono.x, icono.y, 32.0, 32.0, WHITE);
        } else {
            let ini: String = nombre
                .split_whitespace()
                .filter_map(|p| p.chars().next())
                .take(3)
                .collect();
            self.ui.texto_caja(
                &ini,
                icono,
                ui::Alin::Centro,
                11.0,
                ui::C_TEXTO,
                true,
                ui::Trazo::Sombra,
            );
        }
        if let Some((t, col)) = cantidad {
            self.ui
                .texto_contorno(t, c.x + 2.0, c.y + 1.0, 9.0, col, false);
        }
        if let Some(t) = esquina {
            let w = self.ui.ancho_texto_ex(t, 9.0, true);
            self.ui.texto_contorno(
                t,
                c.x + c.w - w - 2.0,
                c.y + c.h - 12.0,
                9.0,
                AMARILLO,
                true,
            );
        }
        if elegido {
            // El marco del inventario clásico (`DrawInventory`, gráfico 2).
            if self.cfg.clasica() && self.r.graficos.get(2).is_some() {
                self.grh_ui(2, icono.x, icono.y, 32.0, 32.0, WHITE);
            } else {
                self.ui.borde(icono, ui::C_BORDE);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desplazamiento() {
        // 12 elementos en 5 columnas: 3 filas; con 2 visibles se baja 1.
        assert_eq!(scroll_max(12, 5, 2), 1);
        assert_eq!(scroll_max(10, 5, 2), 0);
        assert_eq!(scroll_max(0, 5, 2), 0);
        assert_eq!(tamano(5, 6), (5.0 * LADO + BARRA + 2.0, 6.0 * LADO));
    }
}
