//! C-198: arrastrar objetos para acomodar el inventario y la bóveda, y para depositar y retirar.
//!
//! Pedido del dueño: "no se pueden arrastrar items en el inventario para acomodarlos, deberia
//! poderse [...] que puedan arrastrarse items del inventario a la boveda cuando lo abris".
//!
//! Al apretar el botón sobre una casilla empieza un [`crate::atajos::Arrastre`]; si se suelta
//! sin haberse movido es un clic común (elegir, doble clic para usar). Las casillas donde se
//! puede soltar se anotan mientras se dibujan ([`App::destino_arrastre`]) y al soltar
//! ([`App::soltar_arrastre`], después de dibujar las ventanas) gana la de más arriba, salvo que
//! una ventana dibujada después la tape. Soltar:
//!
//! - en otra casilla del inventario: se intercambian (con lo equipado). El servidor lo guarda
//!   (`PaqueteExtraCliente::MoverObjeto`, D-427); no comerciando con un NPC o con otro usuario.
//! - del inventario en la bóveda: depositar; de la bóveda en el inventario: retirar. Con una
//!   pila pregunta cuántos (con los botones rápidos); con Shift, la pila entera.
//! - en otra casilla de la bóveda: se intercambian.
//! - en un cuadro de la barra de atajos: el atajo (como antes).

use ao_protocol::extra::lugar_objeto;
use ao_protocol::{ClientPacket as C, PaqueteExtraCliente};
use macroquad::prelude::*;

use crate::app::*;
use crate::atajos::Arrastre;
use crate::ui::R;

/// De dónde sale lo que se arrastra (índices desde 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    Inventario(usize),
    /// D-439: una ranura de equipo (0..7).
    Equipo(usize),
    Boveda(usize),
    Hechizo(usize),
    /// C-237: la bóveda del clan.
    Clan(usize),
}

/// Dónde se puede soltar (índices desde 0).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    Inventario(usize),
    /// D-439: una ranura de equipo (0..7).
    Equipo(usize),
    Boveda(usize),
    Atajo(usize),
    Clan(usize),
}

/// Qué hacer al soltar `origen` en `destino`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accion {
    MoverInventario(usize, usize),
    /// D-439: entre el inventario y una ranura de equipo: casillas del servidor (1..), desde y
    /// hasta (equipar o desequipar).
    MoverRanura(u8, u8),
    MoverBoveda(usize, usize),
    Depositar(usize),
    Retirar(usize),
    Atajo(usize),
    MoverClan(usize, usize),
    MeterClan(usize),
    SacarClan(usize),
    Nada,
}

/// La acción de soltar `origen` en `destino` (`con_atajo`: lo arrastrado sirve de atajo).
pub fn accion(origen: Origen, destino: Option<Destino>, con_atajo: bool) -> Accion {
    match (origen, destino) {
        (Origen::Inventario(a), Some(Destino::Inventario(b))) if a != b => {
            Accion::MoverInventario(a, b)
        }
        (Origen::Inventario(a), Some(Destino::Equipo(k))) => {
            Accion::MoverRanura(a as u8 + 1, PRIMERA_RANURA + k as u8)
        }
        (Origen::Equipo(k), Some(Destino::Inventario(b))) => {
            Accion::MoverRanura(PRIMERA_RANURA + k as u8, b as u8 + 1)
        }
        (Origen::Boveda(a), Some(Destino::Boveda(b))) if a != b => Accion::MoverBoveda(a, b),
        (Origen::Inventario(a), Some(Destino::Boveda(_))) => Accion::Depositar(a),
        (Origen::Boveda(a), Some(Destino::Inventario(_))) => Accion::Retirar(a),
        (Origen::Clan(a), Some(Destino::Clan(b))) if a != b => Accion::MoverClan(a, b),
        (Origen::Inventario(a), Some(Destino::Clan(_))) => Accion::MeterClan(a),
        (Origen::Clan(a), Some(Destino::Inventario(_))) => Accion::SacarClan(a),
        (_, Some(Destino::Atajo(i))) if con_atajo => Accion::Atajo(i),
        _ => Accion::Nada,
    }
}

/// El destino bajo `mouse`: el último anotado que lo contiene, si ninguna zona de ventana
/// anotada después (dibujada encima) lo tapa. `destinos`: (rectángulo, destino, cantidad de
/// zonas cuando se anotó).
pub fn buscar_destino(
    destinos: &[(R, Destino, usize)],
    zonas: &[R],
    mouse: Vec2,
) -> Option<Destino> {
    destinos
        .iter()
        .rev()
        .find(|(c, _, _)| c.contiene(mouse))
        .filter(|(_, _, n)| !zonas.iter().skip(*n).any(|z| z.contiene(mouse)))
        .map(|(_, d, _)| *d)
}

/// Casillas de una grilla de `n` objetos dentro de `area`, todas a la vista: las columnas que
/// dejan las casillas más grandes (como mucho `lado` de lado), de izquierda a derecha y de arriba
/// abajo, centradas a lo ancho. Devuelve las casillas y la cantidad de columnas.
pub fn celdas_grilla(area: R, n: usize, lado: f32) -> (Vec<R>, usize) {
    if n == 0 {
        return (Vec::new(), 1);
    }
    let (mut cols, mut s) = (1usize, 0.0f32);
    for c in 1..=n {
        let filas = n.div_ceil(c);
        let t = (area.w / c as f32)
            .min(area.h / filas as f32)
            .min(lado)
            .floor();
        // Con el mismo tamaño, más columnas (menos filas): 25 en 5×5 y no en 4×7.
        if t >= s {
            (cols, s) = (c, t);
        }
    }
    let x0 = (area.x + (area.w - cols as f32 * s) / 2.0).floor();
    let celdas = (0..n)
        .map(|i| {
            crate::ui::r(
                x0 + (i % cols) as f32 * s,
                area.y + (i / cols) as f32 * s,
                s,
                s,
            )
        })
        .collect();
    (celdas, cols)
}

/// Intercambia `a` y `b` en `v` y devuelve dónde queda la elegida `sel`.
pub fn intercambiar<T>(v: &mut [T], a: usize, b: usize, sel: Option<usize>) -> Option<usize> {
    if a < v.len() && b < v.len() {
        v.swap(a, b);
    }
    match sel {
        Some(s) if s == a => Some(b),
        Some(s) if s == b => Some(a),
        otro => otro,
    }
}

impl App {
    /// Anota la casilla `c` como lugar donde soltar lo que se arrastra.
    pub fn destino_arrastre(&mut self, c: R, d: Destino) {
        if self.arrastre.is_some() {
            self.destinos.push((c, d, self.zonas.len()));
        }
    }

    /// Con algo arrastrado encima de la casilla `c` (donde se puede soltar), la resalta.
    pub fn marca_destino(&mut self, c: R) {
        let encima = self
            .arrastre
            .as_ref()
            .is_some_and(|a| a.movido(self.ui.mouse))
            && c.contiene(self.ui.mouse);
        if encima {
            self.ui.rect(c, Color::new(0.47, 1.0, 0.47, 0.18));
            self.ui.borde(c, Color::new(0.47, 1.0, 0.47, 0.9));
        }
    }

    /// Empieza a arrastrar el objeto de una casilla del inventario o de la bóveda (al apretar
    /// el botón sobre ella).
    pub fn empezar_arrastre_objeto(&mut self, origen: Origen) {
        let (it, atajo) = match origen {
            Origen::Inventario(i) => (
                self.inv.get(i).cloned(),
                self.atajo_de_objeto(i)
                    .filter(|_| self.cfg.juego.barra_atajos),
            ),
            Origen::Boveda(i) => (self.banco.get(i).cloned(), None),
            Origen::Equipo(k) => (self.equipo.get(k).cloned(), None),
            Origen::Clan(i) => (self.objeto_clan(i), None),
            Origen::Hechizo(_) => return,
        };
        let Some(it) = it.filter(|it| !it.vacio()) else {
            return;
        };
        self.arrastre = Some(Arrastre {
            atajo,
            origen,
            grh: it.grh as i32,
            desde: self.ui.mouse,
        });
    }

    /// Dibuja lo que se arrastra bajo el mouse y, al soltar el botón, hace lo que corresponde.
    /// Se llama una vez por cuadro, después de dibujar el HUD y las ventanas.
    pub fn soltar_arrastre(&mut self) {
        let destinos = std::mem::take(&mut self.destinos);
        let Some(arr) = self.arrastre.clone() else {
            return;
        };
        let m = self.ui.mouse;
        let movido = arr.movido(m);
        if movido && arr.grh > 0 {
            self.grh_ui(
                arr.grh,
                m.x - 16.0,
                m.y - 16.0,
                32.0,
                32.0,
                Color::new(1.0, 1.0, 1.0, 0.8),
            );
        }
        let soltado =
            is_mouse_button_released(MouseButton::Left) || !is_mouse_button_down(MouseButton::Left);
        if !soltado {
            return;
        }
        self.arrastre = None;
        if !movido {
            return;
        }
        let destino = buscar_destino(&destinos, &self.zonas, m);
        let todo = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        match accion(arr.origen, destino, arr.atajo.is_some()) {
            Accion::MoverInventario(a, b) => self.mover_inventario(a, b),
            Accion::MoverRanura(a, b) => self.mover_con_ranura(a, b),
            Accion::MoverBoveda(a, b) => self.mover_boveda(a, b),
            Accion::Depositar(a) => {
                self.pedir_cantidad_boveda(Cantidad::Depositar(a as u8 + 1), todo)
            }
            Accion::Retirar(a) => self.pedir_cantidad_boveda(Cantidad::Retirar(a as u8 + 1), todo),
            Accion::MeterClan(a) => self.pedir_cantidad_clan(Cantidad::MeterClan(a as u8 + 1), todo),
            Accion::SacarClan(a) => self.pedir_cantidad_clan(Cantidad::SacarClan(a as u8 + 1), todo),
            Accion::MoverClan(a, b) => self.comando_extra(format!("CLAN MOVER {} {}", a + 1, b + 1)),
            Accion::Atajo(i) => {
                if let Some(a) = arr.atajo {
                    self.soltar_en_atajo(i, a);
                }
            }
            Accion::Nada => {}
        }
    }

    /// Intercambia dos casillas del inventario (y le avisa al servidor).
    pub fn mover_inventario(&mut self, a: usize, b: usize) {
        if self.v.comercio.is_some() || self.v.comercio_usu.is_some() {
            self.consola_fuente(
                "No podés acomodar el inventario mientras comerciás.",
                3,
                Canal::Chat,
            );
            return;
        }
        if a >= self.inv.len() || b >= self.inv.len() || a == b {
            return;
        }
        self.enviar_extra(PaqueteExtraCliente::MoverObjeto {
            lugar: lugar_objeto::INVENTARIO,
            desde: a as u8 + 1,
            hasta: b as u8 + 1,
        });
        // Se mueve ya (el servidor manda las dos casillas igual).
        self.inv_sel = intercambiar(&mut self.inv, a, b, self.inv_sel);
        if let Some(v) = self.v.banco.as_mut() {
            v.sel_inv = match v.sel_inv {
                Some(s) if s == a => Some(b),
                Some(s) if s == b => Some(a),
                otro => otro,
            };
        }
        self.son.wav_nombre("click", 0);
    }

    /// Intercambia dos casillas de la bóveda (con la bóveda abierta).
    pub fn mover_boveda(&mut self, a: usize, b: usize) {
        if self.v.banco.is_none() || a >= self.banco.len() || b >= self.banco.len() || a == b {
            return;
        }
        self.enviar_extra(PaqueteExtraCliente::MoverObjeto {
            lugar: lugar_objeto::BOVEDA,
            desde: a as u8 + 1,
            hasta: b as u8 + 1,
        });
        let sel = self.v.banco.as_ref().and_then(|v| v.sel_banco);
        let sel = intercambiar(&mut self.banco, a, b, sel);
        if let Some(v) = self.v.banco.as_mut() {
            v.sel_banco = sel;
        }
        self.son.wav_nombre("click", 0);
    }

    /// C-290: qué pestaña de la bóveda se está mirando (`u8::MAX`: todas juntas). Ahí van los depósitos.
    pub(crate) fn avisar_pestania(&mut self, p: u8) {
        self.enviar_extra(PaqueteExtraCliente::MoverObjeto { lugar: lugar_objeto::PESTANIA_BOVEDA, desde: p, hasta: u8::MAX });
    }

    /// Depositar o retirar lo arrastrado: uno solo (o con `todo`, la pila) va directo; de una
    /// pila se pregunta cuántos (empieza en la pila entera).
    pub fn pedir_cantidad_boveda(&mut self, que: Cantidad, todo: bool) {
        if self.v.banco.is_some() {
            self.pedir_cantidad(que, todo);
        }
    }

    /// Lo mismo con la bóveda del clan abierta.
    pub fn pedir_cantidad_clan(&mut self, que: Cantidad, todo: bool) {
        if self.v.clan_mundo.is_some() {
            self.pedir_cantidad(que, todo);
        }
    }

    /// Sin mirar si la ventana está abierta: mientras se dibuja, `self.v` no la tiene.
    pub(crate) fn pedir_cantidad(&mut self, que: Cantidad, todo: bool) {
        let max = self.max_cantidad(&que);
        if max <= 0 {
            return;
        }
        if max == 1 || todo {
            self.hacer_cantidad(&que, max);
            return;
        }
        self.v.cantidad = Some((que, max.to_string()));
        self.ui.foco = Some(crate::ui::id("cantidad"));
    }

    /// Lo más que se puede en el diálogo de cantidad `que`.
    pub fn max_cantidad(&self, que: &Cantidad) -> i32 {
        let de = |v: &[Item], s: u8| {
            v.get((s as usize).wrapping_sub(1))
                .map(|i| i.cantidad)
                .unwrap_or(0)
        };
        match que {
            Cantidad::Tirar(s) | Cantidad::Depositar(s) | Cantidad::MeterClan(s) => de(&self.inv, *s),
            Cantidad::SacarClan(s) => self.objeto_clan((*s as usize).wrapping_sub(1)).map_or(0, |i| i.cantidad),
            Cantidad::Retirar(s) => de(&self.banco, *s),
            Cantidad::TirarOro => self.user.oro,
        }
    }

    /// Hace lo del diálogo de cantidad `que` con `n` (ya acotado).
    pub fn hacer_cantidad(&mut self, que: &Cantidad, n: i32) {
        if n <= 0 {
            return;
        }
        let n16 = n.min(crate::cantidad_rapida::MAX_PILA as i32) as i16;
        match *que {
            Cantidad::Tirar(s) => self.enviar(C::Drop { slot: s, amount: n }),
            Cantidad::TirarOro => self.enviar(C::Drop {
                slot: self.flag_oro,
                amount: n,
            }),
            Cantidad::Depositar(s) => self.enviar(C::BankDeposit {
                slot: s,
                amount: n16,
            }),
            Cantidad::Retirar(s) => self.enviar(C::BankExtractItem {
                slot: s,
                amount: n16,
            }),
            Cantidad::MeterClan(s) => self.comando_extra(format!("CLAN METER {s} {n16}")),
            Cantidad::SacarClan(s) => self.comando_extra(format!("CLAN SACAR {s} {n16}")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::r;

    #[test]
    fn que_hace_cada_soltada() {
        use Accion as A;
        use Destino as D;
        use Origen as O;
        assert_eq!(
            accion(O::Inventario(0), Some(D::Inventario(4)), true),
            A::MoverInventario(0, 4)
        );
        assert_eq!(
            accion(O::Inventario(3), Some(D::Inventario(3)), true),
            A::Nada
        );
        assert_eq!(
            accion(O::Inventario(3), Some(D::Boveda(10)), true),
            A::Depositar(3)
        );
        assert_eq!(
            accion(O::Boveda(7), Some(D::Inventario(0)), false),
            A::Retirar(7)
        );
        assert_eq!(
            accion(O::Boveda(7), Some(D::Boveda(39)), false),
            A::MoverBoveda(7, 39)
        );
        assert_eq!(
            accion(O::Inventario(1), Some(D::Atajo(2)), true),
            A::Atajo(2)
        );
        assert_eq!(accion(O::Inventario(1), Some(D::Atajo(2)), false), A::Nada);
        assert_eq!(accion(O::Boveda(1), Some(D::Atajo(2)), false), A::Nada);
        assert_eq!(accion(O::Hechizo(1), Some(D::Atajo(0)), true), A::Atajo(0));
        assert_eq!(accion(O::Hechizo(1), Some(D::Inventario(0)), true), A::Nada);
        assert_eq!(accion(O::Inventario(1), None, true), A::Nada);
        // D-439: entre el inventario y las ranuras de equipo, con las casillas del servidor.
        assert_eq!(
            accion(O::Inventario(30), Some(D::Equipo(0)), true),
            A::MoverRanura(31, 37)
        );
        assert_eq!(
            accion(O::Equipo(6), Some(D::Inventario(0)), false),
            A::MoverRanura(43, 1)
        );
        assert_eq!(accion(O::Equipo(1), Some(D::Equipo(2)), false), A::Nada);
        assert_eq!(accion(O::Equipo(1), Some(D::Boveda(2)), false), A::Nada);
        // C-237: con la bóveda del clan.
        assert_eq!(accion(O::Inventario(3), Some(D::Clan(8)), true), A::MeterClan(3));
        assert_eq!(accion(O::Clan(8), Some(D::Inventario(3)), false), A::SacarClan(8));
        assert_eq!(accion(O::Clan(8), Some(D::Clan(2)), false), A::MoverClan(8, 2));
        assert_eq!(accion(O::Clan(8), Some(D::Boveda(2)), false), A::Nada);
    }

    #[test]
    fn la_ventana_de_arriba_tapa_lo_de_abajo() {
        let inv = r(600.0, 140.0, 32.0, 32.0);
        let boveda = r(610.0, 150.0, 32.0, 32.0);
        let ventana = r(500.0, 100.0, 200.0, 200.0);
        let m = vec2(615.0, 155.0);
        // La casilla del HUD se anotó antes de la ventana (zonas = 0) y la ventana la tapa.
        let d = [(inv, Destino::Inventario(0), 0)];
        assert_eq!(buscar_destino(&d, &[ventana], m), None);
        assert_eq!(buscar_destino(&d, &[], m), Some(Destino::Inventario(0)));
        // La de la ventana se anotó después de su zona: gana.
        let d = [
            (inv, Destino::Inventario(0), 0),
            (boveda, Destino::Boveda(3), 1),
        ];
        assert_eq!(buscar_destino(&d, &[ventana], m), Some(Destino::Boveda(3)));
        // Afuera de todo, nada.
        assert_eq!(buscar_destino(&d, &[ventana], vec2(10.0, 10.0)), None);
    }

    #[test]
    fn grillas_enteras_a_la_vista() {
        // La bóveda (40) en el panel de la lista vieja (166×264): 5×8 de 33.
        let area = r(0.0, 0.0, 166.0, 264.0);
        let (c, cols) = celdas_grilla(area, MAX_BANCO, 33.0);
        assert_eq!((cols, c.len()), (5, MAX_BANCO));
        assert_eq!(celdas_grilla(area, 25, 33.0).1, 5);
        assert!(c.iter().all(|x| x.w >= 32.0
            && x.x >= area.x
            && x.y >= area.y
            && x.x + x.w <= area.x + area.w
            && x.y + x.h <= area.y + area.h));
        // El inventario, de cualquier tamaño, entra entero y sin pisarse.
        for n in [MAX_INVENTARIO, 30, 36, 49, 60] {
            let (c, _) = celdas_grilla(area, n, 33.0);
            assert_eq!(c.len(), n);
            for (i, x) in c.iter().enumerate() {
                assert!(
                    x.x + x.w <= area.x + area.w + 0.01 && x.y + x.h <= area.y + area.h + 0.01,
                    "{n}: {x:?}"
                );
                for y in &c[i + 1..] {
                    let pisa =
                        x.x < y.x + y.w && y.x < x.x + x.w && x.y < y.y + y.h && y.y < x.y + x.h;
                    assert!(!pisa, "{n}: {x:?} {y:?}");
                }
            }
        }
        assert!(celdas_grilla(area, 0, 33.0).0.is_empty());
    }

    #[test]
    fn intercambiar_sigue_a_la_elegida() {
        let mut v = vec![1, 2, 3, 4];
        assert_eq!(intercambiar(&mut v, 0, 3, Some(0)), Some(3));
        assert_eq!(v, vec![4, 2, 3, 1]);
        assert_eq!(intercambiar(&mut v, 0, 3, Some(3)), Some(0));
        assert_eq!(intercambiar(&mut v, 0, 3, Some(1)), Some(1));
        // Fuera de rango no cambia nada.
        assert_eq!(intercambiar(&mut v, 0, 9, None), None);
        assert_eq!(v, vec![4, 2, 3, 1]);
    }
}
