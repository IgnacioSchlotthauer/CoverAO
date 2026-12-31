//! C-267 (P-227): el mercader, la bóveda y el diálogo de cantidad con el panel oscuro de las demás
//! ventanas (ver [`crate::oscuro`]).
//!
//! Eran la imagen del cliente viejo (`comerciar.jpg`, `boveda.jpg`, `Cantidad.jpg`) agrandada, con
//! botones, casillas y tiras nuevas encima: lo nuevo se veía nítido y lo viejo, borroso. Pedido del
//! dueño: "o cambiamos el modal completo o nada". La clásica exacta sigue con las imágenes.

use macroquad::prelude::*;

use crate::app::*;
use crate::cantidad_rapida::MAX_PILA;
use crate::datos_juego::miles;
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};

/// Lado de las casillas de las dos grillas.
pub const CASILLA: f32 = 37.0;
/// Margen de los costados.
const MARGEN: f32 = 18.0;
/// Alto de las grillas, si hacen falta todas las filas.
pub const ALTO_GRILLA: f32 = 262.0;
/// Lo que ocupa la ventana del mercader sin las grillas.
pub const RESTO_COMERCIO: f32 = 248.0;

/// La ventana del mercader, del alto que piden `casillas` en la grilla más larga (C-276).
pub fn comercio(casillas: usize) -> R {
    let filas = casillas.div_ceil(6).max(4) as f32;
    let h = RESTO_COMERCIO + (filas * CASILLA + 2.0).min(ALTO_GRILLA);
    r(150.0, ((600.0 - h) / 2.0).round(), 500.0, h)
}

pub const BOVEDA: R = r(150.0, 22.0, 500.0, 556.0);

/// Dónde va cada cosa en el mercader y la bóveda, desde donde empieza el contenido.
#[derive(Debug, Clone, Copy)]
pub struct Medidas {
    pub detalle: R,
    /// Los títulos de las dos grillas.
    pub titulos: [R; 2],
    pub grillas: [R; 2],
    pub cantidad: R,
    pub botones: [R; 2],
    /// La tira del oro.
    pub oro: R,
}

pub fn medidas(a: R, y0: f32, alto: f32) -> Medidas {
    let (x, w) = (a.x + MARGEN, a.w - 2.0 * MARGEN);
    let col = 6.0 * CASILLA + 2.0;
    let dos = |y: f32, h: f32| [r(x, y, col, h), r(x + w - col, y, col, h)];
    let titulos = dos(y0 + 58.0, 20.0);
    let grillas = dos(titulos[0].y + 22.0, alto);
    let cantidad = r(x, grillas[0].y + alto + 8.0, w, 24.0);
    let botones = dos(cantidad.y + 32.0, 30.0);
    Medidas { detalle: r(x, y0, w, 50.0), titulos, grillas, cantidad, botones, oro: r(x, botones[0].y + 38.0, w, 22.0) }
}

impl App {
    pub(crate) fn texto_madera(&self, s: &str, a: R, tam: f32, c: Color, al: Alin) {
        self.ui.texto_caja(&self.ui.acortar(s, a.w, tam), a, al, tam, c, false, Trazo::Sombra);
    }

    /// Lo elegido, arriba de las grillas: dibujo, nombre, golpe o defensa, y lo que cuesta.
    /// `precio`: (el de uno, el total).
    pub(crate) fn detalle_madera(&mut self, a: R, it: Option<&Item>, precio: Option<(f32, i64)>, vacio: &str) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(a, O_DORADO_OSC);
        let Some(it) = it.filter(|it| !it.vacio() && it.cantidad > 0) else {
            self.texto_madera(vacio, a, 12.0, O_APAGADO, Alin::Centro);
            return;
        };
        let c = r(a.x + 6.0, a.y + 6.0, 38.0, 38.0);
        self.fondo_casillero(c);
        if it.grh > 0 {
            self.grh_ui(it.grh as i32, c.x + 3.0, c.y + 3.0, 32.0, 32.0, WHITE);
        }
        let (x, der) = (c.x + c.w + 10.0, 150.0);
        let w = a.x + a.w - 10.0 - x - if precio.is_some() { der } else { 0.0 };
        self.ui.texto_caja(&self.ui.acortar(&it.nombre, w, 14.0), r(x, a.y + 6.0, w, 18.0), Alin::Izq, 14.0, O_TITULO, true, Trazo::Sombra);
        let mut t = format!("Cantidad: {}", miles(it.cantidad as i64));
        if it.max_hit > 0 {
            t += &format!("   Golpe: {}/{}", it.min_hit, it.max_hit);
        } else if it.def > 0 {
            t += &format!("   Defensa: {}", it.def);
        }
        self.texto_madera(&t, r(x, a.y + 26.0, w, 16.0), 12.0, O_TEXTO, Alin::Izq);
        if let Some((uno, total)) = precio {
            let d = r(a.x + a.w - 10.0 - der, a.y + 6.0, der, 18.0);
            self.ui.texto_caja(&format!("{} de {}", miles(total), self.moneda_minuscula()), d, Alin::Der, 14.0, O_TITULO, true, Trazo::Sombra);
            // Con decimales: lo que paga el mercader por cosas baratas.
            let uno = if uno.fract() == 0.0 { miles(uno as i64) } else { format!("{uno:.1}").replace('.', ",") };
            self.texto_madera(&format!("{uno} cada uno"), r(d.x, a.y + 26.0, d.w, 16.0), 12.0, O_APAGADO, Alin::Der);
        }
    }

    fn moneda_minuscula(&self) -> String {
        self.battle.moneda().to_lowercase()
    }

    /// "Cantidad", −, el campo, + y los botones rápidos en la fila `a`. Devuelve `true` con Enter
    /// en el campo.
    pub(crate) fn cantidad_madera(&mut self, a: R, id: &str, cantidad: &mut String, max: Option<i64>, techo: i64) -> bool {
        self.texto_madera("Cantidad", r(a.x, a.y, 58.0, a.h), 12.0, O_TITULO, Alin::Izq);
        let x = a.x + 60.0;
        let enter = self.ui.campo(id, r(x + 28.0, a.y, 58.0, a.h), cantidad, OpcCampo { clave: false, max: 5, solo_numeros: true });
        let mut n = cantidad.trim().parse::<i32>().unwrap_or(1);
        for (b, t, d) in [(r(x, a.y, 24.0, a.h), "−", -1), (r(x + 90.0, a.y, 24.0, a.h), "+", 1)] {
            if self.ui.boton(b, t) {
                n += d;
            }
        }
        let n = n.clamp(1, techo as i32);
        if !cantidad.is_empty() && cantidad.trim().parse::<i32>().ok() != Some(n) {
            *cantidad = n.to_string();
        } else if cantidad.is_empty() && self.ui.foco != Some(ui::id(id)) {
            *cantidad = "1".into();
        }
        let bx = x + 126.0;
        self.botones_cantidad(r(bx, a.y, a.x + a.w - bx, a.h), cantidad, max, techo, true);
        enter
    }

    /// Cuántos tirar, depositar, retirar, guardar o sacar. Empieza en la pila entera.
    pub(crate) fn v_cantidad_madera(&mut self) {
        let Some((que, mut t)) = self.v.cantidad.take() else { return };
        let (titulo, verbo, it) = match que {
            Cantidad::Tirar(s) => ("Tirar al piso", "tirás", self.inv.get(s as usize - 1).cloned()),
            Cantidad::TirarOro => ("Tirar al piso", "tirás", None),
            Cantidad::Depositar(s) => ("Depositar en la bóveda", "depositás", self.inv.get(s as usize - 1).cloned()),
            Cantidad::Retirar(s) => ("Retirar de la bóveda", "retirás", self.banco.get(s as usize - 1).cloned()),
            Cantidad::MeterClan(s) => ("Guardar en el clan", "guardás", self.inv.get(s as usize - 1).cloned()),
            Cantidad::SacarClan(s) => ("Sacar del clan", "sacás", self.objeto_clan(s as usize - 1)),
        };
        let oro = matches!(que, Cantidad::TirarOro);
        // El servidor no deja tirar más de 100.000 de oro por vez.
        let techo = if oro { 100_000 } else { MAX_PILA };
        let max = self.max_cantidad(&que);
        let a = r(255.0, 205.0, 290.0, 190.0);
        let (cerrar, y0) = self.ventana_oscura(a, titulo);
        let (x, w) = (a.x + 20.0, a.w - 40.0);
        let que_es = if oro { self.battle.moneda().to_string() } else { it.map(|i| i.nombre).unwrap_or_default() };
        self.ui.texto_caja(&self.ui.acortar(&que_es, w, 13.0), r(x, y0, w, 16.0), Alin::Centro, 13.0, O_TITULO, true, Trazo::Sombra);
        let cuantos = if oro { "Cuánto" } else { "Cuántos" };
        self.texto_madera(&format!("¿{cuantos} {verbo}? Tenés {}.", miles(max as i64)), r(x, y0 + 18.0, w, 16.0), 12.0, O_TEXTO, Alin::Centro);
        self.ui.foco = Some(ui::id("cantidad"));
        let enter = self.ui.campo("cantidad", r(x, y0 + 40.0, w, 22.0), &mut t, OpcCampo { clave: false, max: 9, solo_numeros: true });
        if t.trim().parse::<i64>().is_ok_and(|n| n > max as i64) {
            t = max.to_string();
        }
        self.botones_cantidad(r(x, y0 + 70.0, w, 22.0), &mut t, Some(max as i64), techo, true);
        let bw = (w - 12.0) / 3.0;
        let b = |i: usize| r(x + i as f32 * (bw + 6.0), y0 + 102.0, bw, 26.0);
        let ok = self.ui.boton(b(0), "Aceptar") || enter;
        let todo = self.ui.boton(b(1), "Todo");
        let cancelar = self.ui.boton(b(2), "Cancelar") || cerrar || self.ui.escape;
        self.fin_oscuro();
        if cancelar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if ok || todo {
            let n = if todo { max } else { t.trim().parse::<i32>().unwrap_or(0).clamp(0, max.max(0)) };
            self.hacer_cantidad(&que, n.min(techo as i32));
            self.ui.foco = None;
            return;
        }
        self.v.cantidad = Some((que, t));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arrastre::celdas_grilla;

    /// Todo entra en la ventana, sin pisarse, con la tienda y la bóveda más grandes.
    #[test]
    fn entra_todo() {
        for (a, alto, alto_oro, tienda) in [(comercio(50), ALTO_GRILLA, 22.0, 50), (comercio(36), 224.0, 22.0, 24), (BOVEDA, ALTO_GRILLA, 60.0, 50)] {
            assert!(a.x >= 0.0 && a.y >= 0.0 && a.x + a.w <= 800.0 && a.y + a.h <= 600.0);
            let m = medidas(a, a.y + 46.0, alto);
            assert!(tienda == 50 || a.h == alto + RESTO_COMERCIO);
            let filas = [m.detalle, m.titulos[0], m.grillas[0], m.cantidad, m.botones[0], m.oro];
            for w in filas.windows(2) {
                assert!(w[0].y + w[0].h <= w[1].y, "{w:?}");
            }
            assert!(m.oro.y + alto_oro <= a.y + a.h - 8.0, "{:?}", m.oro);
            for (g, n) in [(m.grillas[0], tienda), (m.grillas[0], 24), (m.grillas[1], 36)] {
                let (c, _) = celdas_grilla(g, n, CASILLA);
                assert!(c.iter().all(|c| c.w >= 30.0 && c.x >= g.x && c.x + c.w <= g.x + g.w && c.y + c.h <= g.y + g.h), "{n}: {:?}", c[0]);
            }
            assert!(m.grillas[0].x + m.grillas[0].w < m.grillas[1].x);
        }
    }
}
