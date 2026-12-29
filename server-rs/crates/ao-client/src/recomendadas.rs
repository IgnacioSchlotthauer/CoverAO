//! Habilidades y atributos recomendados según la clase y la raza (P-129), para crear el personaje y
//! para repartir los puntos en Estadísticas.
//!
//! Salen de lo que cada skill hace en el servidor: el acierto y la evasión de `combate.rs`, los
//! modificadores por clase de `Balance.dat` (el Gladiador y el Bardo pegan con las manos) y los de
//! raza. "Música" no se recomienda porque ninguna fórmula la usa.

// `eSkill` y `eAtributos` del servidor (`ao-data/src/consts.rs`), desde 1.
const TACTICAS: u8 = 1;
const ARMAS: u8 = 2;
const ARTES: u8 = 3;
const APUNALAR: u8 = 4;
const PROYECTILES: u8 = 6;
const DEFENSA_ESCUDOS: u8 = 7;
const MAGIA: u8 = 8;
const RESISTENCIA: u8 = 9;
const MEDITAR: u8 = 10;
const OCULTARSE: u8 = 11;
const DOMAR: u8 = 12;
const ROBAR: u8 = 14;
const COMERCIAR: u8 = 15;
const SUPERVIVENCIA: u8 = 16;
const PESCA: u8 = 18;
const MINERIA: u8 = 19;
const TALAR: u8 = 20;
const HERRERIA: u8 = 22;
const CARPINTERIA: u8 = 23;
const SASTRERIA: u8 = 25;
const NAVEGACION: u8 = 26;

/// Skills de la clase `clase` (posición en [`crate::app::CLASES`]), la más importante primero.
fn de_clase(clase: usize) -> &'static [u8] {
    match clase {
        0 => &[MAGIA, ARMAS, TACTICAS, MEDITAR, DEFENSA_ESCUDOS],
        1 => &[MAGIA, MEDITAR, RESISTENCIA, TACTICAS],
        2 | 16 => &[ARMAS, TACTICAS, DEFENSA_ESCUDOS, RESISTENCIA],
        3 => &[ARMAS, APUNALAR, TACTICAS, MAGIA, OCULTARSE],
        4 => &[ROBAR, OCULTARSE, ARMAS, TACTICAS],
        5 => &[MAGIA, ARTES, TACTICAS, MEDITAR],
        6 => &[MAGIA, MEDITAR, DOMAR, TACTICAS],
        7 => &[ARTES, TACTICAS, DEFENSA_ESCUDOS, RESISTENCIA],
        8 => &[ARMAS, TACTICAS, DEFENSA_ESCUDOS, MAGIA, MEDITAR],
        9 => &[PROYECTILES, TACTICAS, OCULTARSE, RESISTENCIA],
        10 => &[PESCA, NAVEGACION, COMERCIAR, SUPERVIVENCIA],
        11 => &[HERRERIA, MINERIA, COMERCIAR],
        12 => &[TALAR, COMERCIAR, SUPERVIVENCIA],
        13 => &[MINERIA, COMERCIAR, SUPERVIVENCIA],
        14 => &[CARPINTERIA, TALAR, COMERCIAR],
        15 => &[SASTRERIA, COMERCIAR, SUPERVIVENCIA],
        17 => &[MAGIA, MEDITAR, RESISTENCIA, TACTICAS],
        _ => &[],
    }
}

/// Para qué sirve cada skill recomendada.
fn para_que(s: u8) -> &'static str {
    match s {
        TACTICAS => "Esquivás más golpes",
        ARMAS => "Acertás más golpes con el arma",
        ARTES => "Acertás más golpes con las manos y los nudillos",
        APUNALAR => "Más chances de apuñalar con la daga",
        PROYECTILES => "Acertás más flechazos",
        DEFENSA_ESCUDOS => "Parás más golpes con el escudo",
        MAGIA => "Hace falta para aprender y tirar mejores hechizos",
        RESISTENCIA => "Los hechizos te hacen menos daño",
        MEDITAR => "Recuperás el maná más rápido",
        OCULTARSE => "Te escondés más fácil",
        DOMAR => "Domás criaturas más fuertes",
        ROBAR => "Robás más seguido",
        COMERCIAR => "Comprás más barato",
        SUPERVIVENCIA => "Prendés fogatas más fácil",
        NAVEGACION => "Hace falta para usar mejores barcas",
        PESCA | MINERIA | TALAR => "Sacás más por cada intento",
        HERRERIA | CARPINTERIA | SASTRERIA => "Fabricás mejores objetos",
        _ => "",
    }
}

/// Raza que manda sobre la elección: `(skill, por qué)`. `raza` es la posición en
/// [`crate::app::RAZAS`].
fn de_raza(clase: usize, raza: usize) -> Option<(u8, &'static str)> {
    let magica = matches!(clase, 0 | 1 | 5 | 6 | 17);
    let golpe = match clase {
        2 | 3 | 4 | 8 | 16 => ARMAS,
        7 => ARTES,
        9 => PROYECTILES,
        _ if magica => MAGIA,
        // Los trabajadores no se eligen por la pelea.
        _ => return None,
    };
    Some(match raza {
        0 => (RESISTENCIA, "Los humanos aguantan bien los golpes; lo que más les duele es la magia"),
        1 => (TACTICAS, "La agilidad de los elfos la hace rendir más"),
        2 if magica => (MAGIA, "La inteligencia de los drows da maná para tirar hechizos antes"),
        2 => (RESISTENCIA, "Los drows pegan y aguantan; les conviene cubrirse de la magia"),
        3 => (TACTICAS, "Los gnomos tienen poca vida: les conviene esquivar"),
        _ if magica => (MEDITAR, "Con poca inteligencia hay poco maná: conviene recuperarlo rápido"),
        _ => (golpe, "Con poca agilidad se falla más: esta lo compensa"),
    })
}

/// Una skill recomendada.
#[derive(Debug, Clone, PartialEq)]
pub struct Recomendada {
    /// Posición en [`crate::app::SKILLS`].
    pub skill: usize,
    pub por: String,
}

/// Las skills que conviene subir con esa clase y raza, la más importante primero.
pub fn skills(clase: usize, raza: usize) -> Vec<Recomendada> {
    let mut v: Vec<Recomendada> = de_clase(clase)
        .iter()
        .map(|&s| Recomendada { skill: s as usize - 1, por: format!("{}.", para_que(s)) })
        .collect();
    if let Some((s, por)) = de_raza(clase, raza) {
        let skill = s as usize - 1;
        match v.iter_mut().find(|r| r.skill == skill) {
            Some(r) => r.por.push_str(&format!(" {por}.")),
            None => v.push(Recomendada { skill, por: format!("{}. {por}.", para_que(s)) }),
        }
    }
    v
}

/// Los tres atributos que más rinden (posición en [`crate::app::ATRIBUTOS`]), primero el principal. `raza`: lo que suma.
pub fn atributos(clase: usize, raza: &[i32; 5]) -> [usize; 3] {
    ao_protocol::atributos::recomendados_para(clase as u8 + 1, raza)
}

/// Para qué le sirve el atributo `i` a la clase (la ayuda al repartir).
pub fn para_que_atributo(i: usize, clase: usize, raza: &[i32; 5]) -> &'static str {
    use ao_protocol::atributos as a;
    match i {
        a::FUERZA if a::MAXIMO as i32 + raza[a::FUERZA] <= 15 => "Con tu raza no llega a 16, así que sin pociones no suma daño.",
        a::FUERZA => "Más daño por golpe, a partir de 16 con tu raza sumada.",
        a::AGILIDAD => "Acertás y esquivás más, y tenés más energía.",
        // Las que ganan maná al subir de nivel.
        a::INTELIGENCIA if matches!(clase, 0 | 1 | 3 | 5 | 6 | 8 | 17) => "Más maná para los hechizos.",
        a::INTELIGENCIA => "Da maná, y tu clase no usa.",
        a::CARISMA => "Para domar criaturas. No cambia la pelea.",
        _ => "Más vida, a partir de 17 con tu raza sumada.",
    }
}

/// Reparte `puntos` entre las recomendadas: más a las primeras.
pub fn repartir_skills(clase: usize, raza: usize, puntos: u8, d: &mut [u8]) {
    let r = skills(clase, raza);
    d.fill(0);
    // La primera, las dos primeras, las tres primeras... (con 10 puntos: 4, 3, 2 y 1).
    let pesos: Vec<usize> = (1..=r.len()).flat_map(|k| 0..k).collect();
    for k in 0..puntos as usize {
        if let Some(i) = pesos.get(k % pesos.len().max(1)) {
            d[r[*i].skill] += 1;
        }
    }
}

/// Reparte los 40 puntos: los tres recomendados a 18 y lo que queda al cuarto.
pub fn repartir_atributos(clase: usize, raza: &[i32; 5]) -> [u8; 5] {
    ao_protocol::atributos::repartir_para(clase as u8 + 1, raza)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{CLASES, NUM_SKILLS, RAZAS, SKILLS};

    #[test]
    fn toda_clase_y_raza_tiene_recomendadas() {
        for (c, clase) in CLASES.iter().enumerate() {
            for (z, raza) in RAZAS.iter().enumerate() {
                let r = skills(c, z);
                assert!((3..=6).contains(&r.len()), "{clase} {raza}: {r:?}");
                for (i, x) in r.iter().enumerate() {
                    assert!(x.skill < NUM_SKILLS && x.por.len() > 10 && !x.por.starts_with('.'), "{x:?}");
                    assert!(r[..i].iter().all(|y| y.skill != x.skill), "repetida {x:?}");
                }
                let mut d = [0u8; NUM_SKILLS];
                repartir_skills(c, z, 10, &mut d);
                assert_eq!(d.iter().map(|&x| x as u32).sum::<u32>(), 10);
                assert!(d[r[0].skill] >= 4, "{clase}: {d:?}");
            }
            for raza in &crate::pantallas::MOD_RAZA {
                let a = repartir_atributos(c, raza);
                assert_eq!(a.iter().map(|&x| x as u32).sum::<u32>(), 30 + 40);
                assert!(a.iter().all(|x| (6..=18).contains(x)));
            }
        }
    }

    #[test]
    fn cambian_con_la_raza() {
        let nombres = |c, z| skills(c, z).iter().map(|r| SKILLS[r.skill]).collect::<Vec<_>>();
        assert_eq!(nombres(1, 1), ["Magia", "Meditar", "Resistencia mágica", "Tácticas de combate"]);
        assert_eq!(nombres(7, 5)[0], "Artes marciales");
        assert_eq!(nombres(0, 0).last(), Some(&"Resistencia mágica"));
        assert!(skills(2, 5)[0].por.contains("agilidad"));
        assert_eq!(skills(10, 5).len(), 4);
    }
}
