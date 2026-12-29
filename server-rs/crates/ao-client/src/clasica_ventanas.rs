//! Interfaz clásica: el resto de las ventanas del cliente viejo.
//!
//! Las que en el VB6 tienen imagen (`frmCantidad` con `Cantidad.jpg`, `frmEstadisticas` con
//! `estisticas.jpg`) se dibujan con esa imagen y los controles en las posiciones del `.frm`. Las
//! demás eran formularios comunes de Windows (gris, barra de título azul, botones y listas del
//! sistema): se dibujan así ([`crate::ui::Ui::windows`]) con los controles en las posiciones del
//! `.frm` (`Cliente/Codigo/Forms/*.frm`, twips / 15 = píxeles).

use ao_protocol::skills::tope_al_repartir;
use ao_protocol::ClientPacket as C;
use macroquad::prelude::*;

use crate::app::*;
use crate::clasica::rgb as rgb_c;
use crate::taller::{Construible, Taller, Ventana};
use crate::ui::{self, r, OpcCampo, R};

const NUMERO: OpcCampo = OpcCampo {
    clave: false,
    max: 10,
    solo_numeros: true,
};
const TEXTO: OpcCampo = OpcCampo {
    clave: false,
    max: 200,
    solo_numeros: false,
};
/// Alto de una fila de `ListBox` con la letra de Windows (MS Sans Serif 8).
pub(crate) const FILA: f32 = 13.0;

/// Área de cliente de un formulario centrado en la pantalla de 800×600 (la barra de título va
/// arriba, por fuera).
pub(crate) fn centrado(w: f32, h: f32) -> R {
    r(
        ((800.0 - w) / 2.0).round(),
        ((600.0 - h) / 2.0 + 10.0).round(),
        w,
        h,
    )
}

pub(crate) fn sub(a: R, x: f32, y: f32, w: f32, h: f32) -> R {
    r(a.x + x, a.y + y, w, h)
}

/// Renglón (arriba de cada número) de los skills de `frmEstadisticas`, en dos columnas de 14.
const Y_SKILLS: [f32; 14] = [
    47.0, 62.0, 77.0, 91.0, 106.0, 121.0, 136.0, 152.0, 167.0, 181.0, 197.0, 212.0, 227.0, 241.0,
];

/// Izquierda del recuadro del número del skill `i` y arriba del texto (relativo a la ventana).
pub(crate) fn posicion_skill(i: usize) -> (f32, f32) {
    if i < 14 {
        (270.0, Y_SKILLS[i])
    } else {
        (383.0, Y_SKILLS[i.min(27) - 14])
    }
}

/// C-198: renglón, botón "+" y botón "−" del skill `i` en `frmEstadisticas` (relativos a la
/// ventana). El "+" va sobre las flechitas de la imagen (13×7 cada una, no se acertaba) y llega
/// hasta donde empiezan los nombres de la otra columna; el "−" a la izquierda del número. 20×14:
/// los renglones están a 14-16 píxeles y no se pisan. El renglón (para la ayuda, la ruedita y el
/// clic derecho) va desde los nombres hasta el "+".
pub(crate) fn botones_skill(i: usize) -> (R, R, R) {
    let (x, y) = posicion_skill(i);
    let mas = r(x + 17.0, y - 2.0, 20.0, 14.0);
    let menos = r(x - 21.0, y - 2.0, 20.0, 14.0);
    let desde = if i < 14 { x - 112.0 } else { x - 76.0 };
    (r(desde, y - 2.0, mas.x + mas.w - desde, 14.0), mas, menos)
}

/// Ventana de estadísticas (`estisticas.jpg`).
pub const VENTANA_ESTADISTICAS: R = r(183.0, 73.0, 434.0, 454.0);
/// Ventana de cantidad (`Cantidad.jpg`).
pub const VENTANA_CANTIDAD: R = r(326.0, 255.0, 148.0, 89.0);

impl App {
    /// Dibuja `f` con los controles de las ventanas clásicas: los de Windows en el clásico
    /// exacto (como eran los formularios sin imagen del VB6) o los medievales en el mejorado.
    pub fn con_windows(&mut self, f: fn(&mut App)) {
        let antes = (self.ui.windows, self.ui.medieval);
        self.ui.windows = !self.ui.mejorado;
        self.ui.medieval = self.ui.mejorado;
        f(self);
        (self.ui.windows, self.ui.medieval) = antes;
    }

    /// Botón de imagen con las variantes `<over>.jpg` / `<down>.jpg` de `Interfaces/`.
    fn boton_img(&mut self, a: R, over: &str, down: &str) -> bool {
        if a.contiene(self.ui.mouse) {
            let img = if self.ui.boton_abajo { down } else { over };
            self.imagen_interfaz(&format!("{img}.jpg"), a);
        }
        self.boton_fondo(a)
    }

    // ------------------------------------------------------------------ frmCantidad

    /// `frmCantidad` (148×89, `Cantidad.jpg`): Dejar / Dejar todo.
    /// En la mejorada, con el panel oscuro (C-267).
    pub fn v_cantidad_clasica(&mut self) {
        if self.ui.mejorado {
            self.v_cantidad_madera();
            return;
        }
        if matches!(
            self.v.cantidad,
            Some((Cantidad::Depositar(_) | Cantidad::Retirar(_) | Cantidad::MeterClan(_) | Cantidad::SacarClan(_), _))
        ) {
            self.con_windows(App::v_cantidad_boveda);
            return;
        }
        let Some((que, mut t)) = self.v.cantidad.take() else {
            return;
        };
        let a = VENTANA_CANTIDAD;
        self.zonas.push(a);
        self.imagen_interfaz("Cantidad.jpg", a);
        self.ui.foco = Some(ui::id("cantidad"));
        let enter = self
            .ui
            .campo("cantidad", sub(a, 20.0, 37.0, 99.0, 13.0), &mut t, NUMERO);
        let max = self.max_cantidad(&que);
        // C-198: los botones rápidos en una tira debajo de la imagen.
        let tira = r(a.x - 26.0, a.y + a.h, a.w + 52.0, 26.0);
        self.zonas.push(tira);
        self.ui.rect(tira, rgb_c(212, 208, 200));
        self.ui.borde3d(tira, true);
        let techo = if matches!(que, Cantidad::TirarOro) {
            100_000
        } else {
            crate::cantidad_rapida::MAX_PILA
        };
        self.botones_cantidad(
            r(tira.x + 4.0, tira.y + 4.0, tira.w - 8.0, tira.h - 8.0),
            &mut t,
            Some(max as i64),
            techo,
            true,
        );
        // `Text1_Change`: no más de lo que hay.
        if let Ok(n) = t.trim().parse::<i64>() {
            if n > max as i64 {
                t = max.to_string();
            }
        }
        let cerrar = self.boton_fondo(sub(a, 124.0, 3.0, 22.0, 16.0)) || self.ui.escape;
        let dejar =
            self.boton_img(sub(a, 16.0, 64.0, 57.0, 17.0), "dejarover", "dejardown") || enter;
        let todo = self.boton_img(
            sub(a, 80.0, 64.0, 57.0, 17.0),
            "dejartodoover",
            "dejartododown",
        );
        if cerrar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if dejar || todo {
            let n = if todo {
                // `Command2_Click`: el oro, de a 100.000 como máximo.
                match que {
                    Cantidad::TirarOro => max.min(100_000),
                    _ => max,
                }
            } else {
                t.trim().parse::<i32>().unwrap_or(0).clamp(0, max.max(0))
            };
            self.hacer_cantidad(&que, n);
            self.ui.foco = None;
            return;
        }
        self.v.cantidad = Some((que, t));
    }

    /// C-198: cuántos depositar o retirar de lo que se arrastró a la bóveda (o desde ella):
    /// campo, botones rápidos, *Aceptar*, *Todo* y *Cancelar*. Empieza en la pila entera.
    pub fn v_cantidad_boveda(&mut self) {
        let Some((que, mut t)) = self.v.cantidad.take() else {
            return;
        };
        let (titulo, verbo) = match que {
            Cantidad::Retirar(_) => ("Retirar de la bóveda", "retirás"),
            Cantidad::SacarClan(_) => ("Sacar del clan", "sacás"),
            Cantidad::MeterClan(_) => ("Guardar en el clan", "guardás"),
            _ => ("Depositar en la bóveda", "depositás"),
        };
        let a = centrado(250.0, 122.0);
        if self.ventana(a, titulo) {
            self.ui.foco = None;
            return;
        }
        let it = match que {
            Cantidad::Retirar(s) => self.banco.get(s as usize - 1).cloned(),
            Cantidad::Depositar(s) | Cantidad::MeterClan(s) => self.inv.get(s as usize - 1).cloned(),
            Cantidad::SacarClan(s) => self.objeto_clan(s as usize - 1),
            _ => None,
        }
        .unwrap_or_default();
        let max = self.max_cantidad(&que);
        let letra = if self.ui.windows { BLACK } else { ui::C_TEXTO };
        // "¿Cuántos depositás? (tenés 10)" y, si entra, el nombre del objeto.
        let pregunta = format!("¿Cuántos {verbo}? (tenés {max})");
        let wp = self.ui.ancho_texto(&pregunta, 11.0);
        self.ui.texto(&pregunta, a.x + 12.0, a.y + 8.0, 11.0, letra);
        let resto = a.w - 24.0 - wp - 8.0;
        if resto > 30.0 {
            let n = self.ui.acortar(&it.nombre, resto, 11.0);
            let col = if self.ui.windows { BLACK } else { ui::C_TITULO };
            self.ui
                .texto(&n, a.x + 12.0 + wp + 8.0, a.y + 8.0, 11.0, col);
        }
        self.ui.foco = Some(ui::id("cantidad"));
        let enter = self.ui.campo(
            "cantidad",
            sub(a, 12.0, 26.0, a.w - 24.0, 20.0),
            &mut t,
            NUMERO,
        );
        if let Ok(n) = t.trim().parse::<i64>() {
            if n > max as i64 {
                t = max.to_string();
            }
        }
        self.botones_cantidad(
            sub(a, 12.0, 54.0, a.w - 24.0, 20.0),
            &mut t,
            Some(max as i64),
            crate::cantidad_rapida::MAX_PILA,
            true,
        );
        let ok = self.ui.boton(sub(a, 12.0, 84.0, 72.0, 26.0), "Aceptar") || enter;
        let todo = self.ui.boton(sub(a, 89.0, 84.0, 72.0, 26.0), "Todo");
        let cancelar = self.ui.boton(sub(a, 166.0, 84.0, 72.0, 26.0), "Cancelar") || self.ui.escape;
        if cancelar {
            self.ui.escape = false;
            self.ui.foco = None;
            return;
        }
        if ok || todo {
            let n = if todo {
                max
            } else {
                t.trim().parse::<i32>().unwrap_or(0).clamp(0, max.max(0))
            };
            self.hacer_cantidad(&que, n);
            self.ui.foco = None;
            return;
        }
        self.v.cantidad = Some((que, t));
    }

    // ------------------------------------------------------------------ frmEstadisticas

    /// `frmEstadisticas` (434×454, `estisticas.jpg`): atributos, características, reputación,
    /// skills con las flechitas para repartir los puntos libres, y *Guardar*. C-197: sin la caja
    /// "Familiar o Mascota" (la imagen incrustada de `assets/clasica/logo/menu_familiar.py`).
    /// Un número de `frmEstadisticas`: `x` es el centro o el borde derecho según `alin` e `y`
    /// la parte de arriba del texto (como el `Label` del `.frm`). En la mejorada va en negrita
    /// con sombra, como los textos del HUD.
    fn valor_est(&self, t: &str, x: f32, y: f32, alin: ui::Alin, tam: f32, c: Color) {
        let w = 60.0;
        let caja = match alin {
            ui::Alin::Centro => r(x - w / 2.0, y, w, tam),
            ui::Alin::Der => r(x - w, y, w, tam),
            ui::Alin::Izq => r(x, y, w, tam),
        };
        let trazo = if self.ui.mejorado {
            ui::Trazo::Sombra
        } else {
            ui::Trazo::Plano
        };
        self.ui
            .texto_caja(t, caja, alin, tam, c, self.ui.mejorado, trazo);
    }

    pub fn v_estadisticas_clasica(&mut self) {
        let a = VENTANA_ESTADISTICAS;
        self.retrato_al_costado(a);
        self.zonas.push(a);
        self.imagen_interfaz("estisticas.jpg", a);
        let u = self.user.clone();
        let mut d = self.v.skills.take().unwrap_or([0; NUM_SKILLS]);
        let blanco = WHITE;
        let tam = 10.0;
        // Atributos (`Atri(1..5)`, centrados en x 106 + 3).
        for (i, y) in [48.0, 65.0, 84.0, 102.0, 120.0].iter().enumerate() {
            self.valor_est(
                &u.atributos[i].to_string(),
                a.x + 109.5,
                a.y + y,
                ui::Alin::Centro,
                tam,
                blanco,
            );
        }
        // Características (`est(0)`, `est(5)`, `est(6)`, alineados a la derecha en x 129).
        let genero = if u.mini.genero == 2 {
            "Femenino"
        } else {
            "Masculino"
        };
        for (t, y) in [
            (nombre_clase(u.mini.clase).to_string(), 192.0),
            (genero.to_string(), 208.0),
            (nombre_raza(u.mini.raza).to_string(), 222.0),
        ] {
            self.valor_est(&t, a.x + 129.0, a.y + y - 1.0, ui::Alin::Der, 9.0, blanco);
        }
        // Reputación (`Label4(1..6)`, a la derecha en x 122).
        let m = &u.mini;
        for (v, y) in [
            (m.ciudadanos, 296.0),
            (m.republicanos, 312.0),
            (m.renegados, 326.0),
            (m.armada, 350.0),
            (m.milicianos, 366.0),
            (m.caos, 380.0),
        ] {
            self.valor_est(
                &v.to_string(),
                a.x + 122.0,
                a.y + y,
                ui::Alin::Der,
                9.0,
                blanco,
            );
        }
        // Criaturas aniquiladas (`est(1)`). C-197: la caja de Estadísticas ocupa también el lugar
        // de la del familiar (que se abre desde el menú), con los textos centrados en x 287,5.
        self.valor_est(
            &m.npcs.to_string(),
            a.x + 287.5,
            a.y + 412.0,
            ui::Alin::Centro,
            tam,
            blanco,
        );
        // Skills: dos columnas. Las flechas `command1(2i)` (+) y `command1(2i+1)` (−) de la
        // imagen medían 13×7 y no se acertaba: C-198 dibuja encima un botón "+" de 20×14 y, con
        // puntos sin guardar en el skill, un "−" igual a la izquierda del número al pasar por el
        // renglón (ver [`botones_skill`]). Shift: de a 10; mantener apretado repite; la ruedita
        // y el clic derecho en el renglón también suman y restan.
        let usados: i32 = d.iter().map(|&x| x as i32).sum();
        let mut libres = u.skill_pts as i32 - usados;
        let paso = if is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) {
            10
        } else {
            1
        };
        let t = get_time();
        if !self.ui.boton_abajo {
            self.skill_rep = None;
        }
        for (i, di) in d.iter_mut().enumerate() {
            let (x, y) = posicion_skill(i);
            let total = u.skills[i] as i32 + *di as i32;
            let col = if *di > 0 { RED } else { blanco };
            self.valor_est(
                &total.to_string(),
                a.x + x + 8.5,
                a.y + y,
                ui::Alin::Centro,
                tam,
                col,
            );
            let (fila, mas, menos) = botones_skill(i);
            let (fila, mas, menos) = (
                sub(a, fila.x, fila.y, fila.w, fila.h),
                sub(a, mas.x, mas.y, mas.w, mas.h),
                sub(a, menos.x, menos.y, menos.w, menos.h),
            );
            let en_fila = fila.contiene(self.ui.mouse);
            // D-552: el tope del nivel, menos en los oficios (el servidor devuelve lo que sobra).
            let tope = tope_al_repartir(i as u8 + 1, u.nivel) as i32;
            let puede_mas = libres > 0 && total < tope;
            let puede_menos = *di > 0;
            self.boton_skill(mas, "+", puede_mas);
            if en_fila && puede_menos {
                self.boton_skill(menos, "−", true);
            }
            if en_fila {
                let ayuda = if total >= tope && tope < 100 {
                    format!("En tu nivel llega hasta {tope}. Sube solo al usarlo.")
                } else if puede_menos {
                    "+ / −: sumar o restar 1 (Shift: 10; mantener: repite). Ruedita o clic derecho también.".to_string()
                } else {
                    format!("+: sumar 1 (Shift: 10; mantener apretado: repite). También la ruedita. En tu nivel llega hasta {tope}.")
                };
                self.ui.ayuda_si(fila, &ayuda);
            }
            let mut delta = 0;
            if mas.contiene(self.ui.mouse) && self.ui.click && !self.ui.click_usado {
                self.ui.click_usado = true;
                delta = paso;
                self.skill_rep = Some((i, 1, t + 0.4));
            } else if puede_menos
                && menos.contiene(self.ui.mouse)
                && self.ui.click
                && !self.ui.click_usado
            {
                self.ui.click_usado = true;
                delta = -paso;
                self.skill_rep = Some((i, -1, t + 0.4));
            } else if en_fila && self.ui.click_der && !self.ui.click_usado {
                self.ui.click_usado = true;
                delta = -paso;
            } else if en_fila && self.ui.rueda != 0.0 {
                delta = if self.ui.rueda > 0.0 { paso } else { -paso };
                self.ui.rueda = 0.0;
            } else if let Some((s, dir, prox)) = self.skill_rep {
                let boton = if dir > 0 { mas } else { menos };
                if s == i && t >= prox && boton.contiene(self.ui.mouse) {
                    delta = dir * paso;
                    self.skill_rep = Some((s, dir, t + 0.05));
                }
            }
            if delta > 0 && puede_mas {
                let n = delta.min(libres).min(tope - total);
                *di += n as u8;
                libres -= n;
                self.son.wav_nombre("click", 0);
            } else if delta < 0 && puede_menos {
                let n = (-delta).min(*di as i32);
                *di -= n as u8;
                libres += n;
                self.son.wav_nombre("click", 0);
            }
        }
        self.valor_est(
            &libres.to_string(),
            a.x + 401.5,
            a.y + 253.0,
            ui::Alin::Centro,
            tam,
            blanco,
        );
        let b_guardar = sub(a, 256.0, 264.0, 62.0, 24.0);
        let hay_cambios = d.iter().any(|&x| x > 0);
        if b_guardar.contiene(self.ui.mouse) || hay_cambios {
            // Resaltado (y, con skills repartidos sin guardar, siempre: si no se nota el botón).
            self.ui.borde(
                b_guardar,
                Color::new(1.0, 0.85, 0.4, if hay_cambios { 0.9 } else { 0.5 }),
            );
        }
        self.ui.ayuda_si(
            b_guardar,
            if hay_cambios {
                "Guardar los skills repartidos"
            } else {
                "Repartí skills libres con las flechas y guardalos acá"
            },
        );
        let guardar = self.boton_fondo(b_guardar);
        let cerrar = self.boton_fondo(sub(a, 412.0, 4.0, 18.0, 20.0)) || self.ui.escape;
        if guardar {
            // `cmdGuardar_Click`: manda los skills nuevos (el viejo preguntaba con un MsgBox).
            if d.iter().any(|&x| x > 0) {
                self.enviar(C::ModifySkills { points: d });
                for (s, n) in self.user.skills.iter_mut().zip(d.iter()) {
                    *s = s.saturating_add(*n);
                }
                self.user.skill_pts -= d.iter().map(|&x| x as i16).sum::<i16>();
            }
            self.v.estadisticas = false;
            return;
        }
        if cerrar {
            self.ui.escape = false;
            self.v.estadisticas = false;
            return;
        }
        self.v.skills = Some(d);
    }

    // ------------------------------------------------------------------ frmHerrero / frmCarp

    /// `frmHerrero`, con las dos grillas tipo inventario (C-170, [`crate::taller`]).
    pub fn v_herrero_clasico(&mut self) {
        self.v_herrero_taller(true);
    }

    /// `frmCarp`, con las dos grillas tipo inventario.
    pub fn v_carpintero_clasico(&mut self) {
        self.v_carpintero_taller(true);
    }

    pub(crate) fn v_herrero_taller(&mut self, clasica: bool) {
        let Some(mut v) = self.v.herrero.take() else {
            return;
        };
        let fuente = if v.pestana == 0 {
            &self.v.armas_herrero
        } else {
            &self.v.armaduras_herrero
        };
        let lista: Vec<Construible> = fuente.iter().map(Construible::de_herreria).collect();
        let titulo = if clasica { "Herrero" } else { "Herrería" };
        let w = Ventana {
            titulo,
            taller: Taller::Herreria,
            pestana: Some(&mut v.pestana),
            lista: &lista,
            paneles: &mut v.paneles,
            cantidad: &mut v.cantidad,
        };
        if !self.ventana_taller(clasica, w) {
            self.v.herrero = Some(v);
        }
    }

    pub(crate) fn v_carpintero_taller(&mut self, clasica: bool) {
        let Some(mut v) = self.v.carpintero.take() else {
            return;
        };
        let lista: Vec<Construible> = self
            .v
            .objetos_carp
            .iter()
            .map(Construible::de_carpinteria)
            .collect();
        let titulo = if clasica {
            "Carpintero"
        } else {
            "Carpintería"
        };
        let w = Ventana {
            titulo,
            taller: Taller::Carpinteria,
            pestana: None,
            lista: &lista,
            paneles: &mut v.paneles,
            cantidad: &mut v.cantidad,
        };
        if !self.ventana_taller(clasica, w) {
            self.v.carpintero = Some(v);
        }
    }

    /// Campo de cantidad (`cant`) y botón *Construir* (`boton`) de herrería y carpintería; con
    /// una tanda en curso el botón es *Detener* y arriba de la ventana `a` se ve el avance.
    /// Devuelve la cantidad a fabricar al apretar *Construir* (o Enter en el campo).
    pub(crate) fn construir_n(
        &mut self,
        a: R,
        cant: R,
        boton: R,
        texto: &mut String,
        hay_sel: bool,
    ) -> Option<u32> {
        self.ui.texto_caja("Cant.", r(cant.x, cant.y - 1.0, cant.w, 11.0), ui::Alin::Centro, 9.0, ui::C_TEXTO, false, ui::Trazo::Plano);
        let campo = r(cant.x + 4.0, cant.y + 10.0, cant.w - 8.0, 18.0);
        let enter = self.ui.campo(
            "fabricar.cantidad",
            campo,
            texto,
            OpcCampo {
                clave: false,
                max: 3,
                solo_numeros: true,
            },
        );
        self.ui.ayuda_si(
            campo,
            "Cuántos fabricar (de 1 a 999). Se hace uno cada 0,9 segundos.",
        );
        if let Some(f) = self.fabricacion.clone() {
            let t = f.estado();
            let caja = r(a.x, a.y - 20.0 - 18.0, a.w, 16.0);
            self.ui.rect(caja, Color::new(0.0, 0.0, 0.0, 0.75));
            self.ui.texto_caja(
                &t,
                caja,
                ui::Alin::Centro,
                11.0,
                rgb_c(120, 230, 120),
                true,
                ui::Trazo::Plano,
            );
            if self.ui.boton(boton, "Detener") {
                self.detener_fabricacion("");
            }
            return None;
        }
        let ok = self.ui.boton(boton, "Construir") || (enter && hay_sel);
        if ok {
            self.ui.foco = None;
            return Some(crate::fabricar::cantidad(texto));
        }
        None
    }

    // ------------------------------------------------------------------ frmComerciarUsu

    /// `frmComerciarUsu` (401×415): "Respuesta" (lo que ofrece el otro) a la izquierda y
    /// "Ofrecer" (objeto u oro de tu inventario) a la derecha.
    pub fn v_comercio_usu_clasico(&mut self) {
        let a = centrado(401.0, 415.0);
        if self.ventana(a, "Comerciar") {
            self.enviar(C::UserCommerceEnd);
            self.v.comercio_usu = None;
            return;
        }
        let Some(mut v) = self.v.comercio_usu.take() else {
            return;
        };
        // Picture1: el gráfico del ítem elegido.
        let pic = sub(a, 8.0, 4.0, 36.0, 36.0);
        self.ui.rect(pic, BLACK);
        if self.ui.medieval {
            self.ui.bisel(pic, false);
        }
        let grh = match (v.sel_otro, v.sel_inv) {
            (Some(_), _) => v.oferta_otro.as_ref().map(|i| i.grh).unwrap_or(0),
            (_, Some(i)) => self.inv.get(i).map(|i| i.grh).unwrap_or(0),
            _ => 0,
        };
        if grh > 0 {
            self.grh_ui(grh as i32, pic.x + 2.0, pic.y + 2.0, 32.0, 32.0, WHITE);
        }
        if v.esperando {
            let azul = if self.ui.medieval {
                Color::from_rgba(140, 180, 255, 255)
            } else {
                Color::from_rgba(0, 0, 255, 255)
            };
            self.ui.texto_centrado(
                "Esperando respuesta...",
                a.x + 200.0,
                a.y + 12.0,
                11.0,
                azul,
            );
        }
        if self.ui.boton(sub(a, 312.0, 4.0, 85.0, 25.0), "Cerrar") {
            self.enviar(C::UserCommerceEnd);
            return;
        }
        // Respuesta.
        let f1 = sub(a, 4.0, 40.0, 193.0, 365.0);
        self.ui.marco(f1, "Respuesta");
        let otro: Vec<String> = v.oferta_otro.iter().map(|i| i.nombre.clone()).collect();
        if let Some((i, _)) = self.ui.lista(
            sub(f1, 12.0, 32.0, 166.0, 264.0),
            &otro,
            v.sel_otro,
            &mut v.scroll_otro,
            FILA,
        ) {
            v.sel_otro = Some(i);
            v.sel_inv = None;
        }
        let cant = if v.sel_otro.is_some() {
            v.oferta_otro.as_ref().map(|i| i.cantidad).unwrap_or(0)
        } else {
            0
        };
        self.ui.texto(
            &format!("Cantidad: {cant}"),
            f1.x + 12.0,
            f1.y + 308.0,
            11.0,
            BLACK,
        );
        let hay = v.sel_otro.is_some() && v.oferta_otro.is_some();
        if self
            .ui
            .boton_ex(sub(f1, 12.0, 332.0, 82.0, 25.0), "Aceptar", hay)
        {
            self.enviar(C::UserCommerceOk);
        }
        if self
            .ui
            .boton_ex(sub(f1, 96.0, 332.0, 82.0, 25.0), "Rechazar", hay)
        {
            self.enviar(C::UserCommerceReject);
        }
        // Ofrecer.
        let f2 = sub(a, 204.0, 40.0, 193.0, 365.0);
        self.ui.marco(f2, "Ofrecer");
        for (oro, t, x) in [(false, "Objeto", 12.0), (true, "Oro", 96.0)] {
            let o = sub(f2, x, 16.0, 61.0, 13.0);
            if self.ui.medieval {
                let mut marcado = v.oro == oro;
                if self.ui.casilla(o.x, o.y, t, &mut marcado) {
                    v.oro = oro;
                }
                continue;
            }
            self.ui.rect(r(o.x, o.y, 12.0, 12.0), WHITE);
            self.ui.borde3d(r(o.x, o.y, 12.0, 12.0), false);
            if v.oro == oro {
                self.ui.rect(r(o.x + 4.0, o.y + 4.0, 4.0, 4.0), BLACK);
            }
            self.ui.texto(t, o.x + 16.0, o.y, 11.0, BLACK);
            if self.boton_fondo(o) {
                v.oro = oro;
            }
        }
        let inv: Vec<String> = self
            .inv
            .iter()
            .map(|i| {
                if i.vacio() {
                    String::new()
                } else {
                    i.nombre.clone()
                }
            })
            .collect();
        // C-198: la lista, un poco más baja para los botones de cantidad rápida.
        let l = sub(f2, 12.0, 32.0, 166.0, 242.0);
        if let Some((i, _)) = self.ui.lista(l, &inv, v.sel_inv, &mut v.scroll, FILA) {
            if !v.oro {
                v.sel_inv = Some(i);
                v.sel_otro = None;
            }
        }
        if v.oro {
            // `List1.Enabled = False`.
            self.ui.rect(
                r(l.x + 2.0, l.y + 2.0, l.w - 4.0, l.h - 4.0),
                Color::new(0.83, 0.82, 0.78, 0.6),
            );
        }
        let w = self.ui.ancho_texto("Cantidad:", 11.0);
        self.ui
            .texto("Cantidad:", f2.x + 93.0 - w, f2.y + 307.0, 11.0, BLACK);
        self.ui.campo(
            "cu.cant",
            sub(f2, 96.0, 304.0, 81.0, 19.0),
            &mut v.cantidad,
            NUMERO,
        );
        let max = if v.oro {
            Some(self.user.oro as i64)
        } else {
            v.sel_inv
                .and_then(|i| self.inv.get(i))
                .filter(|it| !it.vacio())
                .map(|it| it.cantidad as i64)
        };
        let techo = if v.oro {
            i32::MAX as i64
        } else {
            crate::cantidad_rapida::MAX_PILA
        };
        self.botones_cantidad(
            sub(f2, 12.0, 280.0, 166.0, 19.0),
            &mut v.cantidad,
            max,
            techo,
            true,
        );
        let n = v.cantidad.trim().parse::<i32>().unwrap_or(1).max(1);
        // Sin objeto elegido (ni oro) el botón no hacía nada: queda deshabilitado (C-148).
        let hay_obj = v
            .sel_inv
            .map(|i| self.inv.get(i).map(|it| !it.vacio()).unwrap_or(false))
            .unwrap_or(false);
        if self.ui.boton_ex(
            sub(f2, 12.0, 332.0, 166.0, 25.0),
            "Ofrecer",
            v.oro || hay_obj,
        ) {
            if v.oro {
                self.enviar(C::UserCommerceOffer {
                    slot: self.flag_oro,
                    amount: n,
                });
                v.mi_oferta = Some(("Oro".into(), n));
                v.esperando = true;
            } else if let Some(i) = v
                .sel_inv
                .filter(|&i| self.inv.get(i).map(|it| !it.vacio()).unwrap_or(false))
            {
                self.enviar(C::UserCommerceOffer {
                    slot: i as u8 + 1,
                    amount: n,
                });
                v.mi_oferta = Some((self.inv[i].nombre.clone(), n));
                v.esperando = true;
            }
        }
        if self.v.comercio_usu.is_none() {
            self.v.comercio_usu = Some(v);
        }
    }

    // ------------------------------------------------------------------ Listas (clanes, entrenador...)

    /// `frmGuildAdm` (clanes), `frmEntrenador`, `frmPeaceProp` y las listas de GM.
    pub fn v_lista_clasica(&mut self) {
        let Some(mut v) = self.v.lista.take() else {
            return;
        };
        let (a, lista) = match v.tipo {
            TipoLista::Clanes => (centrado(271.0, 226.0), r(24.0, 32.0, 217.0, 134.0)),
            TipoLista::Entrenador => (centrado(282.0, 247.0), r(52.0, 36.0, 166.0, 160.0)),
            TipoLista::Propuestas { .. } => (centrado(332.0, 193.0), r(8.0, 8.0, 313.0, 134.0)),
            _ => (centrado(332.0, 233.0), r(8.0, 8.0, 313.0, 173.0)),
        };
        let titulo = match v.tipo {
            TipoLista::Clanes => "Lista de Clanes Registrados".to_string(),
            TipoLista::Entrenador => "Seleccione la criatura".to_string(),
            _ => v.titulo.clone(),
        };
        if self.ventana(a, &titulo) {
            return;
        }
        if v.tipo == TipoLista::Clanes {
            self.ui.marco(sub(a, 8.0, 8.0, 257.0, 177.0), "Clanes");
        }
        if v.tipo == TipoLista::Entrenador {
            self.ui.texto_centrado(
                "¿Con qué criatura deseas combatir?",
                a.x + 142.0,
                a.y + 7.0,
                11.0,
                BLACK,
            );
        }
        if let Some((i, _)) = self.ui.lista(
            sub(a, lista.x, lista.y, lista.w, lista.h),
            &v.items,
            v.sel,
            &mut v.scroll,
            FILA,
        ) {
            v.sel = Some(i);
        }
        let sel = v.sel.and_then(|i| v.items.get(i).cloned());
        let mut cerrar = false;
        match v.tipo {
            TipoLista::Clanes => {
                cerrar = self.ui.boton(sub(a, 8.0, 192.0, 57.0, 25.0), "Cancelar");
                if self.ui.boton_ex(
                    sub(a, 72.0, 192.0, 97.0, 25.0),
                    "Solicitar Ingreso",
                    sel.is_some(),
                ) {
                    if let Some(g) = sel.clone() {
                        self.v.solicitud_clan = Some((g, String::new()));
                        self.ui.foco = Some(ui::id("sol.texto"));
                    }
                }
                if self
                    .ui
                    .boton_ex(sub(a, 176.0, 192.0, 89.0, 25.0), "Detalles", sel.is_some())
                {
                    if let Some(g) = sel {
                        self.enviar(C::GuildRequestDetails { unused: g });
                    }
                }
            }
            TipoLista::Entrenador => {
                if self
                    .ui
                    .boton_ex(sub(a, 52.0, 200.0, 114.0, 26.0), "Luchar", v.sel.is_some())
                {
                    if let Some(i) = v.sel {
                        self.enviar(C::Train {
                            pet_index: i as u8 + 1,
                        });
                        cerrar = true;
                    }
                }
                cerrar |= self.ui.boton(sub(a, 164.0, 200.0, 58.0, 26.0), "Salir");
            }
            TipoLista::Propuestas { alianza } => {
                let g = sel.unwrap_or_default();
                cerrar = self.ui.boton(sub(a, 8.0, 152.0, 65.0, 33.0), "Cerrar");
                if self
                    .ui
                    .boton_ex(sub(a, 88.0, 152.0, 65.0, 33.0), "Detalles", !g.is_empty())
                {
                    if alianza {
                        self.enviar(C::GuildAllianceDetails { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildPeaceDetails { guild: g.clone() });
                    }
                }
                if self
                    .ui
                    .boton_ex(sub(a, 168.0, 152.0, 65.0, 33.0), "Aceptar", !g.is_empty())
                {
                    if alianza {
                        self.enviar(C::GuildAcceptAlliance { guild: g.clone() });
                    } else {
                        self.enviar(C::GuildAcceptPeace { guild: g.clone() });
                    }
                    cerrar = true;
                }
                if self
                    .ui
                    .boton_ex(sub(a, 248.0, 152.0, 65.0, 33.0), "Rechazar", !g.is_empty())
                {
                    if alianza {
                        self.enviar(C::GuildRejectAlliance { guild: g });
                    } else {
                        self.enviar(C::GuildRejectPeace { guild: g });
                    }
                    cerrar = true;
                }
            }
            _ => {
                // Listas sin formulario propio en el fuente: lista y los botones de siempre.
                let y = a.h - 44.0;
                let hay = sel.is_some();
                match v.tipo {
                    TipoLista::Spawn => {
                        if self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Invocar", hay) {
                            if let Some(i) = v.sel {
                                self.enviar(C::SpawnCreature { npc: i as i16 + 1 });
                            }
                        }
                    }
                    TipoLista::Sos => {
                        let nombre = sel
                            .unwrap_or_default()
                            .split(" - ")
                            .next()
                            .unwrap_or("")
                            .to_string();
                        if self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Ir", hay) {
                            self.enviar(C::GoToChar {
                                user_name: nombre.clone(),
                            });
                        }
                        if self
                            .ui
                            .boton_ex(sub(a, 112.0, y, 97.0, 25.0), "Borrar", hay)
                        {
                            self.enviar(C::SOSRemove { user_name: nombre });
                            if let Some(i) = v.sel.take() {
                                v.items.remove(i);
                            }
                        }
                    }
                    TipoLista::Alineacion => {
                        let fundar = self.ui.boton_ex(sub(a, 8.0, y, 97.0, 25.0), "Fundar", hay);
                        if let Some(i) = v.sel.filter(|_| fundar) {
                            let tipo = [0u8, 1, 2, 4, 5][i.min(4)];
                            self.enviar(C::GuildFundate { clan_type: tipo });
                            cerrar = true;
                        }
                    }
                    _ => {}
                }
                cerrar |= self.ui.boton(sub(a, a.w - 105.0, y, 97.0, 25.0), "Cerrar");
            }
        }
        if cerrar {
            return;
        }
        if self.v.lista.is_none() {
            self.v.lista = Some(v);
        }
    }

    /// `frmGuildSol` (312×233): pedido de ingreso a un clan.
    pub fn v_solicitud_clan_clasica(&mut self) {
        let a = centrado(312.0, 233.0);
        let Some((clan, mut texto)) = self.v.solicitud_clan.take() else {
            return;
        };
        if self.ventana(a, "Ingreso") {
            return;
        }
        let aviso = format!(
            "Escribí una solicitud para ingresar a {clan}. El líder la leerá y decidirá si te acepta. Si tu solicitud es inapropiada podés ser sancionado."
        );
        for (i, l) in self
            .ui
            .envolver(&aviso, 265.0, 11.0)
            .iter()
            .enumerate()
            .take(6)
        {
            self.ui
                .texto_centrado(l, a.x + 148.0, a.y + 8.0 + i as f32 * 13.0, 11.0, BLACK);
        }
        self.ui.campo(
            "sol.texto",
            sub(a, 16.0, 96.0, 273.0, 81.0),
            &mut texto,
            TEXTO,
        );
        if self.ui.boton(sub(a, 16.0, 192.0, 57.0, 33.0), "Cancelar") {
            self.ui.foco = None;
            return;
        }
        if self.ui.boton(sub(a, 224.0, 192.0, 65.0, 33.0), "Enviar") {
            self.enviar(C::GuildRequestMembership {
                guild: clan,
                application: texto,
            });
            self.ui.foco = None;
            return;
        }
        self.v.solicitud_clan = Some((clan, texto));
    }

    /// `frmGuildLeader` (392×437).
    pub fn v_lider_clasico(&mut self) {
        let a = centrado(392.0, 437.0);
        if self.ventana(a, "Administración del Clan") {
            self.v.lider = None;
            return;
        }
        let Some(mut v) = self.v.lider.take() else {
            return;
        };
        // Clanes.
        let f = sub(a, 0.0, 0.0, 193.0, 153.0);
        self.ui.marco(f, "Clanes");
        if let Some((i, _)) = self.ui.lista(
            sub(f, 8.0, 16.0, 177.0, 95.0),
            &v.clanes,
            v.sel_clan,
            &mut v.s1,
            FILA,
        ) {
            v.sel_clan = Some(i);
        }
        if self.ui.boton_ex(
            sub(f, 8.0, 120.0, 177.0, 25.0),
            "Detalles",
            v.sel_clan.is_some(),
        ) {
            if let Some(c) = v.sel_clan.and_then(|i| v.clanes.get(i).cloned()) {
                self.enviar(C::GuildRequestDetails { unused: c });
            }
        }
        // Miembros.
        let f = sub(a, 192.0, 0.0, 193.0, 153.0);
        self.ui.marco(f, "Miembros");
        if let Some((i, _)) = self.ui.lista(
            sub(f, 8.0, 16.0, 177.0, 95.0),
            &v.miembros,
            v.sel_miembro,
            &mut v.s2,
            FILA,
        ) {
            v.sel_miembro = Some(i);
        }
        if self.ui.boton_ex(
            sub(f, 8.0, 120.0, 177.0, 25.0),
            "Detalles",
            v.sel_miembro.is_some(),
        ) {
            if let Some(m) = v.sel_miembro.and_then(|i| v.miembros.get(i).cloned()) {
                self.enviar(C::GuildMemberInfo { unused: m });
            }
        }
        // Noticias.
        let f = sub(a, 0.0, 152.0, 385.0, 105.0);
        self.ui.marco(f, "Noticias del clan");
        self.ui.campo(
            "lid.noticias",
            sub(f, 8.0, 16.0, 369.0, 49.0),
            &mut v.noticias,
            OpcCampo {
                clave: false,
                max: 400,
                solo_numeros: false,
            },
        );
        if self.ui.boton(sub(f, 8.0, 72.0, 369.0, 25.0), "Actualizar") {
            self.enviar(C::GuildUpdateNews {
                unused: v.noticias.clone(),
            });
        }
        // Solicitudes de ingreso.
        let f = sub(a, 0.0, 264.0, 193.0, 161.0);
        self.ui.marco(f, "Solicitudes de ingreso");
        if let Some((i, _)) = self.ui.lista(
            sub(f, 8.0, 16.0, 177.0, 56.0),
            &v.solicitudes,
            v.sel_sol,
            &mut v.s3,
            FILA,
        ) {
            v.sel_sol = Some(i);
        }
        if self.ui.boton_ex(
            sub(f, 8.0, 78.0, 177.0, 25.0),
            "Detalles",
            v.sel_sol.is_some(),
        ) {
            if let Some(s) = v.sel_sol.and_then(|i| v.solicitudes.get(i).cloned()) {
                self.enviar(C::GuildRequestJoinerInfo { user: s });
            }
        }
        self.ui.texto(
            &format!(
                "El clan cuenta con {} {}",
                v.miembros.len(),
                if v.miembros.len() == 1 {
                    "miembro"
                } else {
                    "miembros"
                }
            ),
            f.x + 8.0,
            f.y + 108.0,
            11.0,
            BLACK,
        );
        if self
            .ui
            .boton(sub(f, 8.0, 129.0, 177.0, 25.0), "Abrir elecciones")
        {
            self.enviar(C::GuildOpenElections);
        }
        // Botones de la derecha.
        if self.ui.boton(
            sub(a, 200.0, 262.0, 185.0, 33.0),
            "Editar códice o descripción",
        ) {
            self.v.fundar = Some(VFundar {
                paso: 2,
                ..Default::default()
            });
            self.ui.foco = Some(ui::id("fun.desc"));
        }
        if self.ui.boton(
            sub(a, 200.0, 296.0, 185.0, 33.0),
            "Editar URL de la web del clan",
        ) {
            self.v.fundar = Some(VFundar {
                paso: 3,
                ..Default::default()
            });
            self.ui.foco = Some(ui::id("fun.web"));
        }
        if self
            .ui
            .boton(sub(a, 200.0, 330.0, 185.0, 33.0), "Propuestas de paz")
        {
            self.v.lista = Some(VLista {
                titulo: "Ofertas de paz".into(),
                items: vec![],
                sel: None,
                scroll: 0,
                tipo: TipoLista::Propuestas { alianza: false },
            });
            self.enviar(C::GuildPeacePropList);
        }
        if self
            .ui
            .boton(sub(a, 200.0, 364.0, 185.0, 33.0), "Propuestas de alianzas")
        {
            self.v.lista = Some(VLista {
                titulo: "Ofertas de alianza".into(),
                items: vec![],
                sel: None,
                scroll: 0,
                tipo: TipoLista::Propuestas { alianza: true },
            });
            self.enviar(C::GuildAlliancePropList);
        }
        if self.ui.boton(sub(a, 200.0, 398.0, 185.0, 33.0), "Cerrar") {
            return;
        }
        self.v.lider = Some(v);
    }

    /// `frmGuildFoundation` (270×256) y después `frmGuildDetails` (456×455). Con `paso` 2 es
    /// `frmGuildDetails` para editar el códice (`ClanCodexUpdate`) y con 3 `frmGuildURL`.
    pub fn v_fundar_clasico(&mut self) {
        let Some(mut v) = self.v.fundar.take() else {
            return;
        };
        if v.paso == 3 {
            let a = centrado(409.0, 69.0);
            if self.ventana(a, "Sitio web del clan") {
                return;
            }
            self.ui.texto(
                "Dirección del sitio web del clan:",
                a.x + 8.0,
                a.y + 8.0,
                11.0,
                BLACK,
            );
            self.ui
                .campo("fun.web", sub(a, 8.0, 24.0, 393.0, 19.0), &mut v.web, TEXTO);
            if self.ui.boton(sub(a, 8.0, 48.0, 393.0, 17.0), "Aceptar") {
                self.enviar(C::GuildNewWebsite {
                    unused: v.web.clone(),
                });
                self.ui.foco = None;
                return;
            }
            self.v.fundar = Some(v);
            return;
        }
        if v.paso == 0 {
            let a = centrado(270.0, 256.0);
            if self.ventana(a, "Creación de un Clan") {
                return;
            }
            let f = sub(a, 8.0, 8.0, 257.0, 145.0);
            self.ui.marco(f, "Información básica");
            let txt = "Elegí con cuidado el nombre: no se puede cambiar. Tiene que ser apropiado; si no, el clan puede ser borrado por los administradores.";
            for (i, l) in self
                .ui
                .envolver(txt, 225.0, 11.0)
                .iter()
                .enumerate()
                .take(5)
            {
                self.ui
                    .texto(l, f.x + 16.0, f.y + 24.0 + i as f32 * 14.0, 11.0, BLACK);
            }
            self.ui
                .texto("Nombre del clan:", f.x + 16.0, f.y + 92.0, 11.0, BLACK);
            self.ui.campo(
                "fun.nombre",
                sub(f, 16.0, 108.0, 225.0, 19.0),
                &mut v.nombre,
                OpcCampo {
                    clave: false,
                    max: 30,
                    solo_numeros: false,
                },
            );
            let f = sub(a, 8.0, 160.0, 257.0, 57.0);
            self.ui.marco(f, "Sitio web del clan");
            self.ui.campo(
                "fun.web",
                sub(f, 16.0, 24.0, 225.0, 19.0),
                &mut v.web,
                TEXTO,
            );
            if self.ui.foco.is_none() {
                self.ui.foco = Some(ui::id("fun.nombre"));
            }
            if self.ui.boton(sub(a, 8.0, 224.0, 65.0, 25.0), "Cancelar") {
                self.ui.foco = None;
                return;
            }
            if self.ui.boton(sub(a, 200.0, 224.0, 65.0, 25.0), "Siguiente") {
                if v.nombre.trim().is_empty() {
                    self.mensaje("Ingrese un nombre para el clan.");
                } else {
                    v.paso = 1;
                    self.ui.foco = Some(ui::id("fun.desc"));
                }
            }
        } else {
            let a = centrado(456.0, 455.0);
            if self.ventana(a, "Detalles del Clan") {
                return;
            }
            let f = sub(a, 8.0, 0.0, 433.0, 129.0);
            self.ui.marco(f, "Descripción");
            self.ui.campo(
                "fun.desc",
                sub(f, 8.0, 24.0, 409.0, 97.0),
                &mut v.desc,
                TEXTO,
            );
            let f = sub(a, 8.0, 136.0, 433.0, 281.0);
            self.ui.marco(f, "Codex");
            let txt = "Escribí los mandamientos de tu clan (al menos 4). Son las reglas que tendrán que respetar sus miembros.";
            for (i, l) in self
                .ui
                .envolver(txt, 417.0, 11.0)
                .iter()
                .enumerate()
                .take(4)
            {
                self.ui
                    .texto_centrado(l, f.x + 216.0, f.y + 16.0 + i as f32 * 13.0, 11.0, BLACK);
            }
            for i in 0..8 {
                let mut c = std::mem::take(&mut v.codex[i]);
                self.ui.campo(
                    &format!("fun.codex{i}"),
                    sub(f, 24.0, 80.0 + i as f32 * 24.0, 377.0, 19.0),
                    &mut c,
                    TEXTO,
                );
                v.codex[i] = c;
            }
            if self.ui.boton(sub(a, 8.0, 424.0, 97.0, 25.0), "Cancelar") {
                self.ui.foco = None;
                return;
            }
            if self.ui.boton(sub(a, 344.0, 424.0, 97.0, 25.0), "Aceptar") {
                let llenos: Vec<String> = v
                    .codex
                    .iter()
                    .filter(|c| !c.trim().is_empty())
                    .cloned()
                    .collect();
                if llenos.len() < 4 {
                    self.mensaje("Debes definir al menos cuatro mandamientos.");
                } else if v.paso == 2 {
                    self.enviar(C::ClanCodexUpdate {
                        desc: v.desc.clone(),
                        codex: llenos.join("\0"),
                    });
                    self.ui.foco = None;
                    return;
                } else {
                    self.enviar(C::CreateNewGuild {
                        desc: v.desc.clone(),
                        guild_name: v.nombre.trim().to_string(),
                        site: v.web.clone(),
                        codex: llenos.join("\0"),
                    });
                    self.ui.foco = None;
                    return;
                }
            }
        }
        self.v.fundar = Some(v);
    }

    /// Textos del servidor (detalles de un clan, información de un personaje, ayuda): un
    /// formulario de Windows con un cuadro de texto, como `frmGuildBrief` / `frmCharInfo`.
    pub fn v_info_clasica(&mut self) {
        let Some((titulo, lineas)) = self.v.info.take() else {
            return;
        };
        let a = centrado(502.0, 420.0);
        if self.ventana(a, &titulo) {
            return;
        }
        let mut filas = Vec::new();
        for l in &lineas {
            if l.is_empty() {
                filas.push(String::new());
            } else {
                filas.extend(self.ui.envolver(l, a.w - 40.0, 11.0));
            }
        }
        let mut scroll = self.v.info_scroll;
        self.ui.lista(
            sub(a, 8.0, 8.0, 486.0, 370.0),
            &filas,
            None,
            &mut scroll,
            FILA,
        );
        self.v.info_scroll = scroll;
        if self.ui.boton(sub(a, 8.0, 388.0, 97.0, 25.0), "Cerrar") {
            self.v.info_scroll = 0;
            return;
        }
        if self.v.info.is_none() {
            self.v.info = Some((titulo, lineas));
        }
    }

    /// `frmUserRequest` (310×162).
    pub fn v_peticion_clasica(&mut self) {
        let Some(t) = self.v.peticion.take() else {
            return;
        };
        let a = centrado(310.0, 162.0);
        if self.ventana(a, "Petición") {
            return;
        }
        let c = sub(a, 8.0, 8.0, 289.0, 105.0);
        self.ui.rect(c, WHITE);
        self.ui.borde3d(c, false);
        for (i, l) in self.ui.envolver(&t, 280.0, 11.0).iter().enumerate().take(7) {
            self.ui
                .texto(l, c.x + 4.0, c.y + 3.0 + i as f32 * 14.0, 11.0, BLACK);
        }
        if self.ui.boton(sub(a, 8.0, 120.0, 289.0, 33.0), "Cerrar") {
            return;
        }
        self.v.peticion = Some(t);
    }
}

/// Solapas de Opciones (como `frmOpciones` del cliente de referencia, que ordena en
/// Jugabilidad / Audio / Video, más la configuración de teclas y la de macros).
const SOLAPAS: [&str; 8] = [
    "Jugabilidad",
    "Sonido",
    "Video",
    "Controles",
    "Macros",
    "Cuenta",
    "Consola",
    "Voz",
];
/// Solapa *Cuenta* (cambio de contraseña).
pub const SOLAPA_CUENTA: usize = 5;
/// Solapa *Consola* (qué mensajes se muestran, P-91).
pub const SOLAPA_CONSOLA: usize = 6;
/// Solapa *Voz* (C-238).
pub const SOLAPA_VOZ: usize = 7;
/// Cantidad de acciones (sin los macros) en [`crate::ventanas::teclas_editables`].
fn acciones_sin_macros() -> usize {
    let mut t = crate::config::Teclas::default();
    crate::ventanas::teclas_editables(&mut t).len() - crate::config::MAX_MACROS
}

impl App {
    /// Opciones de la interfaz clásica: una ventana con solapas y los controles alineados en
    /// grilla. Aceptar guarda en `coverao.toml`; Cancelar (o la X, o Escape) descarta.
    /// Opciones se cerró sin aceptar: los botones de tamaño agrandan la ventana en el
    /// momento, así que se vuelve al tamaño guardado.
    pub(crate) fn opciones_descartadas(&self, o: &VOpciones) {
        let v = &self.cfg.video;
        if !v.pantalla_completa && (o.cfg.video.ancho, o.cfg.video.alto) != (v.ancho, v.alto) {
            request_new_screen_size(v.ancho as f32, v.alto as f32);
        }
    }

    pub fn v_opciones(&mut self) {
        let Some(mut o) = self.v.opciones.take() else {
            return;
        };
        // C-276: el marco oscuro, con las secciones en una columna. La clásica exacta, como en Windows.
        let exacta = self.ui.windows;
        o.pestana = o.pestana.min(SOLAPAS.len() - 1);
        let (a, c, cerrar, toco);
        if exacta {
            a = crate::clasica::centrado_ventana(600.0, 440.0);
            cerrar = self.ventana(a, "Opciones");
            let w = (a.w - 20.0) / SOLAPAS.len() as f32;
            toco = (0..SOLAPAS.len()).find(|&i| self.ui.pestana(r(a.x + 10.0 + i as f32 * w, a.y + 8.0, w - 4.0, 24.0), SOLAPAS[i], o.pestana == i));
            c = r(a.x + 10.0, a.y + 40.0, a.w - 20.0, a.h - 84.0);
        } else {
            a = r(32.0, 70.0, 736.0, 456.0);
            let (x, y0) = self.ventana_oscura(a, "Opciones");
            cerrar = x || self.ui.escape;
            toco = (0..SOLAPAS.len()).find(|&i| self.ui.pestana(r(a.x + 18.0, y0 + 4.0 + i as f32 * 30.0, 108.0, 25.0), SOLAPAS[i], o.pestana == i));
            c = r(a.x + 138.0, y0, a.w - 156.0, 356.0);
        }
        if cerrar {
            self.ui.escape = false;
            self.ui.foco = None;
            self.fin_oscuro();
            self.opciones_descartadas(&o);
            return;
        }
        if let Some(i) = toco.filter(|&i| i != o.pestana) {
            o.pestana = i;
            o.esperando_tecla = None;
            o.raton_abierto = None;
            self.son.wav_nombre("click", 0);
        }
        match o.pestana {
            0 => self.op_jugabilidad(&mut o, c),
            1 => self.op_audio(&mut o, c),
            2 => self.op_video(&mut o, c),
            3 => self.op_teclas(&mut o, c),
            4 => self.op_macros(&mut o, c),
            SOLAPA_CONSOLA => self.op_consola(&mut o, c),
            SOLAPA_VOZ => self.op_voz(&mut o, c),
            _ => self.op_cuenta(&mut o, c),
        }
        let yb = a.y + a.h - 36.0;
        let nota = r(c.x, yb, 330.0, 26.0);
        self.ui.texto_caja(
            "Los cambios se guardan al aceptar.",
            nota,
            ui::Alin::Izq,
            11.0,
            ui::C_GRIS,
            false,
            ui::Trazo::Plano,
        );
        // Las carpetas (para soporte) en la ayuda de la nota, no ocupando lugar en la solapa.
        let carpetas = format!(
            "Configuración: {}\nRecursos: {}",
            self.ruta_cfg.display(),
            self.r.dir.display()
        );
        self.ui.ayuda_si(nota, &carpetas);
        let fin = c.x + c.w;
        let cancelar = self.ui.boton(r(fin - 216.0, yb, 104.0, 26.0), "Cancelar");
        let aceptar = self.ui.boton(r(fin - 104.0, yb, 104.0, 26.0), "Aceptar");
        self.fin_oscuro();
        if cancelar {
            self.ui.foco = None;
            self.opciones_descartadas(&o);
            return;
        }
        if aceptar || o.aceptar {
            let foco = self.ui.foco.filter(|_| o.aceptar);
            let abrir = o.abrir_macro;
            self.aplicar_opciones(o.cfg);
            self.ui.foco = foco;
            if let Some(i) = abrir {
                self.abrir_macro(i);
            }
            return;
        }
        self.v.opciones = Some(o);
    }

    /// *Consola*: qué mensajes se muestran (P-91).
    pub(crate) fn op_consola(&mut self, o: &mut VOpciones, c: R) {
        let f = r(c.x, c.y, c.w, 236.0);
        self.ui.marco(f, "Mensajes que se muestran");
        let k = &mut o.cfg.consola;
        let casillas: [(&str, &mut bool); 8] = [
            ("Lo que pegás y lanzás", &mut k.dados),
            ("Lo que te pegan y te lanzan", &mut k.recibidos),
            ("Golpes que no llegan: el rival falla, los parás o no apuñalaste", &mut k.fallos),
            ("Experiencia y oro que ganás", &mut k.ganancias),
            ("Resultado de cada intento al trabajar (pesca, tala, minería...)", &mut k.trabajo),
            ("Palabras mágicas de los hechizos (ya salen sobre la cabeza)", &mut k.palabras_magicas),
            ("Avisos de que no se pudo (muy lejos, sin maná, sin energía...)", &mut k.no_se_pudo),
            ("Guardado del mundo", &mut k.servidor),
        ];
        for (i, (t, v)) in casillas.into_iter().enumerate() {
            self.ui.casilla(f.x + 12.0, f.y + 24.0 + i as f32 * 25.0, t, v);
        }
        let f2 = r(c.x, f.y + f.h + 10.0, c.w, 54.0);
        self.ui.marco(f2, "Repetidos");
        self.ui.casilla(
            f2.x + 12.0,
            f2.y + 24.0,
            "Juntar los mensajes iguales en una línea, con la cuenta: (x5)",
            &mut o.cfg.consola.agrupar,
        );
        // C-271: el tamaño de la letra.
        let y = f2.y + f2.h + 10.0;
        self.ui.texto("Letra", c.x + 150.0, y + 5.0, 12.0, ui::M_TEXTO);
        for (i, t) in crate::mensajes::LETRAS.into_iter().enumerate() {
            let b = r(c.x + 188.0 + i as f32 * 66.0, y, 62.0, 22.0);
            if self.ui.pestana(b, t, o.cfg.consola.letra as usize == i) {
                o.cfg.consola.letra = i as u8;
            }
        }
        if self
            .ui
            .boton(r(c.x, y, 130.0, 22.0), "Por defecto")
        {
            o.cfg.consola = crate::mensajes::Consola {
                solapa: o.cfg.consola.solapa.clone(),
                ..Default::default()
            };
        }
    }

    fn op_jugabilidad(&mut self, o: &mut VOpciones, c: R) {
        // Dos columnas iguales arriba (interfaz | general), el servidor en una fila y los
        // botones de información en una grilla de 3 × 2 del mismo ancho.
        let paso = 18.0;
        let col = (c.w - 10.0) / 2.0;
        let f = r(c.x, c.y, col, 182.0);
        self.ui.marco(f, "Interfaz");
        let mut clasica = o.cfg.juego.interfaz != "nueva";
        let mut y = f.y + 20.0;
        self.ui
            .casilla(f.x + 12.0, y, "Interfaz clásica", &mut clasica);
        o.cfg.juego.interfaz = if clasica { "clasica" } else { "nueva" }.to_string();
        let casillas_izq: [(&str, &mut bool); 8] = [
            ("Nombres de los personajes", &mut o.cfg.juego.nombres),
            // C-243 (P-160): sin marcar, sólo con el mouse encima.
            ("Nombres de criaturas siempre", &mut o.cfg.juego.nombres_criaturas),
            ("Nombre del mapa al entrar", &mut o.cfg.juego.nombre_mapa),
            // C-210 (P-88).
            ("Textos que entran subiendo", &mut o.cfg.juego.textos_animados),
            // P-89.
            ("Tiempo de parálisis de las criaturas", &mut o.cfg.juego.tiempo_paralisis),
            (
                "Barra de atajos (teclas 1 a 0)",
                &mut o.cfg.juego.barra_atajos,
            ),
            ("Consejo al entrar al juego", &mut o.cfg.juego.consejos),
            // C-248 (D-550).
            ("Aspectos de los demás", &mut o.cfg.juego.ver_aspectos),
        ];
        for (t, v) in casillas_izq {
            y += paso;
            self.ui.casilla(f.x + 12.0, y, t, v);
        }

        let f2 = r(c.x + col + 10.0, c.y, col, 182.0);
        self.ui.marco(f2, "General");
        let casillas_der: [(&str, &mut bool); 6] = [
            ("Mostrar FPS", &mut o.cfg.video.mostrar_fps),
            (
                "Preguntar cantidad al tirar",
                &mut o.cfg.juego.confirmar_tirar,
            ),
            (
                "Recordar el nombre de la cuenta",
                &mut o.cfg.cuenta.recordar,
            ),
            (
                "Buscar actualizaciones al abrir",
                &mut o.cfg.juego.actualizar_al_iniciar,
            ),
            ("Las flechas caminan", &mut o.cfg.teclas.flechas_tambien),
            ("WASD también camina", &mut o.cfg.teclas.wasd),
        ];
        for (k, (t, v)) in casillas_der.into_iter().enumerate() {
            self.ui
                .casilla(f2.x + 12.0, f2.y + 20.0 + k as f32 * paso, t, v);
        }

        self.op_informacion(o, r(c.x, c.y + 192.0, c.w, 92.0));
    }

    /// A qué servidor se entra: casi nadie lo cambia.
    fn op_servidor(&mut self, o: &mut VOpciones, f3: R) {
        self.ui.marco(f3, "Servidor");
        let y = f3.y + 20.0;
        self.ui.texto_caja(
            "Dirección",
            r(f3.x + 12.0, y, 64.0, 21.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TEXTO,
            false,
            ui::Trazo::Plano,
        );
        self.ui.campo(
            "op.ip",
            r(f3.x + 80.0, y, 230.0, 21.0),
            &mut o.cfg.servidor.ip,
            OpcCampo {
                clave: false,
                max: 60,
                solo_numeros: false,
            },
        );
        self.ui.texto_caja(
            "Puerto",
            r(f3.x + 328.0, y, 50.0, 21.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TEXTO,
            false,
            ui::Trazo::Plano,
        );
        let mut p = o.cfg.servidor.puerto.to_string();
        self.ui.campo(
            "op.puerto",
            r(f3.x + 380.0, y, 70.0, 21.0),
            &mut p,
            OpcCampo {
                clave: false,
                max: 5,
                solo_numeros: true,
            },
        );
        if let Ok(v) = p.parse() {
            o.cfg.servidor.puerto = v;
        }
        if self
            .ui
            .boton(r(f3.x + f3.w - 108.0, y, 96.0, 21.0), "Por defecto")
        {
            o.cfg.servidor = Default::default();
        }
        self.ui.ayuda_si(
            r(f3.x, f3.y, f3.w - 120.0, f3.h),
            "El cambio de servidor se usa la próxima vez que conectes.",
        );
    }

    /// Marco *Información* de Opciones: mapa, ayuda, página web, cambiar
    /// la contraseña, mensajes predefinidos y consejo, en una grilla de 3 × 2.
    pub(crate) fn op_informacion(&mut self, o: &mut VOpciones, f4: R) {
        self.ui.marco(f4, "Información");
        let bw = (f4.w - 24.0 - 2.0 * 10.0) / 3.0;
        let jugando = self.pantalla == Pantalla::Juego && self.logged;
        let botones = [
            "Mapa del juego",
            "Ayuda",
            "Página web",
            "Cambiar contraseña",
            "Mensajes predefinidos",
            "Ver un consejo",
        ];
        let ayudas = [
            "El mapa del mundo (también con clic en el minimapa)",
            "Los comandos del juego (/AYUDA)",
            &if self.cfg.sitio().is_empty() {
                format!("La página de {NOMBRE_JUEGO} todavía no está en línea")
            } else {
                format!("Abre la página de {NOMBRE_JUEGO} en el navegador")
            },
            "Solapa Cuenta",
            "Los 10 mensajes que se dicen con Alt+Mayús+1 a 0",
            "Un consejo al azar",
        ];
        let hay_sitio = crate::pantalla::url_valida(self.cfg.sitio());
        for (k, t) in botones.iter().enumerate() {
            let b = r(
                f4.x + 12.0 + (k % 3) as f32 * (bw + 10.0),
                f4.y + 22.0 + (k / 3) as f32 * 32.0,
                bw,
                26.0,
            );
            self.ui.ayuda_si(b, ayudas[k]);
            if self.ui.boton_ex(b, t, if k == 2 { hay_sitio } else { jugando || k == 3 }) {
                match k {
                    0 => {
                        self.v.mapa = true;
                        self.v.mapa_capa = 2;
                        o.aceptar = true;
                    }
                    1 => {
                        self.comando("/AYUDA");
                        o.aceptar = true;
                    }
                    2 => {
                        // El botón "Sitio" del `frmLauncher`.
                        let url = self.cfg.sitio().to_string();
                        match crate::pantalla::abrir_url(&url) {
                            Ok(()) => self.aviso(format!("Abriendo {url} en el navegador.")),
                            Err(_) => self.aviso(format!("Página web: {url}")),
                        }
                    }
                    3 => {
                        o.pestana = SOLAPA_CUENTA;
                        self.ui.foco = Some(ui::id("op.clave0"));
                    }
                    // `frmMessageTxt` y `frmtip`.
                    4 => {
                        self.comando("/MENSAJES");
                        o.aceptar = true;
                    }
                    _ => {
                        self.comando("/CONSEJO");
                        o.aceptar = true;
                    }
                }
            }
        }
    }

    /// Solapa *Cuenta*: cambiar la contraseña (`frmNewPassword` del cliente viejo: actual,
    /// nueva y repetir; manda `ChangePassword`, Protocol.bas:6003).
    pub(crate) fn op_cuenta(&mut self, o: &mut VOpciones, c: R) {
        self.op_codigo(r(c.x, c.y + 184.0, c.w, 110.0));
        self.op_servidor(o, r(c.x, c.y + 302.0, c.w, 52.0));
        let f = r(c.x, c.y, c.w, 176.0);
        self.ui.marco(f, "Cambiar contraseña");
        let etiquetas = ["Contraseña actual", "Contraseña nueva", "Repetir la nueva"];
        let mut enter = false;
        for (k, t) in etiquetas.iter().enumerate() {
            let y = f.y + 24.0 + k as f32 * 30.0;
            self.ui.texto_caja(
                t,
                r(f.x + 14.0, y, 140.0, 21.0),
                ui::Alin::Izq,
                12.0,
                ui::C_TEXTO,
                false,
                ui::Trazo::Plano,
            );
            enter |= self.ui.campo(
                &format!("op.clave{k}"),
                r(f.x + 160.0, y, 220.0, 21.0),
                &mut o.claves[k],
                OpcCampo {
                    clave: true,
                    max: 30,
                    solo_numeros: false,
                },
            );
        }
        let jugando = self.pantalla == Pantalla::Juego && self.logged;
        let esperando = self.clave_pedida.is_some();
        let b = r(f.x + 160.0, f.y + 118.0, 220.0, 26.0);
        let cambiar = self.ui.boton_ex(
            b,
            if esperando {
                "Esperando al servidor…"
            } else {
                "Cambiar contraseña"
            },
            jugando && !esperando,
        ) || (enter && jugando && !esperando);
        let nota = if jugando {
            "Se cambia la contraseña de la cuenta con la que entraste. La respuesta del servidor aparece en la consola."
        } else {
            "Entrá al juego con un personaje para cambiar la contraseña de la cuenta."
        };
        for (k, l) in self
            .ui
            .envolver(nota, f.w - 28.0, 11.0)
            .iter()
            .enumerate()
            .take(2)
        {
            self.ui.texto(
                l,
                f.x + 14.0,
                f.y + 150.0 + k as f32 * 13.0,
                11.0,
                ui::C_GRIS,
            );
        }
        let cuenta = if self.cuenta.trim().is_empty() {
            "(sin conectar)".to_string()
        } else {
            self.cuenta.trim().to_string()
        };
        self.ui.texto_caja(
            &format!("Cuenta: {cuenta}"),
            r(f.x + 14.0, f.y + 122.0, 140.0, 16.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TITULO,
            false,
            ui::Trazo::Plano,
        );
        if cambiar {
            if let Some(error) = crate::cuenta::validar_cambio_clave(&o.claves) {
                self.mensaje(error);
                return;
            }
            let [actual, nueva, _] = std::mem::take(&mut o.claves);
            self.clave_pedida = Some(nueva.clone());
            self.enviar_con_clave(C::ChangePassword {
                old_pass: actual,
                new_pass: nueva,
            });
            self.ui.foco = None;
        }
    }

    fn op_audio(&mut self, o: &mut VOpciones, c: R) {
        // Como el marco "Sonidos" de `frmOpciones`: cada sonido con su casilla y su volumen.
        let f = r(c.x, c.y, c.w, 176.0);
        self.ui.marco(f, "Sonido");
        let barra = |y: f32| r(f.x + 190.0, y, f.w - 270.0, 18.0);
        let mut y = f.y + 22.0;
        self.ui.casilla(
            f.x + 12.0,
            y,
            "Efectos de sonido",
            &mut o.cfg.sonido.efectos,
        );
        y += 24.0;
        self.ui.texto_caja(
            "Volumen de efectos",
            r(f.x + 32.0, y, 150.0, 18.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TEXTO,
            false,
            ui::Trazo::Plano,
        );
        let hab = o.cfg.sonido.efectos;
        self.ui
            .deslizador(barra(y), &mut o.cfg.sonido.volumen_efectos, hab);
        let t = format!("{}%", o.cfg.sonido.volumen_efectos);
        self.ui.texto_caja(
            &t,
            r(f.x + f.w - 70.0, y, 50.0, 18.0),
            ui::Alin::Der,
            12.0,
            ui::C_TEXTO,
            true,
            ui::Trazo::Plano,
        );
        y += 24.0;
        if hab {
            self.ui.casilla(
                f.x + 32.0,
                y,
                "Efecto de navegación (el agua al andar en barco)",
                &mut o.cfg.sonido.navegacion,
            );
        } else {
            self.ui.tilde_gris(
                f.x + 32.0,
                y,
                "Efecto de navegación (el agua al andar en barco)",
            );
        }
        y += 34.0;
        self.ui.casilla(
            f.x + 12.0,
            y,
            "Música (M la prende y apaga)",
            &mut o.cfg.sonido.musica,
        );
        y += 24.0;
        self.ui.texto_caja(
            "Volumen de música",
            r(f.x + 32.0, y, 150.0, 18.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TEXTO,
            false,
            ui::Trazo::Plano,
        );
        let hab = o.cfg.sonido.musica;
        self.ui
            .deslizador(barra(y), &mut o.cfg.sonido.volumen_musica, hab);
        let t = format!("{}%", o.cfg.sonido.volumen_musica);
        self.ui.texto_caja(
            &t,
            r(f.x + f.w - 70.0, y, 50.0, 18.0),
            ui::Alin::Der,
            12.0,
            ui::C_TEXTO,
            true,
            ui::Trazo::Plano,
        );

        let f2 = r(c.x, c.y + 186.0, c.w, 70.0);
        self.ui.marco(f2, "Probar");
        // Suena con el volumen elegido aunque todavía no se haya aceptado.
        if self.ui.boton_ex(
            r(f2.x + 12.0, f2.y + 22.0, 150.0, 26.0),
            "Probar un efecto",
            o.cfg.sonido.efectos,
        ) {
            let antes = (self.son.efectos, self.son.volumen_efectos);
            self.son.efectos = true;
            self.son.volumen_efectos = o.cfg.sonido.volumen_efectos.min(100) as f32 / 100.0;
            self.son.wav_nombre("click", 0);
            self.son.atender();
            (self.son.efectos, self.son.volumen_efectos) = antes;
        }
        let nota = "Cada ciudad y cada tipo de zona tiene su música. Está en la carpeta Musica del juego: en pistas.txt se puede cambiar cuál suena en cada mapa.";
        for (k, l) in self
            .ui
            .envolver(nota, f2.w - 196.0, 11.0)
            .iter()
            .enumerate()
            .take(3)
        {
            self.ui.texto(
                l,
                f2.x + 176.0,
                f2.y + 16.0 + k as f32 * 14.0,
                11.0,
                ui::C_GRIS,
            );
        }
    }

    fn op_video(&mut self, o: &mut VOpciones, c: R) {
        let col = (c.w - 10.0) / 2.0;
        let alto = 178.0;
        let nota = |app: &mut App, t: &str, x: f32, y: f32, w: f32| {
            app.ui.texto_caja(
                t,
                r(x, y, w, 14.0),
                ui::Alin::Izq,
                11.0,
                ui::C_GRIS,
                false,
                ui::Trazo::Plano,
            );
        };
        let f = r(c.x, c.y, col, alto);
        self.ui.marco(f, "Calidad de la interfaz");
        let mut mejorada = o.cfg.video.clasica_mejorada;
        let mut exacta = !mejorada;
        if self.ui.casilla(
            f.x + 12.0,
            f.y + 22.0,
            "Clásico mejorado (nítido)",
            &mut mejorada,
        ) {
            o.cfg.video.clasica_mejorada = true;
        }
        nota(
            self,
            "Mismo dibujo, reescalado nítido y textos con sombra.",
            f.x + 31.0,
            f.y + 40.0,
            f.w - 40.0,
        );
        if self.ui.casilla(
            f.x + 12.0,
            f.y + 66.0,
            "Clásico exacto (como el viejo)",
            &mut exacta,
        ) {
            o.cfg.video.clasica_mejorada = false;
        }
        nota(
            self,
            "La imagen de 800×600 estirada y ventanas grises.",
            f.x + 31.0,
            f.y + 84.0,
            f.w - 40.0,
        );
        self.ui.casilla(
            f.x + 12.0,
            f.y + 110.0,
            "Suavizar el mundo al agrandarlo",
            &mut o.cfg.video.suavizado,
        );
        nota(
            self,
            "Sin marcar, los píxeles se ven más marcados.",
            f.x + 31.0,
            f.y + 128.0,
            f.w - 40.0,
        );

        let f2 = r(c.x + col + 10.0, c.y, col, alto);
        self.ui.marco(f2, "Pantalla");
        // Tres modos excluyentes (ver `pantalla.rs`).
        let modo = o.cfg.modo_pantalla();
        let modos = [
            (crate::pantalla::Modo::Ventana, "Ventana"),
            (crate::pantalla::Modo::Completa, "Pantalla completa"),
            (crate::pantalla::Modo::SinBordes, "Completa sin bordes"),
        ];
        for (k, (m, t)) in modos.iter().enumerate() {
            let mut marcado = modo == *m;
            if self
                .ui
                .casilla(f2.x + 12.0, f2.y + 22.0 + k as f32 * 20.0, t, &mut marcado)
            {
                o.cfg.video.pantalla_completa = *m != crate::pantalla::Modo::Ventana;
                // Elegir "Ventana" no olvida qué completa usa Alt+Enter (C-146).
                if *m != crate::pantalla::Modo::Ventana {
                    o.cfg.video.sin_bordes = *m == crate::pantalla::Modo::SinBordes;
                }
            }
        }
        nota(
            self,
            "Sin bordes: no se congela al compartir pantalla.",
            f2.x + 31.0,
            f2.y + 80.0,
            f2.w - 40.0,
        );
        self.ui.ayuda_si(r(f2.x + 12.0, f2.y + 60.0, f2.w - 24.0, 34.0), "Ventana sin decoración del tamaño del monitor (Discord, Meet). No cambia la resolución del monitor. Alt+Enter alterna entre la ventana y la completa elegida (sin bordes, de fábrica).");
        self.ui.casilla(
            f2.x + 12.0,
            f2.y + 102.0,
            "Sincronización vertical (al reiniciar)",
            &mut o.cfg.video.vsync,
        );
        self.ui.texto_caja(
            "Límite de FPS",
            r(f2.x + 12.0, f2.y + 124.0, 100.0, 16.0),
            ui::Alin::Izq,
            12.0,
            ui::C_TEXTO,
            false,
            ui::Trazo::Plano,
        );
        let opciones = [0u32, 30, 60, 120, 144];
        let bw = (f2.w - 24.0 - 4.0 * 4.0) / 5.0;
        for (k, v) in opciones.iter().enumerate() {
            let t = if *v == 0 {
                "Libre".to_string()
            } else {
                v.to_string()
            };
            let b = r(f2.x + 12.0 + k as f32 * (bw + 4.0), f2.y + 144.0, bw, 24.0);
            let elegido = o.cfg.video.fps_maximo == *v;
            if self.ui.boton(b, &t) {
                o.cfg.video.fps_maximo = *v;
            }
            if elegido {
                self.ui.borde(b, ui::M_TITULO);
            }
        }

        let f3 = r(c.x, c.y + alto + 10.0, c.w, 84.0);
        self.ui.marco(f3, "Tamaño de la ventana");
        let tamanos = [
            (800u32, 600u32),
            (1024, 768),
            (1280, 960),
            (1440, 1080),
            (1600, 1200),
        ];
        let bw = (f3.w - 24.0 - 4.0 * 8.0) / 5.0;
        for (k, (w, h)) in tamanos.iter().enumerate() {
            let b = r(f3.x + 12.0 + k as f32 * (bw + 8.0), f3.y + 22.0, bw, 26.0);
            if self.ui.boton(b, &format!("{w} × {h}")) {
                o.cfg.video.ancho = *w;
                o.cfg.video.alto = *h;
                if !o.cfg.video.pantalla_completa {
                    request_new_screen_size(*w as f32, *h as f32);
                }
            }
            if o.cfg.video.ancho == *w && o.cfg.video.alto == *h {
                self.ui.borde(b, ui::M_TITULO);
            }
        }
        let t = format!(
            "Al abrir: {} × {}. Ahora: {:.0} × {:.0}. También se agranda arrastrando el borde de la ventana.",
            o.cfg.video.ancho,
            o.cfg.video.alto,
            screen_width(),
            screen_height()
        );
        nota(self, &t, f3.x + 12.0, f3.y + 58.0, f3.w - 24.0);

        let f4 = r(c.x, c.y + alto + 104.0, c.w, 62.0);
        self.ui.marco(f4, "Cursor");
        self.ui.casilla(f4.x + 12.0, f4.y + 22.0, "Cursores del juego (guantelete, mira para hechizos y flechas, herramienta al trabajar)", &mut o.cfg.video.cursor_propio);
        nota(
            self,
            "Sin marcar se usa la flecha del sistema.",
            f4.x + 31.0,
            f4.y + 40.0,
            f4.w - 40.0,
        );
    }

    /// Una caja con el nombre de una tecla; clic y se aprieta la nueva. Roja si la usa otra
    /// acción.
    fn caja_tecla(
        &mut self,
        o: &mut VOpciones,
        b: R,
        indice: usize,
        valor: &str,
        repetida: Option<&str>,
    ) {
        let esperando = o.esperando_tecla == Some(indice);
        let t = if esperando {
            "Apretá una tecla…".to_string()
        } else if valor.is_empty() {
            "(ninguna)".into()
        } else {
            crate::teclas::nombre_visible(valor)
        };
        let fondo = if esperando {
            ui::M_SELEC
        } else if self.ui.medieval {
            Color::new(0.0, 0.0, 0.0, 0.7)
        } else {
            WHITE
        };
        let fondo = if esperando && self.ui.windows {
            ui::W_SELEC
        } else {
            fondo
        };
        self.ui.rect(b, fondo);
        self.ui.borde3d(b, false);
        let col = if esperando {
            WHITE
        } else if repetida.is_some() {
            Color::from_rgba(255, 90, 80, 255)
        } else if valor.is_empty() {
            ui::C_GRIS
        } else {
            ui::C_TEXTO
        };
        let tam = if self.ui.ancho_texto_ex(&t, 12.0, true) > b.w - 6.0 { 10.0 } else { 12.0 };
        self.ui.texto_caja(
            &t,
            b,
            ui::Alin::Centro,
            tam,
            col,
            !valor.is_empty() && !esperando,
            ui::Trazo::Plano,
        );
        if let Some(otra) = repetida {
            self.ui.ayuda_si(
                b,
                &format!(
                    "{} también la usa: {otra}\nSi un macro tiene acción, su tecla gana.",
                    crate::teclas::nombre_visible(valor)
                ),
            );
        } else {
            self.ui.ayuda_si(
                b,
                "Clic y apretá la tecla nueva (Escape cancela, Retroceso la borra)",
            );
        }
        if self.boton_fondo(b) {
            o.esperando_tecla = Some(indice);
        }
    }

    /// Nombres y teclas de todas las acciones (con los macros al final) y, para cada una, otra
    /// acción que use la misma tecla.
    fn teclas_y_repetidas(
        o: &mut VOpciones,
    ) -> (Vec<(&'static str, String)>, Vec<Option<&'static str>>) {
        let campos = crate::ventanas::teclas_editables(&mut o.cfg.teclas);
        let lista: Vec<(&'static str, String)> =
            campos.iter().map(|(n, v)| (*n, (**v).clone())).collect();
        drop(campos);
        // La tecla de un macro sin acción no tapa nada (la F hace lo suyo); con acción gana el
        // macro, así que choca con la otra.
        let base = acciones_sin_macros();
        let cuenta =
            |i: usize| i < base || o.cfg.macros.get(i - base).is_some_and(|m| m.accion != 0);
        let rep = lista
            .iter()
            .enumerate()
            .map(|(i, (_, v))| {
                if v.is_empty() || !cuenta(i) {
                    return None;
                }
                lista
                    .iter()
                    .enumerate()
                    .find(|(j, (_, w))| *j != i && cuenta(*j) && w.eq_ignore_ascii_case(v))
                    .map(|(_, (n, _))| *n)
            })
            .collect();
        (lista, rep)
    }

    /// Atiende la tecla que se está asignando (`frmCustomKeys`).
    fn capturar_tecla(&mut self, o: &mut VOpciones) {
        let Some(i) = o.esperando_tecla else { return };
        if is_key_pressed(KeyCode::Escape) {
            o.esperando_tecla = None;
            self.ui.escape = false;
        } else if is_key_pressed(KeyCode::Backspace) {
            let mut campos = crate::ventanas::teclas_editables(&mut o.cfg.teclas);
            campos[i].1.clear();
            o.esperando_tecla = None;
        } else if let Some(k) = crate::teclas::todas().find(|k| is_key_pressed(*k)) {
            if let Some(nombre) = crate::teclas::tecla_a_nombre(k) {
                let mut campos = crate::ventanas::teclas_editables(&mut o.cfg.teclas);
                *campos[i].1 = nombre.to_string();
            }
            o.esperando_tecla = None;
        }
        self.ui.enter = false;
    }

    fn op_teclas(&mut self, o: &mut VOpciones, c: R) {
        self.op_raton(o, c);
        let (lista, rep) = Self::teclas_y_repetidas(o);
        let n = acciones_sin_macros();
        const COLUMNAS: usize = 3;
        let por_col = n.div_ceil(COLUMNAS);
        let y0 = c.y + Self::ALTO_RATON + 8.0;
        let f = r(c.x, y0, c.w, c.h - 38.0 - Self::ALTO_RATON - 8.0);
        self.ui.marco(f, "Teclas");
        let col = (f.w - 14.0) / COLUMNAS as f32;
        for (i, (nombre, valor)) in lista.iter().enumerate().take(n) {
            let x = f.x + 12.0 + (i / por_col) as f32 * col;
            let y = f.y + 17.0 + (i % por_col) as f32 * 20.6;
            self.ui.texto_caja(
                nombre,
                r(x, y, 106.0, 18.0),
                ui::Alin::Izq,
                11.0,
                ui::C_TEXTO,
                false,
                ui::Trazo::Plano,
            );
            self.caja_tecla(o, r(x + 106.0, y, col - 116.0, 18.0), i, valor, rep[i]);
        }
        let yb = c.y + c.h - 28.0;
        if self.ui.boton(r(c.x, yb, 170.0, 26.0), "Controles por defecto") {
            let (wasd, macros) = (o.cfg.teclas.wasd, o.cfg.teclas.macros.clone());
            o.cfg.teclas = Default::default();
            o.cfg.teclas.wasd = wasd;
            o.cfg.teclas.macros = macros;
            o.cfg.raton = Default::default();
            o.esperando_tecla = None;
        }
        self.ui.texto_caja(
            "Los macros que armes en la solapa Macros también se pueden poner en el mouse.",
            r(c.x + 182.0, yb, c.w - 182.0, 26.0),
            ui::Alin::Izq,
            11.0,
            ui::C_GRIS,
            false,
            ui::Trazo::Plano,
        );
        self.capturar_tecla(o);
        self.op_raton_lista(o, c);
    }

    fn op_macros(&mut self, o: &mut VOpciones, c: R) {
        let (lista, rep) = Self::teclas_y_repetidas(o);
        let base = acciones_sin_macros();
        let f = r(c.x, c.y, c.w, c.h - 38.0);
        self.ui.marco(f, "Macros (los 11 cuadros de abajo)");
        let (x_tecla, x_accion, x_auto) = (f.x + 74.0, f.x + 170.0, f.x + f.w - 150.0);
        let y0 = f.y + 18.0;
        for (x, t) in [
            (f.x + 12.0, "Macro"),
            (x_tecla, "Tecla"),
            (x_accion, "Acción"),
            (x_auto, "Auto-usar (mantener)"),
        ] {
            self.ui.texto_caja(
                t,
                r(x, y0, 150.0, 14.0),
                ui::Alin::Izq,
                11.0,
                ui::C_TITULO,
                true,
                ui::Trazo::Plano,
            );
        }
        o.cfg
            .macros
            .resize(crate::config::MAX_MACROS, Default::default());
        for i in 0..crate::config::MAX_MACROS {
            let y = y0 + 18.0 + i as f32 * 21.0;
            self.ui.texto_caja(
                &format!("Macro {}", i + 1),
                r(f.x + 12.0, y, 60.0, 18.0),
                ui::Alin::Izq,
                12.0,
                ui::C_TEXTO,
                false,
                ui::Trazo::Plano,
            );
            let (_, valor) = &lista[base + i];
            self.caja_tecla(o, r(x_tecla, y, 86.0, 18.0), base + i, valor, rep[base + i]);
            let m = o.cfg.macros[i].clone();
            let desc = {
                let antes = std::mem::replace(&mut self.cfg.macros, o.cfg.macros.clone());
                let d = self.descripcion_macro(i);
                self.cfg.macros = antes;
                d
            };
            let col = if m.accion == 0 {
                ui::C_GRIS
            } else {
                ui::C_TEXTO
            };
            let caja = r(x_accion, y, x_auto - x_accion - 10.0, 18.0);
            // Clic en la acción: guarda y abre "Asignar acción" (antes sólo se podía con clic
            // derecho en el cuadro del juego).
            let jugando = self.pantalla == Pantalla::Juego && self.logged;
            if jugando && caja.contiene(self.ui.mouse) {
                self.ui.borde(caja, ui::M_TITULO);
                self.ui.ayuda_si(
                    caja,
                    "Clic para elegir la acción de este macro (guarda las opciones)",
                );
            }
            self.ui.texto_caja(
                &desc,
                r(caja.x + 4.0, caja.y, caja.w - 8.0, caja.h),
                ui::Alin::Izq,
                11.0,
                col,
                false,
                ui::Trazo::Plano,
            );
            if jugando && self.boton_fondo(caja) {
                o.abrir_macro = Some(i);
                o.aceptar = true;
            }
            let mut auto = o.cfg.auto_marcado(i);
            if m.accion == 3 {
                self.ui.tilde_gris(x_auto, y + 2.0, "(equipar no)");
            } else if self
                .ui
                .casilla(x_auto, y + 2.0, if auto { "Sí" } else { "No" }, &mut auto)
            {
                o.cfg.macros[i].auto = Some(auto);
            }
        }
        let yb = c.y + c.h - 28.0;
        if self.ui.boton(r(c.x, yb, 130.0, 26.0), "Teclas F1 a F11") {
            o.cfg.teclas.macros = (1..=crate::config::MAX_MACROS)
                .map(|i| format!("F{i}"))
                .collect();
        }
        // Teclas rápidas 1..0 como el cliente de referencia (y el 11 en el "-").
        self.ui.ayuda_si(r(c.x + 138.0, yb, 130.0, 26.0), "Los números pasan a los macros: la barra de atajos queda sin teclas (se usa con el mouse).");
        if self
            .ui
            .boton(r(c.x + 138.0, yb, 130.0, 26.0), "Teclas 1 a 0")
        {
            o.cfg.teclas.macros = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "Menos"]
                .iter()
                .map(|s| s.to_string())
                .collect();
        }
        self.ui.texto_caja(
            "Clic en la acción (o clic derecho en el cuadro) para elegirla.",
            r(c.x + 280.0, yb, c.w - 280.0, 26.0),
            ui::Alin::Izq,
            11.0,
            ui::C_GRIS,
            false,
            ui::Trazo::Plano,
        );
        self.capturar_tecla(o);
    }
}

impl App {
    /// Botón chico de "+" / "−" de los skills (C-198): caja oscura con borde dorado; apagado si
    /// no se puede.
    fn boton_skill(&mut self, b: R, t: &str, habilitado: bool) {
        let encima = habilitado && b.contiene(self.ui.mouse);
        let apretado = encima && self.ui.boton_abajo;
        let fondo = if apretado {
            Color::new(0.35, 0.26, 0.10, 0.95)
        } else if encima {
            Color::new(0.22, 0.17, 0.08, 0.95)
        } else {
            Color::new(0.06, 0.05, 0.04, 0.85)
        };
        self.ui.rect(b, fondo);
        let borde = if !habilitado {
            Color::new(0.45, 0.40, 0.32, 0.55)
        } else if encima {
            Color::new(1.0, 0.85, 0.45, 1.0)
        } else {
            Color::new(0.80, 0.64, 0.33, 0.9)
        };
        self.ui.borde(b, borde);
        let letra = if !habilitado {
            Color::new(0.55, 0.52, 0.46, 0.8)
        } else if encima {
            Color::new(1.0, 0.92, 0.6, 1.0)
        } else {
            Color::new(0.94, 0.90, 0.81, 1.0)
        };
        self.ui
            .texto_caja(t, b, ui::Alin::Centro, 12.0, letra, true, ui::Trazo::Plano);
    }
}

#[cfg(test)]
mod tests_skills {
    use super::*;

    /// Los botones de los skills son de 20×14 (antes 13×7), no se pisan entre sí ni con los de
    /// la otra columna y quedan dentro de la ventana (434 de ancho); el "+" queda sobre las
    /// flechitas de la imagen.
    #[test]
    fn botones_de_skills_grandes_y_sin_pisarse() {
        let pisan =
            |a: &R, b: &R| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
        let mut todos = Vec::new();
        for i in 0..NUM_SKILLS {
            let (fila, mas, menos) = botones_skill(i);
            let (x, y) = posicion_skill(i);
            assert!(mas.w >= 20.0 && mas.h >= 14.0 && menos.w >= 20.0 && menos.h >= 14.0);
            // Cubre las dos flechas viejas (x + 17, y, 13×14).
            assert!(
                mas.x <= x + 17.0
                    && mas.x + mas.w >= x + 30.0
                    && mas.y <= y
                    && mas.y + mas.h >= y + 12.0
            );
            // El renglón contiene a sus dos botones; nada se sale de la ventana.
            for b in [mas, menos] {
                assert!(b.x >= fila.x && b.x + b.w <= fila.x + fila.w + 0.01);
                assert!(b.x >= 0.0 && b.x + b.w <= 434.0);
            }
            // No tapan el número (x .. x + 17).
            assert!(menos.x + menos.w <= x && mas.x >= x + 17.0);
            todos.push((i, fila, mas, menos));
        }
        for (k, (i, fa, ma, me)) in todos.iter().enumerate() {
            for (j, fb, mb, mf) in &todos[k + 1..] {
                assert!(!pisan(fa, fb), "renglones {i} y {j}");
                for x in [ma, me] {
                    for y in [mb, mf] {
                        assert!(!pisan(x, y), "botones de {i} y {j}");
                    }
                }
            }
        }
    }
}
