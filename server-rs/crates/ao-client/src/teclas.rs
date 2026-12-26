//! Nombres de teclas legibles (los que van en `coverao.toml`) ↔ `KeyCode` de macroquad.

use macroquad::prelude::KeyCode;

const TABLA: &[(&str, KeyCode)] = &[
    ("A", KeyCode::A),
    ("B", KeyCode::B),
    ("C", KeyCode::C),
    ("D", KeyCode::D),
    ("E", KeyCode::E),
    ("F", KeyCode::F),
    ("G", KeyCode::G),
    ("H", KeyCode::H),
    ("I", KeyCode::I),
    ("J", KeyCode::J),
    ("K", KeyCode::K),
    ("L", KeyCode::L),
    ("M", KeyCode::M),
    ("N", KeyCode::N),
    ("O", KeyCode::O),
    ("P", KeyCode::P),
    ("Q", KeyCode::Q),
    ("R", KeyCode::R),
    ("S", KeyCode::S),
    ("T", KeyCode::T),
    ("U", KeyCode::U),
    ("V", KeyCode::V),
    ("W", KeyCode::W),
    ("X", KeyCode::X),
    ("Y", KeyCode::Y),
    ("Z", KeyCode::Z),
    ("0", KeyCode::Key0),
    ("1", KeyCode::Key1),
    ("2", KeyCode::Key2),
    ("3", KeyCode::Key3),
    ("4", KeyCode::Key4),
    ("5", KeyCode::Key5),
    ("6", KeyCode::Key6),
    ("7", KeyCode::Key7),
    ("8", KeyCode::Key8),
    ("9", KeyCode::Key9),
    ("F1", KeyCode::F1),
    ("F2", KeyCode::F2),
    ("F3", KeyCode::F3),
    ("F4", KeyCode::F4),
    ("F5", KeyCode::F5),
    ("F6", KeyCode::F6),
    ("F7", KeyCode::F7),
    ("F8", KeyCode::F8),
    ("F9", KeyCode::F9),
    ("F10", KeyCode::F10),
    ("F11", KeyCode::F11),
    ("F12", KeyCode::F12),
    ("Arriba", KeyCode::Up),
    ("Abajo", KeyCode::Down),
    ("Izquierda", KeyCode::Left),
    ("Derecha", KeyCode::Right),
    ("Control", KeyCode::LeftControl),
    ("ControlDerecho", KeyCode::RightControl),
    ("Shift", KeyCode::LeftShift),
    ("ShiftDerecho", KeyCode::RightShift),
    ("Alt", KeyCode::LeftAlt),
    ("Espacio", KeyCode::Space),
    ("Enter", KeyCode::Enter),
    ("Tab", KeyCode::Tab),
    ("Retroceso", KeyCode::Backspace),
    ("Insertar", KeyCode::Insert),
    ("Suprimir", KeyCode::Delete),
    ("Inicio", KeyCode::Home),
    ("Fin", KeyCode::End),
    ("RePag", KeyCode::PageUp),
    ("AvPag", KeyCode::PageDown),
    ("Num0", KeyCode::Kp0),
    ("Num1", KeyCode::Kp1),
    ("Num2", KeyCode::Kp2),
    ("Num3", KeyCode::Kp3),
    ("Num4", KeyCode::Kp4),
    ("Num5", KeyCode::Kp5),
    ("Num6", KeyCode::Kp6),
    ("Num7", KeyCode::Kp7),
    ("Num8", KeyCode::Kp8),
    ("Num9", KeyCode::Kp9),
    ("NumEnter", KeyCode::KpEnter),
    ("NumMas", KeyCode::KpAdd),
    ("NumMenos", KeyCode::KpSubtract),
    ("NumPor", KeyCode::KpMultiply),
    ("NumDividir", KeyCode::KpDivide),
    ("Coma", KeyCode::Comma),
    ("Punto", KeyCode::Period),
    ("Menos", KeyCode::Minus),
];

/// Convierte un nombre (sin importar mayúsculas) en tecla.
pub fn nombre_a_tecla(n: &str) -> Option<KeyCode> {
    let n = n.trim();
    TABLA
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(n))
        .map(|(_, c)| *c)
}

/// Nombre legible de una tecla (o `None` si no está en la tabla).
pub fn tecla_a_nombre(c: KeyCode) -> Option<&'static str> {
    TABLA.iter().find(|(_, k)| *k == c).map(|(n, _)| *n)
}

/// Etiqueta corta (hasta 4 letras) para dibujar sobre el cuadro de un macro, como
/// `GetHotkeyLabel` del cliente de referencia (Argentum Online 2.0): "Supr", "Ctrl", "N5"...
pub fn etiqueta_corta(n: &str) -> String {
    let n = n.trim();
    let Some(k) = nombre_a_tecla(n) else {
        return String::new();
    };
    let t = match k {
        KeyCode::Delete => "Supr",
        KeyCode::Insert => "Ins",
        KeyCode::Home => "Ini",
        KeyCode::End => "Fin",
        KeyCode::PageUp => "RPg",
        KeyCode::PageDown => "APg",
        KeyCode::Space => "Esp",
        KeyCode::Tab => "Tab",
        KeyCode::Backspace => "Bor",
        KeyCode::LeftShift | KeyCode::RightShift => "Shf",
        KeyCode::LeftControl | KeyCode::RightControl => "Ctrl",
        KeyCode::LeftAlt => "Alt",
        KeyCode::Up => "↑",
        KeyCode::Down => "↓",
        KeyCode::Left => "←",
        KeyCode::Right => "→",
        KeyCode::KpEnter => "NEnt",
        KeyCode::KpAdd => "N+",
        KeyCode::KpSubtract => "N-",
        KeyCode::KpMultiply => "N*",
        KeyCode::KpDivide => "N/",
        _ => {
            if let Some(d) = n.strip_prefix("Num") {
                return format!("N{d}");
            }
            return n.chars().take(4).collect();
        }
    };
    t.to_string()
}

/// Nombre para mostrar en Opciones → Teclas (el de la tabla es el que se guarda en
/// `coverao.toml`; "NumPor" o "ControlDerecho" se leen mal en pantalla).
pub fn nombre_visible(n: &str) -> String {
    let t = match n.trim() {
        "NumPor" => "* (numérico)",
        "NumMas" => "+ (numérico)",
        "NumMenos" => "- (numérico)",
        "NumDividir" => "/ (numérico)",
        "NumEnter" => "Enter (numérico)",
        "ControlDerecho" => "Control derecho",
        "ShiftDerecho" => "Shift derecho",
        "RePag" => "Re Pág",
        "AvPag" => "Av Pág",
        "Menos" => "-",
        "Coma" => ",",
        "Punto" => ".",
        otro => {
            if let Some(d) = otro.strip_prefix("Num") {
                return format!("{d} (numérico)");
            }
            return otro.to_string();
        }
    };
    t.to_string()
}

/// Todas las teclas que se pueden asignar.
pub fn todas() -> impl Iterator<Item = KeyCode> {
    TABLA.iter().map(|(_, c)| *c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ida_y_vuelta() {
        for (n, c) in TABLA {
            assert_eq!(nombre_a_tecla(n), Some(*c));
            assert_eq!(tecla_a_nombre(*c), Some(*n));
        }
        assert_eq!(nombre_a_tecla("w"), Some(KeyCode::W));
        assert_eq!(nombre_a_tecla("nada"), None);
    }

    #[test]
    fn nombres_visibles() {
        assert_eq!(nombre_visible("NumPor"), "* (numérico)");
        assert_eq!(nombre_visible("Num5"), "5 (numérico)");
        assert_eq!(nombre_visible("F5"), "F5");
    }

    #[test]
    fn etiquetas_cortas() {
        assert_eq!(etiqueta_corta("F10"), "F10");
        assert_eq!(etiqueta_corta("Suprimir"), "Supr");
        assert_eq!(etiqueta_corta("Num5"), "N5");
        assert_eq!(etiqueta_corta("Control"), "Ctrl");
        assert_eq!(etiqueta_corta(""), "");
        for (n, _) in TABLA {
            assert!(etiqueta_corta(n).chars().count() <= 4, "{n}");
        }
    }

    #[test]
    fn las_teclas_por_defecto_existen() {
        let t = crate::config::Teclas::default();
        for n in [
            &t.arriba,
            &t.abajo,
            &t.izquierda,
            &t.derecha,
            &t.atacar,
            &t.agarrar,
            &t.tirar,
            &t.usar,
            &t.equipar,
            &t.domar,
            &t.robar,
            &t.ocultarse,
            &t.modo_combate,
            &t.seguro,
            &t.seguro_resurreccion,
            &t.nombres,
            &t.actualizar_posicion,
            &t.meditar,
            &t.macro_trabajo,
            &t.hablar,
            &t.hablar_clan,
            &t.mostrar_fps,
            &t.opciones,
            &t.captura,
            &t.pantalla_completa,
            &t.musica,
        ] {
            assert!(nombre_a_tecla(n).is_some(), "{n}");
        }
        // Como en el cliente viejo, salir no tiene tecla (F12 es la captura).
        assert!(t.salir.is_empty());
    }
}
