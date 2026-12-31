//! D-638: el efecto de fondo de las skins de armas. Cada una dice el suyo en `aspectos-armas2.txt` (`brillo 1201=2,FF8030,llamas`):
//! llamas que suben, hojas que dan vueltas, un círculo de runas en el piso...
//!
//! Son partículas sin memoria: dónde está cada una sale sólo de la hora, así no hay nada que guardar por personaje. Los
//! dibujos están acá, en letras, y se pasan a una textura la primera vez que hacen falta.

use crate::recursos::Recursos;
use ao_recursos::aspectos::{Brillo, ESTILOS, NIVEL_MAXIMO};
use macroquad::prelude::*;
use std::f32::consts::{PI, TAU};

/// Un dibujo: `1` a `3`, del color del efecto y cada vez más claro; `W`, blanco; `K`, el contorno.
type Dibujo = &'static [&'static str];

const LLAMA: Dibujo = &["...2...", "...2...", "..23...", "..332..", ".2333..", ".33W32.", "23WW33.", "23WWW32", ".3WWW3.", ".23W32.", "..222.."];
const LLAMITA: Dibujo = &["..2..", "..3..", ".33..", ".3W3.", "23W32", ".333."];
const COPO: Dibujo = &["...3...", ".3.3.3.", "..3W3..", "33WWW33", "..3W3..", ".3.3.3.", "...3..."];
const COPITO: Dibujo = &["..3..", ".2.2.", "3.W.3", ".2.2.", "..3.."];
const RAYO: Dibujo =
    &[".....33..", "....33...", "...3W....", "..3W3....", ".3WW3333.", ".333WW3..", "....W3...", "...3W....", "..3W3....", "..3W.....", ".33......", ".3.......", "2........"];
const CHISPAZO: Dibujo = &["...33", "..3W.", ".3W3.", "33W33", ".3W3.", ".W3..", "33...", "2...."];
const HUMO: Dibujo = &["...111...", ".1122211.", ".1222221.", "112333211", "122333221", "112333211", ".1222221.", ".1122211.", "...111..."];
const PLUMA: Dibujo = &["....KK.", "...K3WK", "..K3W3K", "..K3W3K", ".K33WK.", ".K3W3K.", "K33W3K.", "K3W3K..", ".KW3K..", "..K2K..", ".K2K...", ".KK...."];
const HOJA: Dibujo = &[".....KKK", "...KK33K", "..K33W3K", ".K33W33K", ".K3W33K.", ".KW333K.", "K1K3KK..", "1KKK...."];
const HOJITA: Dibujo = &["...KKK", ".KK33K", "K3W3K.", "KW33K.", "1KKK.."];
const GOTA: Dibujo = &["..K..", ".K3K.", ".K3K.", "K333K", "K3W3K", "K333K", ".KKK."];
const ESTRELLA: Dibujo = &["...3...", "...3...", "..3W3..", "33WWW33", "..3W3..", "...3...", "...3..."];
const ESTRELLITA: Dibujo = &["..2..", "..3..", "23W32", "..3..", "..2.."];
const RUNAS: [Dibujo; 4] = [
    &["3...3", "33..3", "3.3.3", "3..33", "3...3", "3...3", "3...3"],
    &["..3..", ".3.3.", "3...3", ".3.3.", "..3..", ".3.3.", "3...3"],
    &["3....", "3.33.", "33..3", "3.33.", "33...", "3.3..", "3..3."],
    &["..3..", "..3..", "3.3.3", ".333.", "..3..", "..3..", "..3.."],
];
const BURBUJA: Dibujo = &["..333..", ".2...2.", "3.W...3", "3.....3", "3.....3", ".2...2.", "..333.."];
const BURBUJITA: Dibujo = &[".33.", "3W.3", "3..3", ".33."];
const GOTITA: Dibujo = &["..3..", "..3..", ".333.", ".3W3.", "33W33", ".333."];
const ALMA: Dibujo = &["..3333..", ".333333.", "33W33W33", "33W33W33", "33333333", ".333W33.", ".333333.", "..33332.", "...3332.", "....222.", ".....22."];
const PETALO: Dibujo = &[".KKK..", "K333K.", "K3W33K", ".K333K", "..KKK."];
const ENGRANAJE: Dibujo =
    &["...K3K...", ".KKK3KKK.", ".K33333K.", "KK33K33KK", "333K.K333", "KK33K33KK", ".K33333K.", ".KKK3KKK.", "...K3K..."];
const BRASA: Dibujo = &[".3.", "3W3", ".3."];
const DESTELLO: Dibujo = &["....2....", "....3....", "...3W3...", "....W....", "23WWWWW32", "....W....", "...3W3...", "....3....", "....2...."];
const CRISTAL: Dibujo = &["..K...", ".K3K..", ".K3WK.", "K33WK.", "K33W3K", "K33W3K", ".K33K.", ".K3K..", "..K..."];
const NOTA: Dibujo = &["...KK..", "...K3K.", "...K33K", "...K3K3", "...K3KK", ".KKK3K.", "K3333K.", "K3W33K.", ".KKKK.."];
const NOTAS: Dibujo = &["..KKKKKKK", "..K33333K", "..K3KKK3K", "..K3K.K3K", ".KK3KKK3K", "K333K333K", "K3W3K3W3K", ".KKK.KKK."];

/// Cómo se mueven.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Mov {
    /// De los pies a la cabeza, o al revés, con ese vaivén.
    Sube(f32),
    Cae(f32),
    /// Alrededor, a lo ancho y a lo alto. El segundo número dice cuánto se reparten en altura.
    Vuelta(f32, f32),
    /// Aparecen y se apagan donde les toca.
    Destella,
    /// Un golpe de luz y nada hasta el siguiente.
    Relampago,
    /// En el piso, alrededor de los pies.
    Circulo,
}

/// Uno de [`ESTILOS`].
struct Efecto {
    dibujos: &'static [Dibujo],
    mov: Mov,
    /// Cuántas, según el nivel.
    cuantas: [u8; NIVEL_MAXIMO as usize],
    /// Los segundos de una vuelta.
    dura: f32,
    /// Suma luz (fuego, chispas) o tapa lo de atrás (hojas, engranajes).
    luz: bool,
    /// Cuánto giran sobre sí mismas, en vueltas por segundo.
    gira: f32,
    /// La fuerza del halo de atrás.
    halo: f32,
}

const fn ef(dibujos: &'static [Dibujo], mov: Mov, cuantas: [u8; 3], dura: f32, luz: bool, gira: f32, halo: f32) -> Efecto {
    Efecto { dibujos, mov, cuantas, dura, luz, gira, halo }
}

/// En el orden de [`ESTILOS`].
const EFECTOS: [Efecto; ESTILOS.len()] = [
    ef(&[LLAMA, LLAMITA], Mov::Sube(1.5), [7, 10, 13], 1.1, true, 0.0, 0.30),
    ef(&[COPO, COPITO], Mov::Cae(4.0), [6, 9, 12], 3.2, true, 0.12, 0.24),
    ef(&[RAYO, CHISPAZO], Mov::Relampago, [3, 5, 7], 1.3, true, 0.0, 0.24),
    ef(&[HUMO], Mov::Sube(4.0), [6, 8, 10], 2.6, true, 0.05, 0.12),
    ef(&[PLUMA], Mov::Cae(6.0), [3, 5, 6], 3.8, false, 0.0, 0.34),
    ef(&[HOJA, HOJITA], Mov::Vuelta(20.0, 15.0), [4, 6, 8], 3.4, false, 0.25, 0.16),
    ef(&[GOTA], Mov::Cae(0.0), [4, 6, 8], 1.5, false, 0.0, 0.22),
    ef(&[ESTRELLA, ESTRELLITA], Mov::Vuelta(21.0, 13.0), [5, 7, 9], 4.6, true, 0.0, 0.22),
    ef(&RUNAS, Mov::Circulo, [6, 8, 10], 7.0, true, 0.0, 0.20),
    ef(&[BURBUJA, BURBUJITA], Mov::Sube(3.0), [6, 8, 11], 2.4, true, 0.0, 0.20),
    ef(&[GOTITA, BURBUJITA], Mov::Vuelta(20.0, 17.0), [6, 9, 12], 2.6, true, 0.0, 0.20),
    ef(&[ALMA], Mov::Vuelta(21.0, 11.0), [2, 3, 4], 5.0, true, 0.0, 0.20),
    ef(&[PETALO], Mov::Cae(7.0), [5, 8, 10], 3.4, false, 0.2, 0.16),
    ef(&[ENGRANAJE], Mov::Vuelta(20.0, 10.0), [2, 3, 4], 6.0, false, 0.3, 0.18),
    ef(&[BRASA], Mov::Sube(5.0), [9, 13, 17], 2.0, true, 0.0, 0.26),
    ef(&[DESTELLO, ESTRELLITA], Mov::Destella, [5, 8, 11], 1.4, true, 0.0, 0.26),
    ef(&[CRISTAL], Mov::Vuelta(20.0, 12.0), [3, 5, 6], 4.2, false, 0.0, 0.22),
    ef(&[NOTA, NOTAS], Mov::Sube(4.0), [3, 5, 6], 2.8, false, 0.0, 0.18),
];

/// Una partícula, desde el medio de la baldosa y a la altura de la cintura.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Particula {
    dibujo: usize,
    en: Vec2,
    escala: f32,
    giro: f32,
    /// De 0 a 1.
    fuerza: f32,
    delante: bool,
}

/// Hasta dónde llega el personaje desde la cintura.
const CABEZA: f32 = -34.0;
const PIES: f32 = 20.0;
const COSTADO: f32 = 19.0;

/// Un número de 0 a 1, siempre el mismo para `n` (mezcla de bits de `splitmix64`).
fn azar(n: u64) -> f32 {
    let mut z = n.wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB) >> 40) as f32 / (1u64 << 24) as f32
}

/// Las de `e` a los `t` segundos.
fn particulas(e: &Efecto, nivel: u8, t: f64) -> impl Iterator<Item = Particula> + '_ {
    let n = e.cuantas[(nivel.clamp(1, NIVEL_MAXIMO) - 1) as usize] as u64;
    (0..n).map(move |i| {
        let lugar = i as f32 / n as f32;
        // Cada una empieza corrida, y a cada vuelta le toca otro lugar.
        let v = t.max(0.0) / e.dura as f64 + lugar as f64 + (azar(i) as f64 - 0.5) / n as f64;
        let (vuelta, p) = (v.max(0.0) as u64, v.rem_euclid(1.0) as f32);
        let (a, b) = (azar(i * 31 + vuelta * 977), azar(i * 17 + vuelta * 1409 + 7));
        let asoma = (p * 6.0).min((1.0 - p) * 3.0).clamp(0.0, 1.0);
        let ang = (lugar + (t / e.dura as f64).fract() as f32) * TAU;
        // La mitad más cerca de los costados: el personaje tapa el medio.
        let costado = |a: f32| (a * 2.0 - 1.0).signum() * COSTADO * (0.25 + 0.75 * (a * 2.0 - 1.0).abs().sqrt());
        let (en, escala, fuerza, delante) = match e.mov {
            Mov::Sube(vaiven) => {
                let x = costado(a) + (p * TAU + b * TAU).sin() * vaiven;
                (vec2(x, PIES + (CABEZA - PIES) * p * (0.7 + 0.3 * b)), 1.0 - 0.45 * p, asoma, i % 3 == 0)
            }
            Mov::Cae(vaiven) => {
                let x = costado(a) + (p * TAU + b * TAU).sin() * vaiven;
                (vec2(x, CABEZA + (PIES - CABEZA) * p), 1.0, asoma, i % 3 == 0)
            }
            Mov::Vuelta(ancho, alto) => {
                let y = -5.0 + ang.sin() * 5.0 + (azar(i + 90) * 2.0 - 1.0) * alto + (t as f32 * 1.7 + i as f32).sin() * 1.5;
                // Atrás se ve un poco más chica.
                (vec2(ang.cos() * ancho, y), 0.88 + 0.12 * ang.sin(), 0.8 + 0.2 * ang.sin(), ang.sin() >= 0.0)
            }
            Mov::Destella => {
                let k = (p * PI).sin();
                (vec2(costado(a), CABEZA + (PIES - CABEZA) * b), 0.4 + 0.6 * k, k, i % 3 == 0)
            }
            Mov::Relampago => {
                // Prende, parpadea y se apaga en el primer quinto.
                let k = if p < 0.05 || (0.09..0.2).contains(&p) { 1.0 - p * 3.0 } else { 0.0 };
                (vec2(costado(a), CABEZA * 0.8 + (PIES - CABEZA * 0.8) * b), 1.0, k, i % 4 == 0)
            }
            Mov::Circulo => (vec2(ang.cos() * 21.0, 22.0 + ang.sin() * 8.0), 0.9 + 0.1 * ang.sin(), 0.75 + 0.25 * (t as f32 * 2.0 + i as f32).sin(), ang.sin() >= 0.0),
        };
        let giro = if e.gira == 0.0 { 0.0 } else { ((t * e.gira as f64 + azar(i + 40) as f64).fract() as f32) * TAU };
        Particula { dibujo: (i as usize + vuelta as usize * matches!(e.mov, Mov::Sube(_) | Mov::Cae(_) | Mov::Destella | Mov::Relampago) as usize) % e.dibujos.len(), en, escala, giro, fuerza, delante }
    })
}

/// El lado de cada casilla de la textura.
const LADO: usize = 16;

/// Todos los dibujos en una textura: una fila por efecto y, en cada uno, lo que se tiñe y lo blanco.
pub struct Hoja(Texture2D);

fn pixeles() -> (u16, u16, Vec<u8>) {
    let columnas = 2 * EFECTOS.iter().map(|e| e.dibujos.len()).max().unwrap_or(1);
    let (w, h) = (columnas * LADO, EFECTOS.len() * LADO);
    let mut v = vec![0u8; w * h * 4];
    for (fila, e) in EFECTOS.iter().enumerate() {
        for (k, d) in e.dibujos.iter().enumerate() {
            let y0 = fila * LADO + (LADO - d.len()) / 2;
            for (y, l) in d.iter().enumerate() {
                let x0 = k * 2 * LADO + (LADO - d[0].len()) / 2;
                for (x, c) in l.bytes().enumerate() {
                    let mut poner = |x: usize, g: u8, a: u8| v[((y0 + y) * w + x) * 4..][..4].copy_from_slice(&[g, g, g, a]);
                    match c {
                        b'1' => poner(x0 + x, 90, 255),
                        b'2' => poner(x0 + x, 160, 255),
                        b'3' => poner(x0 + x, 255, 255),
                        b'K' => poner(x0 + x, 25, 255),
                        b'W' => {
                            poner(x0 + x, 255, 255);
                            poner(x0 + x + LADO, 255, 255);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    (w as u16, h as u16, v)
}

impl Hoja {
    pub fn nueva() -> Self {
        let (w, h, v) = pixeles();
        let t = Texture2D::from_rgba8(w, h, &v);
        t.set_filter(FilterMode::Nearest);
        Self(t)
    }
}

/// Si esa skin trae su propio efecto de fondo: entonces va en lugar del que tiene el arma de verdad.
pub fn tiene(b: &Brillo) -> bool {
    b.estilo > 0
}

/// Las partículas de `b` que van por detrás del personaje (con el halo) o por `delante`. (`x`, `y`) es la esquina de su baldosa
/// en la pantalla y `s`, lo que mide un píxel del juego.
pub fn dibujar(r: &mut Recursos, b: &Brillo, (x, y): (f32, f32), s: f32, t: f64, delante: bool) {
    let Some(e) = (b.estilo as usize).checked_sub(1).and_then(|i| EFECTOS.get(i)) else { return };
    let (cx, cy) = (x + 16.0 * s, y + 8.0 * s);
    let tono = |k: f32| Color::new(b.rgb[0] as f32 / 255.0 * k, b.rgb[1] as f32 / 255.0 * k, b.rgb[2] as f32 / 255.0 * k, 1.0);
    if !delante {
        let late = 1.0 + 0.15 * (t * 2.0).sin() as f32;
        let k = e.halo * (0.8 + 0.2 * b.nivel as f32) * late;
        r.dibujar_aditivos(std::iter::once((crate::brillos::HALO, cx, cy - 6.0 * s, s, 0.0, tono(k))));
    }
    let hoja = r.hoja_efectos();
    let aditivo = r.aditivo.clone().filter(|_| e.luz);
    if let Some(m) = &aditivo {
        gl_use_material(m);
    }
    let fila = (b.estilo as usize - 1) * LADO;
    for p in particulas(e, b.nivel, t).filter(|p| p.delante == delante && p.fuerza > 0.0) {
        let l = LADO as f32;
        // A píxeles enteros, como todo lo demás.
        let (px, py) = (cx + p.en.x.round() * s - l * p.escala * s / 2.0, cy + p.en.y.round() * s - l * p.escala * s / 2.0);
        let capa = |columna: usize, color: Color| {
            let c = DrawTextureParams {
                source: Some(Rect::new((columna * LADO) as f32, fila as f32, l, l)),
                dest_size: Some(vec2(l, l) * p.escala * s),
                rotation: p.giro,
                ..Default::default()
            };
            draw_texture_ex(&hoja.0, px, py, color, c);
        };
        // Al sumar luz la transparencia no cuenta: se apaga bajando el color.
        let k = p.fuerza * if delante { 0.85 } else { 1.0 };
        let (color, blanco) = if e.luz { (tono(k), Color::new(k, k, k, 1.0)) } else { (Color { a: k, ..tono(1.0) }, Color::new(1.0, 1.0, 1.0, k)) };
        capa(p.dibujo * 2, color);
        capa(p.dibujo * 2 + 1, blanco);
    }
    if aditivo.is_some() {
        gl_use_default_material();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn los_dibujos_entran_en_su_casilla() {
        for (e, nombre) in EFECTOS.iter().zip(ESTILOS) {
            for d in e.dibujos {
                assert!(d.len() <= LADO && d.iter().all(|l| l.len() <= LADO && l.bytes().all(|c| b".123WK".contains(&c))), "{nombre}");
                assert!(d.iter().any(|l| l.contains('3')), "{nombre}");
            }
        }
        let (w, h, v) = pixeles();
        assert_eq!((w as usize * h as usize * 4, h as usize), (v.len(), ESTILOS.len() * LADO));
    }

    #[test]
    fn cada_efecto_se_mueve_alrededor_del_personaje() {
        for (e, nombre) in EFECTOS.iter().zip(ESTILOS) {
            assert!(e.cuantas[0] < e.cuantas[1] && e.cuantas[1] < e.cuantas[2], "{nombre}: a más nivel, más");
            let (mut atras, mut adelante, mut lugares) = (0, 0, std::collections::HashSet::new());
            for i in 0..400 {
                let v: Vec<_> = particulas(e, 3, i as f64 * 0.037).collect();
                assert_eq!(v.len(), e.cuantas[2] as usize);
                for p in v {
                    assert!(p.en.x.abs() <= 30.0 && (-46.0..=34.0).contains(&p.en.y), "{nombre}: {p:?}");
                    assert!((0.0..=1.0).contains(&p.fuerza) && (0.3..=1.0).contains(&p.escala) && p.dibujo < e.dibujos.len(), "{nombre}: {p:?}");
                    if p.fuerza > 0.1 {
                        *(if p.delante { &mut adelante } else { &mut atras }) += 1;
                        lugares.insert((p.en.x as i32, p.en.y as i32));
                    }
                }
            }
            assert!(atras > 0 && adelante > 0 && lugares.len() > 40, "{nombre}: {atras} {adelante} {}", lugares.len());
        }
    }
}
