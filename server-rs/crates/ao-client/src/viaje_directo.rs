//! D-438: "Viajar ya" en la ventana del pirata del puerto. Con un pasaje del vendedor elegido,
//! además de "Comprar" (el pasaje va al inventario) se puede pagarlo y viajar en el momento
//! ([`PaqueteExtraCliente::ViajarDirecto`]); el servidor cierra la ventana al viajar.
//!
//! C-295: el pirata, que sólo vende pasajes, tiene su propia ventana con los destinos por nombre en un desplegable:
//! en la tienda eran nueve íconos iguales y había que pasar por uno por uno.

use ao_protocol::PaqueteExtraCliente;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica::rgb;
use crate::oscuro::{O_APAGADO, O_TEXTO, O_TITULO};
use crate::ui::{self, r, Alin, R};

/// `otPasajes`.
pub const OT_PASAJES: u8 = 36;

/// Tamaño de `comerciar.jpg` (el tablón del botón se toma de ahí).
const FONDO_ANCHO: f32 = 465.0;

/// ¿Es un pasaje que se puede pagar y usar en el momento?
pub fn es_pasaje(it: &Item) -> bool {
    !it.vacio() && it.cantidad > 0 && it.tipo == OT_PASAJES
}

/// De dónde sale y a dónde va un pasaje: "Pase: Nix a Nueva Esperanza".
fn ruta(nombre: &str) -> Option<(&str, &str)> {
    nombre.strip_prefix("Pase:").unwrap_or(nombre).trim().split_once(" a ")
}

/// Los pasajes de la tienda por orden alfabético de destino: la casilla (0..) y el destino.
fn destinos(tienda: &[Item]) -> Vec<(usize, String)> {
    let mut v: Vec<(usize, String)> = tienda
        .iter()
        .enumerate()
        .filter(|(_, it)| es_pasaje(it))
        .map(|(i, it)| (i, ruta(&it.nombre).map_or(it.nombre.as_str(), |r| r.1).to_string()))
        .collect();
    v.sort_by_key(|(_, d)| d.to_lowercase());
    v
}

const V_PIRATA: R = r(230.0, 178.0, 340.0, 226.0);

impl App {
    /// ¿El vendedor sólo tiene pasajes?
    pub(crate) fn es_un_pirata(&self) -> bool {
        let mut hay = false;
        self.v.npc_inv.iter().filter(|it| !it.vacio()).all(|it| {
            hay = true;
            it.tipo == OT_PASAJES
        }) && hay
    }

    /// La ventana del pirata: a dónde, cuánto sale y viajar.
    pub fn v_pirata(&mut self) {
        let Some(mut v) = self.v.comercio.take() else { return };
        let lista = destinos(&self.v.npc_inv);
        let (cerrar, y) = self.ventana_oscura(V_PIRATA, "Viajes en barco");
        let (x, w) = (V_PIRATA.x + 24.0, V_PIRATA.w - 48.0);
        let oro = self.user.oro as i64;
        let precio = |app: &App, i: usize| crate::cantidad_rapida::costo(app.v.npc_inv[i].precio, 1);
        let mut opciones = vec!["Elegí un destino".to_string()];
        for (i, d) in &lista {
            opciones.push(format!("{d}: {} de oro", crate::datos_juego::miles(precio(self, *i))));
        }
        let mut sel = v.sel_npc.and_then(|s| lista.iter().position(|l| l.0 == s)).map_or(0, |k| k + 1);
        let origen = self.v.npc_inv.iter().find_map(|it| ruta(&it.nombre)).map(|r| r.0.to_string());
        let t = origen.map_or("¿A dónde querés ir?".into(), |o| format!("Salís de {o}. ¿A dónde querés ir?"));
        self.cm_texto(&t, r(x, y + 2.0, w, 18.0), O_TITULO, Alin::Izq);
        let textos: Vec<&str> = opciones.iter().map(String::as_str).collect();
        if let Some(k) = self.ui.desplegable("pirata.destino", r(x, y + 24.0, w, 26.0), &textos, sel) {
            sel = k;
        }
        // Las flechas cambian el destino y Enter viaja, como en las demás tiendas.
        let teclas = self.flechas_para(Vid::Comercio, "pirata.destino");
        if teclas {
            let (dx, dy) = self.flecha();
            if dx + dy != 0 && !lista.is_empty() {
                sel = (sel as i32 + dx + dy).clamp(1, lista.len() as i32) as usize;
            }
        }
        v.sel_npc = sel.checked_sub(1).map(|k| lista[k].0);
        let elegido = v.sel_npc.map(|i| (i, precio(self, i)));
        let alcanza = elegido.is_some_and(|e| oro >= e.1);
        let tiene = format!("Tenés {} de oro.", crate::datos_juego::miles(oro));
        let falta = elegido.is_some() && !alcanza;
        let t = if falta { format!("{tiene} No te alcanza.") } else { tiene };
        self.cm_texto(&t, r(x, y + 58.0, w, 16.0), if falta { rgb(255, 110, 90) } else { O_TEXTO }, Alin::Izq);
        self.cm_texto("Llegás con hambre y con sed: llevá comida y bebida.", r(x, y + 76.0, w, 16.0), O_APAGADO, Alin::Izq);
        let yb = V_PIRATA.y + V_PIRATA.h - 46.0;
        let (b1, b2) = (r(x, yb, w / 2.0 - 5.0, 28.0), r(x + w / 2.0 + 5.0, yb, w / 2.0 - 5.0, 28.0));
        self.ui.ayuda_si(b2, "El pasaje va a tu inventario. Se usa después, al lado de este mismo pirata.");
        let viajar = self.cm_boton(b1, "Viajar ya", alcanza) || (teclas && elegido.is_some() && self.enter_lista());
        let guardar = self.cm_boton(b2, "Comprar el pasaje", alcanza);
        self.fin_oscuro();
        if let Some((i, _)) = elegido {
            if viajar {
                self.viajar_ya(i);
            } else if guardar {
                self.enviar(ao_protocol::ClientPacket::CommerceBuy { slot: i as u8 + 1, amount: 1 });
            }
        }
        if cerrar {
            self.enviar(ao_protocol::ClientPacket::CommerceEnd);
            self.ui.foco = None;
            return;
        }
        if self.v.comercio.is_none() {
            self.v.comercio = Some(v);
        }
    }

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

    #[test]
    fn los_destinos_van_por_nombre_y_en_orden() {
        let pase = |n: &str| Item { obj: 1, nombre: n.into(), cantidad: 100, tipo: OT_PASAJES, ..Default::default() };
        let tienda = [pase("Pase: Nix a Rinkel"), Item::default(), pase("Pase: Nix a Arghâl"), pase("Pase: Nueva Esperanza a Nix")];
        let v = destinos(&tienda);
        let v: Vec<(usize, &str)> = v.iter().map(|(i, d)| (*i, d.as_str())).collect();
        assert_eq!(v, [(2, "Arghâl"), (3, "Nix"), (0, "Rinkel")]);
        assert_eq!(ruta("Pase: Nueva Esperanza a Banderbill"), Some(("Nueva Esperanza", "Banderbill")));
        assert_eq!(ruta("Mapa"), None);
    }
}
