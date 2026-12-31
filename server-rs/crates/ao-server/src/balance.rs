//! Reporte de balance del battle (PLAN-BATTLEMAP 6.2, D-518): qué clase le gana a cuál, cuánto daño
//! hace y cuánto cura. Sale de `logs/Battle-Partidas.csv` y `logs/Battle-Muertes.csv`, y se ve en el
//! panel de estado del battle (`/balance.json`) o con `ao-server balance battle.toml [días]`.

use chrono::NaiveDateTime;
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

/// Las que pelean, en el orden de las tablas.
pub const CLASES: [&str; 12] = [
    "Guerrero", "Mercenario", "Gladiador", "Paladín", "Asesino", "Ladrón", "Cazador", "Clérigo", "Bardo", "Druida", "Mago",
    "Nigromante",
];
const N: usize = CLASES.len();
/// De cada archivo se lee como mucho el final: son unas 150.000 muertes.
const MAX_BYTES: u64 = 16 * 1024 * 1024;
/// Hasta cuánta diferencia de poder de equipo es una pelea pareja.
const PAREJO: f64 = 0.5;

/// `[a favor, total]` de la clase de la fila contra la de la columna.
type Cruces = [[[u32; 2]; N]; N];

#[derive(Debug, Clone, Default, Serialize, PartialEq)]
pub struct Fila {
    pub clase: &'static str,
    /// `[ganadas, jugadas]` de 1 contra 1 (sin contar las de la misma clase), de 2 contra 2 y de los
    /// modos de equipos.
    pub uno: [u32; 2],
    pub dos: [u32; 2],
    pub equipos: [u32; 2],
    /// En los Coliseos: `[mató, murió]`.
    pub coliseo: [u32; 2],
    /// Por minuto de pelea en las partidas.
    pub dano_min: u32,
    pub cura_min: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Reporte {
    /// Los últimos tantos días; 0, todo.
    pub dias: u32,
    pub parejo: bool,
    /// Cuántas partidas y cuántas muertes del Coliseo entraron.
    pub partidas: u32,
    pub muertes: u32,
    pub clases: Vec<Fila>,
    /// 1 contra 1 y Coliseo.
    pub arena: Cruces,
    pub coliseo: Cruces,
}

fn clase(t: &str) -> Option<usize> {
    CLASES.iter().position(|c| *c == t)
}

/// ¿La línea, que empieza con "25/12/2026 19:30:05", es de `desde` en adelante?
fn reciente(l: &str, desde: Option<NaiveDateTime>) -> bool {
    let Some(desde) = desde else { return true };
    let fecha = l.split(';').next().unwrap_or("");
    NaiveDateTime::parse_from_str(fecha, "%d/%m/%Y %H:%M:%S").is_ok_and(|f| f >= desde)
}

/// Arma el reporte con lo que haya desde `desde`. Las líneas que no se entienden se saltean.
pub fn armar(partidas: &str, muertes: &str, desde: Option<NaiveDateTime>, dias: u32, parejo: bool) -> Reporte {
    let mut r = Reporte {
        dias,
        parejo,
        partidas: 0,
        muertes: 0,
        clases: CLASES.map(|clase| Fila { clase, ..Default::default() }).to_vec(),
        arena: [[[0; 2]; N]; N],
        coliseo: [[[0; 2]; N]; N],
    };
    // Daño, curación y segundos por clase.
    let mut ritmo = [[0u64; 3]; N];

    // Una partida son las líneas seguidas con la misma fecha y número.
    let filas: Vec<Vec<&str>> =
        partidas.lines().filter(|l| reciente(l, desde)).map(|l| l.split(';').collect()).filter(|c: &Vec<&str>| c.len() == 15).collect();
    for p in filas.chunk_by(|a, b| a[..2] == b[..2]) {
        // La cabecera, y las que no contaron (se fue antes de empezar, o se repitió el rival).
        if p[0][3] != "1" {
            continue;
        }
        r.partidas += 1;
        for c in p {
            let Some(k) = clase(c[5]) else { continue };
            let n = |i: usize| c[i].parse::<u64>().unwrap_or(0);
            [n(12), n(13), n(14)].iter().zip(&mut ritmo[k]).for_each(|(x, t)| *t += x);
            let cual = match c[2] {
                "1V1" => continue,
                "2V2" => &mut r.clases[k].dos,
                _ => &mut r.clases[k].equipos,
            };
            cual[0] += (c[8] == "G") as u32;
            cual[1] += 1;
        }
        if let ("1V1", [a, b]) = (p[0][2], p) {
            let pe = |c: &[&str]| c[6].parse::<f64>().unwrap_or(0.0);
            let (Some(ca), Some(cb)) = (clase(a[5]), clase(b[5])) else { continue };
            if ca == cb || (parejo && (pe(a) - pe(b)).abs() > PAREJO) {
                continue;
            }
            for (yo, otro, c) in [(ca, cb, a), (cb, ca, b)] {
                let gano = (c[8] == "G") as u32;
                for t in [&mut r.arena[yo][otro], &mut r.clases[yo].uno] {
                    t[0] += gano;
                    t[1] += 1;
                }
            }
        }
    }

    for l in muertes.lines().filter(|l| reciente(l, desde)) {
        let c: Vec<&str> = l.split(';').collect();
        // Sólo las que se cobraron: las otras son trampas, ausentes o repetidas.
        if c.len() < 13 || !["coliseo", "novatos"].contains(&c[10]) || c[11].parse::<i32>().map_or(true, |n| n <= 0) {
            continue;
        }
        let (Some(a), Some(v)) = (clase(c[2]), clase(c[6])) else { continue };
        let pe = |i: usize| c[i].parse::<f64>().unwrap_or(0.0);
        if parejo && (pe(4) - pe(8)).abs() > PAREJO {
            continue;
        }
        r.muertes += 1;
        r.clases[a].coliseo[0] += 1;
        r.clases[v].coliseo[1] += 1;
        if a != v {
            r.coliseo[a][v][0] += 1;
            r.coliseo[a][v][1] += 1;
            r.coliseo[v][a][1] += 1;
        }
    }

    for (f, [dano, cura, seg]) in r.clases.iter_mut().zip(ritmo) {
        let por_minuto = |n: u64| (n * 60 / seg.max(1)) as u32;
        (f.dano_min, f.cura_min) = (por_minuto(dano), por_minuto(cura));
    }
    r
}

/// El final del archivo; vacío si no está.
fn final_de(p: &Path) -> String {
    let leer = || -> std::io::Result<Vec<u8>> {
        let mut f = std::fs::File::open(p)?;
        let largo = f.metadata()?.len();
        f.seek(SeekFrom::Start(largo.saturating_sub(MAX_BYTES)))?;
        let mut b = Vec::new();
        f.take(MAX_BYTES).read_to_end(&mut b)?;
        Ok(b)
    };
    vb6compat::encoding::decode_text_file(&leer().unwrap_or_default())
}

/// El reporte de los últimos `dias` (0: todo) con los registros de `logs`.
pub fn reporte(logs: &Path, dias: u32, parejo: bool) -> Reporte {
    let ahora = chrono::Local::now().naive_local();
    let desde = (dias > 0).then(|| ahora - chrono::Duration::days(dias as i64));
    let [p, m] = ["Battle-Partidas.csv", "Battle-Muertes.csv"].map(|a| final_de(&logs.join(a)));
    armar(&p, &m, desde, dias, parejo)
}

fn pct([gano, total]: [u32; 2]) -> String {
    match total {
        0 => "-".into(),
        t => format!("{}% de {t}", (gano * 100 + t / 2) / t),
    }
}

impl std::fmt::Display for Reporte {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let cuando = if self.dias == 0 { "desde que empezó".to_string() } else { format!("últimos {} días", self.dias) };
        writeln!(f, "Balance del Battle, {cuando}: {} partidas y {} muertes en el Coliseo.\n", self.partidas, self.muertes)?;
        writeln!(
            f,
            "{:<11}{:>13}{:>13}{:>13}{:>16}{:>10}{:>10}",
            "Clase", "1 contra 1", "2 contra 2", "Equipos", "Mató y murió", "Daño/min", "Cura/min"
        )?;
        for c in &self.clases {
            let coliseo = format!("{} y {}", c.coliseo[0], c.coliseo[1]);
            let [uno, dos, eq] = [c.uno, c.dos, c.equipos].map(pct);
            writeln!(f, "{:<11}{uno:>13}{dos:>13}{eq:>13}{coliseo:>16}{:>10}{:>10}", c.clase, c.dano_min, c.cura_min)?;
        }
        for (t, cruces) in [("1 contra 1", &self.arena), ("Coliseo", &self.coliseo)] {
            writeln!(f, "\n{t}: % que gana la clase de la fila contra la de la columna (de 5 peleas en adelante)")?;
            write!(f, "{:<11}", "")?;
            CLASES.iter().try_for_each(|c| write!(f, "{:>6}", c.chars().take(5).collect::<String>()))?;
            for (c, fila) in CLASES.iter().zip(cruces) {
                write!(f, "\n{c:<11}")?;
                for [g, n] in fila {
                    let t = if *n < 5 { "·".to_string() } else { ((g * 100 + n / 2) / n).to_string() };
                    write!(f, "{t:>6}")?;
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PARTIDAS: &str = "fecha;partida;modo;cuenta;personaje;clase;pe;equipo;resultado;muertes;recibidas;asistencias;dano;curado;segundos
25/12/2026 19:00:00;1;1V1;1;Ana;Mago;2.00;0;G;2;0;0;1200;0;120
25/12/2026 19:00:00;1;1V1;1;Beto;Clérigo;2.25;1;P;0;2;0;600;60;120
25/12/2026 19:05:00;2;1V1;1;Ana;Mago;0.00;0;G;2;0;0;0;0;60
25/12/2026 19:05:00;2;1V1;1;Beto;Clérigo;4.00;1;P;0;2;0;0;0;60
25/12/2026 19:06:00;3;1V1;0;Ana;Mago;2.00;0;G;2;0;0;999;0;60
25/12/2026 19:06:00;3;1V1;0;Beto;Clérigo;2.00;1;P;0;2;0;999;0;60
01/12/2026 19:06:00;1;1V1;1;Ana;Mago;2.00;0;P;2;0;0;0;0;60
01/12/2026 19:06:00;1;1V1;1;Caro;Mago;2.00;1;G;0;2;0;0;0;60
25/12/2026 20:00:00;4;COLINA;1;Ana;Mago;2.00;0;E;1;1;0;0;0;0
25/12/2026 20:00:00;4;COLINA;1;Beto;Clérigo;2.00;1;E;1;1;0;0;0;0
una línea cortada;1
";
    const MUERTES: &str = "fecha;asesino;clase;raza;pe;victima;clase;raza;pe;mapa;modo;monedas;detalle
25/12/2026 18:00:00;Ana;Mago;Elfo;1.00;Beto;Clérigo;Humano;1.20;118;coliseo;10;muerte 10
25/12/2026 18:01:00;Beto;Clérigo;Humano;3.00;Ana;Mago;Elfo;1.00;118;coliseo;6;muerte 6
25/12/2026 18:02:00;Beto;Clérigo;Humano;1.20;Ana;Mago;Elfo;1.00;118;coliseo;0;no se defendió 0
25/12/2026 18:03:00;Beto;Clérigo;Humano;1.20;Ana;Mago;Elfo;1.00;848;equipos;10;muerte 10
";

    fn de<'a>(r: &'a Reporte, c: &str) -> &'a Fila {
        &r.clases[clase(c).unwrap()]
    }

    #[test]
    fn cuenta_lo_que_corresponde() {
        let r = armar(PARTIDAS, MUERTES, None, 0, false);
        // La que no contó no está; la de dos magos suma como partida pero no al porcentaje.
        assert_eq!((r.partidas, r.muertes), (4, 2));
        assert_eq!((de(&r, "Mago").uno, de(&r, "Clérigo").uno), ([2, 2], [0, 2]));
        assert_eq!((de(&r, "Mago").equipos, de(&r, "Mago").dos), ([0, 1], [0, 0]));
        assert_eq!((de(&r, "Mago").coliseo, de(&r, "Clérigo").coliseo), ([1, 1], [1, 1]));
        // 1200 en 120+60+60+60 segundos; 60 de cura en 180.
        assert_eq!((de(&r, "Mago").dano_min, de(&r, "Clérigo").cura_min), (240, 20));
        let (m, c) = (clase("Mago").unwrap(), clase("Clérigo").unwrap());
        assert_eq!((r.arena[m][c], r.arena[c][m], r.coliseo[c][m]), ([2, 2], [0, 2], [1, 2]));
    }

    #[test]
    fn parejo_y_por_fecha() {
        let r = armar(PARTIDAS, MUERTES, None, 0, true);
        assert_eq!((de(&r, "Mago").uno, r.muertes), ([1, 1], 1), "sin las de equipo muy distinto");
        let desde = NaiveDateTime::parse_from_str("20/12/2026 00:00:00", "%d/%m/%Y %H:%M:%S").unwrap();
        assert_eq!(armar(PARTIDAS, MUERTES, Some(desde), 7, false).partidas, 3);
        let tarde = desde + chrono::Duration::days(30);
        let nada = armar(PARTIDAS, MUERTES, Some(tarde), 7, false);
        assert_eq!((nada.partidas, nada.muertes, nada.clases[0].dano_min), (0, 0, 0));
    }

    #[test]
    fn se_lee() {
        let t = armar(PARTIDAS, MUERTES, None, 7, false).to_string();
        assert!(t.contains("últimos 7 días: 4 partidas y 2 muertes"), "{t}");
        assert!(t.lines().any(|l| l.starts_with("Mago") && l.contains("100% de 2") && l.contains("1 y 1")), "{t}");
        assert_eq!(reporte(Path::new("/no/existe"), 7, false).partidas, 0);
    }
}
