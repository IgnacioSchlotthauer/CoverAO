//! Interfaz inmediata sobre un lienzo virtual de 800×600 (el tamaño del cliente VB6) que se
//! agranda a la ventana manteniendo la proporción. Los textos se dibujan al tamaño real de la
//! pantalla para que se vean nítidos.

use macroquad::prelude::*;

pub const ANCHO: f32 = 800.0;
pub const ALTO: f32 = 600.0;

pub const C_FONDO: Color = Color::new(0.07, 0.06, 0.05, 0.94);
pub const C_FONDO2: Color = Color::new(0.13, 0.11, 0.09, 0.96);
pub const C_BORDE: Color = Color::new(0.62, 0.50, 0.28, 1.0);
pub const C_BORDE_OSCURO: Color = Color::new(0.30, 0.24, 0.14, 1.0);
pub const C_TEXTO: Color = Color::new(0.92, 0.88, 0.78, 1.0);
pub const C_TITULO: Color = Color::new(0.98, 0.82, 0.45, 1.0);
pub const C_GRIS: Color = Color::new(0.6, 0.6, 0.6, 1.0);
pub const C_SELEC: Color = Color::new(0.55, 0.40, 0.15, 0.55);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

pub const fn r(x: f32, y: f32, w: f32, h: f32) -> R {
    R { x, y, w, h }
}

impl R {
    pub fn contiene(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y < self.y + self.h
    }
}

/// Opciones de un campo de texto.
#[derive(Clone, Copy, Default)]
pub struct OpcCampo {
    pub clave: bool,
    pub max: usize,
    pub solo_numeros: bool,
}

pub struct Ui {
    pub escala: f32,
    pub ox: f32,
    pub oy: f32,
    /// Posición del mouse en el lienzo virtual.
    pub mouse: Vec2,
    pub click: bool,
    pub click_der: bool,
    pub soltado: bool,
    pub doble_click: bool,
    pub rueda: f32,
    pub boton_abajo: bool,
    /// Algo de la interfaz ya usó el click de este cuadro.
    pub click_usado: bool,
    pub foco: Option<u64>,
    campos_previos: Vec<u64>,
    campos: Vec<u64>,
    chars: Vec<char>,
    ultimo_click: (f64, Vec2),
    borrar_desde: f64,
    borrar_ultimo: f64,
    pub tab: bool,
    pub enter: bool,
    pub escape: bool,
    pub fuente: Font,
    pub negrita: Font,
    /// Texto de ayuda (tooltip) a dibujar al final del cuadro.
    pub ayuda: Option<String>,
    /// Ids de botones apretados (para dibujar el estado presionado).
    pub apretado: Option<u64>,
    /// Cuadros seguidos en que el campo con foco no se dibujó (se suelta el foco a los 2).
    foco_huerfano: u8,
    /// Campos de texto como los del cliente viejo (fondo negro, borde gris, letras blancas).
    pub clasico: bool,
    /// Controles con el aspecto de Windows clásico (los formularios VB6 sin imagen de fondo:
    /// gris, barra de título azul, listas y campos blancos, letra negra).
    pub windows: bool,
    /// Colores (fondo, texto) del próximo [`Ui::campo`], para los `TextBox` del viejo con
    /// `BackColor` propio (gris en comercio y bóveda). Se consume en ese campo.
    pub campo_colores: Option<(Color, Color)>,
}

/// Colores de los controles de Windows clásico.
pub const W_GRIS: Color = Color::new(212.0 / 255.0, 208.0 / 255.0, 200.0 / 255.0, 1.0);
pub const W_SOMBRA: Color = Color::new(128.0 / 255.0, 128.0 / 255.0, 128.0 / 255.0, 1.0);
pub const W_OSCURO: Color = Color::new(64.0 / 255.0, 64.0 / 255.0, 64.0 / 255.0, 1.0);
pub const W_AZUL: Color = Color::new(10.0 / 255.0, 36.0 / 255.0, 106.0 / 255.0, 1.0);
pub const W_SELEC: Color = Color::new(0.0, 0.0, 128.0 / 255.0, 1.0);

/// Entrada de un cuadro guardada mientras un aviso la tapa (ver [`Ui::tomar_entrada`]).
#[derive(Default)]
pub struct Entrada {
    click: bool,
    click_der: bool,
    doble_click: bool,
    rueda: f32,
    tab: bool,
    enter: bool,
    escape: bool,
    chars: Vec<char>,
}

/// Hash simple para ids de widgets.
pub fn id(s: &str) -> u64 {
    let mut h: u64 = 1469598103934665603;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(1099511628211);
    }
    h
}

impl Ui {
    pub fn new(fuente: Font, negrita: Font) -> Ui {
        Ui {
            escala: 1.0,
            ox: 0.0,
            oy: 0.0,
            mouse: Vec2::ZERO,
            click: false,
            click_der: false,
            soltado: false,
            doble_click: false,
            rueda: 0.0,
            boton_abajo: false,
            click_usado: false,
            foco: None,
            campos_previos: Vec::new(),
            campos: Vec::new(),
            chars: Vec::new(),
            ultimo_click: (0.0, Vec2::ZERO),
            borrar_desde: 0.0,
            borrar_ultimo: 0.0,
            tab: false,
            enter: false,
            escape: false,
            fuente,
            negrita,
            ayuda: None,
            apretado: None,
            foco_huerfano: 0,
            clasico: false,
            windows: false,
            campo_colores: None,
        }
    }

    /// Al principio de cada cuadro: escala, mouse y teclado.
    pub fn comenzar(&mut self) {
        let (sw, sh) = (screen_width().max(1.0), screen_height().max(1.0));
        self.escala = (sw / ANCHO).min(sh / ALTO).max(0.1);
        self.ox = ((sw - ANCHO * self.escala) / 2.0).floor();
        self.oy = ((sh - ALTO * self.escala) / 2.0).floor();
        let (mx, my) = mouse_position();
        self.mouse = vec2((mx - self.ox) / self.escala, (my - self.oy) / self.escala);
        self.click = is_mouse_button_pressed(MouseButton::Left);
        self.click_der = is_mouse_button_pressed(MouseButton::Right);
        self.soltado = is_mouse_button_released(MouseButton::Left);
        self.boton_abajo = is_mouse_button_down(MouseButton::Left);
        self.doble_click = false;
        if self.click {
            let t = get_time();
            if t - self.ultimo_click.0 < 0.35 && self.ultimo_click.1.distance(self.mouse) < 6.0 {
                self.doble_click = true;
                self.ultimo_click.0 = 0.0;
            } else {
                self.ultimo_click = (t, self.mouse);
            }
        }
        self.rueda = mouse_wheel().1;
        self.click_usado = false;
        self.chars.clear();
        while let Some(c) = get_char_pressed() {
            if !c.is_control() {
                self.chars.push(c);
            }
        }
        self.tab = is_key_pressed(KeyCode::Tab);
        self.enter = is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter);
        self.escape = is_key_pressed(KeyCode::Escape);
        if self.tab && !self.campos_previos.is_empty() {
            let i = self
                .foco
                .and_then(|f| self.campos_previos.iter().position(|&x| x == f))
                .map(|i| (i + 1) % self.campos_previos.len())
                .unwrap_or(0);
            self.foco = Some(self.campos_previos[i]);
        }
        self.campos_previos = std::mem::take(&mut self.campos);
        self.ayuda = None;
        if !self.boton_abajo && !self.click {
            self.apretado = None;
        }
    }

    /// Al final del cuadro: dibuja la ayuda emergente.
    pub fn terminar(&mut self) {
        match self.foco {
            Some(f) if !self.campos.contains(&f) => {
                self.foco_huerfano += 1;
                if self.foco_huerfano >= 2 {
                    self.foco = None;
                    self.foco_huerfano = 0;
                }
            }
            _ => self.foco_huerfano = 0,
        }
        if let Some(a) = self.ayuda.take() {
            let w = self.ancho_texto(&a, 12.0) + 10.0;
            let x = (self.mouse.x + 14.0).min(ANCHO - w - 2.0);
            let y = (self.mouse.y + 16.0).min(ALTO - 20.0);
            self.rect(r(x, y, w, 18.0), Color::new(0.0, 0.0, 0.0, 0.9));
            self.borde(r(x, y, w, 18.0), C_BORDE_OSCURO);
            self.texto(&a, x + 5.0, y + 3.0, 12.0, C_TEXTO);
        }
    }

    pub fn x(&self, v: f32) -> f32 {
        self.ox + v * self.escala
    }
    pub fn y(&self, v: f32) -> f32 {
        self.oy + v * self.escala
    }
    pub fn s(&self, v: f32) -> f32 {
        v * self.escala
    }

    /// Si `tapar`, saca el mouse y el teclado de este cuadro (lo que se dibuje hasta
    /// [`Ui::devolver_entrada`] no los ve): así un aviso encima no deja que el click o el Enter
    /// lleguen a la pantalla de abajo.
    pub fn tomar_entrada(&mut self, tapar: bool) -> Option<Entrada> {
        if !tapar {
            return None;
        }
        let e = Entrada {
            click: std::mem::take(&mut self.click),
            click_der: std::mem::take(&mut self.click_der),
            doble_click: std::mem::take(&mut self.doble_click),
            rueda: std::mem::take(&mut self.rueda),
            tab: std::mem::take(&mut self.tab),
            enter: std::mem::take(&mut self.enter),
            escape: std::mem::take(&mut self.escape),
            chars: std::mem::take(&mut self.chars),
        };
        Some(e)
    }

    pub fn devolver_entrada(&mut self, e: Option<Entrada>) {
        if let Some(e) = e {
            self.click = e.click;
            self.click_der = e.click_der;
            self.doble_click = e.doble_click;
            self.rueda = e.rueda;
            self.tab = e.tab;
            self.enter = e.enter;
            self.escape = e.escape;
            self.chars = e.chars;
            self.click_usado = false;
        }
    }

    /// Recorta lo que se dibuje después a la zona `a` (coordenadas 800×600); `None` lo quita.
    pub fn recortar(&self, a: Option<R>) {
        let dpi = macroquad::miniquad::window::dpi_scale();
        let clip = a.map(|a| {
            (
                (self.x(a.x) * dpi).round() as i32,
                (self.y(a.y) * dpi).round() as i32,
                (self.s(a.w) * dpi).round() as i32,
                (self.s(a.h) * dpi).round() as i32,
            )
        });
        unsafe { get_internal_gl() }.quad_gl.scissor(clip);
    }

    pub fn rect(&self, a: R, c: Color) {
        draw_rectangle(self.x(a.x), self.y(a.y), self.s(a.w), self.s(a.h), c);
    }

    pub fn borde(&self, a: R, c: Color) {
        draw_rectangle_lines(self.x(a.x), self.y(a.y), self.s(a.w), self.s(a.h), self.s(1.0).max(1.0), c);
    }


    pub fn imagen(&self, t: &Texture2D, a: R, c: Color) {
        draw_texture_ex(
            t,
            self.x(a.x),
            self.y(a.y),
            c,
            DrawTextureParams {
                dest_size: Some(vec2(self.s(a.w), self.s(a.h))),
                ..Default::default()
            },
        );
    }

    fn params(&self, tam: f32, color: Color, negrita: bool) -> TextParams<'_> {
        TextParams {
            font: Some(if negrita { &self.negrita } else { &self.fuente }),
            font_size: (tam * self.escala).round().clamp(4.0, 200.0) as u16,
            font_scale: 1.0,
            color,
            ..Default::default()
        }
    }

    /// Texto con la esquina superior izquierda en (x, y). `tam` en píxeles del lienzo.
    pub fn texto(&self, s: &str, x: f32, y: f32, tam: f32, c: Color) {
        self.texto_ex(s, x, y, tam, c, false);
    }

    pub fn texto_ex(&self, s: &str, x: f32, y: f32, tam: f32, c: Color, negrita: bool) {
        if s.is_empty() {
            return;
        }
        let c = self.color_texto(c);
        let p = self.params(tam, c, negrita);
        draw_text_ex(s, self.x(x).round(), self.y(y + tam * 0.82).round(), p);
    }

    /// Con [`Ui::windows`], los colores de texto de la interfaz nueva (claros sobre fondo oscuro)
    /// pasan a los de Windows (negro sobre gris).
    fn color_texto(&self, c: Color) -> Color {
        if !self.windows {
            return c;
        }
        if c == C_TEXTO || c == C_TITULO {
            BLACK
        } else if c == C_GRIS {
            W_SOMBRA
        } else {
            c
        }
    }

    /// Borde 3D de Windows: `alto` = levantado (botones, ventanas), si no hundido (campos).
    pub fn borde3d(&self, a: R, alto: bool) {
        let (c1, c2, c3, c4) = if alto { (W_GRIS, WHITE, W_OSCURO, W_SOMBRA) } else { (W_SOMBRA, W_OSCURO, WHITE, W_GRIS) };
        let lado = |x: f32, y: f32, w: f32, h: f32, c: Color| self.rect(r(x, y, w, h), c);
        lado(a.x, a.y, a.w, 1.0, c1);
        lado(a.x, a.y, 1.0, a.h, c1);
        lado(a.x + 1.0, a.y + 1.0, a.w - 2.0, 1.0, c2);
        lado(a.x + 1.0, a.y + 1.0, 1.0, a.h - 2.0, c2);
        lado(a.x, a.y + a.h - 1.0, a.w, 1.0, c3);
        lado(a.x + a.w - 1.0, a.y, 1.0, a.h, c3);
        lado(a.x + 1.0, a.y + a.h - 2.0, a.w - 2.0, 1.0, c4);
        lado(a.x + a.w - 2.0, a.y + 1.0, 1.0, a.h - 2.0, c4);
    }

    /// Marco con título (`Frame` de VB).
    pub fn marco(&self, a: R, titulo: &str) {
        self.rect(r(a.x, a.y + 6.0, a.w, 1.0), W_SOMBRA);
        self.rect(r(a.x, a.y + 6.0, 1.0, a.h - 6.0), W_SOMBRA);
        self.rect(r(a.x, a.y + a.h - 2.0, a.w, 1.0), W_SOMBRA);
        self.rect(r(a.x + a.w - 2.0, a.y + 6.0, 1.0, a.h - 6.0), W_SOMBRA);
        self.rect(r(a.x + 1.0, a.y + 7.0, a.w - 3.0, 1.0), WHITE);
        self.rect(r(a.x + 1.0, a.y + 7.0, 1.0, a.h - 9.0), WHITE);
        self.rect(r(a.x, a.y + a.h - 1.0, a.w, 1.0), WHITE);
        self.rect(r(a.x + a.w - 1.0, a.y + 6.0, 1.0, a.h - 6.0), WHITE);
        if !titulo.is_empty() {
            let w = self.ancho_texto(titulo, 11.0);
            self.rect(r(a.x + 7.0, a.y, w + 4.0, 13.0), W_GRIS);
            self.texto(titulo, a.x + 9.0, a.y, 11.0, BLACK);
        }
    }

    /// Texto con contorno oscuro (nombres y diálogos sobre el mapa).
    pub fn texto_contorno(&self, s: &str, x: f32, y: f32, tam: f32, c: Color, negrita: bool) {
        if s.is_empty() {
            return;
        }
        let sombra = Color::new(0.0, 0.0, 0.0, c.a * 0.85);
        let d = (self.escala * 0.9).max(1.0);
        let bx = self.x(x).round();
        let by = self.y(y + tam * 0.82).round();
        for (dx, dy) in [(-d, 0.0), (d, 0.0), (0.0, -d), (0.0, d)] {
            draw_text_ex(s, bx + dx, by + dy, self.params(tam, sombra, negrita));
        }
        draw_text_ex(s, bx, by, self.params(tam, c, negrita));
    }

    pub fn ancho_texto(&self, s: &str, tam: f32) -> f32 {
        self.ancho_texto_ex(s, tam, false)
    }

    pub fn ancho_texto_ex(&self, s: &str, tam: f32, negrita: bool) -> f32 {
        let fs = (tam * self.escala).round().clamp(4.0, 200.0) as u16;
        let f = if negrita { &self.negrita } else { &self.fuente };
        measure_text(s, Some(f), fs, 1.0).width / self.escala
    }

    pub fn texto_centrado(&self, s: &str, cx: f32, y: f32, tam: f32, c: Color) {
        let w = self.ancho_texto(s, tam);
        self.texto(s, cx - w / 2.0, y, tam, c);
    }

    /// Parte un texto en líneas que entren en `ancho`.
    pub fn envolver(&self, s: &str, ancho: f32, tam: f32) -> Vec<String> {
        let mut out = Vec::new();
        for parrafo in s.split('\n') {
            let mut linea = String::new();
            for palabra in parrafo.split(' ') {
                let prueba = if linea.is_empty() {
                    palabra.to_string()
                } else {
                    format!("{linea} {palabra}")
                };
                if self.ancho_texto(&prueba, tam) > ancho && !linea.is_empty() {
                    out.push(std::mem::take(&mut linea));
                    linea = palabra.to_string();
                } else {
                    linea = prueba;
                }
                // Palabras más largas que la línea: se cortan.
                while self.ancho_texto(&linea, tam) > ancho && linea.chars().count() > 1 {
                    let mut corte = linea.clone();
                    let mut resto = String::new();
                    while self.ancho_texto(&corte, tam) > ancho && corte.chars().count() > 1 {
                        let c = corte.pop().unwrap_or(' ');
                        resto.insert(0, c);
                    }
                    out.push(corte);
                    linea = resto;
                }
            }
            out.push(linea);
        }
        out
    }

    /// Marco con fondo y borde dorado.
    pub fn panel(&self, a: R) {
        if self.windows {
            self.rect(a, W_GRIS);
            self.borde3d(a, true);
            return;
        }
        self.rect(a, C_FONDO);
        self.borde(a, C_BORDE);
        self.borde(r(a.x + 2.0, a.y + 2.0, a.w - 4.0, a.h - 4.0), C_BORDE_OSCURO);
    }

    /// Ventana con título. Devuelve `true` si se apretó la cruz de cerrar.
    pub fn ventana(&mut self, a: R, titulo: &str) -> bool {
        if self.windows {
            return self.ventana_windows(a, titulo);
        }
        self.panel(a);
        self.rect(r(a.x + 3.0, a.y + 3.0, a.w - 6.0, 20.0), C_FONDO2);
        self.texto_ex(titulo, a.x + 10.0, a.y + 6.0, 13.0, C_TITULO, true);
        let cerrar = r(a.x + a.w - 22.0, a.y + 5.0, 16.0, 16.0);
        let hover = cerrar.contiene(self.mouse);
        self.rect(cerrar, if hover { Color::new(0.5, 0.1, 0.1, 1.0) } else { C_FONDO });
        self.borde(cerrar, C_BORDE_OSCURO);
        self.texto_centrado("x", cerrar.x + 8.0, cerrar.y + 1.0, 12.0, C_TEXTO);
        let mut cerro = false;
        if self.click && hover && !self.click_usado {
            self.click_usado = true;
            cerro = true;
        }
        // El click dentro de la ventana NO se consume acá: lo usan los controles que se dibujan
        // después. Lo que está debajo se protege con las zonas del cuadro anterior.
        cerro
    }

    /// Ventana de Windows clásico: `a` es el área de cliente (como `ClientWidth/Height` del
    /// formulario) y la barra de título de 18 px va arriba, por fuera.
    fn ventana_windows(&mut self, a: R, titulo: &str) -> bool {
        let marco = r(a.x - 3.0, a.y - 22.0, a.w + 6.0, a.h + 25.0);
        self.rect(marco, W_GRIS);
        self.borde3d(marco, true);
        self.rect(r(a.x, a.y - 19.0, a.w, 18.0), W_AZUL);
        self.texto_ex(titulo, a.x + 4.0, a.y - 16.0, 11.0, WHITE, true);
        let cerrar = r(a.x + a.w - 18.0, a.y - 17.0, 16.0, 14.0);
        self.rect(cerrar, W_GRIS);
        self.borde3d(cerrar, !(cerrar.contiene(self.mouse) && self.boton_abajo));
        self.texto_centrado("x", cerrar.x + 8.0, cerrar.y + 0.0, 11.0, BLACK);
        let mut cerro = false;
        if self.click && cerrar.contiene(self.mouse) && !self.click_usado {
            self.click_usado = true;
            cerro = true;
        }
        cerro
    }

    /// Botón con texto. Devuelve `true` al hacer click.
    pub fn boton(&mut self, a: R, texto: &str) -> bool {
        self.boton_ex(a, texto, true)
    }

    pub fn boton_ex(&mut self, a: R, texto: &str, habilitado: bool) -> bool {
        let hid = id(texto) ^ ((a.x as u64) << 20) ^ ((a.y as u64) << 40);
        let hover = a.contiene(self.mouse) && habilitado;
        let mut ok = false;
        if hover && self.click && !self.click_usado {
            self.click_usado = true;
            self.apretado = Some(hid);
            ok = true;
        }
        let presionado = self.apretado == Some(hid) && self.boton_abajo;
        if self.windows {
            self.rect(a, W_GRIS);
            self.borde3d(a, !(presionado && hover));
            let tam = 11.0;
            let w = self.ancho_texto(texto, tam);
            let d = if presionado && hover { 1.0 } else { 0.0 };
            let (x, y) = (a.x + (a.w - w) / 2.0 + d, a.y + (a.h - tam) / 2.0 - 1.0 + d);
            if habilitado {
                self.texto(texto, x, y, tam, BLACK);
            } else {
                self.texto(texto, x + 1.0, y + 1.0, tam, WHITE);
                self.texto(texto, x, y, tam, W_SOMBRA);
            }
            return ok;
        }
        let fondo = if !habilitado {
            Color::new(0.12, 0.12, 0.12, 0.9)
        } else if presionado {
            Color::new(0.30, 0.22, 0.10, 1.0)
        } else if hover {
            Color::new(0.24, 0.19, 0.11, 1.0)
        } else {
            Color::new(0.16, 0.13, 0.09, 1.0)
        };
        self.rect(a, fondo);
        self.borde(a, if hover { C_TITULO } else { C_BORDE });
        let tam = if a.h < 18.0 { 11.0 } else { 13.0 };
        let w = self.ancho_texto(texto, tam);
        let col = if habilitado { C_TEXTO } else { C_GRIS };
        self.texto(texto, a.x + (a.w - w) / 2.0, a.y + (a.h - tam) / 2.0 - 1.0, tam, col);
        ok
    }

    /// Casilla de verificación.
    pub fn casilla(&mut self, x: f32, y: f32, texto: &str, valor: &mut bool) -> bool {
        let caja = r(x, y, 14.0, 14.0);
        let w = self.ancho_texto(texto, 12.0);
        let zona = r(x, y, 20.0 + w, 14.0);
        if self.windows {
            let caja = r(x, y, 13.0, 13.0);
            self.rect(caja, WHITE);
            self.borde3d(caja, false);
            if *valor {
                for k in 0..3 {
                    let k = k as f32;
                    self.rect(r(x + 3.0 + k, y + 5.0 + k, 1.0, 3.0), BLACK);
                    self.rect(r(x + 6.0 + k, y + 6.0 - k, 1.0, 3.0), BLACK);
                }
                self.rect(r(x + 9.0, y + 3.0, 1.0, 3.0), BLACK);
            }
            self.texto(texto, x + 18.0, y, 11.0, BLACK);
            if self.click && !self.click_usado && zona.contiene(self.mouse) {
                self.click_usado = true;
                *valor = !*valor;
                return true;
            }
            return false;
        }
        self.rect(caja, C_FONDO2);
        self.borde(caja, C_BORDE);
        if *valor {
            self.rect(r(x + 3.0, y + 3.0, 8.0, 8.0), C_TITULO);
        }
        self.texto(texto, x + 20.0, y, 12.0, C_TEXTO);
        if self.click && !self.click_usado && zona.contiene(self.mouse) {
            self.click_usado = true;
            *valor = !*valor;
            return true;
        }
        false
    }

    /// Campo de texto editable. Devuelve `true` si se apretó Enter con el foco puesto.
    pub fn campo(&mut self, nombre: &str, a: R, valor: &mut String, o: OpcCampo) -> bool {
        let fid = id(nombre);
        self.campos.push(fid);
        if self.click && !self.click_usado && a.contiene(self.mouse) {
            self.foco = Some(fid);
            self.click_usado = true;
        }
        let con_foco = self.foco == Some(fid);
        let propios = self.campo_colores.take();
        if let Some((fondo, _)) = propios {
            self.rect(a, fondo);
        } else if self.windows {
            self.rect(a, WHITE);
            self.borde3d(a, false);
        } else {
            self.rect(a, Color::new(0.02, 0.02, 0.02, 0.95));
        }
        if self.windows || propios.is_some() {
        } else if self.clasico {
            self.borde(a, Color::from_rgba(110, 110, 110, 255));
        } else {
            self.borde(a, if con_foco { C_TITULO } else { C_BORDE_OSCURO });
        }
        let mut enter = false;
        if con_foco {
            for &c in &self.chars {
                if o.max > 0 && valor.chars().count() >= o.max {
                    break;
                }
                if o.solo_numeros && !c.is_ascii_digit() {
                    continue;
                }
                valor.push(c);
            }
            let t = get_time();
            if is_key_pressed(KeyCode::Backspace) {
                valor.pop();
                self.borrar_desde = t;
                self.borrar_ultimo = t;
            } else if is_key_down(KeyCode::Backspace)
                && t - self.borrar_desde > 0.45
                && t - self.borrar_ultimo > 0.04
            {
                valor.pop();
                self.borrar_ultimo = t;
            }
            if (is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl))
                && is_key_pressed(KeyCode::V)
            {
                if let Some(p) = pegar() {
                    for c in p.chars().filter(|c| !c.is_control()) {
                        if o.max > 0 && valor.chars().count() >= o.max {
                            break;
                        }
                        valor.push(c);
                    }
                }
            }
            enter = self.enter;
        }
        let mostrado: String = if o.clave {
            "*".repeat(valor.chars().count())
        } else {
            valor.clone()
        };
        let tam = if self.clasico || self.windows { (a.h - 6.0).clamp(10.0, 12.0) } else { (a.h - 8.0).clamp(10.0, 14.0) };
        // Si no entra, se muestra el final.
        let mut vis = mostrado.clone();
        while self.ancho_texto(&vis, tam) > a.w - 10.0 && !vis.is_empty() {
            vis.remove(0);
        }
        let ty = a.y + (a.h - tam) / 2.0 - 1.0;
        let col = if let Some((_, t)) = propios { t } else if self.windows { BLACK } else if self.clasico { WHITE } else { C_TEXTO };
        self.texto(&vis, a.x + 4.0, ty, tam, col);
        if con_foco && (get_time() * 2.0) as i64 % 2 == 0 {
            let cx = a.x + 5.0 + self.ancho_texto(&vis, tam);
            self.rect(r(cx, ty, 1.0, tam + 2.0), col);
        }
        enter
    }

    /// Lista con selección. Devuelve `Some(i)` si se hizo click en un elemento (y si fue doble
    /// click, el segundo valor es `true`).
    pub fn lista(
        &mut self,
        a: R,
        items: &[String],
        selec: Option<usize>,
        scroll: &mut usize,
        alto_item: f32,
    ) -> Option<(usize, bool)> {
        if self.windows {
            self.rect(a, WHITE);
            self.borde3d(a, false);
        } else {
            self.rect(a, Color::new(0.02, 0.02, 0.02, 0.9));
            self.borde(a, C_BORDE_OSCURO);
        }
        let visibles = ((a.h - 4.0) / alto_item).floor().max(1.0) as usize;
        if a.contiene(self.mouse) && self.rueda != 0.0 {
            if self.rueda > 0.0 {
                *scroll = scroll.saturating_sub(1);
            } else {
                *scroll += 1;
            }
        }
        *scroll = (*scroll).min(items.len().saturating_sub(visibles));
        let mut res = None;
        for (k, it) in items.iter().enumerate().skip(*scroll).take(visibles) {
            let fila = r(a.x + 2.0, a.y + 2.0 + (k - *scroll) as f32 * alto_item, a.w - 4.0, alto_item);
            let sel = selec == Some(k);
            if sel {
                self.rect(fila, if self.windows { W_SELEC } else { C_SELEC });
            } else if fila.contiene(self.mouse) && !self.windows {
                self.rect(fila, Color::new(1.0, 1.0, 1.0, 0.06));
            }
            let tam = (alto_item - 4.0).min(if self.windows { 11.0 } else { 13.0 });
            let mut t = it.clone();
            while self.ancho_texto(&t, tam) > fila.w - 6.0 && !t.is_empty() {
                t.pop();
            }
            let col = if self.windows && sel { WHITE } else { C_TEXTO };
            self.texto(&t, fila.x + 3.0, fila.y + (alto_item - tam) / 2.0 - 1.0, tam, col);
            if self.click && !self.click_usado && fila.contiene(self.mouse) {
                self.click_usado = true;
                res = Some((k, self.doble_click));
            }
        }
        if items.len() > visibles {
            let total = items.len() as f32;
            let h = (a.h * visibles as f32 / total).max(10.0);
            let y = a.y + (a.h - h) * (*scroll as f32 / (total - visibles as f32).max(1.0));
            if self.windows {
                self.rect(r(a.x + a.w - 18.0, a.y + 2.0, 16.0, a.h - 4.0), Color::new(0.92, 0.92, 0.9, 1.0));
                let b = r(a.x + a.w - 18.0, y.clamp(a.y + 2.0, a.y + a.h - 2.0 - h), 16.0, h.min(a.h - 4.0));
                self.rect(b, W_GRIS);
                self.borde3d(b, true);
            } else {
                self.rect(r(a.x + a.w - 4.0, y, 3.0, h), C_BORDE);
            }
        }
        res
    }

    /// Barra de progreso con texto.
    pub fn barra(&self, a: R, valor: f32, max: f32, color: Color, texto: &str) {
        self.rect(a, Color::new(0.0, 0.0, 0.0, 0.8));
        let f = if max > 0.0 { (valor / max).clamp(0.0, 1.0) } else { 0.0 };
        self.rect(r(a.x + 1.0, a.y + 1.0, (a.w - 2.0) * f, a.h - 2.0), color);
        self.borde(a, C_BORDE_OSCURO);
        let tam = (a.h - 3.0).clamp(8.0, 12.0);
        let w = self.ancho_texto(texto, tam);
        self.texto_contorno(texto, a.x + (a.w - w) / 2.0, a.y + (a.h - tam) / 2.0 - 1.0, tam, WHITE, false);
    }

    /// El mouse está sobre `a` y no lo tapa otra cosa: muestra `texto` como ayuda.
    pub fn ayuda_si(&mut self, a: R, texto: &str) {
        if a.contiene(self.mouse) {
            self.ayuda = Some(texto.to_string());
        }
    }

}

/// Texto del portapapeles (sólo en Windows y X11 a través de miniquad).
fn pegar() -> Option<String> {
    macroquad::miniquad::window::clipboard_get()
}
