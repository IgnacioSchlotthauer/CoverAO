//! Qué se puede hacer en el battle (PLAN-BATTLEMAP 3.5): lo que no está en las listas de acá se
//! contesta con un aviso. Es una lista de lo permitido y no de lo prohibido para que una función
//! nueva del mundo no aparezca sola en el battle.

use super::partidas::Salida;
use crate::send::font;
use crate::world::World;
use ao_data::consts::skill;
use ao_protocol::battle::articulo;
use ao_protocol::{ClientPacket, PaqueteExtraCliente};
use vb6compat::VbResult;

/// Aviso para todo lo que no va.
pub const MSG_NO_DISPONIBLE: &str = "Eso no está disponible en el Battle.";

/// Primer `ClientPacketID` de los comandos de GM (`GMMessage`): los atiende cada `Handle*`, que
/// mira los privilegios.
const PRIMER_ID_GM: u8 = 114;

/// Skills que se usan con un clic: hechizos y armas a distancia. Robar, domar y los oficios no.
fn skill_de_combate(s: u8) -> bool {
    [skill::MAGIA, skill::PROYECTILES, skill::ARROJADIZAS].contains(&s)
}

/// ¿El battle atiende este paquete del juego?
pub fn paquete_permitido(p: &ClientPacket) -> bool {
    use ClientPacket as P;
    match p {
        P::Work { skill: s } => skill_de_combate(*s) || *s == skill::OCULTARSE,
        P::WorkLeftClick { skill: s, .. } => skill_de_combate(*s),
        // Duelos y deathmatch del mundo (los usa cualquiera, no son de GM) y el nivel 50 instantáneo.
        P::SinDuelo | P::SinDeath | P::Duelo | P::Death | P::Beta { .. } => false,
        P::Talk { .. }
        | P::Whisper { .. }
        | P::Walk { .. }
        | P::RequestPositionUpdate
        | P::Attack
        | P::CombatModeToggle
        | P::SafeToggle
        | P::ResuscitationSafeToggle
        | P::RequestEstadisticas
        | P::CommerceEnd
        | P::UserCommerceEnd
        | P::BankEnd
        | P::UserCommerceReject
        | P::CastSpell { .. }
        | P::LeftClick { .. }
        | P::DoubleClick { .. }
        | P::UseSpellMacro
        | P::UseItem { .. }
        | P::SpellInfo { .. }
        | P::EquipItem { .. }
        | P::ChangeHeading { .. }
        | P::ModifySkills { .. }
        | P::CommerceBuy { .. }
        | P::BankExtractItem { .. }
        | P::CommerceSell { .. }
        | P::BankDeposit { .. }
        | P::MoveSpell { .. }
        | P::Online
        | P::Quit
        | P::RequestAccountState
        | P::Rest
        | P::Meditate
        | P::Hogar
        | P::Resucitate
        | P::Heal
        | P::RequestStats
        | P::CommerceStart
        | P::BankStart
        | P::RequestMOTD
        | P::UpTime
        | P::PartyLeave
        | P::PartyCreate
        | P::PartyJoin
        | P::Inquiry
        | P::PartyMessage { .. }
        | P::PartyOnline
        | P::CouncilMessage { .. }
        | P::RoleMasterRequest { .. }
        | P::GMRequest
        | P::BugReport { .. }
        | P::ChangeDescription { .. }
        | P::Punishments { .. }
        | P::InquiryVote { .. }
        | P::BankExtractGold { .. }
        | P::BankDepositGold { .. }
        | P::PartyKick { .. }
        | P::PartySetLeader { .. }
        | P::PartyAcceptMember { .. }
        | P::Ping => true,
        otro => otro.id() >= PRIMER_ID_GM,
    }
}

/// Comandos del cliente nuevo que el battle atiende (además de los propios: `BASE`, `BATALLA`,
/// `RANKING`, `COLA`, `ABANDONAR`, `TEMPORADA`, los de títulos y nombre, y `BATTLE`).
pub fn comando_permitido(cmd: &str) -> bool {
    [
        "GLOBAL",
        "GRUPO",
        "MUTEGLOBAL",
        "MUTEVOZ",
        "VOZ",
        "ACTIVARGLOBAL",
        "AMIGOS",
        "ADDAMIGO",
        "DELAMIGO",
        "AMSG",
        "OLVIDARHECHIZO",
        "VELOCIDAD",
    ]
    .contains(&cmd)
}

impl World {
    /// Filtro de `dispatch`: `false` = ya se contestó y no hay que atenderlo.
    pub(crate) fn battle_deja_pasar(&mut self, ui: i16, p: &ClientPacket) -> VbResult<bool> {
        if !self.en_battle() || !self.users[ui as usize].flags.user_logged {
            return Ok(true);
        }
        self.battle_anotar_accion(ui, p);
        let m = match p {
            // La runa de hogar del mundo es acá `/BASE`.
            ClientPacket::Hogar => {
                self.battle_comando_base(ui)?;
                return Ok(false);
            }
            // D-492: sus números del battle; a los GMs, además, lo de siempre.
            ClientPacket::RequestCharInfo { target_name } => {
                self.battle_info(ui, target_name);
                return Ok(self.es_gm(ui));
            }
            // D-497: la ayuda del battle, no la del mundo.
            ClientPacket::Help => {
                for l in self.battle.as_ref().map(|b| b.datos.ayuda.clone()).unwrap_or_default() {
                    self.write_console_msg(1, ui, &l, font::INFO);
                }
                return Ok(false);
            }
            // D-496: `/DENUNCIAR nick motivo`.
            ClientPacket::Denounce { text } => {
                self.battle_denunciar(ui, text);
                return Ok(false);
            }
            // D-522: los clanes del battle, con las teclas y los comandos de siempre.
            ClientPacket::GuildMessage { chat } => {
                self.battle_hablar_al_clan(ui, chat);
                return Ok(false);
            }
            ClientPacket::GuildOnline => {
                self.battle_clan_conectados(ui);
                return Ok(false);
            }
            ClientPacket::GuildLeave => {
                self.battle_comando_clan(ui, "SALIR");
                return Ok(false);
            }
            ClientPacket::GuildFundate { .. } => "Para fundar un clan del Battle: /CLAN FUNDAR y el nombre.",
            ClientPacket::ChangePassword { .. } => "La contraseña de la cuenta se cambia en el Mundo.",
            ClientPacket::BankDeposit { slot, .. } if self.battle_es_consumible(ui, *slot) => {
                "No hace falta guardarlas: el boticario te las repone gratis."
            }
            // Con un NPC es la tienda; con un jugador elegido, el comercio seguro.
            ClientPacket::CommerceStart if self.users[ui as usize].flags.target_npc <= 0 => MSG_NO_DISPONIBLE,
            // D-510: en la cuenta regresiva y cuando terminó la partida. Los objetos también: hay
            // una poción que saca la parálisis de la cuenta.
            ClientPacket::Attack | ClientPacket::WorkLeftClick { .. } | ClientPacket::UseItem { .. }
                if self.battle_partida_quieta(ui) => {
                return Ok(false);
            }
            _ if paquete_permitido(p) => {
                if matches!(p, ClientPacket::Attack | ClientPacket::WorkLeftClick { .. }) {
                    self.battle_cortar_proteccion(ui);
                }
                return Ok(true);
            }
            _ => MSG_NO_DISPONIBLE,
        };
        self.write_console_msg(1, ui, m, font::INFO);
        Ok(false)
    }

    /// ¿La casilla tiene pociones o flechas de las que repone el boticario?
    pub(super) fn battle_es_consumible(&self, ui: i16, slot: u8) -> bool {
        let Some(b) = &self.battle else { return false };
        let o = self.users[ui as usize].invent.slot(slot as i32).map_or(0, |o| o.obj_index);
        o > 0 && b.datos.pociones.iter().chain(&b.datos.flecha).any(|p| p.0 == o)
    }

    /// Lo mismo para los paquetes extra del cliente nuevo.
    pub(crate) fn battle_deja_pasar_extra(&mut self, ui: i16, p: &PaqueteExtraCliente) -> VbResult<bool> {
        if !self.en_battle() {
            return Ok(true);
        }
        let ok = match p {
            PaqueteExtraCliente::MoverObjeto { .. } => true,
            PaqueteExtraCliente::Comando { texto } => {
                let cmd = texto.trim().split(' ').next().unwrap_or("").to_uppercase();
                match cmd.as_str() {
                    "BASE" => {
                        self.battle_comando_base(ui)?;
                        return Ok(false);
                    }
                    "BATALLA" => {
                        let novatos = texto.to_uppercase().contains("NOVATO");
                        self.battle_entrar_arena(ui, novatos)?;
                        return Ok(false);
                    }
                    "RANKING" => {
                        self.battle_ranking(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    "COLA" => {
                        self.battle_comando_cola(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    // D-519. Los nombres son los del torneo del Mundo.
                    "TORNEO" | "PARTICIPAR" | "SALIRTORNEO" => {
                        let que = match cmd.as_str() {
                            "PARTICIPAR" => "ANOTARME",
                            "SALIRTORNEO" => "SALIR",
                            _ => texto.trim().get(cmd.len()..).unwrap_or(""),
                        };
                        self.battle_comando_torneo(ui, que);
                        return Ok(false);
                    }
                    // D-521.
                    "BANDO" | "BANDOS" => {
                        self.battle_comando_bando(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    // D-522.
                    "CLAN" | "CLANES" => {
                        self.battle_comando_clan(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    // D-520.
                    "AURA" => {
                        self.battle_comando_aura(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    // D-515 y D-516.
                    "TEMPORADA" => {
                        self.battle_comando_temporada(ui);
                        return Ok(false);
                    }
                    "TITULOS" => {
                        self.battle_comando_titulos(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    "TITULO" | "COLOR" => {
                        let tipo = if cmd == "TITULO" { articulo::TITULO } else { articulo::COLOR };
                        self.battle_comando_adorno(ui, tipo, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    "CAMBIARNOMBRE" => {
                        self.battle_comando_nombre(ui, texto.trim().get(cmd.len()..).unwrap_or(""));
                        return Ok(false);
                    }
                    // D-571.
                    "ATRIBUTOS" => {
                        self.battle_comando_atributos(ui, texto.trim().get(cmd.len()..).unwrap_or(""))?;
                        return Ok(false);
                    }
                    "ABANDONAR" => {
                        if !self.battle_dejar_partida(ui, Salida::Abandono)? {
                            self.write_console_msg(1, ui, "No estás en ninguna partida.", font::INFO);
                        }
                        return Ok(false);
                    }
                    "BATTLE" => {
                        self.battle_comando_gm(ui, texto.trim().get(cmd.len()..).unwrap_or(""))?;
                        return Ok(false);
                    }
                    _ => comando_permitido(&cmd),
                }
            }
            _ => false,
        };
        if !ok {
            self.write_console_msg(1, ui, MSG_NO_DISPONIBLE, font::INFO);
        }
        Ok(ok)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solo_lo_de_pelear() {
        use ClientPacket as P;
        for p in [
            P::Attack,
            P::Work { skill: skill::OCULTARSE },
            P::WorkLeftClick { x: 1, y: 1, skill: skill::MAGIA },
            P::WorkLeftClick { x: 1, y: 1, skill: skill::PROYECTILES },
            P::PartyCreate,
            // De GM: la mira el handler.
            P::Invisible,
        ] {
            assert!(paquete_permitido(&p), "{p:?}");
        }
        for p in [
            P::Drop { slot: 1, amount: 1 },
            P::PickUp,
            P::UserCommerceOk,
            P::UserCommerceOffer { slot: 1, amount: 1 },
            P::Work { skill: skill::ROBAR },
            P::WorkLeftClick { x: 1, y: 1, skill: skill::ROBAR },
            P::WorkLeftClick { x: 1, y: 1, skill: skill::DOMAR },
            P::WorkLeftClick { x: 1, y: 1, skill: skill::PESCA },
            P::Gamble { amount: 10 },
            P::Enlist,
            P::GuildOnline,
            P::Duelo,
            P::Death,
            P::Beta { arg: 1 },
        ] {
            assert!(!paquete_permitido(&p), "{p:?}");
        }
        assert!(comando_permitido("GLOBAL"));
        for c in ["RETAR", "TRANSFERIR", "CORREO", "SUBASTAR", "FAMILIAR", "TORNEO", "QUEST"] {
            assert!(!comando_permitido(c), "{c}");
        }
    }
}
