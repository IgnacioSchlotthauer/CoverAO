//! Documento INI "sin pérdida": guarda cada línea tal cual (texto + fin de línea) y la
//! codificación original, para que al guardar sólo cambien las líneas tocadas.
//!
//! Reglas de lectura compatibles con los lectores del servidor (`clsIniReader` y
//! `GetPrivateProfileString`, ver `vb6compat::ini`):
//! - `[Nombre]` abre sección (se ignora lo que siga al `]`, p.ej. `[OBJ64]'comentario`).
//! - Líneas que empiezan con `'` o `;` son comentarios.
//! - `Clave=Valor`: la clave es lo anterior al primer `=` (sin espacios alrededor) y las claves
//!   se comparan sin distinguir mayúsculas.

use anyhow::{bail, Result};

/// Codificación del archivo en disco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Codif {
    /// Windows-1252 sin BOM (la de casi todos los `.dat`).
    Cp1252,
    /// UTF-16 little endian con BOM (`obj.dat`).
    Utf16Le,
    /// UTF-16 big endian con BOM.
    Utf16Be,
    /// UTF-8 con BOM.
    Utf8Bom,
}

impl Codif {
    pub fn nombre(self) -> &'static str {
        match self {
            Codif::Cp1252 => "Windows-1252",
            Codif::Utf16Le => "UTF-16 LE (con BOM)",
            Codif::Utf16Be => "UTF-16 BE (con BOM)",
            Codif::Utf8Bom => "UTF-8 (con BOM)",
        }
    }
}

/// Una línea del archivo con su fin de línea original (`"\r\n"`, `"\n"`, `"\r"` o `""` si es
/// la última y el archivo no termina en salto).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Linea {
    pub texto: String,
    pub fin: &'static str,
}

/// Clasificación de una línea.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Clase {
    Seccion(String),
    Entrada(Entrada),
    /// Comentario, línea vacía o texto suelto que los lectores ignoran.
    Otra,
}

/// Una línea `Clave=Valor` partida en sus piezas. `texto == clave_raw + "=" + lead + valor + cola`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    /// Lo anterior al `=`, tal cual (con espacios).
    pub clave_raw: String,
    /// La clave sin espacios alrededor.
    pub clave: String,
    /// Espacios entre el `=` y el valor (sólo para valores numéricos).
    pub lead: String,
    /// El valor editable.
    pub valor: String,
    /// Lo que sigue al valor y el juego ignora: espacios y un comentario `'...` (sólo para
    /// valores numéricos, p.ej. `IntervaloWS=180 'Cantidad de minutos`).
    pub cola: String,
}

impl Entrada {
    pub fn texto_con(&self, valor: &str) -> String {
        format!("{}={}{}{}", self.clave_raw, self.lead, valor, self.cola)
    }
    /// Comentario al final de la línea (sin el `'`), si hay.
    pub fn comentario(&self) -> Option<String> {
        let c = self.cola.trim_start();
        c.strip_prefix('\'')
            .or_else(|| c.strip_prefix(';'))
            .map(|s| s.trim().to_string())
    }
}

fn ws(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// `true` para valores que el juego lee con `Val()`: números y pares `num-num` (`Obj1=31-100`).
pub fn parece_numero(s: &str) -> bool {
    let s = s.trim_matches(ws);
    !s.is_empty()
        && s.chars().any(|c| c.is_ascii_digit())
        && s.chars()
            .all(|c| c.is_ascii_digit() || matches!(c, '+' | '-' | '.' | ','))
}

pub fn clasificar(texto: &str) -> Clase {
    let t = texto.trim_start_matches(ws);
    if let Some(rest) = t.strip_prefix('[') {
        let nombre = match rest.find(']') {
            Some(p) => &rest[..p],
            None => rest,
        };
        return Clase::Seccion(nombre.trim_matches(ws).to_string());
    }
    if t.is_empty() || t.starts_with('\'') || t.starts_with(';') {
        return Clase::Otra;
    }
    let Some(eq) = texto.find('=') else {
        return Clase::Otra;
    };
    let clave_raw = &texto[..eq];
    let clave = clave_raw.trim_matches(ws);
    if clave.is_empty() {
        return Clase::Otra;
    }
    let resto = &texto[eq + 1..];
    let body = resto.trim_start_matches(ws);
    let lead = &resto[..resto.len() - body.len()];
    // ¿Número con comentario o espacios al final?
    let corte = body.find(['\'', ';']).unwrap_or(body.len());
    let antes = body[..corte].trim_end_matches(ws);
    if parece_numero(antes) {
        return Clase::Entrada(Entrada {
            clave_raw: clave_raw.to_string(),
            clave: clave.to_string(),
            lead: lead.to_string(),
            valor: antes.to_string(),
            cola: body[antes.len()..].to_string(),
        });
    }
    Clase::Entrada(Entrada {
        clave_raw: clave_raw.to_string(),
        clave: clave.to_string(),
        lead: String::new(),
        valor: resto.to_string(),
        cola: String::new(),
    })
}

/// Rango de líneas de una sección: `cab` es la línea `[..]`, `fin` es exclusiva (la siguiente
/// sección o el final del archivo).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecInfo {
    pub nombre: String,
    pub cab: usize,
    pub fin: usize,
}

/// Marca que pone el editor en vez de borrar un registro.
pub const MARCA_BORRADO: &str = "'EDITOR: BORRADO (no usar este registro)";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doc {
    pub codif: Codif,
    pub lineas: Vec<Linea>,
}

fn igual_ci(a: &str, b: &str) -> bool {
    vb6compat::strings::ucase(a) == vb6compat::strings::ucase(b)
}

/// Windows-1252 estricto: error si un carácter no se puede representar.
fn encode_cp1252(s: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len());
    for c in s.chars() {
        match vb6compat::encoding::char_to_cp1252_byte(c) {
            Some(b) => out.push(b),
            None => bail!(
                "el carácter «{c}» no existe en Windows-1252 (la codificación del archivo); \
                 sacalo o reemplazalo"
            ),
        }
    }
    Ok(out)
}

impl Doc {
    /// Decodifica los bytes del archivo.
    pub fn parse(bytes: &[u8]) -> Doc {
        let (codif, texto) = if bytes.starts_with(&[0xFF, 0xFE]) {
            let (s, _) = encoding_rs::UTF_16LE.decode_without_bom_handling(&bytes[2..]);
            (Codif::Utf16Le, s.into_owned())
        } else if bytes.starts_with(&[0xFE, 0xFF]) {
            let (s, _) = encoding_rs::UTF_16BE.decode_without_bom_handling(&bytes[2..]);
            (Codif::Utf16Be, s.into_owned())
        } else if bytes.starts_with(&[0xEF, 0xBB, 0xBF]) {
            (
                Codif::Utf8Bom,
                String::from_utf8_lossy(&bytes[3..]).into_owned(),
            )
        } else {
            (Codif::Cp1252, vb6compat::encoding::decode_cp1252(bytes))
        };
        Doc {
            codif,
            lineas: partir_lineas(&texto),
        }
    }

    /// Documento nuevo (Windows-1252, como los `.dat` del juego) con este texto.
    pub fn desde_texto(texto: &str) -> Doc {
        Doc {
            codif: Codif::Cp1252,
            lineas: partir_lineas(texto),
        }
    }

    /// Quita la sección entera (cabecera, claves y lo que haya hasta la siguiente). Devuelve
    /// `false` si no existía.
    pub fn quitar_seccion(&mut self, nombre: &str) -> bool {
        let Some(s) = self.seccion(nombre) else {
            return false;
        };
        let ultima = s.fin == self.lineas.len();
        let comun = self.fin_comun();
        self.lineas.drain(s.cab..s.fin);
        // Si era la última, la línea que queda al final conserva su salto de línea.
        if ultima {
            if let Some(u) = self.lineas.last_mut() {
                if u.fin.is_empty() {
                    u.fin = comun;
                }
            }
        }
        true
    }

    /// Texto completo (decodificado).
    pub fn texto(&self) -> String {
        let mut s = String::new();
        for l in &self.lineas {
            s.push_str(&l.texto);
            s.push_str(l.fin);
        }
        s
    }

    /// Bytes para escribir en disco, en la codificación original.
    pub fn bytes(&self) -> Result<Vec<u8>> {
        let t = self.texto();
        Ok(match self.codif {
            Codif::Cp1252 => encode_cp1252(&t)?,
            Codif::Utf8Bom => {
                let mut v = vec![0xEF, 0xBB, 0xBF];
                v.extend_from_slice(t.as_bytes());
                v
            }
            Codif::Utf16Le => {
                let mut v = vec![0xFF, 0xFE];
                for u in t.encode_utf16() {
                    v.extend_from_slice(&u.to_le_bytes());
                }
                v
            }
            Codif::Utf16Be => {
                let mut v = vec![0xFE, 0xFF];
                for u in t.encode_utf16() {
                    v.extend_from_slice(&u.to_be_bytes());
                }
                v
            }
        })
    }

    /// Fin de línea más usado (para líneas nuevas).
    pub fn fin_comun(&self) -> &'static str {
        let crlf = self.lineas.iter().filter(|l| l.fin == "\r\n").count();
        let lf = self.lineas.iter().filter(|l| l.fin == "\n").count();
        if crlf > lf {
            "\r\n"
        } else {
            "\n"
        }
    }

    pub fn secciones(&self) -> Vec<SecInfo> {
        let mut v: Vec<SecInfo> = Vec::new();
        for (i, l) in self.lineas.iter().enumerate() {
            if let Clase::Seccion(n) = clasificar(&l.texto) {
                if let Some(u) = v.last_mut() {
                    u.fin = i;
                }
                v.push(SecInfo {
                    nombre: n,
                    cab: i,
                    fin: self.lineas.len(),
                });
            }
        }
        v
    }

    /// Primera sección con ese nombre (sin distinguir mayúsculas).
    pub fn seccion(&self, nombre: &str) -> Option<SecInfo> {
        self.secciones()
            .into_iter()
            .find(|s| igual_ci(&s.nombre, nombre))
    }

    /// Entradas de una sección: (índice de línea, entrada).
    pub fn entradas(&self, s: &SecInfo) -> Vec<(usize, Entrada)> {
        (s.cab + 1..s.fin)
            .filter_map(|i| match clasificar(&self.lineas[i].texto) {
                Clase::Entrada(e) => Some((i, e)),
                _ => None,
            })
            .collect()
    }

    /// Valor de la primera aparición de la clave (como `GetPrivateProfileString`).
    pub fn valor(&self, seccion: &str, clave: &str) -> Option<String> {
        let s = self.seccion(seccion)?;
        self.entradas(&s)
            .into_iter()
            .find(|(_, e)| igual_ci(&e.clave, clave))
            .map(|(_, e)| e.valor)
    }

    pub fn esta_borrado(&self, s: &SecInfo) -> bool {
        (s.cab + 1..s.fin).any(|i| self.lineas[i].texto.trim_start().starts_with(MARCA_BORRADO))
    }

    /// Cambia (o agrega) una clave. Si la clave aparece varias veces cambia todas, así el
    /// juego lee el valor nuevo use la aparición que use. Devuelve `true` si cambió algo.
    pub fn set(&mut self, seccion: &str, clave: &str, valor: &str) -> Result<bool> {
        if valor.contains(['\r', '\n']) {
            bail!("el valor de {clave} no puede tener saltos de línea");
        }
        let Some(s) = self.seccion(seccion) else {
            bail!("no existe la sección [{seccion}]");
        };
        let ents = self.entradas(&s);
        let mismas: Vec<_> = ents
            .iter()
            .filter(|(_, e)| igual_ci(&e.clave, clave))
            .collect();
        if !mismas.is_empty() {
            let mut cambio = false;
            for (i, e) in mismas {
                if e.valor != valor {
                    self.lineas[*i].texto = e.texto_con(valor);
                    cambio = true;
                }
            }
            return Ok(cambio);
        }
        // Clave nueva: después de la última entrada de la sección.
        let pos = ents.last().map(|(i, _)| i + 1).unwrap_or(s.cab + 1);
        self.insertar(pos, format!("{clave}={valor}"));
        Ok(true)
    }

    /// Inserta una línea nueva antes de `pos`, con el fin de línea de la anterior.
    fn insertar(&mut self, pos: usize, texto: String) {
        let comun = self.fin_comun();
        let fin = if pos > 0 {
            let ant = &mut self.lineas[pos - 1];
            if ant.fin.is_empty() {
                // Era la última línea sin salto: le damos salto y la nueva queda sin él.
                ant.fin = comun;
                ""
            } else {
                ant.fin
            }
        } else {
            comun
        };
        self.lineas.insert(pos, Linea { texto, fin });
    }

    /// Quita todas las apariciones de la clave. Devuelve cuántas líneas quitó.
    pub fn quitar(&mut self, seccion: &str, clave: &str) -> usize {
        let Some(s) = self.seccion(seccion) else {
            return 0;
        };
        let idx: Vec<usize> = self
            .entradas(&s)
            .into_iter()
            .filter(|(_, e)| igual_ci(&e.clave, clave))
            .map(|(i, _)| i)
            .collect();
        for &i in idx.iter().rev() {
            let l = self.lineas.remove(i);
            if l.fin.is_empty() && i > 0 {
                self.lineas[i - 1].fin = "";
            }
        }
        idx.len()
    }

    /// Pone o saca la marca de borrado.
    pub fn marcar_borrado(&mut self, seccion: &str, marcar: bool) -> Result<bool> {
        let Some(s) = self.seccion(seccion) else {
            bail!("no existe la sección [{seccion}]");
        };
        let ya = self.esta_borrado(&s);
        if marcar && !ya {
            self.insertar(s.cab + 1, MARCA_BORRADO.to_string());
            return Ok(true);
        }
        if !marcar && ya {
            let idx: Vec<usize> = (s.cab + 1..s.fin)
                .filter(|&i| self.lineas[i].texto.trim_start().starts_with(MARCA_BORRADO))
                .collect();
            for &i in idx.iter().rev() {
                let l = self.lineas.remove(i);
                if l.fin.is_empty() && i > 0 {
                    self.lineas[i - 1].fin = "";
                }
            }
            return Ok(true);
        }
        Ok(false)
    }

    /// Agrega una sección al final del archivo (con una línea en blanco antes).
    pub fn agregar_seccion(&mut self, cabecera: &str, cuerpo: Vec<String>) {
        let fin = self.fin_comun();
        if let Some(u) = self.lineas.last_mut() {
            if u.fin.is_empty() {
                u.fin = fin;
            }
        }
        let ultima_vacia = self
            .lineas
            .last()
            .map(|l| l.texto.trim().is_empty())
            .unwrap_or(true);
        if !ultima_vacia {
            self.lineas.push(Linea {
                texto: String::new(),
                fin,
            });
        }
        self.lineas.push(Linea {
            texto: cabecera.to_string(),
            fin,
        });
        for t in cuerpo {
            self.lineas.push(Linea { texto: t, fin });
        }
        self.lineas.push(Linea {
            texto: String::new(),
            fin,
        });
    }
}

fn partir_lineas(t: &str) -> Vec<Linea> {
    let mut v = Vec::new();
    let b = t.as_bytes();
    let mut ini = 0;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\r' => {
                let crlf = i + 1 < b.len() && b[i + 1] == b'\n';
                v.push(Linea {
                    texto: t[ini..i].to_string(),
                    fin: if crlf { "\r\n" } else { "\r" },
                });
                i += if crlf { 2 } else { 1 };
                ini = i;
            }
            b'\n' => {
                v.push(Linea {
                    texto: t[ini..i].to_string(),
                    fin: "\n",
                });
                i += 1;
                ini = i;
            }
            _ => i += 1,
        }
    }
    if ini < b.len() {
        v.push(Linea {
            texto: t[ini..].to_string(),
            fin: "",
        });
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cp(s: &str) -> Vec<u8> {
        encode_cp1252(s).unwrap()
    }

    #[test]
    fn ida_y_vuelta_sin_cambios() {
        let casos: Vec<Vec<u8>> = vec![
            b"".to_vec(),
            b"[A]\nx=1".to_vec(),
            b"[A]\r\nx=1\r\n\r\n".to_vec(),
            b"a\rb\r\nc\n".to_vec(),
            cp("[NPC1] 'Murciélago\nName=Ñandú\nObj1=31-100'Vestimenta\n"),
            vec![0x81, 0x8D, 0x8F, 0x90, 0x9D, b'\n'],
        ];
        for c in casos {
            let d = Doc::parse(&c);
            assert_eq!(d.bytes().unwrap(), c);
        }
        let mut u16 = vec![0xFF, 0xFE];
        for u in "[OBJ1]\r\nName=Árbol\r\n".encode_utf16() {
            u16.extend_from_slice(&u.to_le_bytes());
        }
        let d = Doc::parse(&u16);
        assert_eq!(d.codif, Codif::Utf16Le);
        assert_eq!(d.bytes().unwrap(), u16);
    }

    #[test]
    fn entrada_con_comentario() {
        let Clase::Entrada(e) = clasificar("IntervaloWS=180 'Cantidad de minutos") else {
            panic!()
        };
        assert_eq!(e.valor, "180");
        assert_eq!(e.comentario().as_deref(), Some("Cantidad de minutos"));
        assert_eq!(e.texto_con("200"), "IntervaloWS=200 'Cantidad de minutos");
        let Clase::Entrada(e) = clasificar("PalabrasMagicas=   Fi'Ge'Lain") else {
            panic!()
        };
        assert_eq!(e.valor, "   Fi'Ge'Lain");
        let Clase::Entrada(e) = clasificar("TunicaEgregiaHumano= 634") else {
            panic!()
        };
        assert_eq!((e.lead.as_str(), e.valor.as_str()), (" ", "634"));
        assert_eq!(
            clasificar("[OBJ64]'Hace respawn"),
            Clase::Seccion("OBJ64".into())
        );
        assert_eq!(clasificar("'Obj1=3-4"), Clase::Otra);
    }

    #[test]
    fn set_cambia_solo_esa_linea() {
        let orig = cp("'hola\n[NPC1]\nName=Murciélago\nMaxHP=15\n\n[NPC2]\nName=Ñu\nMaxHP=20");
        let mut d = Doc::parse(&orig);
        assert!(d.set("npc2", "maxhp", "25").unwrap());
        let nuevo = d.bytes().unwrap();
        assert_eq!(
            nuevo,
            cp("'hola\n[NPC1]\nName=Murciélago\nMaxHP=15\n\n[NPC2]\nName=Ñu\nMaxHP=25")
        );
        assert!(!d.set("NPC2", "MaxHP", "25").unwrap());
        // Clave nueva al final sin salto final.
        d.set("NPC2", "DEF", "3").unwrap();
        assert_eq!(
            d.texto(),
            "'hola\n[NPC1]\nName=Murciélago\nMaxHP=15\n\n[NPC2]\nName=Ñu\nMaxHP=25\nDEF=3"
        );
        d.set("NPC1", "DEF", "1").unwrap();
        assert!(d.texto().contains("MaxHP=15\nDEF=1\n\n[NPC2]"));
        assert_eq!(d.quitar("NPC2", "def"), 1);
        assert!(d.texto().ends_with("MaxHP=25"));
    }

    #[test]
    fn marcar_y_agregar() {
        let mut d = Doc::parse(b"[A]\r\nx=1\r\n");
        d.marcar_borrado("A", true).unwrap();
        assert_eq!(d.texto(), format!("[A]\r\n{MARCA_BORRADO}\r\nx=1\r\n"));
        assert!(d.esta_borrado(&d.seccion("a").unwrap()));
        d.marcar_borrado("A", false).unwrap();
        assert_eq!(d.texto(), "[A]\r\nx=1\r\n");
        d.agregar_seccion("[B]", vec!["y=2".into()]);
        assert_eq!(d.texto(), "[A]\r\nx=1\r\n\r\n[B]\r\ny=2\r\n\r\n");
    }

    #[test]
    fn caracter_invalido() {
        let mut d = Doc::parse(b"[A]\nx=1\n");
        d.set("A", "x", "日本").unwrap();
        assert!(d.bytes().is_err());
    }
}
