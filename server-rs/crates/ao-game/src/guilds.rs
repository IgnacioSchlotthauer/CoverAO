//! Port de `modGuilds.bas` y de los handlers de clanes de `Protocol.bas`.
//!
//! El estado de cada clan está en [`crate::clan::Clan`] (`clsClan`); acá están las reglas
//! (quién puede fundar, entrar, echar, votar, proponer paz/alianza, declarar guerra).
//!
//! Los parámetros `ByRef` que el VB6 modifica y que tienen efecto observable se replican:
//! `GuildIndex(GuildName)` pasa el nombre a mayúsculas en la variable del llamador (y por
//! eso, por ejemplo, el mensaje de guerra o el `GuildDetails` muestran el nombre en
//! mayúsculas). Las funciones que devuelven `refError` reciben un `&mut String`.

use ao_protocol::clan::{puede, rol};
use crate::armaduras_faccion::Ejercito;
use crate::clan::{cstr_date, date_add_days, wv, Clan};
use crate::protocol::VB_YELLOW;
use crate::send::{font, SendTarget};
use crate::usuarios::chat_over_head;
use crate::world::World;
use ao_data::consts::{player_type as pt, skill};
use ao_protocol::{ClientPacket, ServerPacket};
use vb6compat::ini::{get_var, IniReader};
use vb6compat::strings::{cbyte_str, cint_str, clng_str, is_numeric, lcase, trim, ucase, val};
use vb6compat::{VbError, VbResult};

pub use ao_data::world::string_to_alineacion;

/// `MAX_GUILDS`.
pub const MAX_GUILDS: i16 = 1000;
/// `CANTIDADMAXIMACODEX`.
pub const CANTIDADMAXIMACODEX: i32 = 8;
/// `MAXASPIRANTES`.
pub const MAXASPIRANTES: i16 = 10;
/// `MAXANTIFACCION`.
pub const MAXANTIFACCION: i16 = 5;
/// Gema lunar necesaria para fundar (`TieneObjetos(406, ...)`).
const GEMA_LUNAR: i16 = 406;
/// Número con puntos de miles: `5000000` → "5.000.000".
fn con_puntos(n: i32) -> String {
    let d = n.unsigned_abs().to_string();
    let mut t = String::new();
    for (i, c) in d.chars().enumerate() {
        if i > 0 && (d.len() - i) % 3 == 0 {
            t.push('.');
        }
        t.push(c);
    }
    if n < 0 { format!("-{t}") } else { t }
}

/// D-530: con los roles no hay elecciones.
const SIN_ELECCIONES: &str = "Ya no hay elecciones: el líder le deja el mando a quien quiera, y si falta 30 días lo toma el que sigue.";
const SIN_GEMA: &str = "Necesitas Una Gema Lunar Para Fundar Clan";

/// `ALINEACION_GUILD`.
pub mod alineacion {
    pub const LEGION: i32 = 1;
    pub const CRIMINAL: i32 = 2;
    pub const NEUTRO: i32 = 3;
    pub const CIUDA: i32 = 4;
    pub const ARMADA: i32 = 5;
    pub const MASTER: i32 = 6;
    /// D-612: no está en el VB6.
    pub const MILICIA: i32 = 7;
}

/// `RELACIONES_GUILD`.
pub mod relacion {
    pub const GUERRA: i32 = -1;
    pub const PAZ: i32 = 0;
    pub const ALIADOS: i32 = 1;
}

/// `SONIDOS_GUILD`.
pub mod sonido {
    pub const CREACIONCLAN: u8 = 44;
    pub const ACEPTADOCLAN: u8 = 43;
    pub const DECLAREWAR: u8 = 45;
}

/// `Alineacion2String` (modGuilds.bas:605). Sin `Case` que matchee devuelve "".
pub fn alineacion_to_string(a: i32) -> &'static str {
    match a {
        alineacion::NEUTRO => "Neutro",
        alineacion::LEGION => "Legión oscura",
        alineacion::ARMADA => "Armada Real",
        alineacion::MASTER => "Game Masters",
        alineacion::CIUDA => "Legal",
        alineacion::CRIMINAL => "Criminal",
        alineacion::MILICIA => "Milicia",
        _ => "",
    }
}

/// `Relacion2String` (modGuilds.bas:622).
pub fn relacion_to_string(r: i32) -> &'static str {
    match r {
        relacion::ALIADOS => "A",
        relacion::GUERRA => "G",
        relacion::PAZ => "P",
        _ => "",
    }
}

/// `String2Relacion` (modGuilds.bas:635).
pub fn string_to_relacion(s: &str) -> i32 {
    match ucase(&trim(s)).as_str() {
        "G" => relacion::GUERRA,
        "A" => relacion::ALIADOS,
        _ => relacion::PAZ,
    }
}

/// `GuildNameValido` (modGuilds.bas:648): sólo `a`-`z`, espacio y `ÿ` (255) tras `LCase$`.
pub fn guild_name_valido(cad: &str) -> bool {
    vb6compat::encoding::encode_cp1252(&lcase(cad))
        .iter()
        .all(|&c| (97..=122).contains(&c) || c == 255 || c == 32)
}

/// Quita `\`, `/` y `.` (el saneo repetido en modGuilds antes de armar `CharPath & x`).
pub fn sanitize_char_name(s: &str) -> String {
    s.chars()
        .filter(|&c| c != '\\' && c != '/' && c != '.')
        .collect()
}

/// `Split(s, SEPARATOR)` con `SEPARATOR = vbNullChar`: `Split("")` da un array vacío.
pub fn split_sep(s: &str) -> Vec<String> {
    if s.is_empty() {
        Vec::new()
    } else {
        s.split('\0').map(str::to_string).collect()
    }
}

/// Concatenación de los `Write*List` (`Tmp & x & SEPARATOR` y se quita el último).
fn join_sep(list: &[String]) -> String {
    list.join("\0")
}

/// `CBool(string)` de un valor de charfile.
fn cbool_str(s: &str) -> VbResult<bool> {
    if is_numeric(s) {
        return Ok(val(s) != 0.0);
    }
    match ucase(&trim(s)).as_str() {
        "TRUE" | "VERDADERO" => Ok(true),
        "FALSE" | "FALSO" => Ok(false),
        _ => Err(VbError::TypeMismatch),
    }
}

/// `CStr(Boolean)`.
fn cstr_bool(b: bool) -> &'static str {
    if b {
        "True"
    } else {
        "False"
    }
}

/// D-665: cómo está un personaje para los clanes de un ejército.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Servicio {
    /// Está en ese ejército.
    Enlistado,
    /// Es de ese bando y le falta nivel para enlistarse.
    TodaviaNo,
    /// Es de ese bando, tiene el nivel y no se enlistó.
    Podria,
    /// Es de otro bando o de otro ejército.
    Otro,
}

impl Servicio {
    fn entra(self) -> bool {
        matches!(self, Self::Enlistado | Self::TodaviaNo)
    }
}

impl World {
    /// `CANTIDADDECLANES`.
    pub fn cantidad_de_clanes(&self) -> i16 {
        self.guilds.len() as i16
    }

    /// `guilds(gi)`: error 9 fuera de `1 To MAX_GUILDS`, error 91 si el slot está vacío.
    pub fn clan(&self, gi: i16) -> VbResult<&Clan> {
        if !(1..=MAX_GUILDS).contains(&gi) {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.guilds
            .get((gi - 1) as usize)
            .ok_or(VbError::ObjectNotSet)
    }

    /// `guilds(gi)` mutable.
    pub fn clan_mut(&mut self, gi: i16) -> VbResult<&mut Clan> {
        if !(1..=MAX_GUILDS).contains(&gi) {
            return Err(VbError::SubscriptOutOfRange);
        }
        self.guilds
            .get_mut((gi - 1) as usize)
            .ok_or(VbError::ObjectNotSet)
    }

    /// `LoadGuildsDB` (modGuilds.bas:82). Los encabezados ya los leyó `ao_data`.
    pub fn load_guilds_db(&mut self) {
        let headers: Vec<_> = self
            .data
            .guilds
            .iter()
            .take(MAX_GUILDS as usize)
            .cloned()
            .collect();
        let n = headers.len() as i16;
        self.guilds = headers
            .iter()
            .enumerate()
            .map(|(i, h)| Clan::inicializar(&self.paths, &h.name, (i + 1) as i16, h.alineacion, n))
            .collect();
    }

    /// `GuildLeader` (modGuilds.bas:1585).
    pub fn guild_leader(&self, gi: i16) -> String {
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return String::new();
        }
        self.guilds[(gi - 1) as usize].get_leader()
    }

    /// `GuildAlignment` (modGuilds.bas:1592).
    pub fn guild_alignment(&self, gi: i16) -> String {
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return String::new();
        }
        alineacion_to_string(self.guilds[(gi - 1) as usize].alineacion).to_string()
    }

    /// `GuildFounder` (modGuilds.bas:1599).
    pub fn guild_founder(&self, gi: i16) -> String {
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return String::new();
        }
        self.guilds[(gi - 1) as usize].fundador()
    }

    /// `GuildIndex` (modGuilds.bas:792). `GuildName` es `ByRef` y queda en mayúsculas.
    pub fn guild_index(&self, guild_name: &mut String) -> i16 {
        *guild_name = ucase(guild_name);
        for (i, c) in self.guilds.iter().enumerate() {
            if ucase(&c.guild_name) == *guild_name {
                return (i + 1) as i16;
            }
        }
        0
    }

    /// `YaExiste` (modGuilds.bas:670).
    fn ya_existe(&self, guild_name: &str) -> bool {
        let n = ucase(guild_name);
        self.guilds.iter().any(|c| ucase(&c.guild_name) == n)
    }

    /// `m_EsGuildLeader` (modGuilds.bas:227).
    fn m_es_guild_leader(&self, pj: &str, gi: i16) -> VbResult<bool> {
        Ok(ucase(pj) == ucase(&trim(&self.clan(gi)?.get_leader())))
    }

    /// `m_EsGuildFounder` (modGuilds.bas:231).
    fn m_es_guild_founder(&self, pj: &str, gi: i16) -> VbResult<bool> {
        Ok(ucase(pj) == ucase(&trim(&self.clan(gi)?.fundador())))
    }

    /// `m_ConectarMiembroAClan` (modGuilds.bas:108).
    pub fn m_conectar_miembro_a_clan(&mut self, ui: i16, gi: i16) -> VbResult<bool> {
        if gi > self.cantidad_de_clanes() || gi <= 0 {
            return Ok(false);
        }
        if self.clan_permite_quedarse(ui, gi)? {
            self.clan_mut(gi)?.conectar_miembro(ui);
            self.users[ui as usize].guild_index = gi;
            Ok(true)
        } else {
            let (r, nueva_a, nuevo_l) = self.m_validar_permanencia(ui, true)?;
            let mut news = String::new();
            if nuevo_l {
                news = "El clan tiene nuevo líder.".to_string();
            }
            if nueva_a {
                news.push_str("El clan tiene nueva alineación.");
            }
            if nuevo_l || nueva_a {
                self.clan(gi)?.set_guild_news(&news);
            }
            // D-530: el líder que se quedó con el clan entra como cualquiera.
            if r && self.opts.clanes_con_roles {
                self.clan_mut(gi)?.conectar_miembro(ui);
            }
            Ok(r)
        }
    }

    /// `m_ValidarPermanencia` (modGuilds.bas:128). Devuelve
    /// `(permanece, CambioAlineacion, CambioLider)`.
    ///
    /// Quirks (R-053): la condición de salida `GuildIndex > CANTIDADDECLANES And
    /// GuildIndex <= 0` nunca es verdadera; el recorrido de miembros empieza en `ML(1)`
    /// (saltea el primero) y termina leyendo `ML(UBound + 1)`, lo que da error 9 salvo que
    /// aparezca antes un nombre vacío.
    pub fn m_validar_permanencia(
        &mut self,
        ui: i16,
        suma_antifaccion: bool,
    ) -> VbResult<(bool, bool, bool)> {
        if self.opts.clanes_con_roles {
            return self.clan_validar_permanencia(ui);
        }
        let mut res = true;
        let mut cambio_alineacion = false;
        let mut cambio_lider = false;
        let gi = self.users[ui as usize].guild_index;
        if !self.m_estado_permite_entrar(ui, gi)? {
            let name = self.users[ui as usize].name.clone();
            let gname = self.clan(gi)?.guild_name.clone();
            self.log_clanes(&format!(
                "{name} de {gname} es expulsado en validar permanencia"
            ));
            res = false;
            if suma_antifaccion {
                let p = self.clan(gi)?.puntos_antifaccion()?;
                let p = p.checked_add(1).ok_or(VbError::Overflow)?;
                self.clan(gi)?.set_puntos_antifaccion(p);
            }
            let es_founder = self.m_es_guild_founder(&name, gi)?;
            let max = self.clan(gi)?.puntos_antifaccion()? == MAXANTIFACCION;
            cambio_alineacion = es_founder || max;
            self.log_clanes(&format!(
                "{name} de {gname}{}provoca cambio de alinaecion. MAXANT:{}, GUILDFOU:{}",
                if cambio_alineacion { " SI " } else { " NO " },
                cstr_bool(max),
                cstr_bool(es_founder)
            ));
            if cambio_alineacion {
                self.clan_mut(gi)?.cambiar_alineacion(alineacion::NEUTRO);
                self.clan(gi)?.set_puntos_antifaccion(MAXANTIFACCION);
                cambio_lider = false;
                let ml = self.clan(gi)?.get_member_list()?;
                let mut i = 1usize;
                let mut m = ml.get(i).cloned().ok_or(VbError::SubscriptOutOfRange)?;
                while !m.is_empty() {
                    let u2 = self.name_index(&m);
                    let sale = if u2 > 0 {
                        !self.m_estado_permite_entrar(u2, gi)?
                    } else {
                        // `m_EstadoPermiteEntrarChar(M)` sanea `M` por ByRef.
                        m = sanitize_char_name(&m);
                        !self.m_estado_permite_entrar_char(&m, gi)?
                    };
                    if sale {
                        if self.m_es_guild_founder(&m, gi)? {
                            if u2 > 0 {
                                if self.users[u2 as usize].faccion.armada_real != 0 {
                                    self.expulsar_faccion_real(u2, true)?;
                                } else if self.users[u2 as usize].faccion.fuerzas_caos != 0 {
                                    self.expulsar_faccion_caos(u2, false)?;
                                }
                            } else {
                                let path = self.paths.charfile(&m);
                                if path.exists() {
                                    wv(&path, "FACCIONES", "EjercitoCaos", Some("0"));
                                    wv(&path, "FACCIONES", "EjercitoReal", Some("0"));
                                    wv(&path, "FACCIONES", "Reenlistadas", Some("200"));
                                }
                            }
                            res = true;
                        } else {
                            if self.m_es_guild_leader(&m, gi)? {
                                cambio_lider = true;
                                let f = self.clan(gi)?.fundador();
                                self.clan(gi)?.set_leader(&f);
                            }
                            self.m_echar_miembro_de_clan(-1, &m)?;
                        }
                    }
                    i += 1;
                    m = ml.get(i).cloned().ok_or(VbError::SubscriptOutOfRange)?;
                }
            } else {
                self.m_echar_miembro_de_clan(-1, &name)?;
            }
        }
        Ok((res, cambio_alineacion, cambio_lider))
    }

    /// `m_DesconectarMiembroDelClan` (modGuilds.bas:222).
    pub fn m_desconectar_miembro_del_clan(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        if self.users[ui as usize].guild_index > self.cantidad_de_clanes() {
            return Ok(());
        }
        self.clan_mut(gi)?.desconectar_miembro(ui);
        Ok(())
    }

    /// `m_EcharMiembroDeClan` (modGuilds.bas:235). `expulsador = -1` es la expulsión
    /// automática. Devuelve el GuildIndex del que salió (0 si no se pudo).
    pub fn m_echar_miembro_de_clan(&mut self, expulsador: i16, expulsado: &str) -> VbResult<i16> {
        if !self.opts.clanes_con_roles {
            return self.m_echar_miembro_inner(expulsador, expulsado);
        }
        // D-530: el mando pasa por rol, y queda anotado.
        let u = self.name_index(expulsado);
        let gi = if u > 0 { self.users[u as usize].guild_index } else { self.get_guild_index_from_char(expulsado)? };
        if gi <= 0 || gi > self.cantidad_de_clanes() || !self.clan_antes_de_salir(gi, expulsado, expulsador)? {
            return Ok(0);
        }
        let r = self.m_echar_miembro_inner(expulsador, expulsado)?;
        if r > 0 {
            let por = if expulsador > 0 { self.users[expulsador as usize].name.clone() } else { String::new() };
            self.clan_al_salir(r, expulsado, &por)?;
        }
        Ok(r)
    }

    fn m_echar_miembro_inner(&mut self, expulsador: i16, expulsado: &str) -> VbResult<i16> {
        let ui = self.name_index(expulsado);
        if ui > 0 {
            let gi = self.users[ui as usize].guild_index;
            if gi > 0 && self.m_puede_salir_de_clan(expulsado, gi, expulsador)? {
                if self.m_es_guild_leader(expulsado, gi)? {
                    let f = self.clan(gi)?.fundador();
                    self.clan(gi)?.set_leader(&f);
                }
                self.clan_mut(gi)?.desconectar_miembro(ui);
                let log_name = self.expulsar_miembro(gi, expulsado)?;
                let gname = self.clan(gi)?.guild_name.clone();
                self.log_clanes(&format!(
                    "{log_name} ha sido expulsado de {gname} Expulsador = {expulsador}"
                ));
                self.users[ui as usize].guild_index = 0;
                self.refresh_char_status(ui)?;
                return Ok(gi);
            }
            Ok(0)
        } else {
            // `GetGuildIndexFromChar(Expulsado)` sanea `Expulsado` por ByRef.
            let expulsado = sanitize_char_name(expulsado);
            let gi = self.get_guild_index_from_char(&expulsado)?;
            if gi > 0 && self.m_puede_salir_de_clan(&expulsado, gi, expulsador)? {
                if self.m_es_guild_leader(&expulsado, gi)? {
                    let f = self.clan(gi)?.fundador();
                    self.clan(gi)?.set_leader(&f);
                }
                let log_name = self.expulsar_miembro(gi, &expulsado)?;
                let gname = self.clan(gi)?.guild_name.clone();
                self.log_clanes(&format!(
                    "{log_name} ha sido expulsado de {gname} Expulsador = {expulsador}"
                ));
                return Ok(gi);
            }
            Ok(0)
        }
    }

    /// `guilds(gi).ExpulsarMiembro(nombre)`; devuelve el nombre como queda tras el `ByRef`
    /// (en mayúsculas si el charfile existe).
    fn expulsar_miembro(&mut self, gi: i16, nombre: &str) -> VbResult<String> {
        let existe = self.paths.charfile(nombre).exists();
        self.clan(gi)?.expulsar_miembro(&self.paths, nombre)?;
        Ok(if existe {
            ucase(nombre)
        } else {
            nombre.to_string()
        })
    }

    /// `ActualizarWebSite` (modGuilds.bas:280).
    pub fn actualizar_web_site(&mut self, ui: i16, web: &str) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(());
        }
        let name = self.users[ui as usize].name.clone();
        if !self.clan_manda(ui, &name, gi)? {
            return Ok(());
        }
        self.clan(gi)?.set_url(web);
        Ok(())
    }

    /// `ChangeCodexAndDesc` (modGuilds.bas:293). No controla que sea el líder, y los codex
    /// se graban desde `Codex0` (R-055).
    pub fn change_codex_and_desc(&mut self, desc: &str, codex: &[String], gi: i16) -> VbResult<()> {
        if gi < 1 || gi > self.cantidad_de_clanes() {
            return Ok(());
        }
        let c = self.clan(gi)?;
        c.set_desc(desc);
        for (i, cx) in codex.iter().enumerate() {
            c.set_codex(i as i32, cx);
        }
        for i in codex.len() as i32..=CANTIDADMAXIMACODEX {
            c.set_codex(i, "");
        }
        Ok(())
    }

    /// `ActualizarNoticias` (modGuilds.bas:311).
    pub fn actualizar_noticias(&mut self, ui: i16, datos: &str) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(());
        }
        if !self.clan_puede(ui, gi, puede::NOTICIAS)? {
            return Ok(());
        }
        self.clan(gi)?.set_guild_news(datos);
        if self.opts.clanes_con_roles {
            self.clan_cambio(gi)?;
        }
        Ok(())
    }

    /// `CrearNuevoClan` (modGuilds.bas:324).
    #[allow(clippy::too_many_arguments)]
    pub fn crear_nuevo_clan(
        &mut self,
        fundador: i16,
        desc: &str,
        guild_name: &str,
        url: &str,
        codex: &[String],
        alin: i32,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        let mut dummy = String::new();
        if !self.puede_fundar_un_clan(fundador, alin, &mut dummy) {
            *ref_error = dummy;
            return Ok(false);
        }
        if guild_name.is_empty() || !guild_name_valido(guild_name) {
            *ref_error = "Nombre de clan inválido.".to_string();
            return Ok(false);
        }
        if self.ya_existe(guild_name) {
            // El nombre no se reusa: los archivos del clan van por nombre.
            let otro = self.guild_index(&mut guild_name.to_string());
            *ref_error = if self.opts.clanes_con_roles && !self.clan_activo(otro) {
                "Ese nombre fue de un clan que ya no existe y no se puede volver a usar: elegí otro."
            } else {
                "Ya existe un clan con ese nombre."
            }
            .to_string();
            return Ok(false);
        }
        if self.cantidad_de_clanes() >= MAX_GUILDS {
            *ref_error =
                "No hay mas slots para fundar clanes. Consulte a un administrador.".to_string();
            return Ok(false);
        }
        let n = self.cantidad_de_clanes() + 1;
        let clan = Clan::inicializar(&self.paths, guild_name, n, alin, n);
        self.guilds.push(clan);
        let fname = self.users[fundador as usize].name.clone();
        let fecha = self.now().date_str();
        {
            let c = self.clan(n)?;
            c.inicializar_nuevo_clan(&fname, &fecha)?;
            for (i, cx) in codex.iter().enumerate() {
                c.set_codex((i + 1) as i32, cx);
            }
            c.set_desc(desc);
            c.set_guild_news(&format!(
                "Clan creado con alineación : {}",
                alineacion_to_string(alin)
            ));
            c.set_leader(&fname);
            c.set_url(url);
            c.aceptar_nuevo_miembro(&self.paths, &fname)?;
        }
        self.clan_mut(n)?.conectar_miembro(fundador);
        self.users[fundador as usize].guild_index = n;
        self.refresh_char_status(fundador)?;
        for i in 1..n {
            self.clan_mut(i)?.procesar_fundacion_de_otro_clan(n);
        }
        if let Some(r) = self.data.fundar_clan.clone() {
            for (obj, cant) in r.objetos {
                self.quitar_objetos(obj, cant, fundador)?;
            }
            if r.oro > 0 {
                self.users[fundador as usize].stats.gld -= r.oro;
                let gld = self.users[fundador as usize].stats.gld;
                self.write(fundador, &ServerPacket::UpdateGold { gld });
            }
        } else {
            self.quitar_objetos(GEMA_LUNAR, 1, fundador)?;
        }
        if self.opts.clanes_con_roles {
            self.clan_al_entrar(n, &fname, true)?;
            self.clan_refrescar(fundador)?;
        }
        Ok(true)
    }

    /// `SendGuildNews` (modGuilds.bas:386). Los aliados se escriben todos en `allies(0)`
    /// porque el índice no se incrementa (R-056).
    pub fn send_guild_news(&mut self, ui: i16) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        if gi == 0 {
            return Ok(());
        }
        let c = self.clan(gi)?;
        let mut enemies = vec![String::new(); (c.cantidad_enemys() as usize).max(1)];
        for (go, i) in c.relaciones_con(relacion::GUERRA).into_iter().enumerate() {
            *enemies.get_mut(go).ok_or(VbError::SubscriptOutOfRange)? =
                self.clan(i)?.guild_name.clone();
        }
        let mut allies = vec![String::new(); (c.cantidad_allies() as usize).max(1)];
        for i in c.relaciones_con(relacion::ALIADOS) {
            allies[0] = self.clan(i)?.guild_name.clone();
        }
        let news = c.get_guild_news();
        let abiertas = c.elecciones_abiertas();
        self.write(
            ui,
            &ServerPacket::GuildNews {
                guild_news: news,
                tmp: join_sep(&enemies),
                tmp2: join_sep(&allies),
            },
        );
        if abiertas {
            for m in [
                "Hoy es la votacion para elegir un nuevo líder para el clan!!.",
                "La eleccion durara 24 horas, se puede votar a cualquier miembro del clan.",
                "Para votar escribe /VOTO NICKNAME.",
                "Solo se computara un voto por miembro. Tu voto no puede ser cambiado.",
            ] {
                self.write_console_msg(1, ui, m, font::GUILD);
            }
        }
        Ok(())
    }

    /// `m_PuedeSalirDeClan` (modGuilds.bas:438): nunca sale el fundador.
    pub fn m_puede_salir_de_clan(&self, nombre: &str, gi: i16, quien: i16) -> VbResult<bool> {
        if gi == 0 {
            return Ok(false);
        }
        // D-530: con los roles ya se miró en `clan_antes_de_salir`.
        if quien == -1 || self.opts.clanes_con_roles {
            return Ok(true);
        }
        let q = self.user(quien as i32)?;
        if q.flags.privilegios & pt::USER != 0 {
            let qn = ucase(&q.name);
            if !self.m_es_guild_leader(&qn, gi)? && qn != ucase(nombre) {
                return Ok(false);
            }
        }
        Ok(ucase(&self.clan(gi)?.fundador()) != ucase(nombre))
    }

    /// D-528: lo que le falta a `ui` de los requisitos de `Dat/Clanes.dat`, para leer.
    fn falta_para_fundar(&self, ui: i16, r: &ao_data::clanes::FundarClan) -> Vec<String> {
        let st = &self.users[ui as usize].stats;
        let mut falta = Vec::new();
        if st.elv < r.nivel {
            falta.push(format!("ser nivel {}", r.nivel));
        }
        if st.user_skills[(skill::LIDERAZGO - 1) as usize] < r.liderazgo as _ {
            falta.push(format!("{} skills en Liderazgo", r.liderazgo));
        }
        for &(obj, cant) in &r.objetos {
            if !self.tiene_objetos(obj, cant, ui) {
                let nombre = self.obj(obj).map_or_else(|_| format!("objeto {obj}"), |o| o.name.clone());
                falta.push(format!("{cant} {nombre}"));
            }
        }
        if st.gld < r.oro {
            falta.push(format!("{} de oro encima (tenés {})", con_puntos(r.oro), con_puntos(st.gld)));
        }
        falta
    }

    /// `PuedeFundarUnClan` (modGuilds.bas:464). Una alineación fuera del enum (p.ej. 0 si
    /// no se usó `/FUNDARCLAN`) no entra en ningún `Case` y se permite (R-057).
    pub fn puede_fundar_un_clan(&self, ui: i16, alin: i32, ref_error: &mut String) -> bool {
        let u = &self.users[ui as usize];
        if u.guild_index > 0 {
            *ref_error = "Ya perteneces a un clan, no puedes fundar otro".to_string();
            return false;
        }
        // D-612: sólo los que están en un ejército, y el clan es de ese ejército.
        if self.opts.clanes_de_faccion && alin != alineacion::MASTER {
            match self.alineacion_de_su_ejercito(ui) {
                None => {
                    *ref_error = "Los clanes son de los ejércitos: para fundar uno tenés que estar en la Armada Real, la Milicia o el Caos.".to_string();
                    return false;
                }
                Some(a) if a != alin => {
                    *ref_error = format!("Tu clan sólo puede ser de tu ejército: {}.", alineacion_to_string(a));
                    return false;
                }
                _ => {}
            }
        }
        // D-528: los requisitos de `Dat/Clanes.dat`, todos los que faltan en un mensaje.
        if let Some(r) = &self.data.fundar_clan {
            let falta = self.falta_para_fundar(ui, r);
            if !falta.is_empty() {
                *ref_error = format!("Para fundar un clan te falta: {}.", falta.join(", "));
                return false;
            }
        } else if u.stats.elv < 25 || u.stats.user_skills[(skill::LIDERAZGO - 1) as usize] < 90 {
            *ref_error =
                "Para fundar un clan debes Poseer Una Gema Lunar y 100 Skills En Liderazgo."
                    .to_string();
            return false;
        }
        if self.data.fundar_clan.is_none() && !self.tiene_objetos(GEMA_LUNAR, 1, ui) {
            *ref_error = SIN_GEMA.to_string();
            return false;
        }
        let f = &u.faccion;
        let err = match alin {
            alineacion::ARMADA if f.armada_real != 1 => {
                Some("Para fundar un clan real debes ser miembro de la armada.")
            }
            alineacion::CIUDA if f.ciudadano == 0 => {
                Some("Para fundar un clan de ciudadanos no debes ser criminal.")
            }
            alineacion::CRIMINAL if f.renegado == 0 => {
                Some("Para fundar un clan de criminales no debes ser ciudadano.")
            }
            alineacion::LEGION if f.fuerzas_caos != 1 => {
                Some("Para fundar un clan del mal debes pertenecer a la legión oscura")
            }
            alineacion::MASTER
                if u.flags.privilegios & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 =>
            {
                Some("Para fundar un clan sin alineación debes ser un dios.")
            }
            alineacion::NEUTRO if f.armada_real != 0 || f.fuerzas_caos != 0 => {
                Some("Para fundar un clan neutro no debes pertenecer a ninguna facción.")
            }
            _ => None,
        };
        if let Some(e) = err {
            *ref_error = e.to_string();
            return false;
        }
        true
    }

    /// `m_EstadoPermiteEntrarChar` (modGuilds.bas:519): lee el charfile de un PJ offline.
    pub(crate) fn m_estado_permite_entrar_char(&self, personaje: &str, gi: i16) -> VbResult<bool> {
        let p = sanitize_char_name(personaje);
        let path = self.paths.charfile(&p);
        if !path.exists() {
            return Ok(false);
        }
        let g = |s: &str, k: &str| get_var(&path, s, k);
        // D-612: cuenta sólo el ejército, no la reputación. D-665: antes del nivel para enlistarse, el bando.
        if self.opts.clanes_de_faccion {
            let al = self.clan(gi)?.alineacion;
            return Ok(al == alineacion::MASTER || self.servicio_de_char(&p, al)?.entra());
        }
        let promedio = clng_str(&g("REP", "Promedio"))?;
        Ok(match self.clan(gi)?.alineacion {
            alineacion::ARMADA | alineacion::LEGION => {
                let (ok_rep, key) = if self.clan(gi)?.alineacion == alineacion::ARMADA {
                    (promedio >= 0, "EjercitoReal")
                } else {
                    (promedio < 0, "EjercitoCaos")
                };
                if ok_rep {
                    let elv = cint_str(&g("Stats", "ELV"))?;
                    let mut f: u8 = 0;
                    if elv >= 25 {
                        f = cbyte_str(&g("Facciones", key))?;
                    }
                    if elv >= 25 {
                        f != 0
                    } else {
                        true
                    }
                } else {
                    false
                }
            }
            alineacion::CIUDA => promedio >= 0,
            alineacion::CRIMINAL => promedio < 0,
            alineacion::NEUTRO => {
                let a = cbyte_str(&g("Facciones", "EjercitoReal"))? == 0;
                let b = cbyte_str(&g("Facciones", "EjercitoCaos"))? == 0;
                a && b
            }
            _ => true,
        })
    }

    /// `m_EstadoPermiteEntrar` (modGuilds.bas:568). Para la Legión pide `esArmada` (R-054).
    pub(crate) fn m_estado_permite_entrar(&self, ui: i16, gi: i16) -> VbResult<bool> {
        let al = self.clan(gi)?.alineacion;
        if self.opts.clanes_de_faccion {
            return Ok(al == alineacion::MASTER || self.servicio_de(ui, al).entra());
        }
        let u = &self.users[ui as usize];
        let f = &u.faccion;
        Ok(match al {
            alineacion::ARMADA => self.es_armada(ui) && (u.stats.elv < 25 || f.armada_real != 0),
            // D-530: con los roles, los del Caos entran a sus clanes.
            alineacion::LEGION if self.opts.clanes_con_roles => self.es_caos(ui),
            alineacion::LEGION => self.es_armada(ui) && (u.stats.elv < 25 || f.fuerzas_caos != 0),
            alineacion::NEUTRO => f.armada_real == 0 && f.fuerzas_caos == 0,
            alineacion::CIUDA => f.ciudadano != 0,
            alineacion::CRIMINAL => f.renegado != 0,
            _ => true,
        })
    }

    /// D-612: el ejército en el que está `ui`, como alineación de clan.
    pub(crate) fn alineacion_de_su_ejercito(&self, ui: i16) -> Option<i32> {
        self.ejercito_de(ui).map(|e| match e {
            Ejercito::Armada => alineacion::ARMADA,
            Ejercito::Caos => alineacion::LEGION,
            Ejercito::Milicia => alineacion::MILICIA,
        })
    }

    /// D-665: el nivel desde el que se puede entrar al ejército de los clanes `al`.
    pub(crate) fn nivel_de_ejercito(&self, al: i32) -> u8 {
        if al == alineacion::LEGION { 40 } else { self.opts.nivel_enlistarse }
    }

    /// D-665: cómo está `ui` para los clanes `al`.
    pub(crate) fn servicio_de(&self, ui: i16, al: i32) -> Servicio {
        if let Some(suyo) = self.alineacion_de_su_ejercito(ui) {
            return if suyo == al { Servicio::Enlistado } else { Servicio::Otro };
        }
        let u = &self.users[ui as usize];
        let bando = match al {
            alineacion::ARMADA => u.faccion.ciudadano,
            alineacion::MILICIA => u.faccion.republicano,
            alineacion::LEGION => u.faccion.renegado,
            _ => 0,
        };
        self.servicio_del_bando(bando == 1, u.stats.elv as i16, al)
    }

    /// Como [`Self::servicio_de`], de un personaje que no está jugando.
    pub(crate) fn servicio_de_char(&self, personaje: &str, al: i32) -> VbResult<Servicio> {
        let path = self.paths.charfile(&sanitize_char_name(personaje));
        let (ejercito, bando) = match al {
            alineacion::ARMADA => ("EjercitoReal", "Ciudadano"),
            alineacion::LEGION => ("EjercitoCaos", "Renegado"),
            alineacion::MILICIA => ("EjercitoMili", "Republicano"),
            _ => return Ok(Servicio::Otro),
        };
        let en_uno = |k: &str| -> VbResult<bool> { Ok(cbyte_str(&get_var(&path, "Facciones", k))? == 1) };
        if !path.exists() {
            return Ok(Servicio::Otro);
        }
        if en_uno(ejercito)? {
            return Ok(Servicio::Enlistado);
        }
        if en_uno("EjercitoReal")? || en_uno("EjercitoCaos")? || en_uno("EjercitoMili")? {
            return Ok(Servicio::Otro);
        }
        Ok(self.servicio_del_bando(en_uno(bando)?, cint_str(&get_var(&path, "Stats", "ELV"))?, al))
    }

    fn servicio_del_bando(&self, del_bando: bool, nivel: i16, al: i32) -> Servicio {
        match del_bando {
            false => Servicio::Otro,
            true if nivel < self.nivel_de_ejercito(al) as i16 => Servicio::TodaviaNo,
            true => Servicio::Podria,
        }
    }

    /// D-665: a quién le alcanza con el bando, para decirlo al rechazar a otro.
    fn quien_entra_sin_ejercito(&self, al: i32) -> String {
        let bando = match al {
            alineacion::ARMADA => "ciudadano imperial",
            alineacion::MILICIA => "republicano",
            alineacion::LEGION => "renegado",
            _ => return String::new(),
        };
        format!(" Antes del nivel {} alcanza con ser {bando}.", self.nivel_de_ejercito(al))
    }

    /// D-612: el clan `gi` es de antes de que fueran sólo de los ejércitos.
    pub fn clan_sin_ejercito(&self, gi: i16) -> VbResult<bool> {
        Ok(self.opts.clanes_de_faccion
            && !matches!(
                self.clan(gi)?.alineacion,
                alineacion::ARMADA | alineacion::LEGION | alineacion::MILICIA | alineacion::MASTER
            ))
    }

    /// Si `ui` puede seguir en `gi`: en los que no tienen ejército se queda cualquiera (D-612), y el que entró antes de poder
    /// enlistarse no se va por llegar a ese nivel (D-665).
    pub(crate) fn clan_permite_quedarse(&mut self, ui: i16, gi: i16) -> VbResult<bool> {
        if self.clan_sin_ejercito(gi)? || self.m_estado_permite_entrar(ui, gi)? {
            return Ok(true);
        }
        let al = self.clan(gi)?.alineacion;
        Ok(self.opts.clanes_de_faccion && self.servicio_de(ui, al) == Servicio::Podria && self.clan_por_enlistarse(ui, gi)?)
    }

    /// `v_AbrirElecciones` (modGuilds.bas:685).
    pub fn v_abrir_elecciones(&mut self, ui: i16, ref_error: &mut String) -> VbResult<bool> {
        if self.opts.clanes_con_roles {
            *ref_error = SIN_ELECCIONES.to_string();
            return Ok(false);
        }
        let gi = self.users[ui as usize].guild_index;
        if gi == 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "Tu no perteneces a ningún clan".to_string();
            return Ok(false);
        }
        let name = self.users[ui as usize].name.clone();
        if !self.m_es_guild_leader(&name, gi)? {
            *ref_error = "No eres el líder de tu clan".to_string();
            return Ok(false);
        }
        if self.clan(gi)?.elecciones_abiertas() {
            *ref_error = "Las elecciones ya están abiertas".to_string();
            return Ok(false);
        }
        let fin = cstr_date(&date_add_days(&self.now(), 1));
        self.clan(gi)?.abrir_elecciones(&fin);
        Ok(true)
    }

    /// `v_UsuarioVota` (modGuilds.bas:711).
    pub fn v_usuario_vota(
        &mut self,
        ui: i16,
        votado: &str,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        if self.opts.clanes_con_roles {
            *ref_error = SIN_ELECCIONES.to_string();
            return Ok(false);
        }
        let gi = self.users[ui as usize].guild_index;
        if gi == 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "Tu no perteneces a ningún clan".to_string();
            return Ok(false);
        }
        if !self.clan(gi)?.elecciones_abiertas() {
            *ref_error = "No hay elecciones abiertas en tu clan.".to_string();
            return Ok(false);
        }
        let list = self.clan(gi)?.get_member_list()?;
        if !list.contains(&ucase(votado)) {
            *ref_error = format!("{votado} no pertenece al clan");
            return Ok(false);
        }
        let name = self.users[ui as usize].name.clone();
        if self.clan(gi)?.ya_voto(&name) {
            *ref_error = "Ya has votado, no puedes cambiar tu voto".to_string();
            return Ok(false);
        }
        self.clan(gi)?.contabilizar_voto(&name, votado)?;
        Ok(true)
    }

    /// `v_RutinaElecciones` (modGuilds.bas:751). La llama `DoBackUp` (FileIO.bas:429).
    pub fn v_rutina_elecciones(&mut self) {
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                console: 1,
                chat: "Servidor> Revisando elecciones".to_string(),
                font_index: font::SERVER,
            },
        );
        let now = self.now();
        for i in 1..=self.cantidad_de_clanes() {
            let mut errs = Vec::new();
            let r = self.guilds[(i - 1) as usize].revisar_elecciones(&now, &mut errs);
            for e in errs {
                self.log_error(&e);
            }
            match r {
                Ok(true) => {
                    let c = &self.guilds[(i - 1) as usize];
                    let msg = format!(
                        "Servidor> {} es el nuevo lider de {}!",
                        c.get_leader(),
                        c.guild_name
                    );
                    self.send_data(
                        SendTarget::ToAll,
                        0,
                        &ServerPacket::ConsoleMsg {
                            console: 1,
                            chat: msg,
                            font_index: font::SERVER,
                        },
                    );
                }
                Ok(false) => {}
                Err(e) => self.log_error(&format!("modGuilds.v_RutinaElecciones():{e}")),
            }
        }
        self.send_data(
            SendTarget::ToAll,
            0,
            &ServerPacket::ConsoleMsg {
                console: 1,
                chat: "Servidor> Elecciones revisadas".to_string(),
                font_index: font::SERVER,
            },
        );
    }

    /// `GetGuildIndexFromChar` (modGuilds.bas:771).
    fn get_guild_index_from_char(&self, player_name: &str) -> VbResult<i16> {
        let p = sanitize_char_name(player_name);
        let t = get_var(&self.paths.charfile(&p), "GUILD", "GUILDINDEX");
        if is_numeric(&t) {
            cint_str(&t)
        } else {
            Ok(0)
        }
    }

    /// `m_ListaDeMiembrosOnline` (modGuilds.bas:806). Por la precedencia de `And`/`<>` del
    /// VB6 la condición deja ver a todos menos a uno mismo (R-058).
    pub fn m_lista_de_miembros_online(&self, ui: i16, gi: i16) -> String {
        let mut s = String::new();
        let priv_ui = self.users[ui as usize].flags.privilegios;
        for i in self.guild_online_members(gi) {
            let pi = self.users[i as usize].flags.privilegios;
            let a: i32 = if pi & (pt::USER | pt::CONSEJERO | pt::SEMI_DIOS) != 0 {
                -1
            } else {
                0
            };
            let ne: i32 = if i != ui { -1 } else { 0 };
            // `i <> UI And (A <> 0 Or (PrivUI And ((Dios Or Admin) <> 0)))`.
            if ne & (a | priv_ui) != 0 {
                s.push_str(&self.users[i as usize].name);
                s.push(',');
            }
        }
        s.pop();
        s
    }

    /// `PrepareGuildsList` (modGuilds.bas:823).
    pub fn prepare_guilds_list(&mut self) -> Vec<String> {
        if self.opts.clanes_con_roles {
            let v: Vec<i16> = (1..=self.cantidad_de_clanes()).filter(|&i| self.clan_activo(i)).collect();
            let v: Vec<String> = v.into_iter().map(|i| self.guild_name(i)).collect();
            return if v.is_empty() { vec![String::new()] } else { v };
        }
        if self.guilds.is_empty() {
            vec![String::new()]
        } else {
            self.guilds.iter().map(|c| c.guild_name.clone()).collect()
        }
    }

    /// `SendGuildDetails` (modGuilds.bas:840).
    pub fn send_guild_details(&mut self, ui: i16, guild_name: &mut String) -> VbResult<()> {
        let gi = self.guild_index(guild_name);
        if gi == 0 {
            return Ok(());
        }
        let c = self.clan(gi)?;
        let codex: Vec<String> = (1..=CANTIDADMAXIMACODEX).map(|i| c.get_codex(i)).collect();
        let p = ServerPacket::GuildDetails {
            guild_name: guild_name.clone(),
            founder: c.fundador(),
            foundation_date: c.get_fecha_fundacion(),
            leader: c.get_leader(),
            url: c.get_url(),
            member_count: c.cantidad_de_miembros()?,
            elections_open: c.elecciones_abiertas(),
            alignment: alineacion_to_string(c.alineacion).to_string(),
            enemies_count: c.cantidad_enemys(),
            allies_count: c.cantidad_allies(),
            antifaction_points: format!("{}/{}", c.puntos_antifaccion()?, MAXANTIFACCION),
            temp: join_sep(&codex),
            guild_desc: c.get_desc(),
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `SendGuildLeaderInfo` (modGuilds.bas:860).
    pub fn send_guild_leader_info(&mut self, ui: i16) -> VbResult<()> {
        if self.clan_entiende(ui) {
            return self.clan_abrir(ui);
        }
        let gi = self.users[ui as usize].guild_index;
        let guild_list = self.prepare_guilds_list();
        let name = self.users[ui as usize].name.clone();
        if gi <= 0 || gi > self.cantidad_de_clanes() || !self.m_es_guild_leader(&name, gi)? {
            self.write(
                ui,
                &ServerPacket::GuildList {
                    tmp: join_sep(&guild_list),
                },
            );
            return Ok(());
        }
        let c = self.clan(gi)?;
        let members = c.get_member_list()?;
        let aspirantes = c.get_aspirantes()?;
        let news = c.get_guild_news();
        self.write(
            ui,
            &ServerPacket::GuildLeaderInfo {
                tmp: join_sep(&guild_list),
                tmp2: join_sep(&members),
                guild_news: news,
                tmp3: join_sep(&aspirantes),
            },
        );
        Ok(())
    }

    /// `GMEscuchaClan` (modGuilds.bas:920). Lo usa `/SHOWGUILDMESSAGES` (fase 5.14).
    pub fn gm_escucha_clan(&mut self, ui: i16, guild_name: &str) -> VbResult<i16> {
        let esc = self.users[ui as usize].escuche_clan;
        if guild_name.is_empty() && esc != 0 {
            let n = self.clan(esc)?.guild_name.clone();
            self.write_console_msg(1, ui, &format!("Dejas de escuchar a : {n}"), font::GUILD);
            self.clan_mut(esc)?.desconectar_gm(ui)?;
            return Ok(0);
        }
        let mut gname = guild_name.to_string();
        let gi = self.guild_index(&mut gname);
        if gi > 0 {
            if esc != 0 {
                if esc == gi {
                    self.write_console_msg(1, ui, &format!("Conectado a : {gname}"), font::GUILD);
                    return Ok(gi);
                }
                let n = self.clan(esc)?.guild_name.clone();
                self.write_console_msg(1, ui, &format!("Dejas de escuchar a : {n}"), font::GUILD);
                self.clan_mut(esc)?.desconectar_gm(ui)?;
            }
            self.clan_mut(gi)?.conectar_gm(ui);
            self.write_console_msg(1, ui, &format!("Conectado a : {gname}"), font::GUILD);
            self.users[ui as usize].escuche_clan = gi;
            Ok(gi)
        } else {
            self.write_console_msg(1, ui, "Error, el clan no existe", font::GUILD);
            Ok(0)
        }
    }

    /// `GMDejaDeEscucharClan` (modGuilds.bas:958).
    pub fn gm_deja_de_escuchar_clan(&mut self, ui: i16, gi: i16) -> VbResult<()> {
        self.users[ui as usize].escuche_clan = 0;
        self.clan_mut(gi)?.desconectar_gm(ui)
    }

    /// `ResetGuildInfo` (TCP.bas:1360).
    pub fn reset_guild_info(&mut self, ui: i16) {
        let r = (|| -> VbResult<()> {
            let esc = self.users[ui as usize].escuche_clan;
            if esc > 0 {
                self.gm_deja_de_escuchar_clan(ui, esc)?;
                self.users[ui as usize].escuche_clan = 0;
            }
            let gi = self.users[ui as usize].guild_index;
            if gi > 0 {
                self.m_desconectar_miembro_del_clan(ui, gi)?;
            }
            Ok(())
        })();
        if let Err(e) = r {
            tracing::error!("ResetGuildInfo: {e}");
        }
        self.users[ui as usize].guild_index = 0;
    }

    /// Validaciones comunes de los `r_*`: miembro de un clan y líder.
    fn r_check_lider(&mut self, ui: i16, ref_error: &mut String) -> VbResult<Option<i16>> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "No eres miembro de ningún clan".to_string();
            return Ok(None);
        }
        let name = self.users[ui as usize].name.clone();
        if !self.clan_manda(ui, &name, gi)? {
            *ref_error = "No eres el líder de tu clan".to_string();
            return Ok(None);
        }
        Ok(Some(gi))
    }

    /// `r_DeclararGuerra` (modGuilds.bas:963). `GetRelacion(GIG)` se evalúa antes del
    /// control de rango: con un clan inexistente da error 9.
    pub fn r_declarar_guerra(
        &mut self,
        ui: i16,
        guerra: &mut String,
        ref_error: &mut String,
    ) -> VbResult<i16> {
        let Some(gi) = self.r_check_lider(ui, ref_error)? else {
            return Ok(0);
        };
        if trim(guerra).is_empty() {
            *ref_error = "No has seleccionado ningún clan".to_string();
            return Ok(0);
        }
        let gig = self.guild_index(guerra);
        if self.clan(gi)?.get_relacion(gig)? == relacion::GUERRA {
            *ref_error = format!("Tu clan ya está en guerra con {guerra}.");
            return Ok(0);
        }
        if gi == gig {
            *ref_error = "No puedes declarar la guerra a tu mismo clan".to_string();
            return Ok(0);
        }
        if gig < 1 || gig > self.cantidad_de_clanes() {
            self.log_error(&format!(
                "ModGuilds.r_DeclararGuerra: {gi} declara a {guerra}"
            ));
            *ref_error = "Inconsistencia en el sistema de clanes. Avise a un administrador (GIG fuera de rango)".to_string();
            return Ok(0);
        }
        self.clan_mut(gi)?.anular_propuestas(gig);
        self.clan_mut(gig)?.anular_propuestas(gi);
        self.clan_mut(gi)?.set_relacion(gig, relacion::GUERRA)?;
        self.clan_mut(gig)?.set_relacion(gi, relacion::GUERRA)?;
        Ok(gig)
    }

    /// Parte común de `r_AceptarPropuestaDePaz`/`r_AceptarPropuestaDeAlianza`/
    /// `r_Rechazar*`: valida y devuelve `(GI, GIG)`.
    fn r_check_otro(
        &mut self,
        ui: i16,
        otro: &mut String,
        func: &str,
        ref_error: &mut String,
    ) -> VbResult<Option<(i16, i16)>> {
        let Some(gi) = self.r_check_lider(ui, ref_error)? else {
            return Ok(None);
        };
        if trim(otro).is_empty() {
            *ref_error = "No has seleccionado ningún clan".to_string();
            return Ok(None);
        }
        let gig = self.guild_index(otro);
        if gig < 1 || gig > self.cantidad_de_clanes() {
            self.log_error(&format!("ModGuilds.{func}: {gi} acepta de {otro}"));
            *ref_error = "Inconsistencia en el sistema de clanes. Avise a un administrador (GIG fuera de rango)".to_string();
            return Ok(None);
        }
        Ok(Some((gi, gig)))
    }

    /// `r_AceptarPropuestaDePaz` (modGuilds.bas:1011).
    pub fn r_aceptar_propuesta_de_paz(
        &mut self,
        ui: i16,
        paz: &mut String,
        ref_error: &mut String,
    ) -> VbResult<i16> {
        let Some((gi, gig)) = self.r_check_otro(ui, paz, "r_AceptarPropuestaDePaz", ref_error)?
        else {
            return Ok(0);
        };
        if self.clan(gi)?.get_relacion(gig)? != relacion::GUERRA {
            *ref_error = "No estás en guerra con ese clan".to_string();
            return Ok(0);
        }
        if !self.clan(gi)?.hay_propuesta(gig, relacion::PAZ) {
            *ref_error = "No hay ninguna propuesta de paz para aceptar".to_string();
            return Ok(0);
        }
        self.clan_mut(gi)?.anular_propuestas(gig);
        self.clan_mut(gig)?.anular_propuestas(gi);
        self.clan_mut(gi)?.set_relacion(gig, relacion::PAZ)?;
        self.clan_mut(gig)?.set_relacion(gi, relacion::PAZ)?;
        Ok(gig)
    }

    /// `r_RechazarPropuestaDeAlianza` (modGuilds.bas:1058) y `r_RechazarPropuestaDePaz`
    /// (modGuilds.bas:1102).
    pub fn r_rechazar_propuesta(
        &mut self,
        ui: i16,
        tipo: i32,
        pro: &mut String,
        ref_error: &mut String,
    ) -> VbResult<i16> {
        let func = if tipo == relacion::ALIADOS {
            "r_RechazarPropuestaDeAlianza"
        } else {
            "r_RechazarPropuestaDePaz"
        };
        let Some((gi, gig)) = self.r_check_otro(ui, pro, func, ref_error)? else {
            return Ok(0);
        };
        if !self.clan(gi)?.hay_propuesta(gig, tipo) {
            let t = if tipo == relacion::ALIADOS {
                "alianza"
            } else {
                "paz"
            };
            *ref_error = format!("No hay propuesta de {t} del clan {pro}");
            return Ok(0);
        }
        self.clan_mut(gi)?.anular_propuestas(gig);
        let t = if tipo == relacion::ALIADOS {
            "alianza"
        } else {
            "paz"
        };
        let news = format!(
            "{} ha rechazado nuestra propuesta de {t}. {}",
            self.clan(gi)?.guild_name,
            self.clan(gig)?.get_guild_news()
        );
        self.clan(gig)?.set_guild_news(&news);
        Ok(gig)
    }

    /// `r_AceptarPropuestaDeAlianza` (modGuilds.bas:1146).
    pub fn r_aceptar_propuesta_de_alianza(
        &mut self,
        ui: i16,
        allie: &mut String,
        ref_error: &mut String,
    ) -> VbResult<i16> {
        let Some((gi, gig)) =
            self.r_check_otro(ui, allie, "r_AceptarPropuestaDeAlianza", ref_error)?
        else {
            return Ok(0);
        };
        if self.clan(gi)?.get_relacion(gig)? != relacion::PAZ {
            *ref_error = "No estás en paz con el clan, solo puedes aceptar propuesas de alianzas con alguien que estes en paz.".to_string();
            return Ok(0);
        }
        if !self.clan(gi)?.hay_propuesta(gig, relacion::ALIADOS) {
            *ref_error = "No hay ninguna propuesta de alianza para aceptar.".to_string();
            return Ok(0);
        }
        self.clan_mut(gi)?.anular_propuestas(gig);
        self.clan_mut(gig)?.anular_propuestas(gi);
        self.clan_mut(gi)?.set_relacion(gig, relacion::ALIADOS)?;
        self.clan_mut(gig)?.set_relacion(gi, relacion::ALIADOS)?;
        Ok(gig)
    }

    /// `r_ClanGeneraPropuesta` (modGuilds.bas:1196).
    pub fn r_clan_genera_propuesta(
        &mut self,
        ui: i16,
        otro_clan: &mut String,
        tipo: i32,
        detalle: &str,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "No eres miembro de ningún clan".to_string();
            return Ok(false);
        }
        let otro = self.guild_index(otro_clan);
        if otro == gi {
            *ref_error = "No puedes declarar relaciones con tu propio clan".to_string();
            return Ok(false);
        }
        if otro <= 0 || otro > self.cantidad_de_clanes() {
            *ref_error =
                "El sistema de clanes esta inconsistente, el otro clan no existe!".to_string();
            return Ok(false);
        }
        if self.clan(otro)?.hay_propuesta(gi, tipo) {
            *ref_error = format!(
                "Ya hay propuesta de {} con {otro_clan}",
                relacion_to_string(tipo)
            );
            return Ok(false);
        }
        let name = self.users[ui as usize].name.clone();
        if !self.clan_manda(ui, &name, gi)? {
            *ref_error = "No eres el líder de tu clan".to_string();
            return Ok(false);
        }
        let rel = self.clan(gi)?.get_relacion(otro)?;
        if tipo == relacion::PAZ && rel != relacion::GUERRA {
            *ref_error = format!("No estás en guerra con {otro_clan}");
            return Ok(false);
        }
        if tipo == relacion::ALIADOS && rel != relacion::PAZ {
            *ref_error = format!(
                "Para solicitar alianza no debes estar ni aliado ni en guerra con {otro_clan}"
            );
            return Ok(false);
        }
        self.clan_mut(otro)?.set_propuesta(tipo, gi, detalle);
        Ok(true)
    }

    /// `r_VerPropuesta` (modGuilds.bas:1250).
    pub fn r_ver_propuesta(
        &mut self,
        ui: i16,
        otro_guild: &mut String,
        tipo: i32,
        ref_error: &mut String,
    ) -> VbResult<String> {
        ref_error.clear();
        let Some(gi) = self.r_check_lider(ui, ref_error)? else {
            return Ok(String::new());
        };
        let otro = self.guild_index(otro_guild);
        if !self.clan(gi)?.hay_propuesta(otro, tipo) {
            *ref_error = "No existe la propuesta solicitada".to_string();
            return Ok(String::new());
        }
        Ok(self.clan(gi)?.get_propuesta(otro))
    }

    /// `r_ListaDePropuestas` (modGuilds.bas:1279). `None` = array sin dimensionar (el
    /// usuario no está en un clan). El iterador compartido puede devolver 0 y
    /// `guilds(0)` da error 9 (R-052).
    pub fn r_lista_de_propuestas(&mut self, ui: i16, tipo: i32) -> VbResult<Option<Vec<String>>> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(None);
        }
        let count = self.clan(gi)?.cantidad_propuestas(tipo);
        let mut proposals = vec![String::new(); (count as usize).max(1)];
        for p in proposals.iter_mut().take(count.max(0) as usize) {
            let idx = self.clan_mut(gi)?.iterador_proxima_propuesta(tipo);
            *p = self.clan(idx)?.guild_name.clone();
        }
        Ok(Some(proposals))
    }

    /// `a_RechazarAspiranteChar` (modGuilds.bas:1309).
    pub fn a_rechazar_aspirante_char(
        &mut self,
        aspirante: &str,
        gi: i16,
        detalles: &str,
    ) -> VbResult<()> {
        let a = sanitize_char_name(aspirante);
        self.clan(gi)?
            .informar_rechazo_en_char(&self.paths, &a, detalles);
        Ok(())
    }

    /// `a_ObtenerRechazoDeChar` (modGuilds.bas:1322): lee y borra `MotivoRechazo`.
    pub fn a_obtener_rechazo_de_char(&mut self, aspirante: &str) -> String {
        let a = sanitize_char_name(aspirante);
        let path = self.paths.charfile(&a);
        let r = get_var(&path, "GUILD", "MotivoRechazo");
        wv(&path, "GUILD", "MotivoRechazo", None);
        r
    }

    /// `a_RechazarAspirante` (modGuilds.bas:1336). No controla que sea el líder (R-055).
    pub fn a_rechazar_aspirante(
        &mut self,
        ui: i16,
        nombre: &str,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "No perteneces a ningún clan".to_string();
            return Ok(false);
        }
        if self.opts.clanes_con_roles && !self.clan_permite(ui, puede::SOLICITUDES)? {
            *ref_error = "Tu rol en el clan no te deja hacer eso.".to_string();
            return Ok(false);
        }
        let nro = self.clan(gi)?.numero_de_aspirante(nombre);
        if nro == 0 {
            *ref_error = format!("{nombre} no es aspirante a tu clan");
            return Ok(false);
        }
        self.clan(gi)?.retirar_aspirante(&self.paths, nombre, nro)?;
        if self.opts.clanes_con_roles {
            self.clan_cambio(gi)?;
        }
        *ref_error = format!(
            "Fue rechazada tu solicitud de ingreso a {}",
            self.clan(gi)?.guild_name
        );
        Ok(true)
    }

    /// `a_DetallesAspirante` (modGuilds.bas:1360).
    pub fn a_detalles_aspirante(&mut self, ui: i16, nombre: &str) -> VbResult<String> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            return Ok(String::new());
        }
        if !self.clan_puede(ui, gi, puede::SOLICITUDES)? {
            return Ok(String::new());
        }
        let nro = self.clan(gi)?.numero_de_aspirante(nombre);
        if nro > 0 {
            return Ok(self.clan(gi)?.detalles_solicitud_aspirante(nro));
        }
        Ok(String::new())
    }

    /// `SendDetallesPersonaje` (modGuilds.bas:1380).
    pub fn send_detalles_personaje(&mut self, ui: i16, personaje: &str) -> VbResult<()> {
        let gi = self.users[ui as usize].guild_index;
        let personaje = ucase(personaje);
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            self.write_console_msg(1, ui, "No perteneces a ningún clan", font::INFO);
            return Ok(());
        }
        if !self.clan_puede(ui, gi, puede::SOLICITUDES)? {
            self.write_console_msg(1, ui, "No eres el líder de tu clan", font::INFO);
            return Ok(());
        }
        let personaje = sanitize_char_name(&personaje);
        if self.clan(gi)?.numero_de_aspirante(&personaje) == 0 {
            let list = self.clan(gi)?.get_member_list()?;
            if !list.contains(&personaje) {
                self.write_console_msg(
                    1,
                    ui,
                    "El personaje no es ni aspirante ni miembro del clan",
                    font::INFO,
                );
                return Ok(());
            }
        }
        let f =
            IniReader::load(&self.paths.charfile(&personaje)).map_err(|_| VbError::FileNotFound)?;
        let g = |s: &str, k: &str| f.get_value(s, k);
        let actual = vb6compat::num::cint(val(&g("GUILD", "GuildIndex")))?;
        let guild_name = if actual > 0 && actual <= self.cantidad_de_clanes() {
            format!("<{}>", self.clan(actual)?.guild_name)
        } else {
            "Ninguno".to_string()
        };
        let mut miembro = g("GUILD", "Miembro");
        let n = miembro.chars().count();
        if n > 400 {
            miembro = format!("..{}", miembro.chars().skip(n - 400).collect::<String>());
        }
        let byte_of = |s: &str| -> VbResult<u8> { vb6compat::num::long_to_byte(clng_str(s)?) };
        let p = ServerPacket::CharacterInfo {
            char_name: personaje.clone(),
            race: byte_of(&g("INIT", "Raza"))?,
            class: byte_of(&g("INIT", "Clase"))?,
            gender: byte_of(&g("INIT", "Genero"))?,
            level: cbyte_str(&g("STATS", "ELV"))?,
            gold: clng_str(&g("STATS", "GLD"))?,
            bank: clng_str(&g("STATS", "Banco"))?,
            reputation: clng_str(&g("REP", "Promedio"))?,
            previous_petitions: g("GUILD", "Pedidos"),
            current_guild: guild_name,
            previous_guilds: miembro,
            royal_army: cbool_str(&g("FACCIONES", "EjercitoReal"))?,
            caos_legion: cbool_str(&g("FACCIONES", "EjercitoCaos"))?,
            citicens_killed: clng_str(&g("FACCIONES", "CiudMatados"))?,
            criminals_killed: clng_str(&g("FACCIONES", "CrimMatados"))?,
        };
        self.write(ui, &p);
        Ok(())
    }

    /// `a_NuevoAspirante` (modGuilds.bas:1460).
    pub fn a_nuevo_aspirante(
        &mut self,
        ui: i16,
        clan: &mut String,
        solicitud: &str,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        if self.users[ui as usize].guild_index > 0 {
            *ref_error =
                "Ya perteneces a un clan, debes salir del mismo antes de solicitar ingresar a otro"
                    .to_string();
            return Ok(false);
        }
        if self.es_newbie(ui) {
            *ref_error = "Los newbies no tienen derecho a entrar a un clan.".to_string();
            return Ok(false);
        }
        let nuevo = self.guild_index(clan);
        if nuevo == 0 {
            *ref_error = "Ese clan no existe! Avise a un administrador.".to_string();
            return Ok(false);
        }
        if self.opts.clanes_con_roles {
            let cupo = self.clan_cupo(nuevo)?;
            if !self.clan_activo(nuevo) {
                *ref_error = "Ese clan ya no existe.".to_string();
                return Ok(false);
            }
            if self.clan(nuevo)?.lleno(cupo)? {
                *ref_error = format!("El clan está lleno: tiene {cupo} miembros.");
                return Ok(false);
            }
        }
        if !self.m_estado_permite_entrar(ui, nuevo)? {
            let n = self.clan(nuevo)?.alineacion;
            let al = alineacion_to_string(n);
            *ref_error = if self.clan_sin_ejercito(nuevo)? {
                "Ese clan no es de ningún ejército y no puede sumar gente.".to_string()
            } else if self.opts.clanes_de_faccion {
                format!("Ese clan es sólo para los de su ejército: {al}.{}", self.quien_entra_sin_ejercito(n))
            } else {
                format!("Tu no puedes entrar a un clan de alineación {al}")
            };
            return Ok(false);
        }
        if self.clan(nuevo)?.cantidad_aspirantes()? >= MAXASPIRANTES {
            *ref_error = "El clan tiene demasiados aspirantes. Contáctate con un miembro para que procese las solicitudes.".to_string();
            return Ok(false);
        }
        let name = self.users[ui as usize].name.clone();
        self.retirar_solicitud(&name)?;
        self.clan(nuevo)?
            .nuevo_aspirante(&self.paths, &name, solicitud)?;
        if self.opts.clanes_con_roles {
            self.clan_cambio(nuevo)?;
        }
        Ok(true)
    }

    /// Retira la solicitud que `name` tenga en otro clan. Devuelve cuál.
    fn retirar_solicitud(&mut self, name: &str) -> VbResult<Option<i16>> {
        let viejo = get_var(&self.paths.charfile(name), "GUILD", "ASPIRANTEA");
        let gi = if viejo.is_empty() { 0 } else { cint_str(&viejo)? };
        if gi == 0 {
            return Ok(None);
        }
        let nro = self.clan(gi)?.numero_de_aspirante(name);
        if nro == 0 {
            return Ok(None);
        }
        self.clan(gi)?.retirar_aspirante(&self.paths, name, nro)?;
        Ok(Some(gi))
    }

    /// D-566: el personaje se pone en venta.
    pub(crate) fn clan_retirar_solicitud(&mut self, name: &str) -> VbResult<()> {
        if let Some(gi) = self.retirar_solicitud(name)? {
            if self.opts.clanes_con_roles {
                self.clan_cambio(gi)?;
            }
        }
        Ok(())
    }

    /// `a_AceptarAspirante` (modGuilds.bas:1514).
    pub fn a_aceptar_aspirante(
        &mut self,
        ui: i16,
        aspirante: &str,
        ref_error: &mut String,
    ) -> VbResult<bool> {
        let gi = self.users[ui as usize].guild_index;
        if gi <= 0 || gi > self.cantidad_de_clanes() {
            *ref_error = "No perteneces a ningún clan".to_string();
            return Ok(false);
        }
        if !self.clan_puede(ui, gi, puede::SOLICITUDES)? {
            *ref_error = "No eres el líder de tu clan".to_string();
            return Ok(false);
        }
        if self.opts.clanes_con_roles {
            let cupo = self.clan_cupo(gi)?;
            if self.clan(gi)?.lleno(cupo)? {
                *ref_error = format!("El clan está lleno: tiene {cupo} miembros. El cupo se agranda en Mejoras.");
                return Ok(false);
            }
        }
        let nro = self.clan(gi)?.numero_de_aspirante(aspirante);
        if nro == 0 {
            *ref_error = "El Pj no es aspirante al clan".to_string();
            return Ok(false);
        }
        let n = self.clan(gi)?.alineacion;
        let al = alineacion_to_string(n);
        // D-612: al que quedó esperando de antes no se le borra el pedido.
        if self.clan_sin_ejercito(gi)? {
            *ref_error = "Tu clan no es de ningún ejército: para sumar gente, el líder tiene que pasarlo al suyo.".to_string();
            return Ok(false);
        }
        let de_ejercito = self.opts.clanes_de_faccion;
        let sin_ejercito = self.quien_entra_sin_ejercito(n);
        let no_puede = |quien: &str| {
            if de_ejercito {
                format!("{quien} no está en el ejército de tu clan: {al}.{sin_ejercito}")
            } else {
                format!("{quien} no puede entrar a un clan {al}")
            }
        };
        let aui = self.name_index(aspirante);
        let rechazo = if aui > 0 {
            if !self.m_estado_permite_entrar(aui, gi)? {
                Some(no_puede(aspirante))
            } else if self.users[aui as usize].guild_index != 0 {
                Some(format!("{aspirante} ya es parte de otro clan."))
            } else {
                None
            }
        } else if !self.m_estado_permite_entrar_char(aspirante, gi)? {
            Some(no_puede(aspirante))
        } else if self.get_guild_index_from_char(aspirante)? != 0 {
            Some(format!("{aspirante} ya es parte de otro clan."))
        } else {
            None
        };
        if let Some(e) = rechazo {
            *ref_error = e;
            self.clan(gi)?
                .retirar_aspirante(&self.paths, aspirante, nro)?;
            return Ok(false);
        }
        self.clan(gi)?
            .retirar_aspirante(&self.paths, aspirante, nro)?;
        self.clan(gi)?
            .aceptar_nuevo_miembro(&self.paths, aspirante)?;
        if self.opts.clanes_con_roles {
            self.clan_al_entrar(gi, aspirante, false)?;
        }
        if aui > 0 {
            self.refresh_char_status(aui)?;
        }
        Ok(true)
    }

    /// `ui`, que se llama `name`, es el líder de `gi`; con los roles (D-530), también el Segundo.
    fn clan_manda(&mut self, ui: i16, name: &str, gi: i16) -> VbResult<bool> {
        if self.opts.clanes_con_roles {
            return Ok(self.clan_rol(ui)? >= rol::SEGUNDO);
        }
        self.m_es_guild_leader(name, gi)
    }

    /// `ui` es el líder de `gi`; con los roles (D-530), cualquiera que tenga el permiso `que`.
    fn clan_puede(&mut self, ui: i16, gi: i16, que: u8) -> VbResult<bool> {
        if self.opts.clanes_con_roles {
            return self.clan_permite(ui, que);
        }
        let name = self.users[ui as usize].name.clone();
        self.m_es_guild_leader(&name, gi)
    }

    // ------------------------------------------------------------------ handlers

    fn guild_msg(&mut self, ui: i16, msg: &str) {
        self.write_console_msg(1, ui, msg, font::GUILD);
    }

    pub(crate) fn send_guild_console(&mut self, gi: i16, msg: String) {
        self.send_data(
            SendTarget::ToGuildMembers,
            gi,
            &ServerPacket::ConsoleMsg {
                console: 1,
                chat: msg,
                font_index: font::GUILD,
            },
        );
    }

    fn send_wave(&mut self, route: SendTarget, idx: i16, wave: u8) {
        self.send_data(route, idx, &ServerPacket::PlayWave { wave, x: 0, y: 0 });
    }

    /// Handlers de clanes de `Protocol.bas`. Devuelve el paquete si no es de clanes.
    pub fn handle_guild_packet(
        &mut self,
        ui: i16,
        p: ClientPacket,
    ) -> VbResult<Option<ClientPacket>> {
        let mut err = String::new();
        match p {
            // Protocol.bas:1861
            ClientPacket::RequestGuildLeaderInfo => self.send_guild_leader_info(ui)?,
            // Protocol.bas:2774
            ClientPacket::CreateNewGuild {
                desc,
                guild_name,
                site,
                codex,
            } => {
                let codex = split_sep(&codex);
                let al = self.users[ui as usize].fundando_guild_alineacion;
                if self.crear_nuevo_clan(ui, &desc, &guild_name, &site, &codex, al, &mut err)? {
                    let gi = self.users[ui as usize].guild_index;
                    let msg = format!(
                        "{} fundó el clan {} de alineación {}.",
                        self.users[ui as usize].name,
                        guild_name,
                        self.guild_alignment(gi)
                    );
                    self.send_data(
                        SendTarget::ToAll,
                        ui,
                        &ServerPacket::ConsoleMsg {
                            console: 1,
                            chat: msg,
                            font_index: font::GUILD,
                        },
                    );
                    self.send_wave(SendTarget::ToAll, 0, sonido::CREACIONCLAN);
                    self.refresh_char_status(ui)?;
                } else {
                    self.guild_msg(ui, &err);
                }
            }
            // Protocol.bas:3388
            ClientPacket::ClanCodexUpdate { desc, codex } => {
                let gi = self.users[ui as usize].guild_index;
                if self.opts.clanes_con_roles && self.clan_rol(ui)? < rol::SEGUNDO {
                    self.guild_msg(ui, "El códex lo cambian el líder y el Segundo al mando.");
                    return Ok(None);
                }
                self.change_codex_and_desc(&desc, &split_sep(&codex), gi)?;
            }
            // Protocol.bas:3534
            ClientPacket::GuildAcceptPeace { mut guild } => {
                let otro = self.r_aceptar_propuesta_de_paz(ui, &mut guild, &mut err)?;
                if otro == 0 {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    self.send_guild_console(gi, format!("Tu clan ha firmado la paz con {guild}"));
                    let n = self.guild_name(gi);
                    self.send_guild_console(otro, format!("Tu clan ha firmado la paz con {n}"));
                }
            }
            // Protocol.bas:3590
            ClientPacket::GuildRejectAlliance { mut guild } => {
                let otro =
                    self.r_rechazar_propuesta(ui, relacion::ALIADOS, &mut guild, &mut err)?;
                if otro == 0 {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    self.send_guild_console(
                        gi,
                        format!("Tu clan rechazado la propuesta de alianza de {guild}"),
                    );
                    let n = self.guild_name(gi);
                    self.send_guild_console(
                        otro,
                        format!("{n} ha rechazado nuestra propuesta de alianza con su clan."),
                    );
                }
            }
            // Protocol.bas:3646
            ClientPacket::GuildRejectPeace { mut guild } => {
                let otro = self.r_rechazar_propuesta(ui, relacion::PAZ, &mut guild, &mut err)?;
                if otro == 0 {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    self.send_guild_console(
                        gi,
                        format!("Tu clan rechazado la propuesta de paz de {guild}"),
                    );
                    let n = self.guild_name(gi);
                    self.send_guild_console(
                        otro,
                        format!("{n} ha rechazado nuestra propuesta de paz con su clan."),
                    );
                }
            }
            // Protocol.bas:3702 (al otro clan le avisa "firmado la paz", como el original)
            ClientPacket::GuildAcceptAlliance { mut guild } => {
                let otro = self.r_aceptar_propuesta_de_alianza(ui, &mut guild, &mut err)?;
                if otro == 0 {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    self.send_guild_console(
                        gi,
                        format!("Tu clan ha firmado la alianza con {guild}"),
                    );
                    let n = self.guild_name(gi);
                    self.send_guild_console(otro, format!("Tu clan ha firmado la paz con {n}"));
                }
            }
            // Protocol.bas:3758 / 3812
            ClientPacket::GuildOfferPeace {
                mut guild,
                proposal,
            } => {
                if self.r_clan_genera_propuesta(
                    ui,
                    &mut guild,
                    relacion::PAZ,
                    &proposal,
                    &mut err,
                )? {
                    self.guild_msg(ui, "Propuesta de paz enviada");
                } else {
                    self.guild_msg(ui, &err);
                }
            }
            ClientPacket::GuildOfferAlliance {
                mut guild,
                proposal,
            } => {
                if self.r_clan_genera_propuesta(
                    ui,
                    &mut guild,
                    relacion::ALIADOS,
                    &proposal,
                    &mut err,
                )? {
                    self.guild_msg(ui, "Propuesta de alianza enviada");
                } else {
                    self.guild_msg(ui, &err);
                }
            }
            // Protocol.bas:3866 / 3921
            ClientPacket::GuildAllianceDetails { mut guild } => {
                let d = self.r_ver_propuesta(ui, &mut guild, relacion::ALIADOS, &mut err)?;
                if d.is_empty() {
                    self.guild_msg(ui, &err);
                } else {
                    self.write(ui, &ServerPacket::OfferDetails { details: d });
                }
            }
            ClientPacket::GuildPeaceDetails { mut guild } => {
                let d = self.r_ver_propuesta(ui, &mut guild, relacion::PAZ, &mut err)?;
                if d.is_empty() {
                    self.guild_msg(ui, &err);
                } else {
                    self.write(ui, &ServerPacket::OfferDetails { details: d });
                }
            }
            // Protocol.bas:3976
            ClientPacket::GuildRequestJoinerInfo { user } => {
                let d = self.a_detalles_aspirante(ui, &user)?;
                if d.is_empty() {
                    self.guild_msg(
                        ui,
                        "El personaje no ha mandado solicitud, o no estás habilitado para verla.",
                    );
                } else {
                    self.write(ui, &ServerPacket::ShowUserRequest { details: d });
                }
            }
            // Protocol.bas:4030 / 4047. Con el array sin dimensionar, `LBound` da error 9
            // dentro de `Write*ProposalsList`, que lo traga tras haber escrito el ID (R-059).
            ClientPacket::GuildAlliancePropList | ClientPacket::GuildPeacePropList => {
                let (tipo, id) = if matches!(p, ClientPacket::GuildAlliancePropList) {
                    (relacion::ALIADOS, 104u8)
                } else {
                    (relacion::PAZ, 105u8)
                };
                match self.r_lista_de_propuestas(ui, tipo)? {
                    None => self.write_raw(ui, &[id]),
                    Some(list) => {
                        let tmp = join_sep(&list);
                        let pk = if tipo == relacion::ALIADOS {
                            ServerPacket::AlianceProposalsList { tmp }
                        } else {
                            ServerPacket::PeaceProposalsList { tmp }
                        };
                        self.write(ui, &pk);
                    }
                }
            }
            // Protocol.bas:4064
            ClientPacket::GuildDeclareWar { mut guild } => {
                let otro = self.r_declarar_guerra(ui, &mut guild, &mut err)?;
                if otro == 0 {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    self.send_guild_console(
                        gi,
                        format!("TU CLAN HA ENTRADO EN GUERRA CON {guild}"),
                    );
                    let n = self.guild_name(gi);
                    self.send_guild_console(otro, format!("{n} LE DECLARA LA GUERRA A TU CLAN"));
                    self.send_wave(SendTarget::ToGuildMembers, gi, sonido::DECLAREWAR);
                    self.send_wave(SendTarget::ToGuildMembers, otro, sonido::DECLAREWAR);
                }
            }
            // Protocol.bas:4123
            ClientPacket::GuildNewWebsite { unused } => self.actualizar_web_site(ui, &unused)?,
            // Protocol.bas:4166
            ClientPacket::GuildAcceptNewMember { user_name } => {
                if !self.a_aceptar_aspirante(ui, &user_name, &mut err)? {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    let t = self.name_index(&user_name);
                    if t > 0 {
                        self.m_conectar_miembro_a_clan(t, gi)?;
                        self.refresh_char_status(t)?;
                        if self.opts.clanes_con_roles {
                            self.clan_refrescar(t)?;
                        }
                    }
                    self.send_guild_console(
                        gi,
                        format!("{user_name} ha sido aceptado como miembro del clan."),
                    );
                    self.send_wave(SendTarget::ToGuildMembers, gi, sonido::ACEPTADOCLAN);
                }
            }
            // Protocol.bas:4226
            ClientPacket::GuildRejectNewMember { user_name, reason } => {
                if !self.a_rechazar_aspirante(ui, &user_name, &mut err)? {
                    self.guild_msg(ui, &err);
                } else {
                    let t = self.name_index(&user_name);
                    if t > 0 {
                        self.guild_msg(t, &format!("{err} : {reason}"));
                    } else {
                        let gi = self.users[ui as usize].guild_index;
                        self.a_rechazar_aspirante_char(&user_name, gi, &reason)?;
                    }
                }
            }
            // Protocol.bas:4289
            ClientPacket::GuildKickMember { user_name } => {
                let gi = self.m_echar_miembro_de_clan(ui, &user_name)?;
                if gi > 0 {
                    self.send_guild_console(gi, format!("{user_name} fue expulsado del clan."));
                    self.send_wave(SendTarget::ToGuildMembers, gi, sonido::DECLAREWAR);
                } else {
                    self.guild_msg(ui, "No puedes expulsar ese personaje del clan.");
                }
            }
            // Protocol.bas:4344
            ClientPacket::GuildUpdateNews { unused } => self.actualizar_noticias(ui, &unused)?,
            // Protocol.bas:4387
            ClientPacket::GuildMemberInfo { unused } => {
                self.send_detalles_personaje(ui, &unused)?
            }
            // Protocol.bas:4430
            ClientPacket::GuildOpenElections => {
                if !self.v_abrir_elecciones(ui, &mut err)? {
                    self.guild_msg(ui, &err);
                } else {
                    let gi = self.users[ui as usize].guild_index;
                    let name = self.users[ui as usize].name.clone();
                    self.send_guild_console(
                        gi,
                        format!("¡Han comenzado las elecciones del clan! Puedes votar escribiendo /VOTO seguido del nombre del personaje, por ejemplo: /VOTO {name}"),
                    );
                }
            }
            // Protocol.bas:4455
            ClientPacket::GuildRequestMembership {
                mut guild,
                application,
            } => {
                if !self.a_nuevo_aspirante(ui, &mut guild, &application, &mut err)? {
                    self.guild_msg(ui, &err);
                } else {
                    self.guild_msg(
                        ui,
                        &format!(
                            "Tu solicitud ha sido enviada. Espera prontas noticias del líder de {guild}."
                        ),
                    );
                }
            }
            // Protocol.bas:4509
            ClientPacket::GuildRequestDetails { mut unused } => {
                self.send_guild_details(ui, &mut unused)?
            }
            // Protocol.bas:4624
            ClientPacket::GuildLeave => {
                let name = self.users[ui as usize].name.clone();
                let gi = self.m_echar_miembro_de_clan(ui, &name)?;
                if gi > 0 {
                    self.guild_msg(ui, "Dejas el clan.");
                    self.send_guild_console(gi, format!("{name} deja el clan."));
                } else {
                    let m = if self.opts.clanes_con_roles && self.clan_rol(ui)? == rol::LIDER {
                        "Sos el líder: dejale el mando a otro o disolvé el clan."
                    } else {
                        "Tu no puedes salir de ningún clan."
                    };
                    self.guild_msg(ui, m);
                }
            }
            // Protocol.bas:5456 (`Statistics.ParseChat` sólo alimenta estadísticas)
            ClientPacket::GuildMessage { chat } => {
                let gi = self.users[ui as usize].guild_index;
                if !chat.is_empty() && gi > 0 {
                    let (name, ci) = {
                        let u = &self.users[ui as usize];
                        (u.name.clone(), u.ch.char_index)
                    };
                    self.send_data(
                        SendTarget::ToDiosesYclan,
                        gi,
                        &ServerPacket::GuildChat {
                            chat: format!("{name}> {chat}"),
                        },
                    );
                    self.send_data(
                        SendTarget::ToClanArea,
                        ui,
                        &chat_over_head(&format!("< {chat} >"), ci, VB_YELLOW),
                    );
                } else if !chat.is_empty() && self.users[ui as usize].cliente_nuevo {
                    // C-239: el VB6 no contesta nada y parece que se mandó.
                    self.guild_msg(ui, "No pertenecés a ningún clan: nadie leyó tu mensaje.");
                }
            }
            // Protocol.bas:5589
            ClientPacket::GuildOnline => {
                let gi = self.users[ui as usize].guild_index;
                let list = self.m_lista_de_miembros_online(ui, gi);
                if gi != 0 {
                    self.write_console_msg(
                        1,
                        ui,
                        &format!("Compañeros de tu clan conectados: {list}"),
                        font::GUILDMSG,
                    );
                } else {
                    self.write_console_msg(1, ui, "No pertences a ningún clan.", font::GUILDMSG);
                }
            }
            // Protocol.bas:5876
            ClientPacket::GuildVote { vote } => {
                if !self.v_usuario_vota(ui, &vote, &mut err)? {
                    self.guild_msg(ui, &format!("Voto NO contabilizado: {err}"));
                } else {
                    self.guild_msg(ui, "Voto contabilizado.");
                }
            }
            // Protocol.bas:6380 (`eClanType`: RoyalArmy, Evil, Neutral, GM, Legal, Criminal)
            ClientPacket::GuildFundate { clan_type } => {
                let al = match clan_type {
                    0 => alineacion::ARMADA,
                    1 => alineacion::LEGION,
                    2 => alineacion::NEUTRO,
                    3 => alineacion::MASTER,
                    4 => alineacion::CIUDA,
                    5 => alineacion::CRIMINAL,
                    // D-612: el cliente nuevo no lo pregunta, el clan es del ejército del que lo funda.
                    ao_protocol::clan::FUNDAR_DE_MI_EJERCITO => self.alineacion_de_su_ejercito(ui).unwrap_or(alineacion::NEUTRO),
                    _ => {
                        self.guild_msg(ui, "Alineación inválida.");
                        return Ok(None);
                    }
                };
                self.users[ui as usize].fundando_guild_alineacion = al;
                if self.puede_fundar_un_clan(ui, al, &mut err) {
                    self.write(ui, &ServerPacket::ShowGuildFundationForm);
                } else {
                    self.users[ui as usize].fundando_guild_alineacion = 0;
                    self.guild_msg(ui, &err);
                    // D-527: en el VB6 no la tiraba nadie; ahora sale de los jefes.
                    if err == SIN_GEMA && self.opts.jefes_para_grupos {
                        self.guild_msg(ui, "La sueltan los grandes dragones y, más raro, los demás jefes.");
                    }
                    // D-529
                    if err.contains("Gema") && self.data.fundar_clan.is_some() {
                        self.guild_msg(ui, "Las gemas las sueltan los jefes, muy raro, y cada uno tiene la suya: pasá el mouse por encima de la gema para ver cuáles.");
                    }
                }
            }
            // Protocol.bas:6638 (sólo Admin/Dios)
            ClientPacket::GuildMemberList { guild } => {
                if self.users[ui as usize].flags.privilegios & (pt::ADMIN | pt::DIOS) != 0 {
                    let guild: String = guild.chars().filter(|&c| c != '\\' && c != '/').collect();
                    let path = self.paths.save(&format!("guilds\\{guild}-members.mem"));
                    if !path.exists() {
                        self.write_console_msg(
                            1,
                            ui,
                            &format!("No existe el clan: {guild}"),
                            font::INFO,
                        );
                    } else {
                        let f = vb6compat::ini::ProfileFile::load(&path);
                        let count = vb6compat::num::cint(val(&f.get("INIT", "NroMembers")))?;
                        for i in 1..=count {
                            let n = f.get("Members", &format!("Member{i}"));
                            self.write_console_msg(1, ui, &format!("{n}<{guild}>"), font::INFO);
                        }
                    }
                }
            }
            other => return Ok(Some(other)),
        }
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relaciones_string() {
        // modGuilds.bas:622/635.
        assert_eq!(relacion_to_string(relacion::ALIADOS), "A");
        assert_eq!(relacion_to_string(relacion::GUERRA), "G");
        assert_eq!(relacion_to_string(relacion::PAZ), "P");
        assert_eq!(relacion_to_string(7), "");
        assert_eq!(string_to_relacion(" g "), relacion::GUERRA);
        assert_eq!(string_to_relacion("a"), relacion::ALIADOS);
        assert_eq!(string_to_relacion(""), relacion::PAZ);
        assert_eq!(string_to_relacion("P"), relacion::PAZ);
        assert_eq!(string_to_relacion("X"), relacion::PAZ);
    }

    #[test]
    fn alineaciones_string() {
        // modGuilds.bas:588/605: ida y vuelta.
        for a in 1..=7 {
            assert_eq!(string_to_alineacion(alineacion_to_string(a)), a);
        }
        assert_eq!(alineacion_to_string(0), "");
        assert_eq!(alineacion_to_string(alineacion::LEGION), "Legión oscura");
    }

    #[test]
    fn nombre_valido() {
        // modGuilds.bas:648.
        assert!(guild_name_valido("Los Pibes"));
        assert!(guild_name_valido("ÿ"));
        assert!(!guild_name_valido("clan1"));
        assert!(!guild_name_valido("ñandu"));
        assert!(!guild_name_valido("a.b"));
        assert!(guild_name_valido(""));
    }

    #[test]
    fn split_y_saneo() {
        assert!(split_sep("").is_empty());
        assert_eq!(split_sep("a\0b"), vec!["a", "b"]);
        assert_eq!(join_sep(&[String::new()]), "");
        assert_eq!(sanitize_char_name("..\\a/b.c"), "abc");
        assert!(cbool_str("1").unwrap());
        assert!(!cbool_str("0").unwrap());
        assert!(cbool_str("").is_err());
    }
}
