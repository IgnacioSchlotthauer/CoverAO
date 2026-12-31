//! Los dos lectores de INI que usa el servidor VB6 (ver FORMATOS.md §1):
//!
//! - [`ProfileFile`]: semántica de `GetPrivateProfileString` / `WritePrivateProfileString`
//!   (`GetVar`/`WriteVar` de FileIO.bas:1131 y :1690).
//! - [`IniReader`]: port literal de `clsIniReader.cls` (quicksort + búsqueda binaria propios,
//!   claves sin trim, sección inexistente ⇒ `"0"`).

use crate::encoding::{decode_text_file, encode_cp1252};
use std::io;
use std::path::Path;

// ---------------------------------------------------------------------------------------------
// GetPrivateProfileString / WritePrivateProfileString
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
enum Line {
    Section {
        name: String,
        raw: String,
    },
    Entry {
        key: String,
        value: String,
        raw: String,
    },
    Other(String),
}

fn trim_ws(s: &str) -> &str {
    s.trim_matches([' ', '\t'])
}

fn parse_line(raw: &str) -> Line {
    let t = s_trim_start(raw);
    if let Some(rest) = t.strip_prefix('[') {
        let name = match rest.find(']') {
            Some(p) => &rest[..p],
            None => rest,
        };
        return Line::Section {
            name: trim_ws(name).to_string(),
            raw: raw.to_string(),
        };
    }
    if t.starts_with(';') || t.is_empty() {
        return Line::Other(raw.to_string());
    }
    match t.find('=') {
        Some(p) => Line::Entry {
            key: trim_ws(&t[..p]).to_string(),
            value: trim_ws(&t[p + 1..]).to_string(),
            raw: raw.to_string(),
        },
        None => Line::Entry {
            key: trim_ws(t).to_string(),
            value: String::new(),
            raw: raw.to_string(),
        },
    }
}

fn s_trim_start(s: &str) -> &str {
    s.trim_start_matches([' ', '\t'])
}

fn strip_quotes(v: &str) -> &str {
    let b = v.as_bytes();
    if b.len() >= 2 && (b[0] == b'"' || b[0] == b'\'') && b[b.len() - 1] == b[0] {
        &v[1..v.len() - 1]
    } else {
        v
    }
}

fn eq_ci(a: &str, b: &str) -> bool {
    crate::strings::ucase(a) == crate::strings::ucase(b)
}

/// Archivo INI con semántica de las APIs de perfil de Windows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProfileFile {
    lines: Vec<Line>,
    /// Si el archivo original terminaba con salto de línea.
    trailing_newline: bool,
    /// Separador de líneas a usar al guardar (se respeta el del archivo).
    eol: &'static str,
}

impl ProfileFile {
    /// Parsea el contenido (ya decodificado).
    pub fn parse(text: &str) -> Self {
        let eol = if text.contains("\r\n") || !text.contains('\n') {
            "\r\n"
        } else {
            "\n"
        };
        let trailing_newline = text.ends_with('\n') || text.ends_with('\r');
        let mut lines = Vec::new();
        if !text.is_empty() {
            let body = text
                .strip_suffix("\r\n")
                .or_else(|| text.strip_suffix('\n'))
                .or_else(|| text.strip_suffix('\r'))
                .unwrap_or(text);
            for l in body.split('\n') {
                let l = l.strip_suffix('\r').unwrap_or(l);
                lines.push(parse_line(l));
            }
        }
        Self {
            lines,
            trailing_newline,
            eol,
        }
    }

    /// Lee un archivo; si no existe devuelve un perfil vacío (como la API).
    pub fn load(path: &Path) -> Self {
        match std::fs::read(path) {
            Ok(b) => Self::parse(&decode_text_file(&b)),
            Err(_) => Self {
                eol: "\r\n",
                ..Default::default()
            },
        }
    }

    fn section_range(&self, section: &str) -> Option<(usize, usize)> {
        let start = self
            .lines
            .iter()
            .position(|l| matches!(l, Line::Section { name, .. } if eq_ci(name, section)))?;
        let end = self.lines[start + 1..]
            .iter()
            .position(|l| matches!(l, Line::Section { .. }))
            .map(|p| start + 1 + p)
            .unwrap_or(self.lines.len());
        Some((start, end))
    }

    /// `GetPrivateProfileString(section, key, "", buf, 1024)` ⇒ `GetVar`.
    /// Devuelve `""` si no existe. Trunca a 1023 caracteres como el buffer de `GetVar`.
    pub fn get(&self, section: &str, key: &str) -> String {
        self.get_opt(section, key)
            .map(|v| v.chars().take(1023).collect())
            .unwrap_or_default()
    }

    /// Como [`get`](Self::get) pero distingue "no existe".
    pub fn get_opt(&self, section: &str, key: &str) -> Option<String> {
        let (s, e) = self.section_range(section)?;
        self.lines[s + 1..e].iter().find_map(|l| match l {
            Line::Entry { key: k, value, .. } if eq_ci(k, key) => {
                Some(strip_quotes(value).to_string())
            }
            _ => None,
        })
    }

    /// Nombres de las secciones en el orden del archivo (como `GetPrivateProfileSectionNames`).
    pub fn sections(&self) -> Vec<String> {
        self.lines
            .iter()
            .filter_map(|l| match l {
                Line::Section { name, .. } => Some(name.clone()),
                _ => None,
            })
            .collect()
    }

    /// `true` si existe la sección.
    pub fn has_section(&self, section: &str) -> bool {
        self.section_range(section).is_some()
    }

    /// `WritePrivateProfileString(section, key, value)`. `value = None` equivale a pasar
    /// `vbNullString` desde VB6, que **borra la clave**.
    ///
    /// D-544: la sección, la clave y el valor se cortan en el primer salto de línea (o `NUL`), que
    /// es hasta donde los lee `GetVar`. El VB6 escribía el resto tal cual, y un texto de un jugador
    /// con saltos de línea agregaba claves y secciones al archivo.
    pub fn set(&mut self, section: &str, key: &str, value: Option<&str>) {
        let (section, key, value) = (una_linea(section), una_linea(key), value.map(una_linea));
        match self.section_range(section) {
            Some((s, e)) => {
                let pos = (s + 1..e).find(
                    |&i| matches!(&self.lines[i], Line::Entry { key: k, .. } if eq_ci(k, key)),
                );
                match (pos, value) {
                    (Some(i), Some(v)) => {
                        let k = match &self.lines[i] {
                            Line::Entry { key, .. } => key.clone(),
                            _ => key.to_string(),
                        };
                        self.lines[i] = Line::Entry {
                            raw: format!("{k}={v}"),
                            key: k,
                            value: v.to_string(),
                        };
                    }
                    (Some(i), None) => {
                        self.lines.remove(i);
                    }
                    (None, Some(v)) => {
                        // Después de la última línea no vacía de la sección.
                        let mut ins = e;
                        while ins > s + 1
                            && matches!(&self.lines[ins - 1], Line::Other(r) if r.trim().is_empty())
                        {
                            ins -= 1;
                        }
                        self.lines.insert(
                            ins,
                            Line::Entry {
                                key: key.to_string(),
                                value: v.to_string(),
                                raw: format!("{key}={v}"),
                            },
                        );
                    }
                    (None, None) => {}
                }
            }
            None => {
                if let Some(v) = value {
                    self.lines.push(Line::Section {
                        name: section.to_string(),
                        raw: format!("[{section}]"),
                    });
                    self.lines.push(Line::Entry {
                        key: key.to_string(),
                        value: v.to_string(),
                        raw: format!("{key}={v}"),
                    });
                    self.trailing_newline = true;
                }
            }
        }
    }

    /// Serializa respetando las líneas no tocadas.
    pub fn to_text(&self) -> String {
        let mut out = String::new();
        for (i, l) in self.lines.iter().enumerate() {
            if i > 0 {
                out.push_str(self.eol);
            }
            match l {
                Line::Section { raw, .. } | Line::Entry { raw, .. } | Line::Other(raw) => {
                    out.push_str(raw)
                }
            }
        }
        if self.trailing_newline && !self.lines.is_empty() {
            out.push_str(self.eol);
        }
        out
    }

    /// Guarda en Windows-1252. Escribe al lado y cambia uno por el otro: si se corta en el medio o no hay
    /// lugar en el disco, queda entero el de antes (D-565).
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            if !dir.as_os_str().is_empty() {
                std::fs::create_dir_all(dir)?;
            }
        }
        let b = encode_cp1252(&self.to_text());
        // Un enlace se escribe donde apunta.
        let path = &std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let mut nombre = path.file_name().unwrap_or_default().to_os_string();
        nombre.push(".guardando");
        let tmp = path.with_file_name(nombre);
        let r = std::fs::write(&tmp, b).and_then(|()| {
            if let Ok(m) = std::fs::metadata(path) {
                let _ = std::fs::set_permissions(&tmp, m.permissions());
            }
            std::fs::rename(&tmp, path)
        });
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        r
    }
}

/// `s` hasta el primer salto de línea o `NUL`: lo único que entra en una línea de un `.ini`.
pub fn una_linea(s: &str) -> &str {
    s.split(['\r', '\n', '\0']).next().unwrap_or("")
}

/// `GetVar(file, main, var)` (FileIO.bas:1131): lee el archivo en cada llamada, como el VB6.
pub fn get_var(path: &Path, section: &str, key: &str) -> String {
    ProfileFile::load(path).get(section, key)
}

/// `WriteVar(file, main, var, value)` (FileIO.bas:1690). `None` = `vbNullString` (borra).
pub fn write_var(path: &Path, section: &str, key: &str, value: Option<&str>) -> io::Result<()> {
    let mut p = ProfileFile::load(path);
    p.set(section, key, value);
    p.save(path)
}

// ---------------------------------------------------------------------------------------------
// clsIniReader
// ---------------------------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
struct ChildNode {
    key: String,
    value: String,
}

#[derive(Debug, Clone, Default)]
struct MainNode {
    name: String,
    values: Vec<ChildNode>,
}

/// Port literal de `clsIniReader.cls`.
#[derive(Debug, Clone, Default)]
pub struct IniReader {
    file_data: Vec<MainNode>,
}

/// Divide como `Line Input #`: termina línea en CR o CRLF.
///
/// En VB6 un LF suelto no corta la línea, pero los `.dat` del repo están normalizados a LF por
/// git (en el despliegue Windows original eran CRLF). Para leerlos igual que el server original
/// leía sus archivos CRLF, [`line_input_split`] también corta en LF (MIGRATION_LOG D-010).
/// Esta función conserva la semántica estricta de VB6.
pub fn line_input_split_strict(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `Line Input #` sobre archivos que pueden venir con fin de línea LF, CR o CRLF (D-010).
pub fn line_input_split(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\r' || c == '\n' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            out.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

impl IniReader {
    /// `Initialize(file)`. Si el archivo no existe, VB6 lanzaría error 53; aquí se devuelve
    /// `Err` para que el llamador replique el `On Error` correspondiente.
    pub fn load(path: &Path) -> io::Result<Self> {
        let b = std::fs::read(path)?;
        Ok(Self::parse(&decode_text_file(&b)))
    }

    /// Parsea el texto con las mismas reglas que `Initialize` (clsIniReader.cls:135).
    pub fn parse(text: &str) -> Self {
        use crate::strings::{len, ucase};
        let mut file_data: Vec<MainNode> = Vec::new();
        for line in line_input_split(text) {
            if line.is_empty() {
                continue;
            }
            let c: Vec<char> = line.chars().collect();
            if c[0] == '[' {
                // Pos = InStr(2, Text, "]")
                if let Some(p) = c.iter().skip(1).position(|&x| x == ']') {
                    let name: String = c[1..1 + p].iter().collect();
                    file_data.push(MainNode {
                        name: ucase(name.trim_matches(' ')),
                        values: Vec::new(),
                    });
                }
            } else if let Some(p) = c.iter().skip(1).position(|&x| x == '=') {
                let pos = p + 1; // índice 0-based del '='
                if let Some(last) = file_data.last_mut() {
                    let key: String = c[..pos].iter().collect();
                    let value: String = c[pos + 1..].iter().collect();
                    debug_assert_eq!(len(&key) + 1 + len(&value), c.len());
                    last.values.push(ChildNode {
                        key: ucase(&key),
                        value,
                    });
                }
            }
        }
        let n = file_data.len() as i32;
        if n > 0 {
            sort_main_nodes(&mut file_data, 0, n - 1);
            for node in file_data.iter_mut() {
                let nv = node.values.len() as i32;
                if nv > 0 {
                    sort_child_nodes(&mut node.values, 0, nv - 1);
                }
            }
        }
        Self { file_data }
    }

    fn find_main(&self, name: &str) -> i64 {
        let mut min: i64 = 0;
        let mut max: i64 = self.file_data.len() as i64 - 1;
        let mut mid: i64 = 0;
        while min <= max {
            mid = (min + max) / 2;
            let n = self.file_data[mid as usize].name.as_str();
            if n < name {
                min = mid + 1;
            } else if n > name {
                max = mid - 1;
            } else {
                return mid;
            }
        }
        !mid
    }

    fn find_key(node: &MainNode, key: &str) -> i64 {
        let mut min: i64 = 0;
        let mut max: i64 = node.values.len() as i64 - 1;
        let mut mid: i64 = 0;
        while min <= max {
            mid = (min + max) / 2;
            let k = node.values[mid as usize].key.as_str();
            if k < key {
                min = mid + 1;
            } else if k > key {
                max = mid - 1;
            } else {
                return mid;
            }
        }
        !mid
    }

    /// Como [`get_value`](Self::get_value) pero distingue la clave inexistente: en ese caso
    /// `GetValue` no asigna su resultado y devuelve `vbNullString` (`None`), que al pasarse a
    /// `WriteVar` borra la clave (D-009).
    pub fn get_value_opt(&self, main: &str, key: &str) -> Option<String> {
        use crate::strings::ucase;
        let i = self.find_main(&ucase(main));
        if i >= 0 {
            let node = &self.file_data[i as usize];
            let j = Self::find_key(node, &ucase(key));
            (j >= 0).then(|| node.values[j as usize].value.clone())
        } else {
            Some("0".to_string())
        }
    }

    /// `GetValue(Main, Key)`: sección inexistente ⇒ `"0"`, clave inexistente ⇒ `""`.
    pub fn get_value(&self, main: &str, key: &str) -> String {
        use crate::strings::ucase;
        let i = self.find_main(&ucase(main));
        if i >= 0 {
            let node = &self.file_data[i as usize];
            let j = Self::find_key(node, &ucase(key));
            if j >= 0 {
                return node.values[j as usize].value.clone();
            }
            String::new()
        } else {
            "0".to_string()
        }
    }

    /// `KeyExists(name)`: en realidad pregunta si existe la **sección**.
    pub fn key_exists(&self, name: &str) -> bool {
        self.find_main(&crate::strings::ucase(name)) >= 0
    }
}

// Quicksort de clsIniReader.cls:214 / :259, literal (Integer => i32 aquí, sin riesgo práctico).
fn sort_child_nodes(v: &mut [ChildNode], first: i32, last: i32) {
    let mut min = first;
    let mut max = last;
    let comp = v[((min + max) / 2) as usize].key.clone();
    while min <= max {
        while v[min as usize].key < comp && min < last {
            min += 1;
        }
        while v[max as usize].key > comp && max > first {
            max -= 1;
        }
        if min <= max {
            v.swap(min as usize, max as usize);
            min += 1;
            max -= 1;
        }
    }
    if first < max {
        sort_child_nodes(v, first, max);
    }
    if min < last {
        sort_child_nodes(v, min, last);
    }
}

fn sort_main_nodes(v: &mut [MainNode], first: i32, last: i32) {
    let mut min = first;
    let mut max = last;
    let comp = v[((min + max) / 2) as usize].name.clone();
    while min <= max {
        while v[min as usize].name < comp && min < last {
            min += 1;
        }
        while v[max as usize].name > comp && max > first {
            max -= 1;
        }
        if min <= max {
            v.swap(min as usize, max as usize);
            min += 1;
            max -= 1;
        }
    }
    if first < max {
        sort_main_nodes(v, first, max);
    }
    if min < last {
        sort_main_nodes(v, min, last);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "'comentario\r\n[INIT]\r\nServerIp=127.0.0.1\r\nStartPort=7666\r\n\r\n[INTERVALOS]\r\nSanaIntervaloSinDescansar= 1600\r\nIntervaloWS=180 'Cantidad de minutos\r\nQ=\"hola\"\r\n";

    #[test]
    fn profile_lectura() {
        let p = ProfileFile::parse(SAMPLE);
        assert_eq!(p.get("init", "startport"), "7666");
        assert_eq!(p.get("INTERVALOS", "SanaIntervaloSinDescansar"), "1600");
        assert_eq!(
            p.get("INTERVALOS", "IntervaloWS"),
            "180 'Cantidad de minutos"
        );
        assert_eq!(p.get("INTERVALOS", "Q"), "hola");
        assert_eq!(p.get("INTERVALOS", "nope"), "");
        assert_eq!(p.get("NOPE", "x"), "");
        assert_eq!(p.get_opt("INIT", "nope"), None);
    }

    #[test]
    fn profile_escritura_in_place() {
        let mut p = ProfileFile::parse(SAMPLE);
        p.set("init", "STARTPORT", Some("7777"));
        p.set("INIT", "Nueva", Some("1"));
        p.set("OTRA", "k", Some("v"));
        p.set("INTERVALOS", "Q", None);
        p.set("INTERVALOS", "NoExiste", None);
        let t = p.to_text();
        assert_eq!(
            t,
            "'comentario\r\n[INIT]\r\nServerIp=127.0.0.1\r\nStartPort=7777\r\nNueva=1\r\n\r\n[INTERVALOS]\r\nSanaIntervaloSinDescansar= 1600\r\nIntervaloWS=180 'Cantidad de minutos\r\n[OTRA]\r\nk=v\r\n"
        );
        let p2 = ProfileFile::parse(&t);
        assert_eq!(p2.get("INIT", "StartPort"), "7777");
        assert_eq!(p2.get("OTRA", "K"), "v");
    }

    #[test]
    fn profile_archivo_vacio() {
        let mut p = ProfileFile::parse("");
        p.set("FLAGS", "Muerto", Some("0"));
        p.set("FLAGS", "Escondido", Some("0"));
        p.set("CONSEJO", "PERTENECE", Some("0"));
        assert_eq!(
            p.to_text(),
            "[FLAGS]\r\nMuerto=0\r\nEscondido=0\r\n[CONSEJO]\r\nPERTENECE=0\r\n"
        );
    }

    #[test]
    fn profile_disco() {
        let path = std::env::temp_dir().join(format!("vb6ini_{}.ini", std::process::id()));
        let _ = std::fs::remove_file(&path);
        write_var(&path, "S", "Nombre", Some("Ñandú")).unwrap();
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"[S]\r\nNombre=\xD1and\xFA\r\n"
        );
        assert_eq!(get_var(&path, "s", "nombre"), "Ñandú");
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn ini_reader_basico() {
        let r = IniReader::parse(SAMPLE);
        assert_eq!(r.get_value("init", "StartPort"), "7666");
        // Sin trim de valores: conserva el espacio inicial y los comentarios.
        assert_eq!(
            r.get_value("INTERVALOS", "SanaIntervaloSinDescansar"),
            " 1600"
        );
        assert_eq!(
            r.get_value("INTERVALOS", "IntervaloWS"),
            "180 'Cantidad de minutos"
        );
        assert_eq!(r.get_value("INTERVALOS", "Q"), "\"hola\"");
        assert_eq!(r.get_value("INTERVALOS", "nada"), "");
        assert_eq!(r.get_value("NOEXISTE", "x"), "0");
        assert!(r.key_exists("intervalos"));
        assert!(!r.key_exists("x"));
    }

    #[test]
    fn ini_reader_claves_sin_trim() {
        let r = IniReader::parse("[A]\r\nClave =1\r\n=2\r\n");
        assert_eq!(r.get_value("A", "Clave"), "");
        assert_eq!(r.get_value("A", "Clave "), "1");
        // "=2" en posición 1: InStr(2, ...) no lo encuentra ⇒ línea ignorada.
        assert_eq!(r.get_value("A", ""), "");
    }

    #[test]
    fn ini_reader_line_input() {
        assert_eq!(
            line_input_split_strict("a\r\nb\rc\nd"),
            vec!["a", "b", "c\nd"]
        );
        assert_eq!(
            line_input_split("a\r\nb\rc\nd\n\ne"),
            vec!["a", "b", "c", "d", "", "e"]
        );
        let r = IniReader::parse("[A]\nX=1\nY=2");
        // D-010: LF suelto corta línea (archivos normalizados por git).
        assert_eq!(r.get_value("A", "X"), "1");
        assert_eq!(r.get_value("A", "Y"), "2");
    }

    #[test]
    fn ini_reader_vacio_y_muchas_claves() {
        let r = IniReader::parse("");
        assert_eq!(r.get_value("A", "B"), "0");
        let mut s = String::from("[Z]\r\n[B]\r\n");
        for i in (1..=200).rev() {
            s.push_str(&format!("K{i}={i}\r\n"));
        }
        s.push_str("[A]\r\nX=y\r\n");
        let r = IniReader::parse(&s);
        for i in 1..=200 {
            assert_eq!(r.get_value("b", &format!("k{i}")), i.to_string());
        }
        assert_eq!(r.get_value("A", "X"), "y");
        assert_eq!(r.get_value("Z", "X"), "");
    }

    #[test]
    fn ini_reader_duplicados_deterministas() {
        // Con claves duplicadas devuelve una de ellas según el quicksort original.
        let r = IniReader::parse("[A]\r\nK=1\r\nK=2\r\nK=3\r\n");
        let v = r.get_value("A", "K");
        assert!(["1", "2", "3"].contains(&v.as_str()));
        assert_eq!(
            v,
            IniReader::parse("[A]\r\nK=1\r\nK=2\r\nK=3\r\n").get_value("A", "K")
        );
    }

    /// D-544: un texto con saltos de línea no agrega claves ni secciones.
    #[test]
    fn set_escribe_una_sola_linea() {
        let mut p = ProfileFile::parse("[A]\r\nX=1\r\n");
        p.set("A", "X", Some("hola\r\n[B]\r\nY=2"));
        p.set("A", "Z\nW=3", Some("z"));
        assert_eq!(p.to_text(), "[A]\r\nX=hola\r\nZ=z\r\n");
    }
}
