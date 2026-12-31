//! Mapas `.csm` (formato Sinuhe) y `MapaN.dat`: port de `LoadMapData`/`CargarMapa`
//! (FileIO.bas:1193-1415).
//!
//! El VB6 lee con `Get #fh` estructuras empaquetadas (sin padding). Leer más allá del EOF en
//! modo Binary no da error: rellena con ceros; acá se replica igual.
//!
//! `CargarMapa` aplica las secciones en este orden: bloqueos, capas 2-4, triggers, partículas,
//! luces, objetos, NPCs, salidas, capa 1 e info. Tiene `On Error GoTo errh`: ante un error
//! (p.ej. coordenada fuera de 1..100 ⇒ error 9, o GrhIndex Long que no entra en Integer ⇒
//! error 6) se loguea y **el resto del mapa queda sin cargar**. [`load_map`] devuelve lo cargado
//! hasta el error y el error, para que el juego haga lo mismo.

use crate::consts::{X_MAX_MAP_SIZE, X_MIN_MAP_SIZE, Y_MAX_MAP_SIZE, Y_MIN_MAP_SIZE};
use crate::conv::vi;
use crate::paths::DataPaths;
use vb6compat::encoding::decode_cp1252;
use vb6compat::ini::ProfileFile;
use vb6compat::num::long_to_int;
use vb6compat::strings::{read_field, trim, val};
use vb6compat::{VbError, VbResult};

/// Encabezado `tMapHeader` (10 Long).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapHeader {
    pub numero_bloqueados: i32,
    /// `NumeroLayers(2 To 4)`
    pub numero_layers: [i32; 3],
    pub numero_triggers: i32,
    pub numero_luces: i32,
    pub numero_particulas: i32,
    pub numero_npcs: i32,
    pub numero_objs: i32,
    pub numero_te: i32,
}

/// `tMapSize`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapSize {
    pub x_max: i16,
    pub x_min: i16,
    pub y_max: i16,
    pub y_min: i16,
}

/// `tMapDat` (182 bytes). Los `String * N` se decodifican en Windows-1252 sin recortar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapDat {
    pub map_name: String,
    pub battle_mode: u8,
    pub backup_mode: u8,
    pub restrict_mode: String,
    pub music_number: String,
    pub zone: String,
    pub terrain: String,
    pub ambient: String,
    pub base_light: i32,
    pub letter_grh: i32,
    pub extra1: i32,
    pub extra2: i32,
    pub extra3: String,
}

/// `tDatosGrh`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatosGrh {
    pub x: i16,
    pub y: i16,
    pub grh_index: i32,
}

/// `tDatosLuces`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatosLuz {
    pub x: i16,
    pub y: i16,
    pub color: i32,
    pub rango: u8,
}

/// `tDatosObjs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatosObj {
    pub x: i16,
    pub y: i16,
    pub obj_index: i16,
    pub amount: i16,
}

/// `tDatosTE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatosTe {
    pub x: i16,
    pub y: i16,
    pub dest_m: i16,
    pub dest_x: i16,
    pub dest_y: i16,
}

/// Contenido crudo de un `.csm`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CsmFile {
    pub header: MapHeader,
    pub size: MapSize,
    pub dat: MapDat,
    /// `L1(XMin To XMax, YMin To YMax) As Long`, column-major (x varía más rápido).
    pub l1: Vec<i32>,
    pub bloqueados: Vec<(i16, i16)>,
    /// Capas 2, 3 y 4.
    pub layers: [Vec<DatosGrh>; 3],
    /// `tDatosTrigger` (x, y, trigger).
    pub triggers: Vec<(i16, i16, i16)>,
    /// `tDatosParticulas` (x, y, partícula); el server no las usa.
    pub particulas: Vec<(i16, i16, i32)>,
    pub luces: Vec<DatosLuz>,
    pub objs: Vec<DatosObj>,
    /// `tDatosNPC` (x, y, número de NPC).
    pub npcs: Vec<(i16, i16, i16)>,
    pub tes: Vec<DatosTe>,
    /// Bytes que sobraron al final (629 mapas los tienen; el VB6 los ignora).
    pub trailing: usize,
}

/// Lector que devuelve ceros pasado el EOF, como `Get` en modo Binary.
struct Rd<'a> {
    b: &'a [u8],
    p: usize,
}

impl Rd<'_> {
    fn bytes<const N: usize>(&mut self) -> [u8; N] {
        let mut out = [0u8; N];
        for (i, o) in out.iter_mut().enumerate() {
            *o = self.b.get(self.p + i).copied().unwrap_or(0);
        }
        self.p += N;
        out
    }
    fn u8(&mut self) -> u8 {
        self.bytes::<1>()[0]
    }
    fn i16(&mut self) -> i16 {
        i16::from_le_bytes(self.bytes())
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes(self.bytes())
    }
    fn fixed_str(&mut self, n: usize) -> String {
        let mut v = Vec::with_capacity(n);
        for _ in 0..n {
            v.push(self.u8());
        }
        decode_cp1252(&v)
    }
    /// `ReDim X(1 To n)`: n ≤ 0 no se lee nada (el VB6 sólo entra si `n > 0`).
    fn vec<T>(&mut self, n: i32, mut f: impl FnMut(&mut Self) -> T) -> Vec<T> {
        let n = n.max(0) as usize;
        let mut v = Vec::with_capacity(n.min(1 << 20));
        for _ in 0..n {
            v.push(f(self));
        }
        v
    }
}

impl CsmFile {
    /// Parsea el `.csm` igual que la secuencia de `Get` de `CargarMapa`.
    pub fn parse(b: &[u8]) -> VbResult<Self> {
        let mut r = Rd { b, p: 0 };
        let header = MapHeader {
            numero_bloqueados: r.i32(),
            numero_layers: [r.i32(), r.i32(), r.i32()],
            numero_triggers: r.i32(),
            numero_luces: r.i32(),
            numero_particulas: r.i32(),
            numero_npcs: r.i32(),
            numero_objs: r.i32(),
            numero_te: r.i32(),
        };
        let size = MapSize {
            x_max: r.i16(),
            x_min: r.i16(),
            y_max: r.i16(),
            y_min: r.i16(),
        };
        let dat = MapDat {
            map_name: r.fixed_str(64),
            battle_mode: r.u8(),
            backup_mode: r.u8(),
            restrict_mode: r.fixed_str(4),
            music_number: r.fixed_str(16),
            zone: r.fixed_str(16),
            terrain: r.fixed_str(16),
            ambient: r.fixed_str(16),
            base_light: r.i32(),
            letter_grh: r.i32(),
            extra1: r.i32(),
            extra2: r.i32(),
            extra3: r.fixed_str(32),
        };
        // ReDim L1(XMin To XMax, YMin To YMax): límites invertidos ⇒ error 9.
        if size.x_max < size.x_min || size.y_max < size.y_min {
            return Err(VbError::SubscriptOutOfRange);
        }
        let n1 = (size.x_max as i32 - size.x_min as i32 + 1)
            * (size.y_max as i32 - size.y_min as i32 + 1);
        let l1 = r.vec(n1, |r| r.i32());
        let h = header;
        let bloqueados = r.vec(h.numero_bloqueados, |r| (r.i16(), r.i16()));
        let grh = |r: &mut Rd| DatosGrh {
            x: r.i16(),
            y: r.i16(),
            grh_index: r.i32(),
        };
        let l2 = r.vec(h.numero_layers[0], grh);
        let l3 = r.vec(h.numero_layers[1], grh);
        let l4 = r.vec(h.numero_layers[2], grh);
        let triggers = r.vec(h.numero_triggers, |r| (r.i16(), r.i16(), r.i16()));
        let particulas = r.vec(h.numero_particulas, |r| (r.i16(), r.i16(), r.i32()));
        let luces = r.vec(h.numero_luces, |r| DatosLuz {
            x: r.i16(),
            y: r.i16(),
            color: r.i32(),
            rango: r.u8(),
        });
        let objs = r.vec(h.numero_objs, |r| DatosObj {
            x: r.i16(),
            y: r.i16(),
            obj_index: r.i16(),
            amount: r.i16(),
        });
        let npcs = r.vec(h.numero_npcs, |r| (r.i16(), r.i16(), r.i16()));
        let tes = r.vec(h.numero_te, |r| DatosTe {
            x: r.i16(),
            y: r.i16(),
            dest_m: r.i16(),
            dest_x: r.i16(),
            dest_y: r.i16(),
        });
        let trailing = b.len().saturating_sub(r.p);
        Ok(CsmFile {
            header,
            size,
            dat,
            l1,
            bloqueados,
            layers: [l2, l3, l4],
            triggers,
            particulas,
            luces,
            objs,
            npcs,
            tes,
            trailing,
        })
    }
}

/// `Obj` (ObjIndex, Amount).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ObjSlot {
    pub obj_index: i16,
    pub amount: i16,
}

/// `WorldPos`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct WorldPos {
    pub map: i16,
    pub x: i16,
    pub y: i16,
}

/// `MapBlock` (Declares.bas:1390).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapBlock {
    pub blocked: u8,
    /// `Graphic(1 To 4) As Integer` (índice 0 = capa 1).
    pub graphic: [i16; 4],
    pub user_index: i16,
    pub npc_index: i16,
    pub bot_index: i16,
    pub obj_info: ObjSlot,
    pub tile_exit: WorldPos,
    /// `Trigger As eTrigger` (Long).
    pub trigger: i32,
}

/// `MapInfo` (Declares.bas:1402).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapInfo {
    pub num_users: i16,
    pub music: String,
    pub name: String,
    pub start_pos: WorldPos,
    pub map_version: i16,
    pub seguro: u8,
    pub pk: bool,
    pub magia_sin_efecto: u8,
    pub no_encriptar_mp: u8,
    pub invi_sin_efecto: u8,
    pub resu_sin_efecto: u8,
    pub terreno: String,
    pub zona: String,
    pub restringir: String,
    pub backup: u8,
}

/// Tiles de un mapa: `MapData(map, 1 To 100, 1 To 100)`.
#[derive(Debug, Clone, PartialEq)]
pub struct MapTiles {
    tiles: Vec<MapBlock>,
}

impl Default for MapTiles {
    fn default() -> Self {
        let w = (X_MAX_MAP_SIZE - X_MIN_MAP_SIZE + 1) as usize;
        let h = (Y_MAX_MAP_SIZE - Y_MIN_MAP_SIZE + 1) as usize;
        Self {
            tiles: vec![MapBlock::default(); w * h],
        }
    }
}

impl MapTiles {
    fn idx(x: i32, y: i32) -> VbResult<usize> {
        if !(X_MIN_MAP_SIZE as i32..=X_MAX_MAP_SIZE as i32).contains(&x)
            || !(Y_MIN_MAP_SIZE as i32..=Y_MAX_MAP_SIZE as i32).contains(&y)
        {
            return Err(VbError::SubscriptOutOfRange);
        }
        let w = (X_MAX_MAP_SIZE - X_MIN_MAP_SIZE + 1) as i32;
        Ok(((y - Y_MIN_MAP_SIZE as i32) * w + (x - X_MIN_MAP_SIZE as i32)) as usize)
    }
    /// `MapData(map, x, y)` con chequeo de límites (error 9).
    pub fn get(&self, x: i32, y: i32) -> VbResult<&MapBlock> {
        Ok(&self.tiles[Self::idx(x, y)?])
    }
    /// Versión mutable de [`get`](Self::get).
    pub fn get_mut(&mut self, x: i32, y: i32) -> VbResult<&mut MapBlock> {
        let i = Self::idx(x, y)?;
        Ok(&mut self.tiles[i])
    }
    /// Acceso sin `Result` para coordenadas ya validadas (`InMapBounds`).
    pub fn at(&self, x: i16, y: i16) -> &MapBlock {
        &self.tiles[Self::idx(x as i32, y as i32).expect("coordenada fuera del mapa")]
    }
    /// Versión mutable de [`at`](Self::at).
    pub fn at_mut(&mut self, x: i16, y: i16) -> &mut MapBlock {
        let i = Self::idx(x as i32, y as i32).expect("coordenada fuera del mapa");
        &mut self.tiles[i]
    }
}

/// NPC a instanciar en el mapa (el juego hace `OpenNPC` + `MakeNPCChar` en este orden).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NpcSpawn {
    pub x: i16,
    pub y: i16,
    pub npc_number: i16,
}

/// Resultado de cargar un mapa.
#[derive(Debug, Clone, Default)]
pub struct LoadedMap {
    pub tiles: MapTiles,
    pub info: MapInfo,
    /// NPCs en el orden del archivo, hasta el punto de error si lo hubo.
    pub npc_spawns: Vec<NpcSpawn>,
    /// Error que cortó `CargarMapa` (se loguea "Error cargando mapa: N").
    pub error: Option<VbError>,
    /// `false` si el `.csm` no existe (MsgBox + Exit Sub en el VB6).
    pub exists: bool,
    /// Bytes sobrantes al final del `.csm`.
    pub trailing: usize,
}

/// `[INIT]` de `Dat/Map.dat`: (NumMaps, MapPath).
pub fn load_map_dat(paths: &DataPaths) -> VbResult<(i16, String)> {
    let p = ProfileFile::load(&paths.data("Dat/Map.dat"));
    Ok((vi(&p.get("INIT", "NumMaps"))?, p.get("INIT", "MapPath")))
}

/// `CargarMapa(map, App.Path & MapPath & "Mapa" & map)`.
pub fn load_map(paths: &DataPaths, map_path: &str, map: i32) -> LoadedMap {
    let dat = paths.data(&format!("{map_path}Mapa{map}.dat"));
    load_map_with_dat(paths, &dat, map)
}

/// `CargarMapa(map, MAPFl)`: el `.csm` siempre sale de `Maps\`; `dat_path` es `MAPFl & ".dat"`
/// (en `CargarBackUp` puede ser el de `WorldBackUp\`).
pub fn load_map_with_dat(paths: &DataPaths, dat_path: &std::path::Path, map: i32) -> LoadedMap {
    let mut out = LoadedMap::default();
    let csm = paths.data(&format!("Maps/Mapa{map}.csm"));
    let Ok(bytes) = std::fs::read(&csm) else {
        return out;
    };
    out.exists = true;
    let dat = ProfileFile::load(dat_path);
    if let Err(e) = apply(&bytes, map, &dat, &mut out) {
        out.error = Some(e);
    }
    out
}

fn apply(bytes: &[u8], map: i32, dat: &ProfileFile, out: &mut LoadedMap) -> VbResult<()> {
    let f = CsmFile::parse(bytes)?;
    out.trailing = f.trailing;
    let t = &mut out.tiles;
    for &(x, y) in &f.bloqueados {
        t.get_mut(x as i32, y as i32)?.blocked = 1;
    }
    for (li, layer) in f.layers.iter().enumerate() {
        for g in layer {
            // Graphic(n) As Integer = GrhIndex As Long ⇒ error 6 si no entra.
            let v = long_to_int(g.grh_index);
            t.get_mut(g.x as i32, g.y as i32)?.graphic[li + 1] = v?;
        }
    }
    for &(x, y, trig) in &f.triggers {
        t.get_mut(x as i32, y as i32)?.trigger = trig as i32;
    }
    for o in &f.objs {
        let b = t.get_mut(o.x as i32, o.y as i32)?;
        b.obj_info.obj_index = o.obj_index;
        b.obj_info.amount = o.amount;
    }
    for &(x, y, n) in &f.npcs {
        t.get_mut(x as i32, y as i32)?;
        if n > 0 {
            out.npc_spawns.push(NpcSpawn {
                x,
                y,
                npc_number: n,
            });
        }
    }
    for te in &f.tes {
        let b = t.get_mut(te.x as i32, te.y as i32)?;
        b.tile_exit = WorldPos {
            map: te.dest_m,
            x: te.dest_x,
            y: te.dest_y,
        };
    }
    let s = f.size;
    let w = (s.x_max as i32 - s.x_min as i32 + 1) as usize;
    for j in s.y_min as i32..=s.y_max as i32 {
        for i in s.x_min as i32..=s.x_max as i32 {
            let v = f.l1[(j - s.y_min as i32) as usize * w + (i - s.x_min as i32) as usize];
            if v > 0 {
                let g = long_to_int(v)?;
                t.get_mut(i, j)?.graphic[0] = g;
            }
        }
    }
    let sect = format!("Mapa{map}");
    let info = &mut out.info;
    info.name = trim(&f.dat.map_name);
    info.music = f.dat.music_number.clone();
    let sp = dat.get(&sect, "StartPos");
    info.start_pos = WorldPos {
        map: vi(&read_field(1, &sp, b'-'))?,
        x: vi(&read_field(2, &sp, b'-'))?,
        y: vi(&read_field(3, &sp, b'-'))?,
    };
    info.magia_sin_efecto = crate::conv::vb(&dat.get(&sect, "MagiaSinEfecto"))?;
    info.invi_sin_efecto = crate::conv::vb(&dat.get(&sect, "InviSinEfecto"))?;
    info.resu_sin_efecto = crate::conv::vb(&dat.get(&sect, "ResuSinEfecto"))?;
    info.no_encriptar_mp = crate::conv::vb(&dat.get(&sect, "NoEncriptarMP"))?;
    info.seguro = vb6compat::num::long_to_byte(f.dat.extra1)?;
    info.pk = val(&dat.get(&sect, "Pk")) == 0.0;
    info.terreno = f.dat.terrain.clone();
    info.zona = f.dat.zone.clone();
    // D-106: el campo del `.csm` es `String * 4`, así que "NEWBIE" no entra nunca y el VB6
    // jamás restringe un mapa (InvUsuario.bas:114, GameLogic.bas:98). "NEWB" (los 4 primeros
    // caracteres) cuenta como NEWBIE; los mapas originales no lo usan, así que no cambia nada
    // salvo en los que se marquen así (datos-editados/Maps/mapa37 y mapa208).
    info.restringir = if f.dat.restrict_mode.trim().eq_ignore_ascii_case("NEWB") {
        "NEWBIE".to_string()
    } else {
        f.dat.restrict_mode.clone()
    };
    info.backup = f.dat.backup_mode;
    Ok(())
}

/// `LoadMapData`: carga los `NumMaps` mapas. El índice 0 del vector es el mapa 1.
pub fn load_all_maps(paths: &DataPaths) -> VbResult<Vec<LoadedMap>> {
    let (n, map_path) = load_map_dat(paths)?;
    Ok((1..=n as i32)
        .map(|m| load_map(paths, &map_path, m))
        .collect())
}

/// `CargarBackUp` (FileIO.bas:1148): si `MapaN.dat` tiene `BackUp<>0`, la info del mapa se lee
/// de `WorldBackUp\MapaN.dat` (los tiles siguen saliendo de `Maps\MapaN.csm`).
pub fn load_all_maps_backup(paths: &DataPaths) -> VbResult<Vec<LoadedMap>> {
    let (n, map_path) = load_map_dat(paths)?;
    Ok((1..=n as i32)
        .map(|m| {
            let orig = paths.data(&format!("{map_path}Mapa{m}.Dat"));
            let bk = val(&ProfileFile::load(&orig).get(&format!("Mapa{m}"), "BackUp")) != 0.0;
            let dat = if bk {
                paths.state_read(&format!("WorldBackUp/Mapa{m}.dat"))
            } else {
                orig
            };
            load_map_with_dat(paths, &dat, m)
        })
        .collect())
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
    fn parse_vacio_rellena_con_ceros() {
        // 0 secciones, tamaño 0..0 ⇒ ReDim L1(0 To 0, 0 To 0) = 1 Long
        let f = CsmFile::parse(&[]).unwrap();
        assert_eq!(f.l1.len(), 1);
        assert_eq!(f.trailing, 0);
    }

    #[test]
    fn todos_los_mapas_reales() {
        let p = paths();
        let (n, mp) = load_map_dat(&p).unwrap();
        assert_eq!(n, 851);
        assert_eq!(mp, "\\Maps\\");
        let maps = load_all_maps(&p).unwrap();
        assert_eq!(maps.len(), 851);
        let missing: Vec<_> = maps
            .iter()
            .enumerate()
            .filter(|(_, m)| !m.exists)
            .map(|(i, _)| i + 1)
            .collect();
        assert!(missing.is_empty(), "faltan mapas: {missing:?}");
        let errs: Vec<_> = maps
            .iter()
            .enumerate()
            .filter(|(_, m)| m.error.is_some())
            .map(|(i, m)| (i + 1, m.error))
            .collect();
        assert!(errs.is_empty(), "{errs:?}");
        let with_trailing = maps.iter().filter(|m| m.trailing > 0).count();
        assert!(with_trailing > 0);

        // Mapa 1 (Ullathorpe): Mapa1.dat tiene Pk=0 ⇒ Pk=True.
        let m1 = &maps[0];
        assert!(m1.info.pk);
        let blocked = m1.tiles.tiles.iter().filter(|b| b.blocked == 1).count();
        let bytes = std::fs::read(p.data("Maps/Mapa1.csm")).unwrap();
        let raw = CsmFile::parse(&bytes).unwrap();
        assert_eq!(
            raw.size,
            MapSize {
                x_max: 100,
                x_min: 1,
                y_max: 100,
                y_min: 1
            }
        );
        assert!(blocked > 0 && blocked <= raw.header.numero_bloqueados as usize);
        assert_eq!(
            m1.npc_spawns.len(),
            raw.npcs.iter().filter(|n| n.2 > 0).count()
        );
        assert_eq!(raw.header.numero_bloqueados, 4124);
        assert_eq!(raw.header.numero_npcs, 23);
        assert_eq!(raw.header.numero_te, 342);
        assert_eq!(m1.info.name, "Ullathorpe");
        assert_eq!(vb6compat::strings::trim(&m1.info.music), "5");
        assert_eq!(m1.info.zona, "CIUDAD          ");
        assert_eq!(m1.info.terreno, "BOSQUE          ");
        let exits = m1
            .tiles
            .tiles
            .iter()
            .filter(|b| b.tile_exit.map != 0)
            .count();
        assert!(exits > 0);
    }
}
