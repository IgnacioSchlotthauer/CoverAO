//! D-609 y D-630: una skin de la Tienda Legión en otro color. No hay un dibujo por color: se tiñe el de la skin al cargarlo.
//!
//! Sólo cambia el adorno: la bola de un báculo y no la madera, la tela de una empuñadura y no la hoja; en la ropa, toda la
//! tela de su color principal (P-328). Qué puntos son lo
//! dice, imagen por imagen, `cliente-editado/tintes.txt` ([`Zonas`]), que escribe `tools/graficos_nuevos/tintes.py`.
//! El color viaja en los bits de arriba del número de gráfico ([`con`]), que los [`crate::indices::Graficos`] no miran.

use std::collections::HashMap;
use std::path::Path;

const BITS: i32 = 24;

/// Los colores, desde el 1 (0: como se dibujó). Los nombres están en `ao_protocol::tienda::tinte`, en el mismo orden.
pub const COLORES: [[u8; 3]; 7] =
    [[214, 44, 40], [240, 178, 48], [70, 190, 80], [60, 120, 240], [170, 80, 225], [232, 236, 244], [58, 58, 70]];

/// De la sombra a la luz de cada color. Son las mismas de `tintes.py`, que las usa para mirar cómo queda.
const RAMPAS: [[[i32; 3]; 3]; 7] = [
    [[92, 8, 14], [214, 44, 40], [255, 170, 150]],
    [[110, 62, 8], [240, 178, 48], [255, 244, 180]],
    [[10, 72, 24], [70, 190, 80], [200, 255, 190]],
    [[14, 36, 110], [60, 120, 240], [180, 225, 255]],
    [[54, 14, 92], [170, 80, 225], [240, 200, 255]],
    [[120, 126, 146], [212, 218, 232], [255, 255, 255]],
    [[14, 14, 20], [52, 52, 66], [150, 152, 176]],
];

/// La lista, y cómo se llama en el cliente publicado.
pub const LISTA: (&str, &str) = ("tintes.txt", "Init/coverao-tintes.txt");

/// El gráfico `grh` teñido.
pub fn con(grh: i32, color: u8) -> i32 {
    if grh > 0 && (color as usize) <= COLORES.len() { grh | (color as i32) << BITS } else { grh }
}

/// El gráfico sin el color, y el color.
pub fn partir(grh: i32) -> (i32, u8) {
    if grh <= 0 { (grh, 0) } else { (grh & ((1 << BITS) - 1), (grh >> BITS) as u8) }
}

/// Qué se tiñe de una imagen: de a filas, cuántos puntos quedan como están, cuántos se tiñen, y así. Después del último
/// número no se tiñe nada.
#[derive(Debug, PartialEq)]
struct Zona {
    ancho: u32,
    alto: u32,
    /// Una ropa o un sombrero: ver [`pintar`].
    ropa: bool,
    tramos: Vec<u32>,
}

/// Lo que se tiñe de cada imagen (`Graficos/<n>.bmp`). Una que no está acá no cambia de color.
#[derive(Default)]
pub struct Zonas(HashMap<u32, Zona>);

impl Zonas {
    /// Lee [`LISTA`]: `archivo=ancho,alto,tramos separados por espacios`, con un asterisco después del archivo si es ropa.
    pub fn leer(texto: &str) -> Result<Self, String> {
        let mut m = HashMap::new();
        for (i, l) in texto.lines().enumerate() {
            let l = l.split(';').next().unwrap_or("").trim();
            if l.is_empty() {
                continue;
            }
            let uno = || {
                let (n, resto) = l.split_once('=')?;
                let (n, ropa) = n.trim().strip_suffix('*').map_or((n.trim(), false), |n| (n, true));
                let mut v = resto.splitn(3, ',');
                let (ancho, alto): (u32, u32) = (v.next()?.trim().parse().ok()?, v.next()?.trim().parse().ok()?);
                let tramos = v.next()?.split_whitespace().map(|t| t.parse().ok()).collect::<Option<Vec<u32>>>()?;
                let suma: u64 = tramos.iter().map(|&t| t as u64).sum();
                (suma <= ancho as u64 * alto as u64).then_some((n.parse::<u32>().ok()?, Zona { ancho, alto, ropa, tramos }))
            };
            let (n, z) = uno().ok_or_else(|| format!("{}, línea {}: no se entiende", LISTA.0, i + 1))?;
            if m.insert(n, z).is_some() {
                return Err(format!("{}, línea {}: la imagen {n} está repetida", LISTA.0, i + 1));
            }
        }
        Ok(Zonas(m))
    }

    /// Tiñe la imagen `archivo` entera, así los cuadros de una animación quedan iguales.
    pub fn tenir(&self, archivo: u32, ancho: u32, px: &mut [u8], color: u8) {
        let Some(rampa) = (color as usize).checked_sub(1).and_then(|i| RAMPAS.get(i)) else { return };
        let Some(z) = self.0.get(&archivo) else { return };
        if (z.ancho, z.ancho as usize * z.alto as usize * 4) != (ancho, px.len()) {
            return;
        }
        let mut puntos = Vec::new();
        let mut i = 0;
        for (k, &t) in z.tramos.iter().enumerate() {
            if k % 2 == 1 {
                puntos.extend((i..i + t as usize).filter(|&p| px[p * 4 + 3] > 0));
            }
            i += t as usize;
        }
        pintar(px, &puntos, rampa, z.ropa);
    }
}

/// Lleva los `puntos` a la `rampa`: el más oscuro a la sombra y el más claro a la luz. En la `ropa`, que es casi todo lo que se
/// ve, el color pedido va en la tela más común y la luz no llega tan clara: si no, el rojo de una tela blanca sale salmón.
fn pintar(px: &mut [u8], puntos: &[usize], rampa: &[[i32; 3]; 3], ropa: bool) {
    if puntos.is_empty() {
        return;
    }
    let luz = |px: &[u8], p: usize| (px[p * 4] as i32 * 299 + px[p * 4 + 1] as i32 * 587 + px[p * 4 + 2] as i32 * 114) / 1000;
    let mut v: Vec<i32> = puntos.iter().map(|&p| luz(px, p)).collect();
    v.sort_unstable();
    // Sin las puntas, para que un punto suelto no apague a los demás. Y con poco contraste no se inventa más.
    let (mut lo, mut hi) = (v[v.len() * 5 / 100], v[v.len() * 95 / 100]);
    if hi - lo < 60 {
        let medio = (lo + hi) / 2;
        (lo, hi) = (medio - 30, medio + 30);
    }
    let [sombra, tono, mut claro] = *rampa;
    // Dónde va el color pedido: a 140 de 256, o en la tela más común si es más clara.
    let mut medio = lo + (hi - lo) * 140 / 256;
    if ropa {
        medio = medio.max(v[v.len() / 2]);
        hi = hi.max(medio + 30);
        claro = [0, 1, 2].map(|c| tono[c] + (claro[c] - tono[c]).div_euclid(2));
    }
    for &p in puntos {
        let y = luz(px, p);
        let t = match (ropa, y < medio) {
            (false, _) => (y - lo) * 256 / (hi - lo),
            (_, true) => (y - lo) * 140 / (medio - lo),
            _ => 140 + (y - medio) * 116 / (hi - medio),
        };
        let t = t.clamp(0, 256);
        for c in 0..3 {
            let n = if t < 140 { sombra[c] + (tono[c] - sombra[c]) * t / 140 } else { tono[c] + (claro[c] - tono[c]) * (t - 140) / 116 };
            px[p * 4 + c] = n.clamp(0, 255) as u8;
        }
    }
}

/// Copia la lista a la carpeta del cliente que se publica.
pub fn aplicar(cliente: &Path, nuevos: &Path) -> Result<(), String> {
    let Ok(b) = std::fs::read(nuevos.join(LISTA.0)) else { return Ok(()) };
    Zonas::leer(&vb6compat::encoding::decode_text_file(&b))?;
    let p = crate::buscar(cliente, LISTA.1);
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn el_color_va_en_el_numero() {
        for c in 0..=COLORES.len() as u8 {
            assert_eq!(partir(con(43600, c)), (43600, c));
        }
        assert_eq!((con(0, 3), con(-5, 3), con(9, 99)), (0, -5, 9));
        assert_eq!((partir(-5), partir(0)), ((-5, 0), (0, 0)));
    }

    /// P-312: la bola cambia y el palo no.
    #[test]
    fn solo_cambia_la_zona() {
        const MADERA: [u8; 4] = [150, 90, 40, 255];
        let bola = [[20, 40, 120, 255], [40, 80, 200, 255], [90, 150, 240, 255], [255, 255, 255, 255]];
        // Dos filas de 5: madera, la bola, y abajo lo transparente, que está en la zona por error, y más madera.
        let dibujo: Vec<u8> = [MADERA].into_iter().chain(bola).chain([[0; 4]]).chain([MADERA; 4]).flatten().collect();
        let z = Zonas::leer("; comentario\r\n7=5,2,1 5 ; Báculo\r\n").unwrap();
        for (k, c) in COLORES.iter().enumerate() {
            let mut p = dibujo.clone();
            z.tenir(7, 5, &mut p, k as u8 + 1);
            assert_eq!((&p[..4], &p[20..]), (&dibujo[..4], &dibujo[20..]), "la madera y lo transparente no se tocan");
            let punto = |i: usize| [p[i * 4] as i32, p[i * 4 + 1] as i32, p[i * 4 + 2] as i32];
            // El del medio se parece al color pedido, y la luz sigue yendo de la sombra al brillo.
            let cerca = (0..4).map(|i| punto(i + 1)).map(|q| (0..3).map(|j| (q[j] - c[j] as i32).abs()).sum::<i32>()).min().unwrap();
            assert!(cerca < 120, "{c:?}: {cerca}");
            assert!((1..4).all(|i| punto(i).iter().sum::<i32>() < punto(i + 1).iter().sum::<i32>()), "{c:?}");
        }
        // Sin color, con uno que no existe, sin zona o con otra medida, queda como estaba.
        for (archivo, ancho, color) in [(7, 5, 0), (7, 5, 99), (8, 5, 1), (7, 10, 1)] {
            let mut p = dibujo.clone();
            z.tenir(archivo, ancho, &mut p, color);
            assert_eq!(p, dibujo);
        }
    }

    /// P-328: una tela casi toda blanca, en rojo, sale roja y no salmón.
    #[test]
    fn la_ropa_toma_el_color_pedido() {
        // Mucha tela clara, con alguna sombra.
        let gris = |v: u8| [v, v, v, 255];
        let dibujo: Vec<u8> = [gris(60), gris(120)].into_iter().chain([gris(240); 8]).flatten().collect();
        let tela = |lista: &str| {
            let mut p = dibujo.clone();
            Zonas::leer(lista).unwrap().tenir(7, 10, &mut p, 1);
            [p[36], p[37], p[38]].map(|c| c as i32)
        };
        let lejos = |q: [i32; 3]| (0..3).map(|j| (q[j] - COLORES[0][j] as i32).abs()).sum::<i32>();
        assert!(lejos(tela("7*=10,1,0 10")) < 30 && lejos(tela("7=10,1,0 10")) > 150);
    }

    #[test]
    fn lo_mal_escrito_se_avisa() {
        for (mal, dice) in [("7=5,2", "línea 1"), ("\n7=5,2,1 x", "línea 2"), ("7=5,2,6 5", "línea 1"), ("7=5,2,1\n7=5,2,1", "repetida"), ("hola", "no se entiende")] {
            let e = Zonas::leer(mal).err().unwrap();
            assert!(e.contains(dice), "{mal}: {e}");
        }
    }

    #[test]
    fn se_publica_con_el_cliente() {
        let d = std::env::temp_dir().join(format!("tintes-{}", std::process::id()));
        let (cliente, nuevos) = (d.join("cliente"), d.join("nuevos"));
        std::fs::create_dir_all(cliente.join("Init")).unwrap();
        std::fs::create_dir_all(&nuevos).unwrap();
        aplicar(&cliente, &nuevos).unwrap();
        assert!(!cliente.join(LISTA.1).exists(), "sin la lista no hay nada para copiar");
        std::fs::write(nuevos.join(LISTA.0), "7=5,2,1 5\r\n").unwrap();
        aplicar(&cliente, &nuevos).unwrap();
        assert_eq!(std::fs::read(cliente.join(LISTA.1)).unwrap(), b"7=5,2,1 5\r\n");
        std::fs::write(nuevos.join(LISTA.0), "7=5,2,99\r\n").unwrap();
        assert!(aplicar(&cliente, &nuevos).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// La lista del repositorio va con sus imágenes, y todo lo que tiñe se ve.
    #[test]
    fn la_lista_del_juego() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cliente-editado");
        let z = Zonas::leer(&vb6compat::encoding::decode_text_file(&std::fs::read(dir.join(LISTA.0)).unwrap())).unwrap();
        // Una skin nueva sin su zona no cambiaría de color. Las que se consiguen jugando no la necesitan.
        for (lista, _) in &crate::aspectos::LISTAS[..3] {
            let a = crate::aspectos::leer(lista, &vb6compat::encoding::decode_text_file(&std::fs::read(dir.join(lista)).unwrap())).unwrap();
            let g: std::collections::HashMap<i32, &crate::nuevos::GrhNuevo> = a.graficos.iter().map(|g| (g.grh, g)).collect();
            let puesto = [&a.armas, &a.escudos, &a.cascos].into_iter().flatten().map(|(n, d)| (*n, *d)).chain(a.cuerpos.iter().map(|(n, c)| (*n, c.caminar)));
            let animaciones = puesto.filter(|(n, _)| *n >= crate::aspectos::PRIMERO).flat_map(|(_, d)| d);
            let cuadros = animaciones.flat_map(|n| if g[&n].es_animacion() { g[&n].cuadros.clone() } else { vec![n] });
            let de_skins: std::collections::BTreeSet<i32> = cuadros.map(|c| g[&c].archivo).collect();
            assert!(de_skins.len() >= 15, "{lista}: {}", de_skins.len());
            for n in &de_skins {
                assert!(z.0.contains_key(&(*n as u32)), "la imagen {n} no tiene zona: tools/graficos_nuevos/tintes.py");
            }
        }
        for (&n, zona) in &z.0 {
            let img = crate::imagen::decodificar_con_negro_transparente(&std::fs::read(dir.join(format!("Graficos/{n}.bmp"))).unwrap()).unwrap();
            assert_eq!((img.ancho, img.alto), (zona.ancho, zona.alto), "imagen {n}");
            let mut p = img.px.clone();
            z.tenir(n, img.ancho, &mut p, 3);
            let (vis, cambian) = img.px.chunks_exact(4).zip(p.chunks_exact(4)).filter(|(a, _)| a[3] > 0).fold((0, 0), |(v, c), (a, b)| (v + 1, c + (a != b) as usize));
            let tope = if zona.ropa { 92 } else { 85 };
            assert!(cambian * 100 >= vis * 2 && cambian * 100 <= vis * tope, "imagen {n}: cambian {cambian} de {vis}");
        }
    }
}
