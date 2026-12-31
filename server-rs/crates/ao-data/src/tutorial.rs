//! `Dat/Tutorial.dat`: el tutorial guiado (D-562). No existe en el VB6. El formato está explicado en el archivo.

use crate::paths::DataPaths;
use vb6compat::ini::ProfileFile;

pub const ARCHIVO_TUTORIAL: &str = "Dat/Tutorial.dat";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Comprar,
    Equipar,
    Mision,
    Newbie,
    Matar,
    Pocion,
    Habilidades,
    Boveda,
    Mapa,
    /// D-618: sacar `cantidad` de `objeto` trabajando con `herramienta`.
    Juntar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paso {
    pub tipo: Tipo,
    pub titulo: String,
    pub texto: String,
    pub cerca: String,
    pub magia: String,
    /// Lo reemplaza para el que tiene un arco en la mano.
    pub arco: String,
    pub nivel: u8,
    pub cantidad: i16,
    pub npcs: Vec<i16>,
    pub mapas: Vec<i16>,
    /// Sólo en [`Tipo::Juntar`]: qué juntar, con qué y lo que se lee mientras no tiene la herramienta.
    pub objeto: i16,
    pub herramienta: i16,
    pub sin_herramienta: String,
    pub oro: i32,
    pub exp: i32,
    /// (objeto, cantidad).
    pub objs: Vec<(i16, i16)>,
}

#[derive(Debug, Clone, Default)]
pub struct Tutorial {
    pub pasos: Vec<Paso>,
    /// Los primeros son el tutorial; los demás, tareas que aparecen por nivel.
    pub basicos: usize,
    pub bienvenida: String,
    pub listo: String,
    pub muerto: String,
    /// Cuando no hay por dónde ir caminando.
    pub sin_camino: String,
    pub problemas: Vec<String>,
}

fn sin_comentario(v: &str) -> &str {
    v.split('\'').next().unwrap_or("").trim()
}

/// Sin el archivo no hay tutorial. Con un paso mal escrito tampoco: se avisa en `problemas`.
pub fn load_tutorial(paths: &DataPaths) -> Tutorial {
    let p = paths.data(ARCHIVO_TUTORIAL);
    if p.exists() {
        load_tutorial_from(&ProfileFile::load(&p))
    } else {
        Tutorial::default()
    }
}

pub fn load_tutorial_from(f: &ProfileFile) -> Tutorial {
    let texto = |s: &str, k: &str| f.get(s, k).trim().to_string();
    let mut t = Tutorial { bienvenida: texto("INIT", "Bienvenida"), listo: texto("INIT", "Listo"), muerto: texto("INIT", "Muerto"), sin_camino: texto("INIT", "SinCamino"), ..Default::default() };
    let mut problemas = Vec::new();
    let mut entero = |s: &str, k: &str, max: i64| -> i64 {
        let v = f.get(s, k);
        match sin_comentario(&v) {
            "" => 0,
            v => v.parse().ok().filter(|n| (0..=max).contains(n)).unwrap_or_else(|| {
                problemas.push(format!("[{s}] {k}={v}: tiene que ser un número entre 0 y {max}"));
                0
            }),
        }
    };
    let n = entero("INIT", "NumPasos", 200);
    t.basicos = entero("INIT", "Basicos", n) as usize;
    for i in 1..=n {
        let s = format!("PASO{i}");
        let mut p = Paso {
            tipo: Tipo::Matar,
            titulo: texto(&s, "Titulo"),
            texto: texto(&s, "Texto"),
            cerca: texto(&s, "TextoCerca"),
            magia: texto(&s, "TextoMagia"),
            arco: texto(&s, "TextoArco"),
            nivel: entero(&s, "Nivel", 60) as u8,
            cantidad: entero(&s, "Cantidad", 1000) as i16,
            npcs: vec![],
            mapas: vec![],
            objeto: entero(&s, "Objeto", 10_000) as i16,
            herramienta: entero(&s, "Herramienta", 10_000) as i16,
            sin_herramienta: texto(&s, "TextoHerramienta"),
            oro: entero(&s, "Oro", 1_000_000) as i32,
            exp: entero(&s, "Exp", 10_000_000) as i32,
            objs: vec![],
        };
        t.pasos.push(p.clone());
        let tipo = texto(&s, "Tipo").to_uppercase();
        p.tipo = match sin_comentario(&tipo) {
            "COMPRAR" => Tipo::Comprar,
            "EQUIPAR" => Tipo::Equipar,
            "MISION" => Tipo::Mision,
            "NEWBIE" => Tipo::Newbie,
            "MATAR" => Tipo::Matar,
            "POCION" => Tipo::Pocion,
            "HABILIDADES" => Tipo::Habilidades,
            "BOVEDA" => Tipo::Boveda,
            "MAPA" => Tipo::Mapa,
            "JUNTAR" => Tipo::Juntar,
            otro => {
                t.problemas.push(format!("[{s}] Tipo={otro}: no existe"));
                continue;
            }
        };
        for (k, v) in [("Npcs", &mut p.npcs), ("Mapas", &mut p.mapas)] {
            let l = f.get(&s, k);
            for x in sin_comentario(&l).split(['-', ',', ' ']).filter(|x| !x.is_empty()) {
                match x.parse() {
                    Ok(x) if x > 0 => v.push(x),
                    _ => t.problemas.push(format!("[{s}] {k}={l}: números separados con guiones")),
                }
            }
        }
        for k in ["Obj1", "Obj2", "Obj3"] {
            let l = f.get(&s, k);
            let l = sin_comentario(&l);
            if l.is_empty() {
                continue;
            }
            match l.split_once('-').and_then(|(o, c)| Some((o.trim().parse().ok()?, c.trim().parse().ok()?))) {
                Some((o, c)) if o > 0 && c > 0 => p.objs.push((o, c)),
                _ => t.problemas.push(format!("[{s}] {k}={l}: tiene que ser objeto-cantidad")),
            }
        }
        if p.titulo.is_empty() || p.texto.is_empty() {
            t.problemas.push(format!("[{s}]: falta Titulo o Texto"));
        }
        if p.tipo == Tipo::Juntar && (p.objeto == 0 || p.herramienta == 0 || p.sin_herramienta.is_empty()) {
            t.problemas.push(format!("[{s}]: falta Objeto, Herramienta o TextoHerramienta"));
        }
        if matches!(p.tipo, Tipo::Matar | Tipo::Habilidades | Tipo::Juntar) && p.cantidad == 0 {
            t.problemas.push(format!("[{s}]: falta Cantidad"));
        }
        if p.tipo == Tipo::Mapa && p.mapas.is_empty() {
            t.problemas.push(format!("[{s}]: falta Mapas"));
        }
        if let Some(u) = t.pasos.last_mut() {
            *u = p;
        }
    }
    t.problemas.append(&mut problemas);
    if n > 0 && [&t.bienvenida, &t.listo, &t.muerto, &t.sin_camino].iter().any(|x| x.is_empty()) {
        t.problemas.push("[INIT]: falta Bienvenida, Listo, Muerto o SinCamino".into());
    }
    t
}

impl Tutorial {
    /// Agrega a `problemas` lo que no existe. Con alguno, no hay tutorial.
    pub fn revisar(&mut self, existe_npc: impl Fn(i16) -> bool, existe_obj: impl Fn(i16) -> bool, mapas: i16) {
        for (i, p) in self.pasos.iter().enumerate() {
            let s = format!("[PASO{}]", i + 1);
            self.problemas.extend(p.npcs.iter().filter(|n| !existe_npc(**n)).map(|n| format!("{s}: no existe el NPC {n}")));
            self.problemas.extend(p.objs.iter().filter(|o| !existe_obj(o.0)).map(|o| format!("{s}: no existe el objeto {}", o.0)));
            let sueltos = [p.objeto, p.herramienta];
            self.problemas.extend(sueltos.iter().filter(|o| **o > 0 && !existe_obj(**o)).map(|o| format!("{s}: no existe el objeto {o}")));
            self.problemas.extend(p.mapas.iter().filter(|m| **m > mapas).map(|m| format!("{s}: no existe el mapa {m}")));
        }
        if !self.problemas.is_empty() {
            self.pasos.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_el_formato() {
        let init = "[INIT]\nNumPasos=2\nBasicos=1\nBienvenida=Hola\nListo=Ya\nMuerto=Uy\nSinCamino=No\n";
        let t = format!("{init}[PASO1]\nTipo=matar\nTitulo=A\nTexto=B\nCantidad=5 ' cinco\nNpcs=501-500\nOro=3\nObj1=38-20\n[PASO2]\nTipo=MAPA\nNivel=8\nTitulo=C\nTexto=D\nMapas=50,33\n");
        let mut t = load_tutorial_from(&ProfileFile::parse(&t));
        assert_eq!((t.pasos.len(), t.basicos), (2, 1));
        let p = &t.pasos[0];
        assert_eq!((p.tipo, p.cantidad, p.oro, &p.npcs[..], &p.objs[..]), (Tipo::Matar, 5, 3, &[501, 500][..], &[(38, 20)][..]));
        assert_eq!((t.pasos[1].nivel, &t.pasos[1].mapas[..]), (8, &[50, 33][..]));
        assert!(t.problemas.is_empty(), "{:?}", t.problemas);
        t.revisar(|n| n != 500, |_| true, 40);
        assert!(t.problemas.len() == 2 && t.pasos.is_empty(), "{:?}", t.problemas);
        let mal = load_tutorial_from(&ProfileFile::parse(&format!("{init}[PASO1]\nTipo=NADA\n[PASO2]\nTipo=MAPA\nTitulo=x\nTexto=y\nOro=-3\n")));
        assert_eq!(mal.problemas.len(), 3, "{:?}", mal.problemas);
    }
}
