//! Sonidos nuevos del cliente (`cliente-editado/WAV/<n>.wav`), D-436.
//!
//! El servidor manda el sonido como un byte (`PlayWave`, `ServerPacket::PlayWave { wave: u8 }`,
//! igual que el cliente VB6), así que un sonido nuevo tiene que usar un número de 1 a 255, y
//! en `Cliente/Recursos/WAV/` ya están todos. Se usan los números cuyo archivo es una **copia
//! exacta** de otro (p. ej. `87.wav`, `106.wav`, `214.wav` y `242.wav` son el mismo archivo que
//! `83.wav`) y que no usa nada más: el sonido original sigue estando en el otro número, y el
//! cliente VB6 (que no recibe `cliente-editado/`) sigue sonando como antes con sus archivos.
//!
//! Al publicar el parche del cliente, `ao-publicar graficos-nuevos` ([`crate::nuevos::aplicar`])
//! copia estos `.wav` a `Recursos/WAV/` de la carpeta que se publica ([`aplicar`]). Antes de
//! copiar, [`planear`] comprueba que cada número sea de 1 a 255, que el archivo sea un WAV
//! (`RIFF`/`WAVE`) y que, si el cliente ya tiene ese número, su contenido siga estando en otro
//! archivo del cliente que no se reemplaza: nunca se pierde un sonido original.
//!
//! Los números de más de 255 tienen que ser libres: los elige el propio cliente nuevo (los
//! cascos de la montura, 374 y 375) o, desde D-448, los manda el servidor al cliente nuevo con
//! `PaqueteExtra::SonidoExt` (hechizos, criaturas y pociones con sonido propio, 400 en
//! adelante; el VB6 oye el sonido original de `ao_game::sonidos::RESPALDO`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Carpeta de los sonidos nuevos dentro de `cliente-editado/`.
pub const CARPETA: &str = "WAV";
/// Carpeta de los sonidos en el cliente.
pub const CARPETA_CLIENTE: &str = "Recursos/WAV";

/// Número más alto de un sonido (`Integer` de VB6).
pub const MAXIMO: u16 = 32767;
/// Hasta acá los puede mandar `PlayWave` (un byte); los demás van con `SonidoExt` (D-448).
pub const MAXIMO_SERVIDOR: u16 = 255;

/// Un sonido nuevo listo para copiar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WavNuevo {
    /// Número (`<n>.wav`, el `WAV=` de `Hechizos.dat`).
    pub num: u16,
    /// Archivo en `cliente-editado/WAV/`.
    pub origen: PathBuf,
    /// `Some(m)`: reemplaza un archivo del cliente que es copia exacta de `m.wav` (o del
    /// archivo `m`), que queda. `None`: el cliente no tenía ese número (o ya tiene este mismo
    /// archivo).
    pub copia_de: Option<String>,
}

/// Los `.wav` de `nuevos/WAV/` (vacío si no hay carpeta), validados contra `cliente_wav`
/// (`Recursos/WAV/` del cliente). No escribe nada.
pub fn planear(cliente_wav: &Path, nuevos: &Path) -> Result<Vec<WavNuevo>, String> {
    let dir = crate::buscar(nuevos, CARPETA);
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut propios: BTreeMap<u16, PathBuf> = BTreeMap::new();
    for e in rd.flatten() {
        let p = e.path();
        let nombre = e.file_name().to_string_lossy().to_string();
        let Some(base) = nombre.strip_suffix(".wav").or_else(|| nombre.strip_suffix(".WAV")) else {
            continue;
        };
        let num: u16 = match base.parse() {
            Ok(n) if (1..=MAXIMO).contains(&n) => n,
            _ => return Err(format!("{CARPETA}/{nombre}: el nombre tiene que ser un número de 1 a {MAXIMO}")),
        };
        let b = std::fs::read(&p).map_err(|e| format!("{}: {e}", p.display()))?;
        if b.len() < 44 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
            return Err(format!("{CARPETA}/{nombre}: no es un archivo WAV"));
        }
        if propios.insert(num, p).is_some() {
            return Err(format!("{CARPETA}/{num}.wav está repetido"));
        }
    }
    // Los archivos del cliente, por contenido.
    let mut cliente: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    if let Ok(rd) = std::fs::read_dir(cliente_wav) {
        for e in rd.flatten() {
            let nombre = e.file_name().to_string_lossy().to_string();
            if let Some(base) = nombre.strip_suffix(".wav").or_else(|| nombre.strip_suffix(".WAV")) {
                if let Ok(b) = std::fs::read(e.path()) {
                    cliente.insert(base.to_string(), b);
                }
            }
        }
    }
    let reemplazados: Vec<String> = propios.keys().map(|n| n.to_string()).collect();
    let mut plan = Vec::new();
    for (num, origen) in propios {
        let clave = num.to_string();
        let nuevo = std::fs::read(&origen).map_err(|e| format!("{}: {e}", origen.display()))?;
        let copia_de = match cliente.get(&clave) {
            None => None,
            // Ya aplicado (volver a correrlo no cambia nada).
            Some(actual) if *actual == nuevo => None,
            Some(actual) => {
                let otro = cliente
                    .iter()
                    .find(|(k, b)| *k != &clave && !reemplazados.contains(k) && *b == actual)
                    .map(|(k, _)| k.clone());
                match otro {
                    Some(o) => Some(o),
                    None => {
                        return Err(format!(
                            "{CARPETA}/{num}.wav reemplazaría un sonido original del cliente \
                             ({CARPETA_CLIENTE}/{num}.wav no es copia de otro archivo que quede)"
                        ))
                    }
                }
            }
        };
        plan.push(WavNuevo { num, origen, copia_de });
    }
    Ok(plan)
}

/// Copia los sonidos nuevos de `nuevos/WAV/` a `Recursos/WAV/` de `cliente` (la carpeta que se
/// publica). Devuelve cuántos copió.
pub fn aplicar(cliente: &Path, nuevos: &Path) -> Result<usize, String> {
    let destino = crate::buscar(cliente, CARPETA_CLIENTE);
    let plan = planear(&destino, nuevos)?;
    if plan.is_empty() {
        return Ok(0);
    }
    std::fs::create_dir_all(&destino).map_err(|e| format!("{}: {e}", destino.display()))?;
    for w in &plan {
        // Mismo nombre que el original si existe con otras mayúsculas.
        let p = crate::buscar(&destino, &format!("{}.wav", w.num));
        std::fs::copy(&w.origen, &p).map_err(|e| format!("{} -> {}: {e}", w.origen.display(), p.display()))?;
    }
    Ok(plan.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(dato: u8) -> Vec<u8> {
        let mut w = b"RIFF\0\0\0\0WAVEfmt ".to_vec();
        w.extend_from_slice(&[0u8; 28]);
        w.push(dato);
        w
    }

    fn carpeta(nombre: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ao-recursos-wav-{nombre}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn copia_sin_perder_originales() {
        let d = carpeta("copia");
        let (cli, ed) = (d.join("cliente"), d.join("editado"));
        std::fs::create_dir_all(cli.join("Recursos/WAV")).unwrap();
        std::fs::create_dir_all(ed.join("WAV")).unwrap();
        // 83 y 87 son el mismo archivo; 90 es único.
        std::fs::write(cli.join("Recursos/WAV/83.wav"), wav(1)).unwrap();
        std::fs::write(cli.join("Recursos/WAV/87.wav"), wav(1)).unwrap();
        std::fs::write(cli.join("Recursos/WAV/90.wav"), wav(2)).unwrap();
        std::fs::write(ed.join("WAV/87.wav"), wav(9)).unwrap();
        std::fs::write(ed.join("WAV/250.wav"), wav(8)).unwrap();
        let plan = planear(&cli.join("Recursos/WAV"), &ed).unwrap();
        assert_eq!(plan.len(), 2);
        assert_eq!(plan[0].copia_de.as_deref(), Some("83"));
        assert_eq!(plan[1].copia_de, None);
        assert_eq!(aplicar(&cli, &ed).unwrap(), 2);
        assert_eq!(std::fs::read(cli.join("Recursos/WAV/87.wav")).unwrap(), wav(9));
        assert_eq!(std::fs::read(cli.join("Recursos/WAV/250.wav")).unwrap(), wav(8));
        assert_eq!(std::fs::read(cli.join("Recursos/WAV/83.wav")).unwrap(), wav(1));
        // Aplicarlo de nuevo no cambia nada.
        assert_eq!(aplicar(&cli, &ed).unwrap(), 2);

        // Un original único no se pisa.
        std::fs::write(ed.join("WAV/90.wav"), wav(7)).unwrap();
        assert!(planear(&cli.join("Recursos/WAV"), &ed).unwrap_err().contains("90.wav"));
        std::fs::remove_file(ed.join("WAV/90.wav")).unwrap();
        // Dos copias entre sí reemplazadas a la vez: se perdería el sonido.
        std::fs::write(ed.join("WAV/83.wav"), wav(6)).unwrap();
        assert!(planear(&cli.join("Recursos/WAV"), &ed).is_err());
        std::fs::remove_file(ed.join("WAV/83.wav")).unwrap();
        // Números inválidos o archivos que no son WAV.
        std::fs::write(ed.join("WAV/40000.wav"), wav(5)).unwrap();
        assert!(planear(&cli.join("Recursos/WAV"), &ed).is_err());
        std::fs::remove_file(ed.join("WAV/40000.wav")).unwrap();
        std::fs::write(ed.join("WAV/0.wav"), wav(5)).unwrap();
        assert!(planear(&cli.join("Recursos/WAV"), &ed).is_err());
        std::fs::remove_file(ed.join("WAV/0.wav")).unwrap();
        std::fs::write(ed.join("WAV/251.wav"), b"ID3 no es wav").unwrap();
        assert!(planear(&cli.join("Recursos/WAV"), &ed).is_err());
        std::fs::remove_dir_all(&d).unwrap();
    }

    #[test]
    fn sin_carpeta_no_hace_nada() {
        let d = carpeta("vacia");
        std::fs::create_dir_all(&d).unwrap();
        assert_eq!(aplicar(&d, &d).unwrap(), 0);
        std::fs::remove_dir_all(&d).unwrap();
    }

    fn raiz() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
    }

    /// Los sonidos de `cliente-editado/WAV/` entran en el cliente sin pisar ningún original.
    #[test]
    fn los_sonidos_de_cliente_editado_entran_en_el_cliente() {
        let cli = raiz().join("Cliente/Recursos/WAV");
        if !cli.is_dir() {
            return;
        }
        let plan = planear(&cli, &raiz().join("cliente-editado")).unwrap();
        for w in &plan {
            let b = std::fs::read(&w.origen).unwrap();
            // PCM 16 bits mono 22050 Hz, como los demás sonidos nuevos del juego.
            assert_eq!(&b[20..24], &[1, 0, 1, 0], "{}: PCM mono", w.num);
            assert_eq!(u32::from_le_bytes(b[24..28].try_into().unwrap()), 22050, "{}", w.num);
            assert_eq!(u16::from_le_bytes([b[34], b[35]]), 16, "{}", w.num);
            assert!(b.len() < 200_000, "{}: {} bytes", w.num, b.len());
        }
    }

    /// Cada `WAV=` de `datos-editados/Dat/Hechizos.dat` existe en el cliente o en
    /// `cliente-editado/WAV/`, y los hechizos que usan un sonido nuevo de D-436 no lo comparten
    /// con otro de distinto propósito.
    #[test]
    fn los_hechizos_tienen_sus_sonidos() {
        let hech = raiz().join("datos-editados/Dat/Hechizos.dat");
        let cli = raiz().join("Cliente/Recursos/WAV");
        if !hech.is_file() || !cli.is_dir() {
            return;
        }
        let ini = vb6compat::ini::IniReader::load(&hech).unwrap();
        let db = ao_data::spells::load_spells_from(&ini);
        let nuevos: Vec<u16> = planear(&cli, &raiz().join("cliente-editado"))
            .unwrap()
            .iter()
            .map(|w| w.num)
            .collect();
        let mut por_wav: BTreeMap<i16, Vec<(usize, String)>> = BTreeMap::new();
        for (i, s) in db.spells.iter().enumerate() {
            if s.wav <= 0 {
                continue;
            }
            // D-448: los de más de 255 los manda `SonidoExt` y tienen que estar en `cliente-editado`.
            assert!(
                s.wav <= 255 || nuevos.contains(&(s.wav as u16)),
                "HECHIZO{} ({}): WAV={} no está en cliente-editado/WAV",
                i + 1,
                s.nombre,
                s.wav
            );
            let esta = crate::buscar(&cli, &format!("{}.wav", s.wav)).is_file()
                || nuevos.contains(&(s.wav as u16));
            assert!(esta, "HECHIZO{} ({}): falta {}.wav", i + 1, s.nombre, s.wav);
            por_wav.entry(s.wav).or_default().push((i + 1, s.nombre.trim().to_string()));
        }
        // Sonidos nuevos compartidos a propósito (mismo efecto).
        let compartido = |w: i16, hs: &[(usize, String)]| match w {
            245 => hs.iter().all(|(_, n)| n.starts_with("Metamorfosis")),
            203 => hs.iter().all(|(n, _)| [9, 81].contains(n)), // Paralizar y Mirada penetrante
            _ => false,
        };
        for &n in nuevos.iter().filter(|&&n| n <= MAXIMO_SERVIDOR) {
            let hs = por_wav.get(&(n as i16)).cloned().unwrap_or_default();
            assert!(!hs.is_empty(), "cliente-editado/WAV/{n}.wav no lo usa ningún hechizo");
            assert!(hs.len() == 1 || compartido(n as i16, &hs), "{n}.wav lo comparten {hs:?}");
        }
        // La poción violeta suena como "Curar veneno" (D-420), que ahora tiene sonido propio.
        assert!(nuevos.contains(&(db.spells[0].wav as u16)), "Curar veneno: WAV={}", db.spells[0].wav);
    }
}
