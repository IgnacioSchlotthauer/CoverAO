//! C-251: las caras propias (D-553): la cabeza y el retrato de un personaje, hechos con una foto.
//!
//! El servidor avisa qué número de cara lleva cada uno y el cliente pide cada dibujo una sola vez. La
//! cabeza se dibuja en el lugar de la del juego; el retrato, en Estadísticas y al hacer clic en alguien.
//! `/CARA nombre` es del staff: muestra un archivo `.cara` (`tools/foto_personaje.py`) y se lo pone.

use std::collections::HashMap;

use ao_protocol::cara::{Cara, Dibujo, CABEZA, LADO_CABEZA, LADO_RETRATO, RETRATO};
use macroquad::prelude::*;

use crate::app::{App, Vid};
use crate::oscuro::{O_APAGADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::recursos::textura_rgba;
use crate::ui::{r, Alin, Trazo, R};

/// Segundos hasta volver a pedir un dibujo que no llegó.
const REINTENTO: f64 = 6.0;
/// Segundos que queda el retrato del que se tocó.
const FICHA: f64 = 6.0;
/// Dibujos que se guardan antes de empezar de nuevo (al cambiar de mapa).
const EN_MEMORIA: usize = 300;
/// La de ejemplo de la tienda: el autorretrato de Van Gogh de 1887 (dominio público).
const EJEMPLO: &[u8] = include_bytes!("../assets/caras/ejemplo.cara");
const ID_EJEMPLO: i32 = i32::MAX;

/// La del personaje con el que se juega (`id` 0: no tiene).
#[derive(Clone, Copy, Debug, Default)]
pub struct MiCara {
    pub id: i32,
    pub puesta: bool,
    /// No dibuja el casco, para que se vea.
    pub sin_casco: bool,
}

/// Los dibujos que ya llegaron y los que faltan.
#[derive(Default)]
pub struct Caras {
    /// `None`: el servidor dijo que no existe.
    dibujos: HashMap<(i32, u8), Option<Texture2D>>,
    /// Cuándo se pidió cada uno.
    esperan: HashMap<(i32, u8), f64>,
}

fn lados(parte: u8) -> (u16, u16) {
    if parte == CABEZA { (4 * LADO_CABEZA as u16, LADO_CABEZA as u16) } else { (LADO_RETRATO as u16, LADO_RETRATO as u16) }
}

fn textura(parte: u8, d: &Dibujo) -> Texture2D {
    let (w, h) = lados(parte);
    let t = textura_rgba(w, h, &d.rgba());
    t.set_filter(FilterMode::Nearest);
    t
}

impl Caras {
    pub fn hace_falta(&mut self, id: i32, parte: u8) {
        if id > 0 && !self.dibujos.contains_key(&(id, parte)) {
            self.esperan.entry((id, parte)).or_insert(f64::NEG_INFINITY);
        }
    }

    /// Llegó [`ao_protocol::PaqueteExtra::CaraDibujo`].
    pub fn recibir(&mut self, id: i32, parte: u8, datos: &[u8]) {
        self.esperan.remove(&(id, parte));
        self.dibujos.insert((id, parte), Dibujo::de_bytes(parte, datos).map(|d| textura(parte, &d)));
    }

    fn poner(&mut self, id: i32, c: &Cara) {
        self.dibujos.insert((id, CABEZA), Some(textura(CABEZA, &c.cabeza)));
        self.dibujos.insert((id, RETRATO), c.retrato.as_ref().map(|d| textura(RETRATO, d)));
    }

    pub fn dibujo(&self, id: i32, parte: u8) -> Option<&Texture2D> {
        self.dibujos.get(&(id, parte))?.as_ref()
    }

    /// Los que hay que pedir ahora.
    fn por_pedir(&mut self, ahora: f64) -> Vec<(i32, u8)> {
        let v: Vec<_> = self.esperan.iter().filter(|x| ahora - *x.1 > REINTENTO).map(|x| *x.0).take(8).collect();
        for k in &v {
            self.esperan.insert(*k, ahora);
        }
        v
    }

    /// Al cambiar de mapa: los personajes se vuelven a crear y se pide lo que haga falta.
    pub fn liberar_si_hace_falta(&mut self) {
        if self.dibujos.len() > EN_MEMORIA {
            *self = Self::default();
        }
    }
}

/// La ventana de `/CARA nombre`.
#[derive(Default)]
pub struct VCara {
    nombre: String,
    archivo: String,
    cara: Option<Cara>,
    dibujos: Option<(Texture2D, Option<Texture2D>)>,
    error: String,
}

impl VCara {
    fn abrir(&mut self, archivo: &str, b: &[u8]) {
        self.archivo = archivo.into();
        (self.cara, self.dibujos) = (None, None);
        match Cara::de_bytes(b) {
            Ok(c) => {
                self.dibujos = Some((textura(CABEZA, &c.cabeza), c.retrato.as_ref().map(|d| textura(RETRATO, d))));
                self.cara = Some(c);
                self.error.clear();
            }
            Err(e) => self.error = e.into(),
        }
    }
}

/// El que se tocó, para mostrar su retrato.
pub struct Ficha {
    id: i32,
    nombre: String,
    hasta: f64,
}

impl App {
    /// Una vez por cuadro: pide lo que falta y atiende un `.cara` que soltaron sobre el juego.
    pub fn caras_cuadro(&mut self) {
        for (id, parte) in self.r.caras.por_pedir(get_time()) {
            self.comando_extra(format!("CARA PEDIR {id} {parte}"));
        }
        if self.v.cara.is_some() {
            for f in get_dropped_files() {
                let nombre = f.path.as_ref().and_then(|p| p.file_name()).map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let b = f.bytes.or_else(|| f.path.as_ref().and_then(|p| std::fs::read(p).ok())).unwrap_or_default();
                if let Some(v) = self.v.cara.as_mut() {
                    v.abrir(&nombre, &b);
                }
            }
        }
    }

    /// Se hizo clic en la baldosa: si ahí hay alguien con cara propia, muestra su retrato.
    pub fn ver_retrato_en(&mut self, x: i32, y: i32) {
        let (yo, ver) = (self.mundo.user_char, self.cfg.juego.ver_aspectos);
        let hallado = self
            .mundo
            .personajes
            .iter()
            .filter(|(ci, p)| p.x == x && (p.y == y || p.y == y + 1) && !p.invisible && p.vista(ver || **ci == yo).cara > 0)
            .map(|(_, p)| (p.y, p.cara, p.nombre.clone()))
            // Como `LookatTile`: primero el que tiene la cabeza en la baldosa.
            .max_by_key(|p| p.0);
        if let Some((_, id, nombre)) = hallado {
            self.r.caras.hace_falta(id, RETRATO);
            self.ficha_cara = Some(Ficha { id, nombre, hasta: get_time() + FICHA });
        }
    }

    /// El retrato del que se tocó, abajo a la izquierda de la vista del juego.
    pub fn dibujar_ficha_cara(&mut self, vista: R) {
        let Some(f) = self.ficha_cara.as_ref() else { return };
        // En Estadísticas ya se ve el propio.
        if get_time() > f.hasta || self.v.estadisticas && f.id == self.user.cara.id {
            self.ficha_cara = None;
            return;
        }
        let (id, nombre) = (f.id, f.nombre.clone());
        let a = r(vista.x + 6.0, vista.y + vista.h - 130.0, 108.0, 124.0);
        if self.marco_retrato(a, id, &nombre) && a.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            self.ficha_cara = None;
        }
    }

    /// El retrato propio, al costado de la ventana de Estadísticas.
    pub fn retrato_al_costado(&mut self, ventana: R) {
        let MiCara { id, puesta, .. } = self.user.cara;
        if id > 0 && puesta {
            self.r.caras.hace_falta(id, RETRATO);
            let nombre = self.user.nombre.clone();
            self.marco_retrato(r((ventana.x - 114.0).max(2.0), ventana.y, 108.0, 124.0), id, &nombre);
        }
    }

    /// Un retrato con su marco y el nombre abajo. `false`: todavía no está (o no tiene).
    fn marco_retrato(&mut self, a: R, id: i32, nombre: &str) -> bool {
        let Some(t) = self.r.caras.dibujo(id, RETRATO).cloned() else { return false };
        self.ui.rect_degradado(a, Color::new(0.14, 0.11, 0.08, 0.97), Color::new(0.04, 0.03, 0.02, 0.97));
        self.ui.borde(a, Color::new(0.0, 0.0, 0.0, 0.95));
        self.ui.borde(r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0), O_DORADO_OSC);
        let c = r(a.x + (a.w - 96.0) / 2.0, a.y + 6.0, 96.0, 96.0);
        self.dibujar_textura_cara(&t, None, c);
        self.ui.borde(r(c.x - 1.0, c.y - 1.0, c.w + 2.0, c.h + 2.0), O_DORADO_OSC);
        let n = self.ui.acortar(nombre, a.w - 10.0, 12.0);
        self.ui.texto_caja(&n, r(a.x, a.y + 104.0, a.w, 16.0), Alin::Centro, 12.0, O_TITULO, true, Trazo::Sombra);
        true
    }

    /// Una textura de cara en `c`: entera o, con `lado`, una de las cuatro cabezas.
    pub fn dibujar_textura_cara(&self, t: &Texture2D, lado: Option<usize>, c: R) {
        let s = self.ui.escala;
        let l = LADO_CABEZA as f32;
        let source = lado.map(|d| Rect::new(d as f32 * l, 0.0, l, l));
        let p = DrawTextureParams { source, dest_size: Some(vec2(c.w * s, c.h * s)), ..Default::default() };
        draw_texture_ex(t, self.ui.x(c.x), self.ui.y(c.y), WHITE, p);
    }

    /// La de ejemplo de la tienda, que ya está en el cliente.
    pub fn cara_de_ejemplo(&mut self) -> i32 {
        if self.r.caras.dibujo(ID_EJEMPLO, CABEZA).is_none() {
            if let Ok(c) = Cara::de_bytes(EJEMPLO) {
                self.r.caras.poner(ID_EJEMPLO, &c);
            }
        }
        ID_EJEMPLO
    }

    /// La de ejemplo con otro número (para las pruebas de pantalla).
    pub fn cara_de_ejemplo_como(&mut self, id: i32) {
        if let Ok(c) = Cara::de_bytes(EJEMPLO) {
            self.r.caras.poner(id, &c);
        }
    }

    // ------------------------------------------------------------------ staff

    /// `/CARA nombre`: busca `Caras/<nombre>.cara` al lado del juego o espera que suelten el archivo.
    pub fn abrir_cara(&mut self, nombre: &str) {
        let nombre = if nombre.eq_ignore_ascii_case("yo") { self.user.nombre.clone() } else { nombre.to_string() };
        let mut v = VCara { nombre: nombre.clone(), ..Default::default() };
        let archivo = format!("{nombre}.cara");
        let limpio = !nombre.contains(['/', '\\', ':']) && !nombre.contains("..");
        if let Some(b) = limpio.then(|| std::fs::read(crate::config::carpeta_exe().join("Caras").join(&archivo)).ok()).flatten() {
            v.abrir(&archivo, &b);
        }
        self.v.cara = Some(v);
        self.v.al_frente(Vid::Cara);
    }

    pub fn v_cara(&mut self) {
        let Some(v) = self.v.cara.take() else { return };
        let a = r(230.0, 150.0, 340.0, 300.0);
        let (cerrar, y0) = self.ventana_oscura(a, &format!("Cara de {}", v.nombre));
        let c = r(a.x + 20.0, y0 + 4.0, a.w - 40.0, 140.0);
        self.ui.rect_degradado(c, Color::new(0.16, 0.14, 0.11, 0.95), Color::new(0.03, 0.03, 0.02, 0.95));
        self.ui.borde(c, O_DORADO_OSC);
        match &v.dibujos {
            Some((cabeza, retrato)) => {
                if let Some(t) = retrato {
                    self.dibujar_textura_cara(t, None, r(c.x + 14.0, c.y + 22.0, 96.0, 96.0));
                }
                // De frente, de espaldas y los dos perfiles.
                for (k, lado) in [2, 0, 1, 3].into_iter().enumerate() {
                    let x = c.x + if retrato.is_some() { 134.0 } else { 80.0 } + (k % 2) as f32 * 76.0;
                    self.dibujar_textura_cara(cabeza, Some(lado), r(x, c.y + 6.0 + (k / 2) as f32 * 66.0, 64.0, 64.0));
                }
            }
            None => {
                let mut y = c.y + 34.0;
                for l in self.ui.envolver("Soltá acá el archivo .cara, o guardalo en la carpeta Caras del juego con el nombre del personaje.", c.w - 40.0, 13.0) {
                    self.ui.texto_caja(&l, r(c.x, y, c.w, 18.0), Alin::Centro, 13.0, O_TEXTO, false, Trazo::Sombra);
                    y += 18.0;
                }
            }
        }
        let (t, col) = match (&v.error, &v.cara) {
            (e, _) if !e.is_empty() => (format!("{}: {e}", v.archivo), Color::new(1.0, 0.42, 0.36, 1.0)),
            (_, Some(_)) => ("Así la van a ver todos. Fijate que la foto sea de quien la mandó.".to_string(), O_APAGADO),
            _ => (String::new(), O_APAGADO),
        };
        let mut y = c.y + c.h + 10.0;
        for l in self.ui.envolver(&t, c.w, 12.0) {
            self.ui.texto_caja(&l, r(c.x, y, c.w, 16.0), Alin::Centro, 12.0, col, false, Trazo::Sombra);
            y += 16.0;
        }
        let b = r(a.x + a.w / 2.0 - 65.0, a.y + a.h - 46.0, 130.0, 28.0);
        let poner = self.cm_boton(b, "Ponérsela", v.cara.is_some());
        self.fin_oscuro();
        if let Some(cara) = v.cara.as_ref().filter(|_| poner) {
            for k in cara.comandos(&v.nombre) {
                self.comando_extra(k);
            }
        } else if !cerrar {
            self.v.cara = Some(v);
        }
    }
}

/// `cara` en las pruebas de pantalla (`bench.rs`): el personaje con la de ejemplo; `cara ventana`, la
/// ventana del staff; `cara retrato`, el retrato de uno mismo.
pub fn demo(app: &mut App, arg: &str) {
    let Ok(c) = Cara::de_bytes(EJEMPLO) else { return };
    app.r.caras.poner(1, &c);
    app.user.cara = MiCara { id: 1, puesta: true, sin_casco: true };
    let yo = app.mundo.user_char;
    if let Some(p) = app.mundo.personajes.get_mut(&yo) {
        p.cara = 1;
    }
    match arg {
        "ventana" | "vacia" => {
            let mut v = VCara { nombre: "Ana Paz".into(), ..Default::default() };
            if arg == "ventana" {
                v.abrir("Ana Paz.cara", EJEMPLO);
            }
            app.v.cara = Some(v);
        }
        "retrato" => app.ver_retrato_en(app.mundo.user_x, app.mundo.user_y),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_de_ejemplo_se_lee() {
        let c = Cara::de_bytes(EJEMPLO).unwrap();
        assert!(c.retrato.is_some() && c.comandos("Ana").len() > 2);
    }

    #[test]
    fn se_pide_una_vez_y_se_reintenta() {
        let mut c = Caras::default();
        c.hace_falta(5, CABEZA);
        c.hace_falta(5, CABEZA);
        c.hace_falta(0, CABEZA);
        assert_eq!(c.por_pedir(1.0), [(5, CABEZA)]);
        c.hace_falta(5, CABEZA);
        assert!(c.por_pedir(2.0).is_empty());
        assert_eq!(c.por_pedir(1.0 + REINTENTO + 0.1), [(5, CABEZA)]);
        // No existe: no se vuelve a pedir.
        c.recibir(5, CABEZA, &[]);
        c.hace_falta(5, CABEZA);
        assert!(c.por_pedir(100.0).is_empty() && c.dibujo(5, CABEZA).is_none());
    }
}
