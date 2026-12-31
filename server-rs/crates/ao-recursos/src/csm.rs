//! Lectura y escritura de mapas `.csm` (formato "Sinuhe"), el mismo en el cliente y en el
//! servidor. Ver `docs-migracion/FORMATOS.md` §2 y `SwitchMap` (Cliente/Codigo/Modules/General.bas).
//!
//! A diferencia de `ao-data::maps::CsmFile` (que replica la carga del VB6), acá el objetivo es
//! poder **re-escribir el archivo byte a byte**: se guardan las secciones como listas en el orden
//! del archivo, los textos de ancho fijo sin recortar y los bytes sobrantes del final.

use encoding_rs::WINDOWS_1252;
use serde::{Deserialize, Serialize};

/// Ancho de los `String * N` de `tMapDat`.
const ANCHO_NOMBRE: usize = 64;
const ANCHO_RESTRINGIR: usize = 4;
const ANCHO_16: usize = 16;
const ANCHO_EXTRA3: usize = 32;

/// `tMapDat` (182 bytes): propiedades del mapa guardadas en el `.csm`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct InfoMapa {
    /// `map_name` (64): nombre visible del mapa.
    pub nombre: String,
    /// `battle_mode`.
    pub battle_mode: u8,
    /// `backup_mode` (⇒ `MapInfo.BackUp` en el servidor).
    pub backup_mode: u8,
    /// `restrict_mode` (4), p.ej. `"No  "`, `"Newb"`, `"Armd"`.
    pub restringir: String,
    /// `music_number` (16): número de MIDI (el servidor usa lo anterior al primer `-`).
    pub musica: String,
    /// `zone` (16), p.ej. `"CIUDAD"`, `"CAMPO"`, `"DUNGEON"`.
    pub zona: String,
    /// `terrain` (16), p.ej. `"BOSQUE"`, `"NIEVE"`, `"DESIERTO"`.
    pub terreno: String,
    /// `ambient` (16).
    pub ambiente: String,
    /// `base_light`: color de la luz base (0 = la del día).
    pub luz_base: i32,
    /// `letter_grh`.
    pub letter_grh: i32,
    /// `extra1` (⇒ `MapInfo.Seguro`: 1 = mapa seguro).
    pub extra1: i32,
    /// `extra2`.
    pub extra2: i32,
    /// `extra3` (32).
    pub extra3: String,
}

/// Contenido completo de un `.csm`.
///
/// Las coordenadas van de 1 a 100. Las listas conservan el orden del archivo para que guardar sin
/// cambios dé los mismos bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mapa {
    /// `tMapSize`: `[XMax, XMin, YMax, YMin]` (siempre 100, 1, 100, 1).
    pub tam: [i16; 4],
    pub info: InfoMapa,
    /// Capa 1 (piso): `L1(XMin..XMax, YMin..YMax)`, índice `(y-YMin)*ancho + (x-XMin)`.
    pub l1: Vec<i32>,
    /// `(x, y)` bloqueados.
    pub bloqueos: Vec<(i16, i16)>,
    /// Capas 2, 3 y 4: `(x, y, grh)`.
    pub capas: [Vec<(i16, i16, i32)>; 3],
    /// `(x, y, trigger)`.
    pub triggers: Vec<(i16, i16, i16)>,
    /// `(x, y, partícula)` (números de `Init/particulas.ini`).
    pub particulas: Vec<(i16, i16, i32)>,
    /// `(x, y, color, rango)`.
    pub luces: Vec<(i16, i16, i32, u8)>,
    /// `(x, y, objeto, cantidad)`.
    pub objetos: Vec<(i16, i16, i16, i16)>,
    /// `(x, y, número de NPC)`.
    pub npcs: Vec<(i16, i16, i16)>,
    /// Salidas/teleports: `(x, y, mapa destino, x destino, y destino)`.
    pub salidas: Vec<(i16, i16, i16, i16, i16)>,
    /// Bytes que sobran al final del archivo (basura de una escritura anterior más larga: el
    /// VB6 escribe con `Put` sin truncar). Ni el cliente ni el servidor los leen.
    #[serde(skip)]
    pub sobrante: Vec<u8>,
}

/// Error de lectura: el archivo está cortado o es inválido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorCsm(pub String);

impl std::fmt::Display for ErrorCsm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ErrorCsm {}

struct Lector<'a> {
    b: &'a [u8],
    p: usize,
}

impl Lector<'_> {
    fn tomar(&mut self, n: usize, que: &str) -> Result<&[u8], ErrorCsm> {
        if self.p + n > self.b.len() {
            return Err(ErrorCsm(format!(
                "el archivo está cortado: faltan bytes en {que} (posición {})",
                self.p
            )));
        }
        let s = &self.b[self.p..self.p + n];
        self.p += n;
        Ok(s)
    }
    fn u8(&mut self, q: &str) -> Result<u8, ErrorCsm> {
        Ok(self.tomar(1, q)?[0])
    }
    fn i16(&mut self, q: &str) -> Result<i16, ErrorCsm> {
        let s = self.tomar(2, q)?;
        Ok(i16::from_le_bytes([s[0], s[1]]))
    }
    fn i32(&mut self, q: &str) -> Result<i32, ErrorCsm> {
        let s = self.tomar(4, q)?;
        Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn texto(&mut self, n: usize, q: &str) -> Result<String, ErrorCsm> {
        Ok(decodificar(self.tomar(n, q)?))
    }
    fn lista<T>(
        &mut self,
        n: i32,
        q: &str,
        mut f: impl FnMut(&mut Self) -> Result<T, ErrorCsm>,
    ) -> Result<Vec<T>, ErrorCsm> {
        if n < 0 {
            return Err(ErrorCsm(format!("cantidad negativa en {q}: {n}")));
        }
        let mut v = Vec::with_capacity((n as usize).min(1 << 16));
        for _ in 0..n {
            v.push(f(self)?);
        }
        Ok(v)
    }
}

/// Windows-1252 → texto (los 256 bytes tienen carácter, así que es reversible).
pub fn decodificar(b: &[u8]) -> String {
    WINDOWS_1252.decode_without_bom_handling(b).0.into_owned()
}

/// Texto → Windows-1252 en un campo de ancho fijo: se completa con espacios (como `String * N`
/// de VB6) o se corta. Los caracteres que no existen en Windows-1252 pasan a `?`.
pub fn codificar_fijo(s: &str, ancho: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(ancho);
    let mut buf = [0u8; 4];
    for c in s.chars() {
        let (b, _, err) = WINDOWS_1252.encode(c.encode_utf8(&mut buf));
        if err || b.len() != 1 {
            out.push(b'?');
        } else {
            out.push(b[0]);
        }
    }
    out.resize(ancho, b' ');
    out
}

impl Mapa {
    /// Ancho (`XMax - XMin + 1`).
    pub fn ancho(&self) -> usize {
        (self.tam[0] as i32 - self.tam[1] as i32 + 1).max(0) as usize
    }
    /// Alto (`YMax - YMin + 1`).
    pub fn alto(&self) -> usize {
        (self.tam[2] as i32 - self.tam[3] as i32 + 1).max(0) as usize
    }

    /// Mapa vacío de 100×100 con todo el piso con `grh_piso` (0 = negro). (La página arma los
    /// mapas nuevos por su cuenta; esto se usa en las pruebas.)
    #[cfg(test)]
    pub fn vacio(nombre: &str, grh_piso: i32) -> Self {
        Mapa {
            tam: [100, 1, 100, 1],
            info: InfoMapa {
                nombre: nombre.to_string(),
                restringir: "No".into(),
                musica: "1".into(),
                zona: "CAMPO".into(),
                terreno: "BOSQUE".into(),
                ..Default::default()
            },
            l1: vec![grh_piso; 100 * 100],
            ..Default::default()
        }
    }

    /// Lee un `.csm`. Falla si el archivo está cortado (el cliente y el servidor VB6 leerían
    /// ceros pasado el final; acá se prefiere avisar).
    pub fn leer(b: &[u8]) -> Result<Self, ErrorCsm> {
        let mut r = Lector { b, p: 0 };
        let mut h = [0i32; 10];
        for v in h.iter_mut() {
            *v = r.i32("el encabezado")?;
        }
        let [nb, n2, n3, n4, nt, nl, np, nnpc, nobj, nte] = h;
        let tam = [
            r.i16("el tamaño")?,
            r.i16("el tamaño")?,
            r.i16("el tamaño")?,
            r.i16("el tamaño")?,
        ];
        let q = "las propiedades";
        let info = InfoMapa {
            nombre: r.texto(ANCHO_NOMBRE, q)?,
            battle_mode: r.u8(q)?,
            backup_mode: r.u8(q)?,
            restringir: r.texto(ANCHO_RESTRINGIR, q)?,
            musica: r.texto(ANCHO_16, q)?,
            zona: r.texto(ANCHO_16, q)?,
            terreno: r.texto(ANCHO_16, q)?,
            ambiente: r.texto(ANCHO_16, q)?,
            luz_base: r.i32(q)?,
            letter_grh: r.i32(q)?,
            extra1: r.i32(q)?,
            extra2: r.i32(q)?,
            extra3: r.texto(ANCHO_EXTRA3, q)?,
        };
        if tam[0] < tam[1] || tam[2] < tam[3] {
            return Err(ErrorCsm(format!("tamaño inválido: {tam:?}")));
        }
        let n1 = (tam[0] as i32 - tam[1] as i32 + 1) * (tam[2] as i32 - tam[3] as i32 + 1);
        let l1 = r.lista(n1, "la capa 1", |r| r.i32("la capa 1"))?;
        let bloqueos = r.lista(nb, "los bloqueos", |r| Ok((r.i16("")?, r.i16("")?)))?;
        let grh = |r: &mut Lector| Ok((r.i16("")?, r.i16("")?, r.i32("")?));
        let c2 = r.lista(n2, "la capa 2", grh)?;
        let c3 = r.lista(n3, "la capa 3", grh)?;
        let c4 = r.lista(n4, "la capa 4", grh)?;
        let triggers = r.lista(nt, "los triggers", |r| {
            Ok((r.i16("")?, r.i16("")?, r.i16("")?))
        })?;
        let particulas = r.lista(np, "las partículas", grh)?;
        let luces = r.lista(nl, "las luces", |r| {
            Ok((r.i16("")?, r.i16("")?, r.i32("")?, r.u8("")?))
        })?;
        let objetos = r.lista(nobj, "los objetos", |r| {
            Ok((r.i16("")?, r.i16("")?, r.i16("")?, r.i16("")?))
        })?;
        let npcs = r.lista(nnpc, "los NPCs", |r| Ok((r.i16("")?, r.i16("")?, r.i16("")?)))?;
        let salidas = r.lista(nte, "las salidas", |r| {
            Ok((r.i16("")?, r.i16("")?, r.i16("")?, r.i16("")?, r.i16("")?))
        })?;
        let sobrante = b[r.p..].to_vec();
        Ok(Mapa {
            tam,
            info,
            l1,
            bloqueos,
            capas: [c2, c3, c4],
            triggers,
            particulas,
            luces,
            objetos,
            npcs,
            salidas,
            sobrante,
        })
    }

    /// Escribe el `.csm`. Con `con_sobrante` agrega al final los bytes sobrantes que tenía el
    /// archivo leído (para reproducirlo idéntico); el editor guarda sin ellos.
    pub fn escribir(&self, con_sobrante: bool) -> Vec<u8> {
        let mut o = Vec::with_capacity(64 * 1024);
        let n = |v: usize| (v as i32).to_le_bytes();
        for c in [
            n(self.bloqueos.len()),
            n(self.capas[0].len()),
            n(self.capas[1].len()),
            n(self.capas[2].len()),
            n(self.triggers.len()),
            n(self.luces.len()),
            n(self.particulas.len()),
            n(self.npcs.len()),
            n(self.objetos.len()),
            n(self.salidas.len()),
        ] {
            o.extend_from_slice(&c);
        }
        for t in self.tam {
            o.extend_from_slice(&t.to_le_bytes());
        }
        let i = &self.info;
        o.extend(codificar_fijo(&i.nombre, ANCHO_NOMBRE));
        o.push(i.battle_mode);
        o.push(i.backup_mode);
        o.extend(codificar_fijo(&i.restringir, ANCHO_RESTRINGIR));
        o.extend(codificar_fijo(&i.musica, ANCHO_16));
        o.extend(codificar_fijo(&i.zona, ANCHO_16));
        o.extend(codificar_fijo(&i.terreno, ANCHO_16));
        o.extend(codificar_fijo(&i.ambiente, ANCHO_16));
        for v in [i.luz_base, i.letter_grh, i.extra1, i.extra2] {
            o.extend_from_slice(&v.to_le_bytes());
        }
        o.extend(codificar_fijo(&i.extra3, ANCHO_EXTRA3));
        for v in &self.l1 {
            o.extend_from_slice(&v.to_le_bytes());
        }
        let p16 = |o: &mut Vec<u8>, v: i16| o.extend_from_slice(&v.to_le_bytes());
        let p32 = |o: &mut Vec<u8>, v: i32| o.extend_from_slice(&v.to_le_bytes());
        for &(x, y) in &self.bloqueos {
            p16(&mut o, x);
            p16(&mut o, y);
        }
        for capa in &self.capas {
            for &(x, y, g) in capa {
                p16(&mut o, x);
                p16(&mut o, y);
                p32(&mut o, g);
            }
        }
        for &(x, y, t) in &self.triggers {
            p16(&mut o, x);
            p16(&mut o, y);
            p16(&mut o, t);
        }
        for &(x, y, p) in &self.particulas {
            p16(&mut o, x);
            p16(&mut o, y);
            p32(&mut o, p);
        }
        for &(x, y, c, r) in &self.luces {
            p16(&mut o, x);
            p16(&mut o, y);
            p32(&mut o, c);
            o.push(r);
        }
        for &(x, y, ob, c) in &self.objetos {
            for v in [x, y, ob, c] {
                p16(&mut o, v);
            }
        }
        for &(x, y, npc) in &self.npcs {
            for v in [x, y, npc] {
                p16(&mut o, v);
            }
        }
        for &(x, y, m, dx, dy) in &self.salidas {
            for v in [x, y, m, dx, dy] {
                p16(&mut o, v);
            }
        }
        if con_sobrante {
            o.extend_from_slice(&self.sobrante);
        }
        o
    }

    /// Controles antes de guardar: lo que haría fallar la carga en el cliente o el servidor
    /// (coordenadas fuera del mapa ⇒ error 9; gráficos que no entran en un Integer ⇒ error 6;
    /// en los dos casos el resto del mapa queda sin cargar). Vacía si está todo bien.
    pub fn validar(&self) -> Vec<String> {
        let mut e = Vec::new();
        if self.tam != [100, 1, 100, 1] {
            e.push(format!(
                "el tamaño tiene que ser 100×100 (XMax=100, XMin=1, YMax=100, YMin=1); es {:?}",
                self.tam
            ));
        }
        if self.l1.len() != self.ancho() * self.alto() {
            e.push(format!(
                "la capa 1 tiene {} casillas y tendrían que ser {}",
                self.l1.len(),
                self.ancho() * self.alto()
            ));
        }
        let fuera = |x: i16, y: i16| !(1..=100).contains(&x) || !(1..=100).contains(&y);
        let mut chequear = |que: &str, x: i16, y: i16| {
            if fuera(x, y) {
                e.push(format!("{que} en ({x}, {y}): fuera del mapa (1 a 100)"));
            }
        };
        for &(x, y) in &self.bloqueos {
            chequear("bloqueo", x, y);
        }
        for (i, c) in self.capas.iter().enumerate() {
            for &(x, y, _) in c {
                chequear(&format!("gráfico de la capa {}", i + 2), x, y);
            }
        }
        for &(x, y, _) in &self.triggers {
            chequear("trigger", x, y);
        }
        for &(x, y, _) in &self.particulas {
            chequear("partícula", x, y);
        }
        for &(x, y, _, _) in &self.luces {
            chequear("luz", x, y);
        }
        for &(x, y, _, _) in &self.objetos {
            chequear("objeto", x, y);
        }
        for &(x, y, _) in &self.npcs {
            chequear("NPC", x, y);
        }
        for &(x, y, _, _, _) in &self.salidas {
            chequear("salida", x, y);
        }
        // El servidor y el cliente guardan los gráficos en un Integer: más de 32767 da error 6
        // y el resto del mapa no se carga.
        let grh_malo = |g: i32| !(0..=32767).contains(&g);
        if let Some(g) = self.l1.iter().find(|&&g| grh_malo(g)) {
            e.push(format!("gráfico {g} en la capa 1: tiene que estar entre 0 y 32767"));
        }
        for (i, c) in self.capas.iter().enumerate() {
            if let Some(&(x, y, g)) = c.iter().find(|t| grh_malo(t.2)) {
                e.push(format!(
                    "gráfico {g} en la capa {} ({x}, {y}): tiene que estar entre 0 y 32767",
                    i + 2
                ));
            }
        }
        e
    }

    /// Cosas raras que no impiden cargar el mapa (algunos mapas originales las tienen).
    pub fn avisos(&self) -> Vec<String> {
        let mut a = Vec::new();
        for &(x, y, m, dx, dy) in &self.salidas {
            if m != 0 && (m < 1 || !(1..=100).contains(&dx) || !(1..=100).contains(&dy)) {
                a.push(format!(
                    "la salida en ({x}, {y}) lleva al mapa {m} ({dx}, {dy}): destino fuera del mapa"
                ));
            }
        }
        a
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vacio_ida_y_vuelta() {
        let m = Mapa::vacio("Prueba ñandú", 1);
        let b = m.escribir(false);
        assert_eq!(b.len(), 40 + 8 + 182 + 4 * 10000);
        let m2 = Mapa::leer(&b).unwrap();
        assert_eq!(m2.info.nombre.trim_end(), "Prueba ñandú");
        assert_eq!(m2.escribir(false), b);
        assert!(m2.validar().is_empty());
    }

    #[test]
    fn todos_los_bytes_cp1252_son_reversibles() {
        let todos: Vec<u8> = (0..=255u8).collect();
        let s = decodificar(&todos);
        assert_eq!(codificar_fijo(&s, 256), todos);
    }

    #[test]
    fn cortado_da_error() {
        let b = Mapa::vacio("x", 0).escribir(false);
        assert!(Mapa::leer(&b[..b.len() - 1]).is_err());
    }

    /// Mapas `.csm` de una carpeta del repo. `None` (y un aviso) si la carpeta no está, como en
    /// el pipeline, que no descarga `Cliente/`.
    fn mapas_de(dir: &str) -> Option<Vec<std::path::PathBuf>> {
        let d = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..").join(dir);
        let Ok(rd) = std::fs::read_dir(&d) else {
            eprintln!("se omite: no está {}", d.display());
            return None;
        };
        let mut v: Vec<_> = rd
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("csm"))
            })
            .collect();
        v.sort();
        Some(v)
    }

    /// Ida y vuelta sobre los 873 mapas del servidor (y los del cliente): leer y volver a
    /// escribir sin cambios da exactamente los mismos bytes. Además, escrito "limpio" (sin los
    /// bytes sobrantes del final) y releído, el contenido es el mismo.
    #[test]
    fn ida_y_vuelta_todos_los_mapas() {
        for dir in ["Servidor/Maps", "Cliente/Recursos"] {
            let Some(mapas) = mapas_de(dir) else { continue };
            assert!(mapas.len() >= 873, "{dir}: {} mapas", mapas.len());
            let mut con_sobrante = 0;
            for p in &mapas {
                let b = std::fs::read(p).unwrap();
                let m = Mapa::leer(&b).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
                assert_eq!(m.escribir(true), b, "{}: bytes distintos", p.display());
                if !m.sobrante.is_empty() {
                    con_sobrante += 1;
                }
                let limpio = m.escribir(false);
                assert_eq!(limpio.len(), b.len() - m.sobrante.len());
                let mut m2 = Mapa::leer(&limpio).unwrap();
                assert!(m2.sobrante.is_empty());
                m2.sobrante = m.sobrante.clone();
                assert_eq!(m2, m, "{}", p.display());
                assert!(m.validar().is_empty(), "{}: {:?}", p.display(), m.validar());
            }
            eprintln!(
                "{dir}: {} mapas idénticos byte a byte; {con_sobrante} tienen bytes sobrantes al final",
                mapas.len()
            );
        }
    }

    /// Lo que lee el editor coincide con el parser del servidor (`ao-data`).
    #[test]
    fn coincide_con_ao_data() {
        for p in mapas_de("Servidor/Maps").unwrap_or_default() {
            let b = std::fs::read(&p).unwrap();
            let a = ao_data::maps::CsmFile::parse(&b).unwrap();
            let m = Mapa::leer(&b).unwrap();
            assert_eq!(a.l1, m.l1);
            assert_eq!(a.bloqueados, m.bloqueos);
            for k in 0..3 {
                let v: Vec<_> = a.layers[k].iter().map(|g| (g.x, g.y, g.grh_index)).collect();
                assert_eq!(v, m.capas[k]);
            }
            assert_eq!(a.triggers, m.triggers);
            assert_eq!(a.particulas, m.particulas);
            assert_eq!(a.npcs, m.npcs);
            let te: Vec<_> = a.tes.iter().map(|t| (t.x, t.y, t.dest_m, t.dest_x, t.dest_y)).collect();
            assert_eq!(te, m.salidas);
            let ob: Vec<_> = a.objs.iter().map(|o| (o.x, o.y, o.obj_index, o.amount)).collect();
            assert_eq!(ob, m.objetos);
            let lu: Vec<_> = a.luces.iter().map(|l| (l.x, l.y, l.color, l.rango)).collect();
            assert_eq!(lu, m.luces);
            assert_eq!(a.trailing, m.sobrante.len());
            assert_eq!(a.dat.map_name, m.info.nombre);
        }
    }

    /// Un mapa editado y guardado por el editor lo lee igual el parser del servidor.
    #[test]
    fn editado_lo_lee_ao_data() {
        let mut m = Mapa::vacio("Editado", 5);
        m.bloqueos.push((1, 1));
        m.capas[1].push((10, 12, 644));
        m.triggers.push((3, 4, 4));
        m.particulas.push((5, 5, 73));
        m.luces.push((6, 6, 0xff8800, 4));
        m.objetos.push((7, 7, 1, 7));
        m.npcs.push((8, 8, 6));
        m.salidas.push((9, 9, 34, 40, 87));
        let b = m.escribir(false);
        let a = ao_data::maps::CsmFile::parse(&b).unwrap();
        assert_eq!(a.trailing, 0);
        assert_eq!(a.header.numero_layers, [0, 1, 0]);
        assert_eq!(a.layers[1][0].grh_index, 644);
        assert_eq!(a.luces[0].rango, 4);
        assert_eq!(a.npcs, vec![(8, 8, 6)]);
        assert_eq!(a.tes[0].dest_m, 34);
        assert_eq!(a.objs[0].amount, 7);
        assert_eq!(a.dat.map_name.trim_end(), "Editado");
        assert_eq!(a.l1[0], 5);
    }
}
