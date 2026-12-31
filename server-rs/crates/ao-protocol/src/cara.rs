//! D-553: la cara propia de un personaje, hecha con una foto. Lo que comparten la herramienta que la
//! dibuja (`tools/foto_personaje.py`), el servidor y el cliente nuevo.
//!
//! Un archivo `.cara` tiene `CARA1`, la cabeza (16×16 en las cuatro direcciones: norte, este, sur y
//! oeste) y el retrato (96×96). Cada dibujo son la cantidad de colores (byte), los colores (r, g, b) y
//! un byte por píxel: 0 es transparente y `n` es el color `n`. Sin retrato, sólo un 0. Así ni el
//! servidor ni el cliente abren una imagen que mandó otro: se mira que el tamaño dé justo y listo.
//!
//! Comandos ([`crate::PaqueteExtraCliente::Comando`]):
//!
//! * `CARA PEDIR <id> <parte>`: el dibujo ([`crate::PaqueteExtra::CaraDibujo`]).
//! * `CARA USAR SI|NO`: ponerse o sacarse la propia.
//! * `CARA SUBIR <i> <n> <hexadecimal>` y `CARA PONER <nombre>`: el staff la manda en pedazos y la pone.
//! * `CARA PENDIENTES`: las que se compraron y faltan hacer (staff). `SACARCARA <nombre> <motivo>`.
//! * Los de la foto del jugador están en [`crate::foto`].

/// Lado de cada una de las cuatro cabezas y del retrato.
pub const LADO_CABEZA: usize = 16;
pub const LADO_RETRATO: usize = 96;
/// Partes de una cara.
pub const CABEZA: u8 = 0;
pub const RETRATO: u8 = 1;
/// Bytes de cada pedazo de `CARA SUBIR`, y cuántos puede haber. El servidor lee de a 8192 y su cola es de
/// 10240 (`wskapiAO.bas`): con lo que quede sin leer de un paquete más largo que 2048, la lectura siguiente
/// no entra y se pierde entera.
pub const PEDAZO: usize = 1000;
pub const MAX_PEDAZOS: usize = 12;

const MARCA: &[u8; 5] = b"CARA1";
/// Píxeles pintados que tiene que haber en cada dirección: una cara no puede ser invisible.
const PINTADOS: usize = 60;
const ROTO: &str = "El archivo no es una cara o está cortado.";

/// Píxeles de una parte.
pub fn pixeles(parte: u8) -> usize {
    match parte {
        CABEZA => 4 * LADO_CABEZA * LADO_CABEZA,
        _ => LADO_RETRATO * LADO_RETRATO,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Dibujo {
    pub colores: Vec<[u8; 3]>,
    /// 0: transparente; `n`: `colores[n - 1]`.
    pub px: Vec<u8>,
}

impl Dibujo {
    /// Lee la parte `parte` del principio de `b`. Devuelve también lo que sobra.
    fn leer(parte: u8, b: &[u8]) -> Option<(Dibujo, &[u8])> {
        let (&n, b) = b.split_first()?;
        let (colores, b) = b.split_at_checked(n as usize * 3)?;
        let (px, b) = b.split_at_checked(if n == 0 { 0 } else { pixeles(parte) })?;
        let d = Dibujo { colores: colores.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect(), px: px.to_vec() };
        d.px.iter().all(|&p| p <= n).then_some((d, b))
    }

    /// Un dibujo solo, como viaja en [`crate::PaqueteExtra::CaraDibujo`]. `None` si no da justo o está vacío.
    pub fn de_bytes(parte: u8, b: &[u8]) -> Option<Dibujo> {
        Self::leer(parte, b).filter(|(d, sobra)| sobra.is_empty() && !d.px.is_empty()).map(|x| x.0)
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut b = vec![self.colores.len() as u8];
        b.extend(self.colores.iter().flatten());
        b.extend(&self.px);
        b
    }

    /// Para la placa de video.
    pub fn rgba(&self) -> Vec<u8> {
        let color = |&p: &u8| match p {
            0 => [0; 4],
            n => self.colores.get(n as usize - 1).map_or([0; 4], |c| [c[0], c[1], c[2], 255]),
        };
        self.px.iter().flat_map(color).collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cara {
    /// Las cuatro cabezas, una al lado de la otra: norte, este, sur y oeste.
    pub cabeza: Dibujo,
    pub retrato: Option<Dibujo>,
}

impl Cara {
    /// Lee un `.cara`. Tiene que dar justo, y la cabeza se tiene que ver desde los cuatro lados.
    pub fn de_bytes(b: &[u8]) -> Result<Cara, &'static str> {
        let b = b.strip_prefix(MARCA).ok_or(ROTO)?;
        let (cabeza, b) = Dibujo::leer(CABEZA, b).ok_or(ROTO)?;
        let (retrato, sobra) = Dibujo::leer(RETRATO, b).ok_or(ROTO)?;
        if !sobra.is_empty() {
            return Err(ROTO);
        }
        for lado in 0..4 {
            let suyo = |i: usize| i % (4 * LADO_CABEZA) / LADO_CABEZA == lado;
            if cabeza.px.iter().enumerate().filter(|&(i, &p)| p > 0 && suyo(i)).count() < PINTADOS {
                return Err("A la cabeza le falta una de las cuatro direcciones.");
            }
        }
        Ok(Cara { cabeza, retrato: Some(retrato).filter(|r| !r.px.is_empty()) })
    }

    pub fn bytes(&self) -> Vec<u8> {
        let mut b = MARCA.to_vec();
        b.extend(self.cabeza.bytes());
        b.extend(self.retrato.as_ref().map_or(vec![0], Dibujo::bytes));
        b
    }

    /// Los comandos con que el staff la manda y se la pone a `nombre`.
    pub fn comandos(&self, nombre: &str) -> Vec<String> {
        let mut v = en_pedazos("CARA SUBIR", &self.bytes());
        v.push(format!("CARA PONER {nombre}"));
        v
    }
}

/// `<comando> <i> <n> <hexadecimal>`, los que hagan falta para mandar `b`.
pub fn en_pedazos(comando: &str, b: &[u8]) -> Vec<String> {
    let n = b.len().div_ceil(PEDAZO);
    let hexa = |p: &[u8]| p.iter().map(|x| format!("{x:02x}")).collect::<String>();
    b.chunks(PEDAZO).enumerate().map(|(i, p)| format!("{comando} {i} {n} {}", hexa(p))).collect()
}

/// Un pedazo de los de [`en_pedazos`] (lo que sigue al comando), si son hasta `max`: cuál es, cuántos son
/// y los bytes.
pub fn pedazo(args: &str, max: usize) -> Option<(usize, usize, Vec<u8>)> {
    let mut a = args.split(' ');
    let (i, n): (usize, usize) = (a.next()?.parse().ok()?, a.next()?.parse().ok()?);
    let h = a.next()?.as_bytes();
    if a.next().is_some() || i >= n || n > max || h.is_empty() || h.len() > 2 * PEDAZO || h.len() % 2 != 0 {
        return None;
    }
    let digito = |c: u8| (c as char).to_digit(16).map(|d| d as u8);
    let b = h.chunks_exact(2).map(|p| Some(digito(p[0])? << 4 | digito(p[1])?)).collect::<Option<_>>()?;
    Some((i, n, b))
}

/// Una cara cualquiera, para las pruebas.
pub fn de_prueba(retrato: bool) -> Cara {
    let px = |n: usize| (0..n).map(|i| (i % 4) as u8).collect();
    let colores = vec![[200, 150, 120], [60, 40, 20], [250, 250, 250]];
    Cara {
        cabeza: Dibujo { colores: colores.clone(), px: px(pixeles(CABEZA)) },
        retrato: retrato.then(|| Dibujo { colores, px: px(pixeles(RETRATO)) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for retrato in [true, false] {
            let c = de_prueba(retrato);
            assert_eq!(Cara::de_bytes(&c.bytes()), Ok(c.clone()));
            // Como la manda el staff.
            let cmds = c.comandos("Ana Paz");
            let (nombre, partes) = cmds.split_last().unwrap();
            assert_eq!(nombre, "CARA PONER Ana Paz");
            let juntos: Vec<u8> = partes.iter().flat_map(|p| pedazo(p.strip_prefix("CARA SUBIR ").unwrap(), MAX_PEDAZOS).unwrap().2).collect();
            assert_eq!(juntos, c.bytes());
        }
        let d = de_prueba(true).cabeza;
        assert_eq!(Dibujo::de_bytes(CABEZA, &d.bytes()), Some(d.clone()));
        assert_eq!(Dibujo::de_bytes(RETRATO, &d.bytes()), None);
        assert_eq!(&d.rgba()[..8], &[0, 0, 0, 0, 200, 150, 120, 255]);
        // La más grande que se puede hacer entra en los pedazos.
        let lleno = |parte| Dibujo { colores: vec![[1; 3]; 255], px: vec![1; pixeles(parte)] };
        let c = Cara { cabeza: lleno(CABEZA), retrato: Some(lleno(RETRATO)) };
        let cmds = c.comandos("A");
        assert!(cmds.len() - 1 <= MAX_PEDAZOS);
        for texto in cmds {
            assert!(crate::PaqueteExtraCliente::Comando { texto }.bytes().len() <= crate::bytequeue::DATA_BUFFER - 8192);
        }
    }

    #[test]
    fn no_acepta_cualquier_cosa() {
        let bien = de_prueba(true).bytes();
        let mal = |b: &[u8]| Cara::de_bytes(b).is_err();
        assert!(mal(&[]) && mal(b"CARA1") && mal(b"\x89PNG....") && mal(&bien[..bien.len() - 1]));
        assert!(mal(&[&bien[..], &[0]].concat()));
        // Un color que no existe.
        let mut c = de_prueba(false);
        c.cabeza.px[5] = 9;
        assert!(mal(&c.bytes()));
        // Una dirección sin dibujar.
        let mut c = de_prueba(false);
        (0..c.cabeza.px.len()).filter(|i| i % 64 / 16 == 2).for_each(|i| c.cabeza.px[i] = 0);
        assert_eq!(Cara::de_bytes(&c.bytes()), Err("A la cabeza le falta una de las cuatro direcciones."));
        for x in ["", "0 1", "1 1 00", "0 13 00", "0 1 0", "0 1 zz", "0 1 00 00", "a b c"] {
            assert_eq!(pedazo(x, MAX_PEDAZOS), None, "{x}");
        }
        assert_eq!(pedazo("0 2 0aFF", 2), Some((0, 2, vec![10, 255])));
    }
}
