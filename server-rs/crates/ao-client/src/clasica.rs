//! Interfaz clásica: la ventana principal del cliente viejo (`frmMain` de `Cliente/Codigo/Forms`)
//! con su fondo (`Interfaces/Main.jpg`), los paneles de inventario/hechizos/menú
//! (`Inventory.jpg`, `Hechizos.jpg`, `Menu.jpg`), las barras, los íconos de los modos, los
//! macros de F1 a F11 (`frmBindKey`) y el mapa (`frmMap`). Las posiciones son las del formulario
//! en twips divididas por 15.
//!
//! Se elige con `interfaz = "clasica"` (por defecto) o `"nueva"` en la sección `[juego]` del
//! `coverao.toml`.

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::config::{Macro, MAX_MACROS};
use crate::mundo::PX_W;
use crate::ui::{self, r, OpcCampo, R};

/// `RecChat` (544×100).
pub const CONSOLA: R = r(14.0, 11.0, 544.0, 100.0);
/// `SendTxt`.
pub const CHAT: R = r(16.0, 115.0, 497.0, 19.0);
/// `picInv`: 5×5 casillas de 32.
pub const INV: R = r(602.0, 145.0, 160.0, 160.0);
/// `hlst`.
pub const HECHIZOS: R = r(596.0, 136.0, 165.0, 171.0);
/// Alto de cada renglón de esa lista.
const ALTO_HECHIZO: f32 = 13.0;
/// Cuántos hechizos entran en la lista.
pub fn hechizos_a_la_vista() -> usize {
    (HECHIZOS.h / ALTO_HECHIZO) as usize
}
/// `Minimap`.
pub const MINIMAPA: R = r(678.0, 489.0, 100.0, 100.0);
/// `InvEqu`: el panel con las tres pestañas. En el `.exe` de los jugadores está en (572, 80), no
/// en (573, 83) como en el fuente (medido en capturas del viejo); lo de adentro sube 3 píxeles.
const PANEL: R = r(572.0, 80.0, 216.0, 285.0);
/// Botones de la pestaña Menú, de arriba abajo (C-197: con Familiar; C-199: con la guía de la
/// clase).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BotonMenu {
    Grupo,
    Estadisticas,
    Familiar,
    Guia,
    Clanes,
    Quests,
    Torneos,
    Opciones,
    /// C-248: la tienda por créditos.
    Tienda,
    /// C-224: los del battle.
    Ranking,
    Coliseo,
    Partidas,
    Base,
}
pub const BOTONES_MENU: [BotonMenu; 9] = [
    BotonMenu::Grupo,
    BotonMenu::Estadisticas,
    BotonMenu::Familiar,
    BotonMenu::Guia,
    BotonMenu::Clanes,
    BotonMenu::Quests,
    BotonMenu::Torneos,
    BotonMenu::Tienda,
    BotonMenu::Opciones,
];
/// C-224: los de `menu-battle.jpg`.
pub const BOTONES_MENU_BATTLE: [BotonMenu; 8] = [
    BotonMenu::Grupo,
    BotonMenu::Estadisticas,
    BotonMenu::Ranking,
    BotonMenu::Guia,
    BotonMenu::Coliseo,
    BotonMenu::Partidas,
    BotonMenu::Base,
    BotonMenu::Opciones,
];
/// Dónde están los botones de la pestaña Menú en `menu.jpg` y `menu-battle.jpg`: el paso de una fila
/// a la otra y el alto (`FILAS` y `FILAS_BATTLE` de `menu_familiar.py`).
const FILAS_MENU: (f32, f32) = (26.0, 25.0);
const FILAS_MENU_BATTLE: (f32, f32) = (29.0, 28.0);

/// Los botones de la pestaña Menú y dónde va cada uno.
pub fn botones_menu(battle: bool) -> Vec<(BotonMenu, R)> {
    let (botones, (paso, alto)) = if battle { (&BOTONES_MENU_BATTLE[..], FILAS_MENU_BATTLE) } else { (&BOTONES_MENU[..], FILAS_MENU) };
    botones.iter().enumerate().map(|(i, &b)| (b, r(618.0, 126.0 + i as f32 * paso, 125.0, alto))).collect()
}
/// Izquierda de cada `picMacro` (y = 562, 32×32).
/// Auto-usar: tiempo mínimo entre dos `UseItem` (el servidor exige 125 ms; 500 ms entre
/// pociones, `INTERVALO_POCION`, D-361).
pub const AUTO_USAR_INTERVALO: f64 = 0.15;
/// Auto-usar: espera si el servidor todavía no contestó el uso anterior.
pub const AUTO_USAR_SIN_RESPUESTA: f64 = 0.6;
/// Auto-usar un comando: uno por segundo.
pub const AUTO_COMANDO_INTERVALO: f64 = 1.0;
/// Auto-usar un hechizo: tiempo mínimo entre dos preparaciones.
pub const AUTO_HECHIZO_INTERVALO: f64 = 0.7;
/// `Magia` (el skill de lanzar hechizos).
const SKILL_MAGIA: u8 = 8;

/// Área de cliente de una ventana centrada en el lienzo de 800×600 (el título va por fuera).
pub fn centrado_ventana(w: f32, h: f32) -> R {
    r(
        ((800.0 - w) / 2.0).round(),
        ((600.0 - h) / 2.0 + 12.0).round(),
        w,
        h,
    )
}
/// ¿Toca mandar otro `UseItem` del auto-usar? `previo` = (casilla, hora del último, si el
/// servidor ya contestó).
pub fn auto_usar_listo(previo: Option<(u8, f64, bool)>, slot: u8, t: f64) -> bool {
    match previo {
        Some((s, ultimo, respondio)) if s == slot => {
            t - ultimo
                >= if respondio {
                    AUTO_USAR_INTERVALO
                } else {
                    AUTO_USAR_SIN_RESPUESTA
                }
        }
        _ => true,
    }
}

const MACROS_X: [f32; MAX_MACROS] = [
    15.0, 55.0, 94.0, 133.0, 172.0, 212.0, 251.0, 290.0, 330.0, 369.0, 406.0,
];

const BLANCO: Color = WHITE;
/// Intervalo del macro de trabajo (`INT_MACRO_TRABAJO`).
const INT_MACRO_TRABAJO: f64 = 0.9;
/// `UseItemWithDblClick`.
const INT_USAR_DOBLE: f64 = 0.125;
/// ObjType de los mapas (`otMapas`): al usarlo se abre el mapa del lugar. En el VB6 valía
/// 38, igual que `otRuna`; el servidor Rust lo pasó a 37 (D-081). El 36 es `otPasajes`.
const OT_MAPAS: u8 = 37;

/// Skills de trabajo que el macro repite con click (`Pesca`, `Mineria`, `Talar`, `Herreria`,
/// `FundirMetal`).
const SKILLS_MACRO: [u8; 6] = [18, 19, 20, 21, 22, 88];

pub fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

impl App {
    /// Botón de un fondo del cliente viejo (un `Image` sin dibujo encima): sólo el click.
    pub fn boton_fondo(&mut self, a: R) -> bool {
        if a.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
            self.ui.click_usado = true;
            self.son.wav_nombre("click", 0);
            return true;
        }
        false
    }

    pub(crate) fn imagen_incrustada(&mut self, nombre: &str, a: R) {
        if self.imagen_nitida(&format!("@{nombre}"), a) {
            return;
        }
        if let Some(t) = self.r.incrustada(nombre) {
            self.ui.imagen(&t, a, WHITE);
        }
    }

    /// Datos del juego (`Init/coverao-datos.json`) en la carpeta de recursos o, si no está,
    /// junto al ejecutable.
    pub fn datos_juego(&mut self) -> Option<std::rc::Rc<crate::datos_juego::DatosJuego>> {
        if self.datos.is_none() {
            let d = crate::datos_juego::DatosJuego::cargar(&self.r.dir)
                .or_else(|| crate::datos_juego::DatosJuego::cargar(&crate::config::carpeta_exe()));
            match &d {
                Some(d) => crate::registro::info(&format!("datos del juego: {} objetos", d.objetos.len())),
                None => crate::registro::info("sin Init/coverao-datos.json: las descripciones de los objetos muestran sólo lo que manda el servidor"),
            }
            self.datos = Some(d.map(std::rc::Rc::new));
        }
        self.datos.clone().flatten()
    }

    /// Ayuda con la descripción del objeto `it` (ver [`crate::info_objetos`]).
    pub fn ayuda_item(&mut self, it: &Item, lugar: crate::info_objetos::Lugar) {
        if it.vacio() {
            return;
        }
        let datos = self.datos_juego();
        let info = crate::info_objetos::buscar(datos.as_deref(), it);
        // C-222: en el battle no vale el precio del mundo, sólo el que manda el servidor.
        let sin_valor = info.filter(|_| self.battle.activo).map(|o| {
            let mut o = o.clone();
            o.valor = 0;
            o
        });
        let info = sin_valor.as_ref().or(info);
        let mut out = Vec::new();
        for (k, l) in crate::info_objetos::lineas(it, info, lugar)
            .into_iter()
            .enumerate()
        {
            if k == 0 || l.is_empty() {
                out.push(l);
            } else {
                out.extend(self.ui.envolver(&l, 300.0, 12.0));
            }
        }
        // Una línea vacía se dibuja como separación.
        self.ui.ayuda = Some(
            out.iter()
                .map(|l| if l.is_empty() { " " } else { l.as_str() })
                .collect::<Vec<_>>()
                .join("\n"),
        );
    }

    /// Tooltip de un objeto de la lista del herrero o del carpintero: lo que hace falta para
    /// construirlo y lo que es (de `Init/coverao-datos.json`).
    pub fn ayuda_construir(&mut self, obj: i16, nombre: &str, necesita: &str) {
        let it = Item {
            obj,
            nombre: nombre.to_string(),
            cantidad: 1,
            puede_usar: true,
            ..Default::default()
        };
        self.ayuda_item(&it, crate::info_objetos::Lugar::Construir);
        if let Some(a) = self.ui.ayuda.as_mut() {
            let mut lineas: Vec<&str> = a.split('\n').collect();
            let req = format!("Necesita: {necesita}");
            lineas.insert(1, &req);
            *a = lineas.join("\n");
        }
    }

    /// Trazo de los textos del HUD: plano como el viejo, o con sombra en la mejorada.
    fn trazo_hud(&self) -> ui::Trazo {
        if self.ui.mejorado {
            ui::Trazo::Sombra
        } else {
            ui::Trazo::Plano
        }
    }

    /// Al principio de cada cuadro: el estilo de la interfaz según la configuración.
    pub fn preparar_estilo(&mut self) {
        let clasica = self.cfg.clasica();
        self.ui.tipografia_clasica = clasica;
        self.ui.mejorado = clasica && self.cfg.video.clasica_mejorada;
        if self.ui.mejorado && self.ui.fondo_ventana.is_none() {
            self.ui.fondo_ventana = self.r.fondo_ventanas();
        }
        let e = self.ui.escala * self.ui.dpi();
        if (e - self.escala_estable.0).abs() > 1e-4 {
            self.escala_estable = (e, get_time());
        }
        // Con DPI alto (Windows al 125 %, 150 %...) la ventana se crea con el tamaño en píxeles
        // reales: se agranda una vez para que ocupe lo mismo que antes, pero nítida.
        if !self.dpi_ajustado {
            self.dpi_ajustado = true;
            if self.ui.dpi() > 1.01 && !self.cfg.video.pantalla_completa {
                request_new_screen_size(self.cfg.video.ancho as f32, self.cfg.video.alto as f32);
            }
        }
    }

    /// C-212: deja lista de a una, cada tanto, las imágenes de los paneles: decodificar su `.jpg` y
    /// reescalarla tarda unos 15 ms y la primera vez se notaba como un tirón. En la práctica se
    /// hacen en las pantallas de entrada; se rehacen si cambia el tamaño de la ventana.
    pub fn precargar_imagenes(&mut self) {
        let imagenes: [(&str, R); 3] = [
            ("Inventory.jpg", PANEL),
            ("hechizos.jpg", PANEL),
            ("Menu.jpg", PANEL),
        ];
        let t = get_time();
        let (escala, desde) = self.escala_estable;
        if !self.ui.mejorado || t - desde < 0.5 {
            return;
        }
        if (self.precarga.2 - escala).abs() > 1e-4 {
            self.precarga = (0, t, escala);
        }
        if t < self.precarga.1 {
            return;
        }
        if let Some((nombre, a)) = imagenes.get(self.precarga.0) {
            let (_, _, w, h) = self.ui.rect_fisico(*a);
            self.r.interfaz_hq(nombre, w as u32, h as u32, true);
            self.precarga.0 += 1;
            self.precarga.1 = t + 0.15;
        }
    }

    /// Dibuja la imagen `nombre` de `Interfaces/` (o `@nombre`, incrustada) en `a` con la
    /// clásica mejorada: reescalada con Lanczos al tamaño exacto en píxeles y dibujada 1:1.
    /// Devuelve `false` si no corresponde (clásico exacto) o todavía no está hecha.
    pub fn imagen_nitida(&mut self, nombre: &str, a: R) -> bool {
        if !self.ui.mejorado {
            return false;
        }
        let (_, _, w, h) = self.ui.rect_fisico(a);
        let generar = get_time() - self.escala_estable.1 > 0.25;
        match self.r.interfaz_hq(nombre, w as u32, h as u32, generar) {
            Some(t) => {
                self.ui.imagen_fisica(&t, a, WHITE);
                true
            }
            None => false,
        }
    }

    /// Imagen de `Interfaces/` en `a`: nítida en la clásica mejorada, estirada como el viejo en
    /// el clásico exacto. Devuelve `false` si no existe.
    pub fn imagen_interfaz(&mut self, nombre: &str, a: R) -> bool {
        if self.imagen_nitida(nombre, a) {
            return true;
        }
        match self.r.interfaz(nombre) {
            Some(t) => {
                self.ui.imagen(&t, a, WHITE);
                true
            }
            None => false,
        }
    }

    /// Dibuja la pantalla del juego con la interfaz del cliente viejo.
    pub fn dibujar_clasica(&mut self, ms: f32) {
        clear_background(BLACK);
        if !self.imagen_interfaz("Main.jpg", r(0.0, 0.0, ui::ANCHO, ui::ALTO)) {
            self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), ui::C_FONDO2);
        }
        self.dibujar_mundo(ms);
        let vista = self.vista();
        if self.mostrar_fps {
            self.ui.texto_contorno(
                &format!("FPS:{:.0}", self.fps_suave),
                vista.x + 10.0,
                vista.y + 10.0,
                11.0,
                BLANCO,
                true,
            );
        }
        // El ping (no estaba en el viejo): chiquito, arriba a la derecha de la vista.
        if let Some(p) = self.ping_ms {
            let col = if p < 120 {
                rgb(120, 230, 120)
            } else if p < 300 {
                rgb(240, 210, 90)
            } else {
                rgb(255, 110, 110)
            };
            let t = format!("{p} ms");
            let w = self.ui.ancho_texto(&t, 10.0);
            self.ui.texto_contorno(
                &t,
                vista.x + PX_W - w - 6.0,
                vista.y + 4.0,
                10.0,
                col,
                false,
            );
        }
        self.dibujar_barra_atajos();
        self.clasica_consola();
        self.clasica_arriba_derecha();
        self.clasica_panel();
        self.clasica_barras();
        self.clasica_abajo_derecha();
        self.clasica_macros();
        self.clasica_clima();
    }

    // ------------------------------------------------------------------ Consola y chat

    fn clasica_consola(&mut self) {
        let filtro = self.cfg.consola.filtro();
        let (tam, alto) = self.cfg.consola.letra();
        self.dibujar_consola(CONSOLA, tam, alto, filtro);
        if self.escribiendo {
            self.dibujar_chat(CHAT);
        } else {
            // `lblTxtDefault`, `lblTxtCombat`, `lblTxtGlobal`: la elegida en negrita. "Todo"
            // no está en el cliente viejo (P-90): el chat y el combate a la vez. Tampoco las de
            // clan, grupo y facción (C-239).
            const X: [f32; 7] = [16.0, 52.0, 86.0, 142.0, 188.0, 222.0, 264.0];
            for (x, (c, t)) in X.into_iter().zip(crate::mensajes::SOLAPAS) {
                let sel = filtro == c;
                let w = self.ui.ancho_texto_ex(t, 11.0, sel);
                let trazo = self.trazo_hud();
                self.ui.texto_caja(
                    t,
                    r(x, 120.0, 60.0, 13.0),
                    ui::Alin::Izq,
                    11.0,
                    BLANCO,
                    sel,
                    trazo,
                );
                if self.boton_fondo(r(x, 119.0, w + 2.0, 14.0)) {
                    self.elegir_solapa_consola(c);
                }
            }
            self.selector_de_canal(r(438.0, 117.0, 74.0, 15.0), false);
            if self.ui.click
                && CHAT.contiene(self.ui.mouse)
                && !self.ui.click_usado
                && self.ui.mouse.x < 500.0
            {
                self.ui.click_usado = true;
                self.escribiendo = true;
                self.ui.foco = Some(ui::id("chat"));
            }
        }
        // `Label6` (el ícono de la pluma): menú con los prefijos del chat (`Shermie`).
        if self.boton_fondo(r(520.0, 115.0, 36.0, 17.0)) {
            self.v.menu_chat = !self.v.menu_chat;
        }
        if self.v.menu_chat {
            // En la mejorada, con los colores y el bisel plateado de los marcos de `Main.jpg`
            // (y un poco más ancho para que "Familiar" no toque el borde).
            let a = if self.ui.mejorado {
                r(500.0, 134.0, 57.0, 130.0)
            } else {
                r(508.0, 134.0, 49.0, 130.0)
            };
            self.zonas.push(a);
            if self.ui.mejorado {
                self.ui.rect(
                    r(a.x + 3.0, a.y + 3.0, a.w, a.h),
                    Color::new(0.0, 0.0, 0.0, 0.45),
                );
                self.ui.rect_degradado(
                    a,
                    Color::new(0.16, 0.16, 0.18, 0.97),
                    Color::new(0.05, 0.05, 0.06, 0.97),
                );
                self.ui.bisel(a, true);
            } else {
                self.ui.rect(a, BLACK);
                self.ui.borde(a, rgb(110, 110, 110));
            }
            // D-205: "Amigos" abre la ventana de amigos.
            let items = [
                ("Global", ";"),
                ("Gritar", "-"),
                ("Mp", "\\nick "),
                ("Msj gm", "/denunciar "),
                ("Rápidos", "/MENSAJES"),
                ("Amigos", "/AMIGOS"),
                ("Familiar", "/FAMILIAR"),
                // C-238: volumen de cada uno en el chat de voz.
                ("Voz", "/VOZ"),
            ];
            for (i, (t, pre)) in items.iter().enumerate() {
                let f = r(a.x + 1.0, a.y + 1.0 + i as f32 * 16.0, a.w - 2.0, 16.0);
                let encima = f.contiene(self.ui.mouse);
                if self.ui.mejorado {
                    if encima {
                        self.ui.rect(f, ui::M_SELEC);
                    }
                    let c = if encima { ui::M_TITULO } else { ui::M_TEXTO };
                    self.ui.texto_caja(
                        t,
                        r(f.x + 5.0, f.y, f.w - 6.0, f.h),
                        ui::Alin::Izq,
                        11.0,
                        c,
                        false,
                        ui::Trazo::Sombra,
                    );
                } else {
                    if encima {
                        self.ui.rect(f, rgb(0, 0, 128));
                    }
                    self.ui.texto(t, f.x + 3.0, f.y + 2.0, 11.0, BLANCO);
                }
                if self.boton_fondo(f) {
                    self.v.menu_chat = false;
                    if ["/MENSAJES", "/AMIGOS", "/FAMILIAR", "/VOZ"].contains(pre) {
                        // `frmMessageTxt`: los mensajes predefinidos.
                        self.comando(pre);
                        continue;
                    }
                    self.escribiendo = true;
                    self.texto_chat = pre.to_string();
                    self.ui.foco = Some(ui::id("chat"));
                }
            }
            if self.ui.click && !self.ui.click_usado {
                self.v.menu_chat = false;
            }
        }
    }

    // ------------------------------------------------------------------ Nombre, nivel, experiencia

    fn clasica_arriba_derecha(&mut self) {
        let sombra = self.trazo_hud();
        // `lblNick`, centrado en la franja oscura de `Main.jpg` (y 12..41).
        let nombre = self.user.nombre.clone();
        self.ui.texto_caja(
            &nombre,
            r(578.0, 14.5, 171.0, 25.0),
            ui::Alin::Centro,
            18.0,
            BLANCO,
            true,
            sombra,
        );
        // `ExpShp` (blanco) y `lblExp` (negro) encima.
        let (exp, elu) = (self.user.exp, self.user.elu);
        let barra = r(589.0, 60.0, 120.0, 9.0);
        if elu > 0 {
            let f = (exp as f32 / elu as f32).clamp(0.0, 1.0);
            if self.ui.mejorado {
                self.ui.relleno_barra(barra, f, rgb(235, 235, 235));
            } else {
                self.ui
                    .rect(r(barra.x, barra.y, barra.w * f, barra.h), BLANCO);
            }
        }
        let t = if elu == 0 {
            "¡Nivel máximo!".to_string()
        } else if r(589.0, 56.0, 120.0, 14.0).contiene(self.ui.mouse) {
            format!("{exp}/{elu}")
        } else {
            format!("{}%", (exp as f64 * 10000.0 / elu as f64).round() / 100.0)
        };
        // Negro sobre la barra blanca; donde la barra no llega el fondo es negro, así que con la
        // mejorada lleva un contorno claro para que se lea igual.
        if self.ui.mejorado {
            let f = if elu > 0 {
                exp as f32 / elu as f32
            } else {
                0.0
            };
            let col = if f > 0.5 { BLACK } else { BLANCO };
            let trazo = if f > 0.5 {
                ui::Trazo::Plano
            } else {
                ui::Trazo::Contorno
            };
            self.ui
                .texto_caja(&t, barra, ui::Alin::Centro, 9.0, col, true, trazo);
        } else {
            self.ui.texto_caja(
                &t,
                barra,
                ui::Alin::Centro,
                9.0,
                BLACK,
                true,
                ui::Trazo::Plano,
            );
        }
        // `LvlLbl`, en su recuadro oscuro (y 58..65).
        let n = self.user.nivel.to_string();
        self.ui.texto_caja(
            &n,
            r(733.0, 57.0, 25.0, 10.0),
            ui::Alin::Centro,
            11.0,
            BLANCO,
            true,
            sombra,
        );
        // `cmdMinimizar` (sin efecto: la ventana se minimiza con la del sistema) y `cmdSalir`.
        self.ui.ayuda_si(r(772.0, 12.0, 15.0, 17.0), "Salir");
        if self.boton_fondo(r(772.0, 12.0, 15.0, 17.0)) {
            self.v.confirmar_salir = true;
        }
    }

    // ------------------------------------------------------------------ Inventario / hechizos / menú

    fn clasica_panel(&mut self) {
        let img = match self.pestana_inv {
            0 => "Inventory.jpg",
            1 => "hechizos.jpg",
            _ if self.battle.activo => "menu-battle.jpg",
            _ => "Menu.jpg",
        };
        self.imagen_interfaz(img, PANEL);
        // `cmdInv`, `cmdCon`, `cmdMen`.
        for (i, a) in [
            r(571.0, 79.0, 74.0, 34.0),
            r(645.0, 79.0, 74.0, 34.0),
            r(718.0, 79.0, 70.0, 34.0),
        ]
        .into_iter()
        .enumerate()
        {
            if self.boton_fondo(a) {
                self.pestana_inv = i;
            }
        }
        match self.pestana_inv {
            0 => self.clasica_inventario(),
            1 => self.clasica_hechizos(),
            _ => self.clasica_menu(),
        }
    }

    fn clasica_inventario(&mut self) {
        let a = INV;
        let mut sobre: Option<usize> = None;
        let mut doble = false;
        let mut equipar = false;
        // D-439: 5×5 de 32 como el VB6, o 6×6 de 26 con el inventario nuevo.
        let cols = crate::equipo::columnas(self.inv.len());
        let chica = cols > 5;
        for i in 0..self.inv.len() {
            let c = crate::equipo::celda(a, cols, i);
            if chica {
                // Las casillas no vienen dibujadas en `Inventory.jpg`: una grilla tenue.
                self.ui.borde(c, Color::new(0.35, 0.28, 0.16, 0.55));
            }
            // C-198: se puede soltar acá lo que se arrastra (acomodar, retirar de la bóveda).
            self.destino_arrastre(c, crate::arrastre::Destino::Inventario(i));
            self.marca_destino(c);
            let it = self.inv[i].clone();
            if !it.vacio() && it.grh > 0 {
                let col = if it.puede_usar { WHITE } else { rgb(255, 0, 0) };
                if chica {
                    self.grh_ui(it.grh as i32, c.x, c.y, c.w, c.h, col);
                    self.ui.texto_contorno(
                        &it.cantidad.to_string(),
                        c.x + 1.0,
                        c.y - 1.0,
                        8.0,
                        BLANCO,
                        false,
                    );
                } else {
                    self.grh_ui(it.grh as i32, c.x - 1.0, c.y - 1.0, 32.0, 32.0, col);
                    self.ui.texto_contorno(
                        &it.cantidad.to_string(),
                        c.x,
                        c.y - 1.0,
                        9.0,
                        BLANCO,
                        false,
                    );
                }
                if it.equipado {
                    self.ui.texto_contorno(
                        "+",
                        c.x + c.w - 10.0,
                        c.y,
                        if chica { 10.0 } else { 11.0 },
                        rgb(255, 0, 0),
                        true,
                    );
                }
            }
            self.tutorial_en_casilla(c, &it);
            if c.contiene(self.ui.mouse) {
                sobre = Some(i);
                if !self.ui.click_usado {
                    if self.ui.click {
                        self.ui.click_usado = true;
                        if self.ui.doble_click && self.inv_sel == Some(i) {
                            doble = true;
                        }
                        self.empezar_arrastre_objeto(crate::arrastre::Origen::Inventario(i));
                        self.inv_sel = Some(i);
                        self.ranura_sel = None;
                        self.son.wav_nombre("click", 0);
                    } else if self.ui.click_der {
                        self.ui.click_usado = true;
                        self.inv_sel = Some(i);
                        self.ranura_sel = None;
                        equipar = true;
                    }
                }
            }
        }
        // Casilla elegida: el marco del gráfico 2 (`DrawInventory`).
        if let Some(s) = self.inv_sel.filter(|&s| s < self.inv.len()) {
            let c = crate::equipo::celda(a, cols, s);
            let c = if chica {
                c
            } else {
                r(c.x - 1.0, c.y - 1.0, 32.0, 32.0)
            };
            if self.r.graficos.get(2).is_some() {
                self.grh_ui(2, c.x, c.y, c.w, c.h, WHITE);
            } else {
                self.ui.borde(c, rgb(255, 255, 255));
            }
        }
        // D-439: las ranuras de equipo, en fila debajo del inventario (donde estaba el nombre).
        let (y_nombre, lineas_nombre) = if self.con_equipo {
            let celdas = crate::equipo::ranuras_en_fila(r(576.0, 308.0, 208.0, 27.0), 3.0);
            self.dibujar_ranuras(&celdas);
            (339.0, 2)
        } else {
            (313.0, 3)
        };
        // `lblInvInfo`: el nombre del ítem bajo el mouse.
        if let Some(i) = sobre {
            let n = if self.inv[i].vacio() {
                "Nada".to_string()
            } else {
                self.inv[i].nombre.clone()
            };
            let lineas = self.ui.envolver(&n, 158.0, 11.0);
            for (k, l) in lineas.iter().enumerate().take(lineas_nombre) {
                self.ui
                    .texto_centrado(l, 600.0 + 80.0, y_nombre + k as f32 * 13.0, 11.0, BLANCO);
            }
            let it = self.inv[i].clone();
            self.ayuda_item(&it, crate::info_objetos::Lugar::Inventario);
        }
        if doble {
            self.doble_click_inventario();
        }
        if equipar {
            self.equipar_item();
        }
    }

    /// `picInv_DblClick`: si es un mapa lo muestra; después equipa y usa (así anda la runa, que
    /// el servidor sólo maneja al equiparla).
    pub fn doble_click_inventario(&mut self) {
        if self.v.herrero.is_some() || self.v.carpintero.is_some() || self.v.oficio.is_some() {
            return;
        }
        let t = get_time();
        if t < self.iv.usar {
            return;
        }
        let Some(s) = self.inv_sel else { return };
        let Some(it) = self.inv.get(s).cloned() else {
            return;
        };
        if it.vacio() {
            return;
        }
        if it.tipo == OT_MAPAS {
            self.v.mapa_local = true;
        }
        self.desactivar_macro_trabajo();
        if !self.user.muerto() {
            self.enviar(C::EquipItem {
                item_slot: s as u8 + 1,
            });
        }
        self.iv.usar = t + INT_USAR_DOBLE;
        self.enviar(C::UseItem { slot: s as u8 + 1 });
    }

    fn clasica_hechizos(&mut self) {
        let a = HECHIZOS;
        self.ui.rect(a, BLACK);
        let alto = ALTO_HECHIZO;
        let visibles = hechizos_a_la_vista();
        let max_scroll = MAX_HECHIZOS.saturating_sub(visibles);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            if self.ui.rueda > 0.0 {
                self.hech_scroll = self.hech_scroll.saturating_sub(1);
            } else {
                self.hech_scroll = (self.hech_scroll + 1).min(max_scroll);
            }
        }
        self.ui.recortar(Some(a));
        for k in 0..visibles {
            let i = self.hech_scroll + k;
            if i >= MAX_HECHIZOS {
                break;
            }
            let f = r(a.x, a.y + k as f32 * alto, a.w, alto);
            let (n, nombre) = self.hechizos[i].clone();
            // El viejo mostraba "(None)" en los lugares vacíos.
            let t = if n == 0 {
                "(Vacío)".to_string()
            } else {
                nombre
            };
            if self.hech_sel == Some(i) {
                self.ui.rect(f, rgb(0, 0, 128));
            }
            let col = if n == 0 {
                Color::new(0.6, 0.6, 0.6, 1.0)
            } else {
                BLANCO
            };
            self.ui.texto(&t, f.x + 2.0, f.y, 11.0, col);
            self.ayuda_hechizo(f, i);
            if f.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                let doble = self.ui.doble_click && self.hech_sel == Some(i);
                let a = self.atajo_de_hechizo(i);
                self.empezar_arrastre(a);
                self.hech_sel = Some(i);
                if doble {
                    self.lanzar_hechizo();
                }
            } else if n != 0 && f.contiene(self.ui.mouse) && self.ui.click_der {
                // D-460: el libro tiene 35 lugares y se pueden comprar más.
                self.ui.click_der = false;
                self.hech_sel = Some(i);
                self.olvidar_hechizo_elegido();
            }
        }
        self.ui.recortar(None);
        // Barra de desplazamiento fina (la lista tiene 35 lugares y se ven 13: antes no había
        // forma de saber que había más abajo salvo la rueda).
        if max_scroll > 0 {
            let carril = r(a.x + a.w - 4.0, a.y + 1.0, 3.0, a.h - 2.0);
            self.ui.rect(carril, Color::new(1.0, 1.0, 1.0, 0.08));
            let alto_barra = (carril.h * visibles as f32 / MAX_HECHIZOS as f32).max(12.0);
            let y =
                carril.y + (carril.h - alto_barra) * self.hech_scroll as f32 / max_scroll as f32;
            self.ui.rect(
                r(carril.x, y, carril.w, alto_barra),
                Color::new(0.85, 0.75, 0.55, 0.6),
            );
        }
        // Las flechas de `cmdMoverHechi`: en el viejo eran imágenes invisibles sobre el fondo;
        // acá se dibujan para que se sepa que están.
        for (k, y) in [193.0, 225.0].into_iter().enumerate() {
            let b = r(765.0, y, 17.0, 26.0);
            let hay = self
                .hech_sel
                .is_some_and(|s| if k == 0 { s > 0 } else { s + 1 < MAX_HECHIZOS });
            let encima = b.contiene(self.ui.mouse);
            self.ui.rect(
                b,
                Color::new(0.0, 0.0, 0.0, if encima { 0.75 } else { 0.55 }),
            );
            self.ui.borde(b, Color::new(0.55, 0.50, 0.42, 0.8));
            let col = if !hay {
                Color::new(0.5, 0.5, 0.5, 0.6)
            } else if encima {
                Color::new(1.0, 0.85, 0.5, 1.0)
            } else {
                Color::new(0.9, 0.85, 0.75, 1.0)
            };
            let (cx, cy, s) = (
                self.ui.x(b.x + b.w / 2.0),
                self.ui.y(b.y + b.h / 2.0),
                self.ui.escala,
            );
            let (p1, p2, p3) = if k == 0 {
                (
                    vec2(cx, cy - 4.0 * s),
                    vec2(cx - 5.0 * s, cy + 3.0 * s),
                    vec2(cx + 5.0 * s, cy + 3.0 * s),
                )
            } else {
                (
                    vec2(cx, cy + 4.0 * s),
                    vec2(cx + 5.0 * s, cy - 3.0 * s),
                    vec2(cx - 5.0 * s, cy - 3.0 * s),
                )
            };
            draw_triangle(p1, p2, p3, col);
            self.ui.ayuda_si(
                b,
                if k == 0 {
                    "Subir el hechizo elegido"
                } else {
                    "Bajar el hechizo elegido"
                },
            );
        }
        // `CmdLanzar`, `cmdInfo`, `cmdMoverHechi` (1 sube, 0 baja).
        if self.boton_fondo(r(583.0, 321.0, 126.0, 32.0)) {
            self.lanzar_hechizo();
        }
        if self.boton_fondo(r(707.0, 321.0, 67.0, 32.0)) {
            self.info_hechizo();
        }
        if self.boton_fondo(r(765.0, 193.0, 17.0, 26.0)) {
            if let Some(s) = self.hech_sel.filter(|&s| s > 0) {
                self.enviar(C::MoveSpell {
                    unused: true,
                    unused2: s as u8 + 1,
                });
                self.hechizos.swap(s, s - 1);
                self.hech_sel = Some(s - 1);
            }
        }
        if self.boton_fondo(r(765.0, 225.0, 17.0, 26.0)) {
            if let Some(s) = self.hech_sel.filter(|&s| s + 1 < MAX_HECHIZOS) {
                self.enviar(C::MoveSpell {
                    unused: false,
                    unused2: s as u8 + 1,
                });
                self.hechizos.swap(s, s + 1);
                self.hech_sel = Some(s + 1);
            }
        }
    }

    fn clasica_menu(&mut self) {
        // Los botones están dibujados en `Menu.jpg` (C-197: la incrustada, con "Familiar"
        // agregado y, C-199, "Guía de clase"; `assets/clasica/logo/menu_familiar.py`).
        for (que, b) in botones_menu(self.battle.activo) {
            if b.contiene(self.ui.mouse) {
                // Los botones son parte del dibujo: sin esto no se notaba cuál se iba a apretar.
                let alfa = if self.ui.boton_abajo { 0.18 } else { 0.10 };
                self.ui.rect(b, Color::new(1.0, 0.85, 0.5, alfa));
                self.ui.borde(b, Color::new(1.0, 0.85, 0.5, 0.7));
            }
            if self.boton_fondo(b) {
                match que {
                    BotonMenu::Grupo => self.v.party = !self.v.party,
                    BotonMenu::Estadisticas => {
                        self.enviar(C::RequestEstadisticas);
                        self.v.estadisticas = true;
                    }
                    // C-197: el panel del familiar (antes una caja vacía en Estadísticas).
                    BotonMenu::Familiar => {
                        if self.v.familiar.take().is_none() {
                            self.abrir_familiar();
                        }
                    }
                    // C-199: qué comprar en cada nivel (`guia_clase.rs`).
                    BotonMenu::Guia => self.abrir_guia(),
                    BotonMenu::Clanes => self.enviar(C::RequestGuildLeaderInfo),
                    // D-191 / D-195: el diario de misiones y el estado del torneo.
                    BotonMenu::Quests => self.comando_extra("QUEST"),
                    BotonMenu::Torneos => self.comando_extra("TORNEO"),
                    BotonMenu::Opciones => self.abrir_opciones(),
                    BotonMenu::Tienda => self.comando_extra("TIENDA"),
                    BotonMenu::Ranking => self.abrir_ranking(),
                    BotonMenu::Coliseo => self.comando_extra("BATALLA"),
                    BotonMenu::Partidas => self.abrir_cola(),
                    BotonMenu::Base => self.comando_extra("BASE"),
                }
            }
        }
    }

    // ------------------------------------------------------------------ Barras

    fn clasica_barras(&mut self) {
        let u = self.user.clone();
        let barras = [
            (
                583.0,
                392.0,
                u.min_hp as f32,
                u.max_hp as f32,
                rgb(192, 0, 0),
            ),
            (
                583.0,
                419.0,
                u.min_man as f32,
                u.max_man as f32,
                rgb(0, 192, 192),
            ),
            (
                583.0,
                446.0,
                u.min_sta as f32,
                u.max_sta as f32,
                rgb(192, 192, 0),
            ),
            (
                688.0,
                419.0,
                u.min_ham as f32,
                u.max_ham as f32,
                rgb(0, 192, 0),
            ),
            (
                688.0,
                446.0,
                u.min_agu as f32,
                u.max_agu as f32,
                rgb(0, 0, 192),
            ),
        ];
        let trazo = if self.ui.mejorado {
            ui::Trazo::Contorno
        } else {
            ui::Trazo::Plano
        };
        for (x, y, v, m, c) in barras {
            // Cada `Shape` mide 91×9; el texto (`lblHP`...) va centrado sobre la barra.
            let a = r(x, y, 91.0, 9.0);
            if m > 0.0 {
                self.ui.relleno_barra(a, v / m, c);
            }
            let t = format!("{}/{}", v as i32, m as i32);
            self.ui.texto_caja(
                &t,
                r(a.x + 1.0, a.y, a.w - 2.0, a.h),
                ui::Alin::Centro,
                9.0,
                BLANCO,
                true,
                trazo,
            );
        }
        // Oro (`GldLbl`) centrado en el recuadro negro de `Main.jpg` (x 707..782, y 383..394;
        // el `Label` del `.frm` está 2 píxeles más arriba) y `cmdDropGold`.
        let oro = u.oro.to_string();
        let sombra = self.trazo_hud();
        self.ui.texto_caja(
            &oro,
            r(709.0, 384.0, 71.0, 10.0),
            ui::Alin::Centro,
            9.0,
            BLANCO,
            true,
            sombra,
        );
        let bolsa = r(684.0, 378.0, 20.0, 20.0);
        let tirable = !self.battle.activo;
        self.ui
            .ayuda_si(bolsa, if tirable { "Tirar oro" } else { "Monedas de batalla" });
        if tirable && self.boton_fondo(bolsa) && u.oro > 0 {
            self.v.cantidad = Some((Cantidad::TirarOro, String::new()));
            self.ui.foco = Some(ui::id("cantidad"));
        }
    }

    // ------------------------------------------------------------------ Posición, modos, atributos, minimapa

    fn clasica_abajo_derecha(&mut self) {
        let t = format!(
            "Posición: {}, {}, {}",
            self.mundo.mapa, self.mundo.user_x, self.mundo.user_y
        );
        // En el `.exe` que usan los jugadores el texto queda centrado en x = 667 (no en el centro
        // del `Label2` del fuente, 679,5): medido en capturas del viejo.
        let sombra = self.trazo_hud();
        self.ui.texto_caja(
            &t,
            r(667.0 - 95.0, 468.0, 190.0, 13.0),
            ui::Alin::Centro,
            12.0,
            BLANCO,
            true,
            sombra,
        );
        let pos = r(576.0, 468.0, 207.0, 17.0);
        if !self.mundo.nombre_mapa.is_empty() {
            let n = self.mundo.nombre_mapa.clone();
            self.ui.ayuda_si(pos, &n);
        }
        // Modos: combate, seguro (y rol, que el viejo dejaba oculto).
        let combate = if self.user.combate {
            "modocombate"
        } else {
            "nomodocombate"
        };
        self.imagen_incrustada(combate, r(588.0, 508.0, 20.0, 17.0));
        let seguro = if self.user.seguro {
            "modoseguro"
        } else {
            "nomodoseguro"
        };
        self.imagen_incrustada(seguro, r(616.0, 508.0, 20.0, 17.0));
        let ac = r(588.0, 508.0, 20.0, 17.0);
        let t = format!(
            "Modo combate: {} ({})",
            if self.user.combate {
                "activado"
            } else {
                "desactivado"
            },
            crate::teclas::nombre_visible(&self.cfg.teclas.modo_combate)
        );
        self.ui.ayuda_si(ac, &t);
        if self.boton_fondo(ac) {
            self.user.combate = !self.user.combate;
            self.enviar(C::CombatModeToggle);
        }
        let asg = r(616.0, 508.0, 20.0, 17.0);
        let t = format!(
            "Seguro: {} ({})",
            if self.user.seguro {
                "activado (no atacás ciudadanos)"
            } else {
                "desactivado"
            },
            crate::teclas::nombre_visible(&self.cfg.teclas.seguro)
        );
        self.ui.ayuda_si(asg, &t);
        if self.boton_fondo(asg) {
            self.enviar(C::SafeToggle);
        }
        // Fuerza y agilidad.
        let fc = |v: u8| if v >= 35 { rgb(192, 64, 0) } else { BLANCO };
        let (fu, ag) = (self.user.fuerza, self.user.agilidad);
        self.ui.texto_caja(
            &fu.to_string(),
            r(624.5, 556.0, 23.0, 12.0),
            ui::Alin::Izq,
            11.0,
            fc(fu),
            true,
            sombra,
        );
        self.ui.texto_caja(
            &ag.to_string(),
            r(624.5, 568.5, 23.0, 12.0),
            ui::Alin::Izq,
            11.0,
            fc(ag),
            true,
            sombra,
        );
        // Minimapa.
        self.dibujar_minimapa_en(MINIMAPA, false);
    }

    // ------------------------------------------------------------------ Macros

    /// Descripción de lo que hace el macro `i` (ayuda del cuadro y ventana de teclas).
    pub fn descripcion_macro(&self, i: usize) -> String {
        let m = self.cfg.macros.get(i).cloned().unwrap_or_default();
        match m.accion {
            1 => format!("Enviar comando /{}", m.comando),
            2 => {
                let n = self
                    .hechizos
                    .get((m.hechizo as usize).wrapping_sub(1))
                    .map(|h| h.1.clone())
                    .unwrap_or_default();
                format!(
                    "Lanzar hechizo: {}",
                    if n.is_empty() {
                        format!("posición {}", m.hechizo)
                    } else {
                        n
                    }
                )
            }
            3..=5 => {
                let it = self
                    .inv
                    .get((m.casilla as usize).wrapping_sub(1))
                    .cloned()
                    .unwrap_or_default();
                let que = if m.accion == 3 { "Equipar" } else { "Usar" };
                let n = if it.vacio() {
                    format!("casilla {} (vacía)", m.casilla)
                } else {
                    it.nombre
                };
                format!("{que}: {n}")
            }
            _ => "Sin asignar".to_string(),
        }
    }

    /// Los 11 cuadros de macros de abajo (`picMacro`). Con la clásica mejorada cada cuadro
    /// muestra su tecla (como los atajos del cliente de referencia) y una marca si se auto-usa.
    fn clasica_macros(&mut self) {
        for (i, x) in MACROS_X.iter().enumerate() {
            let a = r(*x, 562.0, 32.0, 32.0);
            let m = self.cfg.macros.get(i).cloned().unwrap_or_default();
            let grh = match m.accion {
                1 => 17506,
                2 => 609,
                3..=5 => self
                    .inv
                    .get((m.casilla as usize).wrapping_sub(1))
                    .map(|it| it.grh as i32)
                    .unwrap_or(0),
                _ => 0,
            };
            if grh > 0 {
                self.grh_ui(grh, a.x, a.y, 32.0, 32.0, WHITE);
            }
            let auto = self.cfg.auto_usar(i);
            let activo = self.auto_activo == Some(i);
            if self.ui.mejorado {
                let tecla = crate::teclas::etiqueta_corta(
                    self.cfg
                        .teclas
                        .macros
                        .get(i)
                        .map(String::as_str)
                        .unwrap_or(""),
                );
                self.ui.texto_caja(
                    &tecla,
                    r(a.x + 1.0, a.y, 30.0, 10.0),
                    ui::Alin::Izq,
                    8.0,
                    rgb(230, 230, 230),
                    true,
                    ui::Trazo::Contorno,
                );
                if auto && m.accion != 0 {
                    let col = if activo {
                        rgb(120, 255, 120)
                    } else {
                        rgb(240, 200, 90)
                    };
                    self.ui.texto_caja(
                        "AUTO",
                        r(a.x, a.y + 23.0, 31.0, 9.0),
                        ui::Alin::Der,
                        7.0,
                        col,
                        true,
                        ui::Trazo::Contorno,
                    );
                }
                if activo {
                    self.ui.borde(a, rgb(120, 255, 120));
                }
            }
            let mut tecla = self.nombre_tecla_macro(i);
            if let Some(b) = self.raton_de_macro(i) {
                tecla = format!("{tecla}, {b}");
            }
            let ayuda = if m.accion == 0 {
                format!(
                    "Macro {} ({tecla}): sin asignar. Clic para asignar una acción.",
                    i + 1
                )
            } else {
                let modo = if auto {
                    format!("Auto-usar: mantené {tecla} (o el botón del mouse) y se repite")
                } else if m.repetible() {
                    "Auto-usar: no (se activa en Opciones → Macros o con clic derecho)".to_string()
                } else {
                    "Una vez por apretada".to_string()
                };
                format!(
                    "Macro {} ({tecla}): {}\n{modo}\nClic derecho: cambiar",
                    i + 1,
                    self.descripcion_macro(i)
                )
            };
            self.ui.ayuda_si(a, &ayuda);
            if a.contiene(self.ui.mouse)
                && !self.ui.click_usado
                && (self.ui.click || self.ui.click_der)
            {
                let der = self.ui.click_der;
                self.ui.click_usado = true;
                if m.accion == 0 || der {
                    self.abrir_macro(i);
                } else if !auto {
                    // Con auto-usar lo atiende `atender_auto_usar` mientras el botón esté abajo.
                    self.ejecutar_macro(i);
                }
            }
        }
    }

    pub(crate) fn abrir_macro(&mut self, i: usize) {
        let m = self.cfg.macros.get(i).cloned().unwrap_or_default();
        let accion = match m.accion {
            0 => 1,
            5 => 4,
            a => a,
        };
        self.v.macro_editar = Some(VMacro {
            indice: i,
            accion,
            comando: m.comando,
            auto: self.cfg.auto_marcado(i),
        });
    }

    /// Lanza el hechizo de la posición `s` (0..) de la lista sin cambiar el elegido.
    pub fn lanzar_hechizo_n(&mut self, s: usize) {
        if self.hechizos.get(s).map(|h| h.0 != 0).unwrap_or(false) && !self.user.muerto() {
            let antes = self.hech_sel;
            self.hech_sel = Some(s);
            self.lanzar_hechizo();
            self.hech_sel = antes.or(Some(s));
        }
    }

    /// C-209: casilla (1..) a usar para el macro `i` de objeto. Si el macro recuerda el objeto
    /// y su casilla se vació o cambió, busca otra casilla con el mismo objeto (como los
    /// atajos). Los macros guardados antes aprenden el objeto la primera vez que se usan.
    pub fn casilla_macro(&mut self, i: usize) -> u8 {
        let Some(m) = self.cfg.macros.get(i).cloned() else {
            return 0;
        };
        let todo = self.todo_inv();
        if m.obj == 0 {
            if let Some(it) = todo.get((m.casilla as usize).wrapping_sub(1)).filter(|it| !it.vacio()) {
                self.cfg.macros[i].obj = it.obj;
            }
            return m.casilla;
        }
        match crate::atajos::buscar_objeto(&todo, m.obj, m.casilla) {
            Some(s) => {
                let c = crate::equipo::slot_de_indice(s);
                if c != m.casilla {
                    self.cfg.macros[i].casilla = c;
                }
                c
            }
            None => m.casilla,
        }
    }

    /// `frmBindKey.Bind_Accion`: una vez (tecla apretada o clic en el cuadro).
    pub fn ejecutar_macro(&mut self, i: usize) {
        let Some(m) = self.cfg.macros.get(i).cloned() else {
            return;
        };
        match m.accion {
            1 => {
                let c = m.comando.trim().to_string();
                if !c.is_empty() {
                    self.comando(&format!("/{c}"));
                }
            }
            2 => self.lanzar_hechizo_n((m.hechizo as usize).wrapping_sub(1)),
            3 => {
                let casilla = self.casilla_macro(i);
                if !self.user.muerto() && casilla > 0 {
                    self.enviar(C::EquipItem { item_slot: casilla });
                }
            }
            4 | 5 => {
                let t = get_time();
                let casilla = self.casilla_macro(i);
                if casilla > 0 && t >= self.iv.usar {
                    self.iv.usar = t + 0.45;
                    self.enviar(C::UseItem { slot: casilla });
                }
            }
            _ => {}
        }
    }

    /// ¿Está apretado lo que dispara el macro `i` (su tecla, si es de ese macro, o el botón
    /// del mouse sobre su cuadro)?
    fn macro_mantenido(&self, i: usize) -> bool {
        let sobre = r(MACROS_X[i], 562.0, 32.0, 32.0).contiene(self.ui.mouse)
            && is_mouse_button_down(MouseButton::Left);
        let tecla = self.tecla_de_macro(i).is_some_and(|k| {
            self.macro_en(k) == Some(i)
                && match k {
                    KeyCode::LeftControl => is_key_down(k) || is_key_down(KeyCode::RightControl),
                    KeyCode::LeftShift => is_key_down(k) || is_key_down(KeyCode::RightShift),
                    _ => is_key_down(k),
                }
        });
        sobre || tecla || self.macro_en_raton(i)
    }

    /// Auto-usar: mientras se mantiene la tecla de un macro con la casilla *Auto-usar* (o el
    /// botón del mouse sobre su cuadro) la acción se repite al ritmo que acepta el servidor.
    ///
    /// El cliente viejo no lo tiene (los F se atienden en `Form_KeyUp`, una vez por apretada);
    /// el de referencia (AO 2.0) limita cada acción del lado del cliente con los intervalos del
    /// servidor (`ShouldBlockAction`), y así se hace acá:
    /// - **Ítems** (pociones, comida): el servidor acepta un `UseItem` cada
    ///   `IntervaloUserPuedeUsar` (125 ms en `Server.ini`) y al 20.º seguido que llega antes de
    ///   tiempo expulsa (`intervalo_permite_usar`). Se manda uno cada [`AUTO_USAR_INTERVALO`]
    ///   y sólo si el anterior ya tuvo respuesta (`ChangeInventorySlot` de esa casilla); si no la
    ///   tuvo se espera [`AUTO_USAR_SIN_RESPUESTA`].
    /// - **Hechizos**: vuelve a preparar el hechizo (`CastSpell` + `Work`) cuando el anterior ya
    ///   se tiró con el clic (no hay objetivo pendiente) y pasó el intervalo de lanzar.
    /// - **Comandos**: uno cada [`AUTO_COMANDO_INTERVALO`].
    pub fn atender_auto_usar(&mut self) {
        let mut activo = None;
        if self.pantalla == Pantalla::Juego
            && !self.escribiendo
            && self.ui.foco.is_none()
            && !self.v.alguna_modal()
        {
            activo = (0..MAX_MACROS).find(|&i| self.cfg.auto_usar(i) && self.macro_mantenido(i));
        }
        self.auto_activo = activo;
        let Some(i) = activo else {
            self.auto_uso = None;
            self.auto_otro = None;
            return;
        };
        let m = self.cfg.macros[i].clone();
        let t = get_time();
        match m.accion {
            4 | 5 => {
                let slot = self.casilla_macro(i);
                let hay = self
                    .inv
                    .get((slot as usize).wrapping_sub(1))
                    .map(|it| !it.vacio() && it.cantidad > 0)
                    .unwrap_or(false);
                if slot == 0 || !hay || self.user.muerto() {
                    self.auto_uso = None;
                    return;
                }
                // También respeta (y corre) el intervalo de los usos a mano (doble clic, U,
                // atajos): mezclados nunca salen dos usos a menos de 125 ms (D-341).
                // D-361: las pociones, una cada 500 ms (`enviar` no manda las adelantadas).
                let pocion_lista = !self.es_pocion(slot) || t >= self.iv.pocion;
                if t >= self.iv.usar && pocion_lista && auto_usar_listo(self.auto_uso, slot, t) {
                    self.auto_uso = Some((slot, t, false));
                    self.iv.usar = self.iv.usar.max(t + AUTO_USAR_INTERVALO);
                    self.enviar(C::UseItem { slot });
                }
            }
            2 => {
                let pendiente = self.usando_skill == SKILL_MAGIA;
                let listo = self
                    .auto_otro
                    .map_or(true, |(j, u)| j != i || t - u >= AUTO_HECHIZO_INTERVALO);
                if !pendiente && listo && t >= self.iv.hechizo {
                    self.auto_otro = Some((i, t));
                    self.lanzar_hechizo_n((m.hechizo as usize).wrapping_sub(1));
                }
            }
            1 if self
                .auto_otro
                .map_or(true, |(j, u)| j != i || t - u >= AUTO_COMANDO_INTERVALO) =>
            {
                self.auto_otro = Some((i, t));
                self.ejecutar_macro(i);
            }
            _ => {}
        }
    }

    /// Ventana para asignar un macro (`frmBindKey`): tecla, acción, comando y *Auto-usar*.
    pub fn v_macro(&mut self) {
        let Some(mut v) = self.v.macro_editar.take() else {
            return;
        };
        let a = centrado_ventana(260.0, 318.0);
        if self.ventana(a, "Asignar acción") || self.ui.escape {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        let tecla = self.nombre_tecla_macro(v.indice);
        self.ui.texto_caja(
            &format!("Macro {} — tecla {tecla}", v.indice + 1),
            r(a.x + 10.0, a.y + 6.0, a.w - 20.0, 18.0),
            ui::Alin::Centro,
            14.0,
            ui::C_TITULO,
            true,
            ui::Trazo::Plano,
        );
        self.ui.texto_caja(
            "(la tecla se cambia en Opciones → Macros)",
            r(a.x + 10.0, a.y + 24.0, a.w - 20.0, 13.0),
            ui::Alin::Centro,
            11.0,
            ui::C_GRIS,
            false,
            ui::Trazo::Plano,
        );
        let f = r(a.x + 10.0, a.y + 44.0, a.w - 20.0, 150.0);
        self.ui.marco(f, "Acción");
        let opciones = [
            (1u8, "Enviar comando"),
            (2, "Lanzar hechizo elegido"),
            (4, "Usar ítem elegido"),
            (3, "Equipar ítem elegido"),
        ];
        for (k, (acc, t)) in opciones.iter().enumerate() {
            let y = f.y + 18.0 + k as f32 * 20.0 + if k > 0 { 26.0 } else { 0.0 };
            let mut sel = v.accion == *acc;
            if self.ui.casilla(f.x + 10.0, y, t, &mut sel) {
                v.accion = *acc;
            }
            if k == 0 {
                self.ui.texto("/", f.x + 28.0, y + 22.0, 12.0, ui::C_TEXTO);
                let c = r(f.x + 36.0, y + 20.0, f.w - 46.0, 19.0);
                if v.accion == 1 {
                    self.ui.campo(
                        "macro.cmd",
                        c,
                        &mut v.comando,
                        OpcCampo {
                            clave: false,
                            max: 120,
                            solo_numeros: false,
                        },
                    );
                } else {
                    let mut tmp = v.comando.clone();
                    self.ui
                        .campo("macro.cmd.off", c, &mut tmp, OpcCampo::default());
                }
            }
        }
        let que = match v.accion {
            2 => self
                .hech_sel
                .and_then(|s| self.hechizos.get(s))
                .map(|h| format!("Hechizo: {}", h.1))
                .unwrap_or_else(|| "Elegí un hechizo en la lista.".into()),
            3 | 4 => self
                .inv_sel
                .and_then(|s| self.inv.get(s))
                .filter(|i| !i.vacio())
                .map(|i| format!("Ítem: {}", i.nombre))
                .unwrap_or_else(|| "Elegí un ítem del inventario.".into()),
            _ => String::new(),
        };
        self.ui.texto_caja(
            &que,
            r(f.x + 8.0, f.y + f.h - 18.0, f.w - 16.0, 14.0),
            ui::Alin::Izq,
            11.0,
            ui::C_TITULO,
            false,
            ui::Trazo::Plano,
        );
        // Auto-usar.
        let repetible = v.accion != 3;
        let y = f.y + f.h + 8.0;
        if repetible {
            self.ui
                .casilla(a.x + 20.0, y, "Auto-usar (mantener apretado)", &mut v.auto);
        } else {
            self.ui
                .tilde_gris(a.x + 20.0, y, "Auto-usar (no para equipar)");
        }
        let nota = "Mantené la tecla o el botón del mouse sobre el cuadro y la acción se repite al ritmo que permite el servidor.";
        for (k, l) in self
            .ui
            .envolver(nota, a.w - 40.0, 10.0)
            .iter()
            .enumerate()
            .take(3)
        {
            self.ui
                .texto(l, a.x + 20.0, y + 18.0 + k as f32 * 12.0, 10.0, ui::C_GRIS);
        }
        let yb = a.y + a.h - 32.0;
        let borrar = self.ui.boton(r(a.x + 10.0, yb, 74.0, 24.0), "Quitar");
        let cancelar = self.ui.boton(r(a.x + 92.0, yb, 76.0, 24.0), "Cancelar");
        let aceptar = self.ui.boton(r(a.x + 176.0, yb, 74.0, 24.0), "Aceptar") || self.ui.enter;
        if cancelar {
            self.ui.foco = None;
            return;
        }
        if borrar {
            self.cfg.macros.resize(MAX_MACROS, Macro::default());
            self.cfg.macros[v.indice] = Macro {
                auto: Some(v.auto),
                ..Default::default()
            };
            self.guardar_config();
            self.ui.foco = None;
            return;
        }
        if aceptar {
            self.ui.enter = false;
            let mut m = Macro {
                accion: v.accion,
                auto: Some(v.auto),
                ..Default::default()
            };
            match v.accion {
                1 => {
                    let c = v.comando.trim().trim_start_matches('/').to_uppercase();
                    if c.is_empty() {
                        self.mensaje("Debes escribir un comando válido a enviar.");
                        self.v.macro_editar = Some(v);
                        return;
                    }
                    m.comando = c;
                }
                2 => m.hechizo = self.hech_sel.map(|s| s as u8 + 1).unwrap_or(0),
                _ => {
                    m.casilla = self.inv_sel.map(|s| s as u8 + 1).unwrap_or(0);
                    m.obj = self
                        .inv
                        .get((m.casilla as usize).wrapping_sub(1))
                        .map_or(0, |it| it.obj);
                }
            }
            if (m.accion == 2 && m.hechizo == 0) || (m.accion >= 3 && m.casilla == 0) {
                let que = if m.accion == 2 {
                    "un hechizo de la lista"
                } else {
                    "un ítem del inventario"
                };
                self.mensaje(format!("Primero elegí {que}."));
                self.v.macro_editar = Some(v);
                return;
            }
            self.cfg.macros.resize(MAX_MACROS, Macro::default());
            self.cfg.macros[v.indice] = m;
            self.guardar_config();
            self.ui.foco = None;
            return;
        }
        self.v.macro_editar = Some(v);
    }

    /// Botón con el estilo de las ventanas clásicas: gris de Windows en el clásico exacto,
    /// medieval en el mejorado.
    pub fn boton_windows(&mut self, a: R, t: &str) -> bool {
        let (w, m) = (self.ui.windows, self.ui.medieval);
        self.ui.windows = !self.ui.mejorado;
        self.ui.medieval = self.ui.mejorado;
        let ok = self.ui.boton(a, t);
        (self.ui.windows, self.ui.medieval) = (w, m);
        if ok {
            self.son.wav_nombre("click", 0);
        }
        ok
    }

    // ------------------------------------------------------------------ Macro de trabajo

    pub fn activar_macro_trabajo(&mut self) {
        self.macro_trabajo = Some(get_time() + INT_MACRO_TRABAJO);
        self.consola(
            "Macro Trabajo ACTIVADO",
            rgb(0, 200, 200),
            true,
            false,
            Canal::Chat,
        );
    }

    pub fn desactivar_macro_trabajo(&mut self) {
        if self.macro_trabajo.take().is_some() {
            self.usando_skill = 0;
            self.consola(
                "Macro Trabajo DESACTIVADO",
                rgb(0, 200, 200),
                true,
                false,
                Canal::Chat,
            );
        }
    }

    /// `macrotrabajo_Timer`.
    pub fn atender_macro_trabajo(&mut self) {
        let Some(t) = self.macro_trabajo else { return };
        if get_time() < t {
            return;
        }
        self.macro_trabajo = Some(get_time() + INT_MACRO_TRABAJO);
        let casilla = crate::equipo::casilla_de_trabajo(
            &self.inv,
            if self.con_equipo { self.equipo.as_slice() } else { &[] },
            self.inv_sel,
            self.ranura_sel,
        );
        let Some(casilla) = casilla.filter(|_| !self.user.muerto()) else {
            self.desactivar_macro_trabajo();
            return;
        };
        if SKILLS_MACRO.contains(&self.usando_skill)
            && !(self.usando_skill == 22 && self.v.herrero.is_some())
        {
            let (x, y) = self.ultimo_click_mundo;
            let skill = self.usando_skill;
            self.enviar(C::WorkLeftClick { x, y, skill });
            self.usando_skill = 0;
        }
        if self.v.carpintero.is_none() && self.v.oficio.is_none() {
            self.enviar(C::UseItem { slot: casilla });
        }
    }

    // ------------------------------------------------------------------ Clima

    /// `imgClima`: la imagen de la hora (`Interfaces/00.jpg` ... `23.jpg`, `setup_ambient`).
    fn clasica_clima(&mut self) {
        let hora = chrono::Timelike::hour(&chrono::Local::now());
        let nombre = if self.mundo.lluvia {
            "lluvia.jpg".to_string()
        } else {
            format!("{hora:02}.jpg")
        };
        let a = r(445.0, 562.0, 113.0, 32.0);
        self.imagen_interfaz(&nombre, a);
        // `imgClima` no decía nada: la hora y si llueve.
        let minuto = chrono::Timelike::minute(&chrono::Local::now());
        let t = format!(
            "{hora:02}:{minuto:02}{}",
            if self.mundo.lluvia {
                " · Está lloviendo"
            } else {
                ""
            }
        );
        self.ui.ayuda_si(a, &t);
    }

    // ------------------------------------------------------------------ Mapa del lugar (frmMap)

    /// `frmMap.DibujarMiniMapadx8`: el mapa actual con cada baldosa en 6×6 píxeles.
    pub fn v_mapa_local(&mut self) {
        let n = self.mundo.mapa;
        let rt = match &self.mapa_local_rt {
            Some((m, rt)) if *m == n => rt.clone(),
            _ => {
                let rt = crate::recursos::lienzo(600, 600);
                rt.texture.set_filter(FilterMode::Linear);
                let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 600.0, 600.0));
                cam.render_target = Some(rt.clone());
                set_camera(&cam);
                clear_background(BLACK);
                for capa in 0..4 {
                    for y in 1..=100 {
                        for x in 1..=100 {
                            let Some(b) = self.mundo.b(x, y) else {
                                continue;
                            };
                            let g = b.capa[capa].grh;
                            if g > 0 {
                                let px = ((x - 1) * 6) as f32;
                                let py = ((y - 1) * 6) as f32;
                                self.r
                                    .dibujar_grh_escalado(g, 0, px, py, 6.0, 6.0, WHITE, 0.0);
                            }
                        }
                    }
                }
                set_default_camera();
                self.mapa_local_rt = Some((n, rt.clone()));
                rt
            }
        };
        let a = r(100.0, 8.0, 600.0, 584.0);
        self.zonas.push(r(0.0, 0.0, ui::ANCHO, ui::ALTO));
        self.ui.ayuda = None;
        self.ui.rect(
            r(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0),
            rgb(212, 208, 200),
        );
        self.ui.recortar(Some(a));
        draw_texture_ex(
            &rt.texture,
            self.ui.x(a.x),
            self.ui.y(a.y),
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(self.ui.s(600.0), self.ui.s(600.0))),
                flip_y: true,
                ..Default::default()
            },
        );
        let (ux, uy) = (self.mundo.user_x as f32, self.mundo.user_y as f32);
        if (get_time() * 2.0) as i64 % 2 == 0 {
            self.ui.rect(
                r(a.x + (ux - 1.0) * 6.0, a.y + (uy - 1.0) * 6.0, 6.0, 6.0),
                rgb(255, 0, 0),
            );
        }
        self.ui.recortar(None);
        let t = format!(
            "{} (mapa {}) — click o Escape para cerrar",
            self.mundo.nombre_mapa, n
        );
        self.ui
            .texto_contorno(&t, a.x + 6.0, a.y + a.h - 18.0, 12.0, BLANCO, true);
        if (self.ui.click && !self.ui.click_usado) || self.ui.escape {
            self.ui.click_usado = true;
            self.ui.escape = false;
            self.v.mapa_local = false;
        }
    }

    // ------------------------------------------------------------------ Mapa del mundo

    /// Mapa del mundo: una ventana que ocupa toda la pantalla, con pestañas arriba
    /// (Superficie, Inframundo, Dungeons y Otros lugares) y el panel de criaturas y drops del
    /// mapa elegido (ver [`crate::mapa_mundo`]). Reemplaza al `Mapa.frm` del fuente, que
    /// tenía dos íconos a la izquierda para elegir superficie o inframundo.
    pub fn v_mapa_mundo(&mut self) {
        let a = if self.ui.medieval {
            r(8.0, 32.0, 784.0, 562.0)
        } else if self.ui.windows {
            r(4.0, 23.0, 792.0, 573.0)
        } else {
            r(4.0, 4.0, 792.0, 592.0)
        };
        self.zonas.push(r(0.0, 0.0, ui::ANCHO, ui::ALTO));
        // Lo de atrás se oscurece para que el mapa resalte.
        self.ui.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::new(0.0, 0.0, 0.0, 0.55),
        );
        // Escape con la ficha de una criatura abierta vuelve a la lista.
        if self.ui.escape && self.cerrar_ficha_mapa() {
            self.ui.escape = false;
        }
        if self.ventana(a, "Mapa del mundo") || self.ui.escape {
            self.ui.escape = false;
            self.v.mapa = false;
            self.v.mapa_capa = 2;
            return;
        }
        self.ui.ayuda = None;
        let pie = self.dibujar_mapa_mundo(r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 30.0));
        let c = if self.ui.windows { BLACK } else { ui::C_GRIS };
        let pie = crate::mapa_mundo::cortar_pie(&self.ui, &pie, a.w - 130.0);
        self.ui.texto(&pie, a.x + 8.0, a.y + a.h - 19.0, 12.0, c);
        self.ui.texto(
            "Escape: cerrar",
            a.x + a.w - 92.0,
            a.y + a.h - 19.0,
            11.0,
            c,
        );
        self.ui.click_usado = true;
    }
}

// ---------------------------------------------------------------------- Comercio y bóveda

/// Posición de `frmComerciar` / `frmBancoObj` (462×511, centrados).
const VENTANA_COMERCIO: R = r(169.0, 44.0, 462.0, 511.0);
/// La bóveda, más arriba: abajo lleva la tira de cantidades rápidas y la del oro (C-198).
const VENTANA_BOVEDA: R = r(169.0, 26.0, 462.0, 511.0);

/// Colores de las casillas de comercio y bóveda en la mejorada: C-195, cajas oscuras hundidas
/// en la madera con letra clara y tibia (D-441: las listas pasaron a casillas).
const LISTA_FONDO: Color = Color::new(0.055, 0.042, 0.030, 0.93);
const LISTA_LETRA: Color = Color::new(0.94, 0.89, 0.78, 1.0);
/// Letra de la tira del oro de la bóveda, sobre la madera clara de `boveda.jpg`.
const TIRA_LETRA: Color = Color::new(0.17, 0.11, 0.06, 1.0);

impl App {
    /// Cuadro de cantidad con los botones − y + (`cmdMasMenos`). Devuelve `true` con Enter en
    /// el campo.
    fn cantidad_mas_menos(&mut self, a: R, id: &str, cantidad: &mut String, fondo: Color) -> bool {
        let menos = r(a.x + 197.0, a.y + 459.0, 13.0, 28.0);
        let mas = r(a.x + 256.0, a.y + 459.0, 13.0, 28.0);
        // P-03: el `TextBox` del VB6 mide 34; ocupa el hueco entre − y + para que "10000" entre.
        let campo = r(a.x + 212.0, a.y + 464.0, 42.0, 17.0);
        // `TextBox` sin borde con el `BackColor` del `.frm` y texto negro.
        self.ui.campo_colores = Some((fondo, BLACK));
        let enter = self.ui.campo(
            id,
            campo,
            cantidad,
            OpcCampo {
                clave: false,
                max: 5,
                solo_numeros: true,
            },
        );
        let mut n = cantidad.trim().parse::<i32>().unwrap_or(1);
        for (b, nombre, d) in [(menos, "menos", -1), (mas, "mas", 1)] {
            if b.contiene(self.ui.mouse) {
                let img = if self.ui.boton_abajo {
                    format!("{nombre}-down.jpg")
                } else {
                    format!("{nombre}-over.jpg")
                };
                self.imagen_interfaz(&img, b);
            }
            if self.boton_fondo(b) {
                n += d;
            }
        }
        let n = n.clamp(1, 10000);
        if cantidad.trim().parse::<i32>().ok() != Some(n) && !cantidad.is_empty() {
            *cantidad = n.to_string();
        } else if cantidad.is_empty() && self.ui.foco != Some(ui::id(id)) {
            *cantidad = "1".into();
        }
        enter
    }

    /// Botón de imagen con su versión `-over` / `-down` (`Image1` de comercio y bóveda).
    fn boton_imagen(&mut self, a: R, base: &str) -> bool {
        if a.contiene(self.ui.mouse) {
            let img = if self.ui.boton_abajo {
                format!("{base}-down.jpg")
            } else {
                format!("{base}-over.jpg")
            };
            self.imagen_interfaz(&img, a);
        }
        self.boton_fondo(a)
    }

    /// Datos del ítem elegido arriba de las listas (`Picture1` y `Label1`).
    fn detalle_clasico(&mut self, a: R, it: &Item, precio: Option<i64>, banco: bool) {
        if it.vacio() || it.cantidad == 0 {
            return;
        }
        self.ui.rect(r(a.x + 60.0, a.y + 108.0, 32.0, 32.0), BLACK);
        if it.grh > 0 {
            self.grh_ui(it.grh as i32, a.x + 60.0, a.y + 108.0, 32.0, 32.0, WHITE);
        }
        // Label1(0) mide 195 px y recorta el nombre, como el VB6.
        self.ui
            .recortar(Some(r(a.x + 104.0, a.y + 100.0, 195.0, 20.0)));
        self.ui
            .texto(&it.nombre, a.x + 104.0, a.y + 104.0, 11.0, WHITE);
        self.ui.recortar(None);
        self.ui.texto(
            &it.cantidad.to_string(),
            a.x + 368.0,
            a.y + 104.0,
            11.0,
            WHITE,
        );
        if let Some(p) = precio {
            self.ui
                .texto(&p.to_string(), a.x + 360.0, a.y + 128.0, 11.0, WHITE);
        }
        let (l3, l4) = if banco {
            ((104.0, 120.0), (104.0, 133.0))
        } else {
            ((104.0, 120.0), (200.0, 120.0))
        };
        if it.max_hit > 0 {
            self.ui.texto(
                &format!("Max Golpe:{}", it.max_hit),
                a.x + l3.0,
                a.y + l3.1,
                11.0,
                WHITE,
            );
            self.ui.texto(
                &format!("Min Golpe:{}", it.min_hit),
                a.x + l4.0,
                a.y + l4.1,
                11.0,
                WHITE,
            );
        } else if it.def > 0 {
            self.ui.texto(
                &format!("Defensa:{}", it.def),
                a.x + l4.0,
                a.y + l4.1,
                11.0,
                WHITE,
            );
        }
    }

    /// Flechas en dos listas lado a lado de la ventana `id` (C-198): arriba y abajo mueven el
    /// elegido de la lista activa (la de la derecha si hay algo elegido ahí, si no la de la
    /// izquierda); izquierda y derecha pasan a la otra lista. Cada lista: (elegido, primera
    /// fila visible, total). Devuelve `true` si cambió el elegido.
    pub(crate) fn flechas_dos_listas(
        &mut self,
        id: Vid,
        campo: &str,
        izq: (&mut Option<usize>, &mut usize, usize),
        der: (&mut Option<usize>, &mut usize, usize),
        visibles: usize,
    ) -> bool {
        if !self.flechas_para(id, campo) {
            return false;
        }
        let (dx, dy) = self.flecha();
        let (si, ri, ti) = izq;
        let (sd, rd, td) = der;
        let en_der = sd.is_some();
        if dx < 0 && en_der {
            *si = crate::navegar::mover_sel(sd.map(|s| s.min(ti.saturating_sub(1))), 0, ti);
            *sd = None;
        } else if dx > 0 && !en_der {
            *sd = crate::navegar::mover_sel(si.map(|s| s.min(td.saturating_sub(1))), 0, td);
            *si = None;
        } else if dy != 0 {
            if en_der {
                *sd = crate::navegar::mover_sel(*sd, dy, td);
            } else {
                *si = crate::navegar::mover_sel(*si, dy, ti);
            }
        } else {
            return false;
        }
        if let Some(s) = *si {
            *ri = crate::navegar::scroll_para(s, *ri, visibles);
        }
        if let Some(s) = *sd {
            *rd = crate::navegar::scroll_para(s, *rd, visibles);
        }
        true
    }

    /// [`App::flechas_dos_listas`] en la tienda (vendedor a la izquierda, inventario a la
    /// derecha).
    pub(crate) fn flechas_tienda(
        &mut self,
        v: &mut VComercio,
        total_npc: usize,
        total_inv: usize,
        visibles: usize,
    ) {
        if self.flechas_dos_listas(
            Vid::Comercio,
            "com.cant",
            (&mut v.sel_npc, &mut v.scroll_npc, total_npc),
            (&mut v.sel_inv, &mut v.scroll_inv, total_inv),
            visibles,
        ) {
            v.teclado = true;
        }
    }

    /// Casillas de la tienda del vendedor (D-441): un comerciante grande manda 50 (el servidor,
    /// con `[compat] tiendas_de_50`); los demás, 25 como siempre.
    fn casillas_tienda(&self) -> usize {
        let n = if self.v.npc_inv.iter().skip(25).any(|i| !i.vacio()) {
            MAX_NPC
        } else {
            25.min(self.v.npc_inv.len())
        };
        // C-267: 25 y 50 dejan una casilla suelta en la última fila; vacía, no se dibuja.
        let suelta = self.ui.mejorado && n > 1 && self.v.npc_inv.get(n - 1).map_or(true, |i| i.vacio());
        n - suelta as usize
    }

    /// Lado más grande de las casillas del mercader y la bóveda.
    fn lado_casilla(&self) -> f32 {
        if self.ui.oscuro { crate::mercader::CASILLA } else { 33.0 }
    }

    /// La tienda del vendedor en casillas como el inventario (D-441): el ícono (en rojo lo que
    /// la clase no puede usar), la cantidad arriba a la izquierda y el marco del gráfico 2 en la
    /// elegida; el precio sale al pasar el mouse y al elegir. No se arrastra. Devuelve (clic con
    /// doble clic, casilla bajo el mouse, columnas).
    fn grilla_tienda(
        &mut self,
        area: R,
        n: usize,
        sel: Option<usize>,
    ) -> (Option<(usize, bool)>, Option<usize>, usize) {
        let items: Vec<Item> = self.v.npc_inv.iter().take(n).cloned().collect();
        let (celdas, cols) = crate::arrastre::celdas_grilla(area, items.len(), self.lado_casilla());
        let (mut click, mut encima) = (None, None);
        for (i, c) in celdas.iter().copied().enumerate() {
            if self.ui.oscuro {
                self.fondo_casillero(c);
            } else if self.ui.mejorado {
                self.ui.rect(c, LISTA_FONDO);
                self.ui.bisel(c, false);
            } else {
                self.ui.rect(c, BLACK);
                self.ui.borde(c, rgb(64, 64, 64));
            }
            let lado = c.w - 1.0;
            let it = &items[i];
            if !it.vacio() && it.grh > 0 {
                let col = if it.puede_usar { WHITE } else { rgb(255, 0, 0) };
                self.grh_ui(it.grh as i32, c.x, c.y, lado, lado, col);
                self.ui.texto_contorno(&it.cantidad.to_string(), c.x + 1.0, c.y, 9.0, BLANCO, false);
            } else if !it.vacio() {
                let ini: String = it
                    .nombre
                    .split_whitespace()
                    .filter_map(|p| p.chars().next())
                    .take(3)
                    .collect();
                self.ui.texto_caja(&ini, c, ui::Alin::Centro, 10.0, LISTA_LETRA, true, ui::Trazo::Sombra);
            }
            if sel == Some(i) {
                if self.ui.oscuro {
                    self.ui.borde(c, crate::oscuro::O_TITULO);
                    self.ui.borde(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), crate::oscuro::O_TITULO);
                } else if self.r.graficos.get(2).is_some() {
                    self.grh_ui(2, c.x, c.y, lado, lado, WHITE);
                } else {
                    self.ui.borde(c, WHITE);
                }
            }
            self.tutorial_en_casilla(c, it);
            if c.contiene(self.ui.mouse) {
                encima = Some(i);
                if self.ui.click && !self.ui.click_usado {
                    self.ui.click_usado = true;
                    click = Some((i, self.ui.doble_click && sel == Some(i)));
                    self.son.wav_nombre("click", 0);
                }
            }
        }
        (click, encima, cols)
    }

    /// `frmComerciar`, con la tienda y el inventario en casillas como la bóveda (D-441): se
    /// elige y *Comprar* / *Vender* con la cantidad, o doble clic, o las flechas y Enter.
    /// En la mejorada va con el panel oscuro ([`crate::mercader`], C-267); en la exacta, con la
    /// imagen del viejo.
    pub fn v_comercio_clasico(&mut self) {
        let Some(mut v) = self.v.comercio.take() else {
            return;
        };
        let osc = self.ui.mejorado;
        let a = if osc { crate::mercader::comercio(self.casillas_tienda().max(self.inv.len())) } else { VENTANA_COMERCIO };
        let (mut cerrar, mut y0) = (false, a.y);
        if osc {
            (cerrar, y0) = self.ventana_oscura(a, "Comercio");
        } else {
            self.zonas.push(a);
            self.imagen_interfaz("comerciar.jpg", r(a.x, a.y, 465.0, 509.0));
        }
        let m = crate::mercader::medidas(a, y0, a.h - crate::mercader::RESTO_COMERCIO);
        if self.v.npc_inv.len() < MAX_NPC {
            self.v.npc_inv.resize(MAX_NPC, Item::default());
        }
        let (g_npc, g_inv) = if osc {
            self.texto_madera("Lo que vende", m.titulos[0], 12.0, crate::oscuro::O_TITULO, ui::Alin::Centro);
            self.texto_madera("Tu inventario", m.titulos[1], 12.0, crate::oscuro::O_TITULO, ui::Alin::Centro);
            (m.grillas[0], m.grillas[1])
        } else {
            (r(a.x + 49.0, a.y + 172.0, 166.0, 264.0), r(a.x + 248.0, a.y + 172.0, 166.0, 264.0))
        };
        let n_npc = self.casillas_tienda();
        if v.sel_npc.is_some_and(|i| i >= n_npc) {
            v.sel_npc = None;
        }
        if v.sel_inv.is_some_and(|i| i >= self.inv.len()) {
            v.sel_inv = None;
        }
        let (click_n, encima_n, cols_n) = self.grilla_tienda(g_npc, n_npc, v.sel_npc);
        let (click_i, encima_i, cols_i) = self.grilla_objetos(g_inv, None, v.sel_inv);
        let mut doble = (false, false);
        if let Some((i, d)) = click_n {
            v.sel_npc = Some(i);
            v.sel_inv = None;
            v.teclado = false;
            doble.0 = d;
        }
        if let Some((i, d)) = click_i {
            v.sel_inv = Some(i);
            v.sel_npc = None;
            v.teclado = false;
            doble.1 = d;
        }
        // Flechas: en la grilla de lo elegido (arriba/abajo de a una fila); sin elegido, la tienda.
        if self.flechas_para(Vid::Comercio, "com.cant") {
            let (dx, dy) = self.flecha();
            if dx != 0 || dy != 0 {
                let (sel, total, cols) = if v.sel_inv.is_some() {
                    (&mut v.sel_inv, self.inv.len(), cols_i)
                } else {
                    (&mut v.sel_npc, n_npc, cols_n)
                };
                *sel = crate::navegar::mover_sel(*sel, dx + dy * cols as i32, total);
                v.teclado = true;
            }
        }
        use crate::info_objetos::Lugar;
        if let Some(i) = encima_n {
            let it = self.v.npc_inv[i].clone();
            self.ayuda_item(&it, Lugar::Tienda);
        }
        if let Some(i) = encima_i {
            let it = self.inv[i].clone();
            self.ayuda_item(&it, Lugar::Inventario);
        }
        // C-198: lo más que se puede comprar (oro, lo que tiene el vendedor) o vender (la pila).
        let max = match (v.sel_npc, v.sel_inv) {
            (Some(i), _) => self.v.npc_inv.get(i).filter(|it| !it.vacio()).map(|it| {
                crate::cantidad_rapida::max_compra(
                    self.user.oro as i64,
                    it.precio,
                    it.cantidad as i64,
                )
            }),
            (_, Some(i)) => self
                .inv
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            _ => None,
        };
        let enter_campo = if osc {
            self.cantidad_madera(m.cantidad, "com.cant", &mut v.cantidad, max, crate::cantidad_rapida::MAX_PILA)
        } else {
            let e = self.cantidad_mas_menos(a, "com.cant", &mut v.cantidad, rgb(200, 200, 200));
            self.tira_cantidad(r(a.x, a.y + a.h, a.w, 26.0), &mut v.cantidad, max);
            e
        };
        let n = v
            .cantidad
            .trim()
            .parse::<i32>()
            .unwrap_or(1)
            .clamp(1, 10000);
        // Precio: `CalculateSellPrice` (lo que cobra el NPC) y `CalculateBuyPrice` (lo que paga).
        let (it, precio) = match (v.sel_npc, v.sel_inv) {
            (Some(i), _) => {
                let it = self.v.npc_inv[i].clone();
                let p = crate::cantidad_rapida::costo(it.precio, n as i64);
                (Some(it), Some(p))
            }
            (_, Some(i)) => {
                let it = self.inv[i].clone();
                let p = (it.precio as f64 * n as f64).floor() as i64;
                (Some(it), Some(p))
            }
            _ => (None, None),
        };
        if osc {
            let p = it.as_ref().zip(precio).map(|(it, p)| (it.precio, p));
            self.detalle_madera(m.detalle, it.as_ref(), p, "Elegí algo para comprar o vender. Con doble clic va directo.");
        } else if let Some(it) = &it {
            self.detalle_clasico(a, it, precio, false);
        }
        // Enter: en el campo de la cantidad, o después de elegir con las flechas.
        let enter = enter_campo
            || (v.teclado && self.flechas_para(Vid::Comercio, "com.cant") && self.enter_lista());
        let comprar = if osc {
            self.cm_boton(m.botones[0], "Comprar", v.sel_npc.is_some_and(|i| !self.v.npc_inv[i].vacio()))
        } else {
            self.boton_imagen(r(a.x + 39.0, a.y + 457.0, 145.0, 30.0), "comprar")
        }
            || doble.0
            || (enter && v.sel_npc.is_some());
        // D-438: con un pasaje del pirata elegido, "Viajar ya" en el lugar de "Vender".
        let pasaje = self.pasaje_elegido(v.sel_npc);
        let b_vender = if osc { m.botones[1] } else { r(a.x + 282.0, a.y + 457.0, 145.0, 30.0) };
        let vender = match pasaje {
            Some(i) => {
                if osc && self.cm_boton(b_vender, "Viajar ya", true) || !osc && self.boton_viajar_clasico(b_vender) {
                    self.viajar_ya(i);
                }
                false
            }
            None => {
                let apretado = if osc {
                    self.cm_boton(b_vender, "Vender", v.sel_inv.is_some_and(|i| !self.inv[i].vacio()))
                } else {
                    self.boton_imagen(b_vender, "vender")
                };
                apretado || doble.1 || (enter && v.sel_inv.is_some())
            }
        };
        if comprar {
            if let Some(i) = v.sel_npc.filter(|&i| !self.v.npc_inv[i].vacio()) {
                if self.user.oro as i64 >= precio.unwrap_or(0) {
                    self.enviar(C::CommerceBuy {
                        slot: i as u8 + 1,
                        amount: n as i16,
                    });
                } else {
                    self.consola(
                        if self.battle.activo {
                            "No te alcanzan las monedas."
                        } else {
                            "No tenés suficiente oro."
                        },
                        rgb(2, 51, 223),
                        true,
                        true,
                        Canal::Chat,
                    );
                }
            }
        }
        if vender {
            if let Some(i) = v.sel_inv.filter(|&i| !self.inv[i].vacio()) {
                self.enviar(C::CommerceSell {
                    slot: i as u8 + 1,
                    amount: n as i16,
                });
            }
        }
        if osc {
            let t = format!("Tenés {} de {}.", crate::datos_juego::miles(self.user.oro as i64), self.battle.moneda().to_lowercase());
            self.texto_madera(&t, m.oro, 12.0, crate::oscuro::O_TEXTO, ui::Alin::Centro);
            self.fin_oscuro();
        } else {
            cerrar = self.boton_imagen(r(a.x + 432.0, a.y + 12.0, 23.0, 23.0), "salir");
        }
        if cerrar {
            self.enviar(C::CommerceEnd);
            self.ui.foco = None;
            return;
        }
        if self.v.comercio.is_none() {
            self.v.comercio = Some(v);
        }
    }

    /// Grilla de casillas de objetos como el inventario (C-198), todas a la vista dentro de
    /// `area`: el ícono, la cantidad arriba a la izquierda, "+" si está equipado y el marco del
    /// gráfico 2 en la elegida. Se puede arrastrar desde y soltar en cada casilla (`banco`: esas de
    /// la bóveda; si no, el inventario). Devuelve (clic con doble clic, casilla bajo el mouse, columnas).
    fn grilla_objetos(
        &mut self,
        area: R,
        banco: Option<std::ops::Range<usize>>,
        sel: Option<usize>,
    ) -> (Option<(usize, bool)>, Option<usize>, usize) {
        use crate::arrastre::{Destino, Origen};
        let (items, rango, banco) = match banco {
            Some(r) => (self.banco.clone(), r, true),
            None => (self.inv.clone(), 0..self.inv.len(), false),
        };
        let (celdas, cols) = crate::arrastre::celdas_grilla(area, rango.len(), self.lado_casilla());
        let (mut click, mut encima) = (None, None);
        for (i, c) in rango.zip(celdas) {
            if self.ui.oscuro {
                self.fondo_casillero(c);
            } else if self.ui.mejorado {
                self.ui.rect(c, LISTA_FONDO);
                self.ui.bisel(c, false);
            } else {
                self.ui.rect(c, BLACK);
                self.ui.borde(c, rgb(64, 64, 64));
            }
            let lado = c.w - 1.0;
            let it = &items[i];
            if !it.vacio() && it.grh > 0 {
                // D-446 (P-72): la bóveda también (antes siempre blanca: no venía el dato).
                let col = if it.puede_usar { WHITE } else { rgb(255, 0, 0) };
                self.grh_ui(it.grh as i32, c.x, c.y, lado, lado, col);
                self.ui.texto_contorno(
                    &it.cantidad.to_string(),
                    c.x + 1.0,
                    c.y,
                    9.0,
                    BLANCO,
                    false,
                );
                if it.equipado {
                    self.ui.texto_contorno(
                        "+",
                        c.x + c.w - 10.0,
                        c.y + 1.0,
                        11.0,
                        rgb(255, 0, 0),
                        true,
                    );
                }
            } else if !it.vacio() {
                let ini: String = it
                    .nombre
                    .split_whitespace()
                    .filter_map(|p| p.chars().next())
                    .take(3)
                    .collect();
                self.ui.texto_caja(
                    &ini,
                    c,
                    ui::Alin::Centro,
                    10.0,
                    LISTA_LETRA,
                    true,
                    ui::Trazo::Sombra,
                );
            }
            if sel == Some(i) {
                if self.ui.oscuro {
                    self.ui.borde(c, crate::oscuro::O_TITULO);
                    self.ui.borde(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), crate::oscuro::O_TITULO);
                } else if self.r.graficos.get(2).is_some() {
                    self.grh_ui(2, c.x, c.y, lado, lado, WHITE);
                } else {
                    self.ui.borde(c, WHITE);
                }
            }
            let d = if banco {
                Destino::Boveda(i)
            } else {
                Destino::Inventario(i)
            };
            self.destino_arrastre(c, d);
            self.marca_destino(c);
            if c.contiene(self.ui.mouse) {
                encima = Some(i);
                if self.ui.click && !self.ui.click_usado {
                    self.ui.click_usado = true;
                    click = Some((i, self.ui.doble_click && sel == Some(i)));
                    self.empezar_arrastre_objeto(if banco {
                        Origen::Boveda(i)
                    } else {
                        Origen::Inventario(i)
                    });
                    self.son.wav_nombre("click", 0);
                }
            }
        }
        (click, encima, cols)
    }

    /// `frmBancoObj` como dos inventarios grandes (C-198): la bóveda entera a la izquierda y el
    /// inventario a la derecha, en casillas como las del inventario. Se arrastra de uno al otro
    /// para depositar o retirar (de una pila pregunta cuántos; con Shift, todo) y dentro de cada
    /// uno para acomodar. Elegir y *Retirar* / *Depositar* con la cantidad (o doble clic, o las
    /// flechas y Enter) sigue andando. Abajo, los botones rápidos de cantidad y el oro.
    /// En la mejorada va con el panel oscuro (C-267), como [`App::v_comercio_clasico`].
    pub fn v_banco_clasico(&mut self) {
        let Some(mut v) = self.v.banco.take() else {
            return;
        };
        let osc = self.ui.mejorado;
        let a = if osc { crate::mercader::BOVEDA } else { VENTANA_BOVEDA };
        let tira_cant = r(a.x, a.y + a.h, a.w, 26.0);
        let tira = r(a.x, tira_cant.y + tira_cant.h, a.w, 34.0);
        let (mut cerrar, mut y0) = (false, a.y);
        if osc {
            (cerrar, y0) = self.ventana_oscura(a, "Bóveda");
        } else {
            self.zonas.push(a);
            self.zonas.push(tira);
            self.imagen_interfaz("boveda.jpg", r(a.x, a.y, 465.0, 509.0));
        }
        let m = crate::mercader::medidas(a, y0, crate::mercader::ALTO_GRILLA);
        let (mut g_banco, g_inv) = if osc {
            self.texto_madera("Tu inventario", m.titulos[1], 12.0, crate::oscuro::O_TITULO, ui::Alin::Centro);
            (m.grillas[0], m.grillas[1])
        } else {
            (r(a.x + 52.0, a.y + 172.0, 166.0, 264.0), r(a.x + 248.0, a.y + 172.0, 166.0, 264.0))
        };
        if v.sel_banco.is_some_and(|i| i >= self.banco.len()) {
            v.sel_banco = None;
        }
        if v.sel_inv.is_some_and(|i| i >= self.inv.len()) {
            v.sel_inv = None;
        }
        // C-248: las pestañas compradas en la tienda, si tiene. Arrastrar algo hasta una la abre.
        let pestanias = self.beneficios.pestanias();
        v.pestania = v.pestania.min(pestanias - 1);
        if pestanias > 1 {
            let w = g_banco.w / pestanias as f32;
            for i in 0..pestanias {
                let y = if osc { m.titulos[0].y - 1.0 } else { g_banco.y - 1.0 };
                let b = r(g_banco.x + i as f32 * w, y, w - 2.0, 18.0);
                let trae = self.arrastre.as_ref().is_some_and(|x| x.movido(self.ui.mouse)) && b.contiene(self.ui.mouse);
                let t = format!("Bóveda {}", i + 1);
                let toco = self.ui.pestana(b, &t, v.pestania == i);
                if (toco || trae) && v.pestania != i {
                    (v.pestania, v.sel_banco) = (i, None);
                }
            }
            if !osc {
                (g_banco.y, g_banco.h) = (g_banco.y + 20.0, g_banco.h - 20.0);
            }
        } else if osc {
            self.texto_madera("Lo guardado", m.titulos[0], 12.0, crate::oscuro::O_TITULO, ui::Alin::Centro);
        }
        let desde = v.pestania * MAX_BANCO;
        let hasta = (desde + MAX_BANCO).min(self.banco.len());
        let (click_b, encima_b, cols_b) = self.grilla_objetos(g_banco, Some(desde..hasta), v.sel_banco);
        let (click_i, encima_i, cols_i) = self.grilla_objetos(g_inv, None, v.sel_inv);
        let mut doble = (false, false);
        if let Some((i, d)) = click_b {
            v.sel_banco = Some(i);
            v.sel_inv = None;
            v.teclado = false;
            doble.0 = d;
        }
        if let Some((i, d)) = click_i {
            v.sel_inv = Some(i);
            v.sel_banco = None;
            v.teclado = false;
            doble.1 = d;
        }
        // Flechas: en la grilla de lo elegido (arriba/abajo de a una fila); sin elegido, la bóveda.
        if self.flechas_para(Vid::Banco, "ban.cant") {
            let (dx, dy) = self.flecha();
            if dx != 0 || dy != 0 {
                let (sel, desde, total, cols) = if v.sel_inv.is_some() {
                    (&mut v.sel_inv, 0, self.inv.len(), cols_i)
                } else {
                    (&mut v.sel_banco, desde, hasta - desde, cols_b)
                };
                let i = sel.map(|i| i.saturating_sub(desde));
                *sel = crate::navegar::mover_sel(i, dx + dy * cols as i32, total).map(|i| i + desde);
                v.teclado = true;
            }
        }
        // El inventario no siempre llena su panel: abajo, cómo se usa.
        let (celdas_inv, _) = crate::arrastre::celdas_grilla(g_inv, self.inv.len(), self.lado_casilla());
        let fondo_inv = celdas_inv.last().map(|c| c.y + c.h).unwrap_or(g_inv.y);
        if g_inv.y + g_inv.h - fondo_inv >= if osc { 36.0 } else { 40.0 } {
            let t = if osc {
                "Doble clic guarda o saca esa cantidad. También podés arrastrar: con Shift va toda la pila."
            } else {
                "Arrastrá entre la bóveda y el inventario para guardar o sacar (Shift: todo), o dentro de cada uno para acomodar."
            };
            // Sobre la madera de `boveda.jpg`: letra oscura como sus tallas.
            let (col, trazo) = if osc { (crate::oscuro::O_APAGADO, ui::Trazo::Sombra) } else { (TIRA_LETRA, ui::Trazo::Plano) };
            let caja = r(
                g_inv.x + 2.0,
                fondo_inv + 6.0,
                g_inv.w - 4.0,
                g_inv.y + g_inv.h - fondo_inv - 8.0,
            );
            for (k, l) in self.ui.envolver(t, caja.w, 10.0).iter().enumerate() {
                let y = caja.y + k as f32 * 12.0;
                if y + 12.0 > caja.y + caja.h {
                    break;
                }
                self.ui.texto_caja(
                    l,
                    r(caja.x, y, caja.w, 12.0),
                    ui::Alin::Centro,
                    10.0,
                    col,
                    !osc,
                    trazo,
                );
            }
        }
        use crate::info_objetos::Lugar;
        if let Some(i) = encima_b {
            let it = self.banco[i].clone();
            self.ayuda_item(&it, Lugar::Boveda);
        }
        if let Some(i) = encima_i {
            let it = self.inv[i].clone();
            self.ayuda_item(&it, Lugar::Inventario);
        }
        let max = match (v.sel_banco, v.sel_inv) {
            (Some(i), _) => self
                .banco
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            (_, Some(i)) => self
                .inv
                .get(i)
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64),
            _ => None,
        };
        let enter_campo = if osc {
            self.cantidad_madera(m.cantidad, "ban.cant", &mut v.cantidad, max, crate::cantidad_rapida::MAX_PILA)
        } else {
            let e = self.cantidad_mas_menos(a, "ban.cant", &mut v.cantidad, rgb(192, 192, 192));
            self.tira_cantidad(tira_cant, &mut v.cantidad, max);
            e
        };
        let n = v
            .cantidad
            .trim()
            .parse::<i32>()
            .unwrap_or(1)
            .clamp(1, 10000) as i16;
        let it = match (v.sel_banco, v.sel_inv) {
            (Some(i), _) => self.banco.get(i).cloned(),
            (_, Some(i)) => self.inv.get(i).cloned(),
            _ => None,
        };
        if osc {
            self.detalle_madera(m.detalle, it.as_ref(), None, "Elegí algo para guardar o sacar. Con doble clic va directo.");
        } else if let Some(it) = &it {
            self.detalle_clasico(a, it, None, true);
        }
        let enter = enter_campo
            || (v.teclado && self.flechas_para(Vid::Banco, "ban.cant") && self.enter_lista());
        let retirar = if osc {
            self.cm_boton(m.botones[0], "Retirar", v.sel_banco.is_some_and(|i| !self.banco[i].vacio()))
        } else {
            self.boton_imagen(r(a.x + 39.0, a.y + 457.0, 145.0, 30.0), "retirar")
        }
            || doble.0
            || (enter && v.sel_banco.is_some());
        let depositar = if osc {
            self.cm_boton(m.botones[1], "Depositar", v.sel_inv.is_some_and(|i| !self.inv[i].vacio()))
        } else {
            self.boton_imagen(r(a.x + 282.0, a.y + 457.0, 145.0, 30.0), "depositar")
        }
            || doble.1
            || (enter && v.sel_inv.is_some());
        if retirar {
            if let Some(i) = v.sel_banco.filter(|&i| !self.banco[i].vacio()) {
                self.enviar(C::BankExtractItem {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        if depositar {
            if let Some(i) = v.sel_inv.filter(|&i| !self.inv[i].vacio()) {
                self.enviar(C::BankDeposit {
                    slot: i as u8 + 1,
                    amount: n,
                });
            }
        }
        // Oro: en la mejorada, un renglón y los botones; en la exacta, una tira gris de Windows.
        let moneda = self.battle.moneda();
        let (campo_oro, b_dep, b_ret) = if osc {
            let o = m.oro;
            self.ui.rect(r(o.x, o.y - 3.0, o.w, 1.0), crate::oscuro::O_DORADO_OSC);
            let mut t = format!("{moneda}: {} encima", crate::datos_juego::miles(self.user.oro as i64));
            // D-210: con lo depositado.
            if let Some(b) = self.v.oro_banco {
                t += &format!(", {} en el banco", crate::datos_juego::miles(b as i64));
            }
            self.texto_madera(&t, r(o.x, o.y + 4.0, o.w, 16.0), 12.0, crate::oscuro::O_TEXTO, ui::Alin::Izq);
            let (y, w) = (o.y + 26.0, 146.0);
            (r(o.x, y, o.w - 2.0 * w - 12.0, 24.0), r(o.x + o.w - 2.0 * w - 6.0, y, w, 24.0), r(o.x + o.w - w, y, w, 24.0))
        } else {
            self.ui.rect(tira, rgb(212, 208, 200));
            self.ui.borde(tira, rgb(128, 128, 128));
            let oro = format!("{moneda}: {}", self.user.oro);
            match self.v.oro_banco {
                Some(b) => {
                    self.ui.texto(&oro, tira.x + 8.0, tira.y + 4.0, 11.0, BLACK);
                    self.ui.texto(&format!("Banco: {b}"), tira.x + 8.0, tira.y + 18.0, 11.0, BLACK);
                }
                None => self.ui.texto(&oro, tira.x + 8.0, tira.y + 10.0, 11.0, BLACK),
            }
            self.ui.campo_colores = Some((WHITE, BLACK));
            (
                r(tira.x + 150.0, tira.y + 8.0, 90.0, 18.0),
                r(tira.x + 246.0, tira.y + 6.0, 100.0, 22.0),
                r(tira.x + 352.0, tira.y + 6.0, 100.0, 22.0),
            )
        };
        self.ui.campo("ban.oro", campo_oro, &mut v.oro, OpcCampo { clave: false, max: 9, solo_numeros: true });
        let oro = v.oro.trim().parse::<i32>().unwrap_or(0);
        let (dep, ret) = if self.battle.activo { ("Depositar", "Retirar") } else { ("Depositar oro", "Retirar oro") };
        let (dep, ret) = if osc {
            (self.cm_boton(b_dep, dep, oro > 0), self.cm_boton(b_ret, ret, oro > 0))
        } else {
            (self.boton_windows(b_dep, dep), self.boton_windows(b_ret, ret))
        };
        if dep && oro > 0 {
            self.enviar(C::BankDepositGold { amount: oro });
            v.oro.clear();
        }
        if ret && oro > 0 {
            self.enviar(C::BankExtractGold { amount: oro });
            v.oro.clear();
        }
        if osc {
            self.fin_oscuro();
        } else {
            cerrar = self.boton_imagen(r(a.x + 432.0, a.y + 12.0, 23.0, 23.0), "salir");
        }
        if cerrar {
            self.enviar(C::BankEnd);
            self.ui.foco = None;
            return;
        }
        if self.v.banco.is_none() {
            self.v.banco = Some(v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// El auto-usar nunca manda dos usos más rápido que el intervalo del servidor (125 ms) y,
    /// sin respuesta, espera más: en 3 s de conexión trabada manda a lo sumo 6, lejos de los 20
    /// usos adelantados que hacen que el servidor expulse.
    #[test]
    fn ritmo_del_auto_usar() {
        const { assert!(AUTO_USAR_INTERVALO > 0.125) };
        // Las pociones siguen el ritmo del servidor (250 ms, D-457), no el del auto-usar.
        let iv = crate::app::Intervalos::default();
        assert!(iv.t_pocion() > AUTO_USAR_INTERVALO && (iv.t_pocion() - 0.25).abs() < 1e-9);
        assert!(auto_usar_listo(None, 3, 0.0));
        assert!(!auto_usar_listo(Some((3, 1.0, true)), 3, 1.0 + 0.125));
        assert!(auto_usar_listo(
            Some((3, 1.0, true)),
            3,
            1.0 + AUTO_USAR_INTERVALO + 1e-9
        ));
        assert!(!auto_usar_listo(
            Some((3, 1.0, false)),
            3,
            1.0 + AUTO_USAR_INTERVALO
        ));
        assert!(auto_usar_listo(
            Some((3, 1.0, false)),
            3,
            1.0 + AUTO_USAR_SIN_RESPUESTA + 1e-9
        ));
        assert!(auto_usar_listo(Some((3, 1.0, false)), 4, 1.0));
        // Conexión trabada 3 s (nunca hay respuesta): cuántos se mandan.
        let (mut previo, mut t, mut n) = (None, 0.0, 0);
        while t < 3.0 {
            if auto_usar_listo(previo, 3, t) {
                previo = Some((3, t, false));
                n += 1;
            }
            t += 1.0 / 60.0;
        }
        assert!(n <= 6, "{n}");
    }
}
