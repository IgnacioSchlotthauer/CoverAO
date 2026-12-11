//! Pantallas antes de entrar al juego: conectar, crear cuenta, cuenta (lista de personajes)
//! y crear personaje. Usan los fondos del cliente viejo (`Interfaces/*.jpg`, 800×600) con los
//! controles en las mismas posiciones que los formularios VB6.

use ao_protocol::ClientPacket;
use macroquad::prelude::*;

use crate::app::*;
use crate::ui::{self, r, OpcCampo, R};

/// Rangos de cabezas (hombre, mujer) por raza (`DameOpciones`).
const CABEZAS: [((i16, i16), (i16, i16)); 6] = [
    ((1, 30), (70, 80)),
    ((101, 121), (170, 189)),
    ((202, 212), (270, 278)),
    ((401, 409), (470, 481)),
    ((301, 315), (370, 373)),
    ((501, 514), (570, 573)),
];

/// Modificadores de raza que muestra el formulario (fuerza, agilidad, inteligencia, carisma, constitución).
const MOD_RAZA: [[i8; 5]; 6] = [
    [1, 1, 0, 0, 2],
    [0, 3, 1, 2, 1],
    [1, 1, 2, -3, 0],
    [-5, 4, 3, 1, 0],
    [3, -1, -6, -3, 3],
    [5, -2, -6, -2, 6],
];

pub const PREGUNTAS: [&str; 4] =
    ["¿Lugar de Nacimiento?", "¿Nombre de Mascota?", "¿Pelicula Favorita?", "¿Nombre del Padre/Madre?"];

pub const PUNTOS_SKILLS: u8 = 10;
pub const PUNTOS_ATRIBUTOS: u8 = 40;

#[derive(Clone, Debug)]
pub struct CrearPj {
    pub nombre: String,
    pub raza: usize,
    pub genero: usize,
    pub clase: usize,
    pub cabeza: i16,
    pub atributos: [u8; 5],
    pub skills: [u8; NUM_SKILLS],
}

impl Default for CrearPj {
    fn default() -> Self {
        CrearPj {
            nombre: String::new(),
            raza: 0,
            genero: 0,
            clase: 2,
            cabeza: 1,
            atributos: [6; 5],
            skills: [0; NUM_SKILLS],
        }
    }
}

impl CrearPj {
    pub fn rango_cabezas(&self) -> (i16, i16) {
        let r = CABEZAS[self.raza.min(5)];
        if self.genero == 0 {
            r.0
        } else {
            r.1
        }
    }
    pub fn puntos_atributos(&self) -> i32 {
        PUNTOS_ATRIBUTOS as i32 - self.atributos.iter().map(|&a| a as i32 - 6).sum::<i32>()
    }
    pub fn puntos_skills(&self) -> i32 {
        PUNTOS_SKILLS as i32 - self.skills.iter().map(|&s| s as i32).sum::<i32>()
    }
    fn ajustar_cabeza(&mut self) {
        let (a, b) = self.rango_cabezas();
        if self.cabeza < a || self.cabeza > b {
            self.cabeza = a;
        }
    }
}

/// Nombre válido (como `AsciiValidos` del servidor: letras sin acentos y espacios).
pub fn nombre_valido(n: &str) -> bool {
    !n.trim().is_empty()
        && n.chars().all(|c| c == ' ' || c.is_ascii_alphabetic())
}

impl App {
    /// Zona clickeable invisible sobre un fondo (resalta al pasar el mouse).
    pub fn zona(&mut self, a: R) -> bool {
        let dentro = a.contiene(self.ui.mouse) && !self.ui.click_usado;
        if dentro {
            self.ui.rect(a, Color::new(1.0, 0.85, 0.5, 0.12));
            self.ui.borde(a, Color::new(1.0, 0.85, 0.5, 0.5));
        }
        if dentro && self.ui.click {
            self.ui.click_usado = true;
            self.son.wav_nombre("click", 0);
            return true;
        }
        false
    }

    /// Dibuja un gráfico en coordenadas de la interfaz (800×600), escalado.
    pub fn grh_ui(&mut self, grh: i32, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let (sx, sy, s) = (self.ui.x(x), self.ui.y(y), self.ui.escala);
        self.r.dibujar_grh_escalado(grh, 0, sx, sy, w * s, h * s, color, 0.0);
    }

    /// Gráfico con su tamaño natural, apoyado abajo y centrado sobre la baldosa (`tx`, `ty`)
    /// (como `Draw_Grh` con centrado).
    fn grh_ui_centrado(&mut self, grh: i32, tx: f32, ty: f32) {
        if grh <= 0 {
            return;
        }
        let (w, h) = self.r.tamano(grh);
        if w <= 0.0 {
            return;
        }
        let x = if w == 32.0 { tx } else { tx - (w / 32.0 * 16.0).floor() + 16.0 };
        let y = if h == 32.0 { ty } else { ty - h + 32.0 };
        self.grh_ui(grh, x, y, w, h, WHITE);
    }

    /// Personaje de frente (cuerpo, cabeza y casco) con la baldosa en (`tx`, `ty`).
    pub fn dibujar_pj_ui(&mut self, cuerpo: i16, cabeza: i16, casco: i16, tx: f32, ty: f32) {
        let (g_cuerpo, hx, hy) = match self.r.cuerpos.get(cuerpo.max(0) as usize) {
            Some(c) => (c.caminar[2] as i32, c.cabeza_x as f32, c.cabeza_y as f32),
            None => (0, 0.0, 0.0),
        };
        let g_cuerpo = self.r.graficos.get(g_cuerpo).and_then(|g| g.frames.first().copied()).map(|f| f as i32).unwrap_or(g_cuerpo);
        self.grh_ui_centrado(g_cuerpo, tx, ty);
        if let Some(c) = self.r.cabezas.get(cabeza.max(0) as usize) {
            let g = c[2] as i32;
            self.grh_ui_centrado(g, tx + hx, ty + hy);
        }
        if casco > 2 {
            if let Some(c) = self.r.cascos.get(casco as usize) {
                let g = c[2] as i32;
                self.grh_ui_centrado(g, tx + hx, ty + hy);
            }
        }
    }

    fn fondo(&mut self, nombre: &str) {
        clear_background(BLACK);
        if let Some(t) = self.r.interfaz(nombre) {
            self.ui.imagen(&t, r(0.0, 0.0, ui::ANCHO, ui::ALTO), WHITE);
        } else {
            self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), ui::C_FONDO2);
        }
    }

    fn campo_oscuro(&mut self, id: &str, a: R, valor: &mut String, o: OpcCampo) -> bool {
        self.ui.campo(id, a, valor, o)
    }

    // ------------------------------------------------------------------ Conectar

    pub fn pantalla_conectar(&mut self) {
        self.fondo("conectar.jpg");
        let mut cuenta = std::mem::take(&mut self.cuenta);
        let mut clave = std::mem::take(&mut self.clave);
        if self.ui.foco.is_none() {
            self.ui.foco = Some(ui::id(if cuenta.is_empty() { "con.cuenta" } else { "con.clave" }));
        }
        let mut entrar = self.campo_oscuro("con.cuenta", r(146.0, 137.0, 285.0, 24.0), &mut cuenta, OpcCampo { clave: false, max: 30, solo_numeros: false });
        entrar |= self.campo_oscuro("con.clave", r(150.0, 198.0, 157.0, 21.0), &mut clave, OpcCampo { clave: true, max: 30, solo_numeros: false });
        self.cuenta = cuenta;
        self.clave = clave;

        // Recordar cuenta.
        let mut rec = self.recordar;
        // El texto "Recordar cuenta" ya está dibujado en el fondo: sólo la casilla, y el texto
        // también se puede clickear.
        self.ui.casilla(152.0, 228.0, "", &mut rec);
        if self.zona(r(168.0, 225.0, 112.0, 18.0)) {
            rec = !rec;
        }
        self.recordar = rec;

        if self.zona(r(318.0, 180.0, 120.0, 42.0)) || entrar {
            self.intentar_entrar_cuenta();
        }
        if self.zona(r(150.0, 248.0, 140.0, 44.0)) {
            self.nueva_cuenta = Default::default();
            self.nueva_cuenta[0] = self.cuenta.clone();
            self.pantalla = Pantalla::CrearCuenta;
            self.ui.foco = Some(ui::id("nc.0"));
        }
        if self.zona(r(297.0, 248.0, 140.0, 44.0)) {
            self.mensaje("Para recuperar la contraseña escribile a un administrador del juego.");
        }

        // Servidor (en la lista de servidores del cliente viejo).
        let a = r(444.0, 140.0, 203.0, 150.0);
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.55));
        self.ui.texto_ex("Servidor", a.x + 6.0, a.y + 6.0, 13.0, ui::C_TITULO, true);
        let mut ip = self.cfg.servidor.ip.clone();
        let mut puerto = self.cfg.servidor.puerto.to_string();
        self.ui.texto("Dirección:", a.x + 6.0, a.y + 30.0, 12.0, ui::C_TEXTO);
        self.ui.campo("con.ip", r(a.x + 6.0, a.y + 46.0, 190.0, 20.0), &mut ip, OpcCampo { clave: false, max: 60, solo_numeros: false });
        self.ui.texto("Puerto:", a.x + 6.0, a.y + 74.0, 12.0, ui::C_TEXTO);
        self.ui.campo("con.puerto", r(a.x + 6.0, a.y + 90.0, 70.0, 20.0), &mut puerto, OpcCampo { clave: false, max: 5, solo_numeros: true });
        if ip != self.cfg.servidor.ip {
            self.cfg.servidor.ip = ip.trim().to_string();
        }
        if let Ok(p) = puerto.parse::<u16>() {
            self.cfg.servidor.puerto = p;
        }
        if self.ui.boton(r(a.x + 84.0, a.y + 90.0, 112.0, 20.0), "Por defecto") {
            self.cfg.servidor = Default::default();
        }
        self.ui.texto(&self.cfg.direccion().to_string(), a.x + 6.0, a.y + 124.0, 11.0, ui::C_GRIS);

        // Noticias / ayuda.
        let n = r(148.0, 348.0, 501.0, 201.0);
        self.ui.rect(n, Color::new(0.0, 0.0, 0.0, 0.55));
        let lineas = [
            "Bienvenido a CoverAO.",
            "",
            "• Si no tenés cuenta, tocá \"¿No tenés una cuenta?\" y creala.",
            "• Con la cuenta podés tener hasta 10 personajes.",
            "• En el juego: flechas para caminar, Control para atacar, Enter para",
            "  hablar, doble click en el inventario para usar (las teclas del viejo).",
            "• F1 a F11: macros (click derecho en los cuadros de abajo para asignar).",
            "• F5 abre las opciones (teclas, WASD, interfaz).",
            "• Alt+Enter: pantalla completa.",
            concat!("Cliente nuevo de CoverAO, versión ", env!("CARGO_PKG_VERSION"), "."),
        ];
        for (i, l) in lineas.iter().enumerate() {
            self.ui.texto(l, n.x + 10.0, n.y + 8.0 + i as f32 * 18.0, 13.0, ui::C_TEXTO);
        }
        if self.zona(r(774.0, 4.0, 22.0, 20.0)) {
            self.salir_app = true;
        }
        if self.ui.escape && self.mensajes.is_empty() {
            self.salir_app = true;
        }
    }

    fn intentar_entrar_cuenta(&mut self) {
        if self.conectando {
            return;
        }
        if self.cuenta.trim().is_empty() || self.clave.is_empty() {
            self.mensaje("Escribí el nombre de la cuenta y la contraseña.");
            return;
        }
        self.cuenta = self.cuenta.trim().to_string();
        self.guardar_config();
        self.conectar(AlConectar::EntrarCuenta);
    }

    // ------------------------------------------------------------------ Crear cuenta

    pub fn pantalla_crear_cuenta(&mut self) {
        self.fondo("conectar.jpg");
        self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), Color::new(0.0, 0.0, 0.0, 0.5));
        let a = r(200.0, 110.0, 400.0, 400.0);
        if self.ui.ventana(a, "Crear cuenta") {
            self.pantalla = Pantalla::Conectar;
            return;
        }
        let etiquetas = ["Nombre de la cuenta", "Contraseña", "Repetir contraseña", "Correo electrónico", "Respuesta secreta"];
        let mut enter = false;
        let mut y = a.y + 40.0;
        for (i, et) in etiquetas.iter().enumerate() {
            if i == 4 {
                self.ui.texto("Pregunta secreta", a.x + 20.0, y, 13.0, ui::C_TEXTO);
                let p = r(a.x + 20.0, y + 16.0, 360.0, 22.0);
                self.ui.rect(p, Color::new(0.0, 0.0, 0.0, 0.6));
                self.ui.borde(p, ui::C_BORDE_OSCURO);
                self.ui.texto_centrado(PREGUNTAS[self.pregunta], p.x + p.w / 2.0, p.y + 4.0, 13.0, ui::C_TEXTO);
                if self.ui.boton(r(p.x, p.y, 22.0, 22.0), "<") {
                    self.pregunta = (self.pregunta + PREGUNTAS.len() - 1) % PREGUNTAS.len();
                }
                if self.ui.boton(r(p.x + p.w - 22.0, p.y, 22.0, 22.0), ">") {
                    self.pregunta = (self.pregunta + 1) % PREGUNTAS.len();
                }
                y += 50.0;
            }
            self.ui.texto(et, a.x + 20.0, y, 13.0, ui::C_TEXTO);
            let mut v = std::mem::take(&mut self.nueva_cuenta[i]);
            enter |= self.ui.campo(&format!("nc.{i}"), r(a.x + 20.0, y + 16.0, 360.0, 22.0), &mut v, OpcCampo { clave: i == 1 || i == 2, max: 40, solo_numeros: false });
            self.nueva_cuenta[i] = v;
            y += 50.0;
        }
        if self.ui.boton(r(a.x + 20.0, a.y + a.h - 44.0, 170.0, 30.0), "Volver") || (self.ui.escape && self.mensajes.is_empty()) {
            self.pantalla = Pantalla::Conectar;
            return;
        }
        if self.ui.boton(r(a.x + 210.0, a.y + a.h - 44.0, 170.0, 30.0), "Crear cuenta") || enter {
            self.crear_cuenta();
        }
    }

    fn crear_cuenta(&mut self) {
        let [nombre, clave, clave2, mail, resp] = self.nueva_cuenta.clone();
        let nombre = nombre.trim().to_string();
        if nombre.is_empty() || !nombre_valido(&nombre) {
            self.mensaje("Nombre de cuenta inválido. Usá solo letras (sin acentos ni ñ) y espacios.");
            return;
        }
        if clave.is_empty() {
            self.mensaje("Escribí una contraseña.");
            return;
        }
        if clave != clave2 {
            self.mensaje("Las contraseñas no coinciden.");
            return;
        }
        if resp.chars().count() < 11 {
            self.mensaje("Respuesta muy corta");
            return;
        }
        self.cuenta = nombre;
        self.clave = clave;
        self.conectar(AlConectar::CrearCuenta { mail, pregunta: self.pregunta as u8, respuesta: resp });
    }

    // ------------------------------------------------------------------ Cuenta

    pub fn pantalla_cuenta(&mut self) {
        self.fondo("cuenta.jpg");
        let cuenta = self.cuenta.clone();
        self.ui.texto_ex(&cuenta, 156.0, 163.0, 16.0, ui::C_TITULO, true);
        let mut conectar = false;
        for i in 0..10 {
            let (cx, cy) = (150.0 + (i % 5) as f32 * 100.0, if i < 5 { 234.0 } else { 354.0 });
            let caja = r(cx, cy, 97.0, 117.0);
            let pj = self.pjs.get(i).filter(|p| !p.nombre.is_empty()).cloned();
            if self.pj_sel == Some(i) {
                self.ui.borde(caja, ui::C_TITULO);
                self.ui.borde(r(caja.x + 1.0, caja.y + 1.0, caja.w - 2.0, caja.h - 2.0), ui::C_TITULO);
            }
            if let Some(pj) = &pj {
                let col = match pj.color {
                    1 => Color::from_rgba(255, 80, 80, 255),
                    2 => Color::from_rgba(100, 140, 255, 255),
                    _ => ui::C_TEXTO,
                };
                let mut n = pj.nombre.clone();
                while self.ui.ancho_texto(&n, 12.0) > 91.0 && !n.is_empty() {
                    n.pop();
                }
                self.ui.texto_centrado(&n, cx + 48.0, cy + 6.0, 12.0, col);
                self.dibujar_pj_ui(pj.cuerpo, pj.cabeza, pj.casco as i16, cx + 32.0, cy + 60.0);
            }
            if caja.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                if pj.is_some() {
                    if self.pj_sel == Some(i) && self.ui.doble_click {
                        conectar = true;
                    }
                    self.pj_sel = Some(i);
                } else {
                    self.pj_sel = None;
                }
            }
        }
        if let Some(pj) = self.pj_sel.and_then(|i| self.pjs.get(i)).cloned() {
            self.ui.texto(&format!("Nivel: {}", pj.nivel), 412.0, 508.0, 11.0, ui::C_TEXTO);
            self.ui.texto(&format!("Ubicación: mapa {}", pj.mapa), 412.0, 520.0, 11.0, ui::C_TEXTO);
            self.ui.texto(&format!("Clase: {}", nombre_clase(pj.clase)), 412.0, 532.0, 11.0, ui::C_TEXTO);
        }
        if self.zona(r(147.0, 505.0, 117.0, 41.0)) {
            let cant = self.pjs.iter().filter(|p| !p.nombre.is_empty()).count();
            if cant >= 10 {
                self.mensaje("Ya tenés 10 personajes en esta cuenta.");
            } else {
                self.crear = CrearPj::default();
                self.crear.ajustar_cabeza();
                self.pantalla = Pantalla::CrearPj;
                self.ui.foco = Some(ui::id("pj.nombre"));
            }
        }
        if self.zona(r(275.0, 505.0, 117.0, 41.0)) {
            self.mensaje("No habilitado");
        }
        if self.zona(r(410.0, 139.0, 117.0, 41.0)) {
            self.mensaje("No habilitado");
        }
        if self.zona(r(533.0, 136.0, 117.0, 41.0)) || (self.ui.escape && self.mensajes.is_empty()) {
            self.desconectar();
            self.pantalla = Pantalla::Conectar;
            return;
        }
        if self.zona(r(533.0, 505.0, 117.0, 41.0)) || (self.ui.enter && self.mensajes.is_empty()) {
            conectar = true;
        }
        if conectar {
            match self.pj_sel.and_then(|i| self.pjs.get(i)).filter(|p| !p.nombre.is_empty()).cloned() {
                Some(pj) => {
                    if self.red.as_ref().map(|r| r.conectado).unwrap_or(false) {
                        self.enviar(ClientPacket::LoginExistingChar { user_name: pj.nombre, cuenta: self.cuenta.clone() });
                    } else {
                        self.conectar(AlConectar::EntrarCuenta);
                        self.mensaje("Se perdió la conexión; se volvió a conectar. Probá de nuevo.");
                    }
                }
                None => self.mensaje("Elegí un personaje."),
            }
        }
    }

    // ------------------------------------------------------------------ Crear personaje

    fn selector(&mut self, a: R, texto: &str) -> i32 {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.borde(a, ui::C_BORDE_OSCURO);
        self.ui.texto_centrado(texto, a.x + a.w / 2.0, a.y + (a.h - 13.0) / 2.0, 13.0, ui::C_TEXTO);
        let mut d = 0;
        if self.ui.boton(r(a.x, a.y, 18.0, a.h), "<") {
            d = -1;
        }
        if self.ui.boton(r(a.x + a.w - 18.0, a.y, 18.0, a.h), ">") {
            d = 1;
        }
        d
    }

    pub fn pantalla_crear_pj(&mut self) {
        self.fondo("creapj.jpg");
        let mut c = std::mem::take(&mut self.crear);
        let mut nombre = std::mem::take(&mut c.nombre);
        let enter = self.ui.campo("pj.nombre", r(142.0, 72.0, 386.0, 28.0), &mut nombre, OpcCampo { clave: false, max: 30, solo_numeros: false });
        c.nombre = nombre;

        let d = self.selector(r(58.0, 166.0, 137.0, 21.0), CLASES[c.clase]);
        c.clase = ((c.clase as i32 + d).rem_euclid(CLASES.len() as i32)) as usize;
        let d = self.selector(r(58.0, 210.0, 137.0, 21.0), if c.genero == 0 { "Hombre" } else { "Mujer" });
        if d != 0 {
            c.genero = 1 - c.genero;
            c.ajustar_cabeza();
        }
        let d = self.selector(r(58.0, 254.0, 137.0, 21.0), RAZAS[c.raza]);
        if d != 0 {
            c.raza = ((c.raza as i32 + d).rem_euclid(6)) as usize;
            c.ajustar_cabeza();
        }
        // Cabeza.
        let (h0, h1) = c.rango_cabezas();
        if self.zona(r(88.0, 296.0, 26.0, 40.0)) {
            c.cabeza = if c.cabeza <= h0 { h1 } else { c.cabeza - 1 };
        }
        if self.zona(r(144.0, 296.0, 26.0, 40.0)) {
            c.cabeza = if c.cabeza >= h1 { h0 } else { c.cabeza + 1 };
        }
        self.ui.rect(r(113.0, 303.0, 25.0, 25.0), BLACK);
        if let Some(cab) = self.r.cabezas.get(c.cabeza.max(0) as usize) {
            let g = cab[2] as i32;
            let (w, h) = self.r.tamano(g);
            self.grh_ui(g, 125.5 - w / 2.0, 315.5 - h / 2.0 - 4.0, w, h, WHITE);
        }
        // Atributos.
        let libres = c.puntos_atributos();
        let mods = MOD_RAZA[c.raza];
        for i in 0..5 {
            let y = [380.0, 404.0, 428.0, 452.0, 476.0][i];
            let m = mods[i];
            if m != 0 {
                let col = if m > 0 { Color::from_rgba(120, 255, 120, 255) } else { Color::from_rgba(255, 120, 120, 255) };
                self.ui.texto(&format!("{m:+}"), 140.0, y, 12.0, col);
            }
            self.ui.texto_ex(&c.atributos[i].to_string(), 162.0, y, 12.0, WHITE, true);
            if self.zona(r(181.0, y - 4.0, 13.0, 9.0)) && c.atributos[i] < 18 && libres > 0 {
                c.atributos[i] += 1;
            }
            if self.zona(r(181.0, y + 6.0, 13.0, 9.0)) && c.atributos[i] > 6 {
                c.atributos[i] -= 1;
            }
        }
        self.ui.texto_ex(&c.puntos_atributos().to_string(), 168.0, 500.0, 13.0, ui::C_TITULO, true);
        // Skills.
        let libres = c.puntos_skills();
        for i in 0..NUM_SKILLS {
            let (x, fila) = if i < 14 { (354.0, i) } else { (491.0, i - 14) };
            let y = [156.0, 180.0, 206.0, 230.0, 256.0, 280.0, 306.0, 330.0, 356.0, 380.0, 406.0, 430.0, 456.0, 480.0][fila];
            self.ui.texto_ex(&c.skills[i].to_string(), x, y, 12.0, WHITE, true);
            if self.zona(r(x + 17.0, y - 4.0, 13.0, 9.0)) && libres > 0 {
                c.skills[i] += 1;
            }
            if self.zona(r(x + 17.0, y + 6.0, 13.0, 9.0)) && c.skills[i] > 0 {
                c.skills[i] -= 1;
            }
        }
        self.ui.texto_ex(&c.puntos_skills().to_string(), 452.0, 484.0, 13.0, ui::C_TITULO, true);
        // Hogar.
        let h = r(568.0, 240.0, 188.0, 21.0);
        self.ui.rect(h, Color::new(0.0, 0.0, 0.0, 0.7));
        self.ui.texto_centrado("Nix", h.x + h.w / 2.0, h.y + 4.0, 13.0, ui::C_TEXTO);
        // Vista previa.
        let caja = r(565.0, 284.0, 189.0, 238.0);
        self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.4));
        let cuerpo = cuerpo_inicial(c.raza, c.genero);
        self.dibujar_pj_ui(cuerpo, c.cabeza, 0, caja.x + caja.w / 2.0 - 16.0, caja.y + caja.h / 2.0);
        self.ui.texto_centrado(&format!("{} {}", RAZAS[c.raza], CLASES[c.clase]), caja.x + caja.w / 2.0, caja.y + caja.h - 24.0, 13.0, ui::C_TEXTO);
        // Ayuda.
        self.ui.texto("Repartí 10 puntos de skills y 40 de atributos (máximo 18 cada uno).", 180.0, 556.0, 12.0, ui::C_TEXTO);

        self.crear = c;
        if self.zona(r(43.0, 544.0, 117.0, 41.0)) || (self.ui.escape && self.mensajes.is_empty()) {
            self.pantalla = Pantalla::Cuenta;
            return;
        }
        if self.zona(r(640.0, 544.0, 117.0, 41.0)) || enter {
            self.crear_personaje();
        }
    }

    fn crear_personaje(&mut self) {
        let c = self.crear.clone();
        let nombre = c.nombre.trim_end().to_string();
        if nombre != c.nombre {
            self.crear.nombre = nombre.clone();
            self.mensaje("Nombre invalido, se han removido los espacios al final del nombre");
            return;
        }
        if !nombre_valido(&nombre) {
            self.mensaje("Nombre invalido.");
            return;
        }
        if c.puntos_skills() > 0 {
            self.mensaje("Asigne los skillpoints del personaje.");
            return;
        }
        if !self.red.as_ref().map(|r| r.conectado).unwrap_or(false) {
            self.mensaje("Error: Se ha perdido la conexion con el server.");
            self.conectar(AlConectar::EntrarCuenta);
            return;
        }
        let a = c.atributos;
        self.enviar(ClientPacket::LoginNewChar {
            user_name: nombre,
            account: self.cuenta.clone(),
            race: c.raza as u8 + 1,
            gender: c.genero as u8 + 1,
            class: c.clase as u8 + 1,
            skills: c.skills,
            homeland: 1,
            fuerza: a[0],
            agilidad: a[1],
            inteligencia: a[2],
            carisma: a[3],
            constitucion: a[4],
            cabeza: c.cabeza,
        });
    }
}

/// Cuerpo inicial (desnudo) según raza y género (`DarCuerpoYCabeza` del servidor).
pub fn cuerpo_inicial(raza: usize, genero: usize) -> i16 {
    match (genero, raza) {
        (0, 0) | (1, 0) => 1,
        (0, 1) | (1, 1) => 2,
        (0, 2) | (1, 2) => 3,
        (0, 4) | (0, 3) => 52,
        (0, 5) => 248,
        (1, 3) | (1, 4) => 138,
        (1, 5) => 111,
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn puntos() {
        let mut c = CrearPj::default();
        assert_eq!(c.puntos_atributos(), 40);
        assert_eq!(c.puntos_skills(), 10);
        c.atributos[0] = 18;
        c.skills[3] = 4;
        assert_eq!(c.puntos_atributos(), 28);
        assert_eq!(c.puntos_skills(), 6);
        c.genero = 1;
        c.raza = 5;
        c.ajustar_cabeza();
        assert_eq!(c.cabeza, 570);
    }

    #[test]
    fn nombres() {
        assert!(nombre_valido("Juan Perez"));
        assert!(!nombre_valido("Juan_1"));
        assert!(!nombre_valido("  "));
    }
}
