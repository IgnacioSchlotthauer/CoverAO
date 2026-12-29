//! D-596: los gráficos de los aspectos de la Tienda Legión, que sólo ve el cliente nuevo.
//!
//! Van aparte de `graficos.ind` y de `armas.dat` porque ahí los números son `Integer` de VB6 y casi no quedan
//! libres; el `.exe` viejo no muestra aspectos y no abre este archivo. Es texto, `cliente-editado/aspectos.txt`, y se
//! publica como `Init/coverao-aspectos.txt`:
//!
//! ```text
//! 40001=40000,0,0,40,52,0 ; un cuadro, como en graficos-nuevos.txt
//! 40009=anim,1,40001,40002 ; una animación
//! arma 1001=40009,40010,40011,40012 ; Espada Larga del Heraldo (norte, este, sur, oeste)
//! brillo 1001=2,7FB4FF ; cuánto brilla (1 a 3) y de qué color
//! ```
//!
//! Los números de gráfico y de `Graficos/<n>.bmp` van de [`DESDE`] a [`HASTA`]; los de arma son el `Arma=` de
//! `Dat/Tienda.dat`. `brillo` sirve también para una animación de `armas.dat`.

use crate::indices::{Graficos, GrhData};
use crate::nuevos::{leer_lista_entre, GrhNuevo};
use std::collections::HashMap;
use std::path::Path;

/// En `cliente-editado/`.
pub const LISTA: &str = "aspectos.txt";
/// En la carpeta del cliente.
pub const EN_EL_CLIENTE: &str = "Init/coverao-aspectos.txt";
pub const DESDE: i32 = 40000;
/// Los cuadros de una animación se guardan en 16 bits.
pub const HASTA: i32 = 65535;
/// Primer número de arma que no puede chocar con los de `armas.dat`.
pub const PRIMERA_ARMA: i16 = 1001;
pub const NIVEL_MAXIMO: u8 = 3;

/// El brillo de un aspecto, sobre el arma misma.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Brillo {
    /// 1: un contorno que late; 2: además lo recorre un reflejo; 3: además suelta chispas.
    pub nivel: u8,
    pub rgb: [u8; 3],
}

#[derive(Debug, Clone, Default)]
pub struct Aspectos {
    pub graficos: Vec<GrhNuevo>,
    /// La animación de cada arma: norte, este, sur, oeste.
    pub armas: HashMap<i16, [i32; 4]>,
    pub brillos: HashMap<i16, Brillo>,
}

pub fn leer(texto: &str) -> Result<Aspectos, String> {
    let mut a = Aspectos::default();
    let mut graficos = String::new();
    for (i, l) in texto.lines().enumerate() {
        let datos = l.split(';').next().unwrap_or("").trim();
        let mal = || format!("{LISTA} línea {}: «{}» no se entiende", i + 1, l.trim());
        let partir = |r: &str| -> Option<(i16, Vec<String>)> {
            let (n, v) = r.split_once('=')?;
            Some((n.trim().parse().ok().filter(|&n| n > 0)?, v.split(',').map(|x| x.trim().to_string()).collect()))
        };
        if let Some(r) = datos.strip_prefix("arma ") {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let v: Vec<i32> = v.iter().map(|x| x.parse()).collect::<Result<_, _>>().map_err(|_| mal())?;
            let dirs: [i32; 4] = v.try_into().map_err(|_| mal())?;
            if n < PRIMERA_ARMA || a.armas.insert(n, dirs).is_some() {
                return Err(format!("{LISTA} línea {}: el arma {n} está repetida o es menor que {PRIMERA_ARMA}", i + 1));
            }
        } else if let Some(r) = datos.strip_prefix("brillo ") {
            let (n, v) = partir(r).ok_or_else(mal)?;
            let [nivel, color] = &v[..] else { return Err(mal()) };
            let nivel = nivel.parse().ok().filter(|n| (1..=NIVEL_MAXIMO).contains(n)).ok_or_else(mal)?;
            let c = u32::from_str_radix(color, 16).ok().filter(|_| color.len() == 6).ok_or_else(mal)?;
            a.brillos.insert(n, Brillo { nivel, rgb: [(c >> 16) as u8, (c >> 8) as u8, c as u8] });
        } else {
            graficos.push_str(l);
        }
        // Un renglón por renglón, para que los avisos digan bien la línea.
        graficos.push('\n');
    }
    a.graficos = leer_lista_entre(&graficos, LISTA, DESDE, HASTA)?;
    let hay: HashMap<i32, bool> = a.graficos.iter().map(|g| (g.grh, g.es_animacion())).collect();
    for g in a.graficos.iter().filter(|g| g.es_animacion()) {
        if let Some(c) = g.cuadros.iter().find(|c| hay.get(c) != Some(&false)) {
            return Err(format!("{LISTA}: la animación {} ({}) usa el cuadro {c}, que no existe", g.grh, g.nombre));
        }
    }
    if let Some((n, d)) = a.armas.iter().find(|(_, d)| d.iter().any(|g| !hay.contains_key(g))) {
        return Err(format!("{LISTA}: el arma {n} usa un gráfico que no existe ({d:?})"));
    }
    Ok(a)
}

impl Aspectos {
    /// Suma los gráficos a los del cliente y las armas a las de `armas.dat`.
    pub fn sumar(&self, graficos: &mut Graficos, armas: &mut Vec<[i32; 4]>) {
        let tope = self.graficos.last().map_or(0, |g| g.grh as usize + 1);
        if graficos.grh.len() < tope {
            graficos.grh.resize(tope, None);
        }
        for g in self.graficos.iter().filter(|g| !g.es_animacion()) {
            graficos.grh[g.grh as usize] = Some(GrhData {
                frames: vec![g.grh as u16],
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
                Some(GrhData { frames: g.cuadros.iter().map(|&c| c as u16).collect(), ancho, alto, ..Default::default() });
        }
        for (&n, dirs) in &self.armas {
            if armas.len() <= n as usize {
                armas.resize(n as usize + 1, [0; 4]);
            }
            armas[n as usize] = *dirs;
        }
    }
}

/// Copia la lista y sus imágenes a la carpeta del cliente que se publica. Devuelve cuántos gráficos hay.
pub fn aplicar(cliente: &Path, nuevos: &Path) -> Result<usize, String> {
    let Ok(b) = std::fs::read(nuevos.join(LISTA)) else { return Ok(0) };
    let a = leer(&vb6compat::encoding::decode_text_file(&b))?;
    let dir = crate::buscar(cliente, "Graficos");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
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
    let p = crate::buscar(cliente, EN_EL_CLIENTE);
    std::fs::write(&p, b).map_err(|e| format!("{}: {e}", p.display()))?;
    Ok(a.graficos.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BIEN: &str = "; comentario\r\n40001=40000,0,0,40,52,0 ; a\r\n40002=40000,40,0,40,52,0 ; b\r\n\
                        40003=anim,1,40001,40002 ; a caminar\r\narma 1001=40003,40003,40003,40001 ; Filo\r\nbrillo 1001=2,7FB4FF ; Filo\r\nbrillo 82=3,FFA030\r\n";

    #[test]
    fn se_suman_a_los_del_cliente() {
        let a = leer(BIEN).unwrap();
        assert_eq!(a.brillos[&1001], Brillo { nivel: 2, rgb: [0x7F, 0xB4, 0xFF] });
        assert_eq!(a.brillos[&82].nivel, 3);
        let (mut g, mut armas) = (Graficos { grh: vec![None; 11], minimapa: vec![] }, vec![[0; 4], [1, 2, 3, 4]]);
        a.sumar(&mut g, &mut armas);
        assert_eq!((armas.len(), armas[1], armas[1001]), (1002, [1, 2, 3, 4], [40003, 40003, 40003, 40001]));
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
            ("brillo 82=4,FFFFFF\n", "no se entiende"),
            ("brillo 82=1,FFF\n", "no se entiende"),
        ] {
            let e = leer(mal).unwrap_err();
            assert!(e.contains(dice), "{mal}: {e}");
        }
    }

    /// La lista del repositorio, entera, y sus imágenes: BMP de 8 bits que se pueden leer y donde entra cada cuadro.
    #[test]
    fn la_del_repositorio() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../cliente-editado");
        let a = leer(&vb6compat::encoding::decode_text_file(&std::fs::read(dir.join(LISTA)).unwrap())).unwrap();
        assert!(a.armas.len() >= 128 && a.armas.keys().all(|n| a.brillos.contains_key(n)));
        let mut medidas = HashMap::new();
        for g in a.graficos.iter().filter(|g| !g.es_animacion()) {
            let (w, h) = *medidas.entry(g.archivo).or_insert_with(|| {
                let b = std::fs::read(dir.join(format!("Graficos/{}.bmp", g.archivo))).unwrap();
                let i = crate::imagen::decodificar(&b).unwrap();
                (i.ancho as i32, i.alto as i32)
            });
            assert!(g.x + g.ancho <= w && g.y + g.alto <= h, "{}", g.linea());
        }
    }
}
