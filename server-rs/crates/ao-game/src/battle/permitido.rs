//! Qué se puede hacer en el battle (PLAN-BATTLEMAP 3.5): lo que no está en las listas de acá se
//! contesta con un aviso. Es una lista de lo permitido y no de lo prohibido para que una función
//! nueva del mundo no aparezca sola en el battle.

use crate::send::font;
use crate::world::World;
use ao_data::consts::skill;
use ao_protocol::{ClientPacket, PaqueteExtraCliente};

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
        | P::Help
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
        | P::Denounce { .. }
        | P::PartyKick { .. }
        | P::PartySetLeader { .. }
        | P::PartyAcceptMember { .. }
        | P::Ping => true,
        otro => otro.id() >= PRIMER_ID_GM,
    }
}

/// Comandos del cliente nuevo que el battle atiende (además de los propios, `BASE` y `BATALLA`).
pub fn comando_permitido(cmd: &str) -> bool {
    [
        "GLOBAL",
        "MUTEGLOBAL",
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
    pub(crate) fn battle_deja_pasar(&mut self, ui: i16, p: &ClientPacket) -> bool {
        if !self.en_battle() || !self.users[ui as usize].flags.user_logged || paquete_permitido(p) {
            return true;
        }
        let m = match p {
            ClientPacket::ChangePassword { .. } => "La contraseña de la cuenta se cambia en el Mundo.",
            _ => MSG_NO_DISPONIBLE,
        };
        self.write_console_msg(1, ui, m, font::INFO);
        false
    }

    /// Lo mismo para los paquetes extra del cliente nuevo.
    pub(crate) fn battle_deja_pasar_extra(&mut self, ui: i16, p: &PaqueteExtraCliente) -> bool {
        if !self.en_battle() {
            return true;
        }
        let ok = match p {
            PaqueteExtraCliente::MoverObjeto { .. } => true,
            PaqueteExtraCliente::Comando { texto } => {
                let cmd = texto.trim().split(' ').next().unwrap_or("").to_uppercase();
                comando_permitido(&cmd)
            }
            _ => false,
        };
        if !ok {
            self.write_console_msg(1, ui, MSG_NO_DISPONIBLE, font::INFO);
        }
        ok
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
