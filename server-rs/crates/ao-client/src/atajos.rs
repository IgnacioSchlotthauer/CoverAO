//! Barra de atajos de las teclas 1 a 0 (agregado de CoverAO, como la del cliente de referencia
//! Argentum Online 2.0: `HotkeyList`, `DoHotKey` en `modBindKeys.bas`, `SetHotkey` en
//! `ModGameplayUI.bas`).
//!
//! - Diez cuadros (dos filas de cinco, sin números: son sólo lugares para poner cosas) en la
//!   esquina de abajo a la derecha de la vista del mundo. Se llenan **arrastrando** un objeto del inventario
//!   o un hechizo de la lista, o con **Shift + número** (lo elegido en la pestaña abierta).
//!   Clic derecho en un cuadro lo vacía.
//! - Apretar el número (o hacer clic en el cuadro) usa el atajo. Como en AO 2.0, el objeto se
//!   recuerda por su número de objeto (`ObjIndex`) y la última casilla conocida: si se mueve de
//!   casilla, se sigue encontrando. El hechizo, por su número de hechizo.
//! - Qué hace un objeto: los que se equipan (armaduras, escudos, cascos, anillos, flechas,
//!   nudillos) se equipan o desequipan; un arma se equipa y, ya equipada, se usa (las
//!   herramientas y los arcos piden el objetivo, `UseInvItem`, InvUsuario.bas:1013-1068); el
//!   resto se usa con el mismo intervalo que la tecla Usar (450 ms). Un hechizo se prepara igual
//!   que con *Lanzar*.
//! - Los atajos se guardan en `coverao.toml`, por personaje (`[[atajos.<nombre>]]`).
//! - No pisan nada: los números no tenían uso en el cliente viejo (Alt + número sigue lanzando
//!   el hechizo de esa posición), y si un número está asignado a una acción o a un macro en
//!   Opciones → Teclas, gana esa asignación.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use crate::app::*;
use crate::clasica::rgb;
use crate::ui::{self, r, R};

/// Cantidad de atajos (teclas 1..9 y 0).
pub const NUM_ATAJOS: usize = 10;
/// Teclas de los atajos, en orden.
pub const TECLAS: [KeyCode; NUM_ATAJOS] = [
    KeyCode::Key1,
    KeyCode::Key2,
    KeyCode::Key3,
    KeyCode::Key4,
    KeyCode::Key5,
    KeyCode::Key6,
    KeyCode::Key7,
    KeyCode::Key8,
    KeyCode::Key9,
    KeyCode::Key0,
];
/// Nombre de la tecla de cada cuadro (para los mensajes y la ayuda; no se dibuja).
pub const ETIQUETAS: [&str; NUM_ATAJOS] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

pub const VACIO: u8 = 0;
pub const OBJETO: u8 = 1;
pub const HECHIZO: u8 = 2;

/// Lado de un cuadro y separación.
const LADO: f32 = 32.0;
const PASO: f32 = 35.0;
/// Intervalo de usar un objeto (`INT_USEITEMU` del cliente viejo).
const INT_USAR: f64 = 0.45;
/// Gráfico del pergamino que usan los macros de hechizo.
const GRH_HECHIZO: i32 = 609;

// `eOBJType` (Declares.bas) de lo que se equipa.
const OT_WEAPON: u8 = 2;
const OT_ARMADURA: u8 = 3;
const OT_ESCUDO: u8 = 16;
const OT_CASCO: u8 = 17;
const OT_ANILLO: u8 = 18;
const OT_FLECHAS: u8 = 32;
const OT_NUDILLOS: u8 = 46;
const OT_ANILLOS: u8 = 47;

/// Un atajo.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Atajo {
    /// [`VACIO`], [`OBJETO`] o [`HECHIZO`].
    pub tipo: u8,
    /// Número de objeto (`ObjIndex`) o de hechizo.
    pub indice: i16,
    /// Última casilla del inventario o posición en la lista de hechizos donde estaba (1..).
    pub casilla: u8,
    /// Nombre (para la ayuda cuando ya no está).
    pub nombre: String,
    /// Gráfico del objeto (para dibujarlo apagado cuando ya no está).
    pub grh: i16,
}

/// Lo que hace un atajo de objeto con el objeto `it`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccionObjeto {
    Equipar,
    Usar,
}

pub fn accion_objeto(it: &Item) -> AccionObjeto {
    match it.tipo {
        OT_ARMADURA | OT_ESCUDO | OT_CASCO | OT_ANILLO | OT_FLECHAS | OT_NUDILLOS | OT_ANILLOS => {
            AccionObjeto::Equipar
        }
        OT_WEAPON if !it.equipado => AccionObjeto::Equipar,
        _ => AccionObjeto::Usar,
    }
}

/// Casilla (0..) del inventario con el objeto `obj`: la última conocida (`ultima`, 1..) si
/// todavía lo tiene, si no la primera que lo tenga.
pub fn buscar_objeto(inv: &[Item], obj: i16, ultima: u8) -> Option<usize> {
    let tiene = |i: usize| {
        inv.get(i)
            .is_some_and(|it| it.obj == obj && obj > 0 && it.cantidad > 0)
    };
    let u = (ultima as usize).wrapping_sub(1);
    if tiene(u) {
        return Some(u);
    }
    (0..inv.len()).find(|&i| tiene(i))
}

/// Posición (0..) del hechizo número `n` en la lista: la última conocida si sigue ahí, si no
/// donde esté.
pub fn buscar_hechizo(hechizos: &[(i16, String)], n: i16, ultima: u8) -> Option<usize> {
    let es = |i: usize| hechizos.get(i).is_some_and(|h| h.0 == n && n > 0);
    let u = (ultima as usize).wrapping_sub(1);
    if es(u) {
        return Some(u);
    }
    (0..hechizos.len()).find(|&i| es(i))
}

/// Cantidad total del objeto `obj` en el inventario.
pub fn cantidad_total(inv: &[Item], obj: i16) -> i64 {
    inv.iter()
        .filter(|it| it.obj == obj && obj > 0)
        .map(|it| it.cantidad.max(0) as i64)
        .sum()
}

/// Cuadros por fila: la barra son dos filas de cinco (1 a 5 arriba, 6 a 0 abajo).
const POR_FILA: usize = 5;
/// Margen con el borde de la vista.
const MARGEN: f32 = 4.0;

/// Rectángulo del cuadro `i` en la vista `v`: un bloque de 2×5 en la esquina de abajo a la
/// derecha de la vista del mundo, al lado del inventario y de los hechizos de donde se
/// arrastran (C-004). Antes era una fila centrada que tapaba el medio de la pantalla.
pub fn cuadro_en(v: R, i: usize) -> R {
    let filas = NUM_ATAJOS.div_ceil(POR_FILA);
    let ancho = PASO * POR_FILA as f32 - (PASO - LADO);
    let alto = PASO * filas as f32 - (PASO - LADO);
    let x0 = (v.x + v.w - ancho - MARGEN).round();
    let y0 = (v.y + v.h - alto - MARGEN).round();
    let (fila, col) = (i / POR_FILA, i % POR_FILA);
    r(x0 + col as f32 * PASO, y0 + fila as f32 * PASO, LADO, LADO)
}

/// Lo que se arrastra (desde el inventario, la bóveda o la lista de hechizos), dónde empezó y,
/// si se puede soltar en la barra, su atajo (C-198: antes sólo se arrastraban atajos).
#[derive(Debug, Clone)]
pub struct Arrastre {
    pub atajo: Option<Atajo>,
    pub origen: crate::arrastre::Origen,
    /// Gráfico que se dibuja bajo el mouse.
    pub grh: i32,
    pub desde: Vec2,
}

impl Arrastre {
    /// ¿Ya se movió lo suficiente para que sea arrastrar (y no un clic)?
    pub fn movido(&self, mouse: Vec2) -> bool {
        (self.desde - mouse).length() > 4.0
    }
}

/// Clave de los atajos de un personaje en `coverao.toml`.
pub fn clave_pj(nombre: &str) -> String {
    nombre.trim().to_lowercase()
}

impl App {
    /// Atajos del personaje que está jugando (siempre [`NUM_ATAJOS`]).
    pub fn atajos(&self) -> Vec<Atajo> {
        let mut v = self
            .cfg
            .atajos
            .get(&clave_pj(&self.user.nombre))
            .cloned()
            .unwrap_or_default();
        v.resize(NUM_ATAJOS, Atajo::default());
        v
    }

    /// Pone el atajo `i` del personaje y guarda la configuración.
    pub fn asignar_atajo(&mut self, i: usize, a: Atajo) {
        if i >= NUM_ATAJOS || self.user.nombre.trim().is_empty() {
            return;
        }
        let mut v = self.atajos();
        v[i] = a;
        let clave = clave_pj(&self.user.nombre);
        if v.iter().all(|a| a.tipo == VACIO) {
            self.cfg.atajos.remove(&clave);
        } else {
            self.cfg.atajos.insert(clave, v);
        }
        self.guardar_config();
    }

    /// Atajo con el objeto de la casilla `s` (0..) del inventario.
    pub fn atajo_de_objeto(&self, s: usize) -> Option<Atajo> {
        let it = self.inv.get(s).filter(|it| !it.vacio() && it.obj > 0)?;
        Some(Atajo {
            tipo: OBJETO,
            indice: it.obj,
            casilla: s as u8 + 1,
            nombre: it.nombre.clone(),
            grh: it.grh,
        })
    }

    /// Atajo con el hechizo de la posición `s` (0..) de la lista.
    pub fn atajo_de_hechizo(&self, s: usize) -> Option<Atajo> {
        let h = self.hechizos.get(s).filter(|h| h.0 > 0)?;
        Some(Atajo {
            tipo: HECHIZO,
            indice: h.0,
            casilla: s as u8 + 1,
            nombre: h.1.clone(),
            grh: 0,
        })
    }

    /// ¿La tecla `k` está tomada por una acción o un macro (Opciones → Teclas)?
    fn tecla_ocupada(&self, k: KeyCode) -> bool {
        if self.macro_en(k).is_some() {
            return true;
        }
        let Some(nombre) = crate::teclas::tecla_a_nombre(k) else {
            return false;
        };
        let mut t = self.cfg.teclas.clone();
        let ocupada = crate::ventanas::teclas_editables(&mut t)
            .iter()
            .any(|(_, v)| v.trim().eq_ignore_ascii_case(nombre));
        ocupada
    }

    /// Teclas 1..0 en el juego: usar el atajo; con Shift, asignarle lo elegido.
    pub fn teclado_atajos(&mut self) {
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        let ctrl = is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl);
        if alt || ctrl {
            return;
        }
        // C-262: con las pociones en Shift, apretar un atajo lo usa; no lo cambia.
        let shift = self.shift_libre();
        for (i, k) in TECLAS.iter().enumerate() {
            if !is_key_pressed(*k) || self.tecla_ocupada(*k) {
                continue;
            }
            if shift {
                self.asignar_elegido(i);
            } else {
                self.usar_atajo(i);
            }
        }
    }

    /// Shift + número: el hechizo elegido (con la pestaña de hechizos abierta) o el objeto
    /// elegido del inventario.
    fn asignar_elegido(&mut self, i: usize) {
        let a = if self.pestana_inv == 1 {
            self.hech_sel.and_then(|s| self.atajo_de_hechizo(s))
        } else {
            self.inv_sel.and_then(|s| self.atajo_de_objeto(s))
        };
        match a {
            Some(a) => {
                let t = format!("Atajo {}: {}", ETIQUETAS[i], a.nombre);
                self.asignar_atajo(i, a);
                self.consola(t, rgb(0, 200, 200), false, false, Canal::Chat);
            }
            None => {
                let que = if self.pestana_inv == 1 {
                    "un hechizo de la lista"
                } else {
                    "un objeto del inventario"
                };
                self.consola(
                    format!(
                        "Para asignar el atajo {} elegí primero {que}.",
                        ETIQUETAS[i]
                    ),
                    rgb(0, 200, 200),
                    false,
                    false,
                    Canal::Chat,
                );
            }
        }
    }

    /// Usa el atajo `i`.
    pub fn usar_atajo(&mut self, i: usize) {
        let Some(a) = self.atajos().get(i).cloned() else {
            return;
        };
        match a.tipo {
            OBJETO => {
                // D-439: también en las ranuras de equipo (casillas 37..=43).
                let todo = self.todo_inv();
                let Some(s) = buscar_objeto(&todo, a.indice, a.casilla) else {
                    self.consola_fuente(format!("No tenés {}.", a.nombre), 3, Canal::Chat);
                    return;
                };
                self.recordar_casilla(i, crate::equipo::slot_de_indice(s));
                let it = todo[s].clone();
                let slot = crate::equipo::slot_de_indice(s);
                match accion_objeto(&it) {
                    AccionObjeto::Equipar => {
                        if self.user.muerto() {
                            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
                        } else {
                            self.enviar(C::EquipItem { item_slot: slot });
                        }
                    }
                    AccionObjeto::Usar => {
                        let t = get_time();
                        if t >= self.iv.usar {
                            self.iv.usar = t + INT_USAR;
                            self.enviar(C::UseItem { slot });
                        }
                    }
                }
            }
            HECHIZO => {
                let Some(s) = buscar_hechizo(&self.hechizos, a.indice, a.casilla) else {
                    self.consola_fuente(
                        format!("No sabés el hechizo {}.", a.nombre),
                        3,
                        Canal::Chat,
                    );
                    return;
                };
                self.recordar_casilla(i, s as u8 + 1);
                self.lanzar_hechizo_n(s);
            }
            _ => {}
        }
    }

    /// Actualiza la última casilla conocida del atajo `i` (sin guardar en disco: se guarda con
    /// el próximo cambio).
    fn recordar_casilla(&mut self, i: usize, casilla: u8) {
        let clave = clave_pj(&self.user.nombre);
        if let Some(a) = self.cfg.atajos.get_mut(&clave).and_then(|v| v.get_mut(i)) {
            a.casilla = casilla;
        }
    }

    /// Empieza a arrastrar un hechizo a la barra (al apretar el botón sobre él).
    pub fn empezar_arrastre(&mut self, a: Option<Atajo>) {
        if let Some(atajo) = a {
            if self.cfg.juego.barra_atajos {
                let origen =
                    crate::arrastre::Origen::Hechizo(atajo.casilla.saturating_sub(1) as usize);
                self.arrastre = Some(Arrastre {
                    atajo: Some(atajo),
                    origen,
                    grh: GRH_HECHIZO,
                    desde: self.ui.mouse,
                });
            }
        }
    }

    /// C-248: pasa al conjunto de atajos `n` (desde 1), si la cuenta los tiene (D-550).
    fn elegir_conjunto(&mut self, n: u8) {
        if n == self.cfg.conjunto || !(1..=self.beneficios.atajos).contains(&n) {
            return;
        }
        self.cfg.usar_conjunto(n);
        self.guardar_config();
        self.consola(format!("Atajos: conjunto {n}."), rgb(0, 200, 200), false, false, Canal::Chat);
    }

    /// La tecla "Otros atajos": al conjunto siguiente.
    pub fn pasar_de_conjunto(&mut self) {
        if self.beneficios.atajos > 1 {
            self.elegir_conjunto(self.cfg.conjunto % self.beneficios.atajos + 1);
        } else {
            self.consola_fuente("Los conjuntos de atajos se compran en la tienda.", 3, Canal::Chat);
        }
    }

    /// Los números de los conjuntos, a la izquierda de la barra.
    fn dibujar_conjuntos(&mut self) {
        let n = self.beneficios.atajos;
        if n < 2 {
            return;
        }
        let (primero, ultimo) = (self.cuadro_atajo(0), self.cuadro_atajo(NUM_ATAJOS - 1));
        let paso = (ultimo.y + ultimo.h - primero.y) / n as f32;
        for i in 1..=n {
            let c = r(primero.x - 19.0, primero.y + (i - 1) as f32 * paso, 16.0, paso - 2.0);
            let (en_uso, sobre) = (self.cfg.conjunto == i, c.contiene(self.ui.mouse));
            self.ui.rect(c, Color::new(0.0, 0.0, 0.0, if en_uso { 0.75 } else { 0.40 }));
            self.ui.borde(c, if en_uso { rgb(240, 200, 90) } else { Color::new(0.75, 0.68, 0.5, if sobre { 0.9 } else { 0.4 }) });
            let col = if en_uso { rgb(240, 200, 90) } else { Color::new(0.9, 0.85, 0.75, 0.8) };
            self.ui.texto_caja(&i.to_string(), c, ui::Alin::Centro, 11.0, col, true, ui::Trazo::Contorno);
            self.ui.ayuda_si(c, &format!("Conjunto de atajos {i}: cambia esta barra y los macros. También con la tecla \"Otros atajos\" de Opciones."));
            if sobre && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                self.elegir_conjunto(i);
            }
        }
    }

    /// Rectángulo del cuadro `i` de la barra.
    pub fn cuadro_atajo(&self, i: usize) -> R {
        cuadro_en(self.vista(), i)
    }

    /// Dibuja la barra de atajos y atiende sus clics y lo que se suelta encima.
    pub fn dibujar_barra_atajos(&mut self) {
        if !self.cfg.juego.barra_atajos || self.user.nombre.is_empty() {
            return;
        }
        self.dibujar_conjuntos();
        let atajos = self.atajos();
        let arrastrando = self
            .arrastre
            .as_ref()
            .is_some_and(|a| a.movido(self.ui.mouse) && a.atajo.is_some());
        for (i, a) in atajos.iter().enumerate() {
            let c = self.cuadro_atajo(i);
            self.destino_arrastre(c, crate::arrastre::Destino::Atajo(i));
            let sobre = c.contiene(self.ui.mouse);
            let fondo = if a.tipo == VACIO { 0.25 } else { 0.55 };
            self.ui.rect(c, Color::new(0.0, 0.0, 0.0, fondo));
            let borde = if arrastrando && sobre {
                rgb(120, 255, 120)
            } else if sobre {
                rgb(240, 200, 90)
            } else {
                Color::new(0.75, 0.68, 0.5, if a.tipo == VACIO { 0.35 } else { 0.8 })
            };
            self.ui.borde(c, borde);
            let mut ayuda = format!("Atajo {} (tecla {}): ", i + 1, ETIQUETAS[i]);
            match a.tipo {
                OBJETO => {
                    let todo = self.todo_inv();
                    let hay = buscar_objeto(&todo, a.indice, a.casilla);
                    let grh = hay.map(|s| todo[s].grh).unwrap_or(a.grh) as i32;
                    let col = if hay.is_some() {
                        WHITE
                    } else {
                        Color::new(1.0, 1.0, 1.0, 0.35)
                    };
                    if grh > 0 {
                        self.grh_ui(grh, c.x, c.y, LADO, LADO, col);
                    }
                    let n = cantidad_total(&todo, a.indice);
                    if n > 1 {
                        let t = if n > 9999 {
                            format!("{}k", n / 1000)
                        } else {
                            n.to_string()
                        };
                        self.ui.texto_caja(
                            &t,
                            r(c.x, c.y + 22.0, c.w - 1.0, 10.0),
                            ui::Alin::Der,
                            8.0,
                            WHITE,
                            true,
                            ui::Trazo::Contorno,
                        );
                    }
                    if hay.is_some_and(|s| todo[s].equipado) {
                        self.ui
                            .texto_contorno("+", c.x + 23.0, c.y, 11.0, rgb(255, 0, 0), true);
                    }
                    ayuda.push_str(&a.nombre);
                    if hay.is_none() {
                        ayuda.push_str(" (no lo tenés)");
                    }
                }
                HECHIZO => {
                    let hay = buscar_hechizo(&self.hechizos, a.indice, a.casilla).is_some();
                    let col = if hay {
                        WHITE
                    } else {
                        Color::new(1.0, 1.0, 1.0, 0.35)
                    };
                    self.grh_ui(GRH_HECHIZO, c.x, c.y, LADO, LADO, col);
                    let corto: String = a.nombre.chars().take(6).collect();
                    self.ui.texto_caja(
                        &corto,
                        r(c.x, c.y + 22.0, c.w, 10.0),
                        ui::Alin::Centro,
                        7.0,
                        rgb(200, 220, 255),
                        true,
                        ui::Trazo::Contorno,
                    );
                    ayuda.push_str(&format!("hechizo {}", a.nombre));
                    if !hay {
                        ayuda.push_str(" (no lo sabés)");
                    }
                }
                _ => ayuda.push_str(
                    "vacío. Arrastrá un objeto o un hechizo, o elegilo y apretá Shift + número.",
                ),
            }
            if a.tipo != VACIO {
                ayuda.push_str("\nClic: usar. Clic derecho: quitar.");
            }
            if !arrastrando {
                self.ui.ayuda_si(c, &ayuda);
            }
            if sobre && !self.ui.click_usado && !arrastrando {
                if self.ui.click {
                    self.ui.click_usado = true;
                    self.usar_atajo(i);
                } else if self.ui.click_der {
                    self.ui.click_usado = true;
                    if a.tipo != VACIO {
                        self.asignar_atajo(i, Atajo::default());
                    }
                }
            }
        }
        // Lo que se arrastra se dibuja y se suelta en `App::soltar_arrastre` (C-198), después
        // de las ventanas: también se suelta en el inventario y en la bóveda.
    }

    /// Suelta un atajo arrastrado sobre el cuadro `i` de la barra.
    pub fn soltar_en_atajo(&mut self, i: usize, atajo: Atajo) {
        if i >= NUM_ATAJOS {
            return;
        }
        let t = format!("Atajo {}: {}", ETIQUETAS[i], atajo.nombre);
        self.asignar_atajo(i, atajo);
        self.consola(t, rgb(0, 200, 200), false, false, Canal::Chat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(obj: i16, tipo: u8, cantidad: i32, equipado: bool) -> Item {
        Item {
            obj,
            nombre: format!("obj {obj}"),
            cantidad,
            tipo,
            equipado,
            ..Default::default()
        }
    }

    #[test]
    fn que_hace_cada_objeto() {
        assert_eq!(accion_objeto(&item(38, 11, 5, false)), AccionObjeto::Usar);
        assert_eq!(
            accion_objeto(&item(1, OT_ARMADURA, 1, false)),
            AccionObjeto::Equipar
        );
        assert_eq!(
            accion_objeto(&item(1, OT_ARMADURA, 1, true)),
            AccionObjeto::Equipar
        );
        assert_eq!(
            accion_objeto(&item(1, OT_CASCO, 1, false)),
            AccionObjeto::Equipar
        );
        // Arma: se equipa y, puesta, se usa (herramientas, arcos).
        assert_eq!(
            accion_objeto(&item(1, OT_WEAPON, 1, false)),
            AccionObjeto::Equipar
        );
        assert_eq!(
            accion_objeto(&item(1, OT_WEAPON, 1, true)),
            AccionObjeto::Usar
        );
    }

    #[test]
    fn busca_el_objeto_aunque_se_mueva() {
        let mut inv = vec![Item::default(); 25];
        inv[4] = item(38, 11, 10, false);
        inv[9] = item(38, 11, 3, false);
        // La última casilla conocida todavía lo tiene.
        assert_eq!(buscar_objeto(&inv, 38, 10), Some(9));
        // Se movió: la primera que lo tenga.
        assert_eq!(buscar_objeto(&inv, 38, 1), Some(4));
        assert_eq!(buscar_objeto(&inv, 39, 1), None);
        assert_eq!(buscar_objeto(&inv, 0, 1), None);
        assert_eq!(cantidad_total(&inv, 38), 13);
        // Casilla 0 (nunca se supo) no rompe.
        assert_eq!(buscar_objeto(&inv, 38, 0), Some(4));
    }

    #[test]
    fn busca_el_hechizo() {
        let h = vec![
            (0, String::new()),
            (10, "Curar".to_string()),
            (24, "Misil".to_string()),
        ];
        assert_eq!(buscar_hechizo(&h, 24, 3), Some(2));
        assert_eq!(buscar_hechizo(&h, 24, 1), Some(2));
        assert_eq!(buscar_hechizo(&h, 10, 0), Some(1));
        assert_eq!(buscar_hechizo(&h, 0, 1), None);
        assert_eq!(buscar_hechizo(&h, 99, 1), None);
    }

    #[test]
    fn barra_en_la_esquina() {
        let v = crate::hud::VISTA_CLASICA;
        let c: Vec<R> = (0..NUM_ATAJOS).map(|i| cuadro_en(v, i)).collect();
        // Dentro de la vista, pegada abajo a la derecha, y en la mitad derecha (no centrada).
        for q in &c {
            assert!(q.x >= v.x && q.x + q.w <= v.x + v.w && q.y >= v.y && q.y + q.h <= v.y + v.h);
            assert!(q.x > v.x + v.w / 2.0);
        }
        assert_eq!(c[9].x + c[9].w, v.x + v.w - MARGEN);
        assert_eq!(c[9].y + c[9].h, v.y + v.h - MARGEN);
        // 1..5 arriba, 6..0 abajo, en orden y sin superponerse.
        assert_eq!(c[0].y, c[4].y);
        assert_eq!(c[5].x, c[0].x);
        assert!(c[5].y > c[0].y + LADO);
        for i in 0..NUM_ATAJOS {
            for j in i + 1..NUM_ATAJOS {
                let (a, b) = (c[i], c[j]);
                assert!(
                    a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y
                );
            }
        }
    }

    #[test]
    fn se_guardan_en_el_toml() {
        let mut c = crate::config::Config::default();
        let mut v = vec![Atajo::default(); NUM_ATAJOS];
        v[0] = Atajo {
            tipo: OBJETO,
            indice: 38,
            casilla: 3,
            nombre: "Poción Roja".into(),
            grh: 542,
        };
        v[9] = Atajo {
            tipo: HECHIZO,
            indice: 24,
            casilla: 1,
            nombre: "Misil".into(),
            grh: 0,
        };
        c.atajos.insert(clave_pj("Juan Perez"), v.clone());
        let t = toml::to_string(&c).unwrap();
        let c2: crate::config::Config = toml::from_str(&t).unwrap();
        assert_eq!(c2.atajos.get("juan perez"), Some(&v));
        // Un archivo sin atajos se sigue leyendo.
        let c3: crate::config::Config = toml::from_str("version = 2\n").unwrap();
        assert!(c3.atajos.is_empty());
        assert!(c3.juego.barra_atajos);
    }
}
