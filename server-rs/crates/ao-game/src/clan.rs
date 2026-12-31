//! Port de `clsClan.cls`: un clan y sus archivos en `guilds\`.
//!
//! Como en el VB6, casi todo el estado vive en archivos INI que se leen y escriben en cada
//! llamada (`GetVar`/`WriteVar`): `guildsinfo.inf` (sección `GUILD<n>`), `<nombre>-members.mem`,
//! `-solicitudes.sol`, `-propositions.pro`, `-relaciones.rel` y `-votaciones.vot`. En memoria
//! sólo quedan las colecciones (miembros y GMs en línea, propuestas pendientes), las relaciones
//! y el iterador de propuestas.
//!
//! Todos los archivos se escriben en la carpeta de guardado (`DataPaths::save`, D-031).

use crate::guilds::{
    alineacion_to_string, relacion, relacion_to_string, string_to_relacion, MAXASPIRANTES,
};
use ao_data::paths::DataPaths;
use std::path::{Path, PathBuf};
use vb6compat::ini::{get_var, write_var};
use vb6compat::strings::{cint_str, is_numeric, trim, ucase, val};
use vb6compat::time::VbDateTime;
use vb6compat::{VbError, VbResult};

/// `NEWSLENGTH`, `DESCLENGTH`, `CODEXLENGTH` (clsClan.cls).
const NEWSLENGTH: usize = 1024;
const DESCLENGTH: usize = 256;
const CODEXLENGTH: usize = 256;

/// `WriteVar` (FileIO.bas:1690): `WritePrivateProfileString` nunca falla en el VB6; acá un
/// error de E/S sólo se reporta con `tracing`. `None` = `vbNullString` (borra la clave).
pub(crate) fn wv(path: &Path, sec: &str, key: &str, value: Option<&str>) {
    if let Some(d) = path.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    if let Err(e) = write_var(path, sec, key, value) {
        tracing::error!("No se pudo escribir {}: {}", path.display(), e);
    }
}

/// `Left$(s, n)` contando caracteres.
pub(crate) fn left_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `ReplaceInvalidChars` (clsClan.cls:812): quita CR, LF y `¬`.
pub fn replace_invalid_chars(s: &str) -> String {
    s.chars()
        .filter(|&c| c != '\r' && c != '\n' && c != '¬')
        .collect()
}

/// `InStr(1, a, b, vbTextCompare) > 0` (con `b = ""` da 1).
pub(crate) fn instr_text(a: &str, b: &str) -> bool {
    b.is_empty() || ucase(a).contains(&ucase(b))
}

/// `IIf(IsNumeric(s), CInt(s), 0)`.
fn cint_or_zero(s: &str) -> VbResult<i16> {
    if is_numeric(s) {
        cint_str(s)
    } else {
        Ok(0)
    }
}

/// Ruta de un archivo de clanes en la carpeta de guardado. Si sólo existe en la carpeta de
/// datos (save distinta y sin sembrar), se copia primero para no perder su contenido.
pub(crate) fn guild_file(paths: &DataPaths, file: &str) -> PathBuf {
    let rel = format!("guilds\\{file}");
    paths.state_write(&rel).unwrap_or_else(|_| paths.save(&rel))
}

/// Un clan (`clsClan`).
#[derive(Debug, Clone, Default)]
pub struct Clan {
    /// `p_GuildName`.
    pub guild_name: String,
    /// `p_Alineacion`.
    pub alineacion: i32,
    /// `p_GuildNumber`.
    pub guild_number: i16,
    /// `p_OnlineMembers` (UserIndexes).
    pub online_members: Vec<i16>,
    /// `p_GMsOnline`.
    pub gms_online: Vec<i16>,
    /// `p_PropuestasDePaz` (GuildIndexes).
    pub propuestas_paz: Vec<i16>,
    /// `p_PropuestasDeAlianza`.
    pub propuestas_alianza: Vec<i16>,
    /// `p_IteradorPropuesta` (compartido entre paz y alianza, R-052).
    pub iterador_propuesta: i16,
    /// `p_Relaciones(1 To n)`: `relaciones[i - 1]`.
    pub relaciones: Vec<i32>,
    info_file: PathBuf,
    members_file: PathBuf,
    solicitudes_file: PathBuf,
    propuestas_file: PathBuf,
    relaciones_file: PathBuf,
    votaciones_file: PathBuf,
}

impl Clan {
    /// `Inicializar` (clsClan.cls:121). `cantidad` = `CANTIDADDECLANES`.
    pub fn inicializar(
        paths: &DataPaths,
        guild_name: &str,
        guild_number: i16,
        alineacion: i32,
        cantidad: i16,
    ) -> Self {
        let mut c = Clan {
            guild_name: guild_name.to_string(),
            alineacion,
            guild_number,
            info_file: guild_file(paths, "guildsinfo.inf"),
            relaciones_file: guild_file(paths, &format!("{guild_name}-relaciones.rel")),
            members_file: guild_file(paths, &format!("{guild_name}-members.mem")),
            propuestas_file: guild_file(paths, &format!("{guild_name}-propositions.pro")),
            solicitudes_file: guild_file(paths, &format!("{guild_name}-solicitudes.sol")),
            votaciones_file: guild_file(paths, &format!("{guild_name}-votaciones.vot")),
            ..Default::default()
        };
        let n = cantidad.max(0);
        let rel = vb6compat::ini::ProfileFile::load(&c.relaciones_file);
        c.relaciones = (1..=n)
            .map(|i| string_to_relacion(&rel.get("RELACIONES", &i.to_string())))
            .collect();
        let pro = vb6compat::ini::ProfileFile::load(&c.propuestas_file);
        for i in 1..=n {
            let s = i.to_string();
            if trim(&pro.get(&s, "Pendiente")) == "1" {
                match string_to_relacion(&trim(&pro.get(&s, "Tipo"))) {
                    relacion::ALIADOS => c.propuestas_alianza.push(i),
                    relacion::PAZ => c.propuestas_paz.push(i),
                    _ => {}
                }
            }
        }
        c
    }

    fn sec(&self) -> String {
        format!("GUILD{}", self.guild_number)
    }

    fn info_get(&self, key: &str) -> String {
        get_var(&self.info_file, &self.sec(), key)
    }

    fn info_set(&self, key: &str, value: Option<&str>) {
        wv(&self.info_file, &self.sec(), key, value);
    }

    /// `PuntosAntifaccion` (Get): `val(GetVar(...))` asignado a un Integer.
    pub fn puntos_antifaccion(&self) -> VbResult<i16> {
        vb6compat::num::cint(val(&self.info_get("Antifaccion")))
    }

    /// `PuntosAntifaccion` (Let).
    pub fn set_puntos_antifaccion(&self, p: i16) {
        self.info_set("Antifaccion", Some(&p.to_string()));
    }

    /// `CambiarAlineacion`.
    pub fn cambiar_alineacion(&mut self, nueva: i32) {
        self.alineacion = nueva;
        self.info_set("Alineacion", Some(alineacion_to_string(nueva)));
    }

    /// `InicializarNuevoClan` (clsClan.cls:166). `fecha` = `Date` (dd/mm/aaaa).
    pub fn inicializar_nuevo_clan(&self, fundador: &str, fecha: &str) -> VbResult<()> {
        wv(&self.members_file, "INIT", "NroMembers", Some("0"));
        wv(&self.solicitudes_file, "INIT", "CantSolicitudes", Some("0"));
        let old_q = get_var(&self.info_file, "INIT", "nroguilds");
        let new_q: i16 = if is_numeric(&old_q) {
            cint_str(&trim(&old_q))?
                .checked_add(1)
                .ok_or(VbError::Overflow)?
        } else {
            1
        };
        wv(
            &self.info_file,
            "INIT",
            "NroGuilds",
            Some(&new_q.to_string()),
        );
        let sec = format!("GUILD{new_q}");
        wv(&self.info_file, &sec, "Founder", Some(fundador));
        wv(&self.info_file, &sec, "GuildName", Some(&self.guild_name));
        wv(&self.info_file, &sec, "Date", Some(fecha));
        wv(&self.info_file, &sec, "Antifaccion", Some("0"));
        wv(
            &self.info_file,
            &sec,
            "Alineacion",
            Some(alineacion_to_string(self.alineacion)),
        );
        Ok(())
    }

    /// `ProcesarFundacionDeOtroClan`: `ReDim Preserve` a `cantidad` y la última en PAZ.
    pub fn procesar_fundacion_de_otro_clan(&mut self, cantidad: i16) {
        self.relaciones
            .resize(cantidad.max(0) as usize, relacion::PAZ);
        if let Some(r) = self.relaciones.last_mut() {
            *r = relacion::PAZ;
        }
    }

    /// `Fundador`.
    pub fn fundador(&self) -> String {
        self.info_get("Founder")
    }

    /// `CantidadDeMiembros`.
    pub fn cantidad_de_miembros(&self) -> VbResult<i16> {
        cint_or_zero(&get_var(&self.members_file, "INIT", "NroMembers"))
    }

    /// `SetLeader`.
    pub fn set_leader(&self, leader: &str) {
        self.info_set("Leader", Some(leader));
    }

    /// `GetLeader`.
    pub fn get_leader(&self) -> String {
        self.info_get("Leader")
    }

    /// `GetMemberList` (clsClan.cls:212): nombres en mayúsculas, base 0. Con 0 miembros
    /// `ReDim list(-1)` da error 9 (R-051).
    pub fn get_member_list(&self) -> VbResult<Vec<String>> {
        let old_q = self.cantidad_de_miembros()?;
        if old_q - 1 < 0 {
            return Err(VbError::SubscriptOutOfRange);
        }
        let f = vb6compat::ini::ProfileFile::load(&self.members_file);
        Ok((1..=old_q)
            .map(|i| ucase(&f.get("Members", &format!("Member{i}"))))
            .collect())
    }

    /// D-550: un miembro o aspirante cambió de nombre. Dice si era miembro.
    pub(crate) fn renombrar(&self, viejo: &str, nuevo: &str) -> bool {
        use vb6compat::ini::ProfileFile;
        let es = |s: &str| s.trim().eq_ignore_ascii_case(viejo);
        let cambiar = |p: &Path, claves: &mut dyn Iterator<Item = (String, String)>| -> bool {
            let mut f = ProfileFile::load(p);
            let suyas: Vec<_> = claves.filter(|(s, k)| es(&f.get(s, k))).collect();
            for (s, k) in &suyas {
                f.set(s, k, Some(nuevo));
            }
            if !suyas.is_empty() {
                if let Err(e) = f.save(p) {
                    tracing::error!("No se pudo escribir {}: {e}", p.display());
                }
            }
            !suyas.is_empty()
        };
        let q = self.cantidad_de_miembros().unwrap_or(0);
        let miembro = cambiar(&self.members_file, &mut (1..=q).map(|i| ("Members".to_string(), format!("Member{i}"))));
        cambiar(&self.info_file, &mut ["Leader", "Founder"].into_iter().map(|k| (self.sec(), k.to_string())));
        cambiar(&self.solicitudes_file, &mut (1..=MAXASPIRANTES).map(|i| (format!("SOLICITUD{i}"), "Nombre".to_string())));
        // La votación guarda cada voto con el nombre del que votó como clave.
        if self.ya_voto(viejo) {
            let voto = get_var(&self.votaciones_file, "VOTOS", viejo);
            wv(&self.votaciones_file, "VOTOS", viejo, None);
            wv(&self.votaciones_file, "VOTOS", nuevo, Some(&voto));
        }
        miembro
    }

    /// `ConectarMiembro`.
    pub fn conectar_miembro(&mut self, ui: i16) {
        self.online_members.push(ui);
    }

    /// `DesConectarMiembro`: saca la primera aparición.
    pub fn desconectar_miembro(&mut self, ui: i16) {
        if let Some(p) = self.online_members.iter().position(|&x| x == ui) {
            self.online_members.remove(p);
        }
    }

    /// `AceptarNuevoMiembro` (clsClan.cls:244).
    pub fn aceptar_nuevo_miembro(&self, paths: &DataPaths, nombre: &str) -> VbResult<()> {
        let ruta = paths.charfile(nombre);
        if ruta.exists() {
            wv(
                &ruta,
                "GUILD",
                "GUILDINDEX",
                Some(&self.guild_number.to_string()),
            );
            wv(&ruta, "GUILD", "AspiranteA", Some("0"));
            let old_q = cint_or_zero(&get_var(&self.members_file, "INIT", "NroMembers"))?;
            let n = old_q.checked_add(1).ok_or(VbError::Overflow)?;
            wv(
                &self.members_file,
                "INIT",
                "NroMembers",
                Some(&n.to_string()),
            );
            wv(
                &self.members_file,
                "Members",
                &format!("Member{n}"),
                Some(nombre),
            );
        }
        Ok(())
    }

    /// `ExpulsarMiembro` (clsClan.cls:265).
    pub fn expulsar_miembro(&self, paths: &DataPaths, nombre: &str) -> VbResult<()> {
        let ruta = paths.charfile(nombre);
        if !ruta.exists() {
            return Ok(());
        }
        let old_q = cint_str(&get_var(&self.members_file, "INIT", "NroMembers"))?;
        let nombre = ucase(nombre);
        let mut i: i16 = 1;
        while i <= old_q
            && ucase(&trim(&get_var(
                &self.members_file,
                "Members",
                &format!("Member{i}"),
            ))) != nombre
        {
            i += 1;
        }
        if i <= old_q {
            wv(&ruta, "GUILD", "GuildIndex", None);
            while i < old_q {
                let t = get_var(&self.members_file, "Members", &format!("Member{}", i + 1));
                wv(
                    &self.members_file,
                    "Members",
                    &format!("Member{i}"),
                    Some(&t),
                );
                i += 1;
            }
            wv(
                &self.members_file,
                "Members",
                &format!("Member{old_q}"),
                None,
            );
            wv(
                &self.members_file,
                "INIT",
                "NroMembers",
                Some(&(old_q - 1).to_string()),
            );
            let mut miembro_de = get_var(&ruta, "GUILD", "Miembro");
            if !instr_text(&miembro_de, &self.guild_name) {
                if !miembro_de.is_empty() {
                    miembro_de.push(',');
                }
                miembro_de.push_str(&self.guild_name);
                wv(&ruta, "GUILD", "Miembro", Some(&miembro_de));
            }
        }
        Ok(())
    }

    /// `GetAspirantes` (clsClan.cls:312). Con 0 o 1 aspirantes el array tiene 1 elemento.
    pub fn get_aspirantes(&self) -> VbResult<Vec<String>> {
        let old_q = self.cantidad_aspirantes()?;
        let size = if old_q > 1 { old_q as usize } else { 1 };
        let mut list = vec![String::new(); size];
        for i in 1..=old_q {
            let v = get_var(&self.solicitudes_file, &format!("SOLICITUD{i}"), "Nombre");
            *list
                .get_mut((i - 1) as usize)
                .ok_or(VbError::SubscriptOutOfRange)? = v;
        }
        Ok(list)
    }

    /// `CantidadAspirantes`.
    pub fn cantidad_aspirantes(&self) -> VbResult<i16> {
        cint_or_zero(&get_var(&self.solicitudes_file, "INIT", "CantSolicitudes"))
    }

    /// `DetallesSolicitudAspirante`.
    pub fn detalles_solicitud_aspirante(&self, nro: i16) -> String {
        get_var(
            &self.solicitudes_file,
            &format!("SOLICITUD{nro}"),
            "Detalle",
        )
    }

    /// `NumeroDeAspirante` (clsClan.cls:351).
    pub fn numero_de_aspirante(&self, nombre: &str) -> i16 {
        let f = vb6compat::ini::ProfileFile::load(&self.solicitudes_file);
        let n = ucase(nombre);
        for i in 1..=MAXASPIRANTES {
            if ucase(&trim(&f.get(&format!("SOLICITUD{i}"), "Nombre"))) == n {
                return i;
            }
        }
        0
    }

    /// `NuevoAspirante` (clsClan.cls:362).
    pub fn nuevo_aspirante(&self, paths: &DataPaths, nombre: &str, peticion: &str) -> VbResult<()> {
        let old_qi = cint_or_zero(&get_var(&self.solicitudes_file, "INIT", "CantSolicitudes"))?;
        for i in 1..=MAXASPIRANTES {
            let sec = format!("SOLICITUD{i}");
            if get_var(&self.solicitudes_file, &sec, "Nombre").is_empty() {
                wv(&self.solicitudes_file, &sec, "Nombre", Some(nombre));
                let det = if trim(peticion).is_empty() {
                    "Peticion vacia"
                } else {
                    peticion
                };
                wv(&self.solicitudes_file, &sec, "Detalle", Some(det));
                let n = old_qi.checked_add(1).ok_or(VbError::Overflow)?;
                wv(
                    &self.solicitudes_file,
                    "INIT",
                    "CantSolicitudes",
                    Some(&n.to_string()),
                );
                wv(
                    &paths.charfile(nombre),
                    "GUILD",
                    "ASPIRANTEA",
                    Some(&self.guild_number.to_string()),
                );
                return Ok(());
            }
        }
        Ok(())
    }

    /// `RetirarAspirante` (clsClan.cls:388). `OldQI` está declarado `As String`: si
    /// `CantSolicitudes` no es numérico vale "1".
    pub fn retirar_aspirante(&self, paths: &DataPaths, nombre: &str, nro: i16) -> VbResult<()> {
        let old_q = get_var(&self.solicitudes_file, "INIT", "CantSolicitudes");
        let old_qi: i32 = if is_numeric(&old_q) {
            cint_str(&old_q)? as i32
        } else {
            1
        };
        let ruta = paths.charfile(nombre);
        // D-645: si el personaje se borró, escribir acá creaba un archivo vacío con su nombre.
        let existe = ruta.is_file();
        if existe {
            wv(&ruta, "GUILD", "ASPIRANTEA", Some("0"));
        }
        let mut pedidos = get_var(&ruta, "GUILD", "Pedidos");
        if existe && !instr_text(&pedidos, &self.guild_name) {
            if !pedidos.is_empty() {
                pedidos.push(',');
            }
            pedidos.push_str(&self.guild_name);
            wv(&ruta, "GUILD", "Pedidos", Some(&pedidos));
        }
        wv(
            &self.solicitudes_file,
            "INIT",
            "CantSolicitudes",
            Some(&(old_qi - 1).to_string()),
        );
        for i in nro..MAXASPIRANTES {
            let next = format!("SOLICITUD{}", i + 1);
            let sec = format!("SOLICITUD{i}");
            let n = get_var(&self.solicitudes_file, &next, "Nombre");
            wv(&self.solicitudes_file, &sec, "Nombre", Some(&n));
            let d = get_var(&self.solicitudes_file, &next, "Detalle");
            wv(&self.solicitudes_file, &sec, "Detalle", Some(&d));
        }
        let last = format!("SOLICITUD{MAXASPIRANTES}");
        wv(&self.solicitudes_file, &last, "Nombre", None);
        wv(&self.solicitudes_file, &last, "Detalle", None);
        Ok(())
    }

    /// `InformarRechazoEnChar`.
    pub fn informar_rechazo_en_char(&self, paths: &DataPaths, nombre: &str, detalles: &str) {
        if !paths.charfile(nombre).is_file() {
            return;
        }
        wv(
            &paths.charfile(nombre),
            "GUILD",
            "MotivoRechazo",
            Some(detalles),
        );
    }

    /// `GetFechaFundacion`.
    pub fn get_fecha_fundacion(&self) -> String {
        self.info_get("Date")
    }

    /// `SetCodex`.
    pub fn set_codex(&self, n: i32, codex: &str) {
        let c = left_chars(&replace_invalid_chars(codex), CODEXLENGTH);
        self.info_set(&format!("Codex{n}"), Some(&c));
    }

    /// `GetCodex`.
    pub fn get_codex(&self, n: i32) -> String {
        self.info_get(&format!("Codex{n}"))
    }

    /// `SetURL`.
    pub fn set_url(&self, url: &str) {
        self.info_set("URL", Some(&left_chars(url, 40)));
    }

    /// `GetURL`.
    pub fn get_url(&self) -> String {
        self.info_get("URL")
    }

    /// `SetGuildNews`.
    pub fn set_guild_news(&self, news: &str) {
        let n = left_chars(&replace_invalid_chars(news), NEWSLENGTH);
        self.info_set("GuildNews", Some(&n));
    }

    /// `GetGuildNews`.
    pub fn get_guild_news(&self) -> String {
        self.info_get("GuildNews")
    }

    /// `SetDesc`.
    pub fn set_desc(&self, desc: &str) {
        let d = left_chars(&replace_invalid_chars(desc), DESCLENGTH);
        self.info_set("Desc", Some(&d));
    }

    /// `GetDesc`.
    pub fn get_desc(&self) -> String {
        self.info_get("Desc")
    }

    /// `EleccionesAbiertas`.
    pub fn elecciones_abiertas(&self) -> bool {
        self.info_get("EleccionesAbiertas") == "1"
    }

    /// `AbrirElecciones`. `finalizan` = `DateAdd("d", 1, Now)` ya convertido a texto.
    pub fn abrir_elecciones(&self, finalizan: &str) {
        self.info_set("EleccionesAbiertas", Some("1"));
        self.info_set("EleccionesFinalizan", Some(finalizan));
        wv(&self.votaciones_file, "INIT", "NumVotos", Some("0"));
    }

    /// `CerrarElecciones`. `Kill` sin `On Error`: si el archivo no existe da error 53.
    fn cerrar_elecciones(&self) -> VbResult<()> {
        self.info_set("EleccionesAbiertas", Some("0"));
        self.info_set("EleccionesFinalizan", None);
        std::fs::remove_file(&self.votaciones_file).map_err(|_| VbError::FileNotFound)
    }

    /// `ContabilizarVoto`.
    pub fn contabilizar_voto(&self, votante: &str, votado: &str) -> VbResult<()> {
        let q = cint_or_zero(&get_var(&self.votaciones_file, "INIT", "NumVotos"))?;
        wv(&self.votaciones_file, "VOTOS", votante, Some(votado));
        let n = q.checked_add(1).ok_or(VbError::Overflow)?;
        wv(
            &self.votaciones_file,
            "INIT",
            "NumVotos",
            Some(&n.to_string()),
        );
        Ok(())
    }

    /// `YaVoto`.
    pub fn ya_voto(&self, votante: &str) -> bool {
        !trim(&get_var(&self.votaciones_file, "VOTOS", votante)).is_empty()
    }

    /// `ContarVotos` (clsClan.cls:470) con `diccionario` (clsdicc.cls). Devuelve
    /// `(ganador, CantGanadores)`; un error se loguea y da `("", 0)` como el `errh`.
    fn contar_votos(&self) -> (String, i16) {
        let r = (|| -> VbResult<(String, i16)> {
            let q = cint_or_zero(&get_var(&self.members_file, "INIT", "NroMembers"))?;
            if q <= 0 {
                return Ok((String::new(), 0));
            }
            let mem = vb6compat::ini::ProfileFile::load(&self.members_file);
            let vot = vb6compat::ini::ProfileFile::load(&self.votaciones_file);
            let mut d = Diccionario::default();
            for i in 1..=q {
                let t = mem.get("MEMBERS", &format!("Member{i}"));
                let v = vot.get("VOTOS", &t);
                if !v.is_empty() {
                    let cur = d.at(&v);
                    d.at_put(&v, cur.map(|c| c + 1).unwrap_or(1));
                }
            }
            Ok(d.mayor_valor())
        })();
        r.unwrap_or_else(|_| (String::new(), 0))
    }

    /// `RevisarElecciones` (clsClan.cls:500). Devuelve `Ok(true)` si hay nuevo líder.
    /// Los `LogError` se devuelven en `log_errors`.
    pub fn revisar_elecciones(
        &self,
        now: &VbDateTime,
        log_errors: &mut Vec<String>,
    ) -> VbResult<bool> {
        let temps = trim(&self.info_get("EleccionesFinalizan"));
        if temps.is_empty() {
            return Ok(false);
        }
        let Some(fecha) = parse_vb_date(&temps) else {
            log_errors.push("clsClan.RevisarElecciones: tempS is not Date".to_string());
            return Ok(false);
        };
        let mut res = false;
        if date_serial(&fecha) < date_serial(now) {
            let (ganador, cant) = self.contar_votos();
            if cant > 1 {
                self.set_guild_news(&format!(
                    "*Empate en la votación. {ganador} con {cant} votos ganaron las elecciones del clan"
                ));
            } else if cant == 1 {
                let list = self.get_member_list()?;
                if list.contains(&ganador) {
                    self.set_guild_news(&format!("*{ganador} ganó la elección del clan*"));
                    self.set_leader(&ganador);
                    res = true;
                } else {
                    self.set_guild_news(&format!(
                        "*{ganador} ganó la elección del clan pero abandonó las filas por lo que la votación queda desierta*"
                    ));
                }
            } else {
                self.set_guild_news("*El período de votación se cerró sin votos*");
            }
            self.cerrar_elecciones()?;
        }
        Ok(res)
    }

    /// `CantidadPropuestas`.
    pub fn cantidad_propuestas(&self, tipo: i32) -> i16 {
        match tipo {
            relacion::ALIADOS => self.propuestas_alianza.len() as i16,
            relacion::PAZ => self.propuestas_paz.len() as i16,
            _ => 0,
        }
    }

    /// `CantidadEnemys`.
    pub fn cantidad_enemys(&self) -> i16 {
        self.relaciones
            .iter()
            .filter(|&&r| r == relacion::GUERRA)
            .count() as i16
    }

    /// `CantidadAllies`.
    pub fn cantidad_allies(&self) -> i16 {
        self.relaciones
            .iter()
            .filter(|&&r| r == relacion::ALIADOS)
            .count() as i16
    }

    /// `GetRelacion`: `p_Relaciones(OtroGuild)` (error 9 fuera de rango).
    pub fn get_relacion(&self, otro: i16) -> VbResult<i32> {
        if otro < 1 {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.relaciones
            .get((otro - 1) as usize)
            .copied()
            .ok_or(VbError::SubscriptOutOfRange)
    }

    /// `SetRelacion`.
    pub fn set_relacion(&mut self, gi: i16, r: i32) -> VbResult<()> {
        if gi < 1 {
            return Err(VbError::SubscriptOutOfRange);
        }
        *self
            .relaciones
            .get_mut((gi - 1) as usize)
            .ok_or(VbError::SubscriptOutOfRange)? = r;
        wv(
            &self.relaciones_file,
            "RELACIONES",
            &gi.to_string(),
            Some(relacion_to_string(r)),
        );
        Ok(())
    }

    /// `SetPropuesta`.
    pub fn set_propuesta(&mut self, tipo: i32, otro: i16, detalle: &str) {
        let s = otro.to_string();
        wv(&self.propuestas_file, &s, "Detalle", Some(detalle));
        wv(
            &self.propuestas_file,
            &s,
            "Tipo",
            Some(relacion_to_string(tipo)),
        );
        wv(&self.propuestas_file, &s, "Pendiente", Some("1"));
        match tipo {
            relacion::ALIADOS => self.propuestas_alianza.push(otro),
            relacion::PAZ => self.propuestas_paz.push(otro),
            _ => {}
        }
    }

    /// `AnularPropuestas` (clsClan.cls:676). El `Exit Sub` está dentro del primer `For`: sólo
    /// se mira el primer elemento de las propuestas de paz o, si no hay ninguna, el primero
    /// de las de alianza (R-050).
    pub fn anular_propuestas(&mut self, otro: i16) {
        let s = otro.to_string();
        wv(&self.propuestas_file, &s, "Detalle", None);
        wv(&self.propuestas_file, &s, "Pendiente", Some("0"));
        if let Some(&first) = self.propuestas_paz.first() {
            if first == otro {
                self.propuestas_paz.remove(0);
            }
            return;
        }
        if let Some(&first) = self.propuestas_alianza.first() {
            if first == otro {
                self.propuestas_alianza.remove(0);
            }
        }
    }

    /// `GetPropuesta` (sólo el detalle; el `Tipo` ByRef no se usa).
    pub fn get_propuesta(&self, otro: i16) -> String {
        get_var(&self.propuestas_file, &otro.to_string(), "Detalle")
    }

    /// `HayPropuesta`.
    pub fn hay_propuesta(&self, otro: i16, tipo: i32) -> bool {
        match tipo {
            relacion::ALIADOS => self.propuestas_alianza.contains(&otro),
            relacion::PAZ => self.propuestas_paz.contains(&otro),
            _ => false,
        }
    }

    /// `Iterador_ProximaPropuesta` (clsClan.cls:725). El iterador es compartido entre
    /// tipos y no se reinicia al devolver el último elemento (R-052).
    pub fn iterador_proxima_propuesta(&mut self, tipo: i32) -> i16 {
        let list = match tipo {
            relacion::ALIADOS => &self.propuestas_alianza,
            relacion::PAZ => &self.propuestas_paz,
            _ => return 0,
        };
        if (self.iterador_propuesta as usize) < list.len() {
            self.iterador_propuesta += 1;
            list[(self.iterador_propuesta - 1) as usize]
        } else {
            self.iterador_propuesta = 0;
            0
        }
    }

    /// Recorrido completo de `Iterador_ProximaRelacion(r)` (siempre se itera hasta el final).
    pub fn relaciones_con(&self, r: i32) -> Vec<i16> {
        self.relaciones
            .iter()
            .enumerate()
            .filter(|(_, &x)| x == r)
            .map(|(i, _)| (i + 1) as i16)
            .collect()
    }

    /// `ConectarGM`.
    pub fn conectar_gm(&mut self, ui: i16) {
        self.gms_online.push(ui);
    }

    /// `DesconectarGM` (clsClan.cls:797): `For i = 1 To Count` con `Remove` adentro. Si se
    /// borra un elemento que no es el último, el `Item(i)` siguiente puede quedar fuera de
    /// rango (error 5).
    pub fn desconectar_gm(&mut self, ui: i16) -> VbResult<()> {
        let count = self.gms_online.len();
        for i in 1..=count {
            let item = *self
                .gms_online
                .get(i - 1)
                .ok_or(VbError::InvalidProcedureCall)?;
            if item == ui {
                self.gms_online.remove(i - 1);
            }
        }
        Ok(())
    }
}

/// `diccionario` (clsdicc.cls): claves en mayúsculas, hasta `MAX_ELEM` = 100 elementos.
#[derive(Debug, Default)]
struct Diccionario {
    elems: Vec<(String, i16)>,
}

impl Diccionario {
    const MAX_ELEM: usize = 100;

    fn at(&self, clave: &str) -> Option<i16> {
        let c = ucase(clave);
        self.elems.iter().find(|(k, _)| *k == c).map(|(_, v)| *v)
    }

    fn at_put(&mut self, clave: &str, v: i16) {
        if clave.is_empty() || self.elems.len() == Self::MAX_ELEM {
            return;
        }
        let c = ucase(clave);
        if let Some(e) = self.elems.iter_mut().find(|(k, _)| *k == c) {
            e.1 = v;
        } else {
            self.elems.push((c, v));
        }
    }

    /// `MayorValor`: con empate concatena las claves con ",".
    fn mayor_valor(&self) -> (String, i16) {
        let mut max: i16 = -1;
        let mut cant: i16 = 0;
        let mut clave = String::new();
        for (k, v) in &self.elems {
            if max <= *v {
                if max == *v {
                    cant += 1;
                    clave = format!("{clave},{k}");
                } else {
                    cant = 1;
                    clave = k.clone();
                }
                max = *v;
            }
        }
        (clave, cant)
    }
}

/// Días desde 1970-01-01 (Howard Hinnant, `days_from_civil`).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// `(año, mes, día)` de los días desde 1970 (la inversa, `civil_from_days`).
pub(crate) fn civil_de_dias(z: i64) -> (i64, i64, i64) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(m <= 2), m, doy - (153 * mp + 2) / 5 + 1)
}

/// Segundos desde 1970 de una fecha (para comparar como `Date`).
pub fn date_serial(d: &VbDateTime) -> i64 {
    days_from_civil(d.year as i64, d.month as i64, d.day as i64) * 86_400
        + d.hour as i64 * 3600
        + d.minute as i64 * 60
        + d.second as i64
}

/// `DateAdd("d", n, fecha)`.
pub fn date_add_days(d: &VbDateTime, n: i64) -> VbDateTime {
    VbDateTime::from_unix(date_serial(d) + n * 86_400, 0)
}

/// `CStr(fecha)` con regional es-AR: `dd/mm/aaaa hh:mm:ss`, sin la hora si es medianoche.
pub fn cstr_date(d: &VbDateTime) -> String {
    if d.hour == 0 && d.minute == 0 && d.second == 0 {
        d.date_str()
    } else {
        format!("{} {}", d.date_str(), d.time_str())
    }
}

/// `IsDate`/`CDate` para lo que escribe [`cstr_date`] (`d/m/aaaa[ h:m[:s]]`).
pub fn parse_vb_date(s: &str) -> Option<VbDateTime> {
    let s = s.trim();
    let (fecha, hora) = match s.split_once(' ') {
        Some((f, h)) => (f, Some(h.trim())),
        None => (s, None),
    };
    let p: Vec<&str> = fecha.split('/').collect();
    if p.len() != 3 {
        return None;
    }
    let day: u32 = p[0].parse().ok()?;
    let month: u32 = p[1].parse().ok()?;
    let year: i32 = p[2].parse().ok()?;
    if !(1..=12).contains(&month) || day == 0 || day > 31 {
        return None;
    }
    let (mut hour, mut minute, mut second) = (0, 0, 0);
    if let Some(h) = hora {
        let q: Vec<&str> = h.split(':').collect();
        if q.len() < 2 || q.len() > 3 {
            return None;
        }
        hour = q[0].parse().ok()?;
        minute = q[1].parse().ok()?;
        if q.len() == 3 {
            second = q[2].parse().ok()?;
        }
        if hour > 23 || minute > 59 || second > 59 {
            return None;
        }
    }
    let d = VbDateTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
    };
    // Rechaza días inexistentes (31/02).
    let back = VbDateTime::from_unix(date_serial(&d), 0);
    (back == d).then_some(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replace_invalid() {
        assert_eq!(replace_invalid_chars("a\r\nb¬c"), "abc");
    }

    #[test]
    fn instr_text_vacio() {
        assert!(instr_text("", ""));
        assert!(instr_text("Uno,DOS", "dos"));
        assert!(!instr_text("Uno", "dos"));
    }

    #[test]
    fn diccionario_mayor_valor() {
        // clsdicc.cls:MayorValor: empate ⇒ claves concatenadas y cant = cantidad de empatados.
        let mut d = Diccionario::default();
        d.at_put("pepe", 1);
        d.at_put("juan", 2);
        d.at_put("PEPE", 2);
        assert_eq!(d.mayor_valor(), ("PEPE,JUAN".to_string(), 2));
        let mut d = Diccionario::default();
        d.at_put("a", 3);
        d.at_put("b", 1);
        assert_eq!(d.mayor_valor(), ("A".to_string(), 1));
        assert_eq!(Diccionario::default().mayor_valor(), (String::new(), 0));
    }

    #[test]
    fn fechas() {
        let d = VbDateTime {
            year: 2026,
            month: 2,
            day: 28,
            hour: 13,
            minute: 5,
            second: 9,
        };
        let e = date_add_days(&d, 1);
        assert_eq!(cstr_date(&e), "01/03/2026 13:05:09");
        assert_eq!(parse_vb_date("01/03/2026 13:05:09"), Some(e));
        assert_eq!(parse_vb_date("1/3/2026").map(|x| x.day), Some(1));
        assert_eq!(parse_vb_date("31/02/2026"), None);
        assert_eq!(parse_vb_date("hola"), None);
        assert!(date_serial(&d) < date_serial(&e));
        let m = VbDateTime {
            year: 2026,
            month: 1,
            day: 2,
            ..Default::default()
        };
        assert_eq!(cstr_date(&m), "02/01/2026");
    }

    #[test]
    fn anular_propuestas_exit_sub() {
        // clsClan.cls:676: sólo se revisa el primer elemento (R-050).
        let dir = std::env::temp_dir().join(format!("coverao-clan-{}", std::process::id()));
        let paths = DataPaths::new(&dir, &dir);
        let mut c = Clan::inicializar(&paths, "x", 1, 3, 3);
        c.propuestas_paz = vec![2, 3];
        c.propuestas_alianza = vec![3];
        c.anular_propuestas(3);
        assert_eq!(c.propuestas_paz, vec![2, 3]);
        assert_eq!(c.propuestas_alianza, vec![3]);
        c.anular_propuestas(2);
        assert_eq!(c.propuestas_paz, vec![3]);
        c.propuestas_paz.clear();
        c.anular_propuestas(3);
        assert!(c.propuestas_alianza.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn iterador_propuesta_no_se_reinicia() {
        let mut c = Clan {
            propuestas_paz: vec![4],
            ..Default::default()
        };
        assert_eq!(c.iterador_proxima_propuesta(relacion::PAZ), 4);
        // Segunda pasada: el iterador quedó en 1 ⇒ devuelve 0 y se reinicia (R-052).
        assert_eq!(c.iterador_proxima_propuesta(relacion::PAZ), 0);
        assert_eq!(c.iterador_proxima_propuesta(relacion::PAZ), 4);
    }

    #[test]
    fn desconectar_gm_error() {
        let mut c = Clan {
            gms_online: vec![5],
            ..Default::default()
        };
        assert!(c.desconectar_gm(5).is_ok());
        assert!(c.gms_online.is_empty());
        let mut c = Clan {
            gms_online: vec![5, 7],
            ..Default::default()
        };
        assert_eq!(c.desconectar_gm(5), Err(VbError::InvalidProcedureCall));
    }
}
