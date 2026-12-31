//! C-256 (P-199): "Primeros pasos", la guía para el que recién empieza, adentro del juego.
//!
//! El texto es `assets/guia/primeros-pasos.md`, el mismo archivo que la wiki muestra en
//! `guias/primeros-pasos.html` (`server-rs/web/`): se corrige una vez y cambia en los dos lados.
//! Es la segunda solapa de la Guía ([`crate::guia_clase`]) y se abre sola la primera vez que
//! entra un personaje nuevo.
//!
//! Del Markdown sólo entiende lo que usa ese archivo: `## ` (cada una es una sección de la
//! lista de la izquierda), viñetas, `> ` (aviso), tablas, `**fuerte**`, `` `tecla` `` y los
//! enlaces de la wiki (`[[Nombre]]`, `[[Nombre|texto]]`, `[texto](dirección)`), de los que acá
//! queda el texto.

use std::rc::Rc;
use std::sync::OnceLock;

use macroquad::prelude::*;

use crate::app::{App, Vid};
use crate::guia_clase::VGuia;
use crate::oscuro::{O_APAGADO, O_DORADO, O_DORADO_OSC, O_TEXTO, O_TITULO};
use crate::ui::{r, Alin, Trazo, R};

const TEXTO: &str = include_str!("../assets/guia/primeros-pasos.md");
const LETRA: f32 = 12.5;
const ALTO: f32 = 17.0;
/// Ancho de la lista de secciones.
const LISTA: f32 = 176.0;
/// Hasta este nivel la guía se abre en esta solapa.
pub const NIVEL_NOVATO: u8 = 5;

/// Un pedazo de texto; `true` si va resaltado.
type Trozo = (String, bool);

#[derive(Debug, Clone, PartialEq)]
enum Bloque {
    Parrafo(Vec<Trozo>),
    Punto(Vec<Trozo>),
    Aviso(Vec<Trozo>),
    /// La primera fila es el encabezado.
    Tabla(Vec<Vec<Vec<Trozo>>>),
}

#[derive(Debug, Clone, PartialEq)]
struct Seccion {
    titulo: String,
    bloques: Vec<Bloque>,
}

/// Un renglón ya partido: textos con su `x`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Renglon {
    textos: Vec<(f32, String, bool)>,
    punto: bool,
    aviso: bool,
    encabezado: bool,
    /// Último renglón de una fila de una tabla.
    fin_fila: bool,
}

/// Lo último que se partió: `(sección, escala)` y sus renglones.
pub type Partido = Option<((usize, u32), Rc<Vec<Renglon>>)>;

/// Saca las marcas de una línea y separa lo resaltado.
fn trozos(linea: &str) -> Vec<Trozo> {
    let mut v: Vec<Trozo> = Vec::new();
    let mut normal = String::new();
    let mut resto = linea;
    while let Some(c) = resto.chars().next() {
        let marcado = [("**", "**", true), ("`", "`", true), ("[[", "]]", false), ("[", ")", false)]
            .into_iter()
            .find_map(|(ab, ci, fuerte)| {
                let (dentro, sigue) = resto.strip_prefix(ab)?.split_once(ci)?;
                let texto = match ab {
                    "[[" => dentro.split_once('|').map_or(dentro, |(_, t)| t),
                    "[" => dentro.split_once("](")?.0,
                    _ => dentro,
                };
                Some((texto.to_string(), sigue, fuerte))
            });
        match marcado {
            Some((t, sigue, fuerte)) => {
                resto = sigue;
                if fuerte {
                    if !normal.is_empty() {
                        v.push((std::mem::take(&mut normal), false));
                    }
                    v.push((t, true));
                } else {
                    normal += &t;
                }
            }
            None => {
                normal.push(c);
                resto = &resto[c.len_utf8()..];
            }
        }
    }
    if !normal.is_empty() {
        v.push((normal, false));
    }
    v
}

fn leer(md: &str) -> Vec<Seccion> {
    let mut v: Vec<Seccion> = Vec::new();
    for l in md.lines().map(str::trim) {
        if let Some(t) = l.strip_prefix("## ") {
            v.push(Seccion { titulo: t.to_string(), bloques: Vec::new() });
            continue;
        }
        let Some(s) = v.last_mut().filter(|_| !l.is_empty()) else { continue };
        if let Some(t) = l.strip_prefix("- ") {
            s.bloques.push(Bloque::Punto(trozos(t)));
        } else if let Some(t) = l.strip_prefix("> ") {
            s.bloques.push(Bloque::Aviso(trozos(t)));
        } else if l.starts_with('|') {
            if l.chars().all(|c| "|-: ".contains(c)) {
                continue;
            }
            // El `|` de `[[Nombre|texto]]` no separa celdas.
            let mut celdas = vec![String::new()];
            let mut enlace = 0;
            for c in l.trim_matches('|').chars() {
                match c {
                    '[' => enlace += 1,
                    ']' => enlace -= 1,
                    '|' if enlace == 0 => {
                        celdas.push(String::new());
                        continue;
                    }
                    _ => {}
                }
                celdas.last_mut().expect("hay una").push(c);
            }
            let fila = celdas.iter().map(|c| trozos(c.trim())).collect();
            match s.bloques.last_mut() {
                Some(Bloque::Tabla(f)) => f.push(fila),
                _ => s.bloques.push(Bloque::Tabla(vec![fila])),
            }
        } else {
            s.bloques.push(Bloque::Parrafo(trozos(l)));
        }
    }
    v
}

fn secciones() -> &'static [Seccion] {
    static S: OnceLock<Vec<Seccion>> = OnceLock::new();
    S.get_or_init(|| leer(TEXTO))
}

/// Parte `t` en renglones de `ancho`, sin separar un signo de la palabra resaltada que cierra.
fn partir(t: &[Trozo], ancho: f32, medir: &impl Fn(&str, bool) -> f32) -> Vec<Vec<(f32, String, bool)>> {
    let mut palabras: Vec<Vec<Trozo>> = vec![Vec::new()];
    for (s, fuerte) in t {
        for (i, p) in s.split(' ').enumerate() {
            if i > 0 {
                palabras.push(Vec::new());
            }
            if !p.is_empty() {
                palabras.last_mut().expect("hay una").push((p.to_string(), *fuerte));
            }
        }
    }
    let espacio = medir("a a", false) - medir("aa", false);
    let mut filas: Vec<Vec<(f32, String, bool)>> = vec![Vec::new()];
    let mut x = 0.0;
    for p in palabras.into_iter().filter(|p| !p.is_empty()) {
        let w: f32 = p.iter().map(|(s, f)| medir(s, *f)).sum();
        if x > 0.0 && x + espacio + w > ancho {
            filas.push(Vec::new());
            x = 0.0;
        } else if x > 0.0 {
            x += espacio;
        }
        let fila = filas.last_mut().expect("hay una");
        for (k, (s, f)) in p.into_iter().enumerate() {
            let w = medir(&s, f);
            match fila.last_mut() {
                // Palabras seguidas con la misma letra: un solo texto.
                Some((x0, junto, fu)) if *fu == f => {
                    if k == 0 {
                        junto.push(' ');
                    }
                    junto.push_str(&s);
                    x = *x0 + medir(junto, f);
                }
                _ => {
                    fila.push((x, s, f));
                    x += w;
                }
            }
        }
    }
    filas
}

/// Ancho de cada columna: las angostas lo que piden y la más ancha, el resto.
fn columnas(filas: &[Vec<Vec<Trozo>>], ancho: f32, medir: &impl Fn(&str, bool) -> f32) -> Vec<f32> {
    let n = filas.iter().map(Vec::len).max().unwrap_or(0);
    let mut w: Vec<f32> = (0..n)
        .map(|k| {
            filas
                .iter()
                .filter_map(|f| f.get(k))
                .map(|c| c.iter().map(|(s, _)| medir(s, true)).sum::<f32>() + 14.0)
                .fold(0.0, f32::max)
        })
        .collect();
    if w.iter().sum::<f32>() > ancho {
        let mayor = (0..n).max_by(|a, b| w[*a].total_cmp(&w[*b])).unwrap_or(0);
        for (k, x) in w.iter_mut().enumerate() {
            if k != mayor {
                *x = x.min(ancho * 0.32);
            }
        }
        let otras: f32 = w.iter().enumerate().filter(|(k, _)| *k != mayor).map(|(_, x)| x).sum();
        w[mayor] = ancho - otras;
    }
    w
}

fn renglones(s: &Seccion, ancho: f32, medir: &impl Fn(&str, bool) -> f32) -> Vec<Renglon> {
    let mut v: Vec<Renglon> = Vec::new();
    for (i, b) in s.bloques.iter().enumerate() {
        let seguidos = i > 0 && matches!((&s.bloques[i - 1], b), (Bloque::Punto(_), Bloque::Punto(_)));
        if i > 0 && !seguidos {
            v.push(Renglon::default());
        }
        let (t, sangria) = match b {
            Bloque::Parrafo(t) => (t, 0.0),
            Bloque::Punto(t) => (t, 14.0),
            Bloque::Aviso(t) => (t, 8.0),
            Bloque::Tabla(filas) => {
                let w = columnas(filas, ancho, medir);
                for (j, f) in filas.iter().enumerate() {
                    let celdas: Vec<_> =
                        f.iter().zip(&w).map(|(c, w)| partir(c, w - 14.0, medir)).collect();
                    let n = celdas.iter().map(Vec::len).max().unwrap_or(0);
                    for k in 0..n {
                        let mut x0 = 0.0;
                        let mut l = Renglon { encabezado: j == 0, fin_fila: k + 1 == n, ..Default::default() };
                        for (c, w) in celdas.iter().zip(&w) {
                            for (x, s, fu) in c.get(k).into_iter().flatten() {
                                l.textos.push((x0 + x, s.clone(), *fu || j == 0));
                            }
                            x0 += w;
                        }
                        v.push(l);
                    }
                }
                continue;
            }
        };
        for (k, textos) in partir(t, ancho - sangria * 2.0, medir).into_iter().enumerate() {
            v.push(Renglon {
                textos: textos.into_iter().map(|(x, s, f)| (x + sangria, s, f)).collect(),
                punto: k == 0 && matches!(b, Bloque::Punto(_)),
                aviso: matches!(b, Bloque::Aviso(_)),
                ..Default::default()
            });
        }
    }
    v
}

impl App {
    /// La primera vez que entra un personaje nuevo.
    pub fn abrir_primeros_pasos(&mut self) {
        self.v.guia = None;
        self.abrir_guia();
        if let Some(v) = self.v.guia.as_mut() {
            v.pasos = true;
        }
    }

    /// El contenido de la solapa. Lo llama `v_guia`.
    pub(crate) fn primeros_pasos(&mut self, a: R, y0: f32, v: &mut VGuia) {
        let ss = secciones();
        let (x0, ancho) = (a.x + 22.0, a.w - 44.0);
        let alto = a.y + a.h - 30.0 - y0;
        let mut dy = 0;
        if self.flechas_para(Vid::Guia, "") {
            let (dx, y) = self.flecha();
            dy = y as i64;
            if dx != 0 {
                (v.pagina, v.scroll) = ((v.pagina as i32 + dx).rem_euclid(ss.len() as i32) as usize, 0);
            }
            if is_key_pressed(KeyCode::PageDown) {
                dy += 8;
            }
            if is_key_pressed(KeyCode::PageUp) {
                dy -= 8;
            }
        }
        v.pagina = v.pagina.min(ss.len() - 1);
        for (i, s) in ss.iter().enumerate() {
            let c = r(x0, y0 + i as f32 * 27.0, LISTA, 23.0);
            if self.ui.boton_oscuro(c, &s.titulo, true) && v.pagina != i {
                (v.pagina, v.scroll) = (i, 0);
                self.son.wav_nombre("click", 0);
            }
            if v.pagina == i {
                self.ui.borde(c, O_TITULO);
            }
        }
        // C-258: el tutorial guiado, de nuevo o desde donde iba.
        if self.user.nivel <= 12 && !self.battle.activo {
            let b = r(x0, y0 + alto - 24.0, LISTA, 24.0);
            if self.ui.boton_oscuro(b, "Hacer el tutorial", true) {
                self.comando_extra("TUTORIAL");
                v.cerrar = true;
            }
            self.ui.ayuda_si(b, "Te lleva paso a paso, con una huella en el piso. Cada paso tiene su premio la primera vez.");
        }
        let c = r(x0 + LISTA + 12.0, y0, ancho - LISTA - 12.0, alto);
        let clave = (v.pagina, self.ui.escala.to_bits());
        let rs = match &v.partido {
            Some((k, rs)) if *k == clave => rs.clone(),
            _ => {
                let rs = Rc::new(renglones(&ss[v.pagina], c.w - 36.0, &|t, f| self.ui.ancho_texto_ex(t, LETRA, f)));
                v.partido = Some((clave, rs.clone()));
                rs
            }
        };
        v.scroll = (v.scroll as i64 + dy).max(0) as usize;
        for (i, f) in self.gm_filas(c, rs.len() + 1, ALTO, &mut v.scroll) {
            // La primera fila es aire.
            let Some(l) = i.checked_sub(1).and_then(|i| rs.get(i)) else { continue };
            let x = f.x + 14.0;
            if l.aviso {
                self.ui.rect(r(x, f.y, f.w - 20.0, ALTO), Color::new(0.75, 0.40, 0.12, 0.28));
            }
            if l.fin_fila {
                let c = Color::new(O_DORADO_OSC.r, O_DORADO_OSC.g, O_DORADO_OSC.b, if l.encabezado { 1.0 } else { 0.3 });
                self.ui.rect(r(x, f.y + ALTO - 1.0, f.w - 24.0, 1.0), c);
            }
            if l.punto {
                self.ui.texto_caja("·", r(x + 3.0, f.y, 8.0, ALTO), Alin::Izq, LETRA, O_TITULO, true, Trazo::Sombra);
            }
            for (tx, t, fuerte) in &l.textos {
                let col = match (l.encabezado, *fuerte) {
                    (true, _) => O_APAGADO,
                    (_, true) => O_DORADO,
                    _ => O_TEXTO,
                };
                self.ui.texto_caja(t, r(x + tx, f.y, f.w, ALTO), Alin::Izq, LETRA, col, *fuerte, Trazo::Sombra);
            }
        }
        let pie = "←/→ o la lista: cambiar de tema · ↑/↓ o la ruedita: moverse · Esc: cerrar · Se vuelve a abrir desde el menú, Guía de clase";
        let pie = self.ui.acortar(pie, ancho, 10.0);
        self.ui.texto_caja(&pie, r(x0, a.y + a.h - 24.0, ancho, 12.0), Alin::Centro, 10.0, O_APAGADO, false, Trazo::Sombra);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Seis de ancho por letra, siete si va resaltada.
    fn medir(s: &str, fuerte: bool) -> f32 {
        s.chars().count() as f32 * if fuerte { 7.0 } else { 6.0 }
    }

    #[test]
    fn marcas_y_enlaces() {
        let t = |s: &str| trozos(s);
        let n = |s: &str| (s.to_string(), false);
        let f = |s: &str| (s.to_string(), true);
        assert_eq!(t("Con **clic** y `F5`."), [n("Con "), f("clic"), n(" y "), f("F5"), n(".")]);
        assert_eq!(t("[[Espada Larga]] o [[Minas Dorck|las minas]], [ver](a.html)"), [n("Espada Larga o las minas, ver")]);
        assert_eq!(t("a [b"), [n("a [b")]);
    }

    #[test]
    fn el_signo_no_se_separa() {
        let v = partir(&trozos("uno **dos**. tres"), 60.0, &medir);
        assert_eq!(v[0], [(0.0, "uno".into(), false), (24.0, "dos".into(), true), (45.0, ".".into(), false)]);
        assert_eq!(v[1], [(0.0, "tres".into(), false)]);
    }

    #[test]
    fn la_guia_entera_entra() {
        let ss = secciones();
        assert!(ss.len() >= 6, "{}", ss.len());
        for s in ss {
            assert!(!s.bloques.is_empty(), "{} está vacía", s.titulo);
            for l in renglones(s, 440.0, &medir) {
                for (x, t, f) in &l.textos {
                    assert!(x + medir(t, *f) <= 441.0, "{}: {t:?} se sale", s.titulo);
                    assert!(!t.contains("**") && !t.contains('`') && !t.contains("[["), "{t:?}");
                }
            }
        }
        // El `|` de un enlace no parte la celda.
        let v = leer("## A\n| [[X|y]] | 2 |\n|---|---|\n| 3 | 4 |");
        let Bloque::Tabla(f) = &v[0].bloques[0] else { panic!() };
        assert_eq!((f.len(), f[0].len()), (2, 2));
    }
}
