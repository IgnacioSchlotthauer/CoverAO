//! Índices que usa el motor del cliente para dibujar, con el formato de
//! `Cliente/Codigo/Modules/modLoadData.bas`:
//!
//! * `Init/graficos.ind` → [`Graficos`] (`LoadGrhData`), con `minimap.dat` (colores del minimapa);
//! * `Init/personajes.ind` → [`Cuerpo`] (`CargarCuerpos`);
//! * `Init/cabezas.ind` y `Init/Cascos.ind` → [`Cabeza`] (`CargarCabezas`, `CargarCascos`);
//! * `Init/fxs.ind` → [`Fx`] (`CargarFxs`);
//! * `Init/armas.dat` y `Init/escudos.dat` → `[grh; 4]` (`CargarAnimArmas`, `CargarAnimEscudos`);
//! * `Init/particulas.ini` → [`Stream`] (`CargarParticulas`).
//!
//! Las direcciones van en el orden del juego: 1 norte, 2 este, 3 sur, 4 oeste (índices 0..4).

use crate::recursos::{leer_ind, secciones_ini};

/// `CANT_GRH_INDEX`.
pub const CANT_GRH_INDEX: usize = 40000;

/// Un gráfico de `graficos.ind` ya resuelto.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GrhData {
    /// Cuadros (números de gráfico). Para un gráfico simple, `[self]`.
    pub frames: Vec<u16>,
    /// `Graficos/<archivo>.bmp` (0 si es animación).
    pub archivo: u32,
    pub sx: u16,
    pub sy: u16,
    /// Tamaño en píxeles (en una animación, el del primer cuadro).
    pub ancho: u16,
    pub alto: u16,
}

impl GrhData {
    /// `TileWidth` (`pixelWidth / 32`).
    pub fn tile_ancho(&self) -> f32 {
        self.ancho as f32 / 32.0
    }
    /// `TileHeight`.
    pub fn tile_alto(&self) -> f32 {
        self.alto as f32 / 32.0
    }
    pub fn es_animacion(&self) -> bool {
        self.frames.len() > 1
    }
}

/// Todos los gráficos, indexados por número.
#[derive(Debug, Clone, Default)]
pub struct Graficos {
    pub grh: Vec<Option<GrhData>>,
    /// Color del minimapa de cada gráfico (`minimap.dat`, `Long` BGR de VB6).
    pub minimapa: Vec<u32>,
}

fn i16_en(b: &[u8], p: usize) -> Option<i16> {
    Some(i16::from_le_bytes([*b.get(p)?, *b.get(p + 1)?]))
}

impl Graficos {
    /// `LoadGrhData`. Los registros inválidos (que en el VB6 cortan la carga con un error) se
    /// saltean: acá se corta la lectura en el primer registro roto y se conserva lo anterior.
    pub fn leer(b: &[u8]) -> Self {
        let mut grh: Vec<Option<GrhData>> = vec![None; CANT_GRH_INDEX + 1];
        let mut p = 10;
        while let Some(g) = i16_en(b, p) {
            p += 2;
            if g <= 0 {
                break;
            }
            let Some(nf) = i16_en(b, p) else { break };
            p += 2;
            if nf <= 0 {
                break;
            }
            let gi = g as usize;
            if nf > 1 {
                let mut frames = Vec::with_capacity(nf as usize);
                for _ in 0..nf {
                    let Some(x) = i16_en(b, p) else { break };
                    frames.push(x.max(0) as u16);
                    p += 2;
                }
                p += 2; // velocidad: el cliente la ignora
                if gi < grh.len() {
                    grh[gi] = Some(GrhData {
                        frames,
                        ..Default::default()
                    });
                }
            } else {
                let mut d = [0i16; 5];
                for x in d.iter_mut() {
                    *x = i16_en(b, p).unwrap_or(0);
                    p += 2;
                }
                if gi < grh.len() {
                    grh[gi] = Some(GrhData {
                        frames: vec![g as u16],
                        archivo: d[0].max(0) as u32,
                        sx: d[1].max(0) as u16,
                        sy: d[2].max(0) as u16,
                        ancho: d[3].max(0) as u16,
                        alto: d[4].max(0) as u16,
                    });
                }
            }
        }
        // Las animaciones toman el tamaño de su primer cuadro.
        for i in 0..grh.len() {
            let primero = match &grh[i] {
                Some(g) if g.es_animacion() => g.frames[0] as usize,
                _ => continue,
            };
            let (w, h) = grh
                .get(primero)
                .and_then(|x| x.as_ref())
                .map(|f| (f.ancho, f.alto))
                .unwrap_or((0, 0));
            if let Some(g) = grh[i].as_mut() {
                g.ancho = w;
                g.alto = h;
            }
        }
        Graficos {
            grh,
            minimapa: Vec::new(),
        }
    }

    /// `minimap.dat`: un `Long` por cada gráfico existente, en orden.
    pub fn leer_minimapa(&mut self, b: &[u8]) {
        let mut out = vec![0u32; self.grh.len()];
        let mut p = 0;
        for (i, g) in self.grh.iter().enumerate().skip(1) {
            if g.is_none() {
                continue;
            }
            if p + 4 > b.len() {
                break;
            }
            out[i] = u32::from_le_bytes([b[p], b[p + 1], b[p + 2], b[p + 3]]);
            p += 4;
        }
        self.minimapa = out;
    }

    pub fn get(&self, i: i32) -> Option<&GrhData> {
        if i <= 0 {
            return None;
        }
        self.grh.get(crate::tinte::partir(i).0 as usize).and_then(|g| g.as_ref())
    }

    /// Cuadro `n` (desde 0) de un gráfico, ya resuelto a un gráfico simple.
    pub fn cuadro(&self, i: i32, n: usize) -> Option<&GrhData> {
        let g = self.get(i)?;
        let f = *g.frames.get(n.min(g.frames.len().saturating_sub(1)))?;
        let c = self.get(f as i32)?;
        if c.archivo == 0 {
            None
        } else {
            Some(c)
        }
    }

    pub fn cantidad(&self) -> usize {
        self.grh.iter().filter(|g| g.is_some()).count()
    }
}

/// Un cuerpo de `personajes.ind`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cuerpo {
    /// Gráfico de caminar por dirección (norte, este, sur, oeste).
    pub caminar: [i32; 4],
    pub cabeza_x: i16,
    pub cabeza_y: i16,
}

/// `CargarCuerpos`. Índice 0 vacío.
pub fn leer_cuerpos(b: &[u8]) -> Vec<Cuerpo> {
    leer_ind(b, 6)
        .into_iter()
        .map(|r| {
            if r.len() < 6 || r[0] == 0 {
                return Cuerpo::default();
            }
            Cuerpo {
                caminar: [r[0], r[1], r[2], r[3]].map(i32::from),
                cabeza_x: r[4],
                cabeza_y: r[5],
            }
        })
        .collect()
}

/// Una cabeza o un casco: gráfico por dirección.
pub type Cabeza = [i16; 4];

/// `CargarCabezas` / `CargarCascos`. Índice 0 vacío.
pub fn leer_cabezas(b: &[u8]) -> Vec<Cabeza> {
    leer_ind(b, 4)
        .into_iter()
        .map(|r| {
            if r.len() < 4 || r[0] == 0 {
                [0; 4]
            } else {
                [r[0], r[1], r[2], r[3]]
            }
        })
        .collect()
}

/// Un efecto de `fxs.ind`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fx {
    pub animacion: i16,
    pub offset_x: i16,
    pub offset_y: i16,
}

/// `CargarFxs`. Índice 0 vacío.
pub fn leer_fxs(b: &[u8]) -> Vec<Fx> {
    leer_ind(b, 3)
        .into_iter()
        .map(|r| {
            if r.len() < 3 {
                Fx::default()
            } else {
                Fx {
                    animacion: r[0],
                    offset_x: r[1],
                    offset_y: r[2],
                }
            }
        })
        .collect()
}

/// `Val()` de VB6: el número al principio del texto (`"4719 'norte"` ⇒ 4719, `" .5"` ⇒ 0.5).
pub fn val(s: &str) -> f64 {
    let s = s.trim_start();
    let mut fin = 0;
    let mut punto = false;
    for (i, c) in s.char_indices() {
        if c.is_ascii_digit() || (i == 0 && (c == '-' || c == '+')) || (c == '.' && !punto) {
            punto |= c == '.';
            fin = i + c.len_utf8();
        } else if c == ' ' {
            continue;
        } else {
            break;
        }
    }
    s[..fin].replace(' ', "").parse().unwrap_or(0.0)
}

fn valor<'a>(claves: &'a [(String, String)], k: &str) -> &'a str {
    claves
        .iter()
        .find(|(kk, _)| kk.eq_ignore_ascii_case(k))
        .map(|(_, v)| v.as_str())
        .unwrap_or("")
}

fn num_seccion(s: &str, prefijo: &str) -> Option<usize> {
    if s.len() > prefijo.len() && s[..prefijo.len()].eq_ignore_ascii_case(prefijo) {
        s[prefijo.len()..].trim().parse().ok()
    } else {
        None
    }
}

/// `CargarAnimArmas` (`prefijo = "ARMA"`, `total = "NumArmas"`) y `CargarAnimEscudos`
/// (`"ESC"`, `"NumEscudos"`). Índice 0 vacío; las secciones que faltan quedan en cero (como el
/// `On Error Resume Next` del VB6).
pub fn leer_anims_dat(texto: &str, prefijo: &str, total: &str) -> Vec<[i16; 4]> {
    let secs = secciones_ini(texto);
    let n = secs
        .iter()
        .find(|(s, _)| s.eq_ignore_ascii_case("INIT"))
        .map(|(_, k)| val(valor(k, total)) as usize)
        .unwrap_or(0);
    let mut out = vec![[0i16; 4]; n + 1];
    for (s, k) in &secs {
        let Some(i) = num_seccion(s, prefijo) else {
            continue;
        };
        if i == 0 || i > n {
            continue;
        }
        for (d, v) in out[i].iter_mut().enumerate() {
            *v = val(valor(k, &format!("Dir{}", d + 1))) as i16;
        }
    }
    out
}

/// Un tipo de partícula de `particulas.ini` (`Stream`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stream {
    pub nombre: String,
    pub num_particulas: i32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub angulo: i32,
    pub vecx1: i32,
    pub vecx2: i32,
    pub vecy1: i32,
    pub vecy2: i32,
    pub life1: i32,
    pub life2: i32,
    pub friction: i32,
    pub spin: bool,
    pub spin_speed_l: f32,
    pub spin_speed_h: f32,
    pub alpha_blend: bool,
    pub gravity: bool,
    pub grav_strength: i32,
    pub bounce_strength: i32,
    pub x_move: bool,
    pub y_move: bool,
    pub move_x1: i32,
    pub move_x2: i32,
    pub move_y1: i32,
    pub move_y2: i32,
    pub life_counter: i32,
    pub speed: f32,
    pub resize: bool,
    pub rx: i32,
    pub ry: i32,
    pub grh_list: Vec<i32>,
    /// `ColorSet1..4` (r, g, b).
    pub colores: [[u8; 3]; 4],
}

/// `CargarParticulas`. Índice 0 vacío.
pub fn leer_streams(texto: &str) -> Vec<Stream> {
    let secs = secciones_ini(texto);
    let total = secs
        .iter()
        .find(|(s, _)| s.eq_ignore_ascii_case("INIT"))
        .map(|(_, k)| val(valor(k, "Total")) as usize)
        .unwrap_or(0);
    let mut out = vec![Stream::default(); total + 1];
    for (s, k) in &secs {
        let Ok(i) = s.trim().parse::<usize>() else {
            continue;
        };
        if i == 0 || i > total {
            continue;
        }
        let n = |c: &str| val(valor(k, c)) as i32;
        let f = |c: &str| val(valor(k, c)) as f32;
        let b = |c: &str| val(valor(k, c)) != 0.0;
        let num_grhs = n("NumGrhs").max(0) as usize;
        let grh_list: Vec<i32> = valor(k, "Grh_List")
            .split(',')
            .map(|x| val(x) as i32)
            .filter(|&x| x > 0)
            .take(num_grhs.max(1))
            .collect();
        let mut colores = [[0u8; 3]; 4];
        for (c, col) in colores.iter_mut().enumerate() {
            let t = valor(k, &format!("ColorSet{}", c + 1));
            for (j, parte) in t.split(',').take(3).enumerate() {
                col[j] = val(parte).clamp(0.0, 255.0) as u8;
            }
        }
        out[i] = Stream {
            nombre: valor(k, "Name").to_string(),
            num_particulas: n("NumOfParticles"),
            x1: n("X1"),
            y1: n("Y1"),
            x2: n("X2"),
            y2: n("Y2"),
            angulo: n("Angle"),
            vecx1: n("VecX1"),
            vecx2: n("VecX2"),
            vecy1: n("VecY1"),
            vecy2: n("VecY2"),
            life1: n("Life1"),
            life2: n("Life2"),
            friction: n("Friction"),
            spin: b("Spin"),
            spin_speed_l: f("Spin_SpeedL"),
            spin_speed_h: f("Spin_SpeedH"),
            alpha_blend: b("AlphaBlend"),
            gravity: b("Gravity"),
            grav_strength: n("Grav_Strength"),
            bounce_strength: n("Bounce_Strength"),
            x_move: b("XMove"),
            y_move: b("YMove"),
            move_x1: n("move_x1"),
            move_x2: n("move_x2"),
            move_y1: n("move_y1"),
            move_y2: n("move_y2"),
            life_counter: n("life_counter"),
            speed: f("Speed"),
            resize: n("resize") == -1,
            rx: n("rx"),
            ry: n("ry"),
            grh_list,
            colores,
        };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn init() -> Option<PathBuf> {
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../Cliente/Init");
        if p.is_dir() {
            Some(p)
        } else {
            eprintln!("se omite: no está Cliente/Init");
            None
        }
    }

    #[test]
    fn val_como_vb6() {
        assert_eq!(val("4719 'norte"), 4719.0);
        assert_eq!(val(" .5"), 0.5);
        assert_eq!(val("-20"), -20.0);
        assert_eq!(val("abc"), 0.0);
        assert_eq!(val(""), 0.0);
    }

    #[test]
    fn graficos_reales() {
        let Some(d) = init() else { return };
        let mut g = Graficos::leer(&std::fs::read(d.join("graficos.ind")).unwrap());
        assert_eq!(g.cantidad(), 25538);
        let g1 = g.get(1).unwrap();
        assert_eq!((g1.archivo, g1.sx, g1.sy, g1.ancho, g1.alto), (1, 64, 0, 32, 32));
        // Una animación toma el tamaño de su primer cuadro.
        let anim = g.grh.iter().flatten().find(|x| x.es_animacion()).unwrap().clone();
        let f0 = g.get(anim.frames[0] as i32).unwrap();
        assert_eq!((anim.ancho, anim.alto), (f0.ancho, f0.alto));
        g.leer_minimapa(&std::fs::read(crate::buscar(&d, "minimap.dat")).unwrap());
        assert!(g.minimapa.iter().any(|&c| c != 0));
    }

    #[test]
    fn personajes_reales() {
        let Some(d) = init() else { return };
        let c = leer_cuerpos(&std::fs::read(d.join("personajes.ind")).unwrap());
        assert_eq!(c.len(), 483);
        assert!(c[1].caminar[0] > 0);
        let h = leer_cabezas(&std::fs::read(d.join("cabezas.ind")).unwrap());
        assert_eq!(h.len(), 623);
        let k = leer_cabezas(&std::fs::read(crate::buscar(&d, "cascos.ind")).unwrap());
        assert!(k.len() > 1);
        let fx = leer_fxs(&std::fs::read(d.join("fxs.ind")).unwrap());
        assert!(fx.len() > 1 && fx[1].animacion > 0);
        let a = leer_anims_dat(
            &crate::recursos::leer_texto(&d.join("armas.dat")),
            "ARMA",
            "NumArmas",
        );
        assert_eq!(a.len(), 33);
        assert_eq!(a[1], [4719, 4721, 4718, 4720]);
        assert_eq!(a[8][3], 14322, "DIr4 sin distinguir mayúsculas");
        let e = leer_anims_dat(
            &crate::recursos::leer_texto(&d.join("escudos.dat")),
            "ESC",
            "NumEscudos",
        );
        assert!(e.len() > 1);
        let s = leer_streams(&crate::recursos::leer_texto(&d.join("particulas.ini")));
        assert_eq!(s.len(), 123);
        assert_eq!(s[1].nombre, "Fountain");
        assert_eq!(s[1].grh_list, vec![20022]);
        assert_eq!(s[1].speed, 0.5);
        assert!(s[1].resize);
        assert_eq!(s[1].colores[1], [255, 171, 168]);
    }
}
