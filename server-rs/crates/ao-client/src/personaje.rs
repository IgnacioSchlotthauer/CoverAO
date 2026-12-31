//! Crear personaje y Estadísticas con el panel oscuro (P-128): la distribución de siempre (la de
//! `frmCrearPersonaje` y `frmEstadisticas`), dibujada con las tablas de madera y el marco dorado de
//! los diálogos en vez de las imágenes de `Interfaces/`. Las skills y los atributos recomendados para
//! la clase y la raza llevan un rombo dorado y dicen por qué al pasar el mouse (P-129).

use crate::app::{nombre_clase, nombre_raza, App, Pantalla, ATRIBUTOS, CLASES, NOMBRE_JUEGO, NUM_SKILLS, RAZAS, SKILLS};
use crate::datos_juego::miles;
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::pantallas::{cuerpo_inicial, mod_raza, HOGARES};
use crate::recomendadas::{self, Recomendada};
use crate::ui::{self, r, Alin, OpcCampo, Trazo, R};
use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

const VERDE: Color = Color::new(0.55, 0.92, 0.50, 1.0);
const ROJO: Color = Color::new(1.0, 0.50, 0.44, 1.0);

// Crear personaje: los paneles.
const P_NOMBRE: R = r(16.0, 12.0, 544.0, 88.0);
const P_CARACTERISTICAS: R = r(16.0, 108.0, 184.0, 232.0);
const P_ATRIBUTOS: R = r(16.0, 348.0, 184.0, 184.0);
const P_SKILLS: R = r(208.0, 108.0, 352.0, 424.0);
const P_MASCOTA: R = r(568.0, 12.0, 216.0, 188.0);
const P_CIUDAD: R = r(568.0, 208.0, 216.0, 70.0);
const P_VISTA: R = r(568.0, 286.0, 216.0, 246.0);
const P_ABAJO: R = r(16.0, 540.0, 768.0, 48.0);

/// Fila de una skill al crear: `(renglón, menos, número, más)`.
fn fila_crear(i: usize) -> (R, R, R, R) {
    let (col, fila) = (i / 14, i % 14);
    // Los nombres de la primera columna son más largos.
    let (x, w) = [(12.0, 180.0), (200.0, 140.0)][col];
    let f = r(P_SKILLS.x + x, P_SKILLS.y + 44.0 + fila as f32 * 22.0, w, 20.0);
    let mas = r(f.x + f.w - 18.0, f.y + 2.0, 18.0, 16.0);
    let num = r(mas.x - 24.0, f.y + 2.0, 22.0, 16.0);
    let menos = r(num.x - 18.0, f.y + 2.0, 16.0, 16.0);
    (f, menos, num, mas)
}

/// Ventana de Estadísticas y sus recuadros (relativos a la pantalla).
const V_EST: R = r(136.0, 36.0, 528.0, 528.0);
const E_ATRIBUTOS: R = r(150.0, 80.0, 158.0, 132.0);
const E_CARACTERISTICAS: R = r(150.0, 220.0, 158.0, 114.0);
const E_REPUTACION: R = r(150.0, 342.0, 158.0, 208.0);
const E_SKILLS: R = r(316.0, 80.0, 334.0, 368.0);
const E_ESTADISTICAS: R = r(316.0, 456.0, 334.0, 94.0);

/// Fila de una skill en Estadísticas.
fn fila_est(i: usize) -> (R, R, R, R) {
    let (col, fila) = (i / 14, i % 14);
    let (x, w) = [(8.0, 178.0), (191.0, 135.0)][col];
    let f = r(E_SKILLS.x + x, E_SKILLS.y + 30.0 + fila as f32 * 21.0, w, 19.0);
    let mas = r(f.x + f.w - 18.0, f.y + 1.5, 18.0, 16.0);
    let num = r(mas.x - 26.0, f.y + 1.5, 24.0, 16.0);
    let menos = r(num.x - 18.0, f.y + 1.5, 16.0, 16.0);
    (f, menos, num, mas)
}

/// "Guerrero", si es una de las cabezas nuevas (C-280).
pub(crate) fn nombre_de_cabeza(cabeza: i16) -> Option<String> {
    let c = ao_protocol::tienda::clase_de_cabeza(cabeza)?;
    Some(if c == 11 { "Trabajador".into() } else { CLASES[c as usize - 1].to_string() })
}

impl App {
    /// Texto en una caja con la letra y la sombra de estas ventanas.
    fn letra(&self, t: &str, a: R, al: Alin, tam: f32, c: Color, negrita: bool) {
        self.ui.texto_caja(t, a, al, tam, c, negrita, Trazo::Sombra);
    }

    /// Recuadro hundido con el borde dorado apagado y, si hay, su título.
    fn recuadro(&self, a: R, titulo: &str) {
        self.ui.rect_degradado(a, Color::new(0.0, 0.0, 0.0, 0.55), Color::new(0.0, 0.0, 0.0, 0.32));
        self.ui.borde(a, Color::new(0.0, 0.0, 0.0, 0.9));
        self.ui.borde(r(a.x + 1.0, a.y + 1.0, a.w - 2.0, a.h - 2.0), O_DORADO_OSC);
        if !titulo.is_empty() {
            self.letra(titulo, r(a.x, a.y + 5.0, a.w, 16.0), Alin::Centro, 12.5, O_TITULO, true);
            self.ui.rect(r(a.x + 8.0, a.y + 23.0, a.w - 16.0, 1.0), Color::new(0.42, 0.32, 0.16, 0.8));
        }
    }

    /// Casilla de un número.
    fn casilla_numero(&self, a: R, t: &str, c: Color) {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.72));
        self.ui.borde(a, Color::new(0.42, 0.32, 0.16, 0.75));
        self.letra(t, a, Alin::Centro, 12.0, c, true);
    }

    /// Botón con una flecha (izquierda o derecha), como los selectores de antes.
    fn boton_flecha(&mut self, a: R, derecha: bool) -> bool {
        let ok = self.ui.boton_oscuro(a, if derecha { " " } else { "  " }, true);
        let (cx, cy, s) = (a.x + a.w / 2.0, a.y + a.h / 2.0, if derecha { 1.0 } else { -1.0 });
        let c = if a.contiene(self.ui.mouse) { Color::new(1.0, 0.92, 0.70, 1.0) } else { O_TITULO };
        let p = |x: f32, y: f32| vec2(self.ui.x(cx + x * s), self.ui.y(cy + y));
        draw_triangle(p(-2.5, -4.0), p(3.0, 0.0), p(-2.5, 4.0), c);
        ok
    }

    /// `< texto >`: devuelve -1, 0 o 1. La rueda del mouse también lo mueve.
    pub(crate) fn selector_oscuro(&mut self, a: R, texto: &str) -> i32 {
        self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.72));
        self.ui.borde(a, O_DORADO_OSC);
        self.letra(texto, a, Alin::Centro, 13.0, O_TEXTO, true);
        let mut d = 0;
        if self.boton_flecha(r(a.x, a.y, 20.0, a.h), false) {
            d = -1;
        }
        if self.boton_flecha(r(a.x + a.w - 20.0, a.y, 20.0, a.h), true) {
            d = 1;
        }
        if a.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            d = if self.ui.rueda > 0.0 { -1 } else { 1 };
            self.ui.rueda = 0.0;
        }
        d
    }

    /// Dibuja el renglón de una skill (nombre, número y botones) y devuelve cuánto sumarle o
    /// restarle: con los botones (mantener apretado repite), la rueda o el clic derecho. Shift: de a 10.
    #[allow(clippy::too_many_arguments)]
    fn renglon_skill(
        &mut self,
        i: usize,
        (fila, menos, num, mas): (R, R, R, R),
        valor: i32,
        cambio: bool,
        recomendada: Option<&Recomendada>,
        puede_mas: bool,
        puede_menos: bool,
    ) -> i32 {
        let en_fila = fila.contiene(self.ui.mouse);
        if en_fila {
            self.ui.rect(fila, Color::new(1.0, 0.85, 0.5, 0.08));
        }
        if recomendada.is_some() {
            self.ui.rombo(fila.x + 5.0, fila.y + fila.h / 2.0, 3.5, O_DORADO);
        }
        // El "−" aparece cuando sirve; el nombre llega hasta ahí.
        let ver_menos = puede_menos && en_fila;
        let hasta = if ver_menos { menos.x - 2.0 } else { num.x - 3.0 };
        let c = if recomendada.is_some() { O_TITULO } else { O_TEXTO };
        let caja = r(fila.x + 12.0, fila.y, hasta - fila.x - 12.0, fila.h);
        let nombre = self.ui.acortar(SKILLS[i], caja.w, 11.0);
        self.letra(&nombre, caja, Alin::Izq, 11.0, c, false);
        self.casilla_numero(num, &valor.to_string(), if cambio { VERDE } else { WHITE });
        let paso = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) { 10 } else { 1 };
        let t = get_time();
        let mut delta = 0;
        if self.ui.boton_oscuro(mas, "+", puede_mas) {
            delta = paso;
            self.skill_rep = Some((i, 1, t + 0.4));
        }
        if ver_menos && self.ui.boton_oscuro(menos, "−", true) {
            delta = -paso;
            self.skill_rep = Some((i, -1, t + 0.4));
        }
        if en_fila && delta == 0 {
            if self.ui.click_der && !self.ui.click_usado {
                self.ui.click_usado = true;
                delta = -paso;
            } else if self.ui.rueda != 0.0 {
                delta = if self.ui.rueda > 0.0 { paso } else { -paso };
                self.ui.rueda = 0.0;
            } else if let Some((s, dir, prox)) = self.skill_rep {
                if s == i && t >= prox && if dir > 0 { mas } else { menos }.contiene(self.ui.mouse) {
                    delta = dir * paso;
                    self.skill_rep = Some((s, dir, t + 0.05));
                }
            }
        }
        if let Some(rec) = recomendada {
            self.ui.ayuda_si(fila, &format!("Recomendada. {}", rec.por));
        }
        delta
    }

    /// Los cinco atributos para repartir, un renglón debajo del otro (`f`: el primero, con el paso
    /// en `f.h`), y los puntos que quedan en `pie`. Con cuánto conviene cada uno según la clase y la raza (C-296): el
    /// número dorado al lado del que falta cambiar, y el rombo en los tres que más rinden.
    fn filas_atributos(&mut self, a: &mut [u8; 5], clase: usize, raza: usize, f: R, pie: f32) {
        let mods = mod_raza(self.datos_juego().as_deref(), raza);
        let mejores = recomendadas::atributos(clase, &mods);
        let conviene = recomendadas::repartir_atributos(clase, &mods);
        for i in 0..5 {
            let libres = ao_protocol::atributos::libres(a);
            let f = r(f.x, f.y + i as f32 * f.h, f.w, 20.0);
            let bueno = mejores.contains(&i);
            if bueno {
                self.ui.rombo(f.x + 5.0, f.y + 10.0, 3.5, O_DORADO);
            }
            let para_que = recomendadas::para_que_atributo(i, clase, &mods);
            self.ui.ayuda_si(f, &format!("Te conviene {}. {para_que}", conviene[i]));
            let col = if bueno { O_TITULO } else { O_TEXTO };
            self.letra(ATRIBUTOS[i], r(f.x + 12.0, f.y, 76.0, f.h), Alin::Izq, 11.5, col, false);
            if mods[i] != 0 {
                let col = if mods[i] > 0 { VERDE } else { ROJO };
                self.letra(&format!("{:+}", mods[i]), r(f.x + 82.0, f.y, 18.0, f.h), Alin::Der, 11.0, col, true);
            }
            let num = r(f.x + f.w - 38.0, f.y + 2.0, 20.0, 16.0);
            self.casilla_numero(num, &a[i].to_string(), WHITE);
            let menos = r(num.x - 17.0, num.y, 15.0, 16.0);
            let mas = r(num.x + num.w + 2.0, num.y, 16.0, 16.0);
            if a[i] != conviene[i] && !f.contiene(self.ui.mouse) {
                self.letra(&conviene[i].to_string(), menos, Alin::Centro, 10.5, O_TITULO, false);
            }
            let rueda = if f.contiene(self.ui.mouse) { std::mem::take(&mut self.ui.rueda) } else { 0.0 };
            if (self.ui.boton_oscuro(mas, "+", a[i] < 18 && libres > 0) || rueda > 0.0) && a[i] < 18 && libres > 0 {
                a[i] += 1;
            } else if (a[i] > 6 && f.contiene(self.ui.mouse) && self.ui.boton_oscuro(menos, "−", true) || rueda < 0.0)
                && a[i] > 6
            {
                a[i] -= 1;
            }
        }
        let pie = r(f.x, pie, f.w, 18.0);
        self.letra("Puntos restantes", pie, Alin::Izq, 12.0, O_APAGADO, true);
        let libres = ao_protocol::atributos::libres(a).to_string();
        self.casilla_numero(r(pie.x + pie.w - 38.0, pie.y + 1.0, 38.0, 16.0), &libres, O_TITULO);
    }

    /// C-263: abre Estadísticas con los atributos para repartir de nuevo (sólo en el battle).
    pub(crate) fn abrir_atributos(&mut self) {
        self.enviar(C::RequestEstadisticas);
        self.v.estadisticas = true;
        self.v.atributos = None;
        self.v.pidio_atributos = true;
    }

    /// C-263: en Estadísticas del battle, en el lugar de las habilidades: repartir los atributos.
    fn cambiar_atributos(&mut self, mut a: [u8; 5], clase: usize, raza: usize) {
        let p = E_SKILLS;
        self.recuadro(p, "Cambiar atributos");
        let t = "Repartí 40 puntos, hasta 18 en cada uno. Es gratis y lo podés hacer las veces que quieras, en la base. Tu vida y tu maná se calculan de nuevo.";
        for (k, l) in self.ui.envolver(t, p.w - 56.0, 12.0).iter().take(4).enumerate() {
            self.letra(l, r(p.x + 20.0, p.y + 34.0 + k as f32 * 16.0, p.w - 40.0, 16.0), Alin::Izq, 12.0, O_TEXTO, false);
        }
        self.filas_atributos(&mut a, clase, raza, r(p.x + 60.0, p.y + 112.0, p.w - 120.0, 28.0), p.y + 262.0);
        let y = p.y + 287.0;
        self.ui.rombo(p.x + 65.0, y + 8.0, 3.5, O_DORADO);
        let t = format!("En dorado, lo que te conviene como {} {}", CLASES[clase], RAZAS[raza.min(RAZAS.len() - 1)]);
        self.letra(&t, r(p.x + 72.0, y, p.w - 84.0, 16.0), Alin::Izq, 11.5, O_TITULO, false);
        self.letra("Pasá el mouse para ver qué hace cada uno.", r(p.x + 60.0, y + 17.0, p.w - 72.0, 16.0), Alin::Izq, 11.5, O_APAGADO, false);
        let y = p.y + p.h - 35.0;
        let listo = ao_protocol::atributos::libres(&a) == 0;
        let b = |k: f32| r(p.x + 12.0 + k * 105.0, y, 100.0, 26.0);
        self.v.atributos = Some(a);
        if self.ui.boton_oscuro(b(0.0), "Cancelar", true) {
            self.v.atributos = None;
        }
        if self.ui.boton_oscuro(b(1.0), "Repartir por mí", true) {
            let mods = mod_raza(self.datos_juego().as_deref(), raza);
            self.v.atributos = Some(recomendadas::repartir_atributos(clase, &mods));
        }
        if !listo {
            self.ui.ayuda_si(b(2.0), "Todavía te quedan puntos por repartir.");
        }
        if self.ui.boton_oscuro(b(2.0), "Guardar", listo) {
            self.comando_extra(format!("ATRIBUTOS {} {} {} {} {}", a[0], a[1], a[2], a[3], a[4]));
            self.enviar(C::RequestEstadisticas);
            self.v.atributos = None;
        }
    }

    // ------------------------------------------------------------------ Crear personaje

    pub(crate) fn crear_pj_oscuro(&mut self) {
        self.fondo("conectar.jpg");
        self.ui.rect(r(0.0, 0.0, ui::ANCHO, ui::ALTO), Color::new(0.0, 0.0, 0.0, 0.72));
        for p in [P_NOMBRE, P_CARACTERISTICAS, P_ATRIBUTOS, P_SKILLS, P_MASCOTA, P_CIUDAD, P_VISTA, P_ABAJO] {
            self.ui.panel_oscuro(p);
        }
        let titulo = |app: &App, p: R, t: &str| {
            app.ui.texto_titulo(t, p.x + p.w / 2.0, p.y + 11.0, 13.0, O_TITULO);
            app.ui.separador_oscuro(p.x + p.w / 2.0, p.y + 31.0, p.w - 40.0);
        };
        let mut c = std::mem::take(&mut self.crear);
        let battle = self.battle.activo;
        c.caras_de_siempre = battle;

        // Nombre.
        let cx = P_NOMBRE.x + P_NOMBRE.w / 2.0;
        let t = if battle { "Crear personaje de batalla".to_string() } else { format!("Crear personaje en {NOMBRE_JUEGO}") };
        self.ui.texto_titulo(&t, cx, P_NOMBRE.y + 13.0, 16.0, O_TITULO);
        self.letra("Nombre", r(P_NOMBRE.x + 20.0, P_NOMBRE.y + 46.0, 60.0, 26.0), Alin::Izq, 13.0, O_TITULO, true);
        let mut nombre = std::mem::take(&mut c.nombre);
        let enter = self.ui.campo(
            "pj.nombre",
            r(P_NOMBRE.x + 84.0, P_NOMBRE.y + 46.0, P_NOMBRE.w - 106.0, 26.0),
            &mut nombre,
            OpcCampo { clave: false, max: 30, solo_numeros: false },
        );
        c.nombre = nombre;

        // Características.
        let p = P_CARACTERISTICAS;
        titulo(self, p, "Características");
        let fila = |k: f32| r(p.x + 16.0, p.y + 54.0 + k * 40.0, p.w - 32.0, 21.0);
        for (k, t) in ["Clase", "Género", "Raza"].into_iter().enumerate() {
            let f = fila(k as f32);
            self.letra(t, r(f.x, f.y - 16.0, f.w, 15.0), Alin::Centro, 11.5, O_APAGADO, true);
        }
        let d = self.selector_oscuro(fila(0.0), CLASES[c.clase]);
        c.cambiar_clase(d);
        while battle && !crate::battle::clase_de_pelea(c.clase) {
            c.cambiar_clase(if d < 0 { -1 } else { 1 });
        }
        if self.selector_oscuro(fila(1.0), if c.genero == 0 { "Hombre" } else { "Mujer" }) != 0 {
            c.genero = 1 - c.genero;
            c.ajustar_cabeza();
        }
        let d = self.selector_oscuro(fila(2.0), RAZAS[c.raza]);
        if d != 0 {
            c.raza = (c.raza as i32 + d).rem_euclid(RAZAS.len() as i32) as usize;
            c.ajustar_cabeza();
        }
        // Cabeza.
        let y = p.y + 160.0;
        c.ajustar_cabeza();
        let lista = c.cabezas();
        let i = lista.iter().position(|&h| h == c.cabeza).unwrap_or(0);
        // C-297: hay de siempre, de Premium y de la tienda. Las que no puede usar se ven igual, con lo que falta.
        let falta = self.caras.falta(c.cabeza);
        let t = match self.caras.de_quien(c.cabeza) {
            Some(d) => format!("{} de {} · {d}", i + 1, lista.len()),
            None => format!("Cabeza {} de {}", i + 1, lista.len()),
        };
        self.letra(&t, r(p.x, y, p.w, 15.0), Alin::Centro, 11.5, if falta.is_some() { O_TITULO } else { O_APAGADO }, true);
        let marco = r(p.x + p.w / 2.0 - 20.0, y + 17.0, 40.0, 40.0);
        self.ui.rect(marco, Color::new(0.0, 0.0, 0.0, 0.8));
        self.ui.borde(marco, O_DORADO_OSC);
        if self.boton_flecha(r(marco.x - 30.0, marco.y + 8.0, 22.0, 24.0), false) {
            c.mover_cabeza(-1);
        }
        if self.boton_flecha(r(marco.x + marco.w + 8.0, marco.y + 8.0, 22.0, 24.0), true) {
            c.mover_cabeza(1);
        }
        if let Some(m) = &falta {
            self.ui.ayuda_si(marco, m);
        }
        if let Some(cab) = self.r.cabezas.get(c.cabeza.max(0) as usize) {
            let g = cab[2] as i32;
            // Al doble, para que se distinga la cara.
            let (w, h) = self.r.tamano(g);
            self.grh_ui(g, marco.x + 20.0 - w, marco.y + 20.0 - h, w * 2.0, h * 2.0, WHITE);
        }

        // Atributos. En el battle también se reparten (C-263); las skills las pone el servidor.
        if battle {
            c.skills = [0; NUM_SKILLS];
        }
        let p = P_ATRIBUTOS;
        titulo(self, p, "Atributos");
        self.filas_atributos(&mut c.atributos, c.clase, c.raza, r(p.x + 12.0, p.y + 36.0, p.w - 24.0, 20.0), p.y + 137.0);
        let mods = mod_raza(self.datos_juego().as_deref(), c.raza);
        let conviene = recomendadas::repartir_atributos(c.clase, &mods);
        let b = r(p.x + 12.0, p.y + 157.0, p.w - 24.0, 19.0);
        self.ui.ayuda_si(b, &format!("Los números dorados son los que más le rinden a un {} {}. Podés armarlo distinto.", CLASES[c.clase], RAZAS[c.raza]));
        if self.ui.boton_oscuro(b, "Usar los recomendados", c.atributos != conviene) {
            c.atributos = conviene;
            self.son.wav_nombre("click", 0);
        }

        // Skills.
        let p = P_SKILLS;
        if battle {
            titulo(self, p, "Personaje de batalla");
            self.creacion_battle(r(p.x, p.y + 40.0, p.w, p.h - 40.0));
            let b = r(p.x + p.w - 172.0, p.y + 389.0, 158.0, 22.0);
            self.ui.ayuda_si(b, "Reparte los 40 puntos de atributos según tu clase. Después podés cambiarlos.");
            if self.ui.boton_oscuro(b, "Repartir por mí", true) {
                c.atributos = conviene;
                self.son.wav_nombre("click", 0);
            }
        } else {
            titulo(self, p, "Habilidades");
            let rec = recomendadas::skills(c.clase, c.raza);
            for i in 0..NUM_SKILLS {
                let libres = c.puntos_skills() as i32;
                let v = c.skills[i] as i32;
                let de = rec.iter().find(|x| x.skill == i);
                let d = self.renglon_skill(i, fila_crear(i), v, v > 0, de, libres > 0, v > 0);
                c.skills[i] = (v + d.min(libres)).max(0) as u8;
            }
            let y = p.y + 358.0;
            self.ui.rombo(p.x + 17.0, y + 7.0, 3.5, O_DORADO);
            let t = format!(
                "Recomendadas para {} {}: empezá por {} y {}.",
                CLASES[c.clase], RAZAS[c.raza], SKILLS[rec[0].skill], SKILLS[rec[1].skill]
            );
            for (k, l) in self.ui.envolver(&t, p.w - 44.0, 11.0).iter().take(2).enumerate() {
                self.letra(l, r(p.x + 24.0, y + k as f32 * 14.0, p.w - 40.0, 14.0), Alin::Izq, 11.0, O_TITULO, false);
            }
            let y = p.y + 390.0;
            self.letra("Puntos restantes", r(p.x + 14.0, y, 100.0, 20.0), Alin::Izq, 12.0, O_APAGADO, true);
            self.casilla_numero(r(p.x + 118.0, y + 2.0, 30.0, 16.0), &c.puntos_skills().to_string(), O_TITULO);
            let b = r(p.x + p.w - 172.0, y - 1.0, 158.0, 22.0);
            self.ui.ayuda_si(b, "Reparte los puntos de habilidades y de atributos según tu clase y raza. Después podés cambiarlos.");
            if self.ui.boton_oscuro(b, "Repartir por mí", true) {
                recomendadas::repartir_skills(c.clase, c.raza, 10, &mut c.skills);
                c.atributos = conviene;
                self.son.wav_nombre("click", 0);
            }
        }

        // Mascota o familiar.
        titulo(self, P_MASCOTA, "Mascota o familiar");
        if battle {
            let t = "Sin mascotas ni familiares en el Coliseo";
            self.letra(t, r(P_MASCOTA.x, P_MASCOTA.y + 90.0, P_MASCOTA.w, 20.0), Alin::Centro, 11.0, O_APAGADO, false);
        } else {
            self.caja_familiar(&mut c, P_MASCOTA);
        }

        // Ciudad de origen. El bando ("Sagrada Orden · Ciudadano") va arriba de la vista previa.
        titulo(self, P_CIUDAD, "Ciudad de origen");
        let (_, ciudad, mut bando, (mut cr, mut cg, mut cb)) = HOGARES[c.hogar.min(HOGARES.len() - 1)];
        let f = r(P_CIUDAD.x + 16.0, P_CIUDAD.y + 39.0, P_CIUDAD.w - 32.0, 21.0);
        if battle {
            self.letra("Base del Battle", f, Alin::Centro, 13.0, O_TEXTO, true);
            bando = "Personaje de batalla";
            (cr, cg, cb) = (242, 204, 122);
        } else {
            let d = self.selector_oscuro(f, ciudad);
            c.hogar = (c.hogar as i32 + d).rem_euclid(HOGARES.len() as i32) as usize;
        }

        // Vista previa.
        let p = P_VISTA;
        let bando_c = Color::from_rgba(cr, cg, cb, 255);
        self.letra(bando, r(p.x, p.y + 12.0, p.w, 16.0), Alin::Centro, 12.0, bando_c, true);
        self.ui.separador_oscuro(p.x + p.w / 2.0, p.y + 33.0, p.w - 40.0);
        let piso = r(p.x + 24.0, p.y + 46.0, p.w - 48.0, 138.0);
        self.recuadro(piso, "");
        let cuerpo = cuerpo_inicial(c.raza, c.genero);
        self.dibujar_pj_ui(cuerpo, c.cabeza, 0, 0, p.x + p.w / 2.0 - 16.0, piso.y + piso.h / 2.0 + 4.0);
        let t = format!("{} {}", RAZAS[c.raza], CLASES[c.clase]);
        self.letra(&t, r(p.x, p.y + 192.0, p.w, 18.0), Alin::Centro, 14.0, O_TEXTO, true);
        if let Some(cr) = c.criatura_elegida().filter(|_| !battle) {
            let n = c.nombre_familiar.split_whitespace().collect::<Vec<_>>().join(" ");
            let t = if n.is_empty() {
                format!("con su {}", cr.nombre.to_lowercase())
            } else {
                format!("con {n} ({})", cr.nombre.to_lowercase())
            };
            let t = self.ui.acortar(&t, p.w - 20.0, 11.0);
            self.letra(&t, r(p.x, p.y + 213.0, p.w, 14.0), Alin::Centro, 11.0, O_TITULO, false);
        }

        // Volver, ayuda y Crear.
        let p = P_ABAJO;
        let t = if battle {
            "Repartí 40 puntos de atributos (hasta 18 cada uno). En la base los cambiás gratis."
        } else {
            "Repartí 40 puntos de atributos (hasta 18 cada uno) y 10 de habilidades."
        };
        self.letra(t, r(p.x + 140.0, p.y, p.w - 280.0, p.h), Alin::Centro, 12.0, O_TEXTO, false);
        self.crear = c;
        let volver = self.ui.boton_oscuro(r(p.x + 12.0, p.y + 10.0, 122.0, 28.0), "Volver", true);
        if volver || (self.ui.escape && self.mensajes.is_empty()) {
            self.pantalla = Pantalla::Cuenta;
            return;
        }
        if self.ui.boton_oscuro(r(p.x + p.w - 134.0, p.y + 10.0, 122.0, 28.0), "Crear", true) || enter {
            self.crear_personaje();
        }
    }

    // ------------------------------------------------------------------ Estadísticas

    /// `frmEstadisticas`: atributos, características, reputación, skills para repartir y totales.
    pub fn v_estadisticas_oscura(&mut self) {
        self.retrato_al_costado(V_EST);
        let (cerrar, _) = self.ventana_oscura(V_EST, "Estadísticas");
        let u = self.user.clone();
        let mut d = self.v.skills.take().unwrap_or([0; NUM_SKILLS]);
        let (clase, raza) = ((u.mini.clase as usize).wrapping_sub(1), (u.mini.raza as usize).wrapping_sub(1));
        let rec = if raza < RAZAS.len() { recomendadas::skills(clase, raza) } else { Vec::new() };

        let dato = |app: &App, a: R, k: usize, alto: f32, n: &str, v: &str, c: Color| {
            let f = r(a.x + 10.0, a.y + 29.0 + k as f32 * alto, a.w - 20.0, alto);
            app.letra(n, f, Alin::Izq, 11.5, O_APAGADO, false);
            app.letra(v, f, Alin::Der, 12.0, c, true);
        };
        self.recuadro(E_ATRIBUTOS, "Atributos");
        for (i, n) in ATRIBUTOS.iter().enumerate() {
            dato(self, E_ATRIBUTOS, i, 19.0, n, &u.atributos[i].to_string(), WHITE);
        }
        self.recuadro(E_CARACTERISTICAS, "Características");
        let genero = if u.mini.genero == 2 { "Mujer" } else { "Hombre" };
        for (i, (n, v)) in [
            ("Clase", nombre_clase(u.mini.clase).to_string()),
            ("Raza", nombre_raza(u.mini.raza).to_string()),
            ("Género", genero.to_string()),
            ("Nivel", u.nivel.to_string()),
        ]
        .into_iter()
        .enumerate()
        {
            dato(self, E_CARACTERISTICAS, i, 20.0, n, &v, O_TEXTO);
        }
        let m = &u.mini;
        self.recuadro(E_REPUTACION, "Jugadores matados");
        let azul = Color::from_rgba(120, 175, 255, 255);
        let naranja = Color::from_rgba(255, 165, 70, 255);
        let gris = Color::from_rgba(190, 190, 190, 255);
        for (i, (n, v, c)) in [
            ("Ciudadanos", m.ciudadanos, azul),
            ("Sagrada Orden", m.armada, azul),
            ("Republicanos", m.republicanos, naranja),
            ("Milicianos", m.milicianos, naranja),
            ("Renegados", m.renegados, gris),
            ("Caos", m.caos, ROJO),
            ("Total", m.usuarios, WHITE),
        ]
        .into_iter()
        .enumerate()
        {
            dato(self, E_REPUTACION, i, 24.0, n, &miles(v as i64), c);
        }

        // Skills. En el battle, al cambiar los atributos, van en su lugar.
        let battle = self.battle.activo;
        let mut guardar = false;
        if let Some(a) = self.v.atributos.filter(|_| battle && raza < RAZAS.len() && clase < CLASES.len()) {
            self.cambiar_atributos(a, clase, raza);
        } else {
            match ao_protocol::skills::tope_por_nivel(u.nivel) {
                100.. => self.recuadro(E_SKILLS, "Habilidades"),
                t => self.recuadro(E_SKILLS, &format!("Habilidades (hasta {t} en tu nivel)")),
            }
            let mut libres = u.skill_pts as i32 - d.iter().map(|&x| x as i32).sum::<i32>();
            if !self.ui.boton_abajo {
                self.skill_rep = None;
            }
            for (i, puesto) in d.iter_mut().enumerate() {
                let total = u.skills[i] as i32 + *puesto as i32;
                let de = rec.iter().find(|x| x.skill == i);
                let tope = ao_protocol::skills::tope_al_repartir(i as u8 + 1, u.nivel) as i32; // D-552
                let (mas, menos) = (libres > 0 && total < tope, *puesto > 0);
                let k = self.renglon_skill(i, fila_est(i), total, menos, de, mas, menos);
                let k = k.min(libres).min((tope - total).max(0)).max(-(*puesto as i32));
                if total >= tope && tope < 100 {
                    self.ui.ayuda_si(fila_est(i).0, &format!("{}: en tu nivel llega hasta {tope}. También sube sola al usarla.", SKILLS[i]));
                }
                if k != 0 {
                    *puesto = (*puesto as i32 + k) as u8;
                    libres -= k;
                    self.son.wav_nombre("click", 0);
                }
            }
            let hay_cambios = d.iter().any(|&x| x > 0);
            let y = E_SKILLS.y + E_SKILLS.h - 36.0;
            self.letra("Puntos libres", r(E_SKILLS.x + 12.0, y + 4.0, 80.0, 20.0), Alin::Izq, 12.0, O_APAGADO, true);
            self.casilla_numero(r(E_SKILLS.x + 96.0, y + 6.0, 34.0, 16.0), &libres.to_string(), O_TITULO);
            let b = r(E_SKILLS.x + E_SKILLS.w - 132.0, y + 1.0, 120.0, 26.0);
            if battle {
                // Las habilidades ya están al máximo; lo que se reparte son los atributos (C-263).
                self.ui.ayuda_si(b, "Repartir de nuevo tus 40 puntos de atributos. Es gratis, en la base.");
                if self.ui.boton_oscuro(b, "Cambiar atributos", true) || std::mem::take(&mut self.v.pidio_atributos) {
                    let a = ao_protocol::atributos::sin_raza(&u.atributos, &mod_raza(self.datos_juego().as_deref(), raza));
                    let bien = ao_protocol::atributos::validos(&a);
                    self.v.atributos = Some(if bien { a } else { recomendadas::repartir_atributos(clase, &mod_raza(self.datos_juego().as_deref(), raza)) });
                }
            } else {
                self.ui.ayuda_si(b, "Los puntos repartidos valen recién cuando los guardás.");
                guardar = self.ui.boton_oscuro(b, "Guardar", hay_cambios);
            }
        }

        // Totales.
        self.recuadro(E_ESTADISTICAS, "Estadísticas");
        let mitad = |k: f32| r(E_ESTADISTICAS.x + k * 167.0, E_ESTADISTICAS.y, 167.0, E_ESTADISTICAS.h);
        for (k, i, n, v) in [
            (0.0, 0, "Vida", format!("{} / {}", u.min_hp, u.max_hp)),
            (0.0, 1, "Maná", format!("{} / {}", u.min_man, u.max_man)),
            (0.0, 2, "Energía", format!("{} / {}", u.min_sta, u.max_sta)),
            (1.0, 0, "Criaturas matadas", miles(m.npcs as i64)),
            (1.0, 1, "Jugadores matados", miles(m.usuarios as i64)),
            (1.0, 2, "Oro", miles(u.oro as i64)),
        ] {
            dato(self, mitad(k), i, 20.0, n, &v, WHITE);
        }
        self.fin_oscuro();

        if guardar {
            // `cmdGuardar_Click`: manda los skills nuevos.
            self.enviar(C::ModifySkills { points: d });
            for (s, n) in self.user.skills.iter_mut().zip(d.iter()) {
                *s = s.saturating_add(*n);
            }
            self.user.skill_pts -= d.iter().map(|&x| x as i16).sum::<i16>();
            self.v.estadisticas = false;
            return;
        }
        if cerrar || self.ui.escape {
            self.ui.escape = false;
            self.v.estadisticas = false;
            self.v.atributos = None;
            return;
        }
        self.v.skills = Some(d);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pisa(a: &R, b: &R) -> bool {
        a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h
    }
    fn dentro(a: &R, b: &R) -> bool {
        a.x >= b.x && a.y >= b.y && a.x + a.w <= b.x + b.w && a.y + a.h <= b.y + b.h
    }

    #[test]
    fn paneles_sin_pisarse() {
        let crear = [P_NOMBRE, P_CARACTERISTICAS, P_ATRIBUTOS, P_SKILLS, P_MASCOTA, P_CIUDAD, P_VISTA, P_ABAJO];
        let est = [E_ATRIBUTOS, E_CARACTERISTICAS, E_REPUTACION, E_SKILLS, E_ESTADISTICAS];
        let pantalla = r(0.0, 0.0, ui::ANCHO, ui::ALTO);
        for (lista, caja) in [(&crear[..], pantalla), (&est[..], V_EST)] {
            for (i, a) in lista.iter().enumerate() {
                assert!(dentro(a, &caja), "{a:?}");
                assert!(lista[i + 1..].iter().all(|b| !pisa(a, b)), "{a:?}");
            }
        }
    }

    #[test]
    fn renglones_de_skills() {
        for (f, panel, abajo) in [
            (fila_crear as fn(usize) -> (R, R, R, R), P_SKILLS, 358.0),
            (fila_est, E_SKILLS, E_SKILLS.h - 36.0),
        ] {
            let filas: Vec<_> = (0..NUM_SKILLS).map(f).collect();
            for (i, (a, menos, num, mas)) in filas.iter().enumerate() {
                assert!(dentro(a, &r(panel.x, panel.y, panel.w, abajo)), "{i} {a:?}");
                for b in [menos, num, mas] {
                    assert!(dentro(b, a), "{i} {b:?}");
                }
                assert!(!pisa(menos, num) && !pisa(num, mas));
                assert!(filas[i + 1..].iter().all(|b| !pisa(a, &b.0)), "{i}");
            }
        }
    }
}
