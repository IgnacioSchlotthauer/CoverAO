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
/// `Minimap`.
pub const MINIMAPA: R = r(678.0, 489.0, 100.0, 100.0);
/// `InvEqu`: el panel con las tres pestañas. En el `.exe` de los jugadores está en (572, 80), no
/// en (573, 83) como en el fuente (medido en capturas del viejo); lo de adentro sube 3 píxeles.
const PANEL: R = r(572.0, 80.0, 216.0, 285.0);
/// Izquierda de cada `picMacro` (y = 562, 32×32).
/// Auto-usar: tiempo mínimo entre dos `UseItem` (el servidor exige 125 ms).
pub const AUTO_USAR_INTERVALO: f64 = 0.15;
/// Auto-usar: espera si el servidor todavía no contestó el uso anterior.
pub const AUTO_USAR_SIN_RESPUESTA: f64 = 0.6;
/// ¿Toca mandar otro `UseItem` del auto-usar? `previo` = (casilla, hora del último, si el
/// servidor ya contestó).
pub fn auto_usar_listo(previo: Option<(u8, f64, bool)>, slot: u8, t: f64) -> bool {
    match previo {
        Some((s, ultimo, respondio)) if s == slot => t - ultimo >= if respondio { AUTO_USAR_INTERVALO } else { AUTO_USAR_SIN_RESPUESTA },
        _ => true,
    }
}

const MACROS_X: [f32; MAX_MACROS] = [15.0, 55.0, 94.0, 133.0, 172.0, 212.0, 251.0, 290.0, 330.0, 369.0, 406.0];

const BLANCO: Color = WHITE;
/// Intervalo del macro de trabajo (`INT_MACRO_TRABAJO`).
const INT_MACRO_TRABAJO: f64 = 0.9;
/// `UseItemWithDblClick`.
const INT_USAR_DOBLE: f64 = 0.125;
/// ObjType de los mapas (`otMapas`).
const OT_MAPAS: u8 = 36;

/// Skills de trabajo que el macro repite con click (`Pesca`, `Mineria`, `Talar`, `Herreria`,
/// `FundirMetal`).
const SKILLS_MACRO: [u8; 5] = [18, 19, 20, 22, 88];

fn rgb(r: u8, g: u8, b: u8) -> Color {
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

    fn imagen_incrustada(&mut self, nombre: &str, a: R) {
        if let Some(t) = self.r.incrustada(nombre) {
            self.ui.imagen(&t, a, WHITE);
        }
    }

    /// Dibuja la pantalla del juego con la interfaz del cliente viejo.
    pub fn dibujar_clasica(&mut self, ms: f32) {
        clear_background(BLACK);
        if let Some(t) = self.r.interfaz("Main.jpg") {
            self.ui.imagen(&t, r(0.0, 0.0, ui::ANCHO, ui::ALTO), WHITE);
        } else {
            self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), ui::C_FONDO2);
        }
        self.dibujar_mundo(ms);
        let vista = self.vista();
        if self.mostrar_fps {
            self.ui.texto_contorno(&format!("FPS:{:.0}", self.fps_suave), vista.x + 10.0, vista.y + 10.0, 11.0, BLANCO, true);
        }
        // El ping (no estaba en el viejo): chiquito, arriba a la derecha de la vista.
        if let Some(p) = self.ping_ms {
            let col = if p < 120 { rgb(120, 230, 120) } else if p < 300 { rgb(240, 210, 90) } else { rgb(255, 110, 110) };
            let t = format!("{p} ms");
            let w = self.ui.ancho_texto(&t, 10.0);
            self.ui.texto_contorno(&t, vista.x + PX_W - w - 6.0, vista.y + 4.0, 10.0, col, false);
        }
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
        let filtro = self.consola_filtro.unwrap_or(Canal::Chat);
        self.dibujar_consola(CONSOLA, 11.0, 12.5, Some(filtro));
        if self.escribiendo {
            self.dibujar_chat(CHAT);
        } else {
            // `lblTxtDefault`, `lblTxtCombat`, `lblTxtGlobal`: la elegida en negrita.
            let tabs = [(16.0, "Chat", Canal::Chat), (48.0, "Combate", Canal::Combate), (104.0, "Global", Canal::Global)];
            for (x, t, c) in tabs {
                let sel = filtro == c;
                let w = self.ui.ancho_texto_ex(t, 11.0, sel);
                self.ui.texto_ex(t, x, 121.0, 11.0, BLANCO, sel);
                if self.boton_fondo(r(x, 119.0, w + 2.0, 14.0)) {
                    self.consola_filtro = Some(c);
                    self.consola_scroll = 0;
                }
            }
            if self.ui.click && CHAT.contiene(self.ui.mouse) && !self.ui.click_usado && self.ui.mouse.x < 500.0 {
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
            let a = r(508.0, 134.0, 49.0, 66.0);
            self.zonas.push(a);
            self.ui.rect(a, BLACK);
            self.ui.borde(a, rgb(110, 110, 110));
            let items = [("Global", ";"), ("Gritar", "-"), ("Mp", "\\nick "), ("Msj gm", "/denunciar ")];
            for (i, (t, pre)) in items.iter().enumerate() {
                let f = r(a.x + 1.0, a.y + 1.0 + i as f32 * 16.0, a.w - 2.0, 16.0);
                if f.contiene(self.ui.mouse) {
                    self.ui.rect(f, rgb(0, 0, 128));
                }
                self.ui.texto(t, f.x + 3.0, f.y + 2.0, 11.0, BLANCO);
                if self.boton_fondo(f) {
                    self.v.menu_chat = false;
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
        let nombre = self.user.nombre.clone();
        let w = self.ui.ancho_texto_ex(&nombre, 18.0, true);
        self.ui.texto_ex(&nombre, 576.0 + (175.0 - w) / 2.0, 18.0, 18.0, BLANCO, true);
        // `ExpShp` (blanco) y `lblExp` (negro) encima.
        let (exp, elu) = (self.user.exp, self.user.elu);
        let barra = r(589.0, 60.0, 120.0, 9.0);
        if elu > 0 {
            let f = (exp as f32 / elu as f32).clamp(0.0, 1.0);
            self.ui.rect(r(barra.x, barra.y, barra.w * f, barra.h), BLANCO);
        }
        let t = if elu == 0 {
            "¡Nivel máximo!".to_string()
        } else if r(589.0, 56.0, 120.0, 14.0).contiene(self.ui.mouse) {
            format!("{exp}/{elu}")
        } else {
            format!("{}%", (exp as f64 * 10000.0 / elu as f64).round() / 100.0)
        };
        let tw = self.ui.ancho_texto_ex(&t, 9.0, true);
        self.ui.texto_ex(&t, barra.x + (barra.w - tw) / 2.0, 59.0, 9.0, BLACK, true);
        let n = self.user.nivel.to_string();
        let nw = self.ui.ancho_texto_ex(&n, 11.0, true);
        self.ui.texto_ex(&n, 733.0 + (25.0 - nw) / 2.0, 57.0, 11.0, BLANCO, true);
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
            _ => "Menu.jpg",
        };
        if let Some(t) = self.r.interfaz(img) {
            self.ui.imagen(&t, PANEL, WHITE);
        }
        // `cmdInv`, `cmdCon`, `cmdMen`.
        for (i, a) in [r(571.0, 79.0, 74.0, 34.0), r(645.0, 79.0, 74.0, 34.0), r(718.0, 79.0, 70.0, 34.0)].into_iter().enumerate() {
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
        for i in 0..MAX_INVENTARIO {
            let c = r(a.x + (i % 5) as f32 * 32.0, a.y + (i / 5) as f32 * 32.0, 32.0, 32.0);
            let it = self.inv[i].clone();
            if !it.vacio() && it.grh > 0 {
                let col = if it.puede_usar { WHITE } else { rgb(255, 0, 0) };
                self.grh_ui(it.grh as i32, c.x - 1.0, c.y - 1.0, 32.0, 32.0, col);
                self.ui.texto_contorno(&it.cantidad.to_string(), c.x, c.y - 1.0, 9.0, BLANCO, false);
                if it.equipado {
                    self.ui.texto_contorno("+", c.x + 22.0, c.y, 11.0, rgb(255, 0, 0), true);
                }
            }
            if c.contiene(self.ui.mouse) {
                sobre = Some(i);
                if !self.ui.click_usado {
                    if self.ui.click {
                        self.ui.click_usado = true;
                        if self.ui.doble_click && self.inv_sel == Some(i) {
                            doble = true;
                        }
                        self.inv_sel = Some(i);
                        self.son.wav_nombre("click", 0);
                    } else if self.ui.click_der {
                        self.ui.click_usado = true;
                        self.inv_sel = Some(i);
                        equipar = true;
                    }
                }
            }
        }
        // Casilla elegida: el marco del gráfico 2 (`DrawInventory`).
        if let Some(s) = self.inv_sel {
            let c = r(a.x + (s % 5) as f32 * 32.0 - 1.0, a.y + (s / 5) as f32 * 32.0 - 1.0, 32.0, 32.0);
            if self.r.graficos.get(2).is_some() {
                self.grh_ui(2, c.x, c.y, 32.0, 32.0, WHITE);
            } else {
                self.ui.borde(c, rgb(255, 255, 255));
            }
        }
        // `lblInvInfo`: el nombre del ítem bajo el mouse.
        if let Some(i) = sobre {
            let n = if self.inv[i].vacio() { "Nada".to_string() } else { self.inv[i].nombre.clone() };
            let lineas = self.ui.envolver(&n, 158.0, 11.0);
            for (k, l) in lineas.iter().enumerate().take(3) {
                self.ui.texto_centrado(l, 600.0 + 80.0, 313.0 + k as f32 * 13.0, 11.0, BLANCO);
            }
            let it = &self.inv[i];
            if !it.vacio() {
                let mut ayuda = format!("{} ({})", it.nombre, it.cantidad);
                if it.max_hit > 0 {
                    ayuda += &format!("  Golpe {}/{}", it.min_hit, it.max_hit);
                }
                if it.def > 0 {
                    ayuda += &format!("  Defensa {}", it.def);
                }
                self.ui.ayuda = Some(ayuda);
            }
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
        if self.v.herrero.is_some() || self.v.carpintero.is_some() {
            return;
        }
        let t = get_time();
        if t < self.iv.usar {
            return;
        }
        let Some(s) = self.inv_sel else { return };
        let Some(it) = self.inv.get(s).cloned() else { return };
        if it.vacio() {
            return;
        }
        if it.tipo == OT_MAPAS {
            self.v.mapa_local = true;
        }
        self.desactivar_macro_trabajo();
        if !self.user.muerto() {
            self.enviar(C::EquipItem { item_slot: s as u8 + 1 });
        }
        self.iv.usar = t + INT_USAR_DOBLE;
        self.enviar(C::UseItem { slot: s as u8 + 1 });
    }

    fn clasica_hechizos(&mut self) {
        let a = HECHIZOS;
        self.ui.rect(a, BLACK);
        let alto = 13.0;
        let visibles = (a.h / alto) as usize;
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
            let t = if n == 0 { "(None)".to_string() } else { nombre };
            if self.hech_sel == Some(i) {
                self.ui.rect(f, rgb(0, 0, 128));
            }
            self.ui.texto(&t, f.x + 2.0, f.y, 11.0, BLANCO);
            if f.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                let doble = self.ui.doble_click && self.hech_sel == Some(i);
                self.hech_sel = Some(i);
                if doble {
                    self.lanzar_hechizo();
                }
            }
        }
        self.ui.recortar(None);
        // `CmdLanzar`, `cmdInfo`, `cmdMoverHechi` (1 sube, 0 baja).
        if self.boton_fondo(r(583.0, 321.0, 126.0, 32.0)) {
            self.lanzar_hechizo();
        }
        if self.boton_fondo(r(707.0, 321.0, 67.0, 32.0)) {
            if let Some(s) = self.hech_sel {
                self.enviar(C::SpellInfo { spell_slot: s as u8 + 1 });
            }
        }
        if self.boton_fondo(r(765.0, 193.0, 17.0, 26.0)) {
            if let Some(s) = self.hech_sel.filter(|&s| s > 0) {
                self.enviar(C::MoveSpell { unused: true, unused2: s as u8 + 1 });
                self.hechizos.swap(s, s - 1);
                self.hech_sel = Some(s - 1);
            }
        }
        if self.boton_fondo(r(765.0, 225.0, 17.0, 26.0)) {
            if let Some(s) = self.hech_sel.filter(|&s| s + 1 < MAX_HECHIZOS) {
                self.enviar(C::MoveSpell { unused: false, unused2: s as u8 + 1 });
                self.hechizos.swap(s, s + 1);
                self.hech_sel = Some(s + 1);
            }
        }
    }

    fn clasica_menu(&mut self) {
        // Los botones están dibujados en `Menu.jpg`: Grupo, Estadísticas, Clanes, Quests,
        // Torneos, Opciones.
        let filas = [130.0, 172.0, 213.0, 252.0, 290.0, 329.0];
        for (i, y) in filas.into_iter().enumerate() {
            if self.boton_fondo(r(618.0, y, 125.0, 25.0)) {
                match i {
                    0 => self.v.party = !self.v.party,
                    1 => {
                        self.enviar(C::RequestEstadisticas);
                        self.v.estadisticas = true;
                    }
                    2 => self.enviar(C::RequestGuildLeaderInfo),
                    5 => self.abrir_opciones(),
                    _ => self.consola_fuente("No disponible en este servidor.", 3, Canal::Chat),
                }
            }
        }
    }

    // ------------------------------------------------------------------ Barras

    fn clasica_barras(&mut self) {
        let u = self.user.clone();
        let barras = [
            (583.0, 392.0, u.min_hp as f32, u.max_hp as f32, rgb(192, 0, 0)),
            (583.0, 419.0, u.min_man as f32, u.max_man as f32, rgb(0, 192, 192)),
            (583.0, 446.0, u.min_sta as f32, u.max_sta as f32, rgb(192, 192, 0)),
            (688.0, 419.0, u.min_ham as f32, u.max_ham as f32, rgb(0, 192, 0)),
            (688.0, 446.0, u.min_agu as f32, u.max_agu as f32, rgb(0, 0, 192)),
        ];
        for (x, y, v, m, c) in barras {
            let w = 91.0;
            if m > 0.0 {
                self.ui.rect(r(x, y, w * (v / m).clamp(0.0, 1.0), 9.0), c);
            }
            let t = format!("{}/{}", v as i32, m as i32);
            let tw = self.ui.ancho_texto_ex(&t, 9.0, true);
            self.ui.texto_contorno(&t, x + (w - tw) / 2.0, y - 1.0, 9.0, BLANCO, true);
        }
        // Oro (`GldLbl`) y `cmdDropGold`.
        let oro = u.oro.to_string();
        let ow = self.ui.ancho_texto_ex(&oro, 9.0, true);
        self.ui.texto_ex(&oro, 708.0 + (74.0 - ow) / 2.0, 384.0, 9.0, BLANCO, true);
        let bolsa = r(684.0, 378.0, 20.0, 20.0);
        self.ui.ayuda_si(bolsa, "Tirar oro");
        if self.boton_fondo(bolsa) && u.oro > 0 {
            self.v.cantidad = Some((Cantidad::TirarOro, String::new()));
            self.ui.foco = Some(ui::id("cantidad"));
        }
    }

    // ------------------------------------------------------------------ Posición, modos, atributos, minimapa

    fn clasica_abajo_derecha(&mut self) {
        let t = format!("Posición: {}, {}, {}", self.mundo.mapa, self.mundo.user_x, self.mundo.user_y);
        let w = self.ui.ancho_texto_ex(&t, 12.0, true);
        // En el `.exe` que usan los jugadores el texto queda centrado en x = 667 (no en el centro
        // del `Label2` del fuente, 679,5): medido en capturas del viejo.
        self.ui.texto_ex(&t, 667.0 - w / 2.0, 469.0, 12.0, BLANCO, true);
        let pos = r(576.0, 468.0, 207.0, 17.0);
        if !self.mundo.nombre_mapa.is_empty() {
            let n = self.mundo.nombre_mapa.clone();
            self.ui.ayuda_si(pos, &n);
        }
        // Modos: combate, seguro (y rol, que el viejo dejaba oculto).
        let combate = if self.user.combate { "modocombate" } else { "nomodocombate" };
        self.imagen_incrustada(combate, r(588.0, 508.0, 20.0, 17.0));
        let seguro = if self.user.seguro { "modoseguro" } else { "nomodoseguro" };
        self.imagen_incrustada(seguro, r(616.0, 508.0, 20.0, 17.0));
        let ac = r(588.0, 508.0, 20.0, 17.0);
        self.ui.ayuda_si(ac, "Modo combate (C)");
        if self.boton_fondo(ac) {
            self.user.combate = !self.user.combate;
            self.enviar(C::CombatModeToggle);
        }
        let asg = r(616.0, 508.0, 20.0, 17.0);
        self.ui.ayuda_si(asg, "Seguro (* del teclado numérico)");
        if self.boton_fondo(asg) {
            self.enviar(C::SafeToggle);
        }
        // Fuerza y agilidad.
        let fc = |v: u8| if v >= 35 { rgb(192, 64, 0) } else { BLANCO };
        let (fu, ag) = (self.user.fuerza, self.user.agilidad);
        self.ui.texto_ex(&fu.to_string(), 624.5, 557.0, 11.0, fc(fu), true);
        self.ui.texto_ex(&ag.to_string(), 624.5, 569.5, 11.0, fc(ag), true);
        // Minimapa.
        self.dibujar_minimapa_en(MINIMAPA, false);
    }

    // ------------------------------------------------------------------ Macros

    fn clasica_macros(&mut self) {
        for (i, x) in MACROS_X.iter().enumerate() {
            let a = r(*x, 562.0, 32.0, 32.0);
            let m = self.cfg.macros.get(i).cloned().unwrap_or_default();
            let (grh, ayuda) = match m.accion {
                1 => (17506, format!("Enviar comando: {}", m.comando)),
                2 => {
                    let n = self.hechizos.get((m.hechizo as usize).wrapping_sub(1)).map(|h| h.1.clone()).unwrap_or_default();
                    (609, format!("Lanzar hechizo elegido: {n}"))
                }
                3..=5 => {
                    let it = self.inv.get((m.casilla as usize).wrapping_sub(1)).cloned().unwrap_or_default();
                    let que = match m.accion {
                        3 => "Equipar objeto".to_string(),
                        4 => "Usar objeto".to_string(),
                        _ => format!("Auto-usar objeto (mantené {} o el botón del mouse)", self.nombre_tecla_macro(i)),
                    };
                    (it.grh as i32, format!("{que}: {}", it.nombre))
                }
                _ => (0, format!("{}: sin asignar (click para asignar)", self.nombre_tecla_macro(i))),
            };
            if grh > 0 {
                self.grh_ui(grh, a.x, a.y, 32.0, 32.0, WHITE);
            }
            self.ui.ayuda_si(a, &ayuda);
            if a.contiene(self.ui.mouse) && !self.ui.click_usado && (self.ui.click || self.ui.click_der) {
                let der = self.ui.click_der;
                self.ui.click_usado = true;
                if m.accion == 0 || der {
                    self.abrir_macro(i);
                } else {
                    self.ejecutar_macro(i);
                }
            }
        }
    }

    fn abrir_macro(&mut self, i: usize) {
        let m = self.cfg.macros.get(i).cloned().unwrap_or_default();
        self.v.macro_editar = Some(VMacro { indice: i, accion: if m.accion == 0 { 1 } else { m.accion }, comando: m.comando });
    }

    /// `frmBindKey.Bind_Accion`.
    pub fn ejecutar_macro(&mut self, i: usize) {
        let Some(m) = self.cfg.macros.get(i).cloned() else { return };
        match m.accion {
            1 => {
                let c = m.comando.trim().to_string();
                if !c.is_empty() {
                    self.comando(&format!("/{c}"));
                }
            }
            2 => {
                let s = (m.hechizo as usize).wrapping_sub(1);
                if self.hechizos.get(s).map(|h| h.0 != 0).unwrap_or(false) && !self.user.muerto() {
                    let antes = self.hech_sel;
                    self.hech_sel = Some(s);
                    self.lanzar_hechizo();
                    self.hech_sel = antes.or(Some(s));
                }
            }
            3 => {
                if !self.user.muerto() && m.casilla > 0 {
                    self.enviar(C::EquipItem { item_slot: m.casilla });
                }
            }
            4 => {
                let t = get_time();
                if m.casilla > 0 && t >= self.iv.usar {
                    self.iv.usar = t + 0.45;
                    self.enviar(C::UseItem { slot: m.casilla });
                }
            }
            // 5 (auto-usar) lo atiende `atender_auto_usar` mientras la tecla esté apretada.
            _ => {}
        }
    }

    /// Auto-usar (macros F10 y F11 con acción 5): mientras se mantiene la tecla (o el botón del
    /// mouse sobre el cuadro) usa el ítem de la casilla elegida.
    ///
    /// El cliente viejo no lo tiene (los F se atienden en `Form_KeyUp`, una vez por apretada).
    /// El ritmo lo pone el servidor: `IntervaloUserPuedeUsar` (125 ms en `Server.ini`) y, al
    /// 20.º `UseItem` seguido que llega antes de tiempo, expulsa (`intervalo_permite_usar`). Por
    /// eso se manda uno cada [`AUTO_USAR_INTERVALO`] (125 ms + margen para el jitter) sólo si el
    /// anterior ya tuvo respuesta (`ChangeInventorySlot` de esa casilla); si no la tuvo se espera
    /// [`AUTO_USAR_SIN_RESPUESTA`]. Así, aunque la conexión se trabe y los paquetes lleguen todos
    /// juntos, nunca se acumulan cerca de 20 usos adelantados.
    pub fn atender_auto_usar(&mut self) {
        let mut activo = None;
        if self.pantalla == Pantalla::Juego && !self.escribiendo && self.ui.foco.is_none() && !self.v.alguna_modal() {
            for i in [9usize, 10] {
                let auto = self.cfg.macros.get(i).map(|m| m.accion == 5).unwrap_or(false);
                let sobre = r(MACROS_X[i], 562.0, 32.0, 32.0).contiene(self.ui.mouse) && is_mouse_button_down(MouseButton::Left);
                let tecla = self.tecla_de_macro(i).is_some_and(|k| match k {
                    KeyCode::LeftControl => is_key_down(k) || is_key_down(KeyCode::RightControl),
                    KeyCode::LeftShift => is_key_down(k) || is_key_down(KeyCode::RightShift),
                    _ => is_key_down(k),
                });
                if auto && (tecla || sobre) {
                    activo = Some(i);
                }
            }
        }
        let Some(i) = activo else {
            self.auto_uso = None;
            return;
        };
        let slot = self.cfg.macros[i].casilla;
        let hay = self.inv.get((slot as usize).wrapping_sub(1)).map(|it| !it.vacio() && it.cantidad > 0).unwrap_or(false);
        if slot == 0 || !hay || self.user.muerto() {
            self.auto_uso = None;
            return;
        }
        let t = get_time();
        if auto_usar_listo(self.auto_uso, slot, t) {
            self.auto_uso = Some((slot, t, false));
            self.enviar(C::UseItem { slot });
        }
    }

    /// Ventana para asignar un macro (`frmBindKey`), con el aspecto de un diálogo de Windows.
    pub fn v_macro(&mut self) {
        let Some(mut v) = self.v.macro_editar.take() else { return };
        let auto = v.indice >= 9;
        let a = r(291.0, 160.0, 218.0, if auto { 280.0 } else { 262.0 });
        self.zonas.push(a);
        let gris = rgb(212, 208, 200);
        self.ui.rect(r(a.x - 1.0, a.y - 19.0, a.w + 2.0, a.h + 20.0), rgb(10, 36, 106));
        self.ui.texto_ex("Asignar acción", a.x + 4.0, a.y - 16.0, 11.0, BLANCO, true);
        self.ui.rect(a, gris);
        self.ui.texto_ex(&format!("Tecla: {}", self.nombre_tecla_macro(v.indice)), a.x + 16.0, a.y + 4.0, 16.0, BLACK, true);
        let aviso = "Advertencia: el uso incorrecto de este sistema puede terminar en severas penas, entre ellas la prohibición de ingreso al juego. Recomendamos leer el reglamento antes de utilizarlos.";
        for (k, l) in self.ui.envolver(aviso, 200.0, 10.0).iter().enumerate().take(6) {
            self.ui.texto(l, a.x + 8.0, a.y + 40.0 + k as f32 * 11.0, 10.0, BLACK);
        }
        let mut opciones = vec![(1u8, "Enviar Comando", 120.0), (2, "Lanzar hechizo elegido", 162.0), (4, "Usar ítem elegido", 180.0), (3, "Equipar ítem elegido", 198.0)];
        if auto {
            opciones.push((5, "Auto-usar ítem (mantener)", 216.0));
        }
        for (acc, t, y) in opciones {
            let f = r(a.x + 8.0, a.y + y, 200.0, 14.0);
            self.ui.rect(r(f.x, f.y + 1.0, 11.0, 11.0), BLANCO);
            self.ui.borde(r(f.x, f.y + 1.0, 11.0, 11.0), rgb(90, 90, 90));
            if v.accion == acc {
                self.ui.rect(r(f.x + 3.0, f.y + 4.0, 5.0, 5.0), BLACK);
            }
            self.ui.texto(t, f.x + 16.0, f.y, 11.0, BLACK);
            if f.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                v.accion = acc;
            }
        }
        self.ui.texto("/", a.x + 18.0, a.y + 139.0, 11.0, BLACK);
        if v.accion == 1 {
            self.ui.campo("macro.cmd", r(a.x + 26.0, a.y + 138.0, 177.0, 19.0), &mut v.comando, OpcCampo { clave: false, max: 120, solo_numeros: false });
        } else {
            self.ui.rect(r(a.x + 26.0, a.y + 138.0, 177.0, 19.0), rgb(180, 180, 180));
        }
        let yb = a.y + a.h - 32.0;
        let cancelar = self.boton_windows(r(a.x + 8.0, yb, 97.0, 25.0), "Cancelar") || self.ui.escape;
        let aceptar = self.boton_windows(r(a.x + 113.0, yb, 97.0, 25.0), "Aceptar") || (self.ui.enter && v.accion != 1);
        if cancelar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if aceptar || (self.ui.enter && v.accion == 1) {
            self.ui.enter = false;
            let mut m = Macro { accion: v.accion, ..Default::default() };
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
                _ => m.casilla = self.inv_sel.map(|s| s as u8 + 1).unwrap_or(0),
            }
            if (m.accion == 2 && m.hechizo == 0) || (m.accion >= 3 && m.casilla == 0) {
                let que = if m.accion == 2 { "un hechizo de la lista" } else { "un ítem del inventario" };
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

    /// Botón gris de Windows (`CommandButton`).
    pub fn boton_windows(&mut self, a: R, t: &str) -> bool {
        let sobre = a.contiene(self.ui.mouse);
        let abajo = sobre && self.ui.boton_abajo;
        self.ui.rect(a, rgb(212, 208, 200));
        let (c1, c2) = if abajo { (rgb(64, 64, 64), BLANCO) } else { (BLANCO, rgb(64, 64, 64)) };
        self.ui.rect(r(a.x, a.y, a.w, 1.0), c1);
        self.ui.rect(r(a.x, a.y, 1.0, a.h), c1);
        self.ui.rect(r(a.x, a.y + a.h - 1.0, a.w, 1.0), c2);
        self.ui.rect(r(a.x + a.w - 1.0, a.y, 1.0, a.h), c2);
        self.ui.texto_centrado(t, a.x + a.w / 2.0, a.y + (a.h - 11.0) / 2.0, 11.0, BLACK);
        self.boton_fondo(a)
    }

    // ------------------------------------------------------------------ Macro de trabajo

    pub fn activar_macro_trabajo(&mut self) {
        self.macro_trabajo = Some(get_time() + INT_MACRO_TRABAJO);
        self.consola("Macro Trabajo ACTIVADO", rgb(0, 200, 200), true, false, Canal::Chat);
    }

    pub fn desactivar_macro_trabajo(&mut self) {
        if self.macro_trabajo.take().is_some() {
            self.usando_skill = 0;
            self.consola("Macro Trabajo DESACTIVADO", rgb(0, 200, 200), true, false, Canal::Chat);
        }
    }

    /// `macrotrabajo_Timer`.
    pub fn atender_macro_trabajo(&mut self) {
        let Some(t) = self.macro_trabajo else { return };
        if get_time() < t {
            return;
        }
        self.macro_trabajo = Some(get_time() + INT_MACRO_TRABAJO);
        if self.inv_sel.is_none() || self.user.muerto() {
            self.desactivar_macro_trabajo();
            return;
        }
        if SKILLS_MACRO.contains(&self.usando_skill) && !(self.usando_skill == 22 && self.v.herrero.is_some()) {
            let (x, y) = self.ultimo_click_mundo;
            let skill = self.usando_skill;
            self.enviar(C::WorkLeftClick { x, y, skill });
            self.usando_skill = 0;
        }
        if self.v.carpintero.is_none() {
            if let Some(s) = self.inv_sel {
                self.enviar(C::UseItem { slot: s as u8 + 1 });
            }
        }
    }

    // ------------------------------------------------------------------ Clima

    /// `imgClima`: la imagen de la hora (`Interfaces/00.jpg` ... `23.jpg`, `setup_ambient`).
    fn clasica_clima(&mut self) {
        let hora = chrono::Timelike::hour(&chrono::Local::now());
        let nombre = if self.mundo.lluvia { "lluvia.jpg".to_string() } else { format!("{hora:02}.jpg") };
        if let Some(t) = self.r.interfaz(&nombre) {
            self.ui.imagen(&t, r(445.0, 562.0, 113.0, 32.0), WHITE);
        }
    }

    // ------------------------------------------------------------------ Mapa del lugar (frmMap)

    /// `frmMap.DibujarMiniMapadx8`: el mapa actual con cada baldosa en 6×6 píxeles.
    pub fn v_mapa_local(&mut self) {
        let n = self.mundo.mapa;
        let rt = match &self.mapa_local_rt {
            Some((m, rt)) if *m == n => rt.clone(),
            _ => {
                let rt = render_target(600, 600);
                rt.texture.set_filter(FilterMode::Linear);
                let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, 600.0, 600.0));
                cam.render_target = Some(rt.clone());
                set_camera(&cam);
                clear_background(BLACK);
                for capa in 0..4 {
                    for y in 1..=100 {
                        for x in 1..=100 {
                            let Some(b) = self.mundo.b(x, y) else { continue };
                            let g = b.capa[capa].grh;
                            if g > 0 {
                                let px = ((x - 1) * 6) as f32;
                                let py = ((y - 1) * 6) as f32;
                                self.r.dibujar_grh_escalado(g, 0, px, py, 6.0, 6.0, WHITE, 0.0);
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
        self.ui.rect(r(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0), rgb(212, 208, 200));
        self.ui.recortar(Some(a));
        draw_texture_ex(
            &rt.texture,
            self.ui.x(a.x),
            self.ui.y(a.y),
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(self.ui.s(600.0), self.ui.s(600.0))), flip_y: true, ..Default::default() },
        );
        let (ux, uy) = (self.mundo.user_x as f32, self.mundo.user_y as f32);
        if (get_time() * 2.0) as i64 % 2 == 0 {
            self.ui.rect(r(a.x + (ux - 1.0) * 6.0, a.y + (uy - 1.0) * 6.0, 6.0, 6.0), rgb(255, 0, 0));
        }
        self.ui.recortar(None);
        let t = format!("{} (mapa {}) — click o Escape para cerrar", self.mundo.nombre_mapa, n);
        self.ui.texto_contorno(&t, a.x + 6.0, a.y + a.h - 18.0, 12.0, BLANCO, true);
        if (self.ui.click && !self.ui.click_usado) || self.ui.escape {
            self.ui.click_usado = true;
            self.ui.escape = false;
            self.v.mapa_local = false;
        }
    }

    // ------------------------------------------------------------------ Mapa del mundo (Mapa.frm)

    /// El formulario `Mapa` del fuente (fondo gris, Salir arriba a la izquierda y dos íconos
    /// para elegir superficie o inframundo), pero en vez de la imagen fija del fuente (que no es
    /// de Cover AO) muestra el mundo armado con los mapas del juego según la grilla de
    /// `mapsworlddata.ini` (ver [`crate::mapa_mundo`]), con la posición del jugador.
    pub fn v_mapa_mundo(&mut self) {
        let todo = r(0.0, 0.0, ui::ANCHO, ui::ALTO);
        self.zonas.push(todo);
        self.ui.ayuda = None;
        self.ui.rect(todo, rgb(212, 208, 200));
        if matches!(self.mapa_mundo, crate::mapa_mundo::Estado::Nada) {
            let cache = self.ruta_cfg.parent().map(|d| d.join("mapa-del-mundo.cache"));
            self.mapa_mundo = crate::mapa_mundo::Estado::armar(self.r.dir.clone(), self.r.graficos.minimapa.clone(), cache);
        }
        self.mapa_mundo.atender();
        let caja = r(44.0, 4.0, 752.0, 572.0);
        let mut pie = format!("Estás en {} (mapa {}, {}, {})", self.mundo.nombre_mapa, self.mundo.mapa, self.mundo.user_x, self.mundo.user_y);
        match &self.mapa_mundo {
            crate::mapa_mundo::Estado::Listo(mm, tex) => {
                let (mm, tex) = (mm.clone(), tex.clone());
                // Si el jugador está en el inframundo y no eligió, se muestra ese.
                let aca = self.mundo.mapa;
                let capa = match self.v.mapa_capa {
                    0 | 1 => self.v.mapa_capa as usize,
                    _ => usize::from(mm.superficie.casilla_de(aca).is_none() && mm.inframundo.casilla_de(aca).is_some()),
                };
                self.v.mapa_capa = capa as u8;
                let plano = if capa == 1 { &mm.inframundo } else { &mm.superficie };
                let t = &tex[capa];
                let (w, h) = (plano.ancho() as f32, plano.alto() as f32);
                let esc = (caja.w / w).min(caja.h / h);
                let dest = r(caja.x + (caja.w - w * esc) / 2.0, caja.y + (caja.h - h * esc) / 2.0, w * esc, h * esc);
                self.ui.rect(dest, BLACK);
                self.ui.imagen(t, dest, WHITE);
                let lado = crate::mapa_mundo::LADO as f32 * esc;
                if let Some((cx, cy)) = plano.casilla_de(aca) {
                    let celda = r(dest.x + cx as f32 * lado, dest.y + cy as f32 * lado, lado, lado);
                    self.ui.borde(celda, rgb(255, 255, 0));
                    if (get_time() * 2.0) as i64 % 2 == 0 {
                        let px = celda.x + (self.mundo.user_x as f32 - 1.0) / 100.0 * lado;
                        let py = celda.y + (self.mundo.user_y as f32 - 1.0) / 100.0 * lado;
                        self.ui.rect(r(px - 2.0, py - 2.0, 5.0, 5.0), rgb(255, 0, 0));
                    }
                } else {
                    pie.push_str(" — este mapa no figura en el mapa del mundo");
                }
                if dest.contiene(self.ui.mouse) {
                    let cx = ((self.ui.mouse.x - dest.x) / lado) as usize;
                    let cy = ((self.ui.mouse.y - dest.y) / lado) as usize;
                    let i = cy * plano.cols + cx;
                    if let (true, Some(&n)) = (cx < plano.cols, plano.mapas.get(i)) {
                        if n > 0 {
                            let nombre = plano.nombres.get(i).cloned().unwrap_or_default();
                            self.ui.borde(r(dest.x + cx as f32 * lado, dest.y + cy as f32 * lado, lado, lado), WHITE);
                            pie = format!("Mapa {n}: {nombre}");
                        }
                    }
                }
            }
            crate::mapa_mundo::Estado::Error(e) => {
                let e = e.clone();
                self.ui.texto_centrado(&e, 420.0, 290.0, 13.0, BLACK);
            }
            _ => {
                self.ui.texto_centrado("Armando el mapa del mundo con los mapas del juego…", 420.0, 290.0, 13.0, BLACK);
            }
        }
        // `Command1` (Salir), `Image4` (superficie) e `Image3` (inframundo).
        if self.boton_windows(r(0.0, 0.0, 36.0, 25.0), "Salir") || self.ui.escape {
            self.ui.escape = false;
            self.v.mapa = false;
            self.v.mapa_capa = 2;
        }
        let iconos = [("mapa-superficie", 232.0, 0u8, "Superficie"), ("mapa-inframundo", 384.0, 1, "Inframundo")];
        for (n, y, capa, ayuda) in iconos {
            let a = r(8.0, y, 32.0, 32.0);
            self.imagen_incrustada(n, a);
            if self.v.mapa_capa == capa {
                self.ui.borde(r(a.x - 2.0, a.y - 2.0, a.w + 4.0, a.h + 4.0), rgb(10, 36, 106));
            }
            self.ui.ayuda_si(a, ayuda);
            if self.boton_fondo(a) {
                self.v.mapa_capa = capa;
            }
        }
        self.ui.texto(&pie, 48.0, 582.0, 12.0, BLACK);
        self.ui.click_usado = true;
    }
}

// ---------------------------------------------------------------------- Comercio y bóveda

/// Posición de `frmComerciar` / `frmBancoObj` (462×511, centrados).
const VENTANA_COMERCIO: R = r(169.0, 44.0, 462.0, 511.0);

impl App {
    /// `ListBox` de Windows: fondo blanco, letras negras, la elegida en azul.
    fn lista_blanca(&mut self, a: R, items: &[String], sel: Option<usize>, scroll: &mut usize) -> Option<(usize, bool)> {
        let alto = 13.0;
        self.ui.rect(a, WHITE);
        self.ui.borde(a, rgb(128, 128, 128));
        let visibles = ((a.h - 2.0) / alto) as usize;
        let max = items.len().saturating_sub(visibles);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            *scroll = if self.ui.rueda > 0.0 { scroll.saturating_sub(2) } else { (*scroll + 2).min(max) };
        }
        *scroll = (*scroll).min(max);
        let mut res = None;
        self.ui.recortar(Some(a));
        for k in 0..visibles {
            let i = *scroll + k;
            let Some(t) = items.get(i) else { break };
            let f = r(a.x + 1.0, a.y + 1.0 + k as f32 * alto, a.w - 2.0, alto);
            let elegido = sel == Some(i);
            if elegido {
                self.ui.rect(f, rgb(0, 0, 128));
            }
            self.ui.texto(t, f.x + 2.0, f.y, 11.0, if elegido { WHITE } else { BLACK });
            if f.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                res = Some((i, self.ui.doble_click && elegido));
            }
        }
        self.ui.recortar(None);
        res
    }

    /// Cuadro de cantidad con los botones − y + (`cmdMasMenos`).
    fn cantidad_mas_menos(&mut self, a: R, id: &str, cantidad: &mut String, fondo: Color) {
        let menos = r(a.x + 197.0, a.y + 459.0, 13.0, 28.0);
        let mas = r(a.x + 256.0, a.y + 459.0, 13.0, 28.0);
        let campo = r(a.x + 216.0, a.y + 464.0, 34.0, 17.0);
        // `TextBox` sin borde con el `BackColor` del `.frm` y texto negro.
        self.ui.campo_colores = Some((fondo, BLACK));
        self.ui.campo(id, campo, cantidad, OpcCampo { clave: false, max: 5, solo_numeros: true });
        let mut n = cantidad.trim().parse::<i32>().unwrap_or(1);
        for (b, nombre, d) in [(menos, "menos", -1), (mas, "mas", 1)] {
            if b.contiene(self.ui.mouse) {
                let img = if self.ui.boton_abajo { format!("{nombre}-down.jpg") } else { format!("{nombre}-over.jpg") };
                if let Some(t) = self.r.interfaz(&img) {
                    self.ui.imagen(&t, b, WHITE);
                }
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
    }

    /// Botón de imagen con su versión `-over` / `-down` (`Image1` de comercio y bóveda).
    fn boton_imagen(&mut self, a: R, base: &str) -> bool {
        if a.contiene(self.ui.mouse) {
            let img = if self.ui.boton_abajo { format!("{base}-down.jpg") } else { format!("{base}-over.jpg") };
            if let Some(t) = self.r.interfaz(&img) {
                self.ui.imagen(&t, a, WHITE);
            }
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
        self.ui.recortar(Some(r(a.x + 104.0, a.y + 100.0, 195.0, 20.0)));
        self.ui.texto(&it.nombre, a.x + 104.0, a.y + 104.0, 11.0, WHITE);
        self.ui.recortar(None);
        self.ui.texto(&it.cantidad.to_string(), a.x + 368.0, a.y + 104.0, 11.0, WHITE);
        if let Some(p) = precio {
            self.ui.texto(&p.to_string(), a.x + 360.0, a.y + 128.0, 11.0, WHITE);
        }
        let (l3, l4) = if banco { ((104.0, 120.0), (104.0, 133.0)) } else { ((104.0, 120.0), (200.0, 120.0)) };
        if it.max_hit > 0 {
            self.ui.texto(&format!("Max Golpe:{}", it.max_hit), a.x + l3.0, a.y + l3.1, 11.0, WHITE);
            self.ui.texto(&format!("Min Golpe:{}", it.min_hit), a.x + l4.0, a.y + l4.1, 11.0, WHITE);
        } else if it.def > 0 {
            self.ui.texto(&format!("Defensa:{}", it.def), a.x + l4.0, a.y + l4.1, 11.0, WHITE);
        }
    }

    /// `frmComerciar`.
    pub fn v_comercio_clasico(&mut self) {
        let a = VENTANA_COMERCIO;
        self.zonas.push(a);
        let Some(mut v) = self.v.comercio.take() else { return };
        if let Some(t) = self.r.interfaz("comerciar.jpg") {
            self.ui.imagen(&t, r(a.x, a.y, 465.0, 509.0), WHITE);
        }
        if self.v.npc_inv.len() < MAX_NPC {
            self.v.npc_inv.resize(MAX_NPC, Item::default());
        }
        let nombre = |i: &Item| if i.vacio() { "Nada".to_string() } else { i.nombre.clone() };
        let npc: Vec<String> = self.v.npc_inv.iter().map(nombre).collect();
        let inv: Vec<String> = self.inv.iter().map(nombre).collect();
        if let Some((i, _)) = self.lista_blanca(r(a.x + 49.0, a.y + 172.0, 166.0, 264.0), &npc, v.sel_npc, &mut v.scroll_npc) {
            v.sel_npc = Some(i);
            v.sel_inv = None;
        }
        if let Some((i, _)) = self.lista_blanca(r(a.x + 248.0, a.y + 172.0, 166.0, 264.0), &inv, v.sel_inv, &mut v.scroll_inv) {
            v.sel_inv = Some(i);
            v.sel_npc = None;
        }
        self.cantidad_mas_menos(a, "com.cant", &mut v.cantidad, rgb(200, 200, 200));
        let n = v.cantidad.trim().parse::<i32>().unwrap_or(1).clamp(1, 10000);
        // Precio: `CalculateSellPrice` (lo que cobra el NPC) y `CalculateBuyPrice` (lo que paga).
        let (it, precio) = match (v.sel_npc, v.sel_inv) {
            (Some(i), _) => {
                let it = self.v.npc_inv[i].clone();
                let p = (it.precio as f64 * n as f64 + 0.5).floor() as i64;
                (Some(it), Some(p))
            }
            (_, Some(i)) => {
                let it = self.inv[i].clone();
                let p = (it.precio as f64 * n as f64).floor() as i64;
                (Some(it), Some(p))
            }
            _ => (None, None),
        };
        if let Some(it) = &it {
            self.detalle_clasico(a, it, precio, false);
        }
        if self.boton_imagen(r(a.x + 39.0, a.y + 457.0, 145.0, 30.0), "comprar") {
            if let Some(i) = v.sel_npc.filter(|&i| !self.v.npc_inv[i].vacio()) {
                if self.user.oro as i64 >= precio.unwrap_or(0) {
                    self.enviar(C::CommerceBuy { slot: i as u8 + 1, amount: n as i16 });
                } else {
                    self.consola("No tenés suficiente oro.", rgb(2, 51, 223), true, true, Canal::Chat);
                }
            }
        }
        if self.boton_imagen(r(a.x + 282.0, a.y + 457.0, 145.0, 30.0), "vender") {
            if let Some(i) = v.sel_inv.filter(|&i| !self.inv[i].vacio()) {
                self.enviar(C::CommerceSell { slot: i as u8 + 1, amount: n as i16 });
            }
        }
        if self.boton_imagen(r(a.x + 432.0, a.y + 12.0, 23.0, 23.0), "salir") {
            self.enviar(C::CommerceEnd);
            self.ui.foco = None;
            return;
        }
        if self.v.comercio.is_none() {
            self.v.comercio = Some(v);
        }
    }

    /// `frmBancoObj`, más una tira para el oro (el viejo lo hacía con /DEPOSITAR y /RETIRAR).
    pub fn v_banco_clasico(&mut self) {
        let a = VENTANA_COMERCIO;
        let tira = r(a.x, a.y + a.h, a.w, 34.0);
        self.zonas.push(a);
        self.zonas.push(tira);
        let Some(mut v) = self.v.banco.take() else { return };
        if let Some(t) = self.r.interfaz("boveda.jpg") {
            self.ui.imagen(&t, r(a.x, a.y, 465.0, 509.0), WHITE);
        }
        let nombre = |i: &Item| if i.vacio() { "Nada".to_string() } else { i.nombre.clone() };
        let banco: Vec<String> = self.banco.iter().map(nombre).collect();
        let inv: Vec<String> = self.inv.iter().map(nombre).collect();
        if let Some((i, _)) = self.lista_blanca(r(a.x + 52.0, a.y + 172.0, 166.0, 264.0), &banco, v.sel_banco, &mut v.scroll_banco) {
            v.sel_banco = Some(i);
            v.sel_inv = None;
        }
        if let Some((i, _)) = self.lista_blanca(r(a.x + 248.0, a.y + 172.0, 166.0, 264.0), &inv, v.sel_inv, &mut v.scroll_inv) {
            v.sel_inv = Some(i);
            v.sel_banco = None;
        }
        self.cantidad_mas_menos(a, "ban.cant", &mut v.cantidad, rgb(192, 192, 192));
        let n = v.cantidad.trim().parse::<i32>().unwrap_or(1).clamp(1, 10000) as i16;
        let it = match (v.sel_banco, v.sel_inv) {
            (Some(i), _) => self.banco.get(i).cloned(),
            (_, Some(i)) => self.inv.get(i).cloned(),
            _ => None,
        };
        if let Some(it) = &it {
            self.detalle_clasico(a, it, None, true);
        }
        if self.boton_imagen(r(a.x + 39.0, a.y + 457.0, 145.0, 30.0), "retirar") {
            if let Some(i) = v.sel_banco.filter(|&i| !self.banco[i].vacio()) {
                self.enviar(C::BankExtractItem { slot: i as u8 + 1, amount: n });
            }
        }
        if self.boton_imagen(r(a.x + 282.0, a.y + 457.0, 145.0, 30.0), "depositar") {
            if let Some(i) = v.sel_inv.filter(|&i| !self.inv[i].vacio()) {
                self.enviar(C::BankDeposit { slot: i as u8 + 1, amount: n });
            }
        }
        // Oro.
        self.ui.rect(tira, rgb(212, 208, 200));
        self.ui.borde(tira, rgb(128, 128, 128));
        self.ui.texto(&format!("Oro: {}", self.user.oro), tira.x + 8.0, tira.y + 10.0, 11.0, BLACK);
        self.ui.campo_colores = Some((WHITE, BLACK));
        self.ui.campo("ban.oro", r(tira.x + 150.0, tira.y + 8.0, 90.0, 18.0), &mut v.oro, OpcCampo { clave: false, max: 9, solo_numeros: true });
        let oro = v.oro.trim().parse::<i32>().unwrap_or(0);
        if self.boton_windows(r(tira.x + 246.0, tira.y + 6.0, 100.0, 22.0), "Depositar oro") && oro > 0 {
            self.enviar(C::BankDepositGold { amount: oro });
            v.oro.clear();
        }
        if self.boton_windows(r(tira.x + 352.0, tira.y + 6.0, 100.0, 22.0), "Retirar oro") && oro > 0 {
            self.enviar(C::BankExtractGold { amount: oro });
            v.oro.clear();
        }
        if self.boton_imagen(r(a.x + 432.0, a.y + 12.0, 23.0, 23.0), "salir") {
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
        assert!(auto_usar_listo(None, 3, 0.0));
        assert!(!auto_usar_listo(Some((3, 1.0, true)), 3, 1.0 + 0.125));
        assert!(auto_usar_listo(Some((3, 1.0, true)), 3, 1.0 + AUTO_USAR_INTERVALO + 1e-9));
        assert!(!auto_usar_listo(Some((3, 1.0, false)), 3, 1.0 + AUTO_USAR_INTERVALO));
        assert!(auto_usar_listo(Some((3, 1.0, false)), 3, 1.0 + AUTO_USAR_SIN_RESPUESTA + 1e-9));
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
