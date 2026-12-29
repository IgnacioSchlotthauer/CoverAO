//! C-276: controles que comparten las ventanas para mostrar menos cosas a la vez (P-237, ver
//! `docs-migracion/VENTANAS.md`): el desplegable y la fila de solapas con la misma letra.

use macroquad::prelude::*;

use crate::app::App;
use crate::oscuro::{O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{id, r, Alin, Trazo, Ui, ALTO, ANCHO, R};

const RENGLON: f32 = 17.0;
/// Renglones a la vista; con más, se mueve con la ruedita.
const VISIBLES: usize = 16;

/// La lista abierta. Se dibuja al final del cuadro, encima de todo, y mientras el mouse está sobre ella
/// lo de abajo no lo recibe.
pub struct Desplegado {
    id: u64,
    caja: R,
    lista: R,
    items: Vec<String>,
    sel: usize,
    scroll: usize,
    /// La ventana lo dibujó en este cuadro.
    visto: bool,
    /// El mouse, el clic y la ruedita que se le sacaron a lo de abajo.
    entrada: Option<(Vec2, bool, f32)>,
}

/// Dónde va la lista de `n` renglones de ancho `w`: abajo del control o, si no entra, arriba.
fn lugar(caja: R, n: usize, w: f32) -> R {
    let h = n.clamp(1, VISIBLES) as f32 * RENGLON + 4.0;
    let w = w.max(caja.w);
    let y = if caja.y + caja.h + h <= ALTO - 2.0 { caja.y + caja.h } else { (caja.y - h).max(2.0) };
    r(caja.x.min(ANCHO - w - 2.0).max(2.0), y, w, h)
}

impl Ui {
    /// Un desplegable cerrado con la opción `sel`. Devuelve la que se eligió, si es otra.
    pub fn desplegable(&mut self, clave: &str, caja: R, opciones: &[&str], sel: usize) -> Option<usize> {
        let hid = id(clave);
        let abierto = self.desplegado.as_ref().is_some_and(|d| d.id == hid);
        let hover = caja.contiene(self.mouse);
        self.rect(caja, Color::new(0.0, 0.0, 0.0, if hover { 0.70 } else { 0.55 }));
        self.borde(caja, if abierto || hover { O_DORADO } else { O_DORADO_OSC });
        let t = self.acortar(opciones.get(sel).copied().unwrap_or(""), caja.w - 28.0, 12.0);
        self.texto_caja(&t, r(caja.x + 7.0, caja.y, caja.w - 28.0, caja.h), Alin::Izq, 12.0, O_TEXTO, false, Trazo::Sombra);
        self.texto_caja(if abierto { "▲" } else { "▼" }, r(caja.x + caja.w - 20.0, caja.y, 18.0, caja.h), Alin::Centro, 10.0, O_DORADO, false, Trazo::Plano);
        if let Some(d) = self.desplegado.as_mut().filter(|d| d.id == hid) {
            (d.visto, d.sel, d.caja) = (true, sel, caja);
        }
        if hover && self.click && !self.click_usado {
            self.click_usado = true;
            self.desplegado = (!abierto).then(|| {
                let w = opciones.iter().map(|o| self.ancho_texto(o, 12.0)).fold(0.0, f32::max) + 24.0;
                Desplegado {
                    id: hid,
                    caja,
                    lista: lugar(caja, opciones.len(), w),
                    items: opciones.iter().map(|o| o.to_string()).collect(),
                    sel,
                    scroll: (sel + 1).saturating_sub(VISIBLES),
                    visto: true,
                    entrada: None,
                }
            });
        }
        self.desplegado_elegido.take_if(|e| e.0 == hid).map(|e| e.1).filter(|&i| i != sel)
    }

    /// Al principio del cuadro: si el mouse está sobre la lista, lo de abajo no lo ve. Un clic afuera o
    /// Escape la cierran, y no hacen otra cosa.
    pub(crate) fn desplegado_tomar(&mut self) {
        let Some(mut d) = self.desplegado.take() else { return };
        if !std::mem::take(&mut d.visto) {
            return; // Se cerró la ventana.
        }
        if self.escape {
            self.escape = false;
            return;
        }
        if d.lista.contiene(self.mouse) {
            d.entrada = Some((self.mouse, self.click, self.rueda));
            self.mouse = vec2(-10_000.0, -10_000.0);
            (self.click, self.click_der, self.doble_click, self.rueda) = (false, false, false, 0.0);
        } else if self.click && !d.caja.contiene(self.mouse) {
            self.click_usado = true;
            return;
        }
        self.desplegado = Some(d);
    }

    /// Al final del cuadro: dibuja la lista. Lo elegido lo recibe [`Ui::desplegable`] en el que sigue.
    pub(crate) fn desplegado_dibujar(&mut self) {
        self.desplegado_elegido = None;
        let Some(mut d) = self.desplegado.take() else { return };
        if let Some((m, c, w)) = d.entrada.take() {
            (self.mouse, self.click, self.rueda) = (m, c, w);
            self.click_usado = false;
        }
        let estilo = (self.windows, self.medieval);
        (self.windows, self.medieval) = (false, true);
        self.rect(d.lista, Color::new(0.05, 0.04, 0.03, 1.0));
        let toco = self.lista(d.lista, &d.items, Some(d.sel), &mut d.scroll, RENGLON);
        self.borde(d.lista, O_DORADO);
        (self.windows, self.medieval) = estilo;
        match toco {
            Some((i, _)) => self.desplegado_elegido = Some((d.id, i)),
            None => self.desplegado = Some(d),
        }
    }
}

/// La letra más grande, hasta `max`, con la que entran todos los `textos` en `w`.
fn letra_pareja(textos: &[&str], w: f32, max: f32, ancho: impl Fn(&str, f32) -> f32) -> f32 {
    let mut tam = max;
    while tam > 9.0 && textos.iter().any(|t| ancho(t, tam) > w) {
        tam -= 0.5;
    }
    tam
}

impl App {
    /// "¿Cómo funciona?": las reglas salen al pasar el mouse, en lugar de ocupar la ventana.
    pub(crate) fn como_funciona(&mut self, a: R, al: Alin, reglas: &[String]) {
        if reglas.is_empty() {
            return;
        }
        const TEXTO: &str = "¿Cómo funciona?";
        let w = self.ui.ancho_texto(TEXTO, 12.0);
        let x = match al {
            Alin::Izq => a.x,
            Alin::Centro => a.x + (a.w - w) / 2.0,
            Alin::Der => a.x + a.w - w,
        };
        let c = r(x, a.y, w, 16.0);
        let hover = c.contiene(self.ui.mouse);
        let color = if hover { O_TITULO } else { O_DORADO };
        self.ui.texto_caja(TEXTO, c, Alin::Izq, 12.0, color, false, Trazo::Sombra);
        self.ui.rect(r(c.x, c.y + 15.0, w, 1.0), color);
        if hover {
            let mut t = "Cómo funciona".to_string();
            for regla in reglas {
                for (i, l) in self.ui.envolver(regla, 380.0, 12.0).iter().enumerate() {
                    t += if i == 0 { "\n· " } else { "\n   " };
                    t += l;
                }
            }
            self.ui.ayuda = Some(t);
        }
    }

    /// Una fila de solapas del mismo ancho (hasta `max`) y con la misma letra. Devuelve la que se tocó.
    pub(crate) fn fila_solapas(&mut self, a: R, max: f32, textos: &[&str], elegida: Option<usize>) -> Option<usize> {
        const HUECO: f32 = 4.0;
        let n = textos.len().max(1) as f32;
        let w = ((a.w - (n - 1.0) * HUECO) / n).min(max).floor();
        let tam = letra_pareja(textos, w - 8.0, if a.h < 22.0 { 11.5 } else { 12.5 }, |t, k| self.ui.ancho_texto_ex(t, k, true));
        let mut toco = None;
        for (i, t) in textos.iter().enumerate() {
            let c = r(a.x + i as f32 * (w + HUECO), a.y, w, a.h);
            if self.ui.boton_oscuro_letra(c, t, true, tam) && elegida != Some(i) {
                toco = Some(i);
            }
            if elegida == Some(i) {
                self.ui.rect(r(c.x + 3.0, c.y + c.h + 2.0, c.w - 6.0, 2.0), O_TITULO);
            }
        }
        if toco.is_some() {
            self.son.wav_nombre("click", 0);
        }
        toco
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lista_entra_en_la_pantalla() {
        let l = lugar(r(100.0, 100.0, 120.0, 22.0), 5, 80.0);
        assert_eq!((l.x, l.y, l.w, l.h), (100.0, 122.0, 120.0, 5.0 * RENGLON + 4.0));
        // Abajo del todo se abre para arriba, y contra el borde se corre.
        let l = lugar(r(720.0, 560.0, 70.0, 22.0), 40, 200.0);
        assert!(l.y + l.h <= 560.0 && l.y >= 2.0 && l.x + l.w <= ANCHO, "{:?}", (l.x, l.y, l.w, l.h));
        assert_eq!(l.h, VISIBLES as f32 * RENGLON + 4.0);
    }

    #[test]
    fn todas_las_solapas_con_la_misma_letra() {
        let ancho = |t: &str, k: f32| t.chars().count() as f32 * k * 0.6;
        assert_eq!(letra_pareja(&["Uno", "Dos"], 60.0, 12.5, ancho), 12.5);
        let tam = letra_pareja(&["Uno", "Conjuntos"], 60.0, 12.5, ancho);
        assert!(tam < 12.5 && ancho("Conjuntos", tam) <= 60.0);
        assert_eq!(letra_pareja(&["Un texto larguísimo que no entra"], 20.0, 12.5, ancho), 9.0);
    }
}
