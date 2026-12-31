//! Quién juega contra quién (PLAN-BATTLEMAP 6.3, D-510): el Elo de las arenas, los rivales
//! parecidos y los equipos parejos. Son cuentas puras: no miran el mundo.

use ao_data::battle::{TablaArenas, TablaEquipos};
use ao_data::consts::class;

/// Un jugador anotado.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidato {
    pub elo: i32,
    /// Poder de equipo (0 a 4).
    pub pe: f64,
    pub clase: i32,
}

/// Los que se anotaron juntos: van siempre del mismo lado.
#[derive(Debug, Clone, PartialEq)]
pub struct Grupo {
    pub jugadores: Vec<Candidato>,
    /// Segundos que llevan esperando.
    pub espera: i32,
}

/// Dos lados que pueden jugar. Los números son posiciones en la lista de grupos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cruce {
    pub lados: [Vec<usize>; 2],
    /// Se cruzaron por falta de rivales parecidos: mueve la mitad de Elo.
    pub media: bool,
    /// `false`: ya jugaron entre ellos lo que se puede en el día, no mueve Elo ni paga.
    pub cuenta: bool,
}

/// Los primeros de la cola que se miran para cada cruce.
const CERCANOS: usize = 16;

/// Lo que se espera que saque `propio` contra `rival` (0 a 1).
pub fn esperado(propio: f64, rival: f64) -> f64 {
    1.0 / (1.0 + 10f64.powf((rival - propio) / 400.0))
}

/// Cuánto cambia el Elo. `k`: lo que puede mover la partida; `resultado`: 1 ganó, 0,5 empató, 0
/// perdió. El que gana sube al menos 1 y el que pierde baja al menos 1.
pub fn cambio_elo(k: f64, propio: f64, rival: f64, resultado: f64) -> i32 {
    let n = (k * (resultado - esperado(propio, rival))).round() as i32;
    match resultado {
        r if r >= 1.0 => n.max(1),
        r if r <= 0.0 => n.min(-1),
        _ => n,
    }
}

/// El K de un lado: el promedio de los suyos, para que la pareja suba o baje lo mismo.
/// `jugadas`: partidas de la temporada de cada uno.
pub fn k_del_lado(t: &TablaArenas, jugadas: &[i64], media: bool) -> f64 {
    let k = |n: &i64| if *n < t.partidas_nuevo as i64 { t.k_nuevo } else { t.k } as f64;
    let promedio = jugadas.iter().map(k).sum::<f64>() / jugadas.len().max(1) as f64;
    if media {
        promedio / 2.0
    } else {
        promedio
    }
}

/// Diferencia de Elo que se acepta después de esperar `espera` segundos.
pub fn rango(t: &TablaArenas, espera: i32) -> i32 {
    (t.rango + espera.max(0) / t.rango_cada_seg * t.rango_paso).min(t.rango_max)
}

/// El mejor cruce de `por_lado` contra `por_lado` para el que más espera; si no tiene con quién,
/// para el siguiente. `g`: del que más espera al que menos. `veces(a, b)`: partidas de hoy entre
/// esos dos grupos, `None` si no pueden enfrentarse (misma cuenta o conexión).
pub fn cruzar(t: &TablaArenas, por_lado: usize, g: &[Grupo], veces: &dyn Fn(usize, usize) -> Option<i32>) -> Option<Cruce> {
    let n = g.len().min(CERCANOS);
    let entran = |i: usize| g[i].jugadores.len();
    // Los lados posibles con `i` adentro y sin nadie de `sin`.
    let lados = |i: usize, sin: &[usize]| -> Vec<Vec<usize>> {
        if entran(i) == por_lado {
            return vec![vec![i]];
        }
        let otro = |k: &usize| *k != i && !sin.contains(k) && entran(i) + entran(*k) == por_lado;
        (0..n).filter(otro).map(|k| vec![i, k]).collect()
    };
    let promedio = |lado: &[usize], f: fn(&Candidato) -> f64| {
        lado.iter().flat_map(|i| &g[*i].jugadores).map(f).sum::<f64>() / por_lado as f64
    };
    for i in 0..n {
        let mut mejor: Option<((bool, bool, i64), Cruce)> = None;
        for a in lados(i, &[]) {
            for j in (0..n).filter(|j| !a.contains(j)) {
                for b in lados(j, &a) {
                    let pares = || a.iter().flat_map(|x| b.iter().map(move |y| (*x, *y)));
                    let Some(v) = pares().map(|(x, y)| veces(x, y)).collect::<Option<Vec<i32>>>() else { continue };
                    let espera = a.iter().chain(&b).map(|x| g[*x].espera).max().unwrap_or(0);
                    let elo = (promedio(&a, |c| c.elo as f64) - promedio(&b, |c| c.elo as f64)).abs();
                    let pe = (promedio(&a, |c| c.pe) - promedio(&b, |c| c.pe)).abs();
                    if (pe * 100.0).round() as i32 > t.poder_cerca && espera < t.poder_seg {
                        continue;
                    }
                    let media = elo > rango(t, espera) as f64;
                    if media && espera < t.cualquiera_seg {
                        continue;
                    }
                    let cuenta = v.iter().any(|n| *n < t.mismo_rival_dia);
                    // Primero los que mueven Elo, después los parecidos; un punto de poder de
                    // equipo pesa como 100 de Elo.
                    let orden = (!cuenta, media, ((elo + pe * 100.0) * 100.0) as i64);
                    if mejor.as_ref().map_or(true, |m| orden < m.0) {
                        mejor = Some((orden, Cruce { lados: [a.clone(), b], media, cuenta }));
                    }
                }
            }
        }
        if let Some((_, c)) = mejor {
            return Some(c);
        }
    }
    None
}

/// Lo que hace una clase en un equipo: curar, magia, de lejos o de cerca.
fn papel(clase: i32) -> usize {
    const CURAN: [i32; 3] = [class::CLERIGO as i32, class::DRUIDA as i32, class::BARDO as i32];
    const MAGIA: [i32; 2] = [class::MAGO as i32, class::NIGROMANTE as i32];
    match clase {
        c if CURAN.contains(&c) => 0,
        c if MAGIA.contains(&c) => 1,
        c if c == class::CAZADOR as i32 => 2,
        _ => 3,
    }
}

/// Dos equipos de igual cantidad y lo más parejos que se pueda en poder de equipo y en clases,
/// con todos los que entren. `None`: no alcanzan, o los grupos no se pueden repartir.
pub fn armar_equipos(t: &TablaEquipos, g: &[Grupo]) -> Option<[Vec<usize>; 2]> {
    let mut tope = t.maximo;
    while tope >= t.minimo {
        // Por orden de llegada, saltando a los grupos que no caben.
        let (mut entran, mut n) = (Vec::new(), 0);
        for (i, x) in g.iter().enumerate() {
            let k = x.jugadores.len() as i32;
            if n + k <= tope {
                entran.push(i);
                n += k;
            }
        }
        if n == tope {
            if let Some(e) = repartir(g, &entran, tope as usize / 2) {
                return Some(e);
            }
        }
        tope -= 2;
    }
    None
}

/// Prueba todas las formas de partir `entran` en dos de `por_lado` (como mucho 2^19).
fn repartir(g: &[Grupo], entran: &[usize], por_lado: usize) -> Option<[Vec<usize>; 2]> {
    // Por grupo: cuántos son, poder y papeles.
    let datos: Vec<(usize, f64, [i32; 4])> = entran
        .iter()
        .map(|i| {
            let j = &g[*i].jugadores;
            let mut p = [0; 4];
            j.iter().for_each(|c| p[papel(c.clase)] += 1);
            (j.len(), j.iter().map(|c| c.pe).sum(), p)
        })
        .collect();
    let mut mejor: Option<(f64, u32)> = None;
    // El primero va siempre en el equipo azul: la mitad de las formas son la otra al revés.
    for m in (1u32..1 << entran.len()).step_by(2) {
        // Casi todas se descartan acá, que es barato: con 20 jugadores son medio millón.
        let azul = |k: usize| m >> k & 1 == 1;
        if datos.iter().enumerate().filter(|(k, _)| azul(*k)).map(|(_, d)| d.0).sum::<usize>() != por_lado {
            continue;
        }
        let (mut pe, mut papeles) = (0.0, [0i32; 4]);
        for (k, d) in datos.iter().enumerate() {
            let s = if azul(k) { 1 } else { -1 };
            pe += s as f64 * d.1;
            (0..4).for_each(|q| papeles[q] += s * d.2[q]);
        }
        // Que uno tenga un curador de más pesa como un punto de poder de equipo.
        let costo = pe.abs() + papeles[0].abs() as f64 + papeles[1..].iter().map(|x| x.abs() as f64 * 0.5).sum::<f64>();
        if mejor.map_or(true, |x| costo < x.0) {
            mejor = Some((costo, m));
        }
    }
    let (_, m) = mejor?;
    let lado = |azul: bool| (0..entran.len()).filter(|k| (m >> k & 1 == 1) == azul).map(|k| entran[k]).collect();
    Some([lado(true), lado(false)])
}

#[cfg(test)]
mod tests {
    use super::*;
    use ao_data::battle::BattleDat;
    use ao_data::paths::DataPaths;

    fn datos() -> BattleDat {
        let raiz = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../datos-editados");
        BattleDat::load(&DataPaths::new(&raiz, &raiz)).unwrap()
    }

    fn uno(elo: i32, pe: f64, espera: i32) -> Grupo {
        Grupo { jugadores: vec![Candidato { elo, pe, clase: class::GUERRERO as i32 }], espera }
    }

    fn varios(elo: i32, n: usize, espera: i32) -> Grupo {
        Grupo { jugadores: vec![Candidato { elo, pe: 1.0, clase: class::GUERRERO as i32 }; n], espera }
    }

    fn sin_historia(_: usize, _: usize) -> Option<i32> {
        Some(0)
    }

    #[test]
    fn el_elo_sube_y_baja_lo_esperado() {
        let t = datos().salas;
        assert_eq!(esperado(1500.0, 1500.0), 0.5);
        assert!((esperado(1900.0, 1500.0) - 10.0 / 11.0).abs() < 1e-9);
        // Entre iguales, la mitad del K.
        assert_eq!((cambio_elo(24.0, 1500.0, 1500.0, 1.0), cambio_elo(24.0, 1500.0, 1500.0, 0.0)), (12, -12));
        assert_eq!(cambio_elo(24.0, 1500.0, 1500.0, 0.5), 0);
        // Ganarle a uno mucho mejor paga casi todo; a uno mucho peor, casi nada pero algo.
        assert_eq!((cambio_elo(24.0, 1500.0, 1900.0, 1.0), cambio_elo(24.0, 1900.0, 1500.0, 0.0)), (22, -22));
        assert_eq!((cambio_elo(24.0, 2500.0, 1500.0, 1.0), cambio_elo(24.0, 1500.0, 2500.0, 0.0)), (1, -1));
        assert_eq!(cambio_elo(24.0, 1500.0, 1900.0, 0.5), 10, "empatar con uno mejor también suma");
        // Las primeras 10 partidas mueven más; la pareja usa el promedio, y a la mitad si no era parecida.
        assert_eq!((k_del_lado(&t, &[0], false), k_del_lado(&t, &[9], false), k_del_lado(&t, &[10], false)), (40.0, 40.0, 24.0));
        assert_eq!((k_del_lado(&t, &[0, 50], false), k_del_lado(&t, &[50, 50], true)), (32.0, 12.0));
    }

    #[test]
    fn el_rango_se_abre_con_la_espera() {
        let t = datos().salas;
        let v: Vec<i32> = [0, 19, 20, 60, 119, 120, 600].iter().map(|s| rango(&t, *s)).collect();
        assert_eq!(v, [100, 100, 150, 250, 350, 400, 400]);
        let c = |g: &[Grupo]| cruzar(&t, 1, g, &sin_historia);
        assert_eq!(c(&[uno(1500, 1.0, 5)]), None);
        assert_eq!(c(&[uno(1500, 1.0, 0), uno(1600, 1.0, 0)]).unwrap().lados, [vec![0], vec![1]]);
        assert_eq!(c(&[uno(1500, 1.0, 0), uno(1650, 1.0, 0)]), None);
        // Alcanza con que haya esperado uno de los dos.
        let x = c(&[uno(1500, 1.0, 20), uno(1650, 1.0, 0)]).unwrap();
        assert_eq!((x.media, x.cuenta), (false, true));
        // A los dos minutos, con cualquiera y por la mitad.
        assert_eq!(c(&[uno(1500, 1.0, 119), uno(2100, 1.0, 0)]), None);
        assert!(c(&[uno(1500, 1.0, 120), uno(2100, 1.0, 0)]).unwrap().media);
    }

    #[test]
    fn elige_al_mas_parecido() {
        let t = datos().salas;
        let g = [uno(1500, 1.0, 40), uno(1690, 1.0, 30), uno(1450, 1.0, 1)];
        assert_eq!(cruzar(&t, 1, &g, &sin_historia).unwrap().lados, [vec![0], vec![2]]);
        // Con mucha diferencia de equipo, sólo después de un minuto.
        let g = [uno(1500, 0.0, 59), uno(1500, 4.0, 3)];
        assert_eq!(cruzar(&t, 1, &g, &sin_historia), None);
        let g = [uno(1500, 0.0, 60), uno(1500, 4.0, 3), uno(1560, 0.5, 0)];
        assert_eq!(cruzar(&t, 1, &g, &sin_historia).unwrap().lados, [vec![0], vec![2]]);
        // El primero no tiene con quién: juegan los otros dos.
        let g = [uno(2500, 1.0, 50), uno(1500, 1.0, 9), uno(1500, 1.0, 1)];
        assert_eq!(cruzar(&t, 1, &g, &sin_historia).unwrap().lados, [vec![1], vec![2]]);
    }

    #[test]
    fn el_mismo_rival_no_cuenta_siempre() {
        let t = datos().salas;
        let g = [uno(1500, 1.0, 9), uno(1500, 1.0, 5), uno(1590, 1.0, 1)];
        // Con el segundo ya jugó tres veces hoy: prefiere al tercero, aunque sea menos parecido.
        let veces = |a: usize, b: usize| Some(if (a.min(b), a.max(b)) == (0, 1) { 3 } else { 0 });
        let c = cruzar(&t, 1, &g, &veces).unwrap();
        assert_eq!((c.lados, c.cuenta), ([vec![0], vec![2]], true));
        // Si no hay otro, juegan igual pero no cuenta.
        let c = cruzar(&t, 1, &g[..2], &veces).unwrap();
        assert_eq!((c.lados, c.cuenta), ([vec![0], vec![1]], false));
        // De la misma casa no se enfrentan nunca.
        assert_eq!(cruzar(&t, 1, &g[..2], &|_, _| None), None);
    }

    #[test]
    fn de_a_dos() {
        let t = datos().salas;
        let c = |g: &[Grupo]| cruzar(&t, 2, g, &sin_historia).map(|c| c.lados);
        assert_eq!(c(&[varios(1500, 2, 9), varios(1500, 1, 5), varios(1500, 1, 1)]), Some([vec![0], vec![1, 2]]));
        assert_eq!(c(&[varios(1500, 2, 9), varios(1520, 2, 5)]), Some([vec![0], vec![1]]));
        assert_eq!(c(&[varios(1500, 2, 9), varios(1500, 1, 5)]), None);
        // Cuatro sueltos: el mejor con el peor.
        let g = [varios(1600, 1, 9), varios(1500, 1, 8), varios(1500, 1, 7), varios(1400, 1, 6)];
        assert_eq!(c(&g), Some([vec![0, 3], vec![1, 2]]));
        // Nadie queda en los dos lados.
        let g = [varios(1500, 1, 9), varios(1500, 1, 8), varios(1500, 1, 7)];
        assert_eq!(c(&g), None);
    }

    #[test]
    fn equipos_parejos() {
        let t = datos().equipos;
        let j = |pe: f64, clase: u8| Candidato { elo: 0, pe, clase: clase as i32 };
        let solo = |pe, clase| Grupo { jugadores: vec![j(pe, clase)], espera: 0 };
        let (g, c, m) = (class::GUERRERO, class::CLERIGO, class::MAGO);
        // Dos curadores, dos magos y dos con mucho equipo: uno de cada para cada lado.
        let v = [solo(4.0, g), solo(4.0, g), solo(1.0, c), solo(1.0, c), solo(1.0, m), solo(1.0, m), solo(0.0, g), solo(0.0, g)];
        let [a, b] = armar_equipos(&t, &v).unwrap();
        assert_eq!((a.len(), b.len()), (4, 4));
        for par in [[0, 1], [2, 3], [4, 5], [6, 7]] {
            assert_eq!(par.iter().filter(|i| a.contains(i)).count(), 1, "{par:?} en {a:?}");
        }
        // Siete no alcanzan; nueve sueltos juegan ocho y espera el último.
        assert_eq!(armar_equipos(&t, &v[..7]), None);
        let nueve = [&v[..], &[solo(1.0, g)]].concat();
        let [a, b] = armar_equipos(&t, &nueve).unwrap();
        assert!(!a.contains(&8) && !b.contains(&8));
        // Los grupos no se separan.
        let grupo = |n: usize| Grupo { jugadores: vec![j(1.0, g); n], espera: 0 };
        let [a, b] = armar_equipos(&t, &[grupo(3), grupo(4), grupo(1)]).unwrap();
        assert_eq!((a, b), (vec![0, 2], vec![1]));
        assert_eq!(armar_equipos(&t, &[grupo(3), grupo(3), grupo(2)]), None);
        // Veinte sueltos: ocho contra ocho, los que llegaron primero.
        let veinte: Vec<Grupo> = (0..20).map(|_| grupo(1)).collect();
        let [a, b] = armar_equipos(&t, &veinte).unwrap();
        assert_eq!((a.len(), b.len(), a.iter().chain(&b).max()), (8, 8, Some(&15)));
    }
}
