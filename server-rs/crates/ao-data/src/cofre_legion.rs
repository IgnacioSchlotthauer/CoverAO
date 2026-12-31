//! `Dat/Cofres.dat` (D-663): el Cofre de la Legión, que se paga con créditos y trae un premio al azar. No existe en el VB6. Sin el
//! archivo, o con algo mal escrito, no hay cofre.
//!
//! ```ini
//! [INIT]
//! Version=1               ; se anota en cada cofre abierto: sube cuando cambian los porcentajes
//! Precio=250              ; créditos
//! PorDia=10               ; los que puede abrir una cuenta por día y por mes
//! PorMes=30
//! GarantiaColgante=10     ; si no salió antes, el número 10 trae uno que falte
//! GarantiaArma=50         ; lo mismo con el arma de la clase
//! Colgantes=26,27,28,29   ; los productos de Tienda.dat
//! Armas=2124,2125         ; objetos: una por clase...
//! Legendarias=2136,2137   ; ...y las que son de varias
//!
//! [PREMIO1]
//! Tipo=Fragmentos         ; Colgante, Arma, Legendaria, Fragmentos, Objeto, Color, Oro o Skin
//! Por=25                  ; de cada 100. Entre todos suman 100
//! Cuanto=5                ; fragmentos, objetos, oro o, en una skin, hasta qué precio
//! Objeto=2089             ; el de Tipo=Objeto
//!
//! [FRAGMENTOS]
//! Arma=240                ; por cuántos se cambia cada una
//! Legendaria=480
//! SinColor=5              ; los que da cuando no queda color, colgante o skin para dar
//! SinColgante=10
//! SinSkin=10
//! CofreDeReliquias=10     ; al encontrar uno cazando
//! PorDia=6                ; lo más que dan los jefes por día a una cuenta
//! Jefes=570-3,542-5       ; criatura y cuántos
//! ```

use crate::DataPaths;
use ao_protocol::cofre::PARTES;
use std::collections::BTreeMap;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::val;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Premio {
    /// Uno de los que le faltan a la cuenta.
    Colgante,
    /// La de la clase elegida, y una legendaria que esa clase use.
    Arma,
    Legendaria,
    Fragmentos(i32),
    Objeto(i16, i16),
    /// Un color para una skin que ya tiene.
    Color,
    Oro(i32),
    /// Una skin de arma de hasta ese precio que no tenga.
    Skin(i32),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Fragmentos {
    pub arma: i32,
    pub legendaria: i32,
    pub sin_color: i32,
    pub sin_colgante: i32,
    pub sin_skin: i32,
    pub cofre_de_reliquias: i32,
    pub por_dia: i32,
    pub jefes: BTreeMap<i32, i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CofreLegion {
    pub version: i32,
    pub precio: i32,
    pub por_dia: u8,
    pub por_mes: u8,
    pub garantia_colgante: u8,
    pub garantia_arma: u8,
    pub colgantes: Vec<i16>,
    pub armas: Vec<i16>,
    pub legendarias: Vec<i16>,
    /// Cada premio y sus [`PARTES`].
    pub premios: Vec<(Premio, i32)>,
    pub fragmentos: Fragmentos,
}

/// `Por`, de a centésimas: `0,25` son 300 partes.
fn partes(t: &str) -> i32 {
    ((val(&t.replace(',', ".")) * 100.0).round().clamp(0.0, 10_000.0)) as i32 * (PARTES / 10_000)
}

pub fn load_cofre_legion(paths: &DataPaths) -> Result<Option<CofreLegion>, String> {
    let p = paths.data("Dat/Cofres.dat");
    if p.exists() { load_cofre_legion_from(&ProfileFile::load(&p)).map(Some) } else { Ok(None) }
}

/// Como [`load_cofre_legion`], de un archivo ya abierto. Con algo mal escrito no hay cofre: no se cobra por un sorteo que no es el que
/// se quiso.
pub fn load_cofre_legion_from(f: &ProfileFile) -> Result<CofreLegion, String> {
    let texto = |s: &str, k: &str| f.get(s, k).split(';').next().unwrap_or("").trim().to_string();
    let num = |s: &str, k: &str| val(&texto(s, k)).clamp(0.0, 2_000_000_000.0) as i32;
    let positivo = |s: &str, k: &str, tope: i32| {
        let n = num(s, k);
        if (1..=tope).contains(&n) { Ok(n) } else { Err(format!("[{s}] {k} va de 1 a {tope}")) }
    };
    let lista = |k: &str| texto("INIT", k).split(',').map(|x| val(x) as i16).filter(|&x| x > 0).collect::<Vec<i16>>();
    let corto = |k: &str| positivo("INIT", k, u8::MAX as i32).map(|n| n as u8);
    let mut premios = Vec::new();
    for i in 1.. {
        let sec = format!("PREMIO{i}");
        let tipo = texto(&sec, "Tipo");
        if tipo.is_empty() {
            break;
        }
        let cuanto = || positivo(&sec, "Cuanto", 100_000_000);
        let p = match tipo.to_lowercase().as_str() {
            "colgante" => Premio::Colgante,
            "arma" => Premio::Arma,
            "legendaria" => Premio::Legendaria,
            "fragmentos" => Premio::Fragmentos(cuanto()?),
            "objeto" => Premio::Objeto(positivo(&sec, "Objeto", i16::MAX as i32)? as i16, positivo(&sec, "Cuanto", 10_000)? as i16),
            "color" => Premio::Color,
            "oro" => Premio::Oro(cuanto()?),
            "skin" => Premio::Skin(cuanto()?),
            _ => return Err(format!("[{sec}] no se entiende Tipo={tipo}")),
        };
        let n = partes(&texto(&sec, "Por"));
        if n == 0 {
            return Err(format!("[{sec}] falta Por"));
        }
        premios.push((p, n));
    }
    let suma: i32 = premios.iter().map(|p| p.1).sum();
    if suma != PARTES {
        return Err(format!("los premios suman {} y no 100", suma as f64 * 100.0 / PARTES as f64));
    }
    for unico in [Premio::Colgante, Premio::Arma, Premio::Legendaria] {
        if premios.iter().filter(|p| p.0 == unico).count() != 1 {
            return Err(format!("tiene que haber un premio {unico:?}"));
        }
    }
    let frag = |k: &str| positivo("FRAGMENTOS", k, 100_000);
    let c = CofreLegion {
        version: positivo("INIT", "Version", 1_000_000)?,
        precio: positivo("INIT", "Precio", 1_000_000)?,
        por_dia: corto("PorDia")?,
        por_mes: corto("PorMes")?,
        garantia_colgante: corto("GarantiaColgante")?,
        garantia_arma: corto("GarantiaArma")?,
        colgantes: lista("Colgantes"),
        armas: lista("Armas"),
        legendarias: lista("Legendarias"),
        premios,
        fragmentos: Fragmentos {
            arma: frag("Arma")?,
            legendaria: frag("Legendaria")?,
            sin_color: frag("SinColor")?,
            sin_colgante: frag("SinColgante")?,
            sin_skin: frag("SinSkin")?,
            cofre_de_reliquias: frag("CofreDeReliquias")?,
            por_dia: positivo("FRAGMENTOS", "PorDia", u8::MAX as i32)?,
            jefes: texto("FRAGMENTOS", "Jefes")
                .split(',')
                .filter_map(|x| x.split_once('-').map(|(n, c)| (val(n) as i32, val(c) as i32)))
                .filter(|&(n, c)| n > 0 && c > 0)
                .collect(),
        },
    };
    // El 20 % de los colgantes se reparte entre los que faltan: con más de cuatro no daría justo.
    match (c.colgantes.len(), c.armas.is_empty() || c.legendarias.is_empty()) {
        (1..=4, false) => Ok(c),
        (_, false) => Err("[INIT] Colgantes lleva de uno a cuatro productos".into()),
        _ => Err("[INIT] faltan Armas o Legendarias".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIEN: &str = "[INIT]\nVersion=1\nPrecio=250\nPorDia=10\nPorMes=30\nGarantiaColgante=10\nGarantiaArma=50\nColgantes=26,27\nArmas=5\nLegendarias=6,7\n\
        [PREMIO1]\nTipo=Colgante\nPor=20\n[PREMIO2]\nTipo=Arma\nPor=2\n[PREMIO3]\nTipo=Legendaria\nPor=1\n[PREMIO4]\nTipo=Oro\nPor=76,5\nCuanto=300000 ; oro\n\
        [PREMIO5]\nTipo=Objeto\nPor=0.5\nObjeto=9\nCuanto=2\n[FRAGMENTOS]\nArma=240\nLegendaria=480\nSinColor=5\nSinColgante=10\nSinSkin=10\n\
        CofreDeReliquias=10\nPorDia=6\nJefes=570-3, 542-5\n";

    fn leer(s: &str) -> Result<CofreLegion, String> {
        load_cofre_legion_from(&ProfileFile::parse(&s.replace('\n', "\r\n")))
    }

    #[test]
    fn se_lee() {
        let c = leer(BIEN).unwrap();
        assert_eq!(c.premios[3..], [(Premio::Oro(300_000), 91_800), (Premio::Objeto(9, 2), 600)]);
        assert_eq!((c.precio, c.garantia_arma, &c.legendarias[..]), (250, 50, &[6, 7][..]));
        assert_eq!(c.fragmentos.jefes, BTreeMap::from([(570, 3), (542, 5)]));
    }

    #[test]
    fn con_algo_mal_no_hay_cofre() {
        for (de, a, dice) in [
            ("Por=2\n", "Por=3\n", "suman 101"),
            ("Tipo=Oro", "Tipo=Plata", "no se entiende"),
            ("Precio=250", "Precio=0", "Precio"),
            ("Tipo=Legendaria", "Tipo=Color", "Legendaria"),
            ("Colgantes=26,27", "Colgantes=1,2,3,4,5", "Colgantes"),
            ("Armas=5", "Armas=", "Armas"),
            ("Objeto=9", "Objeto=", "Objeto"),
            ("SinSkin=10\n", "", "SinSkin"),
        ] {
            let e = leer(&BIEN.replace(de, a)).unwrap_err();
            assert!(e.contains(dice), "{e}");
        }
    }
}
