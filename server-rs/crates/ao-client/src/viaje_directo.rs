//! D-438: "Viajar ya" en la ventana del pirata del puerto. Con un pasaje del vendedor elegido,
//! además de "Comprar" (el pasaje va al inventario) se puede pagarlo y viajar en el momento
//! ([`PaqueteExtraCliente::ViajarDirecto`]); el servidor cierra la ventana al viajar.

use ao_protocol::PaqueteExtraCliente;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica::rgb;
use crate::ui::{self, r, R};

/// `otPasajes`.
pub const OT_PASAJES: u8 = 36;

/// Tamaño de `comerciar.jpg` (el tablón del botón se toma de ahí).
const FONDO_ANCHO: f32 = 465.0;

/// ¿Es un pasaje que se puede pagar y usar en el momento?
pub fn es_pasaje(it: &Item) -> bool {
    !it.vacio() && it.cantidad > 0 && it.tipo == OT_PASAJES
}

impl App {
    /// El pasaje elegido en la lista del vendedor, si lo hay: su casilla (0..).
    pub(crate) fn pasaje_elegido(&self, sel_npc: Option<usize>) -> Option<usize> {
        sel_npc.filter(|&i| self.v.npc_inv.get(i).is_some_and(es_pasaje))
    }

    /// Paga el pasaje de la casilla `i` (0..) del vendedor y viaja, si alcanza el oro.
    pub(crate) fn viajar_ya(&mut self, i: usize) {
        let Some(it) = self.v.npc_inv.get(i) else {
            return;
        };
        if (self.user.oro as i64) < crate::cantidad_rapida::costo(it.precio, 1) {
            self.consola(
                "No tenés suficiente oro.",
                rgb(2, 51, 223),
                true,
                true,
                Canal::Chat,
            );
            return;
        }
        self.enviar_extra(PaqueteExtraCliente::ViajarDirecto { slot: i as u8 + 1 });
    }

    /// "Viajar ya" con el arte de `frmComerciar`: el tablón del botón "Vender" de
    /// `comerciar.jpg` sin la palabra (los bordes del original y el medio estirado desde la
    /// madera lisa de su izquierda) y la letra tallada oscura, que se aclara al pasar el mouse.
    pub(crate) fn boton_viajar_clasico(&mut self, a: R) -> bool {
        if let Some(t) = self.r.interfaz("comerciar.jpg") {
            let k = t.width() / FONDO_ANCHO;
            let s = |x: f32, y: f32, w: f32, h: f32| r(x * k, y * k, w * k, h * k);
            // Bordes izquierdo y derecho del tablón de "Vender" (282, 457, 145×30).
            self.ui
                .imagen_parte(&t, s(282.0, 457.0, 6.0, 30.0), r(a.x, a.y, 6.0, a.h), WHITE);
            self.ui.imagen_parte(
                &t,
                s(421.0, 457.0, 6.0, 30.0),
                r(a.x + a.w - 6.0, a.y, 6.0, a.h),
                WHITE,
            );
            // El medio, con la madera lisa entre el borde y la palabra.
            self.ui.imagen_parte(
                &t,
                s(288.0, 457.0, 28.0, 30.0),
                r(a.x + 6.0, a.y, a.w - 12.0, a.h),
                WHITE,
            );
        }
        let encima = a.contiene(self.ui.mouse);
        let d = if encima && self.ui.boton_abajo {
            1.0
        } else {
            0.0
        };
        let caja = r(a.x + d, a.y + d, a.w, a.h);
        let (luz, letra) = if encima {
            (rgb(80, 60, 45), rgb(238, 222, 186))
        } else {
            (rgb(170, 146, 126), rgb(60, 44, 34))
        };
        self.ui.texto_caja(
            "Viajar ya",
            r(caja.x + 1.0, caja.y + 1.0, caja.w, caja.h),
            ui::Alin::Centro,
            15.0,
            luz,
            true,
            ui::Trazo::Plano,
        );
        self.ui.texto_caja(
            "Viajar ya",
            caja,
            ui::Alin::Centro,
            15.0,
            letra,
            true,
            ui::Trazo::Plano,
        );
        self.boton_fondo(a)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_los_pasajes_tienen_viajar_ya() {
        let pase = Item {
            obj: 597,
            nombre: "Pase: Nix a Rinkel".into(),
            cantidad: 100,
            tipo: OT_PASAJES,
            ..Default::default()
        };
        assert!(es_pasaje(&pase));
        assert!(!es_pasaje(&Item {
            tipo: 11,
            ..pase.clone()
        }));
        assert!(!es_pasaje(&Item {
            cantidad: 0,
            ..pase
        }));
        assert!(!es_pasaje(&Item::default()));
    }
}
