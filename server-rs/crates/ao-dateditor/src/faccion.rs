//! `Dat/CiudadesFaccion.dat` (archivo de CoverAO, MIGRATION_LOG D-075): qué facción tiene cada
//! mapa de ciudad. Una sección por mapa:
//!
//! ```text
//! [MAPA1]
//! Faccion=Real        ; Real, Milicia, Caos o Neutral
//! Ciudad=Ullathorpe   ; nombre de la ciudad (si es una de Ciudades.Dat, da el hogar)
//! Segura=0            ; opcional: 0 = la zona no protege del PvP (sólo guardias)
//! ```
//!
//! Lo leen el servidor (`ao_data::ciudades::load_ciudades_faccion_from`) y `ao-publicar`
//! (mapa del mundo del cliente). Acá se listan, validan, agregan, cambian y quitan entradas
//! tocando sólo las líneas de esa sección.

use crate::inidoc::Doc;
use anyhow::{bail, Result};
use serde::Serialize;

/// Contenido con el que se empieza si el archivo todavía no existe.
pub const PLANTILLA: &str = "; Facción de cada ciudad (MIGRATION_LOG D-075). Lo lee el servidor Rust ([compat] ciudades_faccion)\r\n\
; y ao-publicar (mapa del mundo del cliente). El VB6 no lo usa.\r\n\
;\r\n\
; [MAPAn]   n = número de mapa\r\n\
; Faccion=  Real (Sagrada Orden: ciudadanos y Armada), Milicia (republicanos y Milicia),\r\n\
;           Caos (renegados y Fuerzas del Caos) o Neutral\r\n\
; Ciudad=   nombre de la ciudad. Si coincide con una sección de Ciudades.Dat (sin mirar\r\n\
;           mayúsculas ni tildes), los sacerdotes de este mapa dan esa ciudad como hogar (/HOGAR).\r\n\
; Segura=   1 (por defecto): los de la facción (o todos, si es Neutral) no pueden ser atacados\r\n\
;           por otros jugadores en este mapa. 0: sólo cuenta para los guardias (zona de la facción).\r\n";

/// Facciones válidas, como las escribe el archivo de ejemplo, con su explicación.
pub const FACCIONES: &[(&str, &str)] = &[
    ("Real", "Sagrada Orden: ciudadanos y Armada Real"),
    ("Milicia", "Milicia Republicana: republicanos y milicianos"),
    ("Caos", "Caos: renegados y Fuerzas del Caos"),
    ("Neutral", "Neutral: nadie puede atacar a nadie (si es segura)"),
];

/// Una entrada `[MAPAn]`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Entrada {
    pub mapa: i32,
    /// Nombre de la sección tal como está en el archivo.
    pub seccion: String,
    /// Lo escrito en `Faccion=`.
    pub faccion: String,
    pub ciudad: String,
    /// `Segura=` (si falta, `true`).
    pub segura: bool,
    /// Problemas que hacen que el servidor la ignore o la lea distinto.
    pub problemas: Vec<String>,
}

/// Facción normalizada (`Real`, `Milicia`, `Caos`, `Neutral`) si el servidor la entiende.
pub fn faccion_valida(s: &str) -> Option<&'static str> {
    ao_data::ciudades::Faccion::parse(s).map(|f| f.nombre())
}

/// Número de mapa de una sección `MAPAn` (sin mirar mayúsculas).
pub fn numero_de_seccion(nombre: &str) -> Option<i32> {
    let n = nombre.trim();
    if n.len() < 5 || !n[..4].eq_ignore_ascii_case("MAPA") {
        return None;
    }
    n[4..].trim().parse().ok()
}

/// Entradas del archivo, ordenadas por número de mapa.
pub fn listar(doc: &Doc) -> Vec<Entrada> {
    let mut v: Vec<Entrada> = Vec::new();
    for s in doc.secciones() {
        let Some(mapa) = numero_de_seccion(&s.nombre) else { continue };
        let val = |k: &str| doc.valor(&s.nombre, k);
        let faccion = val("Faccion").unwrap_or_default().trim().to_string();
        let ciudad = val("Ciudad").unwrap_or_default().trim().to_string();
        let segura = val("Segura").map_or(true, |x| vb6compat::strings::val(&x) != 0.0);
        let mut problemas = Vec::new();
        if faccion_valida(&faccion).is_none() {
            problemas.push(format!(
                "Faccion=\"{faccion}\" no es válida (Real, Milicia, Caos o Neutral): el servidor ignora este mapa"
            ));
        }
        if !(1..=32767).contains(&mapa) {
            problemas.push("número de mapa fuera de rango".into());
        }
        if v.iter().any(|e| e.mapa == mapa) {
            problemas.push(format!("el mapa {mapa} está repetido: vale la primera sección"));
        }
        v.push(Entrada {
            mapa,
            seccion: s.nombre.clone(),
            faccion,
            ciudad,
            segura,
            problemas,
        });
    }
    v.sort_by_key(|e| e.mapa);
    v
}

/// Revisa lo que se quiere guardar. Devuelve la facción normalizada.
pub fn validar(mapa: i32, faccion: &str, ciudad: &str) -> Result<&'static str> {
    if !(1..=32767).contains(&mapa) {
        bail!("el número de mapa tiene que estar entre 1 y 32767");
    }
    let Some(f) = faccion_valida(faccion) else {
        bail!("la facción tiene que ser Real, Milicia, Caos o Neutral");
    };
    if ciudad.contains(['\r', '\n', '[', ']', '=', ';']) {
        bail!("el nombre de la ciudad no puede tener saltos de línea ni [ ] = ;");
    }
    Ok(f)
}

/// Agrega o cambia `[MAPAn]`. `Segura=0` sólo se escribe si no es segura (si es segura se
/// quita la clave, que por defecto vale 1). Devuelve `true` si cambió algo.
pub fn guardar(doc: &mut Doc, mapa: i32, faccion: &str, ciudad: &str, segura: bool) -> Result<bool> {
    let f = validar(mapa, faccion, ciudad)?;
    let ciudad = ciudad.trim();
    let existente = doc
        .secciones()
        .into_iter()
        .find(|s| numero_de_seccion(&s.nombre) == Some(mapa))
        .map(|s| s.nombre);
    let Some(sec) = existente else {
        let mut cuerpo = vec![format!("Faccion={f}")];
        if !ciudad.is_empty() {
            cuerpo.push(format!("Ciudad={ciudad}"));
        }
        if !segura {
            cuerpo.push("Segura=0".into());
        }
        doc.agregar_seccion(&format!("[MAPA{mapa}]"), cuerpo);
        return Ok(true);
    };
    let mut cambio = false;
    // No reescribir "Faccion=real" si ya decía lo mismo con otras mayúsculas.
    let actual = doc.valor(&sec, "Faccion").unwrap_or_default();
    if faccion_valida(&actual) != Some(f) || actual.trim().is_empty() {
        cambio |= doc.set(&sec, "Faccion", f)?;
    }
    if ciudad.is_empty() {
        cambio |= doc.quitar(&sec, "Ciudad") > 0;
    } else if doc.valor(&sec, "Ciudad").map(|c| c.trim().to_string()).as_deref() != Some(ciudad) {
        cambio |= doc.set(&sec, "Ciudad", ciudad)?;
    }
    if segura {
        cambio |= doc.quitar(&sec, "Segura") > 0;
    } else {
        cambio |= doc.set(&sec, "Segura", "0")?;
    }
    Ok(cambio)
}

/// Quita `[MAPAn]`. Devuelve `false` si no estaba.
pub fn quitar(doc: &mut Doc, mapa: i32) -> bool {
    let secs: Vec<String> = doc
        .secciones()
        .into_iter()
        .filter(|s| numero_de_seccion(&s.nombre) == Some(mapa))
        .map(|s| s.nombre)
        .collect();
    let mut q = false;
    for s in secs {
        q |= doc.quitar_seccion(&s);
    }
    q
}

#[cfg(test)]
mod tests {
    use super::*;

    const EJEMPLO: &str = "; comentario\r\n\r\n[MAPA1]\r\nFaccion=Real\r\nCiudad=Ullathorpe\r\n\r\n[Mapa806]\r\nFaccion=milicia\r\nCiudad=Avanzada Republicana\r\nSegura=0\r\n\r\n[MAPA2]\r\nFaccion=xx\r\n";

    #[test]
    fn lista_y_problemas() {
        let d = Doc::parse(EJEMPLO.as_bytes());
        let l = listar(&d);
        assert_eq!(l.iter().map(|e| e.mapa).collect::<Vec<_>>(), vec![1, 2, 806]);
        assert_eq!((l[0].faccion.as_str(), l[0].ciudad.as_str(), l[0].segura), ("Real", "Ullathorpe", true));
        assert!(!l[2].segura);
        assert!(l[0].problemas.is_empty());
        assert_eq!(l[1].problemas.len(), 1);
        assert_eq!(numero_de_seccion("mapa12"), Some(12));
        assert_eq!(numero_de_seccion("INIT"), None);
    }

    #[test]
    fn agregar_cambiar_y_quitar_toca_solo_esa_seccion() {
        let mut d = Doc::parse(EJEMPLO.as_bytes());
        // Nuevo.
        assert!(guardar(&mut d, 34, "caos", "Nix", false).unwrap());
        let t = d.texto();
        assert!(t.ends_with("[MAPA34]\r\nFaccion=Caos\r\nCiudad=Nix\r\nSegura=0\r\n\r\n"), "{t:?}");
        // Cambiar: segura otra vez (se quita la clave) y otra ciudad.
        assert!(guardar(&mut d, 806, "Milicia", "Avanzada", true).unwrap());
        let l = listar(&d);
        let e = l.iter().find(|e| e.mapa == 806).unwrap();
        assert_eq!((e.faccion.as_str(), e.ciudad.as_str(), e.segura), ("milicia", "Avanzada", true));
        assert!(!d.texto().contains("Segura=0\r\n\r\n[MAPA2]"));
        // Sin cambios: no toca nada.
        let antes = d.texto();
        assert!(!guardar(&mut d, 1, "real", "Ullathorpe", true).unwrap());
        assert_eq!(d.texto(), antes);
        // Quitar.
        assert!(quitar(&mut d, 34));
        assert!(!quitar(&mut d, 34));
        assert!(listar(&d).iter().all(|e| e.mapa != 34));
        assert!(d.texto().starts_with("; comentario\r\n\r\n[MAPA1]\r\n"));
    }

    #[test]
    fn validacion() {
        assert!(validar(0, "Real", "").is_err());
        assert!(validar(1, "Imperio Galáctico", "").is_err());
        assert!(validar(1, "Real", "Nix=2").is_err());
        assert_eq!(validar(1, "neutral", "Tiama").unwrap(), "Neutral");
    }

    #[test]
    fn plantilla_se_lee_y_se_escribe() {
        let mut d = Doc::desde_texto(PLANTILLA);
        assert!(listar(&d).is_empty());
        guardar(&mut d, 1, "Real", "Ullathorpe", true).unwrap();
        let b = d.bytes().unwrap();
        // Windows-1252: "número" con é = 0xFA (ú).
        assert!(b.contains(&0xFA));
        let tmp = std::env::temp_dir().join(format!("ciudadesfaccion-{}.dat", std::process::id()));
        std::fs::write(&tmp, &b).unwrap();
        let leido = ao_data::ciudades::load_ciudades_faccion_from(&tmp);
        let _ = std::fs::remove_file(&tmp);
        assert_eq!(leido.len(), 1);
        assert_eq!(leido[&1].ciudad, "Ullathorpe");
    }
}
