//! C-198: botones de cantidad rápida ("1", "10", "100", "1000", "Máx") al lado de cada campo de
//! cantidad: comprar y vender al NPC, depositar y retirar de la bóveda, tirar, comerciar con otro
//! usuario y fabricar. Pedido del dueño: "que en los mercaderes y en todos lados haya accesos
//! rápidos a compra en cantidad, por ejemplo 10-100-1000 que lo clickeas y se settea esa
//! cantidad".
//!
//! Cada botón pone la cantidad acotada a lo posible: el oro que alcanza, lo que hay en la pila,
//! lo que tiene el vendedor y, como mucho, [`MAX_PILA`] (lo que entra en una casilla en AO).

use macroquad::prelude::*;

use crate::app::App;
use crate::ui::{self, r, R};

/// Lo más que entra en una casilla (`MAX_INVENTORY_OBJS`).
pub const MAX_PILA: i64 = 10_000;
/// Cantidades de los botones.
pub const RAPIDAS: [i64; 4] = [1, 10, 100, 1000];

/// `n` acotado a `1..=tope`, con `tope` = lo posible (`max`, si se sabe) y nunca más que
/// `techo`. Si no se puede ninguno (`max` = 0), 1: el servidor contesta por qué no.
pub fn acotar(n: i64, max: Option<i64>, techo: i64) -> i32 {
    let tope = max.map_or(techo, |m| m.min(techo)).max(1);
    n.clamp(1, tope) as i32
}

/// Lo que cuesta comprar `n` al precio `precio` por unidad, como lo calcula la ventana del
/// cliente viejo (`CalculateSellPrice`: redondeado).
pub fn costo(precio: f32, n: i64) -> i64 {
    (precio as f64 * n as f64 + 0.5).floor() as i64
}

/// Lo más que se puede comprar con `oro` de algo que vale `precio` y del que el vendedor tiene
/// `stock` (y nunca más de [`MAX_PILA`]).
pub fn max_compra(oro: i64, precio: f32, stock: i64) -> i64 {
    let tope = stock.clamp(0, MAX_PILA);
    if precio <= 0.0 {
        return tope;
    }
    let mut n = ((oro as f64 + 0.5) / precio as f64).floor().max(0.0) as i64;
    n = n.min(tope);
    while n > 0 && costo(precio, n) > oro {
        n -= 1;
    }
    n
}

impl App {
    /// Fila de botones rápidos en `a` que ponen la cantidad en `texto`. `max`: lo más que se
    /// puede ahora (`None` si no hay nada elegido); `techo`: lo más que acepta el campo. Con
    /// `con_max` agrega "Máx". Devuelve `true` si cambió la cantidad.
    pub fn botones_cantidad(
        &mut self,
        a: R,
        texto: &mut String,
        max: Option<i64>,
        techo: i64,
        con_max: bool,
    ) -> bool {
        let mut botones: Vec<(String, i64)> = RAPIDAS
            .iter()
            .filter(|&&n| n <= techo)
            .map(|&n| (n.to_string(), n))
            .collect();
        if con_max {
            botones.push(("Máx".to_string(), i64::MAX));
        }
        let hueco = 3.0;
        let w = ((a.w - hueco * (botones.len() as f32 - 1.0)) / botones.len() as f32).floor();
        let mut cambio = false;
        let (vw, vm) = (self.ui.windows, self.ui.medieval);
        // Con el estilo de las ventanas clásicas en la clásica (Windows o medieval); en la nueva,
        // el de la interfaz nueva.
        if self.cfg.clasica() {
            self.ui.windows = !self.ui.mejorado;
            self.ui.medieval = self.ui.mejorado;
        }
        for (k, (t, n)) in botones.iter().enumerate() {
            let b = r(a.x + k as f32 * (w + hueco), a.y, w, a.h);
            let es_max = *n == i64::MAX;
            let habilitado = !es_max || max.is_some_and(|m| m > 0);
            let valor = acotar(*n, max, techo);
            let ayuda = if es_max {
                match max {
                    Some(m) if m > 0 => format!("Lo más que se puede: {}", acotar(m, max, techo)),
                    _ => "Elegí primero un objeto".to_string(),
                }
            } else if valor as i64 != *n {
                format!("{n} (alcanza para {valor})")
            } else {
                format!("Cantidad: {n}")
            };
            self.ui.ayuda_si(b, &ayuda);
            if self.ui.boton_ex(b, t, habilitado) {
                *texto = valor.to_string();
                self.son.wav_nombre("click", 0);
                cambio = true;
            }
        }
        (self.ui.windows, self.ui.medieval) = (vw, vm);
        cambio
    }

    /// Tira de madera (o gris de Windows en la clásica exacta) debajo de las ventanas de
    /// comercio y bóveda, con "Cantidad:" y los botones rápidos. Devuelve `true` si cambió.
    pub fn tira_cantidad(&mut self, tira: R, texto: &mut String, max: Option<i64>) -> bool {
        self.zonas.push(tira);
        if self.ui.mejorado {
            match self.r.interfaz("boveda.jpg") {
                Some(t) => {
                    let tramo = tira.w / 3.0;
                    for k in 0..3 {
                        self.ui.imagen_parte(
                            &t,
                            r(62.0, 200.0, 150.0, tira.h),
                            r(tira.x + k as f32 * tramo, tira.y, tramo, tira.h),
                            WHITE,
                        );
                    }
                }
                None => self.ui.rect(tira, Color::new(0.06, 0.06, 0.07, 0.94)),
            }
            self.ui.bisel(tira, true);
            self.ui.bisel(
                r(tira.x + 2.0, tira.y + 2.0, tira.w - 4.0, tira.h - 4.0),
                false,
            );
        } else {
            self.ui.rect(tira, crate::clasica::rgb(212, 208, 200));
            self.ui.borde(tira, crate::clasica::rgb(128, 128, 128));
        }
        let letra = if self.ui.mejorado {
            Color::new(0.17, 0.11, 0.06, 1.0)
        } else {
            BLACK
        };
        self.ui.texto_caja(
            "Cantidad rápida:",
            r(tira.x + 10.0, tira.y, 120.0, tira.h),
            ui::Alin::Izq,
            11.0,
            letra,
            true,
            ui::Trazo::Plano,
        );
        let b = r(tira.x + 134.0, tira.y + 4.0, tira.w - 144.0, tira.h - 8.0);
        self.botones_cantidad(b, texto, max, MAX_PILA, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P-03: "1000" (o "10000") en el campo angosto de la bóveda y el comercio entra entero.
    #[test]
    fn el_numero_entra_entero_en_el_campo() {
        // Letra de ancho fijo: 0,6 × tamaño por cifra.
        let ancho = |t: &str, tam: f32| t.chars().count() as f32 * tam * 0.6;
        for n in ["1", "10", "100", "1000", "10000"] {
            let (tam, pad) = crate::ui::tam_que_entra(n, 42.0, 11.0, ancho);
            assert!(
                ancho(n, tam) <= 42.0 - 2.0 * pad - 2.0,
                "{n} no entra con letra {tam}"
            );
            assert!(tam >= 7.0);
        }
        // Lo corto no se achica.
        assert_eq!(
            crate::ui::tam_que_entra("1", 42.0, 11.0, ancho),
            (11.0, 4.0)
        );
        // En el campo viejo de 34 también entra "1000".
        let (tam, pad) = crate::ui::tam_que_entra("1000", 34.0, 11.0, ancho);
        assert!(ancho("1000", tam) <= 34.0 - 2.0 * pad - 2.0);
    }

    #[test]
    fn acota_a_lo_posible() {
        assert_eq!(acotar(1000, None, MAX_PILA), 1000);
        assert_eq!(acotar(1000, Some(37), MAX_PILA), 37);
        assert_eq!(acotar(100, Some(0), MAX_PILA), 1);
        assert_eq!(acotar(i64::MAX, Some(50_000), MAX_PILA), 10_000);
        assert_eq!(acotar(1000, None, 999), 999);
        assert_eq!(acotar(0, None, MAX_PILA), 1);
    }

    #[test]
    fn compra_maxima_con_el_oro() {
        // 1000 de oro, a 3 cada uno: 333 (cuestan 999).
        assert_eq!(max_compra(1000, 3.0, 5000), 333);
        assert!(costo(3.0, 333) <= 1000 && costo(3.0, 334) > 1000);
        // Lo limita lo que tiene el vendedor.
        assert_eq!(max_compra(1_000_000, 2.0, 40), 40);
        // Y lo que entra en una casilla.
        assert_eq!(max_compra(i32::MAX as i64, 1.0, 100_000), MAX_PILA);
        // Sin oro, nada; gratis, todo lo del vendedor.
        assert_eq!(max_compra(0, 10.0, 100), 0);
        assert_eq!(max_compra(0, 0.0, 100), 100);
        // Con redondeo: 2,5 cada uno y 10 de oro: 4 (cuestan 10).
        assert_eq!(max_compra(10, 2.5, 100), 4);
        for oro in 0..200 {
            let n = max_compra(oro, 1.7, 1000);
            assert!(costo(1.7, n) <= oro && costo(1.7, n + 1) > oro, "{oro}");
        }
    }
}
