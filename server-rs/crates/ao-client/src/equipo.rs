//! D-439: inventario 6×6 y ranuras de equipo fuera del inventario (P-01, P-02).
//!
//! Pedido del dueño: "Me gustaría que el inventario sea más grande de 6x6, también que tenga
//! aparte de eso, secciones de cosas básicas que no ocupen inventario, por ejemplo equipación,
//! barca, montura y runa. Son 4 espacios para equipación y 1 para cada uno de los otros 3,
//! cuando se equipa algo de ese estilo se reemplaza por lo que está y lo que estaba va al
//! inventario."
//!
//! El servidor dice al entrar cuántas casillas hay (25 o 36) y si están las ranuras
//! ([`ao_protocol::PaqueteExtra::DisposicionInventario`]); sin ese paquete (servidor viejo o con
//! las opciones apagadas) queda todo como antes: 5×5 sin ranuras. Las ranuras son las casillas
//! 37..=43 del servidor y se manejan con los paquetes de siempre: `EquipItem` (doble clic o clic
//! derecho: equipar, o desequipar desde la ranura), `UseItem` (barca, montura, runa) y
//! `MoverObjeto` (arrastrar entre el inventario y una ranura).

use ao_protocol::extra::lugar_objeto;
use ao_protocol::{ClientPacket as C, PaqueteExtraCliente};
use macroquad::prelude::*;

use crate::app::*;
use crate::arrastre::{Destino, Origen};
use crate::ui::{self, r, R};

/// Nombre de cada ranura (en orden: casillas 37..=43).
pub const NOMBRES_RANURAS: [&str; NUM_RANURAS] = [
    "Arma", "Armadura", "Casco", "Escudo", "Barca", "Montura", "Runa",
];
/// Abreviatura que se ve en la ranura vacía.
const SIGLAS: [&str; NUM_RANURAS] = ["ARM", "CUE", "CAS", "ESC", "BAR", "MON", "RUN"];

/// ObjType de la barca, la montura y la runa (se usan desde la ranura).
const OT_BARCOS: u8 = 31;
const OT_RUNA: u8 = 38;
const OT_MONTURAS: u8 = 44;

/// Columnas de la grilla del inventario: 6 con 36 casillas, 5 con 25.
pub fn columnas(casillas: usize) -> usize {
    if casillas > MAX_INVENTARIO {
        6
    } else {
        5
    }
}

/// Casilla `i` (0..) de una grilla cuadrada de `cols` × `cols` dentro de `a` (centrada a lo
/// ancho).
pub fn celda(a: R, cols: usize, i: usize) -> R {
    let lado = (a.w.min(a.h) / cols as f32).floor();
    let x0 = a.x + ((a.w - lado * cols as f32) / 2.0).floor();
    r(
        x0 + (i % cols) as f32 * lado,
        a.y + (i / cols) as f32 * lado,
        lado,
        lado,
    )
}

/// C-268: en qué lugar de la fila se ve cada ranura (arma, armadura, casco, escudo, barca, montura y runa): gorro o casco,
/// escudo, túnica o armadura, arma, y después las otras tres.
const LUGAR: [usize; NUM_RANURAS] = [3, 2, 0, 1, 4, 5, 6];

/// Las 7 ranuras en fila dentro de `a`, con `hueco` entre ellas (cuadradas, centradas). La `k` es la casilla 37 + `k`.
pub fn ranuras_en_fila(a: R, hueco: f32) -> Vec<R> {
    let n = NUM_RANURAS as f32;
    let lado = ((a.w - hueco * (n - 1.0)) / n).min(a.h).floor();
    let ancho = lado * n + hueco * (n - 1.0);
    let x0 = (a.x + (a.w - ancho) / 2.0).floor();
    LUGAR
        .iter()
        .map(|&i| r(x0 + i as f32 * (lado + hueco), a.y, lado, lado))
        .collect()
}

/// La casilla del servidor (1..) del índice `i` de [`App::todo_inv`].
pub fn slot_de_indice(i: usize) -> u8 {
    i as u8 + 1
}

/// Casilla del servidor que usa el macro de trabajo (C-245). En el VB6 es la elegida del inventario; con
/// las ranuras de equipo la herramienta equipada está en la del arma, así que vale esa cuando no hay
/// nada elegido, la elegida quedó vacía al equipar o tiene otra arma (sin equipar no sirve).
pub fn casilla_de_trabajo(inv: &[Item], equipo: &[Item], inv_sel: Option<usize>, ranura_sel: Option<usize>) -> Option<u8> {
    const OT_ARMA: u8 = 2;
    let elegida = inv_sel.and_then(|s| inv.get(s).map(|i| (s, i)));
    match elegida {
        Some((s, i)) if !i.vacio() && (i.tipo != OT_ARMA || equipo.is_empty()) => return Some(slot_de_indice(s)),
        // Sin ranuras, como en el VB6.
        Some((s, _)) if equipo.is_empty() => return Some(slot_de_indice(s)),
        _ => {}
    }
    let llena = |k: &usize| equipo.get(*k).is_some_and(|i| !i.vacio());
    if elegida.is_none() {
        if let Some(k) = ranura_sel.filter(llena) {
            return Some(PRIMERA_RANURA + k as u8);
        }
    }
    Some(0).filter(llena).map(|k| PRIMERA_RANURA + k as u8)
}

/// Qué hacer con la herramienta recién equipada (P-259: "no sé con qué tecla minar"), con las teclas de cada uno.
pub fn como_se_trabaja(herramienta: &str, usar: &str, seguir: &str) -> Option<String> {
    let donde = match herramienta {
        n if n.starts_with("Piquete") => "el yacimiento",
        n if n.starts_with("Hacha de Leñador") => "un árbol",
        n if n.starts_with("Caña de Pesca") || n.starts_with("Red de Pesca") => "el agua",
        _ => return None,
    };
    Some(format!("Para trabajar: apretá {usar} y hacé clic en {donde}, a tu lado. Con {seguir} seguís solo."))
}

impl App {
    /// Avisa cómo se trabaja al equipar una herramienta que no estaba puesta.
    pub fn ayuda_herramienta(&mut self, antes: &Item, slot: u8) {
        let con_equipo = self.con_equipo;
        // Con ranuras, el servidor la marca primero en su casilla y después la pasa a la ranura: cuenta la segunda.
        let puesta = |i: &Item| if con_equipo { slot >= PRIMERA_RANURA } else { i.equipado };
        let t = &self.cfg.teclas;
        let (usar, seguir) = (t.usar.clone(), t.macro_trabajo.clone());
        let Some(it) = self.casilla_mut(slot) else { return };
        if it.obj == 0 || !puesta(it) || (antes.obj == it.obj && puesta(antes)) {
            return;
        }
        if let Some(m) = como_se_trabaja(&it.nombre, &usar, &seguir) {
            self.aviso(m);
        }
    }

    /// La casilla `slot` (1.. como el servidor): inventario o ranura de equipo.
    pub fn casilla_mut(&mut self, slot: u8) -> Option<&mut Item> {
        if slot >= PRIMERA_RANURA {
            return self.equipo.get_mut((slot - PRIMERA_RANURA) as usize);
        }
        self.inv.get_mut((slot as usize).wrapping_sub(1))
    }

    /// D-439: el servidor dice cómo es el inventario de esta conexión.
    pub fn disposicion_inventario(&mut self, casillas: u8, equipo: bool, flag_oro: u8) {
        let n = (casillas as usize).clamp(1, MAX_INVENTARIO_NUEVO);
        self.inv.resize(n, Item::default());
        self.equipo = vec![Item::default(); NUM_RANURAS];
        self.con_equipo = equipo;
        self.flag_oro = flag_oro;
        if self.inv_sel.is_some_and(|s| s >= n) {
            self.inv_sel = None;
        }
    }

    /// El inventario y las ranuras como las numera el servidor: el índice `i` es la casilla
    /// `i + 1` (las casillas que no tiene esta conexión, vacías). Para los atajos.
    pub fn todo_inv(&self) -> Vec<Item> {
        let mut v = self.inv.clone();
        if self.con_equipo {
            v.resize(PRIMERA_RANURA as usize - 1, Item::default());
            v.extend(self.equipo.iter().cloned());
        }
        v
    }

    /// Doble clic (o Enter) sobre la ranura `k`: desequipar (vuelve al inventario); la barca,
    /// la montura y la runa se usan, como en el inventario.
    pub fn doble_click_ranura(&mut self, k: usize) {
        let Some(it) = self.equipo.get(k).cloned() else {
            return;
        };
        if it.vacio() {
            return;
        }
        let t = get_time();
        if t < self.iv.usar {
            return;
        }
        let slot = PRIMERA_RANURA + k as u8;
        self.desactivar_macro_trabajo();
        self.iv.usar = t + 0.125;
        if matches!(it.tipo, OT_BARCOS | OT_MONTURAS | OT_RUNA) {
            if !self.user.muerto() {
                self.enviar(C::EquipItem { item_slot: slot });
            }
            self.enviar(C::UseItem { slot });
        } else if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
        } else {
            self.enviar(C::EquipItem { item_slot: slot });
        }
    }

    /// Soltar algo arrastrado entre el inventario (`i`, 0..) y la ranura `k`: el servidor
    /// equipa o desequipa (y manda las casillas como quedan).
    pub fn mover_con_ranura(&mut self, desde: u8, hasta: u8) {
        if self.v.comercio.is_some() || self.v.comercio_usu.is_some() {
            self.consola_fuente(
                "No podés cambiar el equipo mientras comerciás.",
                3,
                Canal::Chat,
            );
            return;
        }
        self.enviar_extra(PaqueteExtraCliente::MoverObjeto {
            lugar: lugar_objeto::INVENTARIO,
            desde,
            hasta,
        });
        self.son.wav_nombre("click", 0);
    }

    /// Dibuja las 7 ranuras en `celdas` con el marco de madera oscura y dorado de las ventanas
    /// clásicas: ícono, cantidad (si es más de uno), ayuda, doble clic / clic derecho y
    /// arrastrar.
    pub fn dibujar_ranuras(&mut self, celdas: &[R]) {
        let mut doble = None;
        let mut equipar = None;
        for (k, &c) in celdas.iter().enumerate().take(NUM_RANURAS) {
            let it = self.equipo[k].clone();
            // Marco: madera oscura con filete dorado.
            self.ui.rect(
                r(c.x - 1.0, c.y - 1.0, c.w + 2.0, c.h + 2.0),
                Color::from_rgba(24, 15, 8, 255),
            );
            self.ui.rect(c, Color::from_rgba(43, 29, 17, 255));
            self.ui.borde(c, Color::from_rgba(176, 138, 66, 255));
            self.ui.borde(
                r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0),
                Color::from_rgba(78, 55, 28, 255),
            );
            self.destino_arrastre(c, Destino::Equipo(k));
            self.marca_destino(c);
            if it.vacio() {
                let tam = (c.h * 0.3).clamp(6.0, 9.0);
                self.ui.texto_caja(
                    SIGLAS[k],
                    c,
                    ui::Alin::Centro,
                    tam,
                    Color::from_rgba(176, 138, 66, 110),
                    true,
                    ui::Trazo::Plano,
                );
            } else if it.grh > 0 {
                let col = if it.puede_usar {
                    WHITE
                } else {
                    Color::from_rgba(255, 110, 110, 255)
                };
                self.grh_ui(
                    it.grh as i32,
                    c.x + 1.0,
                    c.y + 1.0,
                    c.w - 2.0,
                    c.h - 2.0,
                    col,
                );
                if it.cantidad > 1 {
                    self.ui.texto_contorno(
                        &it.cantidad.to_string(),
                        c.x + 1.0,
                        c.y,
                        8.0,
                        WHITE,
                        false,
                    );
                }
                if !it.equipado && k < 4 {
                    // En la ranura sin equipar (p. ej. lo sacaron de la facción): atenuado.
                    self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.45));
                }
            }
            if c.contiene(self.ui.mouse) {
                self.ui.borde(c, Color::from_rgba(240, 200, 90, 255));
                if it.vacio() {
                    let ayuda = match k {
                        4 => "Barca: arrastrá una barca o usala para ponerla acá.".to_string(),
                        5 => "Montura: arrastrá una montura o usala para ponerla acá.".to_string(),
                        6 => "Runa: arrastrá una runa o usala para ponerla acá.".to_string(),
                        _ => format!(
                            "{}: equipá una para ponerla acá (no ocupa lugar en el inventario).",
                            NOMBRES_RANURAS[k]
                        ),
                    };
                    self.ui.ayuda_si(c, &ayuda);
                } else {
                    self.ayuda_item(&it, crate::info_objetos::Lugar::Inventario);
                }
                if !self.ui.click_usado {
                    if self.ui.click {
                        self.ui.click_usado = true;
                        if self.ui.doble_click && self.ranura_sel == Some(k) {
                            doble = Some(k);
                        }
                        self.empezar_arrastre_objeto(Origen::Equipo(k));
                        self.ranura_sel = Some(k);
                        self.inv_sel = None;
                        self.son.wav_nombre("click", 0);
                    } else if self.ui.click_der {
                        self.ui.click_usado = true;
                        self.ranura_sel = Some(k);
                        self.inv_sel = None;
                        equipar = Some(k);
                    }
                }
            }
        }
        if let Some(k) = doble {
            self.doble_click_ranura(k);
        }
        if let Some(k) = equipar {
            if !self.equipo[k].vacio() {
                if self.user.muerto() {
                    self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
                } else {
                    self.enviar(C::EquipItem {
                        item_slot: PRIMERA_RANURA + k as u8,
                    });
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grilla_6x6_y_5x5() {
        let a = r(602.0, 145.0, 160.0, 160.0);
        assert_eq!(columnas(25), 5);
        assert_eq!(columnas(36), 6);
        // 5×5 como el VB6: casillas de 32.
        assert_eq!(celda(a, 5, 0), r(602.0, 145.0, 32.0, 32.0));
        assert_eq!(celda(a, 5, 24), r(602.0 + 128.0, 145.0 + 128.0, 32.0, 32.0));
        // 6×6: casillas de 26, todas dentro del recuadro negro.
        for i in 0..36 {
            let c = celda(a, 6, i);
            assert_eq!(c.w, 26.0);
            assert!(
                c.x >= a.x && c.x + c.w <= a.x + a.w && c.y + c.h <= a.y + a.h,
                "{i}: {c:?}"
            );
        }
    }

    #[test]
    fn ranuras_entran_en_fila() {
        let a = r(574.0, 307.0, 212.0, 28.0);
        let v = ranuras_en_fila(a, 3.0);
        assert_eq!(v.len(), NUM_RANURAS);
        assert!(v.iter().all(|c| c.w == c.h && c.w >= 24.0));
        // C-268: casco, escudo, armadura, arma, barca, montura y runa, de izquierda a derecha.
        let orden = [2, 3, 1, 0, 4, 5, 6].map(|k: usize| v[k]);
        assert!(orden[0].x >= a.x && orden[6].x + orden[6].w <= a.x + a.w);
        assert!(orden.windows(2).all(|p| p[1].x > p[0].x + p[0].w));
    }

    #[test]
    fn la_herramienta_dice_como_se_usa() {
        let m = como_se_trabaja("Piquete de Minero", "U", "F8").unwrap();
        assert_eq!(m, "Para trabajar: apretá U y hacé clic en el yacimiento, a tu lado. Con F8 seguís solo.");
        assert!(como_se_trabaja("Red de Pesca", "U", "F8").is_some_and(|m| m.contains("el agua")));
        assert!(como_se_trabaja("Hacha de Leñador", "U", "F8").is_some_and(|m| m.contains("un árbol")));
        for n in ["Hacha de Batalla", "Espada Larga", "Serrucho", ""] {
            assert_eq!(como_se_trabaja(n, "U", "F8"), None);
        }
    }

    #[test]
    fn el_macro_de_trabajo_encuentra_la_herramienta() {
        let item = |obj, tipo| Item { obj, tipo, cantidad: 1, ..Item::default() };
        let (piquete, espada, mineral) = (item(187, 2), item(2, 2), item(192, 23));
        let mut inv = vec![Item::default(); 36];
        let mut equipo = vec![Item::default(); NUM_RANURAS];
        (inv[3], inv[4]) = (espada, mineral);
        equipo[0] = piquete.clone();
        let c = |inv: &[Item], eq: &[Item], s, r| casilla_de_trabajo(inv, eq, s, r);
        // La herramienta equipada: con nada elegido, la casilla vacía de donde salió, el arma vieja o la ranura.
        for (s, r) in [(None, None), (Some(0), None), (Some(3), None), (None, Some(0)), (None, Some(4))] {
            assert_eq!(c(&inv, &equipo, s, r), Some(PRIMERA_RANURA), "{s:?} {r:?}");
        }
        // Un mineral elegido se funde.
        assert_eq!(c(&inv, &equipo, Some(4), None), Some(5));
        // Sin nada que usar se apaga.
        equipo[0] = Item::default();
        assert_eq!(c(&inv, &equipo, None, None), None);
        assert_eq!(c(&inv, &equipo, Some(0), None), None);
        // Sin ranuras (servidor viejo), la elegida.
        inv[6] = piquete;
        assert_eq!(c(&inv, &[], Some(6), None), Some(7));
        assert_eq!(c(&inv, &[], None, None), None);
    }

    #[test]
    fn numeracion_del_servidor() {
        assert_eq!(slot_de_indice(0), 1);
        assert_eq!(slot_de_indice(PRIMERA_RANURA as usize - 1), PRIMERA_RANURA);
        assert_eq!(NOMBRES_RANURAS.len(), NUM_RANURAS);
    }
}
