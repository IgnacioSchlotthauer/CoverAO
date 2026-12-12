//! Ventanas de Alquimia y Sastrería (D-163/D-164, C-010): los oficios de CoverAO V0.9 que el
//! cliente viejo no tiene (`frmAlqui` / `frmSastre` de V0.9).
//!
//! El servidor manda la lista con `PaqueteExtra::RecetasOficio` al usar la Olla o el Costurero
//! equipados, y eso abre la ventana. Se fabrica como en carpintería: `CraftCarpenter` con el
//! objeto de la receta (el servidor lo reconoce por la lista) y "Fabricar N" de
//! [`crate::fabricar`]. Mismo estilo que `frmCarp` (interfaz clásica) y que la carpintería de la
//! interfaz nueva.

use ao_protocol::extra::{oficio, Receta};
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica_ventanas::sub;
use crate::ui::{self, r};

/// Ventana abierta de un oficio.
#[derive(Default)]
pub struct VOficio {
    /// [`oficio::ALQUIMIA`] o [`oficio::SASTRERIA`].
    pub oficio: u8,
    pub recetas: Vec<Receta>,
    pub sel: Option<usize>,
    pub scroll: usize,
    /// Cantidad a fabricar (vacío = 1).
    pub cantidad: String,
}

impl VOficio {
    pub fn titulo(&self) -> &'static str {
        if self.oficio == oficio::ALQUIMIA {
            "Alquimia"
        } else {
            "Sastrería"
        }
    }

    /// "Poción Roja (25 Raíz)" / "Túnica (600 Piel de Lobo, 250 Piel de Oso Pardo)".
    pub fn texto(r: &Receta) -> String {
        format!("{} ({})", r.nombre, Self::materiales(r))
    }

    pub fn materiales(r: &Receta) -> String {
        r.materiales.iter().map(|m| format!("{} {}", m.cantidad, m.nombre)).collect::<Vec<_>>().join(", ")
    }
}

const FILA: f32 = 13.0;

impl App {
    /// Llegó la lista de un oficio: abre (o actualiza) su ventana.
    pub fn abrir_oficio(&mut self, que: u8, recetas: Vec<Receta>) {
        let cantidad = self.v.oficio.as_ref().filter(|v| v.oficio == que).map(|v| v.cantidad.clone()).unwrap_or_default();
        self.v.oficio = Some(VOficio { oficio: que, recetas, cantidad, ..Default::default() });
    }

    /// Dibuja la ventana del oficio en el estilo de la interfaz elegida.
    pub fn v_oficio_cualquiera(&mut self) {
        if self.v.oficio.is_none() {
            return;
        }
        if self.cfg.clasica() {
            self.con_windows(App::v_oficio_clasico);
        } else {
            self.v_oficio_nueva();
        }
    }

    /// Como `frmCarp` (310×211).
    pub fn v_oficio_clasico(&mut self) {
        let a = crate::clasica_ventanas::centrado(310.0, 211.0);
        let titulo = self.v.oficio.as_ref().map(|v| v.titulo()).unwrap_or("");
        if self.ventana(a, titulo) {
            self.v.oficio = None;
            return;
        }
        let Some(mut v) = self.v.oficio.take() else { return };
        let items: Vec<String> = v.recetas.iter().map(VOficio::texto).collect();
        let l = sub(a, 18.0, 16.0, 272.0, 147.0);
        if let Some((i, _)) = self.ui.lista(l, &items, v.sel, &mut v.scroll, FILA) {
            v.sel = Some(i);
        }
        if let Some(rc) = self.fila_lista(l, v.scroll, v.recetas.len()).map(|i| v.recetas[i].clone()) {
            self.ayuda_construir(rc.index, &rc.nombre, &VOficio::materiales(&rc));
        }
        if self.ui.boton(sub(a, 17.0, 178.0, 100.0, 29.0), "Salir") {
            return;
        }
        if let Some(n) = self.construir_n(a, sub(a, 120.0, 178.0, 52.0, 29.0), sub(a, 176.0, 178.0, 114.0, 29.0), &mut v.cantidad, v.sel.is_some()) {
            if let Some(rc) = v.sel.and_then(|i| v.recetas.get(i)).cloned() {
                self.fabricar(true, rc.index, &rc.nombre, n);
            }
        }
        self.v.oficio = Some(v);
    }

    /// Como la carpintería de la interfaz nueva.
    fn v_oficio_nueva(&mut self) {
        let a = r(200.0, 110.0, 400.0, 360.0);
        let titulo = self.v.oficio.as_ref().map(|v| v.titulo()).unwrap_or("");
        if self.ventana(a, titulo) {
            self.v.oficio = None;
            return;
        }
        let Some(mut v) = self.v.oficio.take() else { return };
        let items: Vec<String> = v.recetas.iter().map(VOficio::texto).collect();
        let l = r(a.x + 12.0, a.y + 32.0, a.w - 24.0, 272.0);
        if let Some((i, doble)) = self.ui.lista(l, &items, v.sel, &mut v.scroll, 17.0) {
            v.sel = Some(i);
            if doble {
                let rc = v.recetas[i].clone();
                self.fabricar(true, rc.index, &rc.nombre, 1);
            }
        }
        if let Some(n) = self.construir_n_nueva(a, &mut v.cantidad, v.sel.is_some()) {
            if let Some(rc) = v.sel.and_then(|i| v.recetas.get(i)).cloned() {
                self.fabricar(true, rc.index, &rc.nombre, n);
            }
        }
        if self.ui.boton(r(a.x + a.w - 112.0, a.y + a.h - 40.0, 100.0, 28.0), "Cerrar") {
            return;
        }
        if v.recetas.is_empty() {
            self.ui.texto("No hay nada para fabricar.", a.x + 16.0, a.y + 40.0, 13.0, ui::C_TEXTO);
        }
        self.v.oficio = Some(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_protocol::extra::MaterialReceta;

    #[test]
    fn textos_de_la_lista() {
        let rc = Receta {
            index: 519,
            nombre: "Túnica Dorada".into(),
            materiales: vec![
                MaterialReceta { obj: 414, nombre: "Piel de Lobo".into(), cantidad: 700 },
                MaterialReceta { obj: 415, nombre: "Piel de Oso Pardo".into(), cantidad: 350 },
            ],
        };
        assert_eq!(VOficio::texto(&rc), "Túnica Dorada (700 Piel de Lobo, 350 Piel de Oso Pardo)");
        let v = VOficio { oficio: oficio::SASTRERIA, ..Default::default() };
        assert_eq!(v.titulo(), "Sastrería");
    }
}
