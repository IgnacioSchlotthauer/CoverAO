//! Ventanas de Alquimia y Sastrería (D-163/D-164, C-010): los oficios de CoverAO V0.9 que el
//! cliente viejo no tiene (`frmAlqui` / `frmSastre` de V0.9).
//!
//! El servidor manda la lista con `PaqueteExtra::RecetasOficio` al usar la Olla o el Costurero
//! equipados, y eso abre la ventana. Se fabrica como en carpintería: `CraftCarpenter` con el
//! objeto de la receta (el servidor lo reconoce por la lista) y "Fabricar N" de
//! [`crate::fabricar`]. Misma ventana que la carpintería: las dos grillas de [`crate::taller`].

use ao_protocol::extra::{oficio, Receta};

use crate::app::*;
use crate::taller::{Construible, Paneles, Taller, Ventana};

/// Ventana abierta de un oficio.
#[derive(Default)]
pub struct VOficio {
    /// [`oficio::ALQUIMIA`] o [`oficio::SASTRERIA`].
    pub oficio: u8,
    pub recetas: Vec<Receta>,
    /// Elegido y desplazamiento de las grillas (C-170, [`crate::taller`]).
    pub paneles: Paneles,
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
}

impl App {
    /// Llegó la lista de un oficio: abre (o actualiza) su ventana.
    pub fn abrir_oficio(&mut self, que: u8, recetas: Vec<Receta>) {
        let cantidad = self
            .v
            .oficio
            .as_ref()
            .filter(|v| v.oficio == que)
            .map(|v| v.cantidad.clone())
            .unwrap_or_default();
        self.v.oficio = Some(VOficio {
            oficio: que,
            recetas,
            cantidad,
            ..Default::default()
        });
    }

    /// Dibuja la ventana del oficio en el estilo de la interfaz elegida.
    pub fn v_oficio_cualquiera(&mut self) {
        if self.v.oficio.is_none() {
            return;
        }
        if self.cfg.clasica() {
            self.con_windows(App::v_oficio_clasico);
        } else {
            self.v_oficio(false);
        }
    }

    /// Como `frmCarp`, con las dos grillas tipo inventario.
    pub fn v_oficio_clasico(&mut self) {
        self.v_oficio(true);
    }

    fn v_oficio(&mut self, clasica: bool) {
        let Some(mut v) = self.v.oficio.take() else {
            return;
        };
        let lista: Vec<Construible> = v.recetas.iter().map(Construible::de_receta).collect();
        let w = Ventana {
            titulo: v.titulo(),
            taller: Taller::Oficio,
            pestana: None,
            lista: &lista,
            paneles: &mut v.paneles,
            cantidad: &mut v.cantidad,
        };
        if !self.ventana_taller(clasica, w) {
            self.v.oficio = Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titulos() {
        let v = VOficio {
            oficio: oficio::SASTRERIA,
            ..Default::default()
        };
        assert_eq!(v.titulo(), "Sastrería");
        let v = VOficio {
            oficio: oficio::ALQUIMIA,
            ..Default::default()
        };
        assert_eq!(v.titulo(), "Alquimia");
    }
}
