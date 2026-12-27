//! C-254 (P-195): qué hace cada botón del mouse sobre el mapa (Opciones → Mouse).
//!
//! El cliente del repositorio trae fijo lo que hace cada botón (`MainViewPic_Click`: el izquierdo
//! mira y lanza, el derecho acciona). CoverAO V0.9 dejaba elegirlo para el izquierdo y el derecho
//! (`frmCustumKeys`, combos `Accion1`/`Accion2`, `AccionMouseUno`/`AccionMouseDos` en
//! `CovAoInit.ini`): "Lanzar Hechizo/Seleccionar/Inspeccionar", "Accionar/Tomar objeto",
//! "Atacar / Lanzar hechizos", "Usar objeto seleccionado" y "Acción rápida 8/9". Acá están esas
//! mismas, también para el clic y las dos direcciones de la ruedita, y las acciones rápidas son
//! cualquiera de los macros o de los atajos.
//!
//! De fábrica todo queda como siempre: el izquierdo mira, el derecho acciona y la ruedita nada.

use macroquad::prelude::*;
use serde::{Deserialize, Serialize};

use ao_protocol::client::ClientPacket as C;

use crate::app::{App, VOpciones};
use crate::config::MAX_MACROS;
use crate::ui::{self, r, R};

/// Botones (y movimientos de la ruedita) que se pueden configurar.
pub const NUM: usize = 5;
const IZQUIERDO: usize = 0;
const DERECHO: usize = 1;
const NOMBRES: [&str; NUM] =
    ["Botón izquierdo", "Botón derecho", "Clic de la ruedita", "Ruedita para arriba", "Ruedita para abajo"];
/// Entre dos acciones de la ruedita (un giro largo no manda una ráfaga).
const PAUSA_RUEDA: f64 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accion {
    Nada,
    /// El clic izquierdo de siempre: mirar, elegir, y tirar el hechizo o la flecha preparados.
    Mirar,
    /// El clic derecho de siempre: hablar, comerciar, abrir puertas, revivir con el sacerdote.
    Accionar,
    Atacar,
    /// Prepara el hechizo elegido en Conjuros.
    Hechizo,
    Usar,
    Equipar,
    Agarrar,
    Ocultarse,
    Meditar,
    HechizoAnterior,
    HechizoSiguiente,
    /// Macro de abajo (desde 0).
    Macro(u8),
    /// Atajo de la barra (desde 0).
    Atajo(u8),
}

/// Las que no llevan número: cómo se guardan y cómo se leen.
const FIJAS: [(Accion, &str, &str); 12] = [
    (Accion::Nada, "nada", "Nada"),
    (Accion::Mirar, "mirar", "Mirar, elegir y lanzar el hechizo preparado"),
    (Accion::Accionar, "accionar", "Accionar: hablar, comerciar, abrir, revivir"),
    (Accion::Atacar, "atacar", "Atacar"),
    (Accion::Hechizo, "hechizo", "Preparar el hechizo elegido"),
    (Accion::Usar, "usar", "Usar el objeto elegido"),
    (Accion::Equipar, "equipar", "Equipar el objeto elegido"),
    (Accion::Agarrar, "agarrar", "Agarrar del piso"),
    (Accion::Ocultarse, "ocultarse", "Ocultarse"),
    (Accion::Meditar, "meditar", "Meditar"),
    (Accion::HechizoAnterior, "hechizo anterior", "Elegir el hechizo de arriba"),
    (Accion::HechizoSiguiente, "hechizo siguiente", "Elegir el hechizo de abajo"),
];

impl Accion {
    /// La de un texto del archivo. Una que este cliente no conoce no hace nada.
    pub fn de(s: &str) -> Accion {
        let s = s.trim().to_lowercase();
        if let Some(f) = FIJAS.iter().find(|f| f.1 == s) {
            return f.0;
        }
        let num = |p: &str, max: usize| {
            s.strip_prefix(p)
                .and_then(|n| n.trim().parse::<u8>().ok())
                .filter(|n| (1..=max).contains(&(*n as usize)))
                .map(|n| n - 1)
        };
        num("macro", MAX_MACROS)
            .map(Accion::Macro)
            .or_else(|| num("atajo", crate::atajos::NUM_ATAJOS).map(Accion::Atajo))
            .unwrap_or(Accion::Nada)
    }

    pub fn guardar(self) -> String {
        match self {
            Accion::Macro(i) => format!("macro {}", i + 1),
            Accion::Atajo(i) => format!("atajo {}", i + 1),
            _ => FIJAS.iter().find(|f| f.0 == self).map_or("nada", |f| f.1).to_string(),
        }
    }

    /// Todas, en el orden del desplegable.
    pub fn todas() -> Vec<Accion> {
        let mut v: Vec<Accion> = FIJAS.iter().map(|f| f.0).collect();
        v.extend((0..MAX_MACROS as u8).map(Accion::Macro));
        v.extend((0..crate::atajos::NUM_ATAJOS as u8).map(Accion::Atajo));
        v
    }
}

/// Lo elegido para cada botón, como va en `coverao.toml`.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Raton {
    pub izquierdo: String,
    pub derecho: String,
    pub ruedita: String,
    pub ruedita_arriba: String,
    pub ruedita_abajo: String,
}

impl Default for Raton {
    fn default() -> Self {
        Raton {
            izquierdo: "mirar".into(),
            derecho: "accionar".into(),
            ruedita: "nada".into(),
            ruedita_arriba: "nada".into(),
            ruedita_abajo: "nada".into(),
        }
    }
}

impl Raton {
    fn campo(&mut self, b: usize) -> &mut String {
        match b {
            IZQUIERDO => &mut self.izquierdo,
            DERECHO => &mut self.derecho,
            2 => &mut self.ruedita,
            3 => &mut self.ruedita_arriba,
            _ => &mut self.ruedita_abajo,
        }
    }

    pub fn accion(&self, b: usize) -> Accion {
        Accion::de(match b {
            IZQUIERDO => &self.izquierdo,
            DERECHO => &self.derecho,
            2 => &self.ruedita,
            3 => &self.ruedita_arriba,
            _ => &self.ruedita_abajo,
        })
    }

    /// Elige la acción de un botón. Siempre queda un botón que mira y lanza (sin eso no se puede
    /// apuntar): si se le saca al único que lo hacía pasa al izquierdo, o al derecho si el que se
    /// cambió es el izquierdo (en la V0.9 los dos botones también se turnaban solos).
    pub fn poner(&mut self, b: usize, a: Accion) {
        *self.campo(b) = a.guardar();
        self.asegurar_mirar(b);
    }

    fn asegurar_mirar(&mut self, cambiado: usize) {
        if (IZQUIERDO..=2).all(|b| self.accion(b) != Accion::Mirar) {
            let otro = if cambiado == IZQUIERDO { DERECHO } else { IZQUIERDO };
            *self.campo(otro) = Accion::Mirar.guardar();
        }
    }

    /// Un archivo cambiado a mano que deje al mouse sin mirar se corrige al leerlo.
    pub fn normalizar(&mut self) {
        self.asegurar_mirar(DERECHO);
    }

    /// Los botones (no la ruedita al girar) que disparan la acción `a`.
    fn botones_de(&self, a: Accion) -> impl Iterator<Item = usize> + '_ {
        (IZQUIERDO..=2).filter(move |&b| self.accion(b) == a)
    }
}

/// Lo que se recuerda entre cuadros.
#[derive(Default)]
pub struct Estado {
    /// Botones apretados sobre el mapa que siguen abajo (para el auto-usar de los macros).
    apretado: [bool; 3],
    /// Último clic de un botón que mira: botón, hora y lugar (doble clic).
    ultimo: Option<(usize, f64, Vec2)>,
    proxima_rueda: f64,
    /// Nombre del hechizo recién elegido con el mouse y hasta cuándo se muestra.
    cartel: Option<(f64, String)>,
}

fn boton_mq(b: usize) -> MouseButton {
    match b {
        IZQUIERDO => MouseButton::Left,
        DERECHO => MouseButton::Right,
        _ => MouseButton::Middle,
    }
}

/// El hechizo que sigue (o el anterior) al elegido, salteando los lugares vacíos y dando la vuelta.
fn vecino(hechizos: &[(i16, String)], sel: Option<usize>, adelante: bool) -> Option<usize> {
    let n = hechizos.len();
    let lleno = |i: &usize| hechizos[*i].0 != 0;
    match (sel, adelante) {
        (Some(s), true) => (1..=n).map(|k| (s + k) % n).find(lleno),
        (Some(s), false) => (1..=n).map(|k| (s + n - k % n) % n).find(lleno),
        (None, true) => (0..n).find(lleno),
        (None, false) => (0..n).rev().find(lleno),
    }
}

impl App {
    /// Los botones y la ruedita sobre el mapa. `libre`: el mouse está sobre el mapa y no hay una
    /// ventana ni un panel que se haya quedado con el clic.
    pub(crate) fn raton_mundo(&mut self, libre: bool) {
        for b in 0..3 {
            if !is_mouse_button_down(boton_mq(b)) {
                self.raton.apretado[b] = false;
            }
        }
        if let Some((hasta, t)) = &self.raton.cartel {
            if get_time() < *hasta {
                self.ui.ayuda = Some(t.clone());
            } else {
                self.raton.cartel = None;
            }
        }
        if !libre {
            return;
        }
        for b in 0..3 {
            let hay = match b {
                IZQUIERDO => self.ui.click,
                DERECHO => self.ui.click_der,
                _ => self.ui.click_medio,
            };
            if !hay {
                continue;
            }
            self.raton.apretado[b] = true;
            if b == IZQUIERDO {
                self.ui.click_usado = true;
                self.ui.foco = None;
            }
            let a = self.cfg.raton.accion(b);
            let doble = a == Accion::Mirar && self.doble_del_raton(b);
            self.accion_raton(a, doble, false);
            // Un solo botón por cuadro.
            return;
        }
        if self.ui.rueda != 0.0 {
            let a = self.cfg.raton.accion(if self.ui.rueda > 0.0 { 3 } else { 4 });
            let t = get_time();
            let elige = matches!(a, Accion::HechizoAnterior | Accion::HechizoSiguiente);
            if a != Accion::Nada && (elige || t >= self.raton.proxima_rueda) {
                self.raton.proxima_rueda = t + PAUSA_RUEDA;
                self.accion_raton(a, false, true);
            }
        }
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

    fn accion_raton(&mut self, a: Accion, doble: bool, rueda: bool) {
        let shift = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
        match a {
            Accion::Nada => {}
            Accion::Mirar => self.click_mundo(true, doble),
            Accion::Accionar => self.click_mundo(false, false),
            // Como la tecla de atacar, con Shift no (`MainViewPic_MouseUp` de la V0.9).
            Accion::Atacar if shift => {}
            Accion::Atacar => {
                self.desactivar_macro_trabajo();
                self.atacar();
            }
            Accion::Hechizo => self.lanzar_hechizo(),
            Accion::Usar => self.usar_item(false),
            Accion::Equipar => self.equipar_item(),
            Accion::Agarrar => self.enviar(C::PickUp),
            Accion::Ocultarse => self.trabajo(11),
            Accion::Meditar => self.meditar(),
            Accion::HechizoAnterior => self.elegir_hechizo_vecino(false),
            Accion::HechizoSiguiente => self.elegir_hechizo_vecino(true),
            Accion::Macro(i) => {
                let i = i as usize;
                let m = self.cfg.macros.get(i).map_or(0, |m| m.accion);
                if m == 0 {
                    self.consola_fuente(
                        format!("El macro {} no tiene ninguna acción: elegila en Opciones, solapa Macros.", i + 1),
                        3,
                        crate::app::Canal::Chat,
                    );
                    return;
                }
                if rueda && m == 1 {
                    // Un comando por segundo, como al mantener la tecla.
                    self.raton.proxima_rueda = get_time() + crate::clasica::AUTO_COMANDO_INTERVALO;
                }
                // Con auto-usar lo atiende `atender_auto_usar` mientras el botón esté abajo.
                if rueda || !(self.cfg.clasica() && self.cfg.auto_usar(i)) {
                    self.ejecutar_macro(i);
                }
            }
            Accion::Atajo(i) => self.usar_atajo(i as usize),
        }
    }

    /// ¿Se está manteniendo, desde el mapa, un botón que dispara el macro `i`?
    pub(crate) fn macro_en_raton(&self, i: usize) -> bool {
        self.cfg.raton.botones_de(Accion::Macro(i as u8)).any(|b| self.raton.apretado[b])
    }

    /// Los botones del mouse que disparan el macro `i`, para la ayuda de su cuadro.
    pub(crate) fn raton_de_macro(&self, i: usize) -> Option<String> {
        let v: Vec<String> = (0..NUM)
            .filter(|&b| self.cfg.raton.accion(b) == Accion::Macro(i as u8))
            .map(|b| NOMBRES[b].to_lowercase())
            .collect();
        (!v.is_empty()).then(|| v.join(", "))
    }

    fn elegir_hechizo_vecino(&mut self, adelante: bool) {
        let Some(s) = vecino(&self.hechizos, self.hech_sel, adelante) else {
            return;
        };
        self.hech_sel = Some(s);
        // Que quede a la vista en la lista de Conjuros.
        self.hech_scroll = self.hech_scroll.clamp(s.saturating_sub(crate::clasica::hechizos_a_la_vista() - 1), s);
        self.raton.cartel = Some((get_time() + 1.2, self.hechizos[s].1.clone()));
    }

    /// Qué hace una acción, con lo que tiene puesto el macro o el atajo.
    fn descripcion_raton(&self, a: Accion) -> String {
        match a {
            Accion::Macro(i) => format!("Macro {}: {}", i + 1, self.descripcion_macro(i as usize)),
            Accion::Atajo(i) => {
                let n = self.atajos().get(i as usize).map(|a| a.nombre.clone()).filter(|n| !n.is_empty());
                format!(
                    "Atajo {}: {}",
                    crate::atajos::ETIQUETAS[i as usize],
                    n.unwrap_or_else(|| "vacío".into())
                )
            }
            _ => FIJAS.iter().find(|f| f.0 == a).map_or("", |f| f.2).to_string(),
        }
    }

    /// Opciones → Mouse.
    pub(crate) fn op_raton(&mut self, o: &mut VOpciones, c: R) {
        // Los macros se pueden haber cambiado en la otra solapa sin aceptar todavía.
        let macros = std::mem::replace(&mut self.cfg.macros, o.cfg.macros.clone());
        let f = r(c.x, c.y, c.w, 190.0);
        self.ui.marco(f, "Qué hace el mouse sobre el mapa");
        let caja = |b: usize| r(f.x + 170.0, f.y + 24.0 + b as f32 * 32.0, f.w - 186.0, 22.0);
        // Con la lista abierta, lo de abajo no recibe el clic.
        let click = self.ui.click;
        let lista = o.raton_abierto.map(|b| {
            let k = caja(b);
            r(k.x, k.y + k.h, k.w, 168.0)
        });
        if lista.is_some_and(|l| l.contiene(self.ui.mouse)) {
            self.ui.click = false;
        }
        for (b, nombre) in NOMBRES.iter().enumerate() {
            let k = caja(b);
            self.ui.texto_caja(
                nombre,
                r(f.x + 14.0, k.y, 150.0, k.h),
                ui::Alin::Izq,
                12.0,
                ui::C_TEXTO,
                false,
                ui::Trazo::Plano,
            );
            let t = self.descripcion_raton(o.cfg.raton.accion(b));
            let abierto = o.raton_abierto == Some(b);
            if self.gm_combo(k, &t, abierto) {
                o.raton_abierto = (!abierto).then_some(b);
                let elegida = o.cfg.raton.accion(b);
                let i = Accion::todas().iter().position(|a| *a == elegida).unwrap_or(0);
                o.raton_scroll = i.saturating_sub(4);
            }
        }
        let y = f.y + f.h + 12.0;
        if self.ui.boton(r(c.x, y, 130.0, 26.0), "Como siempre") {
            o.cfg.raton = Raton::default();
        }
        if self.ui.boton(r(c.x + 138.0, y, 170.0, 26.0), "Pegar con el derecho") {
            o.cfg.raton.poner(DERECHO, Accion::Atacar);
        }
        let notas = [
            "El doble clic del botón que mira también acciona: habla con los personajes, abre puertas y revive en el sacerdote.",
            "Un macro con auto-usar se repite mientras mantenés apretado el botón, igual que con su tecla.",
            "Siempre queda un botón para mirar y lanzar: si se lo sacás al izquierdo, pasa al derecho.",
        ];
        let mut yn = y + 38.0;
        for n in notas {
            for l in self.ui.envolver(n, c.w - 8.0, 11.0) {
                self.ui.texto(&l, c.x + 2.0, yn, 11.0, ui::C_GRIS);
                yn += 14.0;
            }
            yn += 3.0;
        }
        self.ui.click = click;
        if let (Some(b), Some(l)) = (o.raton_abierto, lista) {
            let todas = Accion::todas();
            let items: Vec<String> = todas.iter().map(|a| self.descripcion_raton(*a)).collect();
            let actual = o.cfg.raton.accion(b);
            let sel = todas.iter().position(|a| *a == actual);
            self.ui.rect(l, BLACK);
            if let Some((i, _)) = self.ui.lista(l, &items, sel, &mut o.raton_scroll, 16.0) {
                o.cfg.raton.poner(b, todas[i]);
                o.raton_abierto = None;
            } else if self.ui.escape {
                self.ui.escape = false;
                o.raton_abierto = None;
            } else if self.ui.click && !self.ui.click_usado && !l.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                o.raton_abierto = None;
            }
        }
        self.cfg.macros = macros;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn las_acciones_van_y_vuelven() {
        let todas = Accion::todas();
        assert_eq!(todas.len(), FIJAS.len() + MAX_MACROS + crate::atajos::NUM_ATAJOS);
        for a in todas {
            assert_eq!(Accion::de(&a.guardar()), a);
        }
        assert_eq!(Accion::de("Macro 3"), Accion::Macro(2));
        for raro in ["", "macro 0", "macro 99", "atajo", "bailar"] {
            assert_eq!(Accion::de(raro), Accion::Nada, "{raro}");
        }
    }

    #[test]
    fn de_fabrica_es_como_siempre() {
        let r = Raton::default();
        let v: Vec<Accion> = (0..NUM).map(|b| r.accion(b)).collect();
        assert_eq!(v, [Accion::Mirar, Accion::Accionar, Accion::Nada, Accion::Nada, Accion::Nada]);
    }

    #[test]
    fn siempre_queda_un_boton_que_mira() {
        let mut r = Raton::default();
        // El pedido del dueño: pegar con el derecho y un macro en la ruedita.
        r.poner(DERECHO, Accion::Atacar);
        r.poner(2, Accion::Macro(9));
        assert_eq!((r.accion(0), r.accion(1), r.accion(2)), (Accion::Mirar, Accion::Atacar, Accion::Macro(9)));
        // Pegar con el izquierdo: el derecho pasa a mirar (V0.9).
        r.poner(IZQUIERDO, Accion::Atacar);
        assert_eq!((r.accion(0), r.accion(1)), (Accion::Atacar, Accion::Mirar));
        // Se le saca al derecho: vuelve al izquierdo.
        r.poner(DERECHO, Accion::Usar);
        assert_eq!((r.accion(0), r.accion(1)), (Accion::Mirar, Accion::Usar));
        // Girar la ruedita no alcanza para mirar.
        let mut r = Raton { izquierdo: "atacar".into(), derecho: "usar".into(), ruedita_abajo: "mirar".into(), ..Default::default() };
        r.normalizar();
        assert_eq!(r.accion(0), Accion::Mirar);
    }

    #[test]
    fn se_guarda_en_el_archivo() {
        let mut c = crate::config::Config::default();
        c.raton.poner(2, Accion::Atajo(4));
        let t = toml::to_string(&c).unwrap();
        let v: crate::config::Config = toml::from_str(&t).unwrap();
        assert_eq!(v.raton, c.raton);
        // Un archivo de antes no lo trae.
        let v: crate::config::Config = toml::from_str("version = 4").unwrap();
        assert_eq!(v.raton, Raton::default());
    }

    #[test]
    fn el_hechizo_vecino_saltea_los_vacios() {
        let h: Vec<(i16, String)> = [0, 5, 0, 7, 0].iter().map(|n| (*n, format!("h{n}"))).collect();
        assert_eq!(vecino(&h, None, true), Some(1));
        assert_eq!(vecino(&h, None, false), Some(3));
        assert_eq!(vecino(&h, Some(1), true), Some(3));
        assert_eq!(vecino(&h, Some(3), true), Some(1));
        assert_eq!(vecino(&h, Some(1), false), Some(3));
        assert_eq!(vecino(&h, Some(3), false), Some(1));
        assert_eq!(vecino(&h, Some(0), false), Some(3));
        assert_eq!(vecino(&[(0, String::new())], Some(0), true), None);
        assert_eq!(vecino(&[], None, true), None);
        let uno = [(4, "x".to_string())];
        assert_eq!(vecino(&uno, Some(0), false), Some(0));
    }
}
