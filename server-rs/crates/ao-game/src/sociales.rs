//! Sistemas sociales de la familia Imperium que el VB6 de CoverAO no tiene (REFERENCIA-IMPERIUM
//! §6): chat global y de facción (#38, D-175), transferir oro (#31, D-176) y la entrada de los
//! paquetes extra del cliente nuevo (`ao_protocol::PaqueteExtraCliente`). El correo está en
//! [`crate::correo`], los retos en [`crate::retos`] y las subastas en [`crate::subastas`].
//!
//! El ejecutable VB6 no conoce estos comandos (su `ParseUserCommand` ignora los que no tiene),
//! así que llegan sólo del cliente nuevo, como texto en `PaqueteExtraCliente::Comando`. Las
//! respuestas son mensajes de consola comunes, que el cliente viejo también entiende (el chat
//! global le llega a todos).

use std::collections::HashMap;

use crate::consts::MAXORO;
use crate::inv::distancia;
use crate::send::{console_msg, font, SendTarget};
use crate::world::World;
use ao_data::consts::{npc_type, player_type};
use ao_data::maps::WorldPos;
use ao_protocol::PaqueteExtraCliente;
use vb6compat::ini::{get_var, write_var};
use vb6compat::VbResult;

/// Nivel mínimo para hablar por `/GLOBAL` (los GMs no tienen mínimo).
pub const NIVEL_MIN_GLOBAL: u8 = 5;
/// Milisegundos entre dos `/GLOBAL` del mismo jugador.
pub const INTERVALO_GLOBAL_MS: i32 = 10_000;
/// Milisegundos entre dos `/FMSG` del mismo jugador.
pub const INTERVALO_FMSG_MS: i32 = 3_000;
/// Un mensaje igual al anterior no se repite antes de esto.
pub const INTERVALO_REPETIDO_MS: i32 = 60_000;
/// Largo máximo de un mensaje de chat global o de facción.
pub const MAX_LARGO_CHAT: usize = 200;
/// Minutos de `/MUTEGLOBAL nick` sin duración.
pub const MUTE_MINUTOS_DEFECTO: i32 = 10;
/// Consola del cliente para la pestaña "Global" (`ConsoleMsg.console`).
pub const CONSOLA_GLOBAL: u8 = 3;
/// Archivo (en la carpeta de guardado) con los silenciados del chat global (D-233).
pub const ARCHIVO_MUTES: &str = "MutesGlobal.dat";

/// Segundos Unix de ahora (los mutes se miden con el reloj de pared para sobrevivir reinicios).
pub(crate) fn ahora_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Lee un archivo de silenciados (`NOMBRE=fin en segundos Unix`): sólo los que siguen vigentes.
pub(crate) fn leer_mutes(p: &std::path::Path) -> HashMap<String, i64> {
    let ahora = ahora_unix();
    let Ok(s) = std::fs::read_to_string(p) else { return HashMap::new() };
    s.lines()
        .filter_map(|l| l.split_once('='))
        .filter_map(|(n, h)| Some((n.trim().to_uppercase(), h.trim().parse::<i64>().ok()?)))
        .filter(|(n, h)| !n.is_empty() && *h > ahora)
        .collect()
}

/// Guarda los silenciados vigentes (borra el archivo si no queda ninguno).
pub(crate) fn escribir_mutes(p: &std::path::Path, mutes: &mut HashMap<String, i64>) {
    let ahora = ahora_unix();
    mutes.retain(|_, h| *h > ahora);
    let r = if mutes.is_empty() {
        if p.exists() { std::fs::remove_file(p) } else { Ok(()) }
    } else {
        let mut v: Vec<_> = mutes.iter().collect();
        v.sort();
        let mut s = String::from("[MUTES]\n");
        for (n, h) in v {
            s.push_str(&format!("{n}={h}\n"));
        }
        p.parent().map(std::fs::create_dir_all).transpose().and_then(|_| std::fs::write(p, s))
    };
    if let Err(e) = r {
        tracing::error!("No se pudieron guardar los silenciados {}: {e}", p.display());
    }
}

/// Estado global de estos sistemas.
#[derive(Debug, Default)]
pub struct EstadoMundo {
    /// `/ACTIVARGLOBAL` lo apagó.
    pub global_apagado: bool,
    /// Silenciados del chat global y de facción: nombre en mayúsculas → segundos Unix del fin.
    /// Se guardan en `MutesGlobal.dat` de la carpeta de guardado (D-233): siguen al reconectarse
    /// y al reiniciar el servidor.
    pub mutes: HashMap<String, i64>,
    /// `MutesGlobal.dat` ya se leyó del disco.
    pub mutes_cargados: bool,
    /// El reto en curso (hay una sola sala de duelos).
    pub reto: Option<crate::retos::RetoActivo>,
    /// La subasta en curso.
    pub subasta: Option<crate::subastas::Subasta>,
    /// La subasta guardada ya se leyó del disco.
    pub subasta_cargada: bool,
    /// Segundos desde el último guardado de la subasta.
    pub subasta_sin_guardar: i32,
    /// D-445: la casa de subastas (`[compat] casa_subastas`).
    pub casa: crate::casa_subastas::Casa,
    /// D-530: lo que los clanes tienen además de lo del VB6 (`[compat] clanes_con_roles`).
    pub clanes: crate::clanes_mundo::ClanesMundo,
    /// D-267: buscados del Cazarecompensas: nombre en mayúsculas → (nombre, oro).
    pub buscados: HashMap<String, (String, i32)>,
    /// `Buscados.dat` ya se leyó del disco.
    pub buscados_cargados: bool,
    /// D-540: segundos desde el último aviso de cargas grandes (`trabajo_continuo.rs`).
    pub trabajo_aviso: i32,
}

/// Estado de un usuario (se limpia al entrar).
#[derive(Debug, Clone, Default)]
pub struct EstadoSocial {
    pub ultimo_global: Option<i32>,
    pub ultimo_fmsg: Option<i32>,
    /// El último grito que salió por la consola de los que estaban lejos.
    pub ultimo_grito: Option<i32>,
    pub ultimo_texto: String,
    pub ultimo_texto_t: i32,
    /// Dónde abrió el buzón por última vez (el correo se usa al lado del buzón).
    pub correo_en: Option<WorldPos>,
    /// Reto pendiente: a quién retó (mayúsculas), por cuánto y cuándo.
    pub reto_a: String,
    pub reto_oro: i32,
    pub reto_t: i32,
}

/// Texto de un jugador para mandarlo a otros: sin los `~` de los colores del cliente, sin
/// caracteres de control y cortado a `max` caracteres.
pub fn limpiar_texto(t: &str, max: usize) -> String {
    t.chars().filter(|c| *c != '~' && !c.is_control()).take(max).collect::<String>().trim().to_string()
}

/// Nombre de personaje válido para buscar su charfile.
pub fn nombre_valido(n: &str) -> bool {
    !n.is_empty() && n.len() <= 30 && !n.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) && !n.contains("..")
}

/// ¿Unas facciones son de cierto ejército?
type EsDelEjercito = fn(&crate::user::Facciones) -> bool;

pub(crate) const NO_HABILITADO: &str = "Este comando no está habilitado en el servidor.";

impl World {
    /// Atiende un paquete extra del cliente nuevo.
    pub fn handle_extra_cliente(&mut self, ui: i16, p: PaqueteExtraCliente) -> VbResult<()> {
        if !self.battle_deja_pasar_extra(ui, &p)? {
            return Ok(());
        }
        match p {
            PaqueteExtraCliente::Comando { texto } => self.handle_comando_extra(ui, &texto),
            PaqueteExtraCliente::Sellado { .. } => Ok(()), // Se abre antes (D-549).
            PaqueteExtraCliente::CorreoEnviar { destino, mensaje, slot, cantidad, oro } => {
                self.correo_enviar(ui, &destino, &mensaje, slot, cantidad, oro)
            }
            PaqueteExtraCliente::CorreoAccion { accion, indice } => self.correo_accion(ui, accion, indice),
            // C-195: sólo vale antes de `LoginNewChar`; en juego se elige con `/FAMILIAR`.
            PaqueteExtraCliente::FamiliarInicial { .. } => Ok(()),
            // D-427: acomodar el inventario o la bóveda arrastrando.
            PaqueteExtraCliente::MoverObjeto { lugar, desde, hasta } => self.mover_objeto(ui, lugar, desde, hasta),
            // D-438: "Viajar ya" en la ventana del pirata del puerto.
            PaqueteExtraCliente::ViajarDirecto { slot } => self.viajar_directo(ui, slot),
        }
    }

    /// Un comando de chat del cliente nuevo (sin la barra).
    pub fn handle_comando_extra(&mut self, ui: i16, texto: &str) -> VbResult<()> {
        let texto = texto.trim();
        let (cmd, args) = match texto.split_once(' ') {
            Some((c, a)) => (c.to_uppercase(), a.trim()),
            None => (texto.to_uppercase(), ""),
        };
        match cmd.as_str() {
            "GLOBAL" => self.chat_global(ui, args),
            "AVISO" => self.aviso_del_staff(ui, args),
            "GRUPO" => self.comando_grupo(ui, args)?, // D-584
            "COMPRAS" => self.comando_compras(ui, args)?, // D-585
            "FMSG" => self.chat_faccion(ui, args),
            // D-465: canal y propuestas de los rangos 10 (`rangos_faccion.rs`).
            "CONSEJO" => self.chat_consejo(ui, args),
            "PROPONER" => self.proponer_evento(ui, args),
            "MUTEGLOBAL" => self.mute_global(ui, args),
            "ACTIVARGLOBAL" => self.activar_global(ui),
            // D-550 (`premium.rs`).
            "TIENDA" => self.comando_tienda(ui, args)?,
            "CREDITOS" => self.staff_creditos(ui, args),
            "DARCREDITOS" => self.staff_dar_creditos(ui, args),
            "DEVOLVER" => self.staff_devolver(ui, args),
            // D-553 (`caras.rs`).
            "CARA" => self.comando_cara(ui, args),
            "FOTO" => self.comando_foto(ui, args),
            "SACARCARA" => self.staff_sacar_cara(ui, args),
            // D-561 (`codigos.rs`).
            "SINCODIGO" => self.staff_sin_codigo(ui, args),
            c if crate::codigos::es_comando(c) => self.comando_codigo(ui, c, args)?,
            // D-531 (`voz.rs`).
            "MUTEVOZ" => self.mute_voz(ui, args),
            "VOZ" => self.comando_voz(ui, args),
            "TRANSFERIR" => self.transferir_oro(ui, args)?,
            "RETAR" => self.retar(ui, args)?,
            // D-445: con la casa de subastas, los comandos de D-179 van a la casa.
            "SUBASTAR" if self.opts.casa_subastas && self.opts.subastas && self.opts.correo => self.casa_subastar_chat(ui, args)?,
            "OFERTAR" if self.opts.casa_subastas && self.opts.subastas && self.opts.correo => self.casa_ofertar_chat(ui, args)?,
            "SUBASTA" if self.opts.casa_subastas && self.opts.subastas && self.opts.correo => self.casa_abrir(ui),
            "CASA" => self.comando_casa(ui, args)?,
            // D-530
            "CLAN" => self.comando_clan(ui, args)?,
            "SUBASTAR" => self.subastar(ui, args)?,
            "OFERTAR" => self.ofertar(ui, args)?,
            "SUBASTA" => self.info_subasta(ui),
            "CORREO" => self.correo_resumen(ui),
            // D-191 / D-195: misiones y torneos (`quests.rs`, `torneos.rs`).
            "QUEST" | "QUESTS" => self.comando_quest(ui, args)?,
            "TUTORIAL" => self.comando_tutorial(ui, args)?,
            "TORNEO" => self.comando_torneo(ui, args)?,
            "PARTICIPAR" => self.participar_torneo(ui)?,
            "SALIRTORNEO" => self.salir_torneo(ui)?,
            // D-205 / D-206: amigos y casamiento (`vinculos.rs`).
            "AMIGOS" => self.listar_amigos(ui),
            "ADDAMIGO" => self.agregar_amigo(ui, args),
            "DELAMIGO" => self.quitar_amigo(ui, args),
            "AMSG" => self.mensaje_amigos(ui, args),
            "CASAR" => self.casar(ui, args),
            "ACEPTO" => self.aceptar_casamiento(ui, args),
            "DIVORCIO" => self.divorciar(ui),
            // D-267: buscados del Cazarecompensas (`buscados.rs`).
            "BUSCADOS" => self.listar_buscados(ui),
            "OFRECER" => self.ofrecer_recompensa(ui, args)?,
            // D-540 (`trabajo_continuo.rs`).
            "TRABAJADORES" => self.listar_trabajadores(ui),
            // D-350: familiar (`familiares.rs`).
            "FAMILIAR" => self.familiar_comando(ui, args),
            // D-460: sacar un hechizo del libro (`inv.rs`).
            "OLVIDARHECHIZO" => self.olvidar_hechizo(ui, args)?,
            // D-417: velocidad de caminata del staff (`navegacion.rs`).
            "VELOCIDAD" => self.comando_velocidad(ui, args),
            _ => self.info(ui, "Comando desconocido."),
        }
        Ok(())
    }

    pub(crate) fn info(&mut self, ui: i16, m: &str) {
        self.write_console_msg(1, ui, m, font::INFO);
    }

    /// Usuario conectado con ese nombre (sin distinguir mayúsculas), o 0.
    pub fn usuario_conectado(&self, nombre: &str) -> i16 {
        let n = nombre.trim().to_uppercase();
        if n.is_empty() {
            return 0;
        }
        (1..=self.last_user)
            .find(|&i| {
                let u = &self.users[i as usize];
                u.flags.user_logged && u.name.to_uppercase() == n
            })
            .unwrap_or(0)
    }

    fn es_gm_mute(&self, ui: i16) -> bool {
        self.users[ui as usize].flags.privilegios
            & (player_type::ADMIN | player_type::DIOS | player_type::SEMI_DIOS | player_type::CONSEJERO)
            != 0
    }

    /// D-648: el grito les llega por la consola a los del mapa que están lejos, con el silencio de los GMs y una
    /// espera. A los que lo ven les sale siempre, como cuando se habla.
    pub(crate) fn puede_gritar_lejos(&mut self, ui: i16) -> bool {
        if self.es_gm_mute(ui) {
            return true;
        }
        let nombre = self.users[ui as usize].name.to_uppercase();
        self.cargar_mutes();
        if self.sociales.mutes.get(&nombre).is_some_and(|&hasta| hasta > ahora_unix()) {
            self.info(ui, "Los administradores te silenciaron: el grito sólo lo ven los que tenés cerca.");
            return false;
        }
        let ahora = self.tactual();
        let pasaron = self.users[ui as usize].social.ultimo_grito.map(|t| ahora.wrapping_sub(t));
        if pasaron.is_some_and(|p| (0..INTERVALO_FMSG_MS).contains(&p)) {
            self.info(ui, "Gritaste recién: esta vez sólo te leen los que tenés cerca.");
            return false;
        }
        self.users[ui as usize].social.ultimo_grito = Some(ahora);
        true
    }

    /// Chequeos comunes del chat global y de facción. Devuelve el texto limpio.
    pub(crate) fn puede_chatear(&mut self, ui: i16, texto: &str, intervalo: i32, global: bool) -> Option<String> {
        if !self.opts.chat_global {
            self.info(ui, NO_HABILITADO);
            return None;
        }
        let t = limpiar_texto(texto, MAX_LARGO_CHAT);
        if t.is_empty() {
            self.info(ui, "Escribí un mensaje.");
            return None;
        }
        let gm = self.es_gm_mute(ui);
        let ahora = self.tactual();
        let nombre = self.users[ui as usize].name.to_uppercase();
        self.cargar_mutes();
        if let Some(&hasta) = self.sociales.mutes.get(&nombre) {
            let falta = hasta - ahora_unix();
            if falta > 0 {
                let min = (falta + 59) / 60;
                self.info(ui, &format!("Los administradores te silenciaron del chat global por {min} minuto(s) más."));
                return None;
            }
            self.sociales.mutes.remove(&nombre);
            self.guardar_mutes();
        }
        if gm {
            return Some(t);
        }
        let u = &self.users[ui as usize];
        if global && self.sociales.global_apagado {
            self.info(ui, "El chat global está desactivado por los administradores.");
            return None;
        }
        if u.flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!! Los muertos no pueden hablar por este canal.");
            return None;
        }
        if global && u.stats.elv < NIVEL_MIN_GLOBAL {
            self.info(ui, &format!("Tenés que ser nivel {NIVEL_MIN_GLOBAL} para usar el chat global."));
            return None;
        }
        let ultimo = if global { u.social.ultimo_global } else { u.social.ultimo_fmsg };
        if let Some(antes) = ultimo {
            let pasaron = ahora.wrapping_sub(antes);
            if (0..intervalo).contains(&pasaron) {
                let s = (intervalo - pasaron + 999) / 1000;
                self.info(ui, &format!("Esperá {s} segundo(s) antes de volver a escribir por este canal."));
                return None;
            }
        }
        if u.social.ultimo_texto.eq_ignore_ascii_case(&t)
            && (0..INTERVALO_REPETIDO_MS).contains(&ahora.wrapping_sub(u.social.ultimo_texto_t))
        {
            self.info(ui, "No repitas el mismo mensaje.");
            return None;
        }
        let s = &mut self.users[ui as usize].social;
        if global {
            s.ultimo_global = Some(ahora);
        } else {
            s.ultimo_fmsg = Some(ahora);
        }
        s.ultimo_texto = t.clone();
        s.ultimo_texto_t = ahora;
        Some(t)
    }

    /// D-175: `/GLOBAL texto` (InmortalAO / IAO Clon `HandleGlobalMessage`): a todos los
    /// conectados, en la consola "Global".
    pub fn chat_global(&mut self, ui: i16, texto: &str) {
        let Some(t) = self.puede_chatear(ui, texto, INTERVALO_GLOBAL_MS, true) else { return };
        let nombre = self.users[ui as usize].name.clone();
        let fuente = if self.es_gm_mute(ui) { font::GM } else { font::GLOBAL };
        let linea = format!("[Global] {nombre}: {t}");
        self.send_data(SendTarget::ToAll, 0, &console_msg(CONSOLA_GLOBAL, &linea, fuente));
        self.append_log("Global.log", &[format!("{} {linea}", self.fecha_hora())]);
    }

    /// D-607 (P-279): `/AVISO texto`: un GM les habla a todos los conectados, con su nombre. `/RMSG` del VB6 sale sin decir de
    /// quién es. Los mismos rangos que `/RMSG`.
    pub fn aviso_del_staff(&mut self, ui: i16, texto: &str) {
        use ao_data::consts::player_type as pt;
        let (t, u) = (texto.trim(), &self.users[ui as usize]);
        if u.flags.privilegios & (pt::ADMIN | pt::DIOS | pt::SEMI_DIOS) == 0 {
            self.info(ui, "Sólo un GM puede mandar avisos.");
            return;
        }
        if t.is_empty() {
            self.info(ui, "Va así: /AVISO texto. Lo leen todos los conectados.");
            return;
        }
        let linea = format!("[GM] {}: {t}", u.name);
        self.send_data(SendTarget::ToAll, 0, &console_msg(1, &linea, font::GMMSG));
        self.append_log("Global.log", &[format!("{} {linea}", self.fecha_hora())]);
    }

    /// Ejército del usuario: nombre para mostrar, fuente y a quién le llega.
    fn ejercito(&self, ui: i16) -> Option<(&'static str, u8, EsDelEjercito)> {
        let f = &self.users[ui as usize].faccion;
        if f.armada_real == 1 {
            Some(("Armada Real", font::CONSEJO, |f| f.armada_real == 1))
        } else if f.fuerzas_caos == 1 {
            Some(("Legión Oscura", font::CAOS, |f| f.fuerzas_caos == 1))
        } else if f.milicia == 1 {
            Some(("Milicia", font::CITIZEN, |f| f.milicia == 1))
        } else {
            None
        }
    }

    /// D-175: `/FMSG texto` (InmortalAO `HandleChatFaccion`): a los de tu mismo ejército.
    pub fn chat_faccion(&mut self, ui: i16, texto: &str) {
        if !self.opts.chat_global {
            self.info(ui, NO_HABILITADO);
            return;
        }
        let Some((nombre_ej, fuente, es_del)) = self.ejercito(ui) else {
            self.info(ui, "El chat de facción es para los alistados en la Armada Real, la Legión Oscura o la Milicia, y vos no estás en ninguna.");
            return;
        };
        let Some(t) = self.puede_chatear(ui, texto, INTERVALO_FMSG_MS, false) else { return };
        let nombre = self.users[ui as usize].name.clone();
        let p = console_msg(CONSOLA_GLOBAL, &format!("[{nombre_ej}] {nombre}: {t}"), fuente);
        let bytes = crate::send::encode(&p);
        for i in 1..=self.last_user {
            let u = &self.users[i as usize];
            if u.flags.user_logged && es_del(&u.faccion) {
                self.write_raw(i, &bytes);
            }
        }
    }

    /// `nick [minutos]` de un comando que silencia: el nick y los minutos (hasta un día; 0 es
    /// devolverle el chat). `None`: ya se le contestó por qué no.
    pub(crate) fn pedido_de_mute(&mut self, ui: i16, args: &str, comando: &str) -> Option<(String, i32)> {
        if !self.es_gm_mute(ui) {
            self.info(ui, "Comando desconocido.");
            return None;
        }
        let (nick, min) = match args.rsplit_once(' ') {
            Some((n, m)) if m.trim().parse::<i32>().is_ok() => (n.trim(), m.trim().parse::<i32>().unwrap_or(0)),
            _ => (args.trim(), MUTE_MINUTOS_DEFECTO),
        };
        if nick.is_empty() {
            self.info(ui, &format!("Utilizá /{comando} NICK MINUTOS (0 minutos lo desilencia)."));
            return None;
        }
        Some((nick.to_string(), min.min(24 * 60)))
    }

    /// D-175: `/MUTEGLOBAL nick [minutos]` (GMs): silencia a alguien del chat global y de
    /// facción; con 0 minutos lo vuelve a habilitar.
    pub fn mute_global(&mut self, ui: i16, args: &str) {
        let Some((nick, min)) = self.pedido_de_mute(ui, args, "MUTEGLOBAL") else { return };
        let nick = nick.as_str();
        let clave = nick.to_uppercase();
        let gm = self.users[ui as usize].name.clone();
        let t = self.usuario_conectado(nick);
        self.cargar_mutes();
        if min <= 0 {
            self.sociales.mutes.remove(&clave);
            self.info(ui, &format!("{nick} puede volver a usar el chat global."));
            if t > 0 {
                self.info(t, "Los administradores te devolvieron el chat global.");
            }
        } else {
            let hasta = ahora_unix() + min as i64 * 60;
            self.sociales.mutes.insert(clave, hasta);
            self.info(ui, &format!("{nick} quedó silenciado del chat global por {min} minuto(s)."));
            if t > 0 {
                self.info(t, &format!("Los administradores te silenciaron del chat global por {min} minuto(s)."));
            }
        }
        self.guardar_mutes();
        self.log_gm(&gm, &format!("/MUTEGLOBAL {nick} {min}"));
    }

    /// D-233: lee `MutesGlobal.dat` (`NOMBRE=fin en segundos Unix`) la primera vez.
    fn cargar_mutes(&mut self) {
        if self.sociales.mutes_cargados {
            return;
        }
        self.sociales.mutes_cargados = true;
        self.sociales.mutes.extend(leer_mutes(&self.paths.save(ARCHIVO_MUTES)));
    }

    /// D-550: cambiar de nombre no saca el silencio, ni el del chat ni el de la voz.
    pub(crate) fn mutes_renombrar(&mut self, viejo: &str, nuevo: &str) {
        let (v, n) = (viejo.to_uppercase(), nuevo.to_uppercase());
        self.cargar_mutes();
        if let Some(h) = self.sociales.mutes.remove(&v) {
            self.sociales.mutes.insert(n.clone(), h);
            self.guardar_mutes();
        }
        let p = self.paths.save(crate::voz::ARCHIVO_MUTES_VOZ);
        if let Some(e) = &mut self.voz {
            if let Some(h) = e.mutes.remove(&v) {
                e.mutes.insert(n, h);
                escribir_mutes(&p, &mut e.mutes);
            }
        }
    }

    /// D-233: guarda los mutes vigentes (borra el archivo si no queda ninguno).
    fn guardar_mutes(&mut self) {
        escribir_mutes(&self.paths.save(ARCHIVO_MUTES), &mut self.sociales.mutes);
    }

    /// D-175: `/ACTIVARGLOBAL` (GMs, IAO Clon `HandleGlobalStatus`): prende o apaga el chat
    /// global para los jugadores.
    pub fn activar_global(&mut self, ui: i16) {
        if !self.es_gm_mute(ui) {
            self.info(ui, "Comando desconocido.");
            return;
        }
        if !self.opts.chat_global {
            self.info(ui, NO_HABILITADO);
            return;
        }
        self.sociales.global_apagado = !self.sociales.global_apagado;
        let m = if self.sociales.global_apagado {
            "Global> El chat global fue desactivado."
        } else {
            "Global> El chat global fue activado."
        };
        self.send_data(SendTarget::ToAll, 0, &console_msg(CONSOLA_GLOBAL, m, font::SERVER));
        let gm = self.users[ui as usize].name.clone();
        self.log_gm(&gm, m);
    }

    /// ¿Tiene seleccionado un banquero a menos de 10 baldosas?
    pub(crate) fn frente_al_banquero(&self, ui: i16) -> bool {
        let tn = self.users[ui as usize].flags.target_npc;
        if tn <= 0 {
            return false;
        }
        match self.npc(tn as i32) {
            Ok(n) => n.npc_type == npc_type::BANQUERO as i32 && distancia(n.pos, self.users[ui as usize].pos) <= 10,
            Err(_) => false,
        }
    }

    /// D-176: `/TRANSFERIR nick cantidad` (V0.9 `HandleTransferGOLD`, Protocol.bas:15799): del
    /// banco propio al banco del otro, esté conectado o no, frente a un banquero. Queda en
    /// `logs/Transferencias.log` y, con el correo, el otro recibe una carta del banco.
    pub fn transferir_oro(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.opts.transferir_oro {
            self.info(ui, NO_HABILITADO);
            return Ok(());
        }
        let uso = "Utilizá /TRANSFERIR NICK CANTIDAD frente a un banquero.";
        let Some((nick, cant)) = args.trim().rsplit_once(' ') else {
            self.info(ui, uso);
            return Ok(());
        };
        let nick = nick.trim();
        let Ok(cant) = cant.trim().parse::<i64>() else {
            self.info(ui, uso);
            return Ok(());
        };
        // D-233: como en V0.9, los GMs no transfieren oro.
        if self.es_gm_mute(ui) {
            self.info(ui, "Los administradores no pueden transferir oro.");
            return Ok(());
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return Ok(());
        }
        if !self.frente_al_banquero(ui) {
            self.info(ui, "Tenés que hacer clic en un banquero y estar cerca para transferir oro.");
            return Ok(());
        }
        if !nombre_valido(nick) || !self.paths.charfile(nick).is_file() {
            self.info(ui, "El personaje no existe.");
            return Ok(());
        }
        if self.mercado_congelado(nick).is_some() {
            self.info(ui, &format!("{nick} está en venta: el oro le llegaría a otra persona."));
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        if nick.eq_ignore_ascii_case(&yo) {
            self.info(ui, "No podés transferirte oro a vos mismo.");
            return Ok(());
        }
        if cant < 1 || cant > MAXORO as i64 {
            self.info(ui, "Cantidad inválida.");
            return Ok(());
        }
        let cant = cant as i32;
        if self.users[ui as usize].stats.banco < cant {
            self.info(ui, "No tenés suficientes monedas de oro depositadas en tu cuenta.");
            return Ok(());
        }
        let t = self.usuario_conectado(nick);
        let destino;
        if t > 0 {
            destino = self.users[t as usize].name.clone();
            let b = self.users[t as usize].stats.banco as i64;
            if b + cant as i64 > MAXORO as i64 {
                self.info(ui, &format!("La cuenta de {destino} no puede recibir tanto oro."));
                return Ok(());
            }
            self.users[t as usize].stats.banco += cant;
            self.info(t, &format!("¡{yo} transfirió {cant} monedas de oro a tu cuenta del banco!"));
        } else {
            destino = nick.to_string();
            let path = self.paths.charfile(nick);
            let b: i64 = get_var(&path, "STATS", "BANCO").trim().parse().unwrap_or(0);
            if b + cant as i64 > MAXORO as i64 {
                self.info(ui, &format!("La cuenta de {destino} no puede recibir tanto oro."));
                return Ok(());
            }
            // D-645: primero se guarda al que da; el otro se escribe en el momento.
            self.users[ui as usize].stats.banco -= cant;
            self.guardar_ahora(ui);
            if let Err(e) = write_var(&path, "STATS", "BANCO", Some(&(b + cant as i64).to_string())) {
                tracing::error!("transferir oro a {}: {e}", path.display());
                self.users[ui as usize].stats.banco += cant;
                self.guardar_ahora(ui);
                self.info(ui, "No se pudo hacer la transferencia. Probá más tarde.");
                return Ok(());
            }
        }
        if t > 0 {
            self.users[ui as usize].stats.banco -= cant;
            self.guardar_ahora(ui);
            self.guardar_ahora(t);
        }
        // D-210: la bóveda del cliente nuevo muestra el oro depositado.
        self.enviar_oro_banco(ui);
        if t > 0 {
            self.enviar_oro_banco(t);
        }
        let queda = self.users[ui as usize].stats.banco;
        self.info(
            ui,
            &format!("¡Transferiste {cant} monedas de oro a {destino}! Te quedan {queda} monedas en tu cuenta."),
        );
        let estado = if t > 0 { "conectado" } else { "desconectado" };
        self.append_log(
            "Transferencias.log",
            &[format!("{} {yo} -> {destino} ({estado}): {cant} monedas de oro", self.fecha_hora())],
        );
        if self.opts.correo {
            let texto = format!("{yo} te transfirió {cant} monedas de oro a tu cuenta del banco.");
            self.correo_sistema(&destino, "Banco", &texto, None, 0);
        }
        Ok(())
    }

    /// Al entrar al juego: limpia el estado del slot y avisa del correo sin leer.
    pub fn sociales_al_entrar(&mut self, ui: i16) {
        self.users[ui as usize].social = EstadoSocial::default();
        if self.opts.correo {
            self.correo_al_entrar(ui);
        }
        // D-205 / D-206: lista de amigos, aviso a los amigos y panel del cliente nuevo.
        self.vinculos_al_entrar(ui);
    }

    /// Al salir del juego (antes de guardar): el que abandona un reto lo pierde.
    pub fn sociales_al_salir(&mut self, ui: i16) {
        if self.opts.retos {
            self.reto_abandono(ui);
        }
        // D-205: los amigos se enteran de que salió.
        self.vinculos_al_salir(ui);
        // D-530
        if let Err(e) = self.clan_visto(ui) {
            tracing::error!("clan_visto: {e}");
        }
        self.sociales.clanes.dejar_de_mirar(ui);
    }

    /// Cada segundo (`PasarSegundo`): retos y subasta.
    pub fn sociales_segundo(&mut self) {
        if self.opts.retos {
            self.retos_segundo();
        }
        if self.opts.subastas {
            self.subastas_segundo();
        }
        if self.opts.casa_subastas && self.opts.subastas {
            self.casa_segundo();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texto_limpio() {
        assert_eq!(limpiar_texto("  hola~255~0~0~1~0 ", 200), "hola2550010");
        assert_eq!(limpiar_texto("abc\r\ndef", 4), "abcd");
        assert!(nombre_valido("Pepe Grillo"));
        assert!(!nombre_valido("..\\x"));
        assert!(!nombre_valido(""));
    }
}
