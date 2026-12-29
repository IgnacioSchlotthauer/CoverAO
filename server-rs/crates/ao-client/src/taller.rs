//! Herrería, carpintería y los oficios (alquimia, sastrería) con dos paneles tipo inventario
//! (C-170, pedido del dueño): a la izquierda la grilla con lo que se puede construir y a la
//! derecha los materiales del elegido, cada uno con la cantidad que hace falta **en blanco** si
//! alcanza con lo que hay y **en rojo** si no.
//!
//! Lo que hay se cuenta con [`disponibles`] sobre el inventario del personaje. En una ciudad se
//! suma lo de la bóveda (D-542: `App::boveda_materiales`, que manda el servidor al abrir el taller):
//! la cantidad va **en amarillo** si alcanza sólo con lo de la bóveda.

use std::collections::HashMap;

use ao_protocol::extra::Receta;
use ao_protocol::server::{CarpItem, SmithItem};
use macroquad::prelude::*;

use crate::app::{App, Item};
use crate::grilla;
use crate::oscuro::{O_DORADO_OSC, O_TEXTO};
use crate::ui::{self, r, Alin, R};

/// Objetos de los materiales de herrería y carpintería (`Declares.bas`; `ao-game/src/oficios.rs`).
pub const LINGOTE_HIERRO: i16 = 386;
pub const LINGOTE_PLATA: i16 = 387;
pub const LINGOTE_ORO: i16 = 388;
pub const LENA: i16 = 58;

/// Un material de una receta y cuántos hacen falta para fabricar uno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Material {
    pub obj: i16,
    pub nombre: String,
    pub cantidad: i64,
}

/// Algo que se puede construir.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Construible {
    pub obj: i16,
    pub nombre: String,
    pub materiales: Vec<Material>,
}

fn material(obj: i16, nombre: &str, cantidad: i16) -> Option<Material> {
    (cantidad > 0).then(|| Material {
        obj,
        nombre: nombre.to_string(),
        cantidad: cantidad as i64,
    })
}

impl Construible {
    /// Un arma o armadura del herrero (`BlacksmithWeapons` / `BlacksmithArmors`).
    pub fn de_herreria(s: &SmithItem) -> Self {
        let materiales = [
            material(LINGOTE_HIERRO, "Lingote de hierro", s.ling_h),
            material(LINGOTE_PLATA, "Lingote de plata", s.ling_p),
            material(LINGOTE_ORO, "Lingote de oro", s.ling_o),
        ];
        Self {
            obj: s.index,
            nombre: s.name.clone(),
            materiales: materiales.into_iter().flatten().collect(),
        }
    }

    /// Un objeto del carpintero (`CarpenterObjects`).
    pub fn de_carpinteria(s: &CarpItem) -> Self {
        Self {
            obj: s.index,
            nombre: s.name.clone(),
            materiales: material(LENA, "Leña", s.madera).into_iter().collect(),
        }
    }

    /// Una receta de alquimia o sastrería (`PaqueteExtra::RecetasOficio`).
    pub fn de_receta(rc: &Receta) -> Self {
        let materiales = rc
            .materiales
            .iter()
            .filter_map(|m| material(m.obj, &m.nombre, m.cantidad))
            .collect();
        Self {
            obj: rc.index,
            nombre: rc.nombre.clone(),
            materiales,
        }
    }

    /// "10 Lingote de hierro, 2 Lingote de plata" (para la ayuda).
    pub fn necesita(&self) -> String {
        if self.materiales.is_empty() {
            return "nada".into();
        }
        self.materiales
            .iter()
            .map(|m| format!("{} {}", m.cantidad, m.nombre))
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// Cuántos hay de cada objeto en `items` (casilleros con el mismo objeto se suman).
pub fn disponibles(items: &[Item]) -> HashMap<i16, i64> {
    let mut m = HashMap::new();
    for it in items.iter().filter(|it| it.obj > 0 && it.cantidad > 0) {
        *m.entry(it.obj).or_insert(0) += it.cantidad as i64;
    }
    m
}

/// Para cada material, si alcanza con lo `disponible` para fabricar `veces` unidades (un
/// conteo de [`disponibles`]).
pub fn alcanza(materiales: &[Material], veces: u32, disponible: &HashMap<i16, i64>) -> Vec<bool> {
    materiales
        .iter()
        .map(|m| disponible.get(&m.obj).copied().unwrap_or(0) >= m.cantidad * veces.max(1) as i64)
        .collect()
}

/// De dónde sale un material.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Origen {
    /// Alcanza con lo del inventario.
    Encima,
    /// Hay que completar con la bóveda.
    Boveda,
    Falta,
}

/// Para cada material, de dónde sale lo que hace falta para fabricar `veces` unidades.
pub fn origenes(
    materiales: &[Material],
    veces: u32,
    encima: &HashMap<i16, i64>,
    boveda: &HashMap<i16, i64>,
) -> Vec<Origen> {
    let mut todo = encima.clone();
    for (&obj, &n) in boveda {
        *todo.entry(obj).or_insert(0) += n;
    }
    alcanza(materiales, veces, encima)
        .into_iter()
        .zip(alcanza(materiales, veces, &todo))
        .map(|x| match x {
            (true, _) => Origen::Encima,
            (false, true) => Origen::Boveda,
            (false, false) => Origen::Falta,
        })
        .collect()
}

/// Columnas y filas de la grilla de lo que se construye y de la de materiales.
const COLS: usize = 5;
const FILAS: usize = 6;
const FILAS_MAT: usize = 2;
/// Tamaño de cada panel y separación entre los dos.
const ANCHO_PANEL: f32 = 196.0;
const ALTO_PANEL: f32 = 228.0;
const SEPARACION: f32 = 8.0;
/// Ancho y alto de los dos paneles juntos.
pub const ANCHO: f32 = ANCHO_PANEL * 2.0 + SEPARACION;
pub const ALTO: f32 = ALTO_PANEL;

/// Estado de los paneles de una ventana de taller.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Paneles {
    pub sel: Option<usize>,
    pub scroll: usize,
    pub scroll_mat: usize,
    /// Lo elegido se eligió con las flechas: Enter fabrica (C-198).
    pub teclado: bool,
}

/// Cuántos se pueden hacer con lo que hay encima y en la bóveda (hasta 999).
fn cuantos_salen(materiales: &[Material], encima: &HashMap<i16, i64>, boveda: &HashMap<i16, i64>) -> i64 {
    let hay = |o: &i16| encima.get(o).copied().unwrap_or(0) + boveda.get(o).copied().unwrap_or(0);
    materiales.iter().map(|m| hay(&m.obj) / m.cantidad.max(1)).min().unwrap_or(999).min(999)
}

/// La ventana oscura: los dos paneles, con las solapas (`tabs`) arriba y la cantidad abajo.
fn caja_taller(tabs: f32) -> R {
    let (w, h) = (ANCHO + 40.0, 46.0 + tabs + ALTO + 10.0 + 54.0 + 18.0);
    r(((800.0 - w) / 2.0).round(), ((600.0 - h) / 2.0).round(), w, h)
}

impl App {
    /// Lo que el personaje lleva encima para fabricar.
    pub fn materiales_disponibles(&self) -> HashMap<i16, i64> {
        disponibles(&self.inv)
    }

    /// Color de los textos sobre el fondo de la ventana.
    fn color_texto_taller(&self) -> Color {
        if self.ui.windows {
            BLACK
        } else {
            ui::C_TEXTO
        }
    }

    /// Marco con título alrededor de un panel.
    fn marco_taller(&mut self, a: R, titulo: &str) {
        if self.ui.oscuro {
            self.ui.rect(a, Color::new(0.0, 0.0, 0.0, 0.30));
            self.ui.borde(a, O_DORADO_OSC);
            self.etiqueta_oscura(titulo, a.x + 10.0, a.y + 1.0);
            return;
        }
        if self.ui.medieval || self.ui.windows {
            self.ui.marco(a, titulo);
            return;
        }
        let caja = r(a.x, a.y + 6.0, a.w, a.h - 6.0);
        self.ui.rect(caja, ui::C_FONDO2);
        self.ui.borde(caja, ui::C_BORDE_OSCURO);
        let w = self.ui.ancho_texto_ex(titulo, 12.0, true);
        self.ui.rect(r(a.x + 8.0, a.y, w + 8.0, 13.0), ui::C_FONDO2);
        self.ui
            .texto_ex(titulo, a.x + 12.0, a.y, 12.0, ui::C_TITULO, true);
    }

    /// Gráfico de un objeto: el del inventario si lo tiene encima, si no el de los datos del
    /// juego (`Init/coverao-datos.json`).
    fn grh_objeto(&mut self, obj: i16) -> i32 {
        if let Some(it) = self.inv.iter().find(|it| it.obj == obj && it.grh > 0) {
            return it.grh as i32;
        }
        self.datos_juego()
            .and_then(|d| d.objeto(obj as i32).map(|o| o.grh))
            .unwrap_or(0)
    }

    /// Dibuja los dos paneles con la esquina de arriba a la izquierda en (`x`, `y`); los
    /// materiales se muestran para fabricar `veces` unidades (la cantidad de la ventana).
    /// Devuelve el índice de `lista` que recibió doble clic (fabricar uno).
    pub fn paneles_taller(
        &mut self,
        x: f32,
        y: f32,
        lista: &[Construible],
        veces: u32,
        p: &mut Paneles,
    ) -> Option<usize> {
        let veces = veces.max(1);
        if p.sel.is_some_and(|i| i >= lista.len()) {
            p.sel = None;
        }
        let texto = self.color_texto_taller();
        // Izquierda: lo que se puede construir.
        let izq = r(x, y, ANCHO_PANEL, ALTO_PANEL);
        self.marco_taller(izq, "Construir");
        let g = self.grilla(
            izq.x + 10.0,
            izq.y + 16.0,
            COLS,
            FILAS,
            lista.len(),
            &mut p.scroll,
        );
        for &(i, c) in &g.celdas {
            let grh = self.grh_objeto(lista[i].obj);
            self.casillero(c, grh, &lista[i].nombre, None, None, p.sel == Some(i));
        }
        let mut doble = None;
        if let Some((i, d)) = g.click {
            if p.sel != Some(i) {
                p.scroll_mat = 0;
            }
            p.sel = Some(i);
            self.son.wav_nombre("click", 0);
            if d {
                doble = Some(i);
            }
        }
        if let Some(i) = g.encima {
            let c = &lista[i];
            self.ayuda_construir(c.obj, &c.nombre, &c.necesita());
        }
        if lista.is_empty() {
            let t = "Tu skill todavía no te deja fabricar nada.";
            let lineas = self.ui.envolver(t, ANCHO_PANEL - 30.0, 11.0);
            self.ui.rect(
                r(
                    izq.x + 10.0,
                    izq.y + 84.0,
                    ANCHO_PANEL - 20.0,
                    lineas.len() as f32 * 14.0 + 10.0,
                ),
                Color::new(0.0, 0.0, 0.0, 0.85),
            );
            for (k, l) in lineas.iter().enumerate() {
                self.ui.texto_centrado(
                    l,
                    izq.x + ANCHO_PANEL / 2.0,
                    izq.y + 90.0 + k as f32 * 14.0,
                    11.0,
                    ui::C_TEXTO,
                );
            }
        }

        // Derecha: el elegido y sus materiales.
        let der = r(x + ANCHO_PANEL + SEPARACION, y, ANCHO_PANEL, ALTO_PANEL);
        self.marco_taller(der, "Materiales");
        let Some(c) = p.sel.and_then(|i| lista.get(i)).cloned() else {
            let lineas = self.ui.envolver(
                "Elegí en la grilla de la izquierda qué querés construir.",
                ANCHO_PANEL - 30.0,
                11.0,
            );
            for (k, l) in lineas.iter().enumerate() {
                self.ui.texto_centrado(
                    l,
                    der.x + ANCHO_PANEL / 2.0,
                    der.y + 90.0 + k as f32 * 14.0,
                    11.0,
                    texto,
                );
            }
            return doble;
        };
        let celda = r(der.x + 10.0, der.y + 16.0, grilla::LADO, grilla::LADO);
        self.ui.rect(celda, Color::new(0.0, 0.0, 0.0, 0.72));
        if self.ui.medieval {
            self.ui.bisel(celda, false);
        } else if self.ui.windows {
            self.ui.borde3d(celda, false);
        }
        let grh = self.grh_objeto(c.obj);
        self.casillero(celda, grh, &c.nombre, None, None, false);
        if celda.contiene(self.ui.mouse) {
            self.ayuda_construir(c.obj, &c.nombre, &c.necesita());
        }
        // Nombre (hasta dos líneas) y qué hace (de los datos del juego).
        let tx = celda.x + celda.w + 6.0;
        let tw = der.x + der.w - 8.0 - tx;
        let mut ty = celda.y;
        for l in self
            .ui
            .envolver_ex(&c.nombre, tw, 11.0, true)
            .iter()
            .take(2)
        {
            self.ui.texto_ex(
                l,
                tx,
                ty,
                11.0,
                if self.ui.windows { BLACK } else { ui::C_TITULO },
                true,
            );
            ty += 13.0;
        }
        let efecto = self
            .datos_juego()
            .and_then(|d| d.objeto(c.obj as i32).map(|o| o.efecto.clone()))
            .unwrap_or_default();
        if !efecto.is_empty() && ty < celda.y + 30.0 {
            let e = self.ui.acortar(&efecto, tw, 10.0);
            self.ui.texto(
                &e,
                tx,
                ty,
                10.0,
                if self.ui.windows { BLACK } else { ui::C_GRIS },
            );
        }
        // Materiales.
        let disp = self.materiales_disponibles();
        let origen = origenes(&c.materiales, veces, &disp, &self.boveda_materiales);
        let gy = celda.y + grilla::LADO + 10.0;
        let cuesta = if veces == 1 {
            "Cuesta (por unidad):".to_string()
        } else {
            format!("Cuesta (para {veces}):")
        };
        self.ui
            .texto_ex(&cuesta, der.x + 10.0, gy - 1.0, 10.0, texto, true);
        let gm = self.grilla(
            der.x + 10.0,
            gy + 12.0,
            COLS,
            FILAS_MAT,
            c.materiales.len(),
            &mut p.scroll_mat,
        );
        for &(i, cel) in &gm.celdas {
            let m = &c.materiales[i];
            let grh = self.grh_objeto(m.obj);
            let col = match origen[i] {
                Origen::Encima => grilla::BLANCO,
                Origen::Boveda => grilla::AMARILLO,
                Origen::Falta => grilla::ROJO,
            };
            self.casillero(
                cel,
                grh,
                &m.nombre,
                Some((&(m.cantidad * veces as i64).to_string(), col)),
                None,
                false,
            );
        }
        if let Some(i) = gm.encima {
            let m = &c.materiales[i];
            let nombre = self
                .datos_juego()
                .and_then(|d| d.objeto(m.obj as i32).map(|o| o.nombre.clone()))
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| m.nombre.clone());
            let hay = disp.get(&m.obj).copied().unwrap_or(0);
            let total = m.cantidad * veces as i64;
            let en_boveda = self.boveda_materiales.get(&m.obj).copied().unwrap_or(0);
            let falta = match origen[i] {
                Origen::Encima => String::new(),
                Origen::Boveda => format!(".\nDe la bóveda salen {} (tenés {en_boveda})", total - hay),
                Origen::Falta if en_boveda > 0 => {
                    format!(".\nEn la bóveda tenés {en_boveda}: te faltan {}", total - hay - en_boveda)
                }
                Origen::Falta => format!(" (te faltan {})", total - hay),
            };
            let para = if veces == 1 {
                String::new()
            } else {
                format!(" para {veces}")
            };
            self.ui.ayuda = Some(format!(
                "{nombre}\nNecesitás {total}{para} y tenés {hay} en el inventario{falta}."
            ));
        }
        if c.materiales.is_empty() {
            self.ui.texto(
                "No necesita materiales.",
                der.x + 12.0,
                gy + 24.0,
                11.0,
                texto,
            );
        }
        // Referencia de los colores.
        let ly = gy + 12.0 + FILAS_MAT as f32 * grilla::LADO + 8.0;
        let (blanco, amarillo, rojo) = if self.ui.windows {
            (
                Color::from_rgba(0, 0, 0, 255),
                Color::from_rgba(150, 105, 0, 255),
                Color::from_rgba(200, 0, 0, 255),
            )
        } else {
            (grilla::BLANCO, grilla::AMARILLO, grilla::ROJO)
        };
        let mut filas = vec![("Blanco:", blanco, "lo tenés en el inventario.")];
        if self.boveda_materiales.is_empty() {
            filas.push(("Rojo:", rojo, "no te alcanza."));
        } else {
            filas.push(("Amarillo:", amarillo, "sale de tu bóveda."));
            filas.push(("Rojo:", rojo, "no te alcanza."));
        }
        let ancho = filas
            .iter()
            .map(|f| self.ui.ancho_texto_ex(f.0, 10.0, true))
            .fold(0.0, f32::max);
        for (i, (nombre, color, que)) in filas.into_iter().enumerate() {
            let y = ly + 13.0 * i as f32;
            self.ui.texto_ex(nombre, der.x + 10.0, y, 10.0, color, true);
            self.ui.texto(que, der.x + 14.0 + ancho, y, 10.0, texto);
        }
        doble
    }
}

/// Qué ventana de taller se dibuja (cada una manda un pedido distinto al servidor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Taller {
    Herreria,
    Carpinteria,
    /// Alquimia o sastrería: se fabrican con `CraftCarpenter` (D-163/D-164).
    Oficio,
}

/// Lo que eligió el jugador en una ventana de taller.
pub struct Ventana<'a> {
    pub titulo: &'a str,
    pub taller: Taller,
    /// Pestaña de la herrería (0 armas, 1 armaduras); `None` en las demás.
    pub pestana: Option<&'a mut usize>,
    pub lista: &'a [Construible],
    pub paneles: &'a mut Paneles,
    /// Cantidad a fabricar (vacío = 1; ver [`crate::fabricar`]).
    pub cantidad: &'a mut String,
}

impl App {
    /// Abajo de los paneles: la cantidad y *Construir* o, con una tanda en curso, el avance y *Detener*.
    fn pie_taller(&mut self, a: R, cantidad: &mut String, elegido: Option<&Construible>) -> Option<u32> {
        let boton = r(a.x + (a.w - 170.0) / 2.0, a.y + 30.0, 170.0, 24.0);
        if let Some(f) = self.fabricacion.clone() {
            self.texto_madera(&f.estado(), r(a.x, a.y, a.w, 22.0), 12.0, O_TEXTO, Alin::Centro);
            if self.ui.boton(boton, "Detener") {
                self.detener_fabricacion("");
            }
            return None;
        }
        let max = elegido.map(|c| cuantos_salen(&c.materiales, &self.materiales_disponibles(), &self.boveda_materiales));
        let enter = self.cantidad_madera(r(a.x, a.y, a.w, 22.0), "fabricar.cantidad", cantidad, max, 999);
        let listo = elegido.is_some();
        (self.ui.boton_ex(boton, "Construir", listo) || (enter && listo)).then(|| {
            self.ui.foco = None;
            crate::fabricar::cantidad(cantidad)
        })
    }

    /// Una ventana de taller completa (clásica o nueva, según `clasica`): pestañas de la
    /// herrería, los dos paneles, *Salir*/*Cerrar*, la cantidad y *Construir* (*Detener* con una
    /// tanda en curso). Devuelve `true` si hay que cerrarla.
    pub fn ventana_taller(&mut self, clasica: bool, v: Ventana) -> bool {
        let Ventana {
            titulo,
            taller,
            mut pestana,
            lista,
            paneles,
            cantidad,
        } = v;
        // C-276: el marco oscuro de Comercio y Bóveda. La clásica exacta sigue con el de Windows.
        let exacta = clasica && self.ui.windows;
        let tabs = if pestana.is_some() { 30.0 } else { 0.0 };
        let (a, x0, y0);
        if exacta {
            a = crate::clasica_ventanas::centrado(ANCHO + 16.0, 8.0 + tabs + ALTO + 8.0 + 29.0 + 8.0);
            if self.ventana(a, titulo) {
                return true;
            }
            (x0, y0) = (a.x + 8.0, a.y + 8.0);
        } else {
            a = caja_taller(tabs);
            let cerrar;
            (cerrar, y0) = self.ventana_oscura(a, titulo);
            x0 = a.x + 20.0;
            if cerrar || self.ui.escape {
                self.ui.escape = false;
                self.ui.foco = None;
                self.fin_oscuro();
                return true;
            }
        }
        if let (Some(t), false) = (pestana.as_deref_mut(), exacta) {
            if let Some(i) = self.fila_solapas(r(x0, y0 - 2.0, ANCHO, 22.0), 116.0, &["Armas", "Armaduras"], Some(*t)) {
                *t = i;
                *paneles = Paneles::default();
            }
        } else if let Some(t) = pestana {
            for (i, nombre) in ["Armas", "Armaduras"].iter().enumerate() {
                let b = r(a.x + 8.0 + i as f32 * 122.0, y0, 116.0, 24.0);
                if *t == i {
                    // La pestaña elegida queda marcada.
                    self.ui.rect(
                        r(b.x - 2.0, b.y - 2.0, b.w + 4.0, b.h + 4.0),
                        if self.ui.windows {
                            Color::from_rgba(0, 0, 128, 255)
                        } else {
                            ui::C_BORDE
                        },
                    );
                }
                if self.ui.boton(b, nombre) && *t != i {
                    *t = i;
                    *paneles = Paneles::default();
                }
            }
        }
        // C-198: las flechas eligen en la grilla y, después, Enter fabrica.
        let vid = match taller {
            Taller::Herreria => crate::app::Vid::Herrero,
            Taller::Carpinteria => crate::app::Vid::Carpintero,
            Taller::Oficio => crate::app::Vid::Oficio,
        };
        let flechas = self.flechas_para(vid, "fabricar.cantidad");
        if flechas {
            let (dx, dy) = self.flecha();
            if dx != 0 || dy != 0 {
                let antes = paneles.sel;
                paneles.sel = crate::navegar::mover_sel(antes, dx + dy * COLS as i32, lista.len());
                if let Some(s) = paneles.sel {
                    paneles.scroll = crate::navegar::scroll_para(s / COLS, paneles.scroll, FILAS);
                }
                if paneles.sel != antes {
                    paneles.scroll_mat = 0;
                }
                paneles.teclado = true;
            }
        }
        let enter = flechas
            && paneles.teclado
            && paneles.sel.is_some()
            && self.fabricacion.is_none()
            && self.enter_lista();
        let sel_antes = paneles.sel;
        let veces = crate::fabricar::cantidad(cantidad);
        let doble = self.paneles_taller(x0, y0 + tabs, lista, veces, paneles);
        if paneles.sel != sel_antes || doble.is_some() {
            paneles.teclado = false;
        }
        let hay_sel = paneles.sel.is_some();
        let carpinteria = taller != Taller::Herreria;
        let pedido = if exacta {
            let by = y0 + tabs + ALTO + 8.0;
            if self.ui.boton(r(a.x + 8.0, by, 100.0, 29.0), "Salir") {
                return true;
            }
            let p = self.construir_n(
                a,
                r(a.x + 112.0, by, 52.0, 29.0),
                r(a.x + 168.0, by, 114.0, 29.0),
                cantidad,
                hay_sel,
            );
            // C-198: cantidades rápidas a la derecha de *Construir*.
            if self.fabricacion.is_none() {
                self.botones_cantidad(
                    r(a.x + 290.0, by + 4.0, a.w - 298.0, 21.0),
                    cantidad,
                    None,
                    999,
                    false,
                );
            }
            p
        } else {
            let elegido = paneles.sel.and_then(|i| lista.get(i));
            self.pie_taller(r(x0, y0 + tabs + ALTO + 10.0, ANCHO, 54.0), cantidad, elegido)
        };
        if !exacta {
            self.fin_oscuro();
        }
        let pedido = pedido.or_else(|| enter.then(|| crate::fabricar::cantidad(cantidad)));
        if let Some(n) = pedido {
            if let Some(c) = paneles.sel.and_then(|i| lista.get(i)) {
                self.fabricar(carpinteria, c.obj, &c.nombre, n);
            }
        } else if let Some(i) = doble.filter(|_| self.fabricacion.is_none()) {
            let c = &lista[i];
            self.fabricar(carpinteria, c.obj, &c.nombre, 1);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_protocol::extra::MaterialReceta;

    fn item(obj: i16, cantidad: i32) -> Item {
        Item {
            obj,
            nombre: "x".into(),
            cantidad,
            ..Default::default()
        }
    }

    #[test]
    fn materiales_de_cada_oficio() {
        let espada = SmithItem {
            name: "Espada Larga".into(),
            ling_h: 10,
            ling_p: 0,
            ling_o: 2,
            index: 129,
        };
        let c = Construible::de_herreria(&espada);
        assert_eq!(
            c.materiales
                .iter()
                .map(|m| (m.obj, m.cantidad))
                .collect::<Vec<_>>(),
            vec![(LINGOTE_HIERRO, 10), (LINGOTE_ORO, 2)]
        );
        assert_eq!(c.necesita(), "10 Lingote de hierro, 2 Lingote de oro");
        let flecha = CarpItem {
            name: "Flecha".into(),
            madera: 3,
            index: 553,
        };
        assert_eq!(
            Construible::de_carpinteria(&flecha).materiales,
            vec![Material {
                obj: LENA,
                nombre: "Leña".into(),
                cantidad: 3
            }]
        );
        let rc = Receta {
            index: 519,
            nombre: "Túnica Dorada".into(),
            materiales: vec![
                MaterialReceta {
                    obj: 414,
                    nombre: "Piel de Lobo".into(),
                    cantidad: 700,
                },
                MaterialReceta {
                    obj: 415,
                    nombre: "Piel de Oso Pardo".into(),
                    cantidad: 350,
                },
            ],
        };
        assert_eq!(
            Construible::de_receta(&rc).necesita(),
            "700 Piel de Lobo, 350 Piel de Oso Pardo"
        );
    }

    #[test]
    fn blanco_si_alcanza_rojo_si_no() {
        let espada = Construible::de_herreria(&SmithItem {
            name: "Espada".into(),
            ling_h: 10,
            ling_p: 5,
            ling_o: 1,
            index: 1,
        });
        // Dos casilleros de hierro se suman; la plata no alcanza; no hay oro.
        let inv = vec![
            item(LINGOTE_HIERRO, 6),
            item(LINGOTE_PLATA, 4),
            item(LINGOTE_HIERRO, 4),
            Item::default(),
        ];
        let disp = disponibles(&inv);
        assert_eq!(disp.get(&LINGOTE_HIERRO), Some(&10));
        assert_eq!(
            alcanza(&espada.materiales, 1, &disp),
            vec![true, false, false]
        );
        // Para fabricar dos ya no alcanza el hierro.
        assert_eq!(
            alcanza(&espada.materiales, 2, &disp),
            vec![false, false, false]
        );
        // Con la bóveda: el hierro sale de encima, la plata se completa y el oro sigue faltando.
        let boveda = disponibles(&[item(LINGOTE_HIERRO, 50), item(LINGOTE_PLATA, 1)]);
        assert_eq!(
            origenes(&espada.materiales, 1, &disp, &boveda),
            vec![Origen::Encima, Origen::Boveda, Origen::Falta]
        );
        assert_eq!(
            origenes(&espada.materiales, 1, &disp, &HashMap::new()),
            vec![Origen::Encima, Origen::Falta, Origen::Falta]
        );
    }
}
