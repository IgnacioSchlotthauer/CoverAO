//! C-286 (P-257): cómo se ve cada hechizo: lo que vuela del que lanza al objetivo, lo que cae del cielo, los símbolos
//! que suben, el círculo del piso y las chispas, junto con la animación o la partícula de siempre.
//!
//! El servidor manda qué hechizo es, quién y a quién ([`ao_protocol::PaqueteExtra::Conjuro`], D-597) y acá se busca en
//! `assets/conjuros.txt`. El que no está, o con la opción apagada, se ve como en el cliente viejo. El daño no espera a
//! que llegue lo que vuela: es sólo el dibujo, y tarda menos de un tercio de segundo.

use std::collections::HashMap;
use std::sync::OnceLock;

use macroquad::prelude::*;

use crate::mundo::Personaje;
use crate::particulas::Grupo;
use crate::recursos::{Anim, Recursos};

const TABLA: &str = include_str!("../assets/conjuros.txt");

/// Los que vuelan (cuatro cuadros cada uno) y el color de sus chispas, en el orden de la hoja.
const VUELAN: [(&str, u32); 16] = [
    ("fuego", 0xFF9020),
    ("hielo", 0xA0E8FF),
    ("rayo", 0x70B0FF),
    ("calavera", 0xB080FF),
    ("hueso", 0xE8E0C8),
    ("espina", 0x70C040),
    ("lanza", 0xFFE080),
    ("nota", 0xFFB0C0),
    ("viento", 0xC0FFD8),
    ("roca", 0xB08860),
    ("agua", 0x60B0FF),
    ("veneno", 0x80E030),
    ("avispas", 0xE0C040),
    ("vacio", 0x9050E0),
    ("arcano", 0xC890FF),
    ("daga", 0x8060C0),
];
const SIMBOLOS: [&str; 16] = [
    "cruz", "corazon", "ala", "fuerza", "flecha_arriba", "flecha_abajo", "estrella", "ojo", "ojo_tapado", "pluma", "craneo", "huella", "escudo",
    "cadena", "hoja", "destello",
];
const CIRCULOS: [&str; 8] = ["arcano", "sagrado", "natural", "sombrio", "fuego", "hielo", "demonio", "agua"];

/// Los que se ven a la vez: de más, se va el más viejo.
const MAXIMO: usize = 48;
/// Segundos: lo que tarda en cruzar una baldosa, el mínimo y el máximo del vuelo, y entre dos seguidos.
const POR_BALDOSA: f64 = 0.032;
const VUELO: (f64, f64) = (0.10, 0.28);
const CAIDA: f64 = 0.24;
const ENTRE_DOS: f64 = 0.07;
/// Lo que duran los símbolos y el círculo desde que llega.
const DURA: f64 = 0.95;
const DURAN_CHISPAS: f64 = 0.38;

/// Un dibujo de la hoja: desde qué cuadro y cuántos tiene.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dibujo {
    x: u16,
    y: u16,
    cuadros: u8,
}

/// Varios del mismo dibujo.
type Varios = Option<(Dibujo, u8)>;

/// Lo que se ve de un hechizo (una línea de `conjuros.txt`).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Efecto {
    vuela: Varios,
    cae: Varios,
    sube: Varios,
    baja: Varios,
    gira: Varios,
    medalla: Option<Dibujo>,
    circulo: Option<u8>,
    fx: Option<(i16, u32)>,
    particula: Option<(i16, Option<u32>)>,
    chispas: Option<u32>,
}

fn dibujo(nombre: &str) -> Option<Dibujo> {
    if let Some(k) = VUELAN.iter().position(|v| v.0 == nombre) {
        return Some(Dibujo { x: (k % 2 * 128) as u16, y: (k / 2 * 32) as u16, cuadros: 4 });
    }
    let k = SIMBOLOS.iter().position(|v| *v == nombre)?;
    Some(Dibujo { x: (k % 8 * 32) as u16, y: (256 + k / 8 * 32) as u16, cuadros: 1 })
}

fn varios(v: &str) -> Option<(Dibujo, u8)> {
    let (n, cuantos) = v.split_once('*').unwrap_or((v, "1"));
    Some((dibujo(n)?, cuantos.parse().ok().filter(|c| (1..=8).contains(c))?))
}

/// Una línea ya sin el número. `Err` con la palabra que no se entiende.
fn leer_efecto(texto: &str) -> Result<Efecto, String> {
    let mut e = Efecto::default();
    for palabra in texto.split_whitespace() {
        let (clave, v) = palabra.split_once('=').ok_or(palabra)?;
        let bien = match clave {
            "vuela" | "cae" => {
                let lee = varios(v).filter(|d| d.0.cuadros > 1);
                if let Some(k) = VUELAN.iter().position(|x| Some(x.0) == v.split('*').next()) {
                    e.chispas = e.chispas.or(Some(VUELAN[k].1));
                }
                *(if clave == "vuela" { &mut e.vuela } else { &mut e.cae }) = lee;
                lee.is_some()
            }
            "sube" | "baja" | "gira" => {
                let lee = varios(v);
                *(match clave {
                    "sube" => &mut e.sube,
                    "baja" => &mut e.baja,
                    _ => &mut e.gira,
                }) = lee;
                lee.is_some()
            }
            "medalla" => {
                e.medalla = dibujo(v);
                e.medalla.is_some()
            }
            "circulo" => {
                e.circulo = CIRCULOS.iter().position(|c| *c == v).map(|k| k as u8);
                e.circulo.is_some()
            }
            "fx" => {
                let (n, color) = v.split_once('#').unwrap_or((v, "FFFFFF"));
                e.fx = n.parse().ok().zip(u32::from_str_radix(color, 16).ok());
                e.fx.is_some()
            }
            "particula" => {
                let (n, tinte) = v.split_once('#').map_or((v, None), |(n, c)| (n, Some(c)));
                let tinte = tinte.map(|c| u32::from_str_radix(c, 16));
                e.particula = n.parse().ok().filter(|_| !matches!(tinte, Some(Err(_)))).map(|n| (n, tinte.and_then(Result::ok)));
                e.particula.is_some()
            }
            "chispas" => {
                e.chispas = u32::from_str_radix(v, 16).ok();
                e.chispas.is_some()
            }
            _ => false,
        };
        if !bien {
            return Err(palabra.to_string());
        }
    }
    Ok(e)
}

fn leer_tabla(texto: &str) -> Result<HashMap<i16, Efecto>, String> {
    let mut t = HashMap::new();
    for l in texto.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';')) {
        let (n, resto) = l.split_once('=').ok_or(l)?;
        let n: i16 = n.trim().parse().map_err(|_| l.to_string())?;
        if t.insert(n, leer_efecto(resto).map_err(|p| format!("{n}: {p}"))?).is_some() {
            return Err(format!("{n} repetido"));
        }
    }
    Ok(t)
}

/// El efecto de un hechizo, si tiene uno propio.
pub fn efecto_de(hechizo: i16) -> Option<Efecto> {
    static T: OnceLock<HashMap<i16, Efecto>> = OnceLock::new();
    T.get_or_init(|| leer_tabla(TABLA).unwrap_or_default()).get(&hechizo).copied()
}

fn color(rgb: u32, alfa: f32) -> Color {
    let c = |k: u32| ((rgb >> k) & 0xFF) as f32 / 255.0;
    Color::new(c(16), c(8), c(0), alfa)
}

/// Ruido fijo, de 0 a 1.
fn azar(a: u32, b: u32) -> f32 {
    let n = a.wrapping_mul(374_761_393) ^ b.wrapping_mul(668_265_263);
    let n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0
}

/// Aparece y se va de a poco: 0 al empezar y al terminar, 1 en el medio.
fn aparece(t: f32) -> f32 {
    (t / 0.15).min((1.0 - t) / 0.35).clamp(0.0, 1.0)
}

/// Dónde está dibujado un personaje, en píxeles del mapa (la esquina de su baldosa, con lo que lleva caminado).
fn lugar(p: &Personaje) -> Vec2 {
    vec2(p.x as f32 * 32.0 + p.mov_x, p.y as f32 * 32.0 + p.mov_y)
}

/// Del piso al pecho.
const PECHO: Vec2 = vec2(16.0, 6.0);

/// Un hechizo que se está viendo.
pub struct Conjuro {
    efecto: Efecto,
    /// De dónde salió, si vuela.
    desde: Vec2,
    hacia: i16,
    /// El objetivo, o el último lugar donde se lo vio (si murió, el efecto se termina ahí).
    en: Vec2,
    nacio: f64,
    llega: f64,
    termina: f64,
    semilla: u32,
    fx: Option<Anim>,
    vueltas: i16,
    particula: Option<Grupo>,
    llego: bool,
}

/// Lo que trae el aviso del servidor.
pub struct Aviso {
    pub hechizo: i16,
    pub desde: i16,
    pub hacia: i16,
    pub vueltas: i16,
}

impl Conjuro {
    pub fn nuevo(e: Efecto, a: &Aviso, personajes: &HashMap<i16, Personaje>, ahora: f64) -> Option<Conjuro> {
        let en = lugar(personajes.get(&a.hacia)?);
        let desde = personajes.get(&a.desde).filter(|_| a.desde != a.hacia).map(lugar);
        let mut e = e;
        if desde.is_none() {
            e.vuela = None;
        }
        let desde = desde.unwrap_or(en);
        let tarda = if e.vuela.is_some() {
            ((desde - en).length() as f64 / 32.0 * POR_BALDOSA).clamp(VUELO.0, VUELO.1)
        } else if e.cae.is_some() {
            CAIDA
        } else {
            0.0
        };
        let llega = ahora + tarda;
        let seguidos = [e.vuela, e.cae].iter().flatten().map(|v| v.1).max().unwrap_or(1) as f64 - 1.0;
        Some(Conjuro {
            efecto: e,
            desde,
            hacia: a.hacia,
            en,
            nacio: ahora,
            llega,
            termina: llega + DURA + seguidos * ENTRE_DOS,
            semilla: (ahora * 1000.0) as u64 as u32 ^ (a.hacia as u32) << 16 ^ a.hechizo as u32,
            fx: None,
            vueltas: a.vueltas,
            particula: None,
            llego: false,
        })
    }

    /// Sigue al objetivo y, al llegar, arranca la animación y la partícula. `false` cuando terminó.
    fn avanzar(&mut self, r: &Recursos, personajes: &HashMap<i16, Personaje>, ahora: f64, ms: f32) -> bool {
        if let Some(p) = personajes.get(&self.hacia) {
            self.en = lugar(p);
        }
        if !self.llego && ahora >= self.llega {
            self.llego = true;
            if let Some(d) = self.efecto.fx.and_then(|(n, _)| r.fxs.get(n as usize)) {
                let mut a = Anim::nueva(r, d.animacion as i32);
                a.vueltas = self.vueltas as i32;
                self.fx = Some(a).filter(|a| a.iniciada);
            }
            self.particula = self.efecto.particula.and_then(|(n, tinte)| {
                let mut g = Grupo::nuevo(r, n as usize, 0)?;
                if let Some(c) = tinte {
                    g.tenir(color(c, 1.0));
                }
                Some(g)
            });
        }
        if let Some(a) = &mut self.fx {
            a.avanzar(r, ms);
            if !a.iniciada {
                self.fx = None;
            }
        }
        if self.particula.as_ref().is_some_and(|g| g.muerto() || ahora > self.llega + 4.0) {
            self.particula = None;
        }
        ahora < self.termina || self.fx.is_some() || self.particula.is_some()
    }

    /// El círculo, debajo de los personajes. `o`: dónde queda en la pantalla el (0, 0) del mapa.
    fn dibujar_piso(&self, hoja: &Texture2D, o: Vec2, ahora: f64) {
        let (Some(k), true) = (self.efecto.circulo, self.llego) else { return };
        let t = ((ahora - self.llega) / DURA) as f32;
        if t >= 1.0 {
            return;
        }
        let ancho = 62.0 * (0.55 + 0.45 * (t / 0.18).min(1.0));
        let tam = vec2(ancho, ancho * 0.56);
        let c = o + self.en + vec2(16.0, 27.0) - tam / 2.0;
        let p = DrawTextureParams {
            source: Some(Rect::new((k % 4) as f32 * 64.0, 320.0 + (k / 4) as f32 * 64.0, 64.0, 64.0)),
            dest_size: Some(tam),
            ..Default::default()
        };
        draw_texture_ex(hoja, c.x, c.y, Color::new(1.0, 1.0, 1.0, 0.95 * aparece(t)), p);
    }

    /// Lo que va encima.
    fn dibujar(&mut self, r: &mut Recursos, hoja: &Texture2D, o: Vec2, luz: Color, (ahora, ms): (f64, f32)) {
        let (e, en) = (self.efecto, o + self.en);
        let cuadro = ((ahora - self.nacio) * 14.0) as u32;
        let sprite = |d: Dibujo, centro: Vec2, lado: f32, giro: f32, alfa: f32| {
            let p = DrawTextureParams {
                source: Some(Rect::new(d.x as f32 + (cuadro % d.cuadros as u32) as f32 * 32.0, d.y as f32, 32.0, 32.0)),
                dest_size: Some(Vec2::splat(lado)),
                rotation: giro,
                ..Default::default()
            };
            draw_texture_ex(hoja, centro.x - lado / 2.0, centro.y - lado / 2.0, Color::new(1.0, 1.0, 1.0, alfa), p);
        };
        let gira = |d: Dibujo| d == ROCA || d == VACIO;
        let tarda = (self.llega - self.nacio).max(0.001);

        for (que, cae) in [(e.vuela, false), (e.cae, true)] {
            let Some((d, n)) = que else { continue };
            for k in 0..n {
                let t = ((ahora - self.nacio - k as f64 * ENTRE_DOS) / tarda) as f32;
                if !(0.0..1.0).contains(&t) {
                    continue;
                }
                // Los seguidos no van todos por la misma línea.
                let corre = if n == 1 { 0.0 } else { (azar(self.semilla, k as u32) - 0.5) * if cae { 34.0 } else { 14.0 } };
                let (a, b) = if cae {
                    (en + PECHO + vec2(corre - 44.0, -112.0), en + PECHO + vec2(corre, 8.0))
                } else {
                    (o + self.desde + PECHO, en + PECHO + vec2(0.0, corre))
                };
                let angulo = (b - a).y.atan2((b - a).x) + if gira(d) { ahora as f32 * 11.0 } else { 0.0 };
                for (atras, alfa) in [(0.16, 0.25), (0.08, 0.5), (0.0, 1.0)] {
                    if t > atras {
                        sprite(d, a.lerp(b, t - atras), 32.0, angulo, alfa);
                    }
                }
            }
        }

        if !self.llego {
            return;
        }
        let pasado = ahora - self.llega;
        let t = (pasado / DURA) as f32;
        if t < 1.0 {
            for (que, arriba) in [(e.sube, true), (e.baja, false)] {
                let Some((d, n)) = que else { continue };
                for k in 0..n as u32 {
                    let t = t * 1.35 - 0.35 * k as f32 / n as f32;
                    if (0.0..1.0).contains(&t) {
                        let x = (k as f32 + 0.5) / n as f32 * 36.0 - 18.0 + (azar(self.semilla, 40 + k) - 0.5) * 8.0;
                        let y = if arriba { 22.0 - 48.0 * t } else { -26.0 + 40.0 * t };
                        sprite(d, en + vec2(16.0 + x + (t * 7.0 + k as f32).sin() * 2.0, y), 15.0, 0.0, aparece(t));
                    }
                }
            }
            if let Some((d, n)) = e.gira {
                for k in 0..n {
                    let a = t * 9.0 + k as f32 / n as f32 * std::f32::consts::TAU;
                    let giro = if d == DAGA { a } else { 0.0 };
                    sprite(d, en + vec2(16.0 + a.cos() * 17.0, -20.0 + a.sin() * 6.0), 15.0, giro, aparece(t));
                }
            }
            if let Some(d) = e.medalla {
                let crece = (t / 0.12).min(1.0);
                sprite(d, en + PECHO + vec2(0.0, -10.0 - 14.0 * t), 14.0 + 10.0 * crece, 0.0, 0.9 * aparece(t));
            }
        }
        if let (Some(c), Some((n, tinte))) = (self.fx, e.fx) {
            let d = r.fxs.get(n as usize).copied().unwrap_or_default();
            r.dibujar_grh_aditivo(c.grh, c.indice(), en.x + d.offset_x as f32, en.y + d.offset_y as f32, color(tinte, 1.0), true);
        }
        if let Some(g) = &mut self.particula {
            g.dibujar(r, (en.x + 16.0, en.y), luz, ms);
        }
        if let (Some(c), true) = (e.chispas, pasado < DURAN_CHISPAS) {
            let t = (pasado / DURAN_CHISPAS) as f32;
            for k in 0..12 {
                let a = (k as f32 + azar(self.semilla, 80 + k)) / 12.0 * std::f32::consts::TAU;
                let lejos = (10.0 + 20.0 * azar(self.semilla, 60 + k)) * (1.0 - (1.0 - t) * (1.0 - t));
                let p = en + PECHO + vec2(a.cos() * lejos, a.sin() * lejos + 10.0 * t * t);
                let lado = if k % 3 == 0 { 3.0 } else { 2.0 };
                draw_rectangle(p.x.round(), p.y.round(), lado, lado, color(c, 1.0 - t));
            }
        }
    }
}

const ROCA: Dibujo = Dibujo { x: 128, y: 128, cuadros: 4 };
const VACIO: Dibujo = Dibujo { x: 128, y: 192, cuadros: 4 };
const DAGA: Dibujo = Dibujo { x: 128, y: 224, cuadros: 4 };

/// D-627: el escudo o la flecha hacia abajo de una habilidad que cambia la defensa, centrado en `c`.
pub fn simbolo_defensa(r: &mut Recursos, escudo: bool, c: Vec2, alfa: f32) {
    let (Some(hoja), Some(d)) = (r.incrustada("conjuros"), dibujo(if escudo { "escudo" } else { "flecha_abajo" })) else { return };
    let p = DrawTextureParams {
        source: Some(Rect::new(d.x as f32, d.y as f32, 32.0, 32.0)),
        dest_size: Some(Vec2::splat(LADO_DEFENSA)),
        ..Default::default()
    };
    let (x, y) = ((c.x - LADO_DEFENSA / 2.0).round(), (c.y - LADO_DEFENSA / 2.0).round());
    draw_texture_ex(&hoja, x, y, Color::new(1.0, 1.0, 1.0, alfa), p);
}
const LADO_DEFENSA: f32 = 15.0;

/// Los que se están viendo.
#[derive(Default)]
pub struct Conjuros(Vec<Conjuro>);

impl Conjuros {
    pub fn sumar(&mut self, c: Conjuro) {
        if self.0.len() >= MAXIMO {
            self.0.remove(0);
        }
        self.0.push(c);
    }

    pub fn limpiar(&mut self) {
        self.0.clear();
    }

    /// Un cuadro más, y los círculos del piso.
    pub fn piso(&mut self, r: &mut Recursos, personajes: &HashMap<i16, Personaje>, o: Vec2, ms: f32) {
        let ahora = get_time();
        self.0.retain_mut(|c| c.avanzar(r, personajes, ahora, ms));
        if self.0.iter().any(|c| c.efecto.circulo.is_some()) {
            if let Some(hoja) = r.incrustada("conjuros") {
                let material = r.aditivo.clone();
                if let Some(m) = &material {
                    gl_use_material(m);
                }
                for c in &self.0 {
                    c.dibujar_piso(&hoja, o, ahora);
                }
                if material.is_some() {
                    gl_use_default_material();
                }
            }
        }
    }

    pub fn dibujar(&mut self, r: &mut Recursos, o: Vec2, luz: Color, ms: f32) {
        if self.0.is_empty() {
            return;
        }
        let Some(hoja) = r.incrustada("conjuros") else { return };
        let ahora = get_time();
        for c in &mut self.0 {
            c.dibujar(r, &hoja, o, luz, (ahora, ms));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// (número, FX, partícula, vueltas) de cada hechizo de `Hechizos.dat`.
    fn hechizos() -> Vec<(i16, String, i16, i16)> {
        let b = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../datos-editados/Dat/Hechizos.dat")).unwrap();
        let mut v: Vec<(i16, String, i16, i16)> = Vec::new();
        for l in b.iter().map(|&c| c as char).collect::<String>().lines().map(str::trim) {
            let bajo = l.to_ascii_lowercase();
            if let Some(n) = bajo.strip_prefix("[hechizo").and_then(|x| x.split(']').next()) {
                v.push((n.parse().unwrap(), String::new(), 0, 0));
            } else if let (Some(u), Some((k, x))) = (v.last_mut(), l.split_once('=')) {
                let n = || x.trim().parse().unwrap_or(0);
                match k.to_ascii_lowercase().as_str() {
                    "nombre" => u.1 = x.to_string(),
                    "fxgrh" => u.2 = n(),
                    "particle" => u.3 = n(),
                    _ => {}
                }
            }
        }
        v
    }

    #[test]
    fn la_tabla_se_entiende() {
        let t = leer_tabla(TABLA).unwrap();
        let h = hechizos();
        assert!(h.len() >= 155 && t.len() > 130, "{} {}", h.len(), t.len());
        for n in t.keys() {
            assert!(h.iter().any(|x| x.0 == *n), "el hechizo {n} no existe");
        }
        assert!(leer_tabla("1=vuela=fuegos").is_err());
        assert!(leer_tabla("1=vuela=cruz").is_err(), "los símbolos no vuelan");
        assert!(leer_tabla("1=fx=7\n1=fx=8").is_err());
        assert!(leer_tabla("1=particula=9#ZZ").is_err());
        assert_eq!(leer_efecto("vuela=fuego*3").unwrap().chispas, Some(0xFF9020));
        assert_eq!(leer_efecto("chispas=0000FF vuela=fuego").unwrap().chispas, Some(0x0000FF));
    }

    /// Los tres que giran son los de la hoja.
    #[test]
    fn los_que_giran() {
        assert_eq!((dibujo("roca"), dibujo("vacio"), dibujo("daga")), (Some(ROCA), Some(VACIO), Some(DAGA)));
    }

    #[test]
    fn no_hay_dos_hechizos_iguales() {
        let t = leer_tabla(TABLA).unwrap();
        let mut vistos: Vec<(Efecto, i16, String)> = Vec::new();
        for (n, nombre, fx, particula) in hechizos() {
            let e = t.get(&n).copied().unwrap_or(Efecto {
                fx: Some((fx, 0xFFFFFF)).filter(|f| f.0 > 0),
                particula: Some((particula, None)).filter(|p| p.0 > 0),
                ..Default::default()
            });
            assert!(e != Efecto::default(), "{n} {nombre}: no se ve nada");
            if let Some(v) = vistos.iter().find(|v| v.0 == e) {
                panic!("{n} {nombre} se ve igual que {} {}", v.1, v.2);
            }
            vistos.push((e, n, nombre));
        }
    }

    #[test]
    fn la_hoja_mide_lo_que_se_espera() {
        let i = ao_recursos::imagen::decodificar(include_bytes!("../assets/conjuros.png")).unwrap();
        assert_eq!((i.ancho, i.alto), (256, 448));
    }
}
