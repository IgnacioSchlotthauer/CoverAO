//! Pantalla de juego: mundo, consola, chat, panel derecho (inventario, hechizos, barras,
//! minimapa, botones) y el manejo del teclado y del mouse (`frmMain`).

use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;

/// `ObjType` de los barcos en `obj.dat` (`OT_BARCOS`).
const OT_BARCOS: u8 = 31;
use crate::bandos::LADO_CHICO;
use crate::mundo::{self, PX_H, PX_W};
use crate::teclas::nombre_a_tecla;
use crate::ui::{self, r, OpcCampo, R};

/// Rectángulo del mundo dentro de la interfaz de 800×600.
pub const VISTA: R = r(8.0, 118.0, PX_W, PX_H);
/// El mismo rectángulo en la interfaz clásica (`MainViewPic` de `frmMain`).
pub const VISTA_CLASICA: R = r(14.0, 137.0, PX_W, PX_H);
const CONSOLA: R = r(8.0, 6.0, 544.0, 108.0);
const CHAT: R = r(8.0, 540.0, 544.0, 22.0);
const PANEL_X: f32 = 560.0;
const INV: R = r(570.0, 90.0, 200.0, 200.0);
const MINIMAPA: R = r(566.0, 446.0, 100.0, 100.0);

const INT_TRABAJO: f64 = 0.700;
const INT_USAR: f64 = 0.450;
const INT_USAR_DOBLE: f64 = 0.125;

const SKILL_MAGIA: u8 = 8;
const SKILL_PROYECTILES: u8 = 6;
/// Armas arrojadizas (D-165): mismo intervalo que el arco.
const SKILL_ARROJADIZAS: u8 = 5;

impl App {
    /// Tecla asignada a una acción. Con WASD prendido, W/A/S/D son para caminar: si la acción
    /// estaba en una de esas letras (agarrar en A y domar en D, como el cliente viejo) pasa a
    /// Q y Z; las demás quedan sin tecla. Las teclas F1–F11 con un macro asignado son del macro.
    fn tecla(&self, nombre: &str) -> Option<KeyCode> {
        let k = nombre_a_tecla(nombre)?;
        if self.cfg.teclas.wasd && es_wasd(k) {
            return None;
        }
        if self.macro_en(k).is_some() {
            return None;
        }
        Some(k)
    }

    /// Índice del macro asignado a la tecla `k` (por defecto F1..F11, se cambian en Opciones →
    /// Teclas), si ese macro tiene una acción.
    pub fn macro_en(&self, k: KeyCode) -> Option<usize> {
        if self.pantalla != Pantalla::Juego {
            return None;
        }
        (0..crate::config::MAX_MACROS).find(|&i| {
            self.tecla_de_macro(i) == Some(k)
                && self.cfg.macros.get(i).is_some_and(|m| m.accion != 0)
        })
    }

    /// Tecla que dispara el macro `i`.
    pub fn tecla_de_macro(&self, i: usize) -> Option<KeyCode> {
        let k = nombre_a_tecla(self.cfg.teclas.macros.get(i)?)?;
        if self.cfg.teclas.wasd && es_wasd(k) {
            return None;
        }
        Some(k)
    }

    /// Nombre de la tecla del macro `i` para mostrar ("F1", "Q"...).
    pub fn nombre_tecla_macro(&self, i: usize) -> String {
        match self.cfg.teclas.macros.get(i) {
            Some(n) if !n.is_empty() => n.clone(),
            _ => "(sin tecla)".to_string(),
        }
    }

    fn apretada(&self, nombre: &str) -> bool {
        match self.tecla(nombre) {
            Some(KeyCode::LeftControl) => {
                is_key_pressed(KeyCode::LeftControl) || is_key_pressed(KeyCode::RightControl)
            }
            Some(KeyCode::LeftShift) => {
                is_key_pressed(KeyCode::LeftShift) || is_key_pressed(KeyCode::RightShift)
            }
            Some(k) => is_key_pressed(k),
            None => false,
        }
    }

    pub(crate) fn abajo(&self, nombre: &str) -> bool {
        match self.tecla(nombre) {
            Some(KeyCode::LeftControl) => {
                is_key_down(KeyCode::LeftControl) || is_key_down(KeyCode::RightControl)
            }
            Some(k) => is_key_down(k),
            None => false,
        }
    }

    /// ¿Hay un barco (`ObjType=31`, `OT_BARCOS`: Barca, Galera, Galeón) en el inventario?
    pub fn tiene_barco(&self) -> bool {
        // D-439: también la de la ranura de la barca.
        self.inv
            .iter()
            .chain(self.equipo.iter())
            .any(|i| i.tipo == OT_BARCOS && i.cantidad > 0)
    }

    /// `MoveTo`.
    pub fn mover(&mut self, dir: u8) {
        let (dx, dy) = mundo::delta(dir);
        let (nx, ny) = (self.mundo.user_x + dx, self.mundo.user_y + dy);
        // Navegando o con un barco a mano, el paso que cruza la costa lo decide el servidor.
        let cruza_costa = self.user.navegando || self.tiene_barco();
        let legal = self
            .mundo
            .posicion_legal(nx, ny, self.user.navegando, cruza_costa);
        let ci = self.mundo.user_char;
        if legal && !self.user.paralizado {
            self.enviar(C::Walk { heading: dir });
            if !self.user.descansando && !self.user.meditando {
                self.mundo.mover_personaje_rumbo(ci, dir);
                self.mundo.mover_pantalla(dir);
                if let Some(p) = self.mundo.personajes.get_mut(&ci) {
                    if let Some((f, _)) = p.fx {
                        if (40..=49).contains(&f) {
                            p.fx = None;
                        }
                    }
                }
                if !self.user.muerto() {
                    self.pasos(ci, 0);
                }
            }
            self.v.cartel = None;
        } else {
            // `MoveTo`: contra una casilla ocupada o bloqueada (o paralizado) sólo se pide
            // girar, y el personaje gira cuando el servidor lo confirma con `CharacterChange`.
            // Antes se giraba acá sin esperar: paralizado, el servidor no deja mirar hacia una
            // casilla libre y el cliente quedaba mirando para otro lado que el resto (C-144).
            // Mientras llega la respuesta no se repite el pedido.
            let rumbo = self.mundo.personajes.get(&ci).map(|p| p.rumbo).unwrap_or(0);
            let t = get_time();
            let repetido = self
                .rumbo_pedido
                .is_some_and(|(r, hasta)| r == dir && t < hasta);
            if rumbo != dir && !repetido {
                self.enviar(C::ChangeHeading { heading: dir });
                self.rumbo_pedido = Some((dir, t + 0.5));
            }
        }
    }

    fn direccion_apretada(&self) -> Option<u8> {
        let t = &self.cfg.teclas;
        let flechas = t.flechas_tambien;
        let wasd = t.wasd;
        // Mismo orden que `CheckKeys`: arriba, derecha, abajo, izquierda.
        if self.abajo(&t.arriba)
            || (flechas && is_key_down(KeyCode::Up))
            || (wasd && is_key_down(KeyCode::W))
        {
            return Some(mundo::NORTE);
        }
        if self.abajo(&t.derecha)
            || (flechas && is_key_down(KeyCode::Right))
            || (wasd && is_key_down(KeyCode::D))
        {
            return Some(mundo::ESTE);
        }
        if self.abajo(&t.abajo)
            || (flechas && is_key_down(KeyCode::Down))
            || (wasd && is_key_down(KeyCode::S))
        {
            return Some(mundo::SUR);
        }
        if self.abajo(&t.izquierda)
            || (flechas && is_key_down(KeyCode::Left))
            || (wasd && is_key_down(KeyCode::A))
        {
            return Some(mundo::OESTE);
        }
        None
    }

    pub(crate) fn atacar(&mut self) {
        let t = get_time();
        self.iv.golpe_guardado = false;
        if t < self.iv.atacar {
            // C-262: apretado un poco antes de hora, sale solo en cuanto se puede.
            self.iv.golpe_guardado = self.iv.atacar - t <= crate::app::ADELANTO;
            return;
        }
        if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
            self.iv.atacar = t + self.iv.t_golpe();
            return;
        }
        self.iv.atacar = t + self.iv.t_golpe();
        self.iv.hechizo = self.iv.hechizo.max(t + self.iv.t_combo());
        self.iv.flechas = self.iv.flechas.max(t + self.iv.t_golpe());
        self.enviar(C::Attack);
    }

    pub fn usar_item(&mut self, doble: bool) {
        // D-439: con una ranura de equipo elegida (la herramienta equipada, el arco...), se usa esa.
        if let (None, Some(k)) = (self.inv_sel, self.ranura_sel) {
            if self.con_equipo && self.equipo.get(k).is_some_and(|i| !i.vacio()) {
                let t = get_time();
                if t >= self.iv.usar {
                    self.iv.usar = t + if doble { INT_USAR_DOBLE } else { INT_USAR };
                    self.enviar(C::UseItem {
                        slot: crate::app::PRIMERA_RANURA + k as u8,
                    });
                }
            }
            return;
        }
        let Some(s) = self.inv_sel else { return };
        if self.inv.get(s).map(|i| i.vacio()).unwrap_or(true) {
            return;
        }
        let t = get_time();
        if t < self.iv.usar {
            return;
        }
        self.iv.usar = t + if doble { INT_USAR_DOBLE } else { INT_USAR };
        self.enviar(C::UseItem { slot: s as u8 + 1 });
    }

    pub fn equipar_item(&mut self) {
        let Some(s) = self.inv_sel else { return };
        if self.inv.get(s).map(|i| i.vacio()).unwrap_or(true) {
            return;
        }
        if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
            return;
        }
        self.enviar(C::EquipItem {
            item_slot: s as u8 + 1,
        });
    }

    pub fn tirar_item(&mut self) {
        if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
            return;
        }
        let Some(s) = self.inv_sel else { return };
        let Some(it) = self.inv.get(s).cloned() else {
            return;
        };
        if it.vacio() {
            return;
        }
        if it.cantidad <= 1 && !self.cfg.juego.confirmar_tirar {
            self.enviar(C::Drop {
                slot: s as u8 + 1,
                amount: 1,
            });
        } else {
            self.v.cantidad = Some((
                Cantidad::Tirar(s as u8 + 1),
                if self.cfg.clasica() {
                    String::new()
                } else {
                    "1".into()
                },
            ));
            self.ui.foco = Some(ui::id("cantidad"));
        }
    }

    /// Casillero elegido en la lista de hechizos, si tiene un hechizo. Si no,
    /// avisa en consola (antes `Lanzar`/`Info` no hacían nada, C-148).
    fn hechizo_elegido(&mut self) -> Option<usize> {
        let Some(s) = self.hech_sel else {
            self.aviso("Elegí un hechizo de la lista.");
            return None;
        };
        if self.hechizos.get(s).map(|h| h.0 == 0).unwrap_or(true) {
            self.aviso("Ese casillero no tiene ningún hechizo.");
            return None;
        }
        Some(s)
    }

    /// C-269: la ficha del hechizo de la casilla `i` del libro al pasar el mouse por `a`.
    pub fn ayuda_hechizo(&mut self, a: R, i: usize) {
        if !a.contiene(self.ui.mouse) {
            return;
        }
        let datos = self.datos_juego();
        let Some((n, nombre)) = self.hechizos.get(i).filter(|h| h.0 > 0) else { return };
        if let Some(f) = datos.as_ref().and_then(|d| d.hechizos.get(&(*n as i32))) {
            let t = format!("{nombre}\n{f}");
            self.ui.ayuda_si(a, &t);
        }
    }

    pub fn info_hechizo(&mut self) {
        if let Some(s) = self.hechizo_elegido() {
            self.enviar(C::SpellInfo {
                spell_slot: s as u8 + 1,
            });
        }
    }

    /// D-460: pregunta y saca del libro el hechizo elegido (clic derecho en Conjuros, `/OLVIDAR`).
    pub fn olvidar_hechizo_elegido(&mut self) {
        let Some((s, h, nombre)) = self
            .hech_sel
            .and_then(|s| self.hechizos.get(s).map(|(h, n)| (s, *h, n.clone())))
            .filter(|(_, h, _)| *h != 0)
        else {
            self.consola_fuente("Primero elegí el hechizo en Conjuros.", 3, Canal::Chat);
            return;
        };
        self.v.confirmar = Some((
            format!("¿Olvidar {nombre}? Sale de tu libro de hechizos y para volver a usarlo vas a tener que comprar otro pergamino."),
            crate::app::AlConfirmar::Extra(format!("OLVIDARHECHIZO {} {h}", s + 1)),
        ));
    }

    /// Sube o baja un lugar el hechizo `s`. El servidor los cambia y no contesta: la lista se cambia acá.
    pub(crate) fn mover_hechizo(&mut self, s: usize, subir: bool) {
        let otro = if subir { s - 1 } else { s + 1 };
        self.enviar(C::MoveSpell { unused: subir, unused2: s as u8 + 1 });
        self.hechizos.swap(s, otro);
        self.hech_sel = Some(otro);
    }

    pub fn lanzar_hechizo(&mut self) {
        let Some(s) = self.hechizo_elegido() else {
            return;
        };
        if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
            return;
        }
        let t = get_time();
        if self.habilidad(self.hechizos[s].0).is_some() {
            // D-627: sale sin elegir objetivo y no demora nada: el clic siguiente es para otra cosa.
            self.usando_skill = crate::habilidades::sin_objetivo(&mut self.iv, self.usando_skill, t);
            self.enviar(C::CastSpell { spell: s as u8 + 1 });
            self.enviar(C::Work { skill: SKILL_MAGIA });
            return;
        }
        if t < self.iv.trabajo {
            return;
        }
        self.iv.trabajo = t + INT_TRABAJO;
        self.iv.pidio_hechizo = t + crate::app::ESPERA_OBJETIVO;
        self.enviar(C::CastSpell { spell: s as u8 + 1 });
        self.enviar(C::Work { skill: SKILL_MAGIA });
    }

    /// Rectángulo del mundo según la interfaz elegida.
    pub fn vista(&self) -> R {
        if self.cfg.clasica() {
            VISTA_CLASICA
        } else {
            VISTA
        }
    }

    pub(crate) fn click_mundo(&mut self, izquierdo: bool, doble: bool) {
        let vista = self.vista();
        let px = self.ui.mouse.x - vista.x;
        let py = self.ui.mouse.y - vista.y;
        let (tx, ty) = self.mundo.baldosa_en(px, py);
        let (x, y) = (tx as u8, ty as u8);
        if !izquierdo {
            // C-289: un clic en el yacimiento y sigue solo; en una criatura, le sigue pegando.
            if self.trabajar_en(tx, ty, true) {
                return;
            }
            self.enviar(C::DoubleClick { x, y });
            self.atacar_a(tx, ty);
            return;
        }
        // D-422: Shift + click sobre el propio personaje (su baldosa o la de la cabeza, arriba)
        // no teletransporta al staff: cada click lo subía una baldosa a través de las paredes.
        let (ux, uy) = (self.mundo.user_x, self.mundo.user_y);
        let sobre_si = tx == ux && (ty == uy || ty == uy - 1);
        // C-262: con un hechizo o una flecha listos, el clic es para tirarlos aunque Shift esté
        // apretado.
        let lanzando = self.usando_skill != 0 || get_time() < self.iv.pidio_hechizo;
        if !sobre_si && !lanzando && self.shift_libre() {
            let map = self.mundo.mapa;
            self.enviar(C::WarpChar {
                user_name: "YO".into(),
                map,
                x,
                y,
            });
            return;
        }
        if self.usando_skill == 0 && get_time() < self.iv.pidio_hechizo {
            // El servidor todavía no contestó "elegí el objetivo": el clic queda esperando.
            self.iv.objetivo_guardado = Some(((x, y), self.iv.pidio_hechizo));
            return;
        }
        // C-289: la herramienta usada con la tecla y el clic, y también el clic solo, siguen solos.
        if App::se_repite(self.usando_skill) {
            let skill = std::mem::take(&mut self.usando_skill);
            if self.trabajar_en(tx, ty, true) {
                return;
            }
            self.usando_skill = skill;
        }
        if self.tirar_en(x, y) || self.trabajar_en(tx, ty, false) {
            return;
        }
        self.enviar(C::LeftClick { x, y });
        self.ver_retrato_en(tx, ty);
        if doble {
            self.enviar(C::DoubleClick { x, y });
        }
    }

    /// ¿Shift está apretado y no es la tecla de un macro? (C-262: con las pociones en Shift no salía
    /// ningún golpe ni hechizo mientras se tomaban.)
    pub(crate) fn shift_libre(&self) -> bool {
        (is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift))
            && !(0..crate::config::MAX_MACROS).any(|i| {
                self.cfg.macros.get(i).is_some_and(|m| m.accion != 0)
                    && matches!(self.tecla_de_macro(i), Some(KeyCode::LeftShift | KeyCode::RightShift))
            })
    }

    /// C-262: el golpe y el objetivo que se apretaron antes de hora, en cuanto se puede.
    fn atender_guardados(&mut self) {
        let t = get_time();
        if self.iv.golpe_guardado && t >= self.iv.atacar {
            self.atacar();
        }
        let Some((donde, hasta)) = self.iv.objetivo_guardado else { return };
        if t > hasta {
            self.iv.objetivo_guardado = None;
        } else if self.usando_skill != 0 {
            // Donde está el mouse ahora: el objetivo pudo haber caminado. Si ya salió del mapa,
            // donde se hizo el clic.
            let vista = self.vista();
            let (x, y) = if vista.contiene(self.ui.mouse) {
                let (x, y) = self.mundo.baldosa_en(self.ui.mouse.x - vista.x, self.ui.mouse.y - vista.y);
                (x as u8, y as u8)
            } else {
                donde
            };
            self.tirar_en(x, y);
        }
    }

    /// Con un hechizo, una flecha u otra cosa esperando el objetivo, la tira en esa baldosa.
    /// `false` si no había nada esperando.
    pub(crate) fn tirar_en(&mut self, x: u8, y: u8) -> bool {
        if self.usando_skill != 0 {
            let t = get_time();
            let skill = self.usando_skill;
            let falta = match skill {
                SKILL_MAGIA => self.iv.hechizo - t,
                SKILL_PROYECTILES | SKILL_ARROJADIZAS => self.iv.flechas - t,
                _ => 0.0,
            };
            if falta > 0.0 {
                if falta <= crate::app::ADELANTO {
                    self.iv.objetivo_guardado = Some(((x, y), t + falta + 0.1));
                }
                return true;
            }
            self.iv.objetivo_guardado = None;
            self.iv.pidio_hechizo = 0.0;
            if skill == SKILL_MAGIA {
                self.iv.hechizo = t + self.iv.t_hechizo();
                self.iv.atacar = self.iv.atacar.max(t + self.iv.t_combo());
                self.iv.flechas = self.iv.flechas.max(t + self.iv.t_hechizo());
            } else if skill == SKILL_PROYECTILES || skill == SKILL_ARROJADIZAS {
                self.iv.flechas = t + self.iv.t_flechas();
                // El servidor pide el intervalo de flechas para golpear y para lanzar.
                self.iv.atacar = self.iv.atacar.max(t + self.iv.t_flechas());
                self.iv.hechizo = self.iv.hechizo.max(t + self.iv.t_flechas());
            }
            self.usando_skill = 0;
            self.enviar(C::WorkLeftClick { x, y, skill });
            return true;
        }
        false
    }

    /// Teclado del juego (sin chat abierto ni ventana que tome el teclado).
    fn teclado_juego(&mut self) {
        let t = self.cfg.teclas.clone();
        // Alt+Enter es pantalla completa, no abre el chat.
        let alt = is_key_down(KeyCode::LeftAlt) || is_key_down(KeyCode::RightAlt);
        if !alt && (self.apretada(&t.hablar) || is_key_pressed(KeyCode::KpEnter)) {
            self.escribiendo = true;
            self.ui.foco = Some(ui::id("chat"));
            self.ui.enter = false;
            return;
        }
        if self.apretada(&t.hablar_clan) {
            self.escribiendo = true;
            self.texto_chat = "/CMSG ".into();
            self.ui.foco = Some(ui::id("chat"));
            return;
        }
        // Como `Form_KeyUp`: un golpe por cada vez que se aprieta (mantener no repite) y no
        // con Shift, salvo que Shift sea la tecla de un macro.
        let shift = self.shift_libre();
        if self.apretada(&t.atacar) && !shift {
            self.dejar_de_trabajar();
            self.atacar();
        }
        // Teclas de los macros (F1..F11 por defecto) con acción asignada (`frmBindKey.Bind_Accion`).
        // C-290: con la bóveda o un comercio abiertos no, que Shift ahí es para mover la pila entera.
        let con_objetos = self.v.con_objetos();
        for i in (0..crate::config::MAX_MACROS).filter(|_| !con_objetos) {
            if let Some(k) = self.tecla_de_macro(i) {
                let apretada = match k {
                    KeyCode::LeftControl => {
                        is_key_pressed(k) || is_key_pressed(KeyCode::RightControl)
                    }
                    KeyCode::LeftShift => is_key_pressed(k) || is_key_pressed(KeyCode::RightShift),
                    _ => is_key_pressed(k),
                };
                // Con auto-usar lo atiende `atender_auto_usar` (también la primera vez).
                if apretada
                    && self.macro_en(k) == Some(i)
                    && !(self.cfg.clasica() && self.cfg.auto_usar(i))
                {
                    self.ejecutar_macro(i);
                }
            }
        }
        // Barra de atajos (1..0; Shift + número asigna).
        if !con_objetos {
            self.teclado_atajos();
        }
        if self.apretada(&t.macro_trabajo) {
            self.tecla_de_trabajo();
        }
        let con_wasd = |n: &str, alt: &str| -> String {
            if t.wasd && nombre_a_tecla(n).is_some_and(es_wasd) {
                alt.to_string()
            } else {
                n.to_string()
            }
        };
        if self.apretada(&con_wasd(&t.agarrar, "Q")) {
            self.enviar(C::PickUp);
        }
        if self.apretada(&t.tirar) {
            self.tirar_item();
        }
        if self.apretada(&t.usar) {
            self.usar_item(false);
        }
        if self.apretada(&t.equipar) {
            self.equipar_item();
        }
        if self.apretada(&con_wasd(&t.domar, "Z")) {
            self.trabajo(12);
        }
        if self.apretada(&t.robar) {
            self.trabajo(14);
        }
        if self.apretada(&t.ocultarse) {
            self.trabajo(11);
        }
        if self.apretada(&t.modo_combate) {
            self.user.combate = !self.user.combate;
            self.enviar(C::CombatModeToggle);
        }
        if self.apretada(&t.seguro) {
            self.enviar(C::SafeToggle);
        }
        if self.apretada(&t.seguro_resurreccion) {
            self.enviar(C::ResuscitationSafeToggle);
        }
        if self.apretada(&t.nombres) {
            self.mundo.nombres = !self.mundo.nombres;
        }
        if self.apretada(&t.actualizar_posicion) && get_time() >= self.iv.actualizar {
            self.iv.actualizar = get_time() + 1.0;
            self.enviar(C::RequestPositionUpdate);
        }
        if self.apretada(&t.meditar) {
            self.meditar();
        }
        if self.apretada(&t.salir) {
            self.v.confirmar_salir = true;
        }
        // Números 1..9: lanzar el hechizo de esa posición de la lista visible (Alt+Mayús+número
        // son los mensajes predefinidos, ver `foro.rs`).
        if is_key_down(KeyCode::LeftAlt) && !shift {
            let nums = [
                KeyCode::Key1,
                KeyCode::Key2,
                KeyCode::Key3,
                KeyCode::Key4,
                KeyCode::Key5,
                KeyCode::Key6,
                KeyCode::Key7,
                KeyCode::Key8,
                KeyCode::Key9,
            ];
            for (i, k) in nums.iter().enumerate() {
                if is_key_pressed(*k) {
                    self.hech_sel = Some(i);
                    self.lanzar_hechizo();
                }
            }
        }
    }

    pub(crate) fn trabajo(&mut self, skill: u8) {
        if self.user.muerto() {
            self.consola_fuente("¡¡Estás muerto!!", 3, Canal::Chat);
            return;
        }
        let t = get_time();
        if t < self.iv.trabajo {
            return;
        }
        self.iv.trabajo = t + INT_TRABAJO;
        self.enviar(C::Work { skill });
    }

    /// Teclas que funcionan siempre en el juego (aunque se esté escribiendo).
    pub fn teclas_globales(&mut self) {
        let t = self.cfg.teclas.clone();
        let escribiendo = self.escribiendo || self.ui.foco.is_some();
        if escribiendo || self.v.alguna_modal() || !self.mensajes.is_empty() {
            return;
        }
        if self.apretada(&t.mostrar_fps) {
            self.mostrar_fps = !self.mostrar_fps;
        }
        if self.apretada(&t.opciones) && self.v.opciones.is_none() {
            self.abrir_opciones();
        }
        if self.apretada(&t.musica) {
            self.cfg.sonido.musica = !self.cfg.sonido.musica;
            self.son.aplicar_config(&self.cfg.sonido);
            let m = if self.cfg.sonido.musica {
                "Música activada."
            } else {
                "Música desactivada."
            };
            self.aviso(m);
        }
    }

    /// `RenderSounds`: los sonidos ambientales en bucle del cliente viejo. Con lluvia,
    /// `lluviain.wav` bajo techo y `lluviaout.wav` afuera; cerca de una fogata, `fuego.wav`
    /// (más bajo cuanto más lejos). Fuera del juego no suena ninguno (C-147).
    pub fn sonidos_ambiente(&mut self) {
        let mut pedidos = Vec::new();
        if self.pantalla == Pantalla::Juego && self.logged {
            if self.mundo.lluvia {
                let n = if self.mundo.bajo_techo() {
                    "lluviain"
                } else {
                    "lluviaout"
                };
                pedidos.push((n.to_string(), 1.0));
            }
            if let Some(d) = self.mundo.fogata_cerca() {
                pedidos.push(("fuego".to_string(), 1.0 - d as f32 / 12.0));
            }
        }
        self.son.ambiente(pedidos);
    }

    // ------------------------------------------------------------------ Dibujo

    /// Cuadro de juego completo.
    pub fn pantalla_juego(&mut self, ms: f32) {
        clear_background(Color::from_rgba(12, 10, 8, 255));
        // Si el mouse está sobre una ventana, el HUD de abajo no recibe el click.
        self.ui.clasico = self.cfg.clasica();
        self.zonas_prev = std::mem::take(&mut self.zonas);
        let tapado = self.zonas_prev.iter().any(|z| z.contiene(self.ui.mouse))
            || self.v.alguna_modal()
            || !self.mensajes.is_empty()
            || self.tutorial.abierto();
        // Si al empezar el cuadro había una ventana que toma el teclado o un campo con el
        // cursor, las teclas de este cuadro son de ella aunque la ventana se cierre ahora: antes
        // el Enter que aceptaba "Cantidad a dejar" abría además el chat (y Escape, etc.).
        let teclado_tomado =
            self.v.alguna_modal() || !self.mensajes.is_empty() || self.ui.foco.is_some() || self.tutorial.abierto();
        let guardado = (
            self.ui.click,
            self.ui.click_der,
            self.ui.doble_click,
            self.ui.rueda,
            self.ui.mouse,
        );
        if tapado {
            self.ui.click = false;
            self.ui.click_der = false;
            self.ui.doble_click = false;
            self.ui.rueda = 0.0;
            // Lo de abajo de una ventana tampoco se resalta ni muestra su ayuda (antes el nombre
            // del objeto del piso o del mapa aparecía encima de Opciones). Si se está
            // arrastrando un atajo, el mouse sigue (para dibujarlo y poder soltarlo).
            if self.arrastre.is_none() {
                self.ui.mouse = vec2(-10_000.0, -10_000.0);
            }
        }
        let t_interfaz = std::time::Instant::now();
        if self.cfg.clasica() {
            self.dibujar_clasica(ms);
        } else {
            self.dibujar_marco();
            self.dibujar_mundo(ms);
            self.dibujar_barra_atajos();
            let (tam, alto) = self.cfg.consola.letra();
            self.dibujar_consola(CONSOLA, tam * 1.135, alto * 1.2, self.cfg.consola.filtro());
            self.dibujar_chat(CHAT);
            self.dibujar_estado();
            self.dibujar_panel();
            self.dibujar_minimapa();
        }
        self.panel_tutorial();
        self.panel_arena();
        self.panel_grupo();
        self.panel_pregunta();
        crate::perfil::sumar(crate::perfil::Fase::Interfaz, t_interfaz);
        if tapado {
            (
                self.ui.click,
                self.ui.click_der,
                self.ui.doble_click,
                self.ui.rueda,
                self.ui.mouse,
            ) = guardado;
        }
        // Ventanas (por encima de todo).
        let t_ventanas = std::time::Instant::now();
        self.ventanas();
        crate::bench::sumar_ventanas(t_ventanas.elapsed());
        // C-198: lo que se arrastra, encima de las ventanas, y soltarlo.
        self.soltar_arrastre();
        if tapado {
            self.ui.click_usado = true;
        }

        // Entrada.
        let vista = self.vista();
        let chat = if self.cfg.clasica() {
            crate::clasica::CHAT
        } else {
            CHAT
        };
        let modal = self.v.alguna_modal() || !self.mensajes.is_empty() || self.conectando || self.tutorial.abierto();
        let chat_cerrado = std::mem::take(&mut self.chat_cerrado);
        self.atender_zona();
        let teclado = !self.escribiendo && !modal && !teclado_tomado && self.ui.foco.is_none() && !chat_cerrado;
        self.atender_voz(teclado);
        if teclado {
            self.atender_mensajes_rapidos();
            self.teclado_juego();
            // Como `CheckKeys`: no se camina comerciando ni con la bóveda abierta.
            let comerciando = self.v.comercio.is_some()
                || self.v.banco.is_some()
                || self.v.comercio_usu.is_some();
            // C-198: con un taller arriba, las flechas eligen en su grilla y no caminan (C-199: y
            // con la guía de la clase arriba, la mueven).
            let taller_arriba = matches!(
                self.v.orden.last(),
                Some(Vid::Herrero | Vid::Carpintero | Vid::Oficio | Vid::Guia)
            );
            let flechas = [KeyCode::Up, KeyCode::Down, KeyCode::Left, KeyCode::Right]
                .iter()
                .any(|k| is_key_down(*k));
            let comerciando = comerciando || (taller_arriba && flechas);
            if !comerciando && !self.mundo.user_moving && get_time() >= self.iv.mover_chequeo {
                if let Some(d) = self.direccion_apretada() {
                    self.mover(d);
                    // D-417: con `/VELOCIDAD` alto una baldosa tarda menos que este chequeo.
                    self.iv.mover_chequeo =
                        get_time() + 0.056 / self.mundo.velocidad_staff.max(1.0) as f64;
                }
            }
        }
        let libre = !modal && vista.contiene(self.ui.mouse) && !self.ui.click_usado;
        self.raton_mundo(libre);
        if modal || self.escribiendo || self.user.muerto() {
            self.iv.golpe_guardado = false;
            self.iv.objetivo_guardado = None;
        } else {
            self.atender_guardados();
        }
        if self.ui.click && !self.ui.click_usado {
            // Click en ningún lado: suelta el foco de los campos.
            if !chat.contiene(self.ui.mouse) {
                self.ui.foco = None;
                if self.escribiendo && self.texto_chat.is_empty() {
                    self.escribiendo = false;
                }
            }
        }
        self.atender_continuo();
        self.atender_fabricacion();
        if self.cfg.clasica() {
            self.atender_auto_usar();
        }
        // Ping automático cada 5 s.
        if get_time() >= self.proximo_ping {
            self.proximo_ping = get_time() + 5.0;
            self.ping(false);
        }
    }

    fn dibujar_marco(&mut self) {
        let vista = self.vista();
        let u = &self.ui;
        u.rect(
            r(0.0, 0.0, ui::ANCHO, ui::ALTO),
            Color::from_rgba(24, 19, 14, 255),
        );
        u.rect(r(PANEL_X - 2.0, 0.0, 1.0, ui::ALTO), ui::C_BORDE_OSCURO);
        u.borde(
            r(vista.x - 1.0, vista.y - 1.0, vista.w + 2.0, vista.h + 2.0),
            ui::C_BORDE,
        );
    }

    pub fn dibujar_mundo(&mut self, ms: f32) {
        let t_mundo = std::time::Instant::now();
        let vista = self.vista();
        // Clásica mejorada con suavizado: el mundo se dibuja a un múltiplo entero de 544×416
        // (cada píxel del juego = k×k píxeles iguales) y recién ese se achica con filtro lineal
        // al tamaño de la pantalla ("sharp bilinear"): los píxeles quedan parejos y nítidos en
        // vez de borrosos (lineal desde 544×416) o desparejos (vecino más cercano con escala no
        // entera).
        let k = if self.ui.mejorado && self.cfg.video.suavizado {
            (self.ui.escala * self.ui.dpi()).ceil().clamp(1.0, 4.0) as u32
        } else {
            1
        };
        let rt = match &self.rt_mundo {
            Some(rt) if rt.texture.width() as u32 == PX_W as u32 * k => rt.clone(),
            _ => {
                let rt = crate::recursos::lienzo(PX_W as u32 * k, PX_H as u32 * k);
                rt.texture.set_filter(if self.cfg.video.suavizado {
                    FilterMode::Linear
                } else {
                    FilterMode::Nearest
                });
                self.rt_mundo = Some(rt.clone());
                rt
            }
        };
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, PX_W, PX_H));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(BLACK);
        // Montado se camina más rápido. Además de `EquitateToggle` se mira el cuerpo, por si el
        // personaje entró montado o se perdió un aviso.
        let (mut cuerpo, aspecto) = self
            .mundo
            .personajes
            .get(&self.mundo.user_char)
            .map_or((0, 0), |p| (p.cuerpo, p.aspecto.cuerpo));
        if self.user.montando && !self.user.navegando && !self.user.muerto() && !mundo::es_cuerpo_montura(cuerpo) {
            cuerpo = ao_protocol::cuerpos::MONTURAS[0];
        }
        self.mundo.fijar_velocidad_propia(mundo::velocidad_cuerpo(cuerpo, aspecto));
        // C-210 (P-88): la opción se lee en cada cuadro (cambia al aceptar Opciones).
        self.mundo.textos_animados = self.cfg.juego.textos_animados;
        self.mundo.tiempo_paralisis = self.cfg.juego.tiempo_paralisis;
        self.mundo.ver_aspectos = self.cfg.juego.ver_aspectos;
        self.mundo.efectos_hechizos = self.cfg.juego.efectos_hechizos;
        self.habilidad_en_mi_personaje();
        self.caras_cuadro();
        self.foto_cuadro();
        self.mundo.nombres_criaturas = self.cfg.juego.nombres_criaturas;
        self.tutorial_camino();
        self.mundo.dibujar(&mut self.r, ms);
        let m = (self.ui.mouse.x - vista.x, self.ui.mouse.y - vista.y);
        let en_vista = m.0 >= 0.0 && m.1 >= 0.0 && m.0 < PX_W && m.1 < PX_H;
        self.mundo.terminar_textos(&self.r, en_vista.then_some(m), ms, |s, tam, neg| self.ui.ancho_texto_ex(s, tam, neg));
        if self.user.ciego {
            draw_rectangle(0.0, 0.0, PX_W, PX_H, Color::new(0.0, 0.0, 0.0, 0.92));
        }
        set_default_camera();
        let (x0, y0, w, h) = self.ui.rect_fisico(vista);
        let d = self.ui.dpi();
        draw_texture_ex(
            &rt.texture,
            x0 as f32 / d,
            y0 as f32 / d,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w as f32 / d, h as f32 / d)),
                flip_y: true,
                ..Default::default()
            },
        );
        // Nombres y diálogos, nítidos a la resolución de la pantalla.
        let t_textos = std::time::Instant::now();
        let textos = std::mem::take(&mut self.mundo.textos);
        self.ui.recortar(Some(vista));
        let mut marcas = Vec::new();
        for t in &textos {
            if t.x < -60.0 || t.x > PX_W + 60.0 || t.y < -40.0 || t.y > PX_H + 20.0 {
                continue;
            }
            let (vx, vy) = (vista.x + t.x, vista.y + t.y);
            if t.centrado {
                let w = t.ancho;
                self.ui
                    .texto_contorno(&t.texto, vx - w / 2.0, vy, t.tam, t.color, t.negrita);
                if let Some(g) = t.marca {
                    marcas.push((g, (vx - w / 2.0 - LADO_CHICO - 2.0).round(), (vy - 1.0).round()));
                }
            } else {
                self.ui
                    .texto_contorno(&t.texto, vx, vy, t.tam, t.color, t.negrita);
            }
        }
        // Después de los textos, para no cortar su tanda de dibujo.
        for (g, x, y) in marcas {
            self.r.dibujar_grh_escalado(g, 0, x, y, LADO_CHICO, LADO_CHICO, WHITE, 0.0);
        }
        self.ui.recortar(None);
        self.mundo.textos = textos;
        crate::perfil::sumar(crate::perfil::Fase::Textos, t_textos);
        self.dibujar_ficha_cara(vista);
        // Cartel.
        if let Some((texto, grh)) = self.v.cartel.clone() {
            // Como `DibujarCartel`: la tabla de madera entera (`VGrande`, 319×239) y el texto
            // encima (el viejo empieza a +20, +60; acá va centrado en la tabla, P-96).
            let (w, h) = if grh > 0 { self.r.tamano(grh as i32) } else { (0.0, 0.0) };
            let tabla = w >= 160.0 && h >= 100.0;
            let (w, h) = if tabla { (w.min(PX_W), h.min(PX_H)) } else { (320.0, 200.0) };
            let a = r(
                (vista.x + (vista.w - w) / 2.0).round(),
                (vista.y + 40.0).round(),
                w,
                h,
            );
            if tabla {
                self.grh_ui(grh as i32, a.x, a.y, w, h, WHITE);
            } else {
                self.ui.panel(a);
            }
            let (tam, alto) = (14.0, 18.0);
            let lineas = self.ui.envolver_ex(&texto, a.w - 48.0, tam, true);
            // La parte de abajo del gráfico es el poste.
            let util = a.h - if tabla { 14.0 } else { 0.0 };
            let n = lineas.len().min(((util - 24.0) / alto) as usize);
            let y0 = a.y + (util - n as f32 * alto) / 2.0;
            for (i, l) in lineas.iter().take(n).enumerate() {
                let tw = self.ui.ancho_texto_ex(l, tam, true);
                self.ui.texto_contorno(
                    l,
                    a.x + (a.w - tw) / 2.0,
                    y0 + i as f32 * alto,
                    tam,
                    Color::from_rgba(255, 240, 205, 255),
                    true,
                );
            }
            if self.ui.click && a.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                self.v.cartel = None;
            }
        }
        // Nombre del mapa al entrar: aparece arriba al medio y se desvanece.
        if let Some((nombre, hasta)) = self.cartel_mapa.clone() {
            let falta = hasta - get_time();
            // C-228: en una partida del battle ahí va el marcador.
            if falta <= 0.0 || self.battle.marcador.is_some() {
                self.cartel_mapa = None;
            } else {
                let alfa = (falta.min(1.0) as f32).clamp(0.0, 1.0);
                let tam = 22.0;
                let w = self.ui.ancho_texto_ex(&nombre, tam, true);
                let x = vista.x + (vista.w - w) / 2.0;
                self.ui.texto_contorno(
                    &nombre,
                    x,
                    vista.y + 28.0 + self.battle.alto_panel(),
                    tam,
                    Color::new(1.0, 0.86, 0.45, alfa),
                    true,
                );
            }
        }
        self.dibujar_voz(vista);
        self.tutorial_en_vista(vista);
        // C-222: barra de batalla y avisos de muertes.
        let alto_battle = self.dibujar_battle(vista);
        // Estados sobre la vista.
        let mut y = vista.y + 4.0 + alto_battle;
        let estados = [
            (self.user.meditando, "Meditando"),
            (self.user.descansando, "Descansando"),
            (self.user.paralizado, "Paralizado"),
            (self.user.estupido, "Estúpido"),
            (self.user.ciego, "Ciego"),
            (self.user.navegando, "Navegando"),
            (self.user.montando, "Montando"),
            (self.user.pausa, "Juego en pausa"),
            (self.usando_skill != 0, "Elegí el objetivo con el mouse"),
        ];
        for (on, t) in estados {
            if on {
                self.ui.texto_contorno(
                    t,
                    vista.x + 6.0,
                    y,
                    13.0,
                    Color::from_rgba(255, 220, 120, 255),
                    true,
                );
                y += 16.0;
            }
        }
        if let Some(t) = self.renglon_habilidad() {
            self.ui.texto_contorno(&t, vista.x + 6.0, y, 13.0, Color::from_rgba(255, 220, 120, 255), true);
        }
        if !self.user.muerto() && !self.user.combate && get_time() < self.aviso_combate {
            let t = format!(
                "No estás en modo combate: apretá {} para poder atacar.",
                crate::teclas::nombre_visible(&self.cfg.teclas.modo_combate)
            );
            self.ui.texto_contorno(
                &t,
                vista.x + 6.0,
                vista.y + vista.h - 22.0,
                13.0,
                Color::from_rgba(255, 200, 90, 255),
                true,
            );
        }
        if self.user.muerto() {
            self.ui.texto_contorno(
                if self.battle.activo {
                    "Estás muerto. En unos segundos volvés solo a la base, con todas tus cosas."
                } else {
                    "Estás muerto. Hacé doble clic en un sacerdote para resucitar (o usá la runa)."
                },
                vista.x + 6.0,
                vista.y + vista.h - 22.0,
                13.0,
                Color::from_rgba(255, 120, 120, 255),
                true,
            );
        }
        // Objeto bajo el mouse.
        if vista.contiene(self.ui.mouse) && self.v.cartel.is_none() {
            let (tx, ty) = self
                .mundo
                .baldosa_en(self.ui.mouse.x - vista.x, self.ui.mouse.y - vista.y);
            if let Some(o) = self.mundo.b(tx, ty).and_then(|b| b.obj.as_ref()) {
                if !o.nombre.is_empty() {
                    self.ui.ayuda = Some(o.nombre.clone());
                }
            }
        }
        crate::perfil::sumar(crate::perfil::Fase::Mundo, t_mundo);
    }

    /// Elige la solapa de la consola y la recuerda para la próxima vez.
    pub fn elegir_solapa_consola(&mut self, f: Option<Canal>) {
        self.consola_scroll = 0;
        if self.cfg.consola.filtro() != f {
            self.cfg.consola.elegir_solapa(f);
            self.guardar_config();
        }
    }

    /// ¿El personaje es del staff?
    pub fn soy_gm(&self) -> bool {
        self.mundo.personajes.get(&self.mundo.user_char).is_some_and(|p| mundo::es_staff(p.privilegios))
    }

    /// Dónde se escribe. El de los GM, con un personaje común, es hablar normal.
    pub fn canal_elegido(&self) -> crate::mensajes::Destino {
        use crate::mensajes::Destino;
        let d = self.cfg.consola.escribir;
        if d == Destino::Gm && !self.soy_gm() { Destino::Normal } else { d }
    }

    /// C-239: el canal donde se escribe. Un clic abre la lista (para arriba o para abajo).
    pub fn selector_de_canal(&mut self, a: R, para_arriba: bool) {
        use crate::mensajes::Destino;
        let gm = self.soy_gm();
        let d = self.canal_elegido();
        let mut elegido = None;
        let fondo = |app: &mut App, b: R, encima: bool| {
            app.ui.rect(b, if encima { Color::new(0.30, 0.25, 0.14, 0.98) } else { Color::new(0.08, 0.07, 0.05, 0.96) });
        };
        let encima = a.contiene(self.ui.mouse);
        fondo(self, a, encima);
        self.ui.borde(a, d.color());
        self.ui.texto_caja(d.nombre(), r(a.x + 5.0, a.y, a.w - 16.0, a.h), ui::Alin::Izq, 11.0, d.color(), true, ui::Trazo::Sombra);
        // La flechita, dibujada: la letra del juego no la tiene.
        let (cx, cy) = (a.x + a.w - 8.0, a.y + a.h / 2.0);
        let s = if para_arriba { -1.0 } else { 1.0 };
        for (k, w) in [7.0, 5.0, 3.0, 1.0].into_iter().enumerate() {
            self.ui.rect(r(cx - w / 2.0, cy - 0.5 + (k as f32 - 1.5) * s, w, 1.0), d.color());
        }
        if encima && !self.v.menu_destino {
            self.ui.ayuda = Some(format!("Dónde escribís: {}. {} Tab pasa al siguiente.", d.nombre(), d.ayuda()));
        }
        if self.boton_fondo(a) {
            self.v.menu_destino = !self.v.menu_destino;
        }
        if self.v.menu_destino {
            const ALTO: f32 = 17.0;
            let canales = Destino::lista(gm);
            let alto = ALTO * canales.len() as f32 + 2.0;
            let l = r(a.x, if para_arriba { a.y - alto - 1.0 } else { a.y + a.h + 1.0 }, a.w.max(74.0), alto);
            // No va a `zonas`: es parte del HUD y se taparía a sí misma, así que nunca le llegaba el clic (C-291).
            if l.contiene(self.ui.mouse) {
                (self.ui.click_der, self.ui.rueda) = (false, 0.0);
            }
            self.ui.rect(l, Color::new(0.08, 0.07, 0.05, 0.98));
            for (i, &x) in canales.iter().enumerate() {
                let f = r(l.x + 1.0, l.y + 1.0 + i as f32 * ALTO, l.w - 2.0, ALTO);
                if f.contiene(self.ui.mouse) || x == d {
                    fondo(self, f, true);
                }
                self.ui.texto_caja(x.nombre(), r(f.x + 5.0, f.y, f.w - 6.0, f.h), ui::Alin::Izq, 11.0, x.color(), x == d, ui::Trazo::Sombra);
                if f.contiene(self.ui.mouse) {
                    self.ui.ayuda = Some(x.ayuda().into());
                }
                if self.boton_fondo(f) {
                    elegido = Some(x);
                }
            }
            self.ui.borde(l, Color::from_rgba(150, 120, 60, 255));
            if self.ui.click && !self.ui.click_usado {
                self.v.menu_destino = false;
            }
        }
        if self.escribiendo && self.ui.tab {
            self.ui.tab = false;
            let atras = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
            elegido = Some(d.otro(atras, gm));
        }
        if let Some(x) = elegido {
            self.v.menu_destino = false;
            if x != d {
                self.cfg.consola.escribir = x;
                self.guardar_config();
            }
        }
    }

    /// Consola (`RecChat`): `filtro` elige el canal (`None` = todos).
    pub fn dibujar_consola(&mut self, a: R, tam: f32, alto: f32, filtro: Option<Canal>) {
        let clasica = self.cfg.clasica();
        if clasica {
            self.ui.rect(a, BLACK);
        } else {
            self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.75));
            self.ui.borde(a, ui::C_BORDE_OSCURO);
        }
        let visibles = ((a.h - 6.0) / alto) as usize;
        // Partir las líneas al ancho de la consola (desde las más nuevas).
        let mut filas: Vec<(String, Color, bool)> = Vec::new();
        let necesarias = visibles + self.consola_scroll;
        for l in self.consola.iter().rev() {
            if let Some(f) = filtro {
                if !l.se_ve_en(f) {
                    continue;
                }
            }
            if !self.cfg.consola.muestra(l.tipo) {
                continue;
            }
            let texto = crate::mensajes::con_cuenta(&l.texto, l.veces);
            let partes = self.ui.envolver_ex(&texto, a.w - 14.0, tam, l.negrita);
            for p in partes.into_iter().rev() {
                filras_push(&mut filas, p, l.color, l.negrita);
            }
            if filas.len() > necesarias {
                break;
            }
        }
        let max_scroll = filas.len().saturating_sub(visibles);
        self.consola_scroll = self.consola_scroll.min(max_scroll);
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            if self.ui.rueda > 0.0 {
                self.consola_scroll = (self.consola_scroll + 2).min(max_scroll);
            } else {
                self.consola_scroll = self.consola_scroll.saturating_sub(2);
            }
        }
        let desde = self.consola_scroll.min(filas.len());
        // La clásica se llena desde arriba, como el `RichTextBox` del viejo.
        let mostradas = filas.len().saturating_sub(desde).min(visibles);
        for (k, (t, c, b)) in filas.iter().skip(desde).take(visibles).enumerate() {
            let y = if clasica {
                a.y + 3.0 + (mostradas - 1 - k) as f32 * alto
            } else {
                a.y + a.h - 4.0 - (k + 1) as f32 * alto
            };
            self.ui
                .texto_ex(t, a.x + if clasica { 3.0 } else { 6.0 }, y, tam, *c, *b);
        }
        if self.consola_scroll > 0 && !clasica {
            self.ui.texto_ex(
                "▼ más nuevos (rueda del mouse)",
                a.x + a.w - 190.0,
                a.y + a.h - 15.0,
                11.0,
                ui::C_TITULO,
                false,
            );
        }
        if clasica {
            if filas.is_empty() {
                // Solapa sin nada todavía (Combate o Global al entrar): que no parezca rota.
                let t = match filtro {
                    Some(Canal::Combate) => "Acá aparecen los golpes, hechizos y daños.",
                    Some(Canal::Global) => "Acá aparece el chat global. Con esta solapa elegida, lo que escribís va al global.",
                    Some(Canal::Clan) => "Acá aparece el chat de tu clan. Con esta solapa elegida, lo que escribís lo lee tu clan.",
                    Some(Canal::Grupo) => "Acá aparece el chat de tu grupo. Con esta solapa elegida, lo que escribís lo lee tu grupo.",
                    Some(Canal::Faccion) => "Acá aparece el chat de tu ejército. Con esta solapa elegida, lo que escribís lo leen los alistados.",
                    _ => "",
                };
                self.ui.texto_ex(
                    t,
                    a.x + 3.0,
                    a.y + 3.0,
                    tam,
                    Color::new(0.55, 0.55, 0.55, 1.0),
                    false,
                );
            }
            if self.consola_scroll > 0 {
                // Leyendo mensajes viejos: aviso abajo a la derecha (rueda para volver).
                let t = "▼ hay mensajes más nuevos";
                let w = self.ui.ancho_texto_ex(t, 10.0, true);
                let b = r(a.x + a.w - w - 10.0, a.y + a.h - 15.0, w + 8.0, 13.0);
                self.ui.rect(b, Color::new(0.0, 0.0, 0.3, 0.85));
                self.ui.texto_ex(
                    t,
                    b.x + 4.0,
                    b.y + 1.0,
                    10.0,
                    Color::new(1.0, 0.9, 0.6, 1.0),
                    true,
                );
                if b.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                    self.ui.click_usado = true;
                    self.consola_scroll = 0;
                }
            }
        }
    }

    pub fn dibujar_chat(&mut self, a: R) {
        let clasica = self.cfg.clasica();
        if self.escribiendo && self.ui.foco.is_some_and(|f| f != ui::id("chat")) {
            // Se hizo click en otro campo (por ejemplo, una cantidad): el chat suelta el teclado.
            self.escribiendo = false;
        }
        // El selector va pegado a la izquierda de donde se escribe.
        let (sel, a) = (r(a.x, a.y, 66.0, a.h), r(a.x + 67.0, a.y, a.w - 67.0, a.h));
        if self.escribiendo || !clasica {
            self.selector_de_canal(sel, !clasica);
        }
        if self.escribiendo {
            let mut t = std::mem::take(&mut self.texto_chat);
            self.ui.foco = Some(ui::id("chat"));
            if clasica {
                // `SendTxt`: caja negra con letras blancas.
                self.ui.rect(a, BLACK);
                self.ui.borde(a, Color::from_rgba(128, 128, 128, 255));
            }
            let enter = self.ui.campo(
                "chat",
                a,
                &mut t,
                OpcCampo {
                    clave: false,
                    max: 160,
                    solo_numeros: false,
                },
            );
            // Historial con flechas.
            if is_key_pressed(KeyCode::Up) && !self.historial.is_empty() {
                self.historial_i = self.historial_i.saturating_sub(1);
                t = self.historial[self.historial_i].clone();
            }
            if is_key_pressed(KeyCode::Down) && !self.historial.is_empty() {
                self.historial_i = (self.historial_i + 1).min(self.historial.len());
                t = self
                    .historial
                    .get(self.historial_i)
                    .cloned()
                    .unwrap_or_default();
            }
            if enter {
                let linea = std::mem::take(&mut t);
                self.escribiendo = false;
                self.chat_cerrado = true;
                self.ui.foco = None;
                if !linea.trim().is_empty() {
                    self.historial.push(linea.clone());
                    if self.historial.len() > 50 {
                        self.historial.remove(0);
                    }
                    self.historial_i = self.historial.len();
                    // Al hablar se vuelve a lo último de la consola (si se estaba leyendo atrás).
                    self.consola_scroll = 0;
                    self.comando(&linea);
                }
            } else if self.ui.escape {
                t.clear();
                self.escribiendo = false;
                self.chat_cerrado = true;
                self.ui.foco = None;
                self.ui.escape = false;
            }
            self.texto_chat = t;
        } else if !clasica {
            self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.5));
            self.ui.borde(a, ui::C_BORDE_OSCURO);
            self.ui.texto(
                "Apretá Enter para hablar.   \\nick mensaje: privado   /comando",
                a.x + 6.0,
                a.y + 5.0,
                12.0,
                ui::C_GRIS,
            );
            if self.ui.click && a.contiene(self.ui.mouse) {
                self.ui.click_usado = true;
                self.escribiendo = true;
                self.ui.foco = Some(ui::id("chat"));
            }
        }
    }

    fn dibujar_estado(&mut self) {
        let y = 568.0;
        let m = format!(
            "{} (mapa {})  X:{} Y:{}",
            self.mundo.nombre_mapa, self.mundo.mapa, self.mundo.user_x, self.mundo.user_y
        );
        self.ui.texto(&m, 10.0, y, 12.0, ui::C_TEXTO);
        let ping = match self.ping_ms {
            Some(p) => format!("Ping: {p} ms"),
            None => "Ping: …".into(),
        };
        let col = match self.ping_ms {
            Some(p) if p < 120 => Color::from_rgba(120, 230, 120, 255),
            Some(p) if p < 300 => Color::from_rgba(240, 210, 90, 255),
            Some(_) => Color::from_rgba(255, 110, 110, 255),
            None => ui::C_GRIS,
        };
        self.ui.texto(&ping, 10.0, y + 16.0, 12.0, col);
        if self.mostrar_fps {
            self.ui.texto(
                &format!("FPS: {:.0}", self.fps_suave),
                110.0,
                y + 16.0,
                12.0,
                ui::C_TEXTO,
            );
        }
        // Indicadores (clickeables).
        let mut x = 300.0;
        let ind = [
            ("Seguro", self.user.seguro, 0),
            ("Resu", self.user.seguro_resu, 1),
            ("Combate", self.user.combate, 2),
        ];
        for (t, on, k) in ind {
            let a = r(x, y, 78.0, 26.0);
            let c = if on {
                Color::from_rgba(60, 140, 60, 255)
            } else {
                Color::from_rgba(120, 40, 40, 255)
            };
            self.ui.rect(a, c);
            self.ui.borde(a, ui::C_BORDE_OSCURO);
            self.ui
                .texto_centrado(t, a.x + a.w / 2.0, a.y + 6.0, 12.0, WHITE);
            let t = &self.cfg.teclas;
            let (que, tecla) = match k {
                0 => ("Seguro: impide atacar ciudadanos sin querer", &t.seguro),
                1 => ("Seguro de resurrección", &t.seguro_resurreccion),
                _ => ("Modo combate", &t.modo_combate),
            };
            let ayuda = format!("{que} (tecla {})", crate::teclas::nombre_visible(tecla));
            self.ui.ayuda_si(a, &ayuda);
            if self.ui.click && a.contiene(self.ui.mouse) && !self.ui.click_usado {
                self.ui.click_usado = true;
                match k {
                    0 => self.enviar(C::SafeToggle),
                    1 => self.enviar(C::ResuscitationSafeToggle),
                    _ => {
                        self.user.combate = !self.user.combate;
                        self.enviar(C::CombatModeToggle);
                    }
                }
            }
            x += 84.0;
        }
        // Filtro de consola.
        let mut fx = CONSOLA.x + CONSOLA.w - 7.0 * 52.0 - 2.0;
        for (f, t) in crate::mensajes::SOLAPAS {
            let a = r(fx, CONSOLA.y + 2.0, 50.0, 14.0);
            let sel = self.cfg.consola.filtro() == f;
            self.ui.rect(
                a,
                if sel {
                    Color::from_rgba(90, 66, 30, 230)
                } else {
                    Color::from_rgba(30, 24, 16, 200)
                },
            );
            self.ui.texto_centrado(
                t,
                a.x + a.w / 2.0,
                a.y + 1.0,
                10.0,
                if sel { ui::C_TITULO } else { ui::C_GRIS },
            );
            if self.ui.click && a.contiene(self.ui.mouse) && !self.ui.click_usado {
                self.ui.click_usado = true;
                self.elegir_solapa_consola(f);
            }
            fx += 52.0;
        }
    }

    fn dibujar_panel(&mut self) {
        let x0 = PANEL_X + 6.0;
        // Nombre, nivel y experiencia.
        let nombre = self.user.nombre.clone();
        self.ui.texto_ex(&nombre, x0, 6.0, 16.0, ui::C_TITULO, true);
        self.ui.texto(
            &format!("Nivel {}", self.user.nivel),
            x0,
            28.0,
            13.0,
            ui::C_TEXTO,
        );
        let (exp, elu) = (self.user.exp, self.user.elu);
        let texto_exp = if elu != 0 {
            if r(x0, 44.0, 220.0, 13.0).contiene(self.ui.mouse) {
                format!("{exp}/{elu}")
            } else {
                format!("{:.2}%", exp as f64 * 100.0 / elu as f64)
            }
        } else {
            "¡Nivel máximo!".into()
        };
        self.ui.barra(
            r(x0, 44.0, 220.0, 13.0),
            exp as f32,
            elu.max(1) as f32,
            Color::from_rgba(200, 170, 40, 255),
            &texto_exp,
        );

        // Pestañas.
        for (i, t) in ["Inventario", "Hechizos"].iter().enumerate() {
            let a = r(x0 + i as f32 * 111.0, 62.0, 109.0, 22.0);
            let sel = self.pestana_inv == i;
            self.ui.rect(
                a,
                if sel {
                    Color::from_rgba(90, 66, 30, 255)
                } else {
                    Color::from_rgba(40, 32, 22, 255)
                },
            );
            self.ui.borde(a, ui::C_BORDE_OSCURO);
            self.ui.texto_centrado(
                t,
                a.x + a.w / 2.0,
                a.y + 4.0,
                13.0,
                if sel { ui::C_TITULO } else { ui::C_TEXTO },
            );
            if self.ui.click && a.contiene(self.ui.mouse) && !self.ui.click_usado {
                self.ui.click_usado = true;
                self.pestana_inv = i;
            }
        }
        if self.pestana_inv == 0 {
            self.dibujar_inventario();
        } else {
            self.dibujar_hechizos();
        }

        // Barras.
        let u = self.user.clone();
        let barras = [
            (
                "Vida",
                u.min_hp as f32,
                u.max_hp as f32,
                Color::from_rgba(190, 30, 30, 255),
            ),
            (
                "Maná",
                u.min_man as f32,
                u.max_man as f32,
                Color::from_rgba(40, 80, 200, 255),
            ),
            (
                "Energía",
                u.min_sta as f32,
                u.max_sta as f32,
                Color::from_rgba(200, 180, 30, 255),
            ),
            (
                "Hambre",
                u.min_ham as f32,
                u.max_ham as f32,
                Color::from_rgba(190, 110, 40, 255),
            ),
            (
                "Sed",
                u.min_agu as f32,
                u.max_agu as f32,
                Color::from_rgba(40, 160, 200, 255),
            ),
        ];
        for (i, (n, v, m, c)) in barras.iter().enumerate() {
            let y = 322.0 + i as f32 * 20.0;
            let t = if *m > 0.0 {
                format!("{n}: {}/{}", *v as i32, *m as i32)
            } else {
                format!("{n}: -")
            };
            self.ui.barra(r(x0, y, 220.0, 16.0), *v, *m, *c, &t);
        }
        let oro = u.oro;
        self.ui.texto_ex(
            &format!("{}: {oro}", self.battle.moneda()),
            x0,
            424.0,
            13.0,
            Color::from_rgba(255, 215, 80, 255),
            true,
        );
        let zona_oro = r(x0 - 2.0, 420.0, 110.0, 20.0);
        if !self.battle.activo {
            self.ui.ayuda_si(zona_oro, "Click para tirar oro al piso");
        }
        if oro > 0 && !self.battle.activo && self.zona(zona_oro) {
            self.v.cantidad = Some((Cantidad::TirarOro, oro.to_string()));
        }
        let fc = |v: u8| {
            if v >= 35 {
                Color::from_rgba(192, 64, 0, 255)
            } else {
                WHITE
            }
        };
        if u.fuerza > 0 {
            self.ui.texto(
                &format!("Fue {}", u.fuerza),
                x0 + 120.0,
                424.0,
                12.0,
                fc(u.fuerza),
            );
            self.ui.texto(
                &format!("Agi {}", u.agilidad),
                x0 + 170.0,
                424.0,
                12.0,
                fc(u.agilidad),
            );
        }

        // Botones.
        let bx = 674.0;
        let botones = [
            "Estadísticas",
            "Clanes",
            "Party",
            "Mapa",
            "Opciones",
            "Salir",
        ];
        for (i, &t) in botones.iter().enumerate() {
            let mut t = t;
            let mut a = r(bx, 446.0 + i as f32 * 25.0, 118.0, 22.0);
            // C-248: la Tienda Legión, al lado de las estadísticas (en el battle no hay).
            if i == 0 && !self.battle.activo {
                (a.w, t) = (57.0, "Stats");
                self.ui.ayuda_si(a, "Estadísticas y habilidades");
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                self.ui.ayuda_si(b, "Tienda Legión: aspectos y comodidades por créditos (/TIENDA)");
                if self.ui.boton(b, "Tienda") {
                    self.comando_extra("TIENDA");
                }
            }
            // D-205: Party y Amigos comparten la fila.
            if i == 2 {
                a.w = 57.0;
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                self.ui
                    .ayuda_si(b, "Tus amigos: quién está conectado y dónde (/AMIGOS)");
                if self.ui.boton(b, "Amigos") && self.v.amigos.take().is_none() {
                    self.abrir_amigos();
                }
            }
            // C-224: en el battle, los lugares de Clanes, Torneo, Misiones y Familiar son para
            // lo suyo.
            if self.battle.activo && [1, 3, 4].contains(&i) {
                a.w = 57.0;
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                let (t2, ayuda, cmd) = match i {
                    1 => ("Partidas", "Arenas de 1 y de 2, batallas por equipos y el Coliseo de novatos (/COLA)", "COLA"),
                    3 => ("Coliseo", "Ir a pelear al Coliseo (/BATALLA)", "BATALLA"),
                    _ => ("Base", "Volver a la base (/BASE)", "BASE"),
                };
                self.ui.ayuda_si(b, ayuda);
                if self.ui.boton(b, t2) {
                    if i == 1 {
                        self.abrir_cola();
                    } else {
                        self.comando_extra(cmd);
                    }
                }
                if i == 1 {
                    self.ui.ayuda_si(a, "Los mejores por muertes, K/D, racha, curación y monedas (/RANKING)");
                    if self.ui.boton(a, "Ranking") {
                        self.abrir_ranking();
                    }
                    continue;
                }
            }
            // D-191 / D-195: Clanes y Torneo, Mapa y Misiones comparten la fila.
            if !self.battle.activo && (i == 1 || i == 3) {
                a.w = 57.0;
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                let (t2, ayuda, cmd) = if i == 1 {
                    (
                        "Torneo",
                        "Torneo 1 contra 1: estado e inscripción (/TORNEO, /PARTICIPAR)",
                        "TORNEO",
                    )
                } else {
                    ("Misiones", "Diario de misiones (/QUEST). Los gobernadores ofrecen trabajo con doble clic.", "QUEST")
                };
                self.ui.ayuda_si(b, ayuda);
                if self.ui.boton(b, t2) {
                    if cmd == "QUEST" && self.v.quests.take().is_some() {
                        // Segundo clic: cierra el diario.
                    } else {
                        self.comando_extra(cmd);
                    }
                }
            }
            // C-197: Opciones y Familiar comparten la fila.
            if !self.battle.activo && i == 4 {
                a.w = 57.0;
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                self.ui.ayuda_si(
                    b,
                    "Tu familiar: nivel, vida, habilidades e invocar (/FAMILIAR)",
                );
                if self.ui.boton(b, "Familiar") && self.v.familiar.take().is_none() {
                    self.abrir_familiar();
                }
            }
            // C-199: Salir y la guía de la clase comparten la fila.
            if i == 5 {
                a.w = 57.0;
                let b = r(bx + 61.0, a.y, 57.0, 22.0);
                let ayuda = if self.battle.activo {
                    "Guía del Battle: cómo se juega y qué equipo puede comprar tu clase"
                } else {
                    "Guía de mi clase: qué equipo y hechizos comprar en cada nivel, dónde y a qué precio"
                };
                self.ui.ayuda_si(b, ayuda);
                if self.ui.boton(b, "Guía") {
                    self.abrir_guia();
                }
            }
            if self.ui.boton(a, t) {
                match i {
                    0 => {
                        self.enviar(C::RequestEstadisticas);
                        self.v.estadisticas = true;
                    }
                    1 => self.enviar(C::RequestGuildLeaderInfo),
                    2 => self.v.party = !self.v.party,
                    3 => {
                        self.v.mapa = !self.v.mapa;
                        self.v.mapa_capa = 2;
                    }
                    4 => self.abrir_opciones(),
                    _ => self.v.confirmar_salir = true,
                }
            }
        }
    }

    fn dibujar_inventario(&mut self) {
        // D-439: con las ranuras de equipo, la grilla deja lugar abajo para la fila de ranuras.
        let a = if self.con_equipo {
            r(INV.x, INV.y - 2.0, INV.w, 174.0)
        } else {
            INV
        };
        self.ui.rect(
            r(INV.x - 2.0, INV.y - 2.0, INV.w + 4.0, INV.h + 4.0),
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        if self.con_equipo {
            let celdas = crate::equipo::ranuras_en_fila(r(INV.x, INV.y + 175.0, INV.w, 26.0), 3.0);
            self.dibujar_ranuras(&celdas);
        }
        let mut doble_uso = false;
        let mut equipar = false;
        // D-439: 5×5 de 40, o 6×6 de 33 con el inventario nuevo.
        let cols = crate::equipo::columnas(self.inv.len());
        let chica = cols > 5;
        for i in 0..self.inv.len() {
            let c = crate::equipo::celda(a, cols, i);
            self.ui.borde(c, Color::from_rgba(60, 50, 36, 255));
            self.destino_arrastre(c, crate::arrastre::Destino::Inventario(i));
            self.marca_destino(c);
            let it = self.inv[i].clone();
            if self.inv_sel == Some(i) {
                self.ui
                    .rect(r(c.x + 1.0, c.y + 1.0, c.w - 2.0, c.h - 2.0), ui::C_SELEC);
            }
            if !it.vacio() {
                let col = if it.puede_usar {
                    WHITE
                } else {
                    Color::from_rgba(255, 110, 110, 255)
                };
                let lado = (c.w - 2.0).min(32.0);
                let m = ((c.w - lado) / 2.0).floor();
                self.grh_ui(it.grh as i32, c.x + m, c.y + m, lado, lado, col);
                self.ui.texto_contorno(
                    &it.cantidad.to_string(),
                    c.x + 2.0,
                    c.y + 1.0,
                    if chica { 9.0 } else { 10.0 },
                    WHITE,
                    false,
                );
                if it.equipado {
                    self.ui.texto_contorno(
                        "+",
                        c.x + c.w - 9.0,
                        c.y + c.h - 14.0,
                        13.0,
                        Color::from_rgba(255, 230, 0, 255),
                        true,
                    );
                }
                if c.contiene(self.ui.mouse) {
                    let mut ayuda = format!("{} ({})", it.nombre, it.cantidad);
                    if it.max_hit > 0 {
                        ayuda += &format!("  Golpe {}/{}", it.min_hit, it.max_hit);
                    }
                    if it.def > 0 {
                        ayuda += &format!("  Defensa {}", it.def);
                    }
                    if !it.puede_usar {
                        ayuda += "  (no lo podés usar)";
                    }
                    self.ui.ayuda = Some(ayuda);
                }
            }
            self.tutorial_en_casilla(c, &it);
            if c.contiene(self.ui.mouse) && !self.ui.click_usado {
                if self.ui.click {
                    self.ui.click_usado = true;
                    if self.ui.doble_click && self.inv_sel == Some(i) {
                        doble_uso = true;
                    }
                    // C-198: arrastrar para acomodar.
                    self.empezar_arrastre_objeto(crate::arrastre::Origen::Inventario(i));
                    self.inv_sel = Some(i);
                    self.ranura_sel = None;
                } else if self.ui.click_der {
                    self.ui.click_usado = true;
                    self.inv_sel = Some(i);
                    self.ranura_sel = None;
                    equipar = true;
                }
            }
        }
        if doble_uso {
            self.doble_click_inventario();
        }
        if equipar {
            self.equipar_item();
        }
        // Debajo de la fila de ranuras, si está.
        let y = a.y + a.h + if self.con_equipo { 32.0 } else { 4.0 };
        if self.ui.boton(r(a.x, y, 64.0, 22.0), "Usar") {
            self.usar_item(false);
        }
        if self.ui.boton(r(a.x + 68.0, y, 64.0, 22.0), "Equipar") {
            self.equipar_item();
        }
        if self.ui.boton(r(a.x + 136.0, y, 64.0, 22.0), "Tirar") {
            self.tirar_item();
        }
    }

    fn dibujar_hechizos(&mut self) {
        let a = r(566.0, 88.0, 220.0, 204.0);
        let libro = self.hechizos.clone();
        let items: Vec<String> = libro
            .iter()
            .enumerate()
            .map(|(i, (n, s))| match self.espera_habilidad(*n) {
                _ if *n == 0 => "(Nada)".to_string(),
                Some(falta) => format!("{}. {s} ({} s)", i + 1, falta.ceil()),
                None => format!("{}. {s}", i + 1),
            })
            .collect();
        let mut scroll = self.hech_scroll;
        if let Some((i, doble)) = self.ui.lista(a, &items, self.hech_sel, &mut scroll, 17.0) {
            self.hech_sel = Some(i);
            if doble {
                self.lanzar_hechizo();
            }
        }
        self.hech_scroll = scroll;
        // D-460: clic derecho en la lista = olvidar el elegido (pregunta antes).
        if self.ui.click_der && a.contiene(self.ui.mouse) && self.hech_sel.is_some() {
            self.ui.click_der = false;
            self.olvidar_hechizo_elegido();
        }
        let y = a.y + a.h + 4.0;
        if self.ui.boton(r(a.x, y, 80.0, 22.0), "Lanzar") {
            self.lanzar_hechizo();
        }
        if self.ui.boton(r(a.x + 84.0, y, 60.0, 22.0), "Info") {
            self.info_hechizo();
        }
        if self.ui.boton(r(a.x + 148.0, y, 34.0, 22.0), "▲") {
            if let Some(s) = self.hech_sel.filter(|&s| s > 0) {
                self.mover_hechizo(s, true);
            }
        }
        if self.ui.boton(r(a.x + 186.0, y, 34.0, 22.0), "▼") {
            if let Some(s) = self.hech_sel.filter(|&s| s + 1 < MAX_HECHIZOS) {
                self.mover_hechizo(s, false);
            }
        }
    }

    fn dibujar_minimapa(&mut self) {
        self.dibujar_minimapa_en(MINIMAPA, true);
    }

    /// Minimapa (`Minimap`, 100×100: un píxel por baldosa) con la posición propia (`UserP`).
    pub fn dibujar_minimapa_en(&mut self, a: R, coordenadas: bool) {
        let tex = match &self.ultimo_minimapa {
            Some((m, t)) if *m == self.mundo.mapa => t.clone(),
            _ => {
                let mut img = Image::gen_image_color(100, 100, BLACK);
                for y in 1..=100 {
                    for x in 1..=100 {
                        let Some(b) = self.mundo.b(x, y) else {
                            continue;
                        };
                        for k in [0usize, 1, 3] {
                            let g = b.capa[k].grh;
                            if g > 0 {
                                let c = self
                                    .r
                                    .graficos
                                    .minimapa
                                    .get(g as usize)
                                    .copied()
                                    .unwrap_or(0);
                                if c != 0 || k == 0 {
                                    let col = Color::from_rgba(
                                        (c & 0xFF) as u8,
                                        ((c >> 8) & 0xFF) as u8,
                                        ((c >> 16) & 0xFF) as u8,
                                        255,
                                    );
                                    img.set_pixel(x as u32 - 1, y as u32 - 1, col);
                                }
                            }
                        }
                    }
                }
                let t = crate::recursos::textura_rgba(img.width, img.height, &img.bytes);
                t.set_filter(FilterMode::Nearest);
                self.ultimo_minimapa = Some((self.mundo.mapa, t.clone()));
                t
            }
        };
        self.ui.imagen(&tex, a, WHITE);
        if !self.cfg.clasica() {
            self.ui.borde(a, ui::C_BORDE_OSCURO);
        }
        let (ux, uy) = (self.mundo.user_x as f32, self.mundo.user_y as f32);
        // Los compañeros de party en este mapa (verde, con borde para que se vean sobre el pasto).
        let mut ayuda_party = None;
        for m in self
            .mundo
            .party
            .iter()
            .filter(|m| m.mapa == self.mundo.mapa)
        {
            let (mx, my) = (a.x + m.x as f32 - 3.0, a.y + m.y as f32 - 3.0);
            self.ui.rect(r(mx, my, 5.0, 5.0), BLACK);
            self.ui.rect(r(mx + 1.0, my + 1.0, 3.0, 3.0), COLOR_PARTY);
            if r(mx - 2.0, my - 2.0, 9.0, 9.0).contiene(self.ui.mouse) {
                ayuda_party = Some(format!("{} (grupo) — {}, {}", m.nombre, m.x, m.y));
            }
        }
        self.objetivo_en_minimapa(a.x, a.y);
        self.tutorial_en_minimapa(a.x, a.y);
        self.ui.rect(
            r(a.x + ux - 2.0, a.y + uy - 2.0, 3.0, 3.0),
            Color::from_rgba(255, 40, 40, 255),
        );
        self.ui
            .ayuda_si(a, "Minimapa (click para ver el mapa del mundo)");
        if let Some(t) = ayuda_party {
            self.ui.ayuda_si(a, &t);
        }
        if self.ui.click && a.contiene(self.ui.mouse) && !self.ui.click_usado {
            self.ui.click_usado = true;
            self.v.mapa = true;
            self.v.mapa_capa = 2;
        }
        if coordenadas {
            self.ui.texto(
                &format!("{}, {}", self.mundo.user_x, self.mundo.user_y),
                a.x,
                a.y + a.h + 2.0,
                11.0,
                ui::C_GRIS,
            );
        }
    }
}

/// Color de los compañeros de party en el minimapa y en el mapa del mundo.
pub const COLOR_PARTY: Color = Color::new(0.30, 0.95, 0.35, 1.0);

fn es_wasd(k: KeyCode) -> bool {
    matches!(k, KeyCode::W | KeyCode::A | KeyCode::S | KeyCode::D)
}

fn filras_push(filas: &mut Vec<(String, Color, bool)>, t: String, c: Color, b: bool) {
    filas.push((t, c, b));
}
