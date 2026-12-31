//! D-531 (P-144): chat de voz por cercanía. Acá está lo que decide el juego: la clave de cada
//! sesión, a quién no quiere oír cada uno, las sanciones y la foto de dónde está cada uno. El
//! reparto del audio lo hace `ao-server/src/voz.rs`, que nunca toca el mundo.
//!
//! No es nada del VB6. Sin [`World::encender_voz`] no pasa nada.

use crate::sociales::{ahora_unix, escribir_mutes, leer_mutes};
use crate::world::World;
use ao_protocol::voz::{modo, Alcances};
use ao_protocol::PaqueteExtra;
use std::collections::HashMap;

/// Archivo (en la carpeta de guardado) con los que un GM dejó sin voz.
pub const ARCHIVO_MUTES_VOZ: &str = "MutesVoz.dat";
/// Personas que uno puede callar para sí.
pub const MAX_CALLADOS: usize = 50;

#[derive(Debug, Default)]
pub struct EstadoVoz {
    pub puerto: u16,
    pub alcances: Alcances,
    /// Sin voz por un GM: nombre en mayúsculas → segundos Unix del fin.
    pub mutes: HashMap<String, i64>,
}

/// Lo que el reparto necesita saber de cada uno.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Persona {
    pub token: u64,
    pub char_index: i16,
    pub mapa: i16,
    pub x: i16,
    pub y: i16,
    pub muerto: bool,
    /// No se lo oye: sancionado, o un GM invisible (la voz lo delataría).
    pub mudo: bool,
    /// Partida y lado, en los modos por equipos del battle.
    pub equipo: Option<(u32, usize)>,
    /// Claves de los que no quiere oír.
    pub callados: Vec<u64>,
    /// D-534: para los canales. 0 = no tiene.
    pub clan: u32,
    pub grupo: i16,
    pub nombre: String,
}

impl Persona {
    /// ¿`self` puede oír a `quien`, si está al alcance?
    pub fn puede_oir(&self, quien: &Persona) -> bool {
        self.token != quien.token
            && self.mapa == quien.mapa
            // Los muertos sólo se oyen entre ellos.
            && (!quien.muerto || self.muerto)
            && (self.equipo == quien.equipo || self.equipo.is_none() || quien.equipo.is_none())
            && !self.callados.contains(&quien.token)
    }

    /// D-534: ¿le llega lo que `quien` dice por el canal `modo` (su clan o su grupo)? Como con el
    /// chat escrito de esos canales, no importan la distancia ni si alguno está muerto.
    pub fn comparte_canal(&self, quien: &Persona, modo: u8) -> bool {
        let igual = match modo {
            modo::CLAN => self.clan > 0 && self.clan == quien.clan,
            modo::GRUPO => self.grupo > 0 && self.grupo == quien.grupo,
            _ => false,
        };
        igual
            && self.token != quien.token
            && (self.equipo == quien.equipo || self.equipo.is_none() || quien.equipo.is_none())
            && !self.callados.contains(&quien.token)
    }
}

impl World {
    /// Prende la voz: `puerto` es el UDP en el que atiende el reparto.
    pub fn encender_voz(&mut self, puerto: u16, alcances: Alcances) {
        let mutes = leer_mutes(&self.paths.save(ARCHIVO_MUTES_VOZ));
        self.voz = Some(EstadoVoz { puerto, alcances, mutes });
    }

    /// Al entrar un personaje: le da su clave de voz al cliente nuevo.
    pub(crate) fn voz_al_entrar(&mut self, ui: i16) {
        let Some(v) = &self.voz else { return };
        let (puerto, alcances) = (v.puerto, v.alcances);
        let u = &mut self.users[ui as usize];
        u.voz_token = 0;
        u.voz_callados.clear();
        if !u.cliente_nuevo || u.cliente_nuevo_version < ao_protocol::extra::VERSION_VOZ {
            return;
        }
        // Del sistema, no del `Rnd` del juego: la clave no se tiene que poder adivinar.
        let mut b = [0u8; 8];
        if let Err(e) = getrandom::getrandom(&mut b) {
            tracing::error!("Sin clave de voz: {e}");
            return;
        }
        let token = u64::from_le_bytes(b).max(1);
        u.voz_token = token;
        self.write_raw(ui, &PaqueteExtra::Voz { puerto, token, alcances }.bytes());
    }

    /// Dónde está cada uno de los que tienen voz.
    pub fn voz_foto(&self) -> Vec<Persona> {
        let Some(v) = &self.voz else { return Vec::new() };
        let ahora = ahora_unix();
        let con_voz = || {
            (1..=self.last_user).map(|i| &self.users[i as usize]).filter(|u| {
                u.voz_token != 0 && u.conn_id_valida && u.flags.user_logged && u.ch.char_index > 0
            })
        };
        con_voz()
            .map(|u| {
                let clave = u.name.to_uppercase();
                Persona {
                    token: u.voz_token,
                    char_index: u.ch.char_index,
                    mapa: u.pos.map,
                    x: u.pos.x,
                    y: u.pos.y,
                    muerto: u.flags.muerto == 1,
                    mudo: u.flags.admin_invisible == 1 || v.mutes.get(&clave).is_some_and(|h| *h > ahora),
                    equipo: self.battle.as_ref().and_then(|b| b.equipo_de(&clave)),
                    callados: if u.voz_callados.is_empty() {
                        Vec::new()
                    } else {
                        con_voz()
                            .filter(|o| u.voz_callados.contains(&o.name.to_uppercase()))
                            .map(|o| o.voz_token)
                            .collect()
                    },
                    clan: match &self.battle {
                        Some(b) => b.id_de_clan(&clave),
                        None => u.guild_index.max(0) as u32,
                    },
                    grupo: u.party_index,
                    nombre: u.name.clone(),
                }
            })
            .collect()
    }

    /// Alguien empezó a hablar: igual que al escribir, deja de estar oculto.
    pub fn voz_hablo(&mut self, token: u64) {
        let ui = (1..=self.last_user).find(|i| {
            let u = &self.users[*i as usize];
            u.voz_token == token && u.conn_id_valida && u.flags.user_logged
        });
        if let Some(ui) = ui.filter(|_| token != 0) {
            self.talk_unhide(ui);
        }
    }

    /// `VOZ CALLAR nombre` y `VOZ ESCUCHAR nombre` (los manda la ventana de voz del cliente).
    pub fn comando_voz(&mut self, ui: i16, args: &str) {
        if self.voz.is_none() {
            self.info(ui, "Este servidor no tiene chat de voz.");
            return;
        }
        let (que, nombre) = args.split_once(' ').unwrap_or((args, ""));
        let nombre = nombre.trim().to_uppercase();
        if nombre.is_empty() || nombre.len() > 30 {
            return;
        }
        let c = &mut self.users[ui as usize].voz_callados;
        match que.to_uppercase().as_str() {
            "CALLAR" if c.len() < MAX_CALLADOS && !c.contains(&nombre) => c.push(nombre),
            "ESCUCHAR" => c.retain(|n| *n != nombre),
            _ => {}
        }
    }

    /// `/MUTEVOZ nick [minutos]` (GMs): deja a alguien sin voz; con 0 minutos se la devuelve.
    pub fn mute_voz(&mut self, ui: i16, args: &str) {
        let Some((nick, min)) = self.pedido_de_mute(ui, args, "MUTEVOZ") else { return };
        let gm = self.users[ui as usize].name.clone();
        let Some(v) = self.voz.as_mut() else {
            self.info(ui, "Este servidor no tiene chat de voz.");
            return;
        };
        let clave = nick.to_uppercase();
        let (al_gm, al_otro) = if min <= 0 {
            v.mutes.remove(&clave);
            (format!("{nick} puede volver a hablar por voz."), "Los administradores te devolvieron el chat de voz.".into())
        } else {
            v.mutes.insert(clave, ahora_unix() + i64::from(min) * 60);
            (
                format!("{nick} quedó sin chat de voz por {min} minuto(s)."),
                format!("Los administradores te dejaron sin chat de voz por {min} minuto(s)."),
            )
        };
        let archivo = self.paths.save(ARCHIVO_MUTES_VOZ);
        escribir_mutes(&archivo, &mut v.mutes);
        self.info(ui, &al_gm);
        let t = self.usuario_conectado(&nick);
        if t > 0 {
            self.info(t, &al_otro);
        }
        self.log_gm(&gm, &format!("/MUTEVOZ {nick} {min}"));
    }
}
