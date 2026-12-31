//! "Panel oscuro" (C-195): el estilo de los diálogos y de las pantallas de cuenta.
//!
//! El dueño del juego pidió que los avisos, las confirmaciones, "Conectando…", crear cuenta y
//! recuperar contraseña se vean oscuros como el resto del juego (el pergamino amarillo de
//! `info.jpg` y el de `frmCrearCuenta` quedaban claros al lado del HUD). Es el panel oscuro de
//! antes (fondo casi negro con borde dorado), más trabajado:
//!
//! - fondo de tablas de madera oscura (`assets/clasica/panel-madera.jpg`, repetida 1:1) con las
//!   orillas sombreadas;
//! - marco doble dorado con un bisel claro por dentro y rombos dorados en las esquinas;
//! - título en la serif dorada de las ventanas medievales, con una línea y un rombo debajo;
//! - letra clara y tibia;
//! - botones oscuros con borde dorado ([`Ui::boton_oscuro`]): la letra se ilumina al pasar.

use macroquad::prelude::*;

use crate::ui::{id, r, Alin, Trazo, Ui, R};

/// Letra del panel oscuro: clara y tibia.
pub const O_TEXTO: Color = Color::new(0.94, 0.90, 0.81, 1.0);
/// Dorado de los marcos.
pub const O_DORADO: Color = Color::new(0.80, 0.64, 0.33, 1.0);
/// Dorado apagado (marco interior, separadores).
pub const O_DORADO_OSC: Color = Color::new(0.42, 0.32, 0.16, 1.0);
/// Títulos (el dorado de las ventanas medievales).
pub const O_TITULO: Color = Color::new(0.97, 0.82, 0.50, 1.0);
/// Texto secundario.
pub const O_APAGADO: Color = Color::new(0.64, 0.60, 0.52, 1.0);

impl Ui {
    /// Tablas de madera repetidas 1:1 en `a` (o un degradé oscuro si no está la textura).
    fn madera(&self, a: R) {
        let Some(t) = &self.madera else {
            self.rect_degradado(
                a,
                Color::new(0.14, 0.11, 0.08, 0.98),
                Color::new(0.06, 0.05, 0.04, 0.98),
            );
            return;
        };
        let (tw, th) = (t.width(), t.height());
        let mut y = a.y;
        while y < a.y + a.h {
            let h = th.min(a.y + a.h - y);
            let mut x = a.x;
            while x < a.x + a.w {
                let w = tw.min(a.x + a.w - x);
                self.imagen_parte(t, r(0.0, 0.0, w, h), r(x, y, w, h), WHITE);
                x += w;
            }
            y += h;
        }
    }

    /// Rombo relleno (esquinas y separadores).
    pub fn rombo(&self, cx: f32, cy: f32, rad: f32, c: Color) {
        let p = |dx: f32, dy: f32| vec2(self.x(cx + dx), self.y(cy + dy));
        draw_triangle(p(0.0, -rad), p(rad, 0.0), p(0.0, rad), c);
        draw_triangle(p(0.0, -rad), p(-rad, 0.0), p(0.0, rad), c);
    }

    /// Rombo dorado con contorno oscuro y brillo.
    fn rombo_dorado(&self, cx: f32, cy: f32, rad: f32) {
        self.rombo(cx, cy, rad + 1.2, Color::new(0.05, 0.03, 0.01, 0.95));
        self.rombo(cx, cy, rad, O_DORADO);
        self.rombo(
            cx - rad * 0.22,
            cy - rad * 0.22,
            rad * 0.45,
            Color::new(1.0, 0.93, 0.70, 0.85),
        );
    }

    /// El panel oscuro: sombra, madera, orillas sombreadas, marco dorado doble y rombos en las
    /// esquinas. `a` es el rectángulo exterior.
    pub fn panel_oscuro(&self, a: R) {
        self.rect(
            r(a.x + 4.0, a.y + 5.0, a.w, a.h),
            Color::new(0.0, 0.0, 0.0, 0.50),
        );
        self.madera(a);
        // Orillas más oscuras (viñeta).
        let v = 22.0f32.min(a.h / 3.0);
        let negro = Color::new(0.0, 0.0, 0.0, 0.55);
        let nada = Color::new(0.0, 0.0, 0.0, 0.0);
        self.rect_degradado(r(a.x, a.y, a.w, v), negro, nada);
        self.rect_degradado(r(a.x, a.y + a.h - v, a.w, v), nada, negro);
        self.degradado_h(r(a.x, a.y, v, a.h), negro, nada);
        self.degradado_h(r(a.x + a.w - v, a.y, v, a.h), nada, negro);
        // Marco: negro, dorado, dorado oscuro; y por dentro un filete dorado con bisel.
        self.borde(a, Color::new(0.02, 0.01, 0.0, 1.0));
        self.borde(r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0), O_DORADO);
        self.borde(r(a.x + 2.0, a.y + 2.0, a.w - 4.0, a.h - 4.0), O_DORADO_OSC);
        self.borde(
            r(a.x + 3.0, a.y + 3.0, a.w - 6.0, a.h - 6.0),
            Color::new(0.0, 0.0, 0.0, 0.85),
        );
        let i = r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 12.0);
        self.borde(i, Color::new(0.70, 0.55, 0.28, 0.55));
        self.borde(
            r(i.x + 1.0, i.y + 1.0, i.w - 2.0, i.h - 2.0),
            Color::new(0.0, 0.0, 0.0, 0.45),
        );
        for (x, y) in [
            (a.x + 4.0, a.y + 4.0),
            (a.x + a.w - 4.0, a.y + 4.0),
            (a.x + 4.0, a.y + a.h - 4.0),
            (a.x + a.w - 4.0, a.y + a.h - 4.0),
        ] {
            self.rombo_dorado(x, y, 4.5);
        }
    }

    /// Degradé horizontal (izquierda `c1`, derecha `c2`).
    pub fn degradado_h(&self, a: R, c1: Color, c2: Color) {
        let (x0, y0) = (self.px(self.x(a.x)), self.px(self.y(a.y)));
        let (x1, y1) = (self.px(self.x(a.x + a.w)), self.px(self.y(a.y + a.h)));
        if x1 <= x0 || y1 <= y0 {
            return;
        }
        let v = |x: f32, y: f32, c: Color| Vertex::new(x, y, 0.0, 0.0, 0.0, c);
        draw_mesh(&Mesh {
            vertices: vec![v(x0, y0, c1), v(x1, y0, c2), v(x1, y1, c2), v(x0, y1, c1)],
            indices: vec![0, 1, 2, 0, 2, 3],
            texture: None,
        });
    }

    /// Línea dorada que se desvanece en las puntas, con un rombo en el medio.
    pub fn separador_oscuro(&self, cx: f32, y: f32, w: f32) {
        let mitad = w / 2.0;
        let c = Color::new(O_DORADO.r, O_DORADO.g, O_DORADO.b, 0.85);
        let nada = Color::new(O_DORADO.r, O_DORADO.g, O_DORADO.b, 0.0);
        let g = 1.0;
        self.degradado_h(r(cx - mitad, y, mitad - 6.0, g), nada, c);
        self.degradado_h(r(cx + 6.0, y, mitad - 6.0, g), c, nada);
        self.degradado_h(
            r(cx - mitad, y + g, mitad - 6.0, g),
            Color::new(0.0, 0.0, 0.0, 0.0),
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        self.degradado_h(
            r(cx + 6.0, y + g, mitad - 6.0, g),
            Color::new(0.0, 0.0, 0.0, 0.6),
            Color::new(0.0, 0.0, 0.0, 0.0),
        );
        self.rombo_dorado(cx, y + 0.5, 3.5);
    }

    /// Título dorado centrado en `cx` (arriba en `y`) con el separador debajo, de `ancho`.
    /// Devuelve la `y` donde sigue el contenido.
    pub fn titulo_oscuro(&self, s: &str, cx: f32, y: f32, ancho: f32) -> f32 {
        self.texto_titulo(s, cx, y, 15.0, O_TITULO);
        self.separador_oscuro(cx, y + 23.0, ancho);
        y + 32.0
    }

    /// Botón oscuro con borde dorado. Devuelve `true` al hacer clic.
    pub fn boton_oscuro(&mut self, a: R, texto: &str, habilitado: bool) -> bool {
        self.boton_oscuro_letra(a, texto, habilitado, if a.h < 20.0 { 11.0 } else { 12.5 })
    }

    /// Como [`Ui::boton_oscuro`], con el tamaño de letra `tam`.
    pub fn boton_oscuro_letra(&mut self, a: R, texto: &str, habilitado: bool, tam: f32) -> bool {
        let hid = id(texto) ^ ((a.x as u64) << 20) ^ ((a.y as u64) << 40) ^ 0x05c0;
        let hover = a.contiene(self.mouse) && habilitado;
        let mut ok = false;
        if hover && self.click && !self.click_usado {
            self.click_usado = true;
            self.apretado = Some(hid);
            ok = true;
        }
        let abajo = self.apretado == Some(hid) && self.boton_abajo && hover;
        self.dibujar_boton_oscuro_letra(a, texto, habilitado, hover, abajo, tam);
        ok
    }

    /// Dibuja el botón oscuro (sin manejar el clic).
    pub fn dibujar_boton_oscuro(
        &self,
        a: R,
        texto: &str,
        habilitado: bool,
        hover: bool,
        abajo: bool,
    ) {
        self.dibujar_boton_oscuro_letra(a, texto, habilitado, hover, abajo, if a.h < 20.0 { 11.0 } else { 12.5 });
    }

    fn dibujar_boton_oscuro_letra(&self, a: R, texto: &str, habilitado: bool, hover: bool, abajo: bool, tam: f32) {
        let (c1, c2) = if !habilitado {
            (
                Color::new(0.13, 0.12, 0.11, 0.95),
                Color::new(0.07, 0.07, 0.06, 0.95),
            )
        } else if abajo {
            (
                Color::new(0.07, 0.05, 0.03, 1.0),
                Color::new(0.20, 0.15, 0.08, 1.0),
            )
        } else if hover {
            (
                Color::new(0.36, 0.27, 0.13, 1.0),
                Color::new(0.14, 0.10, 0.05, 1.0),
            )
        } else {
            (
                Color::new(0.24, 0.18, 0.10, 1.0),
                Color::new(0.08, 0.06, 0.04, 1.0),
            )
        };
        self.rect(
            r(a.x + 1.0, a.y + 2.0, a.w, a.h),
            Color::new(0.0, 0.0, 0.0, 0.45),
        );
        self.rect_degradado(a, c1, c2);
        self.borde(a, Color::new(0.03, 0.02, 0.01, 1.0));
        let marco = if !habilitado {
            Color::new(0.35, 0.31, 0.25, 1.0)
        } else if hover {
            Color::new(1.0, 0.84, 0.48, 1.0)
        } else {
            O_DORADO
        };
        let i = r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0);
        self.borde(i, marco);
        // Brillo de arriba (o sombra si está apretado).
        let brillo = if abajo {
            Color::new(0.0, 0.0, 0.0, 0.5)
        } else {
            Color::new(1.0, 0.90, 0.65, if hover { 0.40 } else { 0.22 })
        };
        self.rect(r(i.x + 1.0, i.y + 1.0, i.w - 2.0, 1.0), brillo);
        let col = if !habilitado {
            O_APAGADO
        } else if hover {
            Color::new(1.0, 0.92, 0.70, 1.0)
        } else {
            O_TITULO
        };
        let d = if abajo { 1.0 } else { 0.0 };
        self.texto_caja(
            texto,
            r(a.x + 3.0 + d, a.y + d, a.w - 6.0, a.h),
            Alin::Centro,
            tam,
            col,
            true,
            Trazo::Sombra,
        );
    }
}

/// Medidas del diálogo oscuro para un texto de `lineas` renglones y una fila de botones.
pub struct MedidasDialogo {
    pub caja: R,
    pub texto_y: f32,
    pub botones_y: f32,
}

/// Ancho del texto dentro del diálogo.
pub const DIALOGO_TEXTO_W: f32 = 300.0;
/// Alto de un renglón del diálogo.
pub const DIALOGO_RENGLON: f32 = 17.0;
/// Letra del diálogo.
pub const DIALOGO_LETRA: f32 = 13.0;

/// Caja del diálogo centrada en la pantalla de 800×600 (con o sin título).
pub fn medidas_dialogo(lineas: usize, con_titulo: bool) -> MedidasDialogo {
    let w = DIALOGO_TEXTO_W + 44.0;
    let arriba = if con_titulo { 50.0 } else { 26.0 };
    let texto_h = (lineas.max(1) as f32 * DIALOGO_RENGLON).max(34.0);
    let h = arriba + texto_h + 18.0 + 28.0 + 20.0;
    let caja = r(
        ((800.0 - w) / 2.0).round(),
        ((600.0 - h) / 2.0).round(),
        w,
        h,
    );
    MedidasDialogo {
        caja,
        texto_y: caja.y + arriba,
        botones_y: caja.y + h - 20.0 - 28.0,
    }
}

impl crate::app::App {
    /// Ventana con el panel oscuro: `a` es el rectángulo exterior. Dibuja el panel, el título y
    /// la X de cerrar, y deja los controles (campos, botones) con el estilo oscuro hasta
    /// [`crate::app::App::fin_oscuro`]. Devuelve (se apretó la X, `y` donde empieza el
    /// contenido).
    pub fn ventana_oscura(&mut self, a: R, titulo: &str) -> (bool, f32) {
        self.zonas.push(a);
        self.ui.panel_oscuro(a);
        let y = self
            .ui
            .titulo_oscuro(titulo, a.x + a.w / 2.0, a.y + 14.0, a.w - 90.0);
        let x = r(a.x + a.w - 30.0, a.y + 13.0, 18.0, 18.0);
        let hover = x.contiene(self.ui.mouse);
        self.ui.rect(
            x,
            if hover {
                Color::new(0.45, 0.10, 0.05, 0.95)
            } else {
                Color::new(0.0, 0.0, 0.0, 0.45)
            },
        );
        self.ui.borde(
            x,
            if hover {
                Color::new(1.0, 0.84, 0.48, 1.0)
            } else {
                O_DORADO_OSC
            },
        );
        let g = 1.6f32.max(1.5 / self.ui.escala);
        let c = if hover { WHITE } else { O_DORADO };
        let (cx, cy, m) = (x.x + x.w / 2.0, x.y + x.h / 2.0, 4.5);
        draw_line(
            self.ui.x(cx - m),
            self.ui.y(cy - m),
            self.ui.x(cx + m),
            self.ui.y(cy + m),
            g * self.ui.escala,
            c,
        );
        draw_line(
            self.ui.x(cx - m),
            self.ui.y(cy + m),
            self.ui.x(cx + m),
            self.ui.y(cy - m),
            g * self.ui.escala,
            c,
        );
        let mut cerro = false;
        if hover && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            cerro = true;
        }
        self.estilo_oscuro = Some((self.ui.windows, self.ui.medieval, self.ui.oscuro));
        self.ui.windows = false;
        self.ui.medieval = true;
        self.ui.oscuro = true;
        (cerro, y)
    }

    /// Vuelve al estilo de controles de antes de [`crate::app::App::ventana_oscura`].
    pub fn fin_oscuro(&mut self) {
        if let Some((w, m, o)) = self.estilo_oscuro.take() {
            (self.ui.windows, self.ui.medieval, self.ui.oscuro) = (w, m, o);
        }
    }

    /// Etiqueta de un campo del panel oscuro.
    pub fn etiqueta_oscura(&self, s: &str, x: f32, y: f32) {
        self.ui.texto_caja(
            s,
            r(x, y, 400.0, 15.0),
            Alin::Izq,
            12.0,
            O_TITULO,
            true,
            Trazo::Sombra,
        );
    }

    /// Recuadro de aviso sobre el panel oscuro: `tipo` 0 = error, 1 = éxito, 2 = información.
    /// Devuelve el alto usado.
    pub fn aviso_oscuro(&self, m: &str, a: R, tipo: u8) -> f32 {
        let (fondo, borde) = match tipo {
            1 => (
                Color::new(0.05, 0.22, 0.07, 0.88),
                Color::new(0.45, 0.85, 0.40, 0.9),
            ),
            2 => (Color::new(0.06, 0.06, 0.05, 0.85), O_DORADO_OSC),
            _ => (
                Color::new(0.30, 0.05, 0.03, 0.88),
                Color::new(0.95, 0.45, 0.30, 0.9),
            ),
        };
        let lineas = self.ui.envolver(m, a.w - 16.0, 12.0);
        let lineas: Vec<&String> = lineas.iter().take(3).collect();
        let h = (lineas.len() as f32 * 15.0 + 10.0).max(a.h);
        let caja = r(a.x, a.y, a.w, h);
        self.ui.rect(caja, fondo);
        self.ui.borde(caja, borde);
        let y0 = caja.y + ((h - lineas.len() as f32 * 15.0) / 2.0).round();
        for (i, l) in lineas.iter().enumerate() {
            let col = if tipo == 2 {
                O_TEXTO
            } else {
                Color::new(1.0, 0.93, 0.86, 1.0)
            };
            self.ui.texto_caja(
                l,
                r(caja.x + 8.0, y0 + i as f32 * 15.0, caja.w - 16.0, 15.0),
                Alin::Centro,
                12.0,
                col,
                tipo != 2,
                Trazo::Sombra,
            );
        }
        h
    }

    /// Diálogo con el panel oscuro: título opcional, el texto centrado y una fila de botones
    /// oscuros. Devuelve el índice del botón apretado.
    pub fn dialogo_oscuro(
        &mut self,
        titulo: Option<&str>,
        texto: &str,
        botones: &[&str],
    ) -> Option<usize> {
        let lineas = self.ui.envolver(texto, DIALOGO_TEXTO_W, DIALOGO_LETRA);
        // Muy largo: los renglones de más se cortan (no pasa con los avisos del juego).
        let lineas: Vec<String> = lineas.into_iter().take(16).collect();
        let m = medidas_dialogo(lineas.len(), titulo.is_some());
        let a = m.caja;
        self.zonas.push(a);
        self.ui.panel_oscuro(a);
        if let Some(t) = titulo {
            self.ui
                .titulo_oscuro(t, a.x + a.w / 2.0, a.y + 14.0, a.w - 70.0);
        }
        let alto_texto = lineas.len() as f32 * DIALOGO_RENGLON;
        let caja_texto = (m.botones_y - 18.0) - m.texto_y;
        let y0 = m.texto_y + ((caja_texto - alto_texto) / 2.0).max(0.0).round();
        for (i, l) in lineas.iter().enumerate() {
            let c = r(
                a.x + 22.0,
                y0 + i as f32 * DIALOGO_RENGLON,
                DIALOGO_TEXTO_W,
                DIALOGO_RENGLON,
            );
            self.ui.texto_caja(
                l,
                c,
                Alin::Centro,
                DIALOGO_LETRA,
                O_TEXTO,
                false,
                Trazo::Sombra,
            );
        }
        let n = botones.len().max(1) as f32;
        let bw = if botones.len() > 1 { 118.0 } else { 128.0 };
        let sep = 16.0;
        let total = n * bw + (n - 1.0) * sep;
        let mut x = a.x + (a.w - total) / 2.0;
        let mut res = None;
        for (i, b) in botones.iter().enumerate() {
            if self
                .ui
                .boton_oscuro(r(x.round(), m.botones_y, bw, 28.0), b, true)
            {
                res = Some(i);
            }
            x += bw + sep;
        }
        res
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El diálogo entra en la pantalla, el texto queda entre el título y los botones y crece
    /// con los renglones.
    #[test]
    fn medidas_del_dialogo() {
        for con_titulo in [false, true] {
            let mut alto = 0.0;
            for n in [1, 2, 5, 16] {
                let m = medidas_dialogo(n, con_titulo);
                assert!(
                    m.caja.x >= 0.0
                        && m.caja.y >= 0.0
                        && m.caja.x + m.caja.w <= 800.0
                        && m.caja.y + m.caja.h <= 600.0,
                    "{n}"
                );
                assert!(
                    m.texto_y + n as f32 * DIALOGO_RENGLON <= m.botones_y - 10.0,
                    "{n}"
                );
                assert!(m.caja.h >= alto);
                alto = m.caja.h;
            }
        }
        assert!(medidas_dialogo(1, true).texto_y > medidas_dialogo(1, false).texto_y);
    }
}
