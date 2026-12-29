//! C-254, C-255 y C-284 (P-195, P-200, P-262): qué hace cada botón del mouse sobre el mapa (Opciones → Mouse).
//!
//! El cliente del repositorio trae fijo lo que hace cada botón (`MainViewPic_Click`: el izquierdo
//! mira y lanza, el derecho acciona). Se elige como en Argentum Online (ao-org, `frmCustomKeys`:
//! "Acción Click 1, 2 y 3"): un botón, una acción de una lista corta, al lado de las teclas. Las
//! cuatro primeras son las suyas (`e_MouseAction`) y "Usar el objeto elegido" es de CoverAO V0.9.
//! Lo demás (hechizos, pociones, comandos) se pone en un macro, y el botón dispara el macro.
//!
//! C-284: también la rueda (cada paso es un golpe de tecla) y, en Windows, los dos botones del costado, que
//! miniquad no informa y se le preguntan al sistema.
//!
//! De fábrica todo queda como siempre: el izquierdo lanza y mira, el derecho interactúa.

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use crate::app::{App, VOpciones};
use crate::config::MAX_MACROS;
use crate::ui::{self, r, R};

/// Lo que se puede configurar: los tres botones, la rueda y los dos del costado.
pub const NUM: usize = 7;
const IZQUIERDO: usize = 0;
const DERECHO: usize = 1;
const RUEDA_ARRIBA: usize = 3;
const RUEDA_ABAJO: usize = 4;
/// El primero de los del costado (`XBUTTON1` y `XBUTTON2` de Windows).
const COSTADO: usize = 5;
/// Los que tiene cualquier mouse: uno de éstos tiene que lanzar.
const PRINCIPALES: usize = 3;
const NOMBRES: [&str; NUM] = [
    "Clic izquierdo",
    "Clic derecho",
    "Clic de la ruedita",
    "Ruedita arriba",
    "Ruedita abajo",
    "Costado, atrás",
    "Costado, adelante",
];
/// Para decir con qué se hace algo ("con el clic derecho").
pub fn como_se_dice(b: usize) -> &'static str {
    match b {
        IZQUIERDO => "clic izquierdo",
        DERECHO => "clic derecho",
        2 => "clic con la ruedita",
        RUEDA_ARRIBA | RUEDA_ABAJO => "la ruedita",
        _ => "botón del costado",
    }
}

/// Alto de cada renglón de la lista desplegada y cuántos se ven sin deslizar.
const RENGLON: f32 = 17.0;
const A_LA_VISTA: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    /// El clic izquierdo de siempre: mirar, elegir, y tirar el hechizo o la flecha preparados.
    Lanzar,
    /// El clic derecho de siempre: hablar, comerciar, abrir puertas, revivir con el sacerdote.
    Interactuar,
    Atacar,
    /// Deja escrito `\nombre ` en el chat, con el del jugador donde se hizo clic.
    Mensaje,
    Usar,
    Nada,
    /// Macro de abajo (desde 0).
    Macro(u8),
}

/// Las que no son un macro: cómo se guardan, cómo se leen y qué dice la ayuda.
const FIJAS: [(Accion, &str, &str, &str); 6] = [
    (Accion::Lanzar, "lanzar", "Lanzar / Inspeccionar", "Lanza el hechizo o la flecha preparados. Si no hay ninguno, mira lo que hay."),
    (Accion::Interactuar, "interactuar", "Interactuar", "Habla, comercia, abre puertas y revive con el sacerdote. Sobre una criatura o un yacimiento, ataca o trabaja."),
    (Accion::Atacar, "atacar", "Atacar", "Pega para donde estás mirando, como la tecla de atacar."),
    (Accion::Mensaje, "mensaje", "Mensaje directo", "Empieza a escribirle en privado al jugador que clickeaste."),
    (Accion::Usar, "usar", "Usar objeto elegido", "Usa el objeto que tenés elegido en el inventario."),
    (Accion::Nada, "nada", "Nada", ""),
];

impl Accion {
    /// La de un texto del archivo. Una que este cliente no conoce no hace nada.
    pub fn de(s: &str) -> Accion {
        let s = s.trim().to_lowercase();
        if let Some(f) = FIJAS.iter().find(|f| f.1 == s) {
            return f.0;
        }
        match s.as_str() {
            // Como se llamaban en la primera versión (C-254).
            "mirar" => Accion::Lanzar,
            "accionar" => Accion::Interactuar,
            _ => s
                .strip_prefix("macro")
                .and_then(|n| n.trim().parse::<u8>().ok())
                .filter(|n| (1..=MAX_MACROS).contains(&(*n as usize)))
                .map_or(Accion::Nada, |n| Accion::Macro(n - 1)),
        }
    }

    pub fn guardar(self) -> String {
        match self {
            Accion::Macro(i) => format!("macro {}", i + 1),
            _ => FIJAS.iter().find(|f| f.0 == self).map_or("nada", |f| f.1).to_string(),
        }
    }
}

/// ¿Tiene sentido la acción en ese botón? Con la rueda no se apunta: no lanza, ni habla, ni comercia.
fn sirve(b: usize, a: Accion) -> bool {
    !matches!(b, RUEDA_ARRIBA | RUEDA_ABAJO) || !matches!(a, Accion::Lanzar | Accion::Interactuar | Accion::Mensaje)
}

/// El cuadro de los botones en Opciones.
const ANCHO_BOTONES: f32 = 356.0;
const ALTO_BOTONES: f32 = 214.0;
/// Y el de las casillas de abajo.
const ALTO_SOLO: f32 = 46.0;

/// Lo elegido para cada botón, como va en `coverao.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Raton {
    pub izquierdo: String,
    pub derecho: String,
    pub ruedita: String,
    pub rueda_arriba: String,
    pub rueda_abajo: String,
    pub costado_atras: String,
    pub costado_adelante: String,
    /// C-289: un clic y sigue solo, al trabajar y al atacar ([`crate::continuo`]).
    pub trabajar_solo: bool,
    pub atacar_solo: bool,
}

impl Default for Raton {
    fn default() -> Self {
        Raton {
            izquierdo: Accion::Lanzar.guardar(),
            derecho: Accion::Interactuar.guardar(),
            ruedita: Accion::Nada.guardar(),
            rueda_arriba: Accion::Nada.guardar(),
            rueda_abajo: Accion::Nada.guardar(),
            costado_atras: Accion::Nada.guardar(),
            costado_adelante: Accion::Nada.guardar(),
            trabajar_solo: true,
            atacar_solo: true,
        }
    }
}

impl Raton {
    fn campo(&mut self, b: usize) -> &mut String {
        match b {
            IZQUIERDO => &mut self.izquierdo,
            DERECHO => &mut self.derecho,
            2 => &mut self.ruedita,
            RUEDA_ARRIBA => &mut self.rueda_arriba,
            RUEDA_ABAJO => &mut self.rueda_abajo,
            COSTADO => &mut self.costado_atras,
            _ => &mut self.costado_adelante,
        }
    }

    pub fn accion(&self, b: usize) -> Accion {
        Accion::de(match b {
            IZQUIERDO => &self.izquierdo,
            DERECHO => &self.derecho,
            2 => &self.ruedita,
            RUEDA_ARRIBA => &self.rueda_arriba,
            RUEDA_ABAJO => &self.rueda_abajo,
            COSTADO => &self.costado_atras,
            _ => &self.costado_adelante,
        })
    }

    /// Elige la acción de un botón. Siempre queda uno que lanza (sin eso no se puede apuntar): si
    /// se le saca al único que lo hacía pasa al izquierdo, o al derecho si el que se cambió es el
    /// izquierdo (en la V0.9 los dos botones también se turnaban solos).
    pub fn poner(&mut self, b: usize, a: Accion) {
        *self.campo(b) = a.guardar();
        self.asegurar_lanzar(b);
    }

    fn asegurar_lanzar(&mut self, cambiado: usize) {
        if (0..PRINCIPALES).all(|b| self.accion(b) != Accion::Lanzar) {
            let otro = if cambiado == IZQUIERDO { DERECHO } else { IZQUIERDO };
            *self.campo(otro) = Accion::Lanzar.guardar();
        }
    }

    /// Un archivo cambiado a mano que deje al mouse sin lanzar se corrige al leerlo.
    pub fn normalizar(&mut self) {
        self.asegurar_lanzar(DERECHO);
    }
}

/// Lo que se recuerda entre cuadros.
#[derive(Default)]
pub struct Estado {
    /// Botones apretados sobre el mapa que siguen abajo (para el auto-usar de los macros).
    apretado: [bool; NUM],
    /// Los del costado en el cuadro anterior.
    costado: [bool; 2],
    /// Último clic de un botón que lanza: botón, hora y lugar (doble clic).
    ultimo: Option<(usize, f64, Vec2)>,
}

/// ¿Está abajo? La rueda no se mantiene.
fn abajo(b: usize) -> bool {
    match b {
        IZQUIERDO => is_mouse_button_down(MouseButton::Left),
        DERECHO => is_mouse_button_down(MouseButton::Right),
        2 => is_mouse_button_down(MouseButton::Middle),
        RUEDA_ARRIBA | RUEDA_ABAJO => false,
        _ => crate::pantalla::boton_del_costado(b - COSTADO),
    }
}

impl App {
    /// Los botones sobre el mapa. `libre`: el mouse está sobre el mapa y no hay una ventana ni un
    /// panel que se haya quedado con el clic.
    pub(crate) fn raton_mundo(&mut self, libre: bool) {
        for b in 0..NUM {
            if self.raton.apretado[b] && !abajo(b) {
                self.raton.apretado[b] = false;
            }
        }
        // Los del costado sólo se preguntan si hacen algo.
        let ahora = [0, 1].map(|k| self.cfg.raton.accion(COSTADO + k) != Accion::Nada && abajo(COSTADO + k));
        let antes = std::mem::replace(&mut self.raton.costado, ahora);
        if !libre {
            return;
        }
        let clics = [
            self.ui.click,
            self.ui.click_der,
            self.ui.click_medio,
            self.ui.rueda > 0.0,
            self.ui.rueda < 0.0,
            ahora[0] && !antes[0],
            ahora[1] && !antes[1],
        ];
        // Un solo botón por cuadro.
        let Some(b) = clics.iter().position(|c| *c) else { return };
        let rueda = matches!(b, RUEDA_ARRIBA | RUEDA_ABAJO);
        self.raton.apretado[b] = !rueda;
        if b == IZQUIERDO {
            self.ui.click_usado = true;
            self.ui.foco = None;
        }
        let a = self.cfg.raton.accion(b);
        let doble = a == Accion::Lanzar && self.doble_del_raton(b);
        self.accion_raton(a, doble, !rueda);
    }

    fn doble_del_raton(&mut self, b: usize) -> bool {
        let t = get_time();
        let doble = self
            .raton
            .ultimo
            .is_some_and(|(o, u, p)| o == b && t - u < 0.35 && p.distance(self.ui.mouse) < 6.0);
        self.raton.ultimo = if doble { None } else { Some((b, t, self.ui.mouse)) };
        doble
    }

    /// `mantiene`: el botón puede quedar apretado (la rueda no).
    fn accion_raton(&mut self, a: Accion, doble: bool, mantiene: bool) {
        let shift = self.shift_libre();
        match a {
            Accion::Nada => {}
            Accion::Lanzar => self.click_mundo(true, doble),
            Accion::Interactuar => self.click_mundo(false, false),
            // Como la tecla de atacar, con Shift no (`MainViewPic_MouseUp` de la V0.9).
            Accion::Atacar if shift => {}
            Accion::Atacar => {
                self.dejar_de_trabajar();
                self.atacar();
            }
            Accion::Mensaje => self.mensaje_al_del_mapa(),
            Accion::Usar => self.usar_item(false),
            Accion::Macro(i) => {
                let i = i as usize;
                if !self.macro_puesto(i) {
                    self.consola_fuente(
                        format!("El macro {} no tiene ninguna acción: elegila en Opciones, solapa Macros.", i + 1),
                        3,
                        crate::app::Canal::Chat,
                    );
                } else if !(mantiene && self.cfg.clasica() && self.cfg.auto_usar(i)) {
                    // Con auto-usar lo atiende `atender_auto_usar` mientras el botón esté abajo.
                    self.ejecutar_macro(i);
                }
            }
        }
    }

    /// `eWhisper` de `OnClick`: el jugador de la baldosa o el de la de abajo (su cabeza).
    fn mensaje_al_del_mapa(&mut self) {
        let vista = self.vista();
        let (x, y) = self.mundo.baldosa_en(self.ui.mouse.x - vista.x, self.ui.mouse.y - vista.y);
        let yo = self.mundo.user_char;
        let en = |ty: i32| {
            self.mundo
                .personajes
                .iter()
                .find(|(ci, p)| {
                    **ci != yo
                        && (p.x, p.y) == (x, ty)
                        && !p.invisible
                        && !p.nombre.is_empty()
                        && !crate::mundo::es_codigo_npc(p.privilegios)
                })
                .map(|(_, p)| p.nombre.clone())
        };
        if let Some(n) = en(y).or_else(|| en(y + 1)) {
            self.escribiendo = true;
            self.texto_chat = format!("\\{} ", n.trim().replace(' ', "+"));
            self.ui.foco = Some(ui::id("chat"));
        }
    }

    fn macro_puesto(&self, i: usize) -> bool {
        self.cfg.macros.get(i).is_some_and(|m| m.accion != 0)
    }

    /// ¿Se está manteniendo, desde el mapa, un botón que dispara el macro `i`?
    pub(crate) fn macro_en_raton(&self, i: usize) -> bool {
        (0..NUM).any(|b| self.raton.apretado[b] && self.cfg.raton.accion(b) == Accion::Macro(i as u8))
    }

    /// Los botones del mouse que disparan el macro `i`, para la ayuda de su cuadro.
    pub(crate) fn raton_de_macro(&self, i: usize) -> Option<String> {
        let v: Vec<String> = (0..NUM)
            .filter(|&b| self.cfg.raton.accion(b) == Accion::Macro(i as u8))
            .map(|b| NOMBRES[b].to_lowercase())
            .collect();
        (!v.is_empty()).then(|| v.join(", "))
    }

    /// Lo que se ve en la lista: el nombre de la acción, o la tecla del macro y lo que hace.
    fn nombre_accion(&self, a: Accion) -> String {
        let Accion::Macro(i) = a else {
            return FIJAS.iter().find(|f| f.0 == a).map_or("", |f| f.2).to_string();
        };
        let i = i as usize;
        let tecla = self
            .cfg
            .teclas
            .macros
            .get(i)
            .filter(|t| !t.is_empty())
            .map_or(format!("Macro {}", i + 1), |t| crate::teclas::nombre_visible(t));
        format!("{tecla}: {}", self.descripcion_macro(i))
    }

    /// Lo que se puede elegir: las acciones y los macros que ya hacen algo (y el que tenga puesto).
    fn acciones_raton(&self, b: usize, actual: Accion) -> Vec<Accion> {
        let mut v: Vec<Accion> = FIJAS.iter().map(|f| f.0).filter(|a| sirve(b, *a)).collect();
        v.extend(
            (0..MAX_MACROS)
                .filter(|&i| self.macro_puesto(i) || actual == Accion::Macro(i as u8))
                .map(|i| Accion::Macro(i as u8)),
        );
        v
    }

    /// Solapa *Mouse*: qué hace cada botón y cómo es el puntero.
    pub(crate) fn op_mouse(&mut self, o: &mut VOpciones, c: R) {
        self.op_raton(o, c);
        let f = r(c.x + ANCHO_BOTONES + 10.0, c.y, c.w - ANCHO_BOTONES - 10.0, ALTO_BOTONES);
        self.ui.marco(f, "Puntero");
        self.ui.casilla(f.x + 12.0, f.y + 22.0, "Punteros del juego", &mut o.cfg.video.cursor_propio);
        self.ui.ayuda_si(
            r(f.x + 12.0, f.y + 20.0, f.w - 24.0, 18.0),
            "El guantelete, las miras para hechizos y flechas, y la herramienta al trabajar. Sin marcar se usa la flecha del sistema.",
        );
        let propio = o.cfg.video.cursor_propio;
        self.ui.texto("Tamaño", f.x + 12.0, f.y + 50.0, 12.0, ui::M_TEXTO);
        let w = (f.w - 24.0 - 8.0) / 3.0;
        for (i, t) in crate::cursores::TAMANOS.into_iter().enumerate() {
            let b = r(f.x + 12.0 + i as f32 * (w + 4.0), f.y + 68.0, w, 22.0);
            if self.ui.pestana(b, t, propio && o.cfg.video.cursor_tam as usize == i) {
                o.cfg.video.cursor_tam = i as u8;
            }
        }
        // Cómo queda.
        let m = r(f.x + 12.0, f.y + 100.0, f.w - 24.0, f.h - 112.0);
        self.ui.rect(m, Color::new(0.0, 0.0, 0.0, 0.45));
        self.ui.borde(m, Color::new(0.45, 0.38, 0.25, 0.8));
        if propio {
            self.muestra_de_punteros(m, o.cfg.video.cursor_tam);
        }
        let y = c.y + ALTO_BOTONES + 8.0;
        let solo = r(c.x, y, c.w, ALTO_SOLO);
        self.ui.marco(solo, "Un clic y sigue solo");
        let casillas = [
            (&mut o.cfg.raton.trabajar_solo, "Trabajar", "Con la herramienta puesta, un clic en el yacimiento, el árbol o el agua y seguís hasta que camines o te quedes sin energía."),
            (&mut o.cfg.raton.atacar_solo, "Atacar", "Con el botón de interactuar, un clic en el que querés atacar y le seguís pegando mientras ninguno de los dos se mueva."),
        ];
        for (i, (valor, nombre, ayuda)) in casillas.into_iter().enumerate() {
            let k = r(solo.x + 12.0 + i as f32 * solo.w / 2.0, solo.y + 20.0, solo.w / 2.0 - 24.0, 18.0);
            self.ui.casilla(k.x, k.y, nombre, valor);
            self.ui.ayuda_si(k, ayuda);
        }
        let yb = c.y + c.h - 28.0;
        if self.ui.boton(r(c.x, yb, 170.0, 26.0), "Mouse por defecto") {
            o.cfg.raton = Default::default();
            (o.cfg.video.cursor_propio, o.cfg.video.cursor_tam) = (true, 0);
        }
        let notas = [
            "Para tomar pociones, lanzar un hechizo o usar un objeto con un botón, armá un macro en la solapa Macros y elegilo acá.",
            "Con la ruedita, cada paso cuenta como apretar una vez. Los botones del costado funcionan en Windows.",
        ];
        let mut y = solo.y + solo.h + 8.0;
        for n in notas {
            for l in self.ui.envolver(n, c.w - 8.0, 12.0) {
                self.ui.texto(&l, c.x + 4.0, y, 12.0, ui::M_APAGADO);
                y += 15.0;
            }
            y += 4.0;
        }
        self.op_raton_lista(o, c);
    }

    /// Los botones, uno por renglón. Con una lista abierta se queda con el clic (también el de
    /// afuera, que la cierra), así que va primero; la lista se dibuja al final, con
    /// [`App::op_raton_lista`].
    fn op_raton(&mut self, o: &mut VOpciones, c: R) {
        self.con_macros_de(o, |s, o| {
            let abierto = o.raton_abierto;
            s.ui.marco(r(c.x, c.y, ANCHO_BOTONES, ALTO_BOTONES), "Qué hace cada botón sobre el mapa");
            for (b, nombre) in NOMBRES.iter().enumerate() {
                let k = Self::caja_raton(c, b);
                s.ui.texto_caja(nombre, r(c.x + 12.0, k.y, 116.0, k.h), ui::Alin::Izq, 12.0, ui::C_TEXTO, false, ui::Trazo::Plano);
                let a = o.cfg.raton.accion(b);
                let t = s.nombre_accion(a);
                if s.gm_combo(k, &t, abierto == Some(b)) {
                    o.raton_abierto = (abierto != Some(b)).then_some(b);
                    o.raton_scroll = 0;
                }
                if o.raton_abierto.is_none() {
                    let ayuda = FIJAS.iter().find(|f| f.0 == a).map_or(t.as_str(), |f| f.3);
                    s.ui.ayuda_si(k, ayuda);
                }
            }
        });
        // El clic con la lista abierta es de la lista: lo demás de la solapa no lo recibe.
        if let Some(b) = o.raton_abierto {
            if self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                o.raton_clic = true;
                if !Self::lista_raton(c, b, self.renglones_raton(o, b)).contiene(self.ui.mouse) {
                    o.raton_abierto = None;
                }
            }
        }
    }

    /// La lista desplegada, encima de todo lo de la solapa.
    pub(crate) fn op_raton_lista(&mut self, o: &mut VOpciones, c: R) {
        let clic = std::mem::take(&mut o.raton_clic);
        let Some(b) = o.raton_abierto else { return };
        let l = Self::lista_raton(c, b, self.renglones_raton(o, b));
        let actual = o.cfg.raton.accion(b);
        let (todas, items) = self.con_macros_de(o, |s, _| {
            let v = s.acciones_raton(b, actual);
            let items: Vec<String> = v.iter().map(|a| s.nombre_accion(*a)).collect();
            (v, items)
        });
        let sel = todas.iter().position(|a| *a == actual);
        self.ui.rect(l, BLACK);
        // Se le devuelve el clic que guardó `op_raton`.
        let usado = self.ui.click_usado;
        self.ui.click_usado = usado && !clic;
        let elegida = self.ui.lista(l, &items, sel, &mut o.raton_scroll, RENGLON);
        self.ui.click_usado = usado;
        if let Some((i, _)) = elegida {
            o.cfg.raton.poner(b, todas[i]);
            o.raton_abierto = None;
        }
    }

    fn caja_raton(c: R, b: usize) -> R {
        r(c.x + 132.0, c.y + 20.0 + b as f32 * 27.0, ANCHO_BOTONES - 144.0, 22.0)
    }

    /// Debajo de la caja, o más arriba si no entra en la solapa.
    fn lista_raton(c: R, b: usize, renglones: usize) -> R {
        let k = Self::caja_raton(c, b);
        let h = renglones.min(A_LA_VISTA) as f32 * RENGLON + 4.0;
        r(k.x, (k.y + k.h).min(c.y + c.h - h), k.w, h)
    }

    fn renglones_raton(&mut self, o: &mut VOpciones, b: usize) -> usize {
        self.con_macros_de(o, |s, o| s.acciones_raton(b, o.cfg.raton.accion(b)).len())
    }

    /// Los macros se pueden haber cambiado en la otra solapa sin aceptar todavía.
    fn con_macros_de<T>(&mut self, o: &mut VOpciones, f: impl FnOnce(&mut App, &mut VOpciones) -> T) -> T {
        let macros = std::mem::replace(&mut self.cfg.macros, o.cfg.macros.clone());
        let teclas = std::mem::replace(&mut self.cfg.teclas.macros, o.cfg.teclas.macros.clone());
        let t = f(self, o);
        self.cfg.macros = macros;
        self.cfg.teclas.macros = teclas;
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_acciones_van_y_vuelven() {
        for a in FIJAS.iter().map(|f| f.0).chain((0..MAX_MACROS as u8).map(Accion::Macro)) {
            assert_eq!(Accion::de(&a.guardar()), a);
        }
        assert_eq!(Accion::de("Macro 3"), Accion::Macro(2));
        for raro in ["", "macro 0", "macro 99", "macro", "atajo 1", "bailar"] {
            assert_eq!(Accion::de(raro), Accion::Nada, "{raro}");
        }
    }

    #[test]
    fn de_fabrica_es_como_siempre() {
        let r = Raton::default();
        let v: Vec<Accion> = (0..NUM).map(|b| r.accion(b)).collect();
        assert_eq!(v[..2], [Accion::Lanzar, Accion::Interactuar]);
        assert!(v[2..].iter().all(|a| *a == Accion::Nada));
    }

    #[test]
    fn cada_boton_guarda_lo_suyo() {
        let mut r = Raton::default();
        for b in 2..NUM {
            r.poner(b, Accion::Macro(b as u8));
        }
        assert!((2..NUM).all(|b| r.accion(b) == Accion::Macro(b as u8)));
        assert_eq!((r.accion(0), r.accion(1)), (Accion::Lanzar, Accion::Interactuar));
        // La rueda no apunta.
        assert!(!sirve(RUEDA_ARRIBA, Accion::Lanzar) && sirve(RUEDA_ABAJO, Accion::Usar) && sirve(COSTADO, Accion::Lanzar));
    }

    /// La lista abierta queda adentro de la solapa.
    #[test]
    fn la_lista_no_se_sale() {
        let c = r(170.0, 110.0, 580.0, 356.0);
        for b in 0..NUM {
            let l = App::lista_raton(c, b, 40);
            assert!(l.y >= c.y && l.y + l.h <= c.y + c.h, "{b}");
        }
    }

    #[test]
    fn siempre_queda_un_boton_que_lanza() {
        let mut r = Raton::default();
        // El pedido del dueño: pegar con el derecho y un macro en la ruedita.
        r.poner(DERECHO, Accion::Atacar);
        r.poner(2, Accion::Macro(9));
        assert_eq!((r.accion(0), r.accion(1), r.accion(2)), (Accion::Lanzar, Accion::Atacar, Accion::Macro(9)));
        // Pegar con el izquierdo: el derecho pasa a lanzar (V0.9).
        r.poner(IZQUIERDO, Accion::Atacar);
        assert_eq!((r.accion(0), r.accion(1)), (Accion::Atacar, Accion::Lanzar));
        // Se le saca al derecho: vuelve al izquierdo.
        r.poner(DERECHO, Accion::Usar);
        assert_eq!((r.accion(0), r.accion(1)), (Accion::Lanzar, Accion::Usar));
        // Uno del costado que lanza no alcanza: no todos los mouses lo tienen.
        let mut r = Raton { izquierdo: "atacar".into(), derecho: "usar".into(), costado_atras: "lanzar".into(), ..Default::default() };
        r.normalizar();
        assert_eq!(r.accion(0), Accion::Lanzar);
    }

    #[test]
    fn se_guarda_en_el_archivo() {
        let mut c = crate::config::Config::default();
        c.raton.poner(2, Accion::Macro(4));
        let t = toml::to_string(&c).unwrap();
        let v: crate::config::Config = toml::from_str(&t).unwrap();
        assert_eq!(v.raton, c.raton);
        // Un archivo de antes no lo trae.
        let v: crate::config::Config = toml::from_str("version = 4").unwrap();
        assert_eq!(v.raton, Raton::default());
        // Uno de la primera versión: los nombres viejos y la ruedita al girar, que ya no está.
        let v: crate::config::Config = toml::from_str(
            "version = 4\n[raton]\nizquierdo = \"mirar\"\nderecho = \"accionar\"\nruedita = \"macro 10\"\nruedita_arriba = \"hechizo anterior\"\n",
        )
        .unwrap();
        assert_eq!((v.raton.accion(0), v.raton.accion(1), v.raton.accion(2)), (Accion::Lanzar, Accion::Interactuar, Accion::Macro(9)));
    }
}
