//! Archivos chicos de `Dat/` que carga `Sub Main` (General.bas:194):
//! MOTD, BanIps, spawn list del entrenador, nombres prohibidos, apuestas, listas de herrería y
//! carpintería, y sonidos de mapas.
//!
//! Estas rutinas no tienen `On Error` propio: un error sube a `Main` (`On Error Resume Next`) y
//! aborta la rutina dejando lo ya cargado. Por eso llenan su destino in situ y devuelven
//! `VbResult<()>`.

use crate::conv::{vi, vl};
use crate::paths::DataPaths;
use std::path::Path;
use vb6compat::encoding::decode_text_file;
use vb6compat::ini::{line_input_split, ProfileFile};
use vb6compat::num::csng;
use vb6compat::strings::{is_numeric, val};
use vb6compat::{VbError, VbResult};

/// `tMotd`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MotdLine {
    pub texto: String,
    pub formato: String,
}

/// `LoadMotd` (FileIO.bas:388). Si `NumLines = 0` no toca `MOTD`.
pub fn load_motd(paths: &DataPaths, motd: &mut Vec<MotdLine>) -> VbResult<()> {
    let p = ProfileFile::load(&paths.state_read("Dat/Motd.ini"));
    let max_lines = vi(&p.get("INIT", "NumLines"))?;
    if max_lines == 0 {
        return Ok(());
    }
    if max_lines < 0 {
        return Err(VbError::SubscriptOutOfRange);
    }
    *motd = (1..=max_lines)
        .map(|i| MotdLine {
            texto: p.get("Motd", &format!("Line{i}")),
            formato: String::new(),
        })
        .collect();
    Ok(())
}

/// Lee un archivo de texto con `Line Input` hasta EOF. `Open ... For Input` de un archivo
/// inexistente da error 53.
pub fn read_lines(path: &Path) -> VbResult<Vec<String>> {
    let b = std::fs::read(path).map_err(|_| VbError::FileNotFound)?;
    Ok(line_input_split(&decode_text_file(&b)))
}

/// `BanIpCargar` (Admin.bas:340): una IP por línea en `Dat/BanIps.dat`.
pub fn load_ban_ips(paths: &DataPaths) -> VbResult<Vec<String>> {
    read_lines(&paths.state_read("Dat/BanIps.dat"))
}

/// `CargarForbidenWords` (FileIO.bas:237): `Dat/NombresInvalidos.txt`.
/// `ReDim ForbidenNames(1 To 0)` con archivo vacío ⇒ error 9.
pub fn load_forbidden_names(paths: &DataPaths) -> VbResult<Vec<String>> {
    let v = read_lines(&paths.data("Dat/NombresInvalidos.txt"))?;
    if v.is_empty() {
        return Err(VbError::SubscriptOutOfRange);
    }
    Ok(v)
}

/// `tCriaturasEntrenador`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CriaturaEntrenador {
    pub npc_index: i16,
    pub npc_name: String,
    pub tmp_index: i16,
}

/// `CargarSpawnList` (FileIO.bas:119). `SpawnList(0 To N)`: el índice 0 queda vacío.
pub fn load_spawn_list(paths: &DataPaths, list: &mut Vec<CriaturaEntrenador>) -> VbResult<()> {
    let p = ProfileFile::load(&paths.data("Dat/Invokar.dat"));
    let n = vi(&p.get("INIT", "NumNPCs"))?;
    if n < 0 {
        return Err(VbError::SubscriptOutOfRange);
    }
    *list = vec![CriaturaEntrenador::default(); n as usize + 1];
    for (i, item) in list.iter_mut().enumerate().skip(1) {
        item.npc_index = vi(&p.get("LIST", &format!("NI{i}")))?;
        item.npc_name = p.get("LIST", &format!("NN{i}"));
    }
    Ok(())
}

/// `tAPuestas`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Apuestas {
    pub ganancias: i32,
    pub perdidas: i32,
    pub jugadas: i32,
}

/// `CargaApuestas` (FileIO.bas:2104).
pub fn load_apuestas(paths: &DataPaths, a: &mut Apuestas) -> VbResult<()> {
    let p = ProfileFile::load(&paths.state_read("Dat/apuestas.dat"));
    a.ganancias = vl(&p.get("Main", "Ganancias"))?;
    a.perdidas = vl(&p.get("Main", "Perdidas"))?;
    a.jugadas = vl(&p.get("Main", "Jugadas"))?;
    Ok(())
}

/// Lista `X(1 To N) As Integer` leída de `[INIT] count_key` + `[prefixN] Index`
/// (`LoadArmasHerreria`, `LoadArmadurasHerreria`, `LoadObjCarpintero`).
fn load_index_list(
    paths: &DataPaths,
    file: &str,
    count_key: &str,
    prefix: &str,
    out: &mut Vec<i16>,
) -> VbResult<()> {
    let p = ProfileFile::load(&paths.data(file));
    let n = vi(&p.get("INIT", count_key))?;
    // ReDim Preserve X(1 To N) con N < 1 ⇒ error 9.
    if n < 1 {
        return Err(VbError::SubscriptOutOfRange);
    }
    out.resize(n as usize, 0);
    for lc in 1..=n as usize {
        out[lc - 1] = vi(&p.get(&format!("{prefix}{lc}"), "Index"))?;
    }
    Ok(())
}

/// `LoadArmasHerreria` (FileIO.bas:577).
pub fn load_armas_herreria(paths: &DataPaths, out: &mut Vec<i16>) -> VbResult<()> {
    load_index_list(paths, "Dat/ArmasHerrero.dat", "NumArmas", "Arma", out)
}

/// `LoadArmadurasHerreria` (FileIO.bas:591).
pub fn load_armaduras_herreria(paths: &DataPaths, out: &mut Vec<i16>) -> VbResult<()> {
    load_index_list(
        paths,
        "Dat/ArmadurasHerrero.dat",
        "NumArmaduras",
        "Armadura",
        out,
    )
}

/// `LoadObjCarpintero` (FileIO.bas:648).
pub fn load_obj_carpintero(paths: &DataPaths, out: &mut Vec<i16>) -> VbResult<()> {
    load_index_list(paths, "Dat/ObjCarpintero.dat", "NumObjs", "Obj", out)
}

/// Lista de recetas de CoverAO V0.9 que el VB6 no tiene (`ObjDruida.dat`, `ObjSastre.dat`,
/// D-163/D-164): si el archivo no existe queda vacía (sin error), como `[INIT] NumObjs=0`.
fn load_index_list_opcional(paths: &DataPaths, file: &str, out: &mut Vec<i16>) -> VbResult<()> {
    out.clear();
    if !paths.data(file).exists() {
        return Ok(());
    }
    let p = ProfileFile::load(&paths.data(file));
    let n = vi(&p.get("INIT", "NumObjs")).unwrap_or(0).max(0);
    for lc in 1..=n as usize {
        out.push(vi(&p.get(&format!("Obj{lc}"), "Index"))?);
    }
    Ok(())
}

/// `LoadObjDruida` de V0.9 (FileIO.bas:714): pociones de Alquimia (D-163).
pub fn load_obj_druida(paths: &DataPaths, out: &mut Vec<i16>) -> VbResult<()> {
    load_index_list_opcional(paths, "Dat/ObjDruida.dat", out)
}

/// `LoadObjSastre` de V0.9 (FileIO.bas:728): ropa de Sastrería (D-164).
pub fn load_obj_sastre(paths: &DataPaths, out: &mut Vec<i16>) -> VbResult<()> {
    load_index_list_opcional(paths, "Dat/ObjSastre.dat", out)
}

/// `p_tSoundMapInfo` (clsMapSoundManager.cls).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SoundMapInfo {
    pub cantidad: i16,
    pub sound_index: Vec<i16>,
    pub flags: Vec<i32>,
    pub probabilidad: Vec<f32>,
}

/// `LoadSoundMapInfo` (clsMapSoundManager.cls:66): `[SONIDOS] Cantidad` de cada `MapaN.dat`.
pub fn load_sound_map_info(
    paths: &DataPaths,
    map_path: &str,
    num_maps: i16,
) -> VbResult<Vec<SoundMapInfo>> {
    let mut out = vec![SoundMapInfo::default(); num_maps.max(0) as usize];
    for i in 1..=num_maps.max(0) as usize {
        let p = ProfileFile::load(&paths.data(&format!("{map_path}MAPA{i}.dat")));
        let temps = p.get("SONIDOS", "Cantidad");
        let m = &mut out[i - 1];
        if is_numeric(&temps) {
            m.cantidad = vi(&temps)?;
            if m.cantidad < 1 {
                // ReDim (1 To 0) ⇒ error 9; aborta la carga entera.
                return Err(VbError::SubscriptOutOfRange);
            }
            for j in 1..=m.cantidad {
                let s = format!("SONIDO{j}");
                m.flags.push(vl(&p.get(&s, "Flags"))?);
                m.probabilidad.push(csng(val(&p.get(&s, "Probabilidad")))?);
                m.sound_index.push(vi(&p.get(&s, "Sonido"))?);
            }
        } else {
            m.cantidad = 0;
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> DataPaths {
        DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        )
    }

    #[test]
    fn misc_reales() {
        let p = paths();
        let mut armas = Vec::new();
        load_armas_herreria(&p, &mut armas).unwrap();
        assert_eq!(armas.len(), 27);
        assert_eq!(&armas[..3], &[402, 619, 402]);
        let mut armaduras = Vec::new();
        load_armaduras_herreria(&p, &mut armaduras).unwrap();
        assert_eq!(armaduras, vec![391]);
        let mut carp = Vec::new();
        load_obj_carpintero(&p, &mut carp).unwrap();
        assert_eq!(carp.len(), 31);
        assert_eq!(&carp[..2], &[480, 551]);

        let mut sl = Vec::new();
        load_spawn_list(&p, &mut sl).unwrap();
        assert_eq!(sl.len(), 12);
        assert_eq!(sl[1].npc_index, 553);
        assert_eq!(sl[1].npc_name, "Medusa CoverAO");
        assert_eq!(sl[2].npc_index, 578);

        let fb = load_forbidden_names(&p).unwrap();
        assert_eq!(fb[0], "LoBoNeGrO");
        assert_eq!(fb.last().unwrap(), "maanakia");

        let ips = load_ban_ips(&p).unwrap();
        assert_eq!(ips[0], "201.255.28.125");

        let mut a = Apuestas::default();
        load_apuestas(&p, &mut a).unwrap();
        assert_eq!(
            a,
            Apuestas {
                ganancias: 58441957,
                perdidas: 51113938,
                jugadas: 239761
            }
        );

        let mut motd = Vec::new();
        load_motd(&p, &mut motd).unwrap();
        assert_eq!(motd.len(), 1);

        let snd = load_sound_map_info(&p, "\\Maps\\", 851).unwrap();
        assert!(snd.iter().all(|m| m.cantidad == 0));
    }
}
