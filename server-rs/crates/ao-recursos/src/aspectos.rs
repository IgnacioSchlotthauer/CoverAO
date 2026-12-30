//! D-596, D-599, D-608 y D-633: los gráficos que sólo ve el cliente nuevo: los aspectos de la Tienda Legión, la ropa puesta, las
//! armas en la mano y las monturas y barcas nuevas.
//!
//! Van aparte de `graficos.ind`, `armas.dat` y `personajes.ind` porque ahí los números son `Integer` de VB6 y casi no
//! quedan libres. El `.exe` viejo no abre estos archivos: no muestra aspectos y ve cada cuerpo y cada arma como dicen
//! `personajes.ind` y `armas.dat`. Son de texto, en `cliente-editado/`, y se publican en `Init/` ([`LISTAS`]):
//!
//! ```text
//! 40001=40000,0,0,40,52,0 ; un cuadro, como en graficos-nuevos.txt
//! 40009=anim,1,40001,40002 ; una animación
//! arma 1001=40009,40010,40011,40012 ; Espada Larga del Heraldo (norte, este, sur, oeste)
//! escudo 1001=44009,44010,44011,44012 ; igual, y `casco` lo mismo
//! brillo 1001=2,7FB4FF ; cuánto brilla (1 a 3) y de qué color
//! brillo 1201=2,FF8030,llamas ; además, su propio efecto de fondo (uno de [`ESTILOS`])
//! cuerpo 557=40009,40010,40011,40012,0,-28 ; una ropa: norte, este, sur, oeste y dónde va la cabeza
//! silla 1101=52,50,52,50 ; una montura sin jinete: a qué altura del piso queda la silla, por rumbo
//! ```
//!
//! Los números de gráfico y de `Graficos/<n>.bmp` van de [`DESDE`] a [`HASTA`]; los de arma, escudo y
//! casco son los de `Dat/Tienda.dat` y los de cuerpo, además, el `NumRopaje` de `obj.dat`. `brillo` sirve también para una animación de `armas.dat`.

use crate::indices::{Cuerpo, Graficos, GrhData};
use crate::nuevos::{leer_lista_entre, GrhNuevo};
use std::collections::HashMap;
use std::path::Path;

/// En `cliente-editado/` y en la carpeta del cliente. Los números de gráfico no se repiten entre ellas.
pub const LISTAS: [(&str, &str); 6] = [
    ("aspectos.txt", "Init/coverao-aspectos.txt"),
    ("aspectos-ropa.txt", "Init/coverao-aspectos-ropa.txt"),
    ("aspectos-armas2.txt", "Init/coverao-aspectos-armas2.txt"),
    ("monturas.txt", "Init/coverao-monturas.txt"),
    ("cuerpos-cliente.txt", "Init/coverao-cuerpos.txt"),
    ("armas-cliente.txt", "Init/coverao-armas.txt"),
];
pub const DESDE: i32 = 40000;
/// Sobra lugar: el tope es para que un número mal escrito se note.
pub const HASTA: i32 = 199_999;
/// Primer número de los aspectos: los de menos son los `Anim` y `NumRopaje` de `obj.dat`.
pub const PRIMERO: i16 = 1001;
pub const NIVEL_MAXIMO: u8 = 3;
/// D-638: los efectos de fondo de las skins de armas. Se dibujan en `ao-client/src/efectos.rs`, en este orden.
pub const ESTILOS: [&str; 18] = [
    "llamas", "escarcha", "rayos", "humo", "plumas", "hojas", "sangre", "estrellas", "runas", "burbujas", "agua", "almas", "petalos", "engranajes", "brasas",
    "destellos", "cristales", "notas",
];

/// El brillo de un aspecto, sobre el arma misma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Brillo {
    /// 1: un resplandor que late; 2: además la recorre un reflejo; 3: además suelta chispas.
    pub nivel: u8,
    pub rgb: [u8; 3],
    /// Su efecto de fondo: el lugar en [`ESTILOS`], desde 1. 0: el del arma de verdad.
    pub estilo: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Aspectos {
    pub graficos: Vec<GrhNuevo>,
    /// La animación de cada arma: norte, este, sur, oeste.
    pub armas: HashMap<i16, [i32; 4]>,
    pub escudos: HashMap<i16, [i32; 4]>,
    pub cascos: HashMap<i16, [i32; 4]>,
    pub brillos: HashMap<i16, Brillo>,
    pub cuerpos: HashMap<i16, Cuerpo>,
    /// D-642: las monturas donde el cliente sienta al personaje con su ropa.
    pub sillas: HashMap<i16, [i16; 4]>,
}

/// Lo que se lleva encima de la ropa, por número: norte, este, sur, oeste.
#[derive(Debug, Clone, Default)]
pub struct Puesto {
    pub armas: Vec<[i32; 4]>,
    pub escudos: Vec<[i32; 4]>,
    pub cascos: Vec<[i32; 4]>,
}

/// Una lista de `armas.dat`, `escudos.dat` o `cascos.ind`, donde los números son de 16 bits.
pub fn de_16_bits(lista: Vec<[i16; 4]>) -> Vec<[i32; 4]> {
    lista.into_iter().map(|d| d.map(i32::from)).collect()
}

/// Lee el `texto` de una de las [`LISTAS`]; `de` es su nombre, para los avisos.
pub fn leer(de: &str, texto: &str) -> Result<Aspectos, String> {
    let mut a = Aspectos::default();
    let mut graficos = String::new();
    for (i, l) in texto.lines().enumerate() {
        let datos = l.split(';').next().unwrap_or("").trim();
        let mal = || format!("{de} línea {}: «{}» no se entiende", i + 1, l.trim());
        let partir = |r: &str| -> Option<(i16, Vec<String>)> {
            let (n, v) = r.split_once('=')?;
            Some((n.trim().parse().ok().filter(|&n| n > 0)?, v.split(',').map(|x| x.trim().to_string()).collect()))
        };
        let puesto = [("arma ", &mut a.armas), ("escudo ", &mut a.escudos), ("casco ", &mut a.cascos)];
        if let Some((que, r, lista)) = puesto.into_iter().find_map(|(p, l)| Some((p, datos.strip_prefix(p)?, l))) {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let v: Vec<i32> = v.iter().map(|x| x.parse()).collect::<Result<_, _>>().map_err(|_| mal())?;
            let dirs: [i32; 4] = v.try_into().map_err(|_| mal())?;
            if lista.insert(n, dirs).is_some() {
                return Err(format!("{de} línea {}: {que}{n} está dos veces", i + 1));
            }
        } else if let Some(r) = datos.strip_prefix("brillo ") {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let (nivel, color, estilo) = match &v[..] {
                [n, c] => (n, c, 0),
                [n, c, e] => (n, c, ESTILOS.iter().position(|x| x == e).ok_or_else(mal)? as u8 + 1),
                _ => return Err(mal()),
            };
            let nivel = nivel.parse().ok().filter(|n| (1..=NIVEL_MAXIMO).contains(n)).ok_or_else(mal)?;
            let c = u32::from_str_radix(color, 16).ok().filter(|_| color.len() == 6).ok_or_else(mal)?;
            a.brillos.insert(n, Brillo { nivel, rgb: [(c >> 16) as u8, (c >> 8) as u8, c as u8], estilo });
        } else if let Some(r) = datos.strip_prefix("cuerpo ") {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let v: Vec<i32> = v.iter().map(|x| x.parse()).collect::<Result<_, _>>().map_err(|_| mal())?;
            let [norte, este, sur, oeste, x, y] = v[..] else { return Err(mal()) };
            let (Ok(cabeza_x), Ok(cabeza_y)) = (x.try_into(), y.try_into()) else { return Err(mal()) };
            if a.cuerpos.insert(n, Cuerpo { caminar: [norte, este, sur, oeste], cabeza_x, cabeza_y }).is_some() {
                return Err(format!("{de} línea {}: el cuerpo {n} está repetido", i + 1));
            }
        } else if let Some(r) = datos.strip_prefix("silla ") {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let v: Vec<i16> = v.iter().map(|x| x.parse()).collect::<Result<_, _>>().map_err(|_| mal())?;
            a.sillas.insert(n, v.try_into().map_err(|_| mal())?);
        } else {
            graficos.push_str(l);
        }
        // Un renglón por renglón, para que los avisos digan bien la línea.
        graficos.push('\n');
    }
    a.graficos = leer_lista_entre(&graficos, de, DESDE, HASTA)?;
    let hay: HashMap<i32, bool> = a.graficos.iter().map(|g| (g.grh, g.es_animacion())).collect();
    for g in a.graficos.iter().filter(|g| g.es_animacion()) {
        if let Some(c) = g.cuadros.iter().find(|c| hay.get(c) != Some(&false)) {
            return Err(format!("{de}: la animación {} ({}) usa el cuadro {c}, que no existe", g.grh, g.nombre));
        }
    }
    for (que, lista) in [("arma", &a.armas), ("escudo", &a.escudos), ("casco", &a.cascos)] {
        if let Some((n, d)) = lista.iter().find(|(_, d)| d.iter().any(|g| !hay.contains_key(g))) {
            return Err(format!("{de}: {que} {n} usa un gráfico que no existe ({d:?})"));
        }
    }
    if let Some(n) = a.sillas.keys().find(|n| !a.cuerpos.contains_key(n)) {
        return Err(format!("{de}: la silla {n} no tiene su cuerpo"));
    }
    // Un cuerpo corregido en una sola dirección sigue usando las animaciones del cliente en las otras.
    if let Some((n, c)) = a.cuerpos.iter().find(|(_, c)| c.caminar.iter().any(|g| *g <= 0 || *g >= DESDE && !hay.contains_key(g))) {
        return Err(format!("{de}: el cuerpo {n} usa un gráfico que no existe ({:?})", c.caminar));
    }
    Ok(a)
}

impl Aspectos {
    /// Suma los gráficos a los del cliente, los cuerpos a los de `personajes.ind` y lo demás a lo que se lleva puesto.
    pub fn sumar(&self, graficos: &mut Graficos, cuerpos: &mut Vec<Cuerpo>, puesto: &mut Puesto) {
        self.sumar_cuerpos(graficos, cuerpos);
        for (lista, mios) in [(&mut puesto.armas, &self.armas), (&mut puesto.escudos, &self.escudos), (&mut puesto.cascos, &self.cascos)] {
            for (&n, dirs) in mios {
                if lista.len() <= n as usize {
                    lista.resize(n as usize + 1, [0; 4]);
                }
                lista[n as usize] = *dirs;
            }
        }
    }

    /// Los gráficos y los cuerpos, sin las armas.
    pub fn sumar_cuerpos(&self, graficos: &mut Graficos, cuerpos: &mut Vec<Cuerpo>) {
        let tope = self.graficos.last().map_or(0, |g| g.grh as usize + 1);
        if graficos.grh.len() < tope {
            graficos.grh.resize(tope, None);
        }
        for g in self.graficos.iter().filter(|g| !g.es_animacion()) {
            graficos.grh[g.grh as usize] = Some(GrhData {
                frames: vec![g.grh as u32],
                archivo: g.archivo as u32,
                sx: g.x as u16,
                sy: g.y as u16,
                ancho: g.ancho as u16,
                alto: g.alto as u16,
            });
        }
        for g in self.graficos.iter().filter(|g| g.es_animacion()) {
            let (ancho, alto) = graficos.get(g.cuadros[0]).map_or((0, 0), |c| (c.ancho, c.alto));
            graficos.grh[g.grh as usize] =
                Some(GrhData { frames: g.cuadros.iter().map(|&c| c as u32).collect(), ancho, alto, ..Default::default() });
        }
        for (&n, c) in &self.cuerpos {
            if cuerpos.len() <= n as usize {
                cuerpos.resize(n as usize + 1, Cuerpo::default());
            }
            cuerpos[n as usize] = c.clone();
        }
    }
}

/// Copia las listas y sus imágenes a la carpeta del cliente que se publica. Devuelve cuántos gráficos hay.
pub fn aplicar(cliente: &Path, nuevos: &Path) -> Result<usize, String> {
    let dir = crate::buscar(cliente, "Graficos");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let mut total = 0;
    for (lista, en_el_cliente) in LISTAS {
        let Ok(b) = std::fs::read(nuevos.join(lista)) else { continue };
        let a = leer(lista, &vb6compat::encoding::decode_text_file(&b))?;
        let mut archivos: Vec<i32> = a.graficos.iter().filter(|g| !g.es_animacion()).map(|g| g.archivo).collect();
        archivos.sort_unstable();
        archivos.dedup();
        for n in archivos {
            let (de, hasta) = (nuevos.join(format!("Graficos/{n}.bmp")), dir.join(format!("{n}.bmp")));
            let img = std::fs::read(&de).map_err(|e| format!("{}: {e}", de.display()))?;
            if std::fs::read(&hasta).is_ok_and(|x| x != img) {
                return Err(format!("el cliente ya tiene otra imagen {n}"));
            }
            std::fs::write(&hasta, img).map_err(|e| format!("{}: {e}", hasta.display()))?;
        }
        let p = crate::buscar(cliente, en_el_cliente);
        std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
        total += a.graficos.len();
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIEN: &str = "; comentario\r\n40001=40000,0,0,40,52,0 ; a\r\n40002=40000,40,0,40,52,0 ; b\r\n\
                        40003=anim,1,40001,40002 ; a caminar\r\narma 1001=40003,40003,40003,40001 ; Filo\r\nbrillo 1001=2,7FB4FF ; Filo\r\nbrillo 82=3,FFA030,runas\r\n\
                        cuerpo 3=40003,7,40003,40003,0,-28 ; Cota\r\nescudo 1001=40003,40003,40003,40003 ; Rodela\r\ncasco 2=40001,40001,40002,40001 ; Yelmo\r\n";

    #[test]
    fn se_suman_a_los_del_cliente() {
        let a = leer("x", BIEN).unwrap();
        assert_eq!(a.brillos[&1001], Brillo { nivel: 2, rgb: [0x7F, 0xB4, 0xFF], estilo: 0 });
        assert_eq!((a.brillos[&82].nivel, ESTILOS[a.brillos[&82].estilo as usize - 1]), (3, "runas"));
        let mut g = Graficos { grh: vec![None; 11], minimapa: vec![] };
        let mut p = Puesto { armas: vec![[0; 4], [1, 2, 3, 4]], escudos: vec![[0; 4]], cascos: de_16_bits(vec![[5; 4]; 4]) };
        let mut cuerpos = vec![Cuerpo::default(), Cuerpo { caminar: [1; 4], ..Default::default() }];
        a.sumar(&mut g, &mut cuerpos, &mut p);
        assert_eq!((cuerpos.len(), cuerpos[1].caminar, cuerpos[3].caminar, cuerpos[3].cabeza_y), (4, [1; 4], [40003, 7, 40003, 40003], -28));
        assert_eq!((p.armas.len(), p.armas[1], p.armas[1001]), (1002, [1, 2, 3, 4], [40003, 40003, 40003, 40001]));
        assert_eq!((p.escudos.len(), p.escudos[1001]), (1002, [40003; 4]));
        assert_eq!(p.cascos, [[5; 4], [5; 4], [40001, 40001, 40002, 40001], [5; 4]]);
        let c = g.cuadro(40003, 1).unwrap();
        assert_eq!((c.archivo, c.sx, g.get(40003).unwrap().ancho), (40000, 40, 40));
    }

    #[test]
    fn lo_mal_escrito_se_avisa() {
        for (mal, dice) in [
            ("40001=40000,0,0,40\n", "línea 1"),
            ("\n30000=40000,0,0,40,52,0\n", "línea 2"),
            ("40003=anim,1,40001,40002\n", "40001"),
            ("arma 97=40001,40001,40001,40001\n", "97"),
            ("arma 1001=1,2,3\n", "no se entiende"),
            ("arma 1001=1,2,3,4\n", "1001"),
            ("casco 1001=1,2,3,4\n", "casco 1001"),
            ("40001=40000,0,0,40,52,0\nescudo 9=40001,40001,40001,40001\nescudo 9=40001,40001,40001,40001\n", "dos veces"),
            ("brillo 82=4,FFFFFF\n", "no se entiende"),
            ("brillo 82=1,FFF\n", "no se entiende"),
            ("brillo 82=1,FFFFFF,nieve\n", "no se entiende"),
            ("cuerpo 5=1,2,3,4,0\n", "no se entiende"),
            ("cuerpo 5=1,2,3,40001,0,-38\n", "cuerpo 5"),
            ("cuerpo 5=1,2,3,4,0,-38\ncuerpo 5=1,2,3,4,0,-38\n", "repetido"),
            ("cuerpo 5=1,2,3,4,0,-38\nsilla 5=1,2,3\n", "no se entiende"),
            ("silla 5=1,2,3,4\n", "silla 5"),
        ] {
            let e = leer("x", mal).unwrap_err();
            assert!(e.contains(dice), "{mal}: {e}");
        }
    }

    /// Las listas del repositorio, enteras, y sus imágenes: BMP que se pueden leer y donde entra cada cuadro.
    #[test]
    fn las_del_repositorio() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cliente-editado");
        let [a, puesta, mas, monturas, ropa, armas] = LISTAS.map(|(l, _)| leer(l, &vb6compat::encoding::decode_text_file(&std::fs::read(dir.join(l)).unwrap())).unwrap());
        assert!(a.armas.len() >= 128 && a.armas.keys().all(|n| a.brillos.contains_key(n)));
        assert!(armas.armas.keys().all(|n| *n < PRIMERO && !a.armas.contains_key(n)));
        // D-638: más skins para cada arma, todas con su efecto de fondo.
        assert!(mas.armas.len() >= 376 && mas.armas.keys().all(|n| *n >= PRIMERO && !a.armas.contains_key(n) && mas.brillos.get(n).is_some_and(|b| b.estilo > 0)));
        assert!(armas.armas.len() >= 83, "{}", armas.armas.len());
        assert!(ropa.cuerpos.len() > 100, "{}", ropa.cuerpos.len());
        assert!(puesta.cuerpos.len() >= 32 && puesta.cascos.len() >= 16 && puesta.escudos.len() >= 16);
        assert!(puesta.cuerpos.keys().chain(puesta.cascos.keys()).chain(puesta.escudos.keys()).all(|n| *n >= PRIMERO));
        use ao_protocol::cuerpos::{es_barca, es_montura};
        assert!(monturas.cuerpos.len() == 6 + 3 + 10 + 5 + 8 + 4 + 5 + 10 && monturas.cuerpos.keys().all(|&n| es_montura(n) || es_barca(n)));
        // D-642: todas las monturas nuevas van sin jinete, con la silla donde la altura es de un animal. El unicornio de razas
        // bajas (D-659) es el del juego achicado y trae el suyo.
        const UNICORNIO_BAJO: i16 = 635;
        assert!(monturas.cuerpos.keys().filter(|&&n| es_montura(n) && n != UNICORNIO_BAJO).all(|n| monturas.sillas.get(n).is_some_and(|s| s.iter().all(|a| (36..=70).contains(a)))));
        assert_eq!(monturas.sillas.len(), 24 + 4 + 10);
        let mut vistos = std::collections::HashSet::new();
        let mut medidas = HashMap::new();
        for g in a.graficos.iter().chain(&puesta.graficos).chain(&mas.graficos).chain(&monturas.graficos).chain(&ropa.graficos).chain(&armas.graficos) {
            assert!(vistos.insert(g.grh), "{} está en dos listas", g.grh);
            if g.es_animacion() {
                continue;
            }
            let (w, h) = *medidas.entry(g.archivo).or_insert_with(|| {
                let b = std::fs::read(dir.join(format!("Graficos/{}.bmp", g.archivo))).unwrap();
                let i = crate::imagen::decodificar(&b).unwrap();
                (i.ancho as i32, i.alto as i32)
            });
            assert!(g.x + g.ancho <= w && g.y + g.alto <= h, "{}", g.linea());
        }
    }
}
