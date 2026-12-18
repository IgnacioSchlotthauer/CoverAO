//! `cCola` (ModCola.cls): la cola de pedidos de ayuda a GMs (`Public Ayuda As New cCola`,
//! Declares.bas:1523). Cada elemento es `Time$ & " " & UCase$(nombre)`.

/// `cCola` (ModCola.cls). `Collection` de strings con base 1.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Cola {
    items: Vec<String>,
}

impl Cola {
    /// `Reset` (ModCola.cls:47).
    pub fn reset(&mut self) {
        self.items.clear();
    }

    /// `Longitud` (ModCola.cls:58).
    pub fn longitud(&self) -> i16 {
        self.items.len() as i16
    }

    fn index_valido(&self, i: i16) -> bool {
        i >= 1 && i <= self.longitud()
    }

    /// `VerElemento` (ModCola.cls:74): en mayúsculas; fuera de rango devuelve `"0"`
    /// (`VerElemento = 0` convierte el 0 a String).
    pub fn ver_elemento(&self, index: i16) -> String {
        if self.index_valido(index) {
            vb6compat::strings::ucase(&self.items[(index - 1) as usize])
        } else {
            "0".to_string()
        }
    }

    /// `Push` (ModCola.cls:84): `time$ + " " + UCase$(Nombre)`; `time_str` es `Time$`
    /// (`hh:mm:ss`).
    pub fn push(&mut self, time_str: &str, nombre: &str) {
        self.items.push(format!(
            "{} {}",
            time_str,
            vb6compat::strings::ucase(nombre)
        ));
    }

    /// `Pop` (ModCola.cls:93): vacía devuelve `"0"`.
    pub fn pop(&mut self) -> String {
        if self.items.is_empty() {
            "0".to_string()
        } else {
            self.items.remove(0)
        }
    }

    /// `PopByVal` (ModCola.cls:104): el primero sin sacarlo; vacía devuelve `"0"`.
    pub fn pop_by_val(&self) -> String {
        self.items
            .first()
            .cloned()
            .unwrap_or_else(|| "0".to_string())
    }

    /// Nombre del elemento: `mid$(VerElemento(i), 10, Len(...))`.
    fn nombre_de(&self, i: i16) -> String {
        let v = self.ver_elemento(i);
        v.chars().skip(9).collect()
    }

    /// `Existe` (ModCola.cls:114).
    pub fn existe(&self, nombre: &str) -> bool {
        let n = vb6compat::strings::ucase(nombre);
        (1..=self.longitud()).any(|i| self.nombre_de(i) == n)
    }

    /// `Quitar` (ModCola.cls:132): saca la primera coincidencia.
    pub fn quitar(&mut self, nombre: &str) {
        let n = vb6compat::strings::ucase(nombre);
        if let Some(i) = (1..=self.longitud()).find(|&i| self.nombre_de(i) == n) {
            self.items.remove((i - 1) as usize);
        }
    }

    /// `QuitarIndex` (ModCola.cls:149).
    pub fn quitar_index(&mut self, index: i16) {
        if self.index_valido(index) {
            self.items.remove((index - 1) as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cola_de_ayuda() {
        // ModCola.cls:84-147
        let mut c = Cola::default();
        assert_eq!(c.ver_elemento(1), "0");
        c.push("10:20:30", "Pepe");
        c.push("10:20:31", "juan");
        assert_eq!(c.ver_elemento(1), "10:20:30 PEPE");
        assert!(c.existe("pepe"));
        assert!(!c.existe("pep"));
        c.quitar("PEPE");
        assert_eq!(c.longitud(), 1);
        assert_eq!(c.pop_by_val(), "10:20:31 JUAN");
        assert_eq!(c.pop(), "10:20:31 JUAN");
        assert_eq!(c.pop(), "0");
    }
}
