//! Carga de todos los datos en el orden de `Sub Main` (General.bas:194).
//!
//! `Main` tiene `On Error Resume Next`: si una rutina sin manejador propio falla, se aborta esa
//! rutina y se sigue con la siguiente. [`GameData::load`] hace lo mismo y junta los errores en
//! [`GameData::load_errors`] para loguearlos.

use crate::balance::{load_balance, Balance};
use crate::maps::{load_all_maps, load_all_maps_backup, load_map_dat, LoadedMap};
use crate::misc::*;
use crate::objs::{load_objs, ObjDb};
use crate::paths::DataPaths;
use crate::server_ini::ServerIni;
use crate::spells::{load_spells, SpellDb};
use vb6compat::ini::{IniReader, ProfileFile};
use vb6compat::strings::{cint_str, is_numeric};

/// Encabezado de un clan en `guilds/guildsinfo.inf` (`LoadGuildsDB`, modGuilds.bas:82).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuildHeader {
    pub name: String,
    /// `String2Alineacion` (0 si no matchea: el `Select Case` no asigna).
    pub alineacion: i32,
}

/// `String2Alineacion` (modGuilds.bas:588).
pub fn string_to_alineacion(s: &str) -> i32 {
    match s {
        "Neutro" => 3,
        "Legión oscura" => 1,
        "Armada Real" => 5,
        "Game Masters" => 6,
        "Legal" => 4,
        "Criminal" => 2,
        // D-612: no está en el VB6.
        "Milicia" => 7,
        _ => 0,
    }
}

/// `LoadGuildsDB`.
pub fn load_guilds_db(paths: &DataPaths) -> vb6compat::VbResult<Vec<GuildHeader>> {
    let f = ProfileFile::load(&paths.state_read("guilds/guildsinfo.inf"));
    let cant = f.get("INIT", "nroGuilds");
    let n = if is_numeric(&cant) {
        cint_str(&cant)?
    } else {
        0
    };
    Ok((1..=n.max(0))
        .map(|i| GuildHeader {
            name: f.get(&format!("GUILD{i}"), "GUILDNAME"),
            alineacion: string_to_alineacion(&f.get(&format!("GUILD{i}"), "Alineacion")),
        })
        .collect())
}

/// Todos los datos estáticos que carga el servidor al arrancar.
#[derive(Debug, Default)]
pub struct GameData {
    pub motd: Vec<MotdLine>,
    pub ban_ips: Vec<String>,
    pub guilds: Vec<GuildHeader>,
    pub spawn_list: Vec<CriaturaEntrenador>,
    pub forbidden_names: Vec<String>,
    pub server_ini: ServerIni,
    pub apuestas: Apuestas,
    /// `LeerNPCs` (clsIniReader de `Dat/NPCs.dat`), usado por `OpenNPC`.
    pub npcs_dat: Option<IniReader>,
    pub objs: ObjDb,
    pub spells: SpellDb,
    pub armas_herrero: Vec<i16>,
    pub armaduras_herrero: Vec<i16>,
    pub obj_carpintero: Vec<i16>,
    /// `Dat/ObjDruida.dat` (pociones de Alquimia, D-163). Vacío si no existe.
    pub obj_druida: Vec<i16>,
    /// `Dat/ObjSastre.dat` (ropa de Sastrería, D-164). Vacío si no existe.
    pub obj_sastre: Vec<i16>,
    pub balance: Balance,
    pub num_maps: i16,
    pub map_path: String,
    pub maps: Vec<LoadedMap>,
    pub map_sounds: Vec<SoundMapInfo>,
    /// Todas las ciudades de `Dat/Ciudades.Dat` (D-074; el VB6 sólo lee `[NIX]`).
    pub ciudades: Vec<crate::ciudades::Ciudad>,
    /// Facción de cada mapa de ciudad (`Dat/CiudadesFaccion.dat`, D-075). Vacío si no existe.
    pub ciudades_faccion: std::collections::BTreeMap<i16, crate::ciudades::CiudadMapa>,
    /// `[DEFENSA]` de `Dat/CiudadesFaccion.dat` (D-120): guardias defensores.
    pub defensa_guardias: crate::ciudades::DefensaGuardias,
    /// `Dat/Quests.dat` (D-190). Vacío si no existe.
    pub quests: crate::quests::QuestDb,
    /// D-562: el tutorial guiado.
    pub tutorial: crate::tutorial::Tutorial,
    /// `Dat/Niveles.dat` (D-506). `None` = la curva del VB6.
    pub niveles: Option<crate::niveles::Niveles>,
    /// `Dat/DropGlobal.dat` (D-528). `None` = no hay, como en el VB6.
    pub drop_global: Option<crate::drop_global::DropGlobal>,
    /// D-663: el Cofre de la Legión.
    pub cofre_legion: Option<crate::cofre_legion::CofreLegion>,
    /// `Dat/Clanes.dat` (D-528). `None` = los requisitos del VB6.
    pub fundar_clan: Option<crate::clanes::FundarClan>,
    /// D-530: las reglas de los clanes con roles (`Dat/Clanes.dat`).
    pub reglas_clan: crate::clanes::ReglasClan,
    pub tienda: crate::tienda::Tienda,
    /// D-540: `Dat/Trabajo.dat`.
    pub trabajo: crate::trabajo::ReglasTrabajo,
    /// Errores no fatales (cada uno abortó la rutina indicada).
    pub load_errors: Vec<String>,
}

impl GameData {
    /// Carga en el orden de `Main`. `overrides` reemplaza intervalos de `Server.ini`.
    pub fn load(paths: &DataPaths, overrides: &dyn Fn(&str) -> Option<i64>) -> Self {
        let mut d = GameData::default();
        let err = d_err;
        macro_rules! step {
            ($what:expr, $e:expr) => {
                if let Err(e) = $e {
                    d.load_errors.push(err($what, format!("{e:?}")));
                }
            };
        }
        step!("LoadMotd", load_motd(paths, &mut d.motd));
        step!("BanIpCargar", load_ban_ips(paths).map(|v| d.ban_ips = v));
        step!("LoadGuildsDB", load_guilds_db(paths).map(|v| d.guilds = v));
        step!("CargarSpawnList", load_spawn_list(paths, &mut d.spawn_list));
        step!(
            "CargarForbidenWords",
            load_forbidden_names(paths).map(|v| d.forbidden_names = v)
        );
        step!(
            "LoadSini",
            ServerIni::load(paths, overrides).map(|v| d.server_ini = v)
        );
        step!("CargaApuestas", load_apuestas(paths, &mut d.apuestas));
        step!(
            "CargaNpcsDat",
            IniReader::load(&paths.data("Dat/NPCs.dat")).map(|r| d.npcs_dat = Some(r))
        );
        match load_objs(paths) {
            Ok(o) => {
                if let Some((i, e)) = o.error {
                    d.load_errors
                        .push(err("LoadOBJData", format!("objeto {i}: {e:?}")));
                }
                d.objs = o;
            }
            Err(e) => d.load_errors.push(err("LoadOBJData", e.to_string())),
        }
        match load_spells(paths) {
            Ok(s) => {
                if let Some((i, e)) = s.error {
                    d.load_errors
                        .push(err("CargarHechizos", format!("hechizo {i}: {e:?}")));
                }
                d.spells = s;
            }
            Err(e) => d.load_errors.push(err("CargarHechizos", e.to_string())),
        }
        step!(
            "LoadArmasHerreria",
            load_armas_herreria(paths, &mut d.armas_herrero)
        );
        step!(
            "LoadArmadurasHerreria",
            load_armaduras_herreria(paths, &mut d.armaduras_herrero)
        );
        step!(
            "LoadObjCarpintero",
            load_obj_carpintero(paths, &mut d.obj_carpintero)
        );
        step!("LoadObjDruida", load_obj_druida(paths, &mut d.obj_druida));
        step!("LoadObjSastre", load_obj_sastre(paths, &mut d.obj_sastre));
        step!("LoadBalance", load_balance(paths, &mut d.balance));
        let maps = if d.server_ini.boot_del_backup != 0 {
            load_all_maps_backup(paths)
        } else {
            load_all_maps(paths)
        };
        step!("LoadMapData", maps.map(|m| d.maps = m));
        for (i, m) in d.maps.iter().enumerate() {
            if !m.exists {
                d.load_errors
                    .push(err("CargarMapa", format!("no existe Mapa{}.csm", i + 1)));
            } else if let Some(e) = m.error {
                d.load_errors.push(err(
                    "CargarMapa",
                    format!("Error cargando mapa: {} {e:?}", i + 1),
                ));
            }
        }
        if let Ok((n, mp)) = load_map_dat(paths) {
            d.num_maps = n;
            d.map_path = mp;
        }
        step!(
            "LoadSoundMapInfo",
            load_sound_map_info(paths, &d.map_path, d.num_maps).map(|v| d.map_sounds = v)
        );
        // No existe en el VB6 (D-074, D-075).
        d.ciudades = crate::ciudades::load_ciudades(paths);
        d.ciudades_faccion = crate::ciudades::load_ciudades_faccion(paths);
        d.defensa_guardias = crate::ciudades::load_defensa_guardias(paths);
        d.quests = crate::quests::load_quests(paths);
        d.tutorial = crate::tutorial::load_tutorial(paths);
        d.niveles = crate::niveles::load_niveles(paths);
        d.drop_global = crate::drop_global::load_drop_global(paths);
        d.fundar_clan = crate::clanes::load_fundar_clan(paths);
        d.reglas_clan = crate::clanes::load_reglas_clan(paths);
        d.trabajo = crate::trabajo::load_trabajo(paths);
        d.tienda = crate::tienda::load_tienda(paths);
        for p in &d.tienda.problemas {
            d.load_errors.push(err("LoadTienda", p.clone()));
        }
        match crate::cofre_legion::load_cofre_legion(paths) {
            Ok(c) => d.cofre_legion = c,
            Err(e) => d.load_errors.push(err("Cofres.dat", e)),
        }
        let nobjs = d.objs.objs.len() as i16;
        let npcs = d.npcs_dat.as_ref();
        d.quests.revisar(
            |n| npcs.map_or(true, |r| r.key_exists(&format!("NPC{n}"))),
            |o| o <= nobjs && !d.objs.objs[(o - 1) as usize].name.is_empty(),
        );
        for p in &d.quests.problemas {
            d.load_errors.push(err("LoadQuests", p.clone()));
        }
        d.tutorial.revisar(
            |n| npcs.map_or(true, |r| r.key_exists(&format!("NPC{n}"))),
            |o| o <= nobjs && !d.objs.objs[(o - 1) as usize].name.is_empty(),
            d.num_maps,
        );
        for p in &d.tutorial.problemas {
            d.load_errors.push(err("LoadTutorial", p.clone()));
        }
        d
    }
}

fn d_err(what: &str, e: String) -> String {
    format!("{what}: {e}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tarea 2.10: carga global de todos los datos reales sin errores.
    #[test]
    fn carga_global() {
        let p = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let d = GameData::load(&p, &|_| None);
        assert!(d.load_errors.is_empty(), "{:#?}", d.load_errors);
        assert_eq!(d.num_maps, 851);
        assert_eq!(d.maps.len(), 851);
        assert_eq!(d.objs.num(), 1596);
        assert_eq!(d.spells.num(), 124);
        assert_eq!(d.guilds.len(), 11);
        assert_eq!(d.guilds[2].name, "ImperiumAO Staff");
        assert_eq!(d.guilds[2].alineacion, 3);
        assert_eq!(d.guilds[0].name, "");
        let npcs = d.npcs_dat.as_ref().unwrap();
        assert!(npcs.key_exists("NPC1"));
        assert_eq!(d.server_ini.puerto, 7666);
    }
}
