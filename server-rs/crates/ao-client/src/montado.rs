//! C-304 (P-318): arriba de las monturas nuestras va el propio personaje, con su ropa o su skin, su cabeza, su casco y su
//! escudo. Esos dibujos son del animal solo, con la silla vacía; a qué altura queda la silla mirando a cada lado está en
//! `silla` de `monturas.txt`. Las monturas de siempre traen su jinete dibujado y siguen como estaban.
//!
//! La ropa no tiene un dibujo sentado: se arma con el de parado. De frente va detrás del cuello del animal, que le tapa las
//! piernas; de espaldas se corta en la cadera; y de costado cada fila de la pierna se corre hacia adelante, así dobla la rodilla.

use crate::mundo::{Parte, Partes, Vista};
use crate::recursos::Recursos;
use ao_protocol::tienda::tinte as ropa_tenida;
use ao_recursos::tinte;

/// La ropa del que todavía no se sabe qué lleva: la de un campesino.
const ROPA: i16 = 1;
/// Dónde está la cadera, contando filas desde abajo del dibujo de una ropa de las razas altas y de las bajas.
const CADERA: i16 = 17;
const CADERA_BAJOS: i16 = 11;
/// Las filas que siguen a la cadera de frente (las tapa el animal) y de espaldas (hasta apoyarse en la silla).
const DE_FRENTE: i16 = 6;
const DE_ESPALDAS: i16 = 3;

const NORTE: usize = 0;
const SUR: usize = 2;
const OESTE: usize = 3;

/// El que va montado: su ropa y cuánto sube respecto de estar parado en el piso.
struct Jinete {
    caminar: [i32; 4],
    color: u8,
    cabeza: (f32, f32),
    cadera: i16,
    sube: f32,
}

fn jinete(r: &Recursos, v: &Vista, d: usize) -> Option<Jinete> {
    let silla = r.sillas.get(&v.cuerpo)?[d];
    let (ropa, color) = ropa_tenida::partir(v.jinete);
    let ropa = r.cuerpos.get(ropa.max(0) as usize).filter(|c| c.caminar[d] != 0).or_else(|| r.cuerpos.get(ROPA as usize))?;
    let cadera = if ropa.cabeza_y > -34 { CADERA_BAJOS } else { CADERA };
    let sube = (silla - cadera) as f32;
    Some(Jinete { caminar: ropa.caminar, color, cabeza: (ropa.cabeza_x as f32, ropa.cabeza_y as f32 - sube), cadera, sube })
}

/// Dónde va la cabeza del que va en una de estas monturas (`None`: no es una).
pub fn cabeza(r: &Recursos, v: &Vista, d: usize) -> Option<(f32, f32)> {
    jinete(r, v, d).map(|j| j.cabeza)
}

/// Cuánto se corre hacia adelante la fila `q` debajo de la cadera: el muslo va en diagonal y la pierna cuelga.
fn doblada(q: i16, cadera: i16) -> i16 {
    let muslo = cadera * 2 / 5 + 1;
    if q < muslo { q + 1 } else { muslo - (q - muslo) / 4 }
}

/// La ropa sentada mirando a `d`. De frente, si se va a ver a través del animal, sólo lo que asoma por encima de `tapa`.
fn sentar(p: &mut Partes, r: &Recursos, j: &Jinete, d: usize, tapa: Option<i16>) {
    let grh = tinte::con(j.caminar[d], j.color);
    let Some(alto) = r.graficos.cuadro(grh, 0).map(|c| c.alto as i16) else { return };
    let cadera = (alto - j.cadera).max(0);
    let parte = |desde: i16, n: i16, dx: f32| Parte { grh, dx, dy: -j.sube, filas: Some((desde as u16, n as u16)), ..Default::default() };
    match d {
        SUR => {
            let asoma = tapa.map_or(alto, |t| (alto + j.sube as i16 - t).max(0));
            if asoma > 0 {
                p.poner(parte(0, (cadera + DE_FRENTE).min(alto).min(asoma), 0.0));
            }
        }
        NORTE => p.poner(parte(0, (cadera + DE_ESPALDAS).min(alto), 0.0)),
        _ => {
            let s = if d == OESTE { -1.0 } else { 1.0 };
            p.poner(parte(0, cadera, 0.0));
            let mut q = 0;
            while cadera + q < alto {
                let corre = doblada(q, j.cadera);
                let n = (q..alto - cadera).take_while(|&k| doblada(k, j.cadera) == corre).count() as i16;
                p.poner(parte(cadera + q, n, s * corre as f32));
                q += n;
            }
        }
    }
}

/// Todo el personaje, en el orden en que se dibuja. `None` si `v` no va en una de estas monturas.
pub fn partes(r: &Recursos, v: &Vista, d: usize, cuadro: usize) -> Option<Partes> {
    let j = jinete(r, v, d)?;
    let animal = tinte::con(r.cuerpos.get(v.cuerpo as usize)?.caminar[d], v.tintes[0]);
    let animal = Parte { grh: animal, cuadro: cuadro % r.cuadros(animal).max(1), ..Default::default() };
    let escudo = tinte::con(r.escudos.get(v.escudo.max(0) as usize).map_or(0, |g| g[d]), v.tintes[2]);
    let escudo = Parte { grh: escudo, dy: -j.sube, ..Default::default() };
    let mut p = Partes::default();
    if d != SUR {
        p.poner(animal);
    }
    if d == 1 {
        p.poner(escudo);
    }
    let tapa = r.graficos.cuadro(animal.grh, animal.cuadro).map(|c| c.alto as i16).filter(|_| v.translucido && d == SUR);
    sentar(&mut p, r, &j, d, tapa);
    p.poner(crate::mundo::parte_cabeza(r, v, d, j.cabeza));
    if d != 1 && tapa.is_none() {
        p.poner(Parte { dy: escudo.dy + 3.0, ..escudo });
    }
    p.poner(crate::mundo::parte_casco(r, v, d, j.cabeza));
    if d == SUR {
        p.poner(animal);
    }
    Some(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La rodilla se dobla hacia adelante y ninguna fila de la pierna queda sin dibujar ni se separa de la de arriba.
    #[test]
    fn la_pierna_no_se_corta() {
        for cadera in [CADERA, CADERA_BAJOS] {
            let v: Vec<i16> = (0..cadera + 4).map(|q| doblada(q, cadera)).collect();
            assert!(v.windows(2).all(|w| (w[0] - w[1]).abs() <= 1), "{v:?}");
            // Cada tramo que se corre distinto es una parte más: entran con el animal, el escudo, el torso, la cabeza y el casco.
            assert!(v.windows(2).filter(|w| w[0] != w[1]).count() < 14, "{v:?}");
            assert!(v[0] == 1 && v.iter().max() == Some(&(cadera * 2 / 5 + 1)) && v[v.len() - 1] < *v.iter().max().unwrap(), "{v:?}");
        }
    }
}
