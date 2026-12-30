//! Las novedades del juego en el inicio y mientras se actualiza (C-283, P-261).
//!
//! Son las mismas de la página: el pipeline copia `server-rs/web/novedades.md` a
//! `Init/coverao-novedades.txt`, así llegan con cada parche y no se escriben dos veces.

use std::collections::HashSet;
use std::path::Path;

use macroquad::prelude::*;

use crate::ui::{self, r, Ui, R};

/// Dónde está, en la carpeta del cliente (y en el manifiesto de actualizaciones).
pub const ARCHIVO: &str = "Init/coverao-novedades.txt";
/// Días que se muestran.
const DIAS: usize = 12;
/// Alto de un renglón de texto y del encabezado de un día.
const ALTO: f32 = 16.0;
const TAM: f32 = 12.0;
/// Dibujos de objetos por día.
const ICONOS: usize = 12;

/// Un cambio, ya sin las marcas de la página.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cambio {
    pub texto: String,
    /// Es parte del cambio de arriba.
    pub sub: bool,
}

/// Lo que cambió un día, o una parte con su título (`### Título <!-- dibujo -->`, C-309).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dia {
    pub fecha: String,
    /// Vacío: el día no está partido.
    pub titulo: String,
    /// El dibujo de su tarjeta en el lanzador ([`crate::lanzador`]).
    pub dibujo: String,
    pub cambios: Vec<Cambio>,
    /// Objetos nombrados (`[[Lanza]]`), sin repetir.
    pub nombrados: Vec<String>,
}

impl Dia {
    pub fn cuantos(&self) -> usize {
        self.cambios.iter().filter(|c| !c.sub).count()
    }
}

/// "1 cambio", "6 cambios".
pub fn n_cambios(n: usize) -> String {
    if n == 1 { "1 cambio".into() } else { format!("{n} cambios") }
}

/// Saca las marcas: `[[Lanza|lanzas]]`, `[texto](dirección)`, `**negrita**` y `` `tecla` ``. Lo nombrado con
/// doble corchete queda en `nombrados`.
fn limpiar(s: &str, nombrados: &mut Vec<String>) -> String {
    let mut out = String::with_capacity(s.len());
    let mut resto = s;
    while let Some(i) = resto.find('[') {
        out.push_str(&resto[..i]);
        let t = &resto[i..];
        if let Some(fin) = t.strip_prefix("[[").and_then(|x| x.find("]]")) {
            let dentro = &t[2..2 + fin];
            let (nombre, visto) = dentro.split_once('|').unwrap_or((dentro, dentro));
            if !nombrados.iter().any(|n| n == nombre) {
                nombrados.push(nombre.to_string());
            }
            out.push_str(visto);
            resto = &t[fin + 4..];
        } else if let Some((texto, cola)) = t[1..].split_once("](").and_then(|(a, b)| Some((a, b.split_once(')')?.1))) {
            out.push_str(texto);
            resto = cola;
        } else {
            out.push('[');
            resto = &t[1..];
        }
    }
    out.push_str(resto);
    out.replace("**", "").replace('`', "")
}

/// Lee el texto de la página: `## fecha`, `### título`, `- cambio` y, con sangría, sus partes.
pub fn leer(texto: &str) -> Vec<Dia> {
    let mut dias: Vec<Dia> = Vec::new();
    for l in texto.lines() {
        if let Some(f) = l.strip_prefix("## ") {
            dias.push(Dia { fecha: f.trim().to_string(), ..Default::default() });
            continue;
        }
        let Some(d) = dias.last_mut() else { continue };
        if let Some(t) = l.strip_prefix("### ") {
            let (titulo, dibujo) = t.split_once("<!--").unwrap_or((t, ""));
            let (fecha, dibujo) = (d.fecha.clone(), dibujo.trim_end().trim_end_matches("-->").trim().to_string());
            let mut nada = Vec::new();
            dias.push(Dia { fecha, titulo: limpiar(titulo.trim(), &mut nada), dibujo, ..Default::default() });
            continue;
        }
        let t = l.trim_start();
        let Some(c) = t.strip_prefix("- ") else { continue };
        let texto = limpiar(c.trim(), &mut d.nombrados);
        d.cambios.push(Cambio { texto, sub: t.len() < l.len() });
    }
    dias.retain(|d| !d.cambios.is_empty());
    dias
}

/// Las novedades que había la última vez que se entró al juego, al lado del programa.
const VISTAS: &str = "novedades-vistas.txt";

/// Ver [`marcar_vistas`]; vacías si nunca se guardaron.
pub fn vistas(dir: &std::path::Path) -> Vec<Dia> {
    leer(&std::fs::read_to_string(dir.join(VISTAS)).unwrap_or_default())
}

/// Se tocó Jugar: las que hay ahora ya no son nuevas (C-309).
pub fn marcar_vistas(dir: &std::path::Path) {
    let _ = std::fs::copy(dir.join(ARCHIVO), dir.join(VISTAS));
}

/// Las del cliente instalado; vacío si no están.
pub fn de_la_carpeta(dir: &Path) -> Vec<Dia> {
    std::fs::read_to_string(dir.join(ARCHIVO)).map(|t| leer(&t)).unwrap_or_default()
}

/// Lo que hay en `nuevas` y no estaba en `viejas`. Si no hay nada distinto (o es la primera vez), el último día.
pub fn sin_ver(nuevas: Vec<Dia>, viejas: &[Dia]) -> Vec<Dia> {
    let vistos: HashSet<&str> = viejas.iter().flat_map(|d| d.cambios.iter().map(|c| c.texto.as_str())).collect();
    let mut v: Vec<Dia> = Vec::new();
    if !vistos.is_empty() {
        for d in &nuevas {
            let cambios: Vec<Cambio> = d.cambios.iter().filter(|c| !vistos.contains(c.texto.as_str())).cloned().collect();
            if !cambios.is_empty() {
                v.push(Dia { cambios, ..d.clone() });
            }
        }
    }
    if v.is_empty() {
        let ultimo = nuevas.first().map(|d| d.fecha.clone()).unwrap_or_default();
        v = nuevas.into_iter().take_while(|d| d.fecha == ultimo).collect();
    }
    v
}

/// Lo que ocupa un renglón de la lista.
enum Renglon {
    Fecha { fecha: String, cuantos: usize },
    Titulo(String),
    /// Dibujos de los objetos nombrados: (gráfico, nombre).
    Iconos(Vec<(i32, String)>),
    /// `punta`: el primer renglón de un cambio, con su viñeta.
    Texto { texto: String, sub: bool, punta: bool },
}

impl Renglon {
    fn alto(&self) -> f32 {
        match self {
            Renglon::Fecha { .. } => 23.0,
            Renglon::Titulo(_) => 25.0,
            Renglon::Iconos(_) => 40.0,
            Renglon::Texto { .. } => ALTO,
        }
    }
}

/// La lista armada para un ancho, con su lugar de lectura.
#[derive(Default)]
pub struct Lista {
    renglones: Vec<Renglon>,
    /// Ancho y escala con los que se cortaron los renglones.
    medida: (f32, f32),
    alto: f32,
    pub desde: f32,
    /// Arrastrando la barra.
    barra: bool,
}

impl Lista {
    /// Corta los textos para `ancho`. `icono` da el gráfico de un objeto por su nombre.
    fn armar(&mut self, ui: &Ui, dias: &[Dia], ancho: f32, icono: &dyn Fn(&str) -> Option<i32>) {
        if self.medida == (ancho, ui.escala) {
            return;
        }
        self.medida = (ancho, ui.escala);
        self.renglones.clear();
        let mut fecha = "";
        let mut van = 0;
        for d in dias {
            if d.fecha != fecha {
                (fecha, van) = (&d.fecha, van + 1);
                if van > DIAS {
                    break;
                }
                let cuantos = dias.iter().filter(|x| x.fecha == d.fecha).map(Dia::cuantos).sum();
                self.renglones.push(Renglon::Fecha { fecha: d.fecha.clone(), cuantos });
            }
            if !d.titulo.is_empty() {
                self.renglones.push(Renglon::Titulo(d.titulo.clone()));
            }
            let mut ic: Vec<(i32, String)> = Vec::new();
            for n in &d.nombrados {
                if let Some(g) = icono(n).filter(|g| ic.len() < ICONOS && !ic.iter().any(|x| x.0 == *g)) {
                    ic.push((g, n.clone()));
                }
            }
            if !ic.is_empty() {
                self.renglones.push(Renglon::Iconos(ic));
            }
            for c in &d.cambios {
                let margen = if c.sub { 38.0 } else { 24.0 };
                for (k, t) in ui.envolver(&c.texto, ancho - margen - 6.0, TAM).into_iter().enumerate() {
                    self.renglones.push(Renglon::Texto { texto: t, sub: c.sub, punta: k == 0 });
                }
            }
        }
        self.alto = self.renglones.iter().map(Renglon::alto).sum();
    }

    /// Alto de todo el texto; 0 hasta que se dibuja por primera vez.
    pub fn alto(&self) -> f32 {
        self.alto
    }

    /// Dibuja la lista en `a`, con la rueda y la barra de la derecha. Devuelve los íconos a la vista: quien
    /// llama los dibuja (la pantalla de actualización no tiene los gráficos abiertos).
    pub fn dibujar(&mut self, ui: &mut Ui, dias: &[Dia], a: R, icono: &dyn Fn(&str) -> Option<i32>) -> Vec<(i32, String, R)> {
        self.armar(ui, dias, a.w - 12.0, icono);
        let max = (self.alto - a.h).max(0.0);
        if a.contiene(ui.mouse) && ui.rueda != 0.0 {
            self.desde -= ui.rueda.signum() * ALTO * 3.0;
            ui.rueda = 0.0;
        }
        self.barra_lateral(ui, a, max);
        self.desde = self.desde.clamp(0.0, max);
        let mut iconos = Vec::new();
        ui.recortar(Some(a));
        let mut y = a.y - self.desde;
        for l in &self.renglones {
            let h = l.alto();
            if y + h > a.y && y < a.y + a.h {
                match l {
                    Renglon::Fecha { fecha, cuantos } => {
                        ui.texto_ex(fecha, a.x + 8.0, y + 4.0, 13.0, ui::M_TITULO, true);
                        let t = n_cambios(*cuantos);
                        let w = ui.ancho_texto(&t, 11.0);
                        ui.texto(&t, a.x + a.w - 20.0 - w, y + 6.0, 11.0, ui::M_APAGADO);
                        ui.rect(r(a.x + 8.0, y + 20.0, a.w - 28.0, 1.0), Color::new(0.75, 0.65, 0.45, 0.35));
                    }
                    Renglon::Titulo(t) => ui.texto_ex(t, a.x + 12.0, y + 8.0, 12.5, Color::new(0.95, 0.88, 0.70, 1.0), true),
                    Renglon::Iconos(ic) => {
                        for (k, (g, n)) in ic.iter().enumerate() {
                            iconos.push((*g, n.clone(), r(a.x + 10.0 + k as f32 * 38.0, y + 3.0, 34.0, 34.0)));
                        }
                    }
                    Renglon::Texto { texto, sub, punta } => {
                        let x = a.x + if *sub { 26.0 } else { 12.0 };
                        if *punta {
                            ui.texto_ex(if *sub { "–" } else { "•" }, x, y, TAM, Color::new(0.85, 0.70, 0.40, 1.0), true);
                        }
                        ui.texto(texto, x + 12.0, y, TAM, ui::M_TEXTO);
                    }
                }
            }
            y += h;
        }
        ui.recortar(None);
        iconos
    }

    fn barra_lateral(&mut self, ui: &mut Ui, a: R, max: f32) {
        if max <= 0.0 {
            return;
        }
        let riel = r(a.x + a.w - 9.0, a.y + 2.0, 6.0, a.h - 4.0);
        let largo = (riel.h * a.h / self.alto).max(18.0);
        if ui.click && !ui.click_usado && r(riel.x - 3.0, riel.y, 12.0, riel.h).contiene(ui.mouse) {
            ui.click_usado = true;
            self.barra = true;
        }
        self.barra &= ui.boton_abajo;
        if self.barra {
            self.desde = (ui.mouse.y - riel.y - largo / 2.0) / (riel.h - largo) * max;
        }
        self.desde = self.desde.clamp(0.0, max);
        ui.rect(riel, Color::new(0.0, 0.0, 0.0, 0.55));
        let m = r(riel.x, riel.y + (riel.h - largo) * self.desde / max, riel.w, largo);
        ui.rect(m, if self.barra { ui::M_TITULO } else { Color::new(0.62, 0.52, 0.33, 0.95) });
    }
}

/// Las novedades en la pantalla de inicio.
#[derive(Default)]
pub struct Novedades {
    pub dias: Vec<Dia>,
    pub lista: Lista,
    /// Solapa "Cómo se juega".
    pub ayuda: bool,
}

impl crate::app::App {
    /// La lista de novedades del inicio, con los dibujos de lo que se nombra. `false` si no hay.
    pub(crate) fn dibujar_novedades(&mut self, a: R) -> bool {
        let Some(mut n) = self.novedades.take() else { return false };
        let datos = self.datos_juego();
        let grh = |nombre: &str| -> Option<i32> {
            let o = datos.as_ref()?.objetos.values().find(|o| o.nombre == nombre)?;
            (o.grh > 0).then_some(o.grh)
        };
        let iconos = n.lista.dibujar(&mut self.ui, &n.dias, a, &grh);
        for (g, nombre, c) in iconos {
            self.ui.recortar(Some(a));
            self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.6));
            self.ui.borde(c, Color::new(0.55, 0.45, 0.27, 0.8));
            self.grh_ui(g, c.x + 1.0, c.y + 1.0, 32.0, 32.0, WHITE);
            self.ui.recortar(None);
            if a.contiene(self.ui.mouse) {
                self.ui.ayuda_si(c, &nombre);
            }
        }
        self.novedades = Some(n);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGINA: &str = "# Novedades\n\nLo último.\n\n## 29 de diciembre de 2026\n\n- El [[Mercenario]] usa la [[Lanza|lanza]] y la [[Lanza]].\n- Las ventanas:\n  - La `U` y la **letra** en [la guía](guias/controles.html).\n\n## 28 de diciembre de 2026\n\n- Un [corchete suelto.\n";

    #[test]
    fn se_leen_las_novedades_de_la_pagina() {
        let d = leer(PAGINA);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].fecha, "29 de diciembre de 2026");
        assert_eq!(d[0].cambios[0].texto, "El Mercenario usa la lanza y la Lanza.");
        assert_eq!(d[0].cambios[2], Cambio { texto: "La U y la letra en la guía.".into(), sub: true });
        assert_eq!(d[0].cuantos(), 2, "las partes no se cuentan aparte");
        assert_eq!(d[0].nombrados, ["Mercenario", "Lanza"]);
        assert_eq!(d[1].cambios[0].texto, "Un [corchete suelto.");
        assert!(leer("").is_empty());
    }

    #[test]
    fn al_actualizar_se_muestra_lo_que_no_se_vio() {
        let nuevas = leer(PAGINA);
        // Sin nada anterior: el último día.
        assert_eq!(sin_ver(nuevas.clone(), &[]).len(), 1);
        // Con lo del 28 ya visto, sólo lo del 29.
        let v = sin_ver(nuevas.clone(), &nuevas[1..]);
        assert_eq!((v.len(), v[0].fecha.as_str()), (1, "29 de diciembre de 2026"));
        // Un cambio agregado al mismo día.
        let mut viejas = nuevas.clone();
        viejas[0].cambios.remove(0);
        let v = sin_ver(nuevas.clone(), &viejas);
        assert_eq!((v.len(), v[0].cambios.len()), (1, 1));
        // Nada distinto (sólo cambiaron gráficos): el último día.
        assert_eq!(sin_ver(nuevas.clone(), &nuevas).len(), 1);
    }

    /// C-309: un día partido en títulos, cada uno con el dibujo de su tarjeta.
    #[test]
    fn un_dia_se_parte_en_titulos() {
        let t = "## 30 de diciembre de 2026\n\n### Flechas que *pegan* <!-- flechas -->\n\n- Una.\n- Dos.\n\n### Arreglos\n\n- Tres.\n\n## 29 de diciembre de 2026\n\n- Cuatro.\n";
        let d = leer(t);
        let v: Vec<_> = d.iter().map(|d| (d.fecha.as_str(), d.titulo.as_str(), d.dibujo.as_str(), d.cuantos())).collect();
        assert_eq!(
            v,
            [
                ("30 de diciembre de 2026", "Flechas que *pegan*", "flechas", 2),
                ("30 de diciembre de 2026", "Arreglos", "", 1),
                ("29 de diciembre de 2026", "", "", 1),
            ]
        );
        // Sin nada que comparar, el último día entero; con una parte vista, la que falta.
        assert_eq!(sin_ver(d.clone(), &[]).len(), 2);
        let v = sin_ver(d.clone(), &d[1..]);
        assert_eq!((v.len(), v[0].titulo.as_str()), (1, "Flechas que *pegan*"));
    }

    /// Las que se publican se entienden: ninguna marca de la página a la vista.
    #[test]
    fn las_novedades_del_repositorio_quedan_sin_marcas() {
        let d = leer(include_str!("../../../web/novedades.md"));
        assert!(!d.is_empty());
        for d in &d {
            assert!(!d.titulo.contains(['[', '<', '*']), "{}", d.titulo);
            assert!(d.dibujo.is_empty() || crate::lanzador::hay_dibujo(&d.dibujo), "sin dibujo: {}", d.dibujo);
        }
        for c in d.iter().flat_map(|d| &d.cambios) {
            assert!(!c.texto.contains("[[") && !c.texto.contains("](") && !c.texto.contains("**"), "{}", c.texto);
        }
    }
}
