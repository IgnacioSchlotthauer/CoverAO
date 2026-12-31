//! Buscados del Cazarecompensas (REFERENCIA-IMPERIUM #40, D-267).
//!
//! El NPC "Cazarecompensas" (117, `NpcType = 10`, en los mapas 185, 194, 806, 814, 815 y 823)
//! en el VB6 de este repo no hace nada. En ImperiumAO oficial había una lista de buscados con
//! recompensas (`frmHunter`, `frmBuscadoInfo`, `frmagregarusuariobuscado`: paquetes
//! `Bounty_List`, `Bounty_Add`, `Bounty_Offer`, `Bounty_Info`); el servidor nunca se liberó, así
//! que las reglas son propias y simples:
//!
//! - `/BUSCADOS` frente al Cazarecompensas: los buscados con la recompensa acumulada.
//! - `/OFRECER nick cantidad` frente al Cazarecompensas: pone (o suma) oro de encima a la cabeza
//!   de otro personaje que exista. Mínimo [`RECOMPENSA_MINIMA`], nivel [`NIVEL_MIN_OFRECER`].
//! - Quien mata al buscado fuera de una zona de pelea (arena, duelo, reto o torneo) cobra todo
//!   en su bóveda y la recompensa se borra. No se cobra entre personajes de la misma IP.
//!
//! La lista se guarda en `Buscados.dat` de la carpeta de guardado y sobrevive a un reinicio.

use crate::consts::{trigger6, MAXORO};
use crate::inv::distancia;
use crate::send::{console_msg, font, SendTarget};
use crate::sociales::{nombre_valido, NO_HABILITADO};
use crate::world::World;
use vb6compat::VbResult;

/// `NpcType` del Cazarecompensas en los datos de CoverAO.
pub const NPC_CAZARECOMPENSAS: i32 = 10;
/// Recompensa mínima por oferta.
pub const RECOMPENSA_MINIMA: i32 = 1000;
/// Nivel mínimo para ofrecer una recompensa.
pub const NIVEL_MIN_OFRECER: u8 = 15;
/// Cuántos buscados muestra `/BUSCADOS`.
pub const MAX_LISTA: usize = 10;
const ARCHIVO: &str = "Buscados.dat";

impl World {
    fn cargar_buscados(&mut self) {
        if self.sociales.buscados_cargados {
            return;
        }
        self.sociales.buscados_cargados = true;
        if let Ok(t) = std::fs::read_to_string(self.paths.save(ARCHIVO)) {
            for l in t.lines() {
                let Some((n, v)) = l.split_once('=') else { continue };
                let (n, Ok(v)) = (n.trim(), v.trim().parse::<i32>()) else { continue };
                if nombre_valido(n) && v > 0 {
                    self.sociales.buscados.insert(n.to_uppercase(), (n.to_string(), v.min(MAXORO)));
                }
            }
        }
    }

    /// D-550: cambiar de nombre no borra la recompensa.
    pub(crate) fn buscados_renombrar(&mut self, viejo: &str, nuevo: &str) {
        self.cargar_buscados();
        if let Some((_, oro)) = self.sociales.buscados.remove(&viejo.to_uppercase()) {
            self.sociales.buscados.insert(nuevo.to_uppercase(), (nuevo.to_string(), oro));
            self.guardar_buscados();
        }
    }

    fn guardar_buscados(&mut self) {
        let p = self.paths.save(ARCHIVO);
        let mut v: Vec<_> = self.sociales.buscados.values().cloned().collect();
        v.sort();
        let r = (|| -> std::io::Result<()> {
            if v.is_empty() {
                if p.exists() {
                    std::fs::remove_file(&p)?;
                }
                return Ok(());
            }
            if let Some(d) = p.parent() {
                std::fs::create_dir_all(d)?;
            }
            let texto: String = v.iter().map(|(n, o)| format!("{n}={o}\n")).collect();
            let tmp = p.with_extension("tmp");
            std::fs::write(&tmp, texto)?;
            std::fs::rename(&tmp, &p)
        })();
        if let Err(e) = r {
            tracing::error!("No se pudo guardar {}: {e}", p.display());
        }
    }

    /// Recompensa por la cabeza de `nombre` (0 si no está buscado).
    pub fn recompensa_por(&mut self, nombre: &str) -> i32 {
        self.cargar_buscados();
        self.sociales.buscados.get(&nombre.trim().to_uppercase()).map(|x| x.1).unwrap_or(0)
    }

    /// Chequeos comunes: opción prendida, vivo y frente al Cazarecompensas.
    fn frente_al_cazarecompensas(&mut self, ui: i16) -> bool {
        if !self.opts.buscados {
            self.info(ui, NO_HABILITADO);
            return false;
        }
        if self.users[ui as usize].flags.muerto == 1 {
            self.info(ui, "¡¡Estás muerto!!");
            return false;
        }
        let tn = self.users[ui as usize].flags.target_npc;
        let es = tn > 0
            && self.npc(tn as i32).map(|n| n.npc_type == NPC_CAZARECOMPENSAS).unwrap_or(false);
        if !es {
            self.info(ui, "Tenés que hacer clic en el Cazarecompensas.");
            return false;
        }
        if distancia(self.npcs[tn as usize].pos, self.users[ui as usize].pos) > 3 {
            self.info(ui, "Estás demasiado lejos del Cazarecompensas.");
            return false;
        }
        true
    }

    /// `/BUSCADOS`.
    pub fn listar_buscados(&mut self, ui: i16) {
        if !self.frente_al_cazarecompensas(ui) {
            return;
        }
        self.cargar_buscados();
        let mut v: Vec<_> = self.sociales.buscados.values().cloned().collect();
        if v.is_empty() {
            self.info(ui, "No hay nadie buscado. Para poner precio a una cabeza escribí /OFRECER NICK CANTIDAD.");
            return;
        }
        v.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let total = v.len();
        let lista: Vec<String> = v.iter().take(MAX_LISTA).map(|(n, o)| format!("{n} ({o})")).collect();
        let mas = if total > MAX_LISTA { format!(" y {} más", total - MAX_LISTA) } else { String::new() };
        self.info(ui, &format!("Buscados: {}{mas}.", lista.join(", ")));
    }

    /// `/OFRECER nick cantidad`.
    pub fn ofrecer_recompensa(&mut self, ui: i16, args: &str) -> VbResult<()> {
        if !self.frente_al_cazarecompensas(ui) {
            return Ok(());
        }
        let (nick, cant) = match args.rsplit_once(' ') {
            Some((n, c)) => (n.trim(), c.trim().parse::<i64>().ok()),
            None => ("", None),
        };
        let Some(cant) = cant.filter(|_| !nick.is_empty()) else {
            self.info(ui, &format!("Utilizá /OFRECER NICK CANTIDAD (como mínimo {RECOMPENSA_MINIMA} monedas de oro)."));
            return Ok(());
        };
        if self.users[ui as usize].stats.elv < NIVEL_MIN_OFRECER {
            self.info(ui, &format!("Tenés que ser nivel {NIVEL_MIN_OFRECER} para ofrecer una recompensa."));
            return Ok(());
        }
        let yo = self.users[ui as usize].name.clone();
        if nick.eq_ignore_ascii_case(&yo) {
            self.info(ui, "No podés poner precio a tu propia cabeza.");
            return Ok(());
        }
        let conectado = self.usuario_conectado(nick);
        if conectado == 0 && (!nombre_valido(nick) || !self.paths.charfile(nick).is_file()) {
            self.info(ui, "El personaje no existe.");
            return Ok(());
        }
        let nombre = if conectado > 0 { self.users[conectado as usize].name.clone() } else { nick.to_string() };
        if !(RECOMPENSA_MINIMA as i64..=MAXORO as i64).contains(&cant) {
            self.info(ui, &format!("La recompensa tiene que ser de al menos {RECOMPENSA_MINIMA} monedas de oro."));
            return Ok(());
        }
        let cant = cant as i32;
        if self.users[ui as usize].stats.gld < cant {
            self.info(ui, "No tenés esa cantidad de oro encima.");
            return Ok(());
        }
        self.cargar_buscados();
        let clave = nombre.to_uppercase();
        let antes = self.sociales.buscados.get(&clave).map(|x| x.1).unwrap_or(0);
        if antes >= MAXORO {
            self.info(ui, "Por esa cabeza ya se ofrece todo lo que se puede.");
            return Ok(());
        }
        // Lo que pasa del tope no se cobra.
        let cant = cant.min(MAXORO - antes);
        self.users[ui as usize].stats.gld -= cant;
        let gld = self.users[ui as usize].stats.gld;
        self.write(ui, &ao_protocol::ServerPacket::UpdateGold { gld });
        let total = antes + cant;
        self.sociales.buscados.insert(clave, (nombre.clone(), total));
        self.guardar_buscados();
        self.send_data(
            SendTarget::ToAll,
            0,
            &console_msg(
                1,
                &format!("Cazarecompensas> Se ofrecen {total} monedas de oro por la cabeza de {nombre}."),
                font::GUILD,
            ),
        );
        if conectado > 0 {
            self.info(conectado, &format!("¡Alguien puso precio a tu cabeza! Ya se ofrecen {total} monedas de oro."));
        }
        self.append_log("Buscados.log", &[format!("{} {yo} ofrece {cant} por {nombre} (total {total})", self.fecha_hora())]);
        Ok(())
    }

    /// Después de que `atacante` mató a `muerto` (`ActStats`): cobra la recompensa si había.
    pub fn cobrar_recompensa(&mut self, muerto: i16, atacante: i16) {
        if !self.opts.buscados || muerto == atacante {
            return;
        }
        let nombre = self.users[muerto as usize].name.clone();
        let oro = self.recompensa_por(&nombre);
        if oro <= 0 {
            return;
        }
        let en_arena = {
            let (fm, fa) = (&self.users[muerto as usize].flags, &self.users[atacante as usize].flags);
            fm.en_duelo == 1 || fm.en_death == 1 || fa.en_duelo == 1 || fa.en_death == 1
        };
        if en_arena || self.trigger_zona_pelea(muerto, atacante) == trigger6::PERMITE {
            return;
        }
        if self.users[muerto as usize].ip == self.users[atacante as usize].ip {
            self.info(atacante, "No cobrás recompensas por personajes de tu misma conexión.");
            return;
        }
        let cazador = self.users[atacante as usize].name.clone();
        {
            let st = &mut self.users[atacante as usize].stats;
            st.banco = (st.banco as i64 + oro as i64).min(i32::MAX as i64) as i32;
        }
        self.sociales.buscados.remove(&nombre.to_uppercase());
        self.guardar_buscados();
        self.info(atacante, &format!("Cobraste la recompensa de {oro} monedas de oro por {nombre}: está en tu bóveda."));
        self.send_data(
            SendTarget::ToAll,
            0,
            &console_msg(
                1,
                &format!("Cazarecompensas> {cazador} cobró la recompensa de {oro} monedas de oro por {nombre}."),
                font::GUILD,
            ),
        );
        self.append_log("Buscados.log", &[format!("{} {cazador} cobra {oro} por {nombre}", self.fecha_hora())]);
    }
}
