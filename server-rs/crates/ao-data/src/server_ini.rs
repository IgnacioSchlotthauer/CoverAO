//! `Server.ini` (FileIO.bas:1553 `LoadSini`) y listas de GMs (FileIO.bas:130-222).

use crate::conv::{vb, vi, vl};
use crate::paths::DataPaths;
use std::path::Path;
use vb6compat::ini::ProfileFile;
use vb6compat::strings::{left, right, ucase, val};
use vb6compat::VbResult;

/// Nombre del juego que ven los jugadores si `Server.ini` no trae `[INIT] NombreJuego` (C-195).
pub const NOMBRE_JUEGO_DEFECTO: &str = "LegionAO";

/// El `* 200` de `GiveEXP` en `OpenNPC` (MODULO_NPCs.bas:774).
pub const EXPERIENCIA_VB6: f64 = 200.0;

/// D-504: `[INIT] MultiplicadorExperiencia` (no está en el VB6): por cuánto se multiplica el
/// `GiveEXP` de las criaturas. Sin la clave (o con un valor que no es positivo), 200.
pub fn multiplicador_experiencia(p: &ProfileFile) -> f64 {
    let v = val(&p.get("INIT", "MultiplicadorExperiencia"));
    if v > 0.0 { v } else { EXPERIENCIA_VB6 }
}

/// El `* 40` de `GiveGLD` en `OpenNPC` (MODULO_NPCs.bas:779).
pub const ORO_VB6: f64 = 40.0;

/// D-506: `[INIT] MultiplicadorOro` (no está en el VB6): por cuánto se multiplica el `GiveGLD`
/// de las criaturas. Sin la clave (o con un valor que no es positivo), 40.
pub fn multiplicador_oro(p: &ProfileFile) -> f64 {
    let v = val(&p.get("INIT", "MultiplicadorOro"));
    if v > 0.0 { v } else { ORO_VB6 }
}

/// D-506: oro desde el que va directo al que mató (`NPCTirarOro` compara con 100.001). Se achica
/// con el multiplicador: la criatura que daba el oro directo lo sigue dando directo.
pub fn oro_directo(mult: f64) -> f64 {
    100_001.0 * mult / ORO_VB6
}

/// Valores de `LoadSini`, con los tipos de las variables globales del VB6.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ServerIni {
    /// `BootDelBackUp As Byte` ← INIT.IniciarDesdeBackUp
    pub boot_del_backup: u8,
    /// `Puerto As Integer` ← INIT.StartPort
    pub puerto: i16,
    /// `HideMe As Byte`
    pub hide_me: u8,
    /// `AllowMultiLogins As Byte`
    pub allow_multi_logins: u8,
    /// `IdleLimit As Integer` (minutos)
    pub idle_limit: i16,
    /// `ULTIMAVERSION As String`
    pub ultima_version: String,
    /// `PuedeCrearPersonajes As Integer`
    pub puede_crear_personajes: i16,
    /// `ServerSoloGMs As Integer`
    pub server_solo_gms: i16,
    /// `MAPA_PRETORIANO As Integer`
    pub mapa_pretoriano: i16,
    /// `EnTesting As Boolean`
    pub en_testing: bool,
    /// Intervalos (Admin.bas:51-82).
    pub intervalos: Intervalos,
    /// `recordusuarios As Long`
    pub record_usuarios: i32,
    /// `MaxUsers As Integer` (se usa `Temporal As Long` y luego se asigna).
    pub max_users: i16,
    /// `Nix As WorldPos` ← Dat/Ciudades.dat [NIX] (asignación implícita String→Integer).
    pub nix: (i16, i16, i16),
    /// C-195: `[INIT] NombreJuego` (no está en el VB6): el nombre del juego en los mensajes del
    /// servidor. Sin la clave, [`NOMBRE_JUEGO_DEFECTO`].
    pub nombre_juego: String,
    /// D-504: ver [`multiplicador_experiencia`].
    pub multiplicador_exp: f64,
    /// D-506: ver [`multiplicador_oro`].
    pub multiplicador_oro: f64,
}

/// Intervalos de `[INTERVALOS]` con los tipos originales.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Intervalos {
    pub sana_intervalo_sin_descansar: i16,
    pub stamina_intervalo_sin_descansar: i16,
    pub sana_intervalo_descansar: i16,
    pub stamina_intervalo_descansar: i16,
    pub intervalo_sed: i16,
    pub intervalo_hambre: i16,
    pub intervalo_veneno: i16,
    pub intervalo_paralizado: i16,
    pub intervalo_invisible: i16,
    pub intervalo_frio: i16,
    pub intervalo_wav_fx: i16,
    pub intervalo_invocacion: i16,
    pub intervalo_para_conexion: i32,
    /// `IntervaloUserPuedeCastear` ← IntervaloLanzaHechizo
    pub intervalo_user_puede_castear: i32,
    /// `frmMain.TIMER_AI.Interval` ← IntervaloNpcAI (ms)
    pub timer_ai: i32,
    /// `frmMain.npcataca.Interval` ← IntervaloNpcPuedeAtacar (ms)
    pub npc_ataca: i32,
    /// `IntervaloUserPuedeTrabajar` ← IntervaloTrabajo
    pub intervalo_user_puede_trabajar: i32,
    pub intervalo_user_puede_atacar: i32,
    pub intervalo_magia_golpe: i32,
    pub intervalo_golpe_magia: i32,
    pub intervalo_golpe_usar: i32,
    /// `frmMain.tLluvia.Interval` ← IntervaloPerdidaStaminaLluvia
    pub t_lluvia: i32,
    /// `MinutosWs As Long` ← IntervaloWS (si < 60 ⇒ 180)
    pub minutos_ws: i32,
    pub intervalo_cerrar_conexion: i32,
    pub intervalo_user_puede_usar: i32,
    /// D-361: `IntervaloPociones` (ms, no está en el VB6): tiempo mínimo entre dos pociones
    /// (`ObjType=11`). 0 o sin la clave = sólo `IntervaloUserPuedeUsar`, como el VB6.
    pub intervalo_pociones: i32,
    pub intervalo_flechas_cazadores: i32,
    pub intervalo_oculto: i16,
}

impl ServerIni {
    /// `LoadSini`. Los errores de conversión (desborde) se devuelven como en el VB6, donde
    /// cortaban la rutina (el `On Error Resume Next` de `Main` saltaba a la línea siguiente al
    /// `Call LoadSini`); `overrides` aplica `[intervals]` de server.toml.
    pub fn load(paths: &DataPaths, overrides: &dyn Fn(&str) -> Option<i64>) -> VbResult<Self> {
        let p = ProfileFile::load(&paths.data("Server.ini"));
        let mut s = Self::from_profile(&p, overrides)?;
        // `Nix.map = GetVar(...)`: String→Integer implícito = CInt estricto (error 13 si vacío).
        let c = ProfileFile::load(&paths.data("Dat/Ciudades.dat"));
        let f = |k: &str| vb6compat::strings::cint_str(&c.get("NIX", k));
        s.nix = (f("Mapa")?, f("X")?, f("Y")?);
        Ok(s)
    }

    /// Igual que [`load`](Self::load) pero desde un perfil ya leído.
    pub fn from_profile(
        p: &ProfileFile,
        overrides: &dyn Fn(&str) -> Option<i64>,
    ) -> VbResult<Self> {
        let g = |s: &str, k: &str| p.get(s, k);
        let iv = |k: &str| match overrides(k) {
            Some(v) => v.to_string(),
            None => p.get("INTERVALOS", k),
        };
        let mut s = ServerIni {
            boot_del_backup: vb(&g("INIT", "IniciarDesdeBackUp"))?,
            puerto: vi(&g("INIT", "StartPort"))?,
            hide_me: vb(&g("INIT", "Hide"))?,
            allow_multi_logins: vb(&g("INIT", "AllowMultiLogins"))?,
            idle_limit: vi(&g("INIT", "IdleLimit"))?,
            ultima_version: g("INIT", "Version"),
            puede_crear_personajes: vi(&g("INIT", "PuedeCrearPersonajes"))?,
            server_solo_gms: vi(&g("init", "ServerSoloGMs"))?,
            mapa_pretoriano: vi(&g("INIT", "MapaPretoriano"))?,
            en_testing: val(&g("INIT", "Testing")) != 0.0,
            nombre_juego: match g("INIT", "NombreJuego").trim() {
                "" => NOMBRE_JUEGO_DEFECTO.to_string(),
                n => n.to_string(),
            },
            multiplicador_exp: multiplicador_experiencia(p),
            multiplicador_oro: multiplicador_oro(p),
            ..Default::default()
        };
        let i = &mut s.intervalos;
        i.sana_intervalo_sin_descansar = vi(&iv("SanaIntervaloSinDescansar"))?;
        i.stamina_intervalo_sin_descansar = vi(&iv("StaminaIntervaloSinDescansar"))?;
        i.sana_intervalo_descansar = vi(&iv("SanaIntervaloDescansar"))?;
        i.stamina_intervalo_descansar = vi(&iv("StaminaIntervaloDescansar"))?;
        i.intervalo_sed = vi(&iv("IntervaloSed"))?;
        i.intervalo_hambre = vi(&iv("IntervaloHambre"))?;
        i.intervalo_veneno = vi(&iv("IntervaloVeneno"))?;
        i.intervalo_paralizado = vi(&iv("IntervaloParalizado"))?;
        i.intervalo_invisible = vi(&iv("IntervaloInvisible"))?;
        i.intervalo_frio = vi(&iv("IntervaloFrio"))?;
        i.intervalo_wav_fx = vi(&iv("IntervaloWAVFX"))?;
        i.intervalo_invocacion = vi(&iv("IntervaloInvocacion"))?;
        i.intervalo_para_conexion = vl(&iv("IntervaloParaConexion"))?;
        i.intervalo_user_puede_castear = vl(&iv("IntervaloLanzaHechizo"))?;
        i.timer_ai = vl(&iv("IntervaloNpcAI"))?;
        i.npc_ataca = vl(&iv("IntervaloNpcPuedeAtacar"))?;
        i.intervalo_user_puede_trabajar = vl(&iv("IntervaloTrabajo"))?;
        i.intervalo_user_puede_atacar = vl(&iv("IntervaloUserPuedeAtacar"))?;
        i.intervalo_magia_golpe = vl(&iv("IntervaloMagiaGolpe"))?;
        i.intervalo_golpe_magia = vl(&iv("IntervaloGolpeMagia"))?;
        i.intervalo_golpe_usar = vl(&iv("IntervaloGolpeUsar"))?;
        i.t_lluvia = vl(&iv("IntervaloPerdidaStaminaLluvia"))?;
        i.minutos_ws = vl(&iv("IntervaloWS"))?;
        if i.minutos_ws < 60 {
            i.minutos_ws = 180;
        }
        i.intervalo_cerrar_conexion = vl(&iv("IntervaloCerrarConexion"))?;
        i.intervalo_user_puede_usar = vl(&iv("IntervaloUserPuedeUsar"))?;
        // D-361: clave nueva; un valor raro vale 0 (no corta la carga como las del VB6).
        i.intervalo_pociones = vl(&iv("IntervaloPociones")).unwrap_or(0).max(0);
        i.intervalo_flechas_cazadores = vl(&iv("IntervaloFlechasCazadores"))?;
        i.intervalo_oculto = vi(&iv("IntervaloOculto"))?;
        s.record_usuarios = vl(&g("INIT", "Record"))?;
        let temporal = vl(&g("INIT", "MaxUsers"))?;
        s.max_users = vb6compat::num::long_to_int(temporal)?;
        Ok(s)
    }
}

/// Tipo de lista de GMs de Server.ini.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GmList {
    /// `EsAdmin`: INIT.Admines / [Admines] AdminN
    Admin,
    /// `EsDios`: INIT.Dioses / [Dioses] DiosN
    Dios,
    /// `EsSemiDios`: INIT.SemiDioses / [SemiDioses] SemiDiosN
    SemiDios,
    /// `EsConsejero`: INIT.Consejeros / [Consejeros] ConsejeroN
    Consejero,
    /// `EsRolesMaster`: INIT.RolesMasters / [RolesMasters] RMN
    RolesMaster,
}

/// `EsAdmin`/`EsDios`/... (FileIO.bas:130-222): relee Server.ini en cada llamada, como el VB6.
pub fn es_gm(server_ini: &Path, list: GmList, name: &str) -> bool {
    en_lista(&ProfileFile::load(server_ini), list, name)
}

/// ¿Alguno de `nombres` está en alguna lista del staff? Lee el archivo una sola vez.
pub fn es_del_staff(server_ini: &Path, nombres: &[String]) -> bool {
    let p = ProfileFile::load(server_ini);
    let listas = [GmList::Admin, GmList::Dios, GmList::SemiDios, GmList::Consejero, GmList::RolesMaster];
    nombres.iter().any(|n| listas.into_iter().any(|l| en_lista(&p, l, n)))
}

fn en_lista(p: &ProfileFile, list: GmList, name: &str) -> bool {
    let (count_key, section, prefix) = match list {
        GmList::Admin => ("Admines", "Admines", "Admin"),
        GmList::Dios => ("Dioses", "Dioses", "Dios"),
        GmList::SemiDios => ("SemiDioses", "SemiDioses", "SemiDios"),
        GmList::Consejero => ("Consejeros", "Consejeros", "Consejero"),
        GmList::RolesMaster => ("RolesMasters", "RolesMasters", "RM"),
    };
    // NumWizs As Integer = Val(...): un desborde abortaría la función (False).
    let n = match vi(&p.get("INIT", count_key)) {
        Ok(n) => n,
        Err(_) => return false,
    };
    let uname = ucase(name);
    for w in 1..=n {
        let mut nom = ucase(&p.get(section, &format!("{prefix}{w}")));
        let first = left(&nom, 1).unwrap_or_default();
        if first == "*" || first == "+" {
            let l = vb6compat::strings::len(&nom) as i64;
            nom = right(&nom, l - 1).unwrap_or_default();
        }
        if uname == nom {
            return true;
        }
    }
    false
}

/// Posición `mapa-x-y` como la parsea el VB6 con `ReadField`+`Val`.
pub fn parse_world_pos(s: &str) -> (i16, i16, i16) {
    use vb6compat::strings::read_field;
    let f = |n| vi(&read_field(n, s, b'-')).unwrap_or(0);
    (f(1), f(2), f(3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn server_ini_real() {
        let paths = DataPaths::new(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../../../Servidor"),
            "/nonexistent",
        );
        let s = ServerIni::load(&paths, &|_| None).unwrap();
        assert_eq!(s.puerto, 7666);
        assert_eq!(s.max_users, 550);
        assert_eq!(s.idle_limit, 5);
        assert_eq!(s.allow_multi_logins, 1);
        assert_eq!(s.ultima_version, "1.0.1");
        assert_eq!(s.mapa_pretoriano, 163);
        assert!(!s.en_testing);
        // C-195: sin `NombreJuego`, el de fábrica.
        assert_eq!(s.nombre_juego, NOMBRE_JUEGO_DEFECTO);
        // D-504: sin `MultiplicadorExperiencia`, el × 200 del VB6.
        assert_eq!(s.multiplicador_exp, 200.0);
        // D-506: ídem el × 40 del oro.
        assert_eq!((s.multiplicador_oro, oro_directo(s.multiplicador_oro)), (40.0, 100_001.0));
        assert_eq!(s.intervalos.sana_intervalo_sin_descansar, 1600);
        assert_eq!(s.intervalos.intervalo_sed, 6000);
        assert_eq!(s.intervalos.timer_ai, 380);
        assert_eq!(s.intervalos.npc_ataca, 1600);
        assert_eq!(s.intervalos.minutos_ws, 180);
        assert_eq!(s.intervalos.intervalo_cerrar_conexion, 10);
        assert_eq!(s.intervalos.intervalo_user_puede_usar, 125);
        assert_eq!(s.intervalos.intervalo_oculto, 500);
        assert_eq!(s.intervalos.t_lluvia, 9999);
        assert_eq!(s.record_usuarios, 35);
        assert_eq!(parse_world_pos("1-58-45"), (1, 58, 45));
        assert_eq!(s.nix, (34, 40, 87));

        let o = ServerIni::load(&paths, &|k| (k == "IntervaloNpcAI").then_some(500)).unwrap();
        assert_eq!(o.intervalos.timer_ai, 500);

        let ini = paths.data("Server.ini");
        assert!(es_gm(&ini, GmList::Dios, "eter"));
        assert!(!es_gm(&ini, GmList::Dios, "otro"));
        assert!(!es_gm(&ini, GmList::Admin, "eter"));
        assert!(!es_gm(&ini, GmList::Consejero, "-"));
    }
}
