//! Pestañas Dungeons y Otros lugares del mapa del mundo (P-134): cada lugar dibujado con sus pisos
//! unidos, como un plano, y acomodados en una lámina por nivel.
//!
//! Los dibujos se arman en el mismo hilo que el mapa del mundo ([`armar`]): los colores son los del
//! minimapa, aclarados, con el vacío transparente y un contorno. En la pantalla se ubican con
//! [`acomodar`] según el ancho que haya.

use crate::app::App;
use crate::datos_juego::{DatosJuego, MapaInfo};
use crate::mapa_mundo::{
    cortar, en_grilla, es_dungeon, nombre_base, pintar_baldosas, ruta_mapa, ubicar, MapaMundo, SalidasDe, Vista,
    AMARILLO, ANCHO_PANEL, CELESTE, PERGAMINO, PIEDRA, ROJIZO,
};
use crate::ui::{r, C_BORDE, C_BORDE_OSCURO, C_GRIS, C_TEXTO, C_TITULO, R};
use macroquad::prelude::{draw_line, get_time, Color, BLACK, WHITE};
use std::path::Path;

/// Lado de un piso en la lámina, sin achicar.
const LADO_PISO: f32 = 84.0;
/// Separación entre los pisos de un lugar.
const ENTRE_PISOS: f32 = 3.0;
/// Casilla de cada piso en la textura: 100×100 y un margen para que no se mezclen los bordes.
const CASILLA: usize = 102;
const COLUMNAS_TEX: usize = 14;

/// "Nivel" de una criatura: el de `tools/inventario_mundo.py` (`nivel_npc`), interpolando el
/// logaritmo de vida × golpe entre criaturas de referencia. Es el que dicen los carteles.
pub fn nivel_npc(vida: i64, max_hit: i32) -> f64 {
    const ANCLAS: [(f64, f64); 8] = [
        (5.0, 1.0),
        (1320.0, 6.0),
        (3000.0, 10.0),
        (58500.0, 20.0),
        (319000.0, 28.0),
        (1350000.0, 38.0),
        (4000000.0, 45.0),
        (8400000.0, 50.0),
    ];
    let x = (vida.max(1) as f64 * max_hit.max(1) as f64).ln();
    if x <= ANCLAS[0].0.ln() {
        return 1.0;
    }
    let i = ANCLAS.iter().skip(1).position(|a| x <= a.0.ln()).unwrap_or(ANCLAS.len() - 2);
    let ((x0, y0), (x1, y1)) = (ANCLAS[i], ANCLAS[i + 1]);
    y0 + (y1 - y0) * (x - x0.ln()) / (x1.ln() - x0.ln())
}

/// Nivel típico (la mediana) de criaturas `(nivel, cantidad)`; `None` si no hay.
pub fn nivel_tipico(criaturas: &[(f64, u32)]) -> Option<i32> {
    let mut v = criaturas.to_vec();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let total: u32 = v.iter().map(|c| c.1).sum();
    let mut acum = 0;
    v.iter()
        .find(|c| {
            acum += c.1;
            acum * 2 > total
        })
        .map(|c| c.0.round() as i32)
}

/// `eNPCType` de los guardias (de la Sagrada Orden y la Milicia, y del Caos): no cuentan para el nivel.
const GUARDIAS: [i32; 2] = [2, 8];

/// Criaturas para cazar de un mapa: `(nivel, cantidad)`.
fn cazables(d: &DatosJuego, m: &MapaInfo) -> Vec<(f64, u32)> {
    m.npcs
        .iter()
        .filter_map(|e| Some((d.npc(e.npc)?, e.cantidad)))
        .filter(|(c, _)| c.atacable && !GUARDIAS.contains(&c.tipo))
        .map(|(c, cantidad)| (nivel_npc(c.vida, c.max_hit), cantidad))
        .collect()
}

pub fn nivel_de_mapa(d: &DatosJuego, m: &MapaInfo) -> Option<i32> {
    nivel_tipico(&cazables(d, m))
}

/// "Nivel 14" o "Nivel 36 a 45".
pub fn texto_nivel(n: (i32, i32)) -> String {
    if n.0 == n.1 {
        format!("Nivel {}", n.0)
    } else {
        format!("Nivel {} a {}", n.0, n.1)
    }
}

/// Un piso de un lugar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Piso {
    pub mapa: i16,
    pub detalle: String,
    pub nivel: Option<i32>,
    pub criaturas: u32,
    pub col: usize,
    pub fila: usize,
    /// Casilla en la textura.
    pub dibujo: usize,
    /// Escaleras y puertas a otros pisos: `(x, y, mapa, x, y)`.
    pub escaleras: Vec<(i16, i16, i16, i16, i16)>,
    /// Puertas que salen del lugar.
    pub afuera: Vec<(i16, i16)>,
}

/// Un lugar entero: los mapas que se llaman igual.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lamina {
    pub nombre: String,
    /// Del piso más fácil al más difícil.
    pub nivel: Option<(i32, i32)>,
    /// Nivel típico de todas sus criaturas: con este se ordena.
    pub tipico: Option<i32>,
    pub jefes: Vec<String>,
    pub cols: usize,
    pub filas: usize,
    pub pisos: Vec<Piso>,
    /// Por dónde se entra desde otros lugares: `(mapa, x, y)`.
    pub entradas: Vec<(i32, i32, i32)>,
}

/// Palabras del nombre, ordenadas: "Newbie Dungeon" y "Dungeon Newbie" son el mismo lugar.
fn clave_nombre(base: &str) -> String {
    let mut v: Vec<String> = base.to_lowercase().split_whitespace().map(str::to_string).collect();
    v.sort();
    v.join(" ")
}

/// Los lugares de la pestaña Dungeons (`dungeons`) u Otros lugares, sin ubicar ni dibujar. Primero
/// los que tienen criaturas, del más fácil al más difícil.
pub fn lugares(d: &DatosJuego, mm: &MapaMundo, dungeons: bool) -> Vec<Lamina> {
    let mut numeros: Vec<i32> = d.mapas.keys().copied().collect();
    numeros.sort();
    let mut out: Vec<(String, Lamina)> = Vec::new();
    for n in numeros {
        let Ok(mapa) = i16::try_from(n) else { continue };
        let m = &d.mapas[&n];
        let grilla = en_grilla(mm, mapa);
        let va = if dungeons {
            es_dungeon(m, grilla)
        } else {
            !grilla && !es_dungeon(m, false) && !m.nombre.trim().is_empty()
        };
        if !va {
            continue;
        }
        let (base, detalle) = nombre_base(&m.nombre);
        let base = if base.is_empty() { format!("Mapa {n}") } else { base };
        let piso = Piso {
            mapa,
            detalle,
            nivel: nivel_de_mapa(d, m),
            criaturas: cazables(d, m).iter().map(|c| c.1).sum(),
            ..Default::default()
        };
        let k = clave_nombre(&base);
        match out.iter_mut().find(|e| e.0 == k) {
            Some(e) => e.1.pisos.push(piso),
            None => out.push((k, Lamina { nombre: base, pisos: vec![piso], ..Default::default() })),
        }
    }
    let mut out: Vec<Lamina> = out.into_iter().map(|e| e.1).collect();
    for l in &mut out {
        let mapas: Vec<i32> = l.pisos.iter().map(|p| p.mapa as i32).collect();
        let todas: Vec<(f64, u32)> = mapas.iter().flat_map(|n| cazables(d, &d.mapas[n])).collect();
        l.tipico = nivel_tipico(&todas);
        let niveles = || l.pisos.iter().filter_map(|p| p.nivel);
        l.nivel = niveles().min().zip(niveles().max());
        for n in &mapas {
            let m = &d.mapas[n];
            for c in m.npcs.iter().filter_map(|e| d.npc(e.npc)).filter(|c| c.jefe) {
                if !l.jefes.contains(&c.nombre) {
                    l.jefes.push(c.nombre.clone());
                }
            }
            l.entradas.extend(m.entradas.iter().filter(|e| !mapas.contains(&e.0)));
        }
    }
    out.sort_by_key(|l| (l.tipico.unwrap_or(i32::MAX), l.nombre.to_lowercase()));
    out
}

/// Un piso para la lámina: los colores del minimapa aclarados hasta que se distingan (las cuevas son
/// casi negras), el vacío transparente y un contorno alrededor de lo dibujado.
pub fn pintar_piso(baldosas: &[[u8; 4]]) -> Vec<[u8; 4]> {
    const CONTORNO: [u8; 4] = [158, 126, 72, 255];
    let luz = |c: &[u8; 4]| (c[0] as u32 * 3 + c[1] as u32 * 6 + c[2] as u32) / 10;
    // El vacío es negro, o el gris casi negro que da la vuelta a todo el mapa.
    let orilla = (0..100).flat_map(|i| [i, 9900 + i, i * 100, i * 100 + 99]);
    let mut cuenta: std::collections::HashMap<[u8; 4], u32> = Default::default();
    for i in orilla {
        *cuenta.entry(baldosas[i]).or_default() += 1;
    }
    let fondo = cuenta.into_iter().max_by_key(|e| (e.1, e.0)).map(|e| e.0).filter(|c| luz(c) < 40);
    let vacio = |c: &[u8; 4]| c[..3] == [0, 0, 0] || Some(*c) == fondo;
    let mut luces: Vec<u32> = baldosas.iter().filter(|c| !vacio(c)).map(luz).collect();
    if luces.is_empty() {
        return vec![[0; 4]; baldosas.len()];
    }
    luces.sort_unstable();
    let brillo = luces[luces.len() * 85 / 100].max(1) as f32;
    let k = (135.0 / brillo).clamp(1.0, 3.5);
    let lleno = |x: i32, y: i32| {
        (0..100).contains(&x) && (0..100).contains(&y) && !vacio(&baldosas[(y * 100 + x) as usize])
    };
    (0..baldosas.len() as i32)
        .map(|i| {
            let (x, y) = (i % 100, i / 100);
            if lleno(x, y) {
                let c = baldosas[i as usize];
                let a = |v: u8| (v as f32 * k).min(255.0) as u8;
                [a(c[0]), a(c[1]), a(c[2]), 255]
            } else if [(-1, 0), (1, 0), (0, -1), (0, 1)].iter().any(|d| lleno(x + d.0, y + d.1)) {
                CONTORNO
            } else {
                [0; 4]
            }
        })
        .collect()
}

/// Las láminas de las dos pestañas con sus dibujos, antes de subirlos a la placa de video.
pub struct Laminas {
    pub dungeons: Vec<Lamina>,
    pub otros: Vec<Lamina>,
    ancho: usize,
    alto: usize,
    rgba: Vec<u8>,
}

/// Lee los mapas de todos los lugares, ubica los pisos por sus salidas y los dibuja.
pub fn armar(dir: &Path, minimapa: &[u32], d: &DatosJuego, mm: &MapaMundo) -> Laminas {
    let mut listas = [lugares(d, mm, true), lugares(d, mm, false)];
    let total: usize = listas.iter().flatten().map(|l| l.pisos.len()).sum();
    let (ancho, alto) = (COLUMNAS_TEX * CASILLA, total.div_ceil(COLUMNAS_TEX).max(1) * CASILLA);
    let mut rgba = vec![0u8; ancho * alto * 4];
    let mut k = 0;
    for l in listas.iter_mut().flatten() {
        let mapas: Vec<i16> = l.pisos.iter().map(|p| p.mapa).collect();
        let mut salidas: Vec<SalidasDe> = Vec::new();
        for p in &mut l.pisos {
            p.dibujo = k;
            k += 1;
            let m = std::fs::read(ruta_mapa(dir, p.mapa)).ok().and_then(|b| ao_recursos::csm::Mapa::leer(&b).ok());
            let Some(m) = m else {
                salidas.push((p.mapa, Vec::new()));
                continue;
            };
            let (ox, oy) = ((p.dibujo % COLUMNAS_TEX) * CASILLA + 1, (p.dibujo / COLUMNAS_TEX) * CASILLA + 1);
            for (i, c) in pintar_piso(&pintar_baldosas(&m, minimapa)).iter().enumerate() {
                let o = ((oy + i / 100) * ancho + ox + i % 100) * 4;
                rgba[o..o + 4].copy_from_slice(c);
            }
            for s in &m.salidas {
                let borde = s.0 <= 11 || s.0 >= 90 || s.1 <= 9 || s.1 >= 92;
                if s.2 == p.mapa {
                    continue;
                }
                if mapas.contains(&s.2) {
                    if !borde && !p.escaleras.iter().any(|e| e.2 == s.2 && (e.0 - s.0).abs().max((e.1 - s.1).abs()) <= 3) {
                        p.escaleras.push((s.0, s.1, s.2, s.3, s.4));
                    }
                } else if !p.afuera.iter().any(|e| (e.0 - s.0).abs().max((e.1 - s.1).abs()) <= 3) {
                    p.afuera.push((s.0, s.1));
                }
            }
            salidas.push((p.mapa, m.salidas.iter().map(|s| (s.0, s.1, s.2)).collect()));
        }
        for (n, c, f) in ubicar(&salidas) {
            if let Some(p) = l.pisos.iter_mut().find(|p| p.mapa == n) {
                (p.col, p.fila) = (c, f);
            }
        }
        l.cols = l.pisos.iter().map(|p| p.col).max().unwrap_or(0) + 1;
        l.filas = l.pisos.iter().map(|p| p.fila).max().unwrap_or(0) + 1;
    }
    let [dungeons, otros] = listas;
    Laminas { dungeons, otros, ancho, alto, rgba }
}

/// Las láminas listas para dibujar.
pub struct Atlas {
    pub dungeons: Vec<Lamina>,
    pub otros: Vec<Lamina>,
    pub tex: macroquad::texture::Texture2D,
}

/// C-243 (P-154): las salidas eran verdes, casi iguales a los compañeros de grupo.
const COLOR_SALIDA: Color = WHITE;

/// Punto de una escalera, puerta o salida.
fn punto(ui: &crate::ui::Ui, x: f32, y: f32, c: Color) {
    ui.rect(r(x - 2.0, y - 2.0, 5.0, 5.0), BLACK);
    ui.rect(r(x - 1.0, y - 1.0, 3.0, 3.0), c);
}

impl Atlas {
    /// Dibuja un piso en `c` con sus escaleras y salidas.
    pub fn dibujar_piso(&self, ui: &crate::ui::Ui, p: &Piso, c: R) {
        let (u, w) = ((p.dibujo % COLUMNAS_TEX) * CASILLA + 1, (p.dibujo / COLUMNAS_TEX) * CASILLA + 1);
        ui.imagen_parte(&self.tex, r(u as f32, w as f32, 100.0, 100.0), c, WHITE);
        self.puntos(ui, p, c);
    }

    fn puntos(&self, ui: &crate::ui::Ui, p: &Piso, c: R) {
        let k = c.w / 100.0;
        for e in &p.escaleras {
            punto(ui, c.x + e.0 as f32 * k, c.y + e.1 as f32 * k, AMARILLO);
        }
        for e in &p.afuera {
            punto(ui, c.x + e.0 as f32 * k, c.y + e.1 as f32 * k, COLOR_SALIDA);
        }
    }

    pub fn subir(l: Laminas) -> Atlas {
        let tex = crate::recursos::textura_rgba(l.ancho as u16, l.alto as u16, &l.rgba);
        tex.set_filter(macroquad::texture::FilterMode::Linear);
        Atlas { dungeons: l.dungeons, otros: l.otros, tex }
    }

    /// El lugar donde está el mapa `n`.
    pub fn lugar_de(&self, n: i16) -> Option<&Lamina> {
        self.dungeons.iter().chain(&self.otros).find(|l| l.pisos.iter().any(|p| p.mapa == n))
    }
}

/// Dónde va un lugar en la lámina, en píxeles desde arriba a la izquierda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sitio {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    /// Lado de cada piso.
    pub lado: f32,
}

const ALTO_BANDA: f32 = 24.0;

/// Renglones de texto arriba de los pisos: nombre, nivel y jefe.
fn alto_titulo(l: &Lamina) -> f32 {
    15.0 + if l.nivel.is_some() { 13.0 } else { 0.0 } + if l.jefes.is_empty() { 0.0 } else { 13.0 } + 2.0
}

/// Banda de nivel de un lugar (el título que lo agrupa).
fn banda(l: &Lamina, dungeons: bool) -> &'static str {
    match l.tipico {
        None if dungeons => "Sin criaturas para cazar",
        None => "Sin criaturas",
        Some(_) if !dungeons => "Con criaturas",
        Some(..=11) => "Para empezar: nivel 1 a 11",
        Some(12..=19) => "Nivel 12 a 19",
        Some(20..=27) => "Nivel 20 a 27",
        Some(28..=35) => "Nivel 28 a 35",
        Some(36..=44) => "Nivel 36 a 44",
        Some(45..=50) => "Nivel 45 a 50",
        Some(_) => "Nivel 51 o más",
    }
}

/// Acomoda los lugares en `ancho` píxeles, banda por banda: cada uno va lo más arriba que entre, los
/// más altos primero. `ancho_texto` es lo que mide el nombre de cada uno. Devuelve los títulos de las
/// bandas con su altura, el sitio de cada lugar y el alto total.
pub fn acomodar(
    ls: &[Lamina],
    ancho_texto: &[f32],
    ancho: f32,
    dungeons: bool,
) -> (Vec<(f32, &'static str)>, Vec<Sitio>, f32) {
    const PASO: f32 = 4.0;
    const MARGEN: f32 = 12.0;
    let columnas = (ancho / PASO) as usize;
    let mut sitios = vec![Sitio { x: 0.0, y: 0.0, w: 0.0, h: 0.0, lado: 0.0 }; ls.len()];
    let mut titulos = Vec::new();
    let mut piso = 0.0f32;
    let mut i = 0;
    while i < ls.len() {
        let b = banda(&ls[i], dungeons);
        let fin = (i..ls.len()).find(|&k| banda(&ls[k], dungeons) != b).unwrap_or(ls.len());
        titulos.push((piso, b));
        let mut alturas = vec![piso + ALTO_BANDA; columnas];
        for k in i..fin {
            let (l, s) = (&ls[k], &mut sitios[k]);
            let (c, f) = (l.cols.max(1) as f32, l.filas.max(1) as f32);
            s.lado = LADO_PISO
                .min((ancho - ENTRE_PISOS * (c - 1.0)) / c)
                .min((400.0 - ENTRE_PISOS * (f - 1.0)) / f);
            s.w = (c * s.lado + (c - 1.0) * ENTRE_PISOS).max(ancho_texto[k].min(170.0)).min(ancho);
            s.h = alto_titulo(l) + f * s.lado + (f - 1.0) * ENTRE_PISOS;
        }
        let mut orden: Vec<usize> = (i..fin).collect();
        orden.sort_by(|&a, &b| sitios[b].h.total_cmp(&sitios[a].h));
        for k in orden {
            let ocupa = (((sitios[k].w + MARGEN) / PASO).ceil() as usize).min(columnas);
            let (y, x) = (0..=columnas - ocupa)
                .map(|x| (alturas[x..x + ocupa].iter().copied().fold(0.0, f32::max), x))
                .min_by(|a, b| a.0.total_cmp(&b.0))
                .unwrap_or((piso + ALTO_BANDA, 0));
            (sitios[k].x, sitios[k].y) = (x as f32 * PASO, y);
            alturas[x..x + ocupa].fill(y + sitios[k].h + MARGEN);
        }
        piso = alturas.iter().copied().fold(piso, f32::max) + 4.0;
        i = fin;
    }
    (titulos, sitios, piso)
}

/// Marca de la boca de un dungeon en el mapa de la superficie: un arco oscuro con borde dorado.
pub fn marca_entrada(ui: &crate::ui::Ui, x: f32, y: f32, encima: bool) {
    let c = if encima { WHITE } else { AMARILLO };
    ui.rect(r(x - 5.0, y - 3.0, 11.0, 8.0), BLACK);
    ui.rect(r(x - 3.0, y - 5.0, 7.0, 2.0), BLACK);
    ui.rect(r(x - 4.0, y - 2.0, 9.0, 6.0), c);
    ui.rect(r(x - 2.0, y - 4.0, 5.0, 2.0), c);
    ui.rect(r(x - 2.0, y - 1.0, 5.0, 5.0), Color::new(0.08, 0.05, 0.03, 1.0));
    ui.rect(r(x - 1.0, y - 2.0, 3.0, 1.0), Color::new(0.08, 0.05, 0.03, 1.0));
}

impl App {
    /// La lámina de lugares a la izquierda y el panel del mapa elegido a la derecha.
    pub fn vista_laminas(&mut self, v: &mut Vista, caja: R, dungeons: bool, pie: &mut String) {
        let aca = self.mundo.mapa;
        let Some(atlas) = v.atlas.take() else {
            self.ui.texto_centrado(
                "Falta Init/coverao-datos.json: llega con la próxima actualización del cliente.",
                caja.x + caja.w / 2.0,
                caja.y + caja.h / 2.0,
                13.0,
                C_TEXTO,
            );
            return;
        };
        let ls = if dungeons { &atlas.dungeons } else { &atlas.otros };
        let izq = r(caja.x, caja.y, caja.w - ANCHO_PANEL - 6.0, caja.h);
        self.ui.rect(izq, PIEDRA);
        self.ui.borde(izq, C_BORDE);
        let hoja = r(izq.x + 4.0, izq.y + 4.0, izq.w - 8.0, izq.h - 8.0);
        self.ui.rect(hoja, PERGAMINO);
        let zona = r(hoja.x + 8.0, hoja.y + 6.0, hoja.w - 22.0, hoja.h - 8.0);
        // C-243: también tiene que entrar el nombre del jefe con la letra más chica.
        let anchos: Vec<f32> = ls
            .iter()
            .map(|l| self.ui.ancho_texto_ex(&l.nombre, 12.0, true).max(self.ui.ancho_texto(&l.jefes.join(", "), 10.0)) + 2.0)
            .collect();
        let (titulos, sitios, alto) = acomodar(ls, &anchos, zona.w, dungeons);
        let max = (alto - zona.h).max(0.0);
        if hoja.contiene(self.ui.mouse) && self.ui.rueda != 0.0 {
            v.lista_scroll -= self.ui.rueda.signum() * 48.0;
        }
        if std::mem::take(&mut v.centrar) {
            // Al abrir la pestaña, el lugar elegido o donde está el jugador queda a la vista.
            let de = |n: i16| ls.iter().position(|l| l.pisos.iter().any(|p| p.mapa == n));
            v.lista_scroll = v
                .elegido
                .and_then(de)
                .or_else(|| de(aca))
                .map_or(0.0, |k| sitios[k].y + sitios[k].h / 2.0 - zona.h / 2.0);
        }
        v.lista_scroll = v.lista_scroll.clamp(0.0, max);
        let (ox, oy) = (zona.x, zona.y - v.lista_scroll);
        let adentro = hoja.contiene(self.ui.mouse);
        self.ui.recortar(Some(hoja));
        for (y, t) in &titulos {
            let y = oy + y;
            if y + ALTO_BANDA < hoja.y || y > hoja.y + hoja.h {
                continue;
            }
            let tw = self.ui.ancho_texto_ex(t, 13.0, true);
            let cx = zona.x + zona.w / 2.0;
            for (a, b) in [(zona.x, cx - tw / 2.0 - 8.0), (cx + tw / 2.0 + 8.0, zona.x + zona.w)] {
                self.ui.rect(r(a, y + 9.0, (b - a).max(0.0), 1.0), C_BORDE);
                self.ui.rect(r(a, y + 10.0, (b - a).max(0.0), 1.0), BLACK);
            }
            self.ui.texto_ex(t, cx - tw / 2.0, y + 1.0, 13.0, C_TITULO, true);
        }
        let mut elegir = None;
        let mut globo: Option<Vec<String>> = None;
        let mut etiqueta = None;
        for (l, s) in ls.iter().zip(&sitios) {
            let (x, y) = (ox + s.x, oy + s.y);
            if y + s.h < hoja.y || y > hoja.y + hoja.h {
                continue;
            }
            self.ui.texto_ex(&cortar(&self.ui, &l.nombre, s.w.max(100.0), 12.0), x, y, 12.0, C_TITULO, true);
            let mut ty = y + 14.0;
            if let Some(n) = l.nivel {
                self.ui.texto(&texto_nivel(n), x, ty, 11.0, C_TEXTO);
                ty += 13.0;
            }
            if let Some(j) = l.jefes.first() {
                let (t, solo) = if l.jefes.len() > 1 {
                    (format!("Jefes: {}", l.jefes.join(", ")), l.jefes.join(", "))
                } else {
                    (format!("Jefe: {j}"), j.clone())
                };
                // Si no entra, el nombre solo y con letra más chica antes que cortarlo.
                let w = s.w.max(100.0);
                let entra = |t: &str, px: f32| self.ui.ancho_texto(t, px) <= w;
                let (t, px) = match [(&t, 11.0), (&solo, 11.0), (&solo, 10.0)].into_iter().find(|(t, px)| entra(t, *px)) {
                    Some((t, px)) => (t.clone(), px),
                    None => (cortar(&self.ui, &solo, w, 10.0), 10.0),
                };
                self.ui.texto(&t, x, ty, px, ROJIZO);
            }
            let y = y + alto_titulo(l);
            let k = s.lado / 100.0;
            let celda = |p: &Piso| {
                r(
                    x + p.col as f32 * (s.lado + ENTRE_PISOS),
                    y + p.fila as f32 * (s.lado + ENTRE_PISOS),
                    s.lado,
                    s.lado,
                )
            };
            for p in &l.pisos {
                let c = celda(p);
                self.ui.rect(c, Color::new(0.0, 0.0, 0.0, 0.28));
                atlas.dibujar_piso(&self.ui, p, c);
            }
            // Escaleras entre pisos y salidas.
            for p in &l.pisos {
                let c = celda(p);
                for e in &p.escaleras {
                    let Some(q) = l.pisos.iter().find(|q| q.mapa == e.2).map(&celda) else { continue };
                    let (x0, y0) = (c.x + e.0 as f32 * k, c.y + e.1 as f32 * k);
                    let (x1, y1) = (q.x + e.3 as f32 * k, q.y + e.4 as f32 * k);
                    let g = self.ui.s(1.0).max(1.0);
                    let color = Color::new(1.0, 0.86, 0.1, 0.35);
                    draw_line(self.ui.x(x0), self.ui.y(y0), self.ui.x(x1), self.ui.y(y1), g, color);
                }
            }
            for p in &l.pisos {
                let c = celda(p);
                atlas.puntos(&self.ui, p, c);
                if v.elegido == Some(p.mapa) {
                    self.ui.borde(c, CELESTE);
                    self.ui.borde(r(c.x - 1.0, c.y - 1.0, c.w + 2.0, c.h + 2.0), CELESTE);
                }
                if p.mapa == aca {
                    self.ui.borde(r(c.x - 1.0, c.y - 1.0, c.w + 2.0, c.h + 2.0), AMARILLO);
                    self.ui.borde(c, AMARILLO);
                    if (get_time() * 2.0) as i64 % 2 == 0 {
                        let (px, py) = (c.x + self.mundo.user_x as f32 * k, c.y + self.mundo.user_y as f32 * k);
                        self.ui.rect(r(px - 2.0, py - 2.0, 5.0, 5.0), Color::new(1.0, 0.0, 0.0, 1.0));
                    }
                    etiqueta = Some(c);
                }
                if self.tutorial.destino() == Some(p.mapa) {
                    self.tutorial_en_celda(c);
                }
                for m in self.mundo.party.iter().filter(|m| m.mapa == p.mapa) {
                    let (px, py) = (c.x + m.x as f32 * k, c.y + m.y as f32 * k);
                    self.ui.rect(r(px - 3.0, py - 3.0, 7.0, 7.0), BLACK);
                    self.ui.rect(r(px - 2.0, py - 2.0, 5.0, 5.0), crate::hud::COLOR_PARTY);
                    self.ui.texto_contorno(&m.nombre, px + 6.0, py - 7.0, 11.0, crate::hud::COLOR_PARTY, true);
                }
                if adentro && c.contiene(self.ui.mouse) {
                    self.ui.borde(c, WHITE);
                    let mut t = vec![if p.detalle.is_empty() {
                        l.nombre.clone()
                    } else {
                        format!("{} — {}", l.nombre, p.detalle)
                    }];
                    t.push(match p.nivel {
                        Some(n) => format!("Nivel {n} · {} criaturas · mapa {}", p.criaturas, p.mapa),
                        None => format!("Sin criaturas para cazar · mapa {}", p.mapa),
                    });
                    globo = Some(t);
                    *pie = format!("Mapa {}: {} — click para ver sus criaturas y lo que sueltan", p.mapa, l.nombre);
                    if self.ui.click && !self.ui.click_usado {
                        self.ui.click_usado = true;
                        elegir = Some(p.mapa);
                    }
                }
            }
        }
        if let Some(c) = etiqueta {
            let t = "Estás acá";
            let tw = self.ui.ancho_texto_ex(t, 12.0, true);
            let x = (c.x + c.w / 2.0 - tw / 2.0).clamp(hoja.x + 2.0, hoja.x + hoja.w - tw - 2.0);
            self.ui.rect(r(x - 3.0, c.y + c.h - 16.0, tw + 6.0, 15.0), Color::new(0.0, 0.0, 0.0, 0.75));
            self.ui.texto_ex(t, x, c.y + c.h - 15.0, 12.0, AMARILLO, true);
        }
        self.ui.recortar(None);
        if ls.is_empty() {
            let (cx, cy) = (hoja.x + hoja.w / 2.0, hoja.y + 40.0);
            self.ui.texto_centrado("No hay lugares para mostrar.", cx, cy, 13.0, C_GRIS);
        }
        if max > 0.0 {
            let barra = r(hoja.x + hoja.w - 7.0, hoja.y + 2.0, 5.0, hoja.h - 4.0);
            self.ui.rect(barra, Color::new(0.0, 0.0, 0.0, 0.5));
            let hh = (barra.h * zona.h / alto).max(20.0);
            let by = barra.y + (barra.h - hh) * (v.lista_scroll / max);
            self.ui.rect(r(barra.x, by, barra.w, hh), C_BORDE);
        }
        v.atlas = Some(atlas);
        if let Some(n) = elegir {
            self.son.wav_nombre("click", 0);
            if v.elegido != Some(n) {
                v.elegido = Some(n);
                v.npc_abierto = None;
                v.scroll = 0.0;
            }
        }
        let a = r(caja.x + caja.w - ANCHO_PANEL, caja.y, ANCHO_PANEL, caja.h);
        match v.elegido {
            Some(n) => {
                if self.panel_mapa(v, a, n, "", n == aca) {
                    v.elegido = None;
                    v.npc_abierto = None;
                }
            }
            None => self.panel_referencias(a, dungeons),
        }
        if let Some(t) = globo {
            let tw = t.iter().map(|l| self.ui.ancho_texto(l, 12.0)).fold(0.0, f32::max);
            let h = t.len() as f32 * 15.0 + 4.0;
            let x = (self.ui.mouse.x + 14.0).min(caja.x + caja.w - tw - 8.0);
            let y = (self.ui.mouse.y + 16.0).min(caja.y + caja.h - h);
            self.ui.rect(r(x - 4.0, y - 2.0, tw + 8.0, h), PERGAMINO);
            self.ui.borde(r(x - 4.0, y - 2.0, tw + 8.0, h), C_BORDE);
            for (i, l) in t.iter().enumerate() {
                self.ui.texto(l, x, y + i as f32 * 15.0, 12.0, if i == 0 { C_TITULO } else { C_TEXTO });
            }
        }
    }

    /// Sin nada elegido: qué es cada marca.
    fn panel_referencias(&mut self, a: R, dungeons: bool) {
        self.ui.rect(a, PIEDRA);
        self.ui.borde(a, C_BORDE);
        let dentro = r(a.x + 6.0, a.y + 6.0, a.w - 12.0, a.h - 12.0);
        self.ui.rect(dentro, PERGAMINO);
        let (x, mut y) = (dentro.x + 10.0, dentro.y + 12.0);
        let t = if dungeons {
            "Los dungeons, del más fácil al más difícil, con todos sus pisos. Elegí uno para ver por dónde se entra, qué criaturas tiene, cuánta experiencia y oro dan y qué sueltan."
        } else {
            "Lugares que no están en el mapa del mundo: interiores, islas y zonas de eventos. Elegí uno para ver qué hay."
        };
        for l in self.ui.envolver(t, dentro.w - 20.0, 12.0) {
            self.ui.texto(&l, x, y, 12.0, C_TEXTO);
            y += 16.0;
        }
        y += 10.0;
        for (c, t) in [(AMARILLO, "Escalera o puerta a otro piso"), (COLOR_SALIDA, "Salida"), (crate::hud::COLOR_PARTY, "Compañero de grupo")] {
            self.ui.rect(r(x, y + 3.0, 9.0, 9.0), BLACK);
            self.ui.rect(r(x + 2.0, y + 5.0, 5.0, 5.0), c);
            self.ui.texto(t, x + 16.0, y, 12.0, C_TEXTO);
            y += 18.0;
        }
        self.ui.rect(r(x, y + 4.0, dentro.w - 20.0, 1.0), C_BORDE_OSCURO);
        y += 12.0;
        if dungeons {
            for l in self.ui.envolver("Con la rueda del mouse se sube y se baja. Las bocas de los dungeons también están marcadas en la pestaña Superficie.", dentro.w - 20.0, 12.0) {
                self.ui.texto(&l, x, y, 12.0, C_GRIS);
                y += 16.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nivel_como_el_inventario() {
        // Las criaturas de referencia y una de cada lado.
        assert_eq!(nivel_npc(5, 1).round() as i32, 1);
        assert_eq!(nivel_npc(1, 1).round() as i32, 1);
        assert_eq!(nivel_npc(3000, 1).round() as i32, 10);
        assert_eq!(nivel_npc(10_000, 400).round() as i32, 45);
        assert_eq!(nivel_npc(21_000, 400).round() as i32, 50);
        assert!(nivel_npc(130_000, 345) > 55.0);
        assert_eq!(nivel_tipico(&[]), None);
        assert_eq!(nivel_tipico(&[(5.0, 0)]), None);
        assert_eq!(nivel_tipico(&[(40.4, 3), (3.0, 1)]), Some(40));
        assert_eq!(texto_nivel((14, 14)), "Nivel 14");
        assert_eq!(texto_nivel((36, 45)), "Nivel 36 a 45");
        assert_eq!(clave_nombre("Newbie Dungeon"), clave_nombre("Dungeon  newbie"));
    }

    /// Nada encimado, nada afuera, cada lugar debajo del título de su banda.
    #[test]
    fn acomodar_sin_superponer() {
        let l = |tipico: Option<i32>, cols: usize, filas: usize| Lamina {
            tipico,
            nivel: tipico.map(|t| (t, t)),
            cols,
            filas,
            pisos: vec![Piso::default(); cols * filas],
            ..Default::default()
        };
        let ls = vec![
            l(Some(3), 1, 1),
            l(Some(5), 3, 2),
            l(Some(8), 1, 4),
            l(Some(9), 2, 1),
            l(Some(15), 9, 1),
            l(Some(38), 1, 1),
            l(None, 1, 1),
            l(None, 1, 12),
        ];
        let anchos = vec![150.0; ls.len()];
        let (titulos, s, alto) = acomodar(&ls, &anchos, 440.0, true);
        assert_eq!(titulos.len(), 4);
        assert_eq!(titulos[3].1, "Sin criaturas para cazar");
        for (i, a) in s.iter().enumerate() {
            assert!(a.x >= 0.0 && a.x + a.w <= 440.5 && a.y + a.h <= alto && a.lado > 20.0, "{a:?}");
            for b in &s[i + 1..] {
                let lejos = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
                assert!(lejos, "{a:?} {b:?}");
            }
        }
        assert!(s[5].y > titulos[2].0 && s[5].y < titulos[3].0);
    }

    #[test]
    fn pintar_aclara_y_deja_transparente_el_vacio() {
        // El fondo gris casi negro que da la vuelta al mapa también es vacío.
        let mut b = vec![[21u8, 20, 20, 255]; 10_000];
        for y in 40..60 {
            for x in 40..60 {
                b[y * 100 + x] = [30, 25, 20, 255];
            }
        }
        let p = pintar_piso(&b);
        assert_eq!(p[0], [0; 4]);
        assert_eq!(p[50 * 100 + 50], [105, 87, 70, 255]);
        // El contorno va pegado a lo dibujado.
        assert_eq!(p[50 * 100 + 39][3], 255);
        assert_eq!(p[50 * 100 + 38], [0; 4]);
        assert!(pintar_piso(&vec![[0u8, 0, 0, 255]; 10_000]).iter().all(|c| *c == [0; 4]));
    }
}
