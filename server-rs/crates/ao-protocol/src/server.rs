//! Paquetes servidor → cliente (`ServerPacketID`, Protocol.bas).
//!
//! **Generado** por `tools/gen_protocol.py` a partir de los `Write*`/`PrepareMessage*`
//! del servidor. Si un ID tiene dos escrituras con distinto formato hay dos variantes
//! (`Nombre` y `NombreAlt`), y se envían los bytes exactos de cada una.
//! No editar a mano.

#![allow(clippy::too_many_lines)]

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// Ítem de `BlacksmithWeapons`/`BlacksmithArmors`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SmithItem {
    pub name: String,
    pub ling_h: i16,
    pub ling_p: i16,
    pub ling_o: i16,
    pub index: i16,
}

/// Ítem de `CarpenterObjects`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarpItem {
    pub name: String,
    pub madera: i16,
    pub index: i16,
}

/// Cantidad de IDs de servidor.
pub const SERVER_PACKET_COUNT: u8 = 115;

/// Un paquete del servidor.
#[derive(Debug, Clone, PartialEq)]
pub enum ServerPacket {
    /// ID 0 — `WriteLoggedMessage`.
    Logged,
    /// ID 1 — `WriteRemoveAllDialogs`.
    RemoveDialogs,
    /// ID 2 — `PrepareMessageRemoveCharDialog`.
    RemoveCharDialog { char_index: i16 },
    /// ID 3 — `WriteNavigateToggle`.
    NavigateToggle,
    /// ID 4 — `WriteEquitateToggle`.
    EquitateToggle,
    /// ID 5 — `WriteDisconnect`.
    Disconnect,
    /// ID 6 — `WriteCommerceEnd`.
    CommerceEnd,
    /// ID 7 — `WriteBankEnd`.
    BankEnd,
    /// ID 8 — `WriteCommerceInit`.
    CommerceInit,
    /// ID 9 — `WriteBankInit`.
    BankInit,
    /// ID 10 — `WriteUserCommerceInit`.
    UserCommerceInit,
    /// ID 11 — `WriteUserCommerceEnd`.
    UserCommerceEnd,
    /// ID 12 — `WriteShowBlacksmithForm`.
    ShowBlacksmithForm,
    /// ID 13 — `WriteShowCarpenterForm`.
    ShowCarpenterForm,
    /// ID 14 — `WriteNPCSwing`.
    NPCSwing,
    /// ID 15 — `WriteNPCKillUser`.
    NPCKillUser,
    /// ID 16 — `WriteBlockedWithShieldUser`.
    BlockedWithShieldUser,
    /// ID 17 — `WriteBlockedWithShieldOther`.
    BlockedWithShieldOther,
    /// ID 18 — `WriteUserSwing`.
    UserSwing,
    /// ID 19 — `WriteUpdateNeeded`.
    UpdateNeeded,
    /// ID 20 — `WriteSafeModeOn`.
    SafeModeOn,
    /// ID 21 — `WriteSafeModeOff`.
    SafeModeOff,
    /// ID 22 — `WriteResuscitationSafeOn`.
    ResuscitationSafeOn,
    /// ID 23 — `WriteResuscitationSafeOff`.
    ResuscitationSafeOff,
    /// ID 24 — `WriteNobilityLost`.
    NobilityLost,
    /// ID 25 — `WriteCantUseWhileMeditating`.
    CantUseWhileMeditating,
    /// ID 26 — `WriteUpdateSta`.
    UpdateSta { min_sta: i16 },
    /// ID 27 — `WriteUpdateMana`.
    UpdateMana { min_man: i16 },
    /// ID 28 — `WriteUpdateHP`.
    UpdateHP { min_hp: i16 },
    /// ID 29 — `WriteUpdateGold`.
    UpdateGold { gld: i32 },
    /// ID 30 — `WriteUpdateExp`.
    UpdateExp { exp: i32 },
    /// ID 31 — `WriteChangeMap`.
    ChangeMap {
        map: i16,
        version: i16,
        map_name: String,
    },
    /// ID 32 — `WritePosUpdate`.
    PosUpdate { x: u8, y: u8 },
    /// ID 33 — `WriteNPCHitUser`.
    NPCHitUser { target: u8, damage: i16 },
    /// ID 34 — `WriteUserHitNPC`.
    UserHitNPC { damage: i32 },
    /// ID 35 — `WriteUserAttackedSwing`.
    UserAttackedSwing { char_index: i16 },
    /// ID 36 — `WriteUserHittedByUser`.
    UserHittedByUser {
        attacker_char: i16,
        target: u8,
        damage: i16,
    },
    /// ID 37 — `WriteUserHittedUser`.
    UserHittedUser {
        attacked_char: i16,
        target: u8,
        damage: i16,
    },
    /// ID 38 — `PrepareMessageChatOverHead`.
    ChatOverHead {
        chat: String,
        char_index: i16,
        red: u8,
        green: u8,
        blue: u8,
    },
    /// ID 39 — `PrepareMessageConsoleMsg`.
    ConsoleMsg {
        chat: String,
        console: u8,
        font_index: u8,
    },
    /// ID 40 — `PrepareMessageGuildChat`.
    GuildChat { chat: String },
    /// ID 41 — `WriteShowMessageBox`, `PrepareMessageShowMessageBox`.
    ShowMessageBox { message: String },
    /// ID 42 — `WriteUserIndexInServer`.
    UserIndexInServer { user_index: i16 },
    /// ID 43 — `WriteUserCharIndexInServer`.
    UserCharIndexInServer { char_index: i16 },
    /// ID 44 — `PrepareMessageCharacterCreate`.
    CharacterCreate {
        char_index: i16,
        body: i16,
        head: i16,
        heading: u8,
        x: u8,
        y: u8,
        weapon: i16,
        shield: i16,
        helmet: i16,
        fx: i16,
        fx_loops: i16,
        name: String,
        criminal: u8,
        privileges: u8,
    },
    /// ID 45 — `PrepareMessageCharacterRemove`.
    CharacterRemove { char_index: i16 },
    /// ID 46 — `PrepareMessageCharacterMove`.
    CharacterMove { char_index: i16, x: u8, y: u8 },
    /// ID 47 — `PrepareMessageForceCharMove`.
    ForceCharMove { direccion: u8 },
    /// ID 48 — `PrepareMessageCharacterChange`.
    CharacterChange {
        char_index: i16,
        body: i16,
        head: i16,
        heading: u8,
        weapon: i16,
        shield: i16,
        helmet: i16,
        fx: i16,
        fx_loops: i16,
    },
    /// ID 49 — `PrepareMessageCharStatus`.
    CharStatus { char_index: i16, priv_: i16 },
    /// ID 50 — `PrepareMessageObjectCreate`.
    ObjectCreate {
        x: u8,
        y: u8,
        grh_index: i16,
        name: String,
    },
    /// ID 51 — `PrepareMessageObjectDelete`.
    ObjectDelete { x: u8, y: u8 },
    /// ID 52 — `WriteBlockPosition`, `PrepareMessageBlockPosition`.
    BlockPosition { x: u8, y: u8, blocked: bool },
    /// ID 53 — `PrepareMessagePlayMidi`.
    PlayMidi { midi: u8, loops: i16 },
    /// ID 54 — `PrepareMessagePlayWave`.
    PlayWave { wave: u8, x: u8, y: u8 },
    /// ID 55 — `WriteGuildList`.
    GuildList { tmp: String },
    /// ID 56 — `WriteAreaChanged`.
    AreaChanged { x: u8, y: u8 },
    /// ID 57 — `PrepareMessagePauseToggle`.
    PauseToggle,
    /// ID 58 — `PrepareMessageRainToggle`.
    RainToggle,
    /// ID 59 — `PrepareMessageCreateFX`.
    CreateFX {
        char_index: i16,
        fx: i16,
        fx_loops: i16,
    },
    /// ID 60 — `WriteUpdateUserStats`.
    UpdateUserStats {
        max_hp: i16,
        min_hp: i16,
        max_man: i16,
        min_man: i16,
        max_sta: i16,
        min_sta: i16,
        gld: i32,
        elv: u8,
        elu: i32,
        exp: i32,
    },
    /// ID 61 — `WriteWorkRequestTarget`.
    WorkRequestTarget { skill: u8 },
    /// ID 62 — `WriteChangeInventorySlot`.
    ChangeInventorySlot {
        slot: u8,
        obj_index: i16,
        name: String,
        amount: i16,
        equipped: bool,
        grh_index: i16,
        obj_type: u8,
        max_hit: i16,
        min_hit: i16,
        def: i16,
        sale_price: f32,
        can_use: u8,
    },
    /// ID 63 — `WriteChangeBankSlot`.
    ChangeBankSlot {
        slot: u8,
        obj_index: i16,
        name: String,
        amount: i16,
        grh_index: i16,
        obj_type: u8,
        max_hit: i16,
        min_hit: i16,
        def: i16,
        valor: i32,
    },
    /// ID 64 — `WriteChangeSpellSlot`.
    ChangeSpellSlot {
        slot: u8,
        spell_index: i16,
        name: String,
    },
    /// ID 65 — `WriteAttributes`.
    Atributes {
        user_atributos: u8,
        user_atributos2: u8,
        user_atributos3: u8,
        user_atributos4: u8,
        user_atributos5: u8,
    },
    /// ID 66 — `WriteBlacksmithWeapons`.
    BlacksmithWeapons { items: Vec<SmithItem> },
    /// ID 67 — `WriteBlacksmithArmors`.
    BlacksmithArmors { items: Vec<SmithItem> },
    /// ID 68 — `WriteCarpenterObjects`.
    CarpenterObjects { items: Vec<CarpItem> },
    /// ID 69 — `WriteRestOK`.
    RestOK,
    /// ID 70 — `PrepareMessageErrorMsg`.
    ErrorMsg { message: String },
    /// ID 71 — `WriteBlind`.
    Blind,
    /// ID 72 — `WriteDumb`.
    Dumb,
    /// ID 73 — `WriteShowSignal`.
    ShowSignal { texto: String, grh_secundario: i16 },
    /// ID 74 — `WriteChangeNPCInventorySlot`.
    ChangeNPCInventorySlot {
        slot: u8,
        name: String,
        amount: i16,
        price: f32,
        grh_index: i16,
        obj_index: i16,
        obj_type: u8,
        max_hit: i16,
        min_hit: i16,
        def: i16,
    },
    /// ID 75 — `WriteShowGuildFundationForm`.
    ShowGuildFundationForm,
    /// ID 76 — `WriteParalizeOK`.
    ParalizeOK,
    /// ID 77 — `WriteShowUserRequest`.
    ShowUserRequest { details: String },
    /// ID 78 — `WriteTradeOK`.
    TradeOK,
    /// ID 79 — `WriteBankOK`.
    BankOK,
    /// ID 80 — `WriteChangeUserTradeSlot`.
    ChangeUserTradeSlot {
        obj_index: i16,
        name: String,
        amount: i32,
        grh_index: i16,
        obj_type: u8,
        max_hit: i16,
        min_hit: i16,
        def: i16,
        sale_price: i32,
    },
    /// ID 81 — `WriteSendNight`.
    SendNight { night: bool },
    /// ID 82 — `WriteUpdateHungerAndThirst`.
    UpdateHungerAndThirst {
        max_agu: u8,
        min_agu: u8,
        max_ham: u8,
        min_ham: u8,
    },
    /// ID 83 — `WriteMiniStats`.
    MiniStats {
        ciudadanos_matados: i32,
        renegados_matados: i32,
        republicanos_matados: i32,
        armada_matados: i32,
        caos_matados: i32,
        milicianos_matados: i32,
        usuarios_matados: i32,
        np_cs_muertos: i16,
        clase: u8,
        raza: u8,
        genero: u8,
        skill_pts: i16,
    },
    /// ID 84 — `WriteAddForumMsg`.
    AddForumMsg { title: String, message: String },
    /// ID 85 — `WriteShowForumForm`.
    ShowForumForm,
    /// ID 86 — `WriteShowCorreo`.
    ShowCorreo,
    /// ID 87 — `PrepareMessageSetInvisible`.
    SetInvisible { char_index: i16, invisible: bool },
    /// ID 88 — `WriteMeditateToggle`.
    MeditateToggle,
    /// ID 89 — `WriteBlindNoMore`.
    BlindNoMore,
    /// ID 90 — `WriteDumbNoMore`.
    DumbNoMore,
    /// ID 91 — `WriteSendSkills`.
    SendSkills { skills: [u8; 27] },
    /// ID 92 — `WriteTrainerCreatureList`.
    TrainerCreatureList { str: String },
    /// ID 93 — `WriteGuildNews`.
    GuildNews {
        guild_news: String,
        tmp: String,
        tmp2: String,
    },
    /// ID 94 — `WriteOfferDetails`.
    OfferDetails { details: String },
    /// ID 95 — `WritePong`.
    Pong,
    /// ID 96 — `PrepareMessageUpdateTagAndStatus`.
    UpdateTagAndStatus {
        char_index: i16,
        is_criminal: bool,
        tag: String,
    },
    /// ID 97 — `WriteSpawnList`.
    SpawnList { tmp: String },
    /// ID 98 — `WriteShowSOSForm`.
    ShowSOSForm { tmp: String },
    /// ID 99 — `WriteShowMOTDEditionForm`.
    ShowMOTDEditionForm { current_motd: String },
    /// ID 100 — `WriteShowGMPanelForm`.
    ShowGMPanelForm,
    /// ID 101 — `WriteUserNameList`.
    UserNameList { tmp: String },
    /// ID 102 — `WriteAddPj`.
    AddPJ {
        index: u8,
        name_user: String,
        head: i16,
        body: i16,
        casco: u8,
        weapon: u8,
        shield: u8,
        nivel: u8,
        asd2: i16,
        clase: u8,
        color: u8,
    },
    /// ID 103 — `WriteShowAccount`.
    ShowAccount,
    /// ID 104 — `WriteAlianceProposalsList`.
    AlianceProposalsList { tmp: String },
    /// ID 105 — `WritePeaceProposalsList`.
    PeaceProposalsList { tmp: String },
    /// ID 106 — `WriteCharacterInfo`.
    CharacterInfo {
        char_name: String,
        race: u8,
        class: u8,
        gender: u8,
        level: u8,
        gold: i32,
        bank: i32,
        reputation: i32,
        previous_petitions: String,
        current_guild: String,
        previous_guilds: String,
        royal_army: bool,
        caos_legion: bool,
        citicens_killed: i32,
        criminals_killed: i32,
    },
    /// ID 107 — `WriteGuildLeaderInfo`.
    GuildLeaderInfo {
        tmp: String,
        tmp2: String,
        guild_news: String,
        tmp3: String,
    },
    /// ID 108 — `WriteGuildDetails`.
    GuildDetails {
        guild_name: String,
        founder: String,
        foundation_date: String,
        leader: String,
        url: String,
        member_count: i16,
        elections_open: bool,
        alignment: String,
        enemies_count: i16,
        allies_count: i16,
        antifaction_points: String,
        temp: String,
        guild_desc: String,
    },
    /// ID 109 — `WriteFuerza`.
    Fuerza { user_atributos: u8 },
    /// ID 110 — `WriteAgilidad`.
    Agilidad { user_atributos: u8 },
    /// ID 111 — `PrepareMessageDestParticle`.
    ParticleCreate { x: u8, y: u8 },
    /// ID 112 — `PrepareMessageCreateCharParticle`.
    CharParticleCreate { particle: i16, char_index: i16 },
    /// ID 112 — `WriteCreateCharParticle`.
    CharParticleCreateAlt {
        particle: i16,
        life: i16,
        char_index: i16,
    },
    /// ID 113 — `PrepareMessageCreateParticle`.
    DestParticle { x: u8, y: u8, particle: i16 },
    /// ID 114 — `PrepareMessageDestCharParticle`.
    DestCharParticle { particle: i16, char_index: i16 },
}

impl ServerPacket {
    /// ID del paquete.
    pub fn id(&self) -> u8 {
        match self {
            ServerPacket::Logged => 0,
            ServerPacket::RemoveDialogs => 1,
            ServerPacket::RemoveCharDialog { .. } => 2,
            ServerPacket::NavigateToggle => 3,
            ServerPacket::EquitateToggle => 4,
            ServerPacket::Disconnect => 5,
            ServerPacket::CommerceEnd => 6,
            ServerPacket::BankEnd => 7,
            ServerPacket::CommerceInit => 8,
            ServerPacket::BankInit => 9,
            ServerPacket::UserCommerceInit => 10,
            ServerPacket::UserCommerceEnd => 11,
            ServerPacket::ShowBlacksmithForm => 12,
            ServerPacket::ShowCarpenterForm => 13,
            ServerPacket::NPCSwing => 14,
            ServerPacket::NPCKillUser => 15,
            ServerPacket::BlockedWithShieldUser => 16,
            ServerPacket::BlockedWithShieldOther => 17,
            ServerPacket::UserSwing => 18,
            ServerPacket::UpdateNeeded => 19,
            ServerPacket::SafeModeOn => 20,
            ServerPacket::SafeModeOff => 21,
            ServerPacket::ResuscitationSafeOn => 22,
            ServerPacket::ResuscitationSafeOff => 23,
            ServerPacket::NobilityLost => 24,
            ServerPacket::CantUseWhileMeditating => 25,
            ServerPacket::UpdateSta { .. } => 26,
            ServerPacket::UpdateMana { .. } => 27,
            ServerPacket::UpdateHP { .. } => 28,
            ServerPacket::UpdateGold { .. } => 29,
            ServerPacket::UpdateExp { .. } => 30,
            ServerPacket::ChangeMap { .. } => 31,
            ServerPacket::PosUpdate { .. } => 32,
            ServerPacket::NPCHitUser { .. } => 33,
            ServerPacket::UserHitNPC { .. } => 34,
            ServerPacket::UserAttackedSwing { .. } => 35,
            ServerPacket::UserHittedByUser { .. } => 36,
            ServerPacket::UserHittedUser { .. } => 37,
            ServerPacket::ChatOverHead { .. } => 38,
            ServerPacket::ConsoleMsg { .. } => 39,
            ServerPacket::GuildChat { .. } => 40,
            ServerPacket::ShowMessageBox { .. } => 41,
            ServerPacket::UserIndexInServer { .. } => 42,
            ServerPacket::UserCharIndexInServer { .. } => 43,
            ServerPacket::CharacterCreate { .. } => 44,
            ServerPacket::CharacterRemove { .. } => 45,
            ServerPacket::CharacterMove { .. } => 46,
            ServerPacket::ForceCharMove { .. } => 47,
            ServerPacket::CharacterChange { .. } => 48,
            ServerPacket::CharStatus { .. } => 49,
            ServerPacket::ObjectCreate { .. } => 50,
            ServerPacket::ObjectDelete { .. } => 51,
            ServerPacket::BlockPosition { .. } => 52,
            ServerPacket::PlayMidi { .. } => 53,
            ServerPacket::PlayWave { .. } => 54,
            ServerPacket::GuildList { .. } => 55,
            ServerPacket::AreaChanged { .. } => 56,
            ServerPacket::PauseToggle => 57,
            ServerPacket::RainToggle => 58,
            ServerPacket::CreateFX { .. } => 59,
            ServerPacket::UpdateUserStats { .. } => 60,
            ServerPacket::WorkRequestTarget { .. } => 61,
            ServerPacket::ChangeInventorySlot { .. } => 62,
            ServerPacket::ChangeBankSlot { .. } => 63,
            ServerPacket::ChangeSpellSlot { .. } => 64,
            ServerPacket::Atributes { .. } => 65,
            ServerPacket::BlacksmithWeapons { .. } => 66,
            ServerPacket::BlacksmithArmors { .. } => 67,
            ServerPacket::CarpenterObjects { .. } => 68,
            ServerPacket::RestOK => 69,
            ServerPacket::ErrorMsg { .. } => 70,
            ServerPacket::Blind => 71,
            ServerPacket::Dumb => 72,
            ServerPacket::ShowSignal { .. } => 73,
            ServerPacket::ChangeNPCInventorySlot { .. } => 74,
            ServerPacket::ShowGuildFundationForm => 75,
            ServerPacket::ParalizeOK => 76,
            ServerPacket::ShowUserRequest { .. } => 77,
            ServerPacket::TradeOK => 78,
            ServerPacket::BankOK => 79,
            ServerPacket::ChangeUserTradeSlot { .. } => 80,
            ServerPacket::SendNight { .. } => 81,
            ServerPacket::UpdateHungerAndThirst { .. } => 82,
            ServerPacket::MiniStats { .. } => 83,
            ServerPacket::AddForumMsg { .. } => 84,
            ServerPacket::ShowForumForm => 85,
            ServerPacket::ShowCorreo => 86,
            ServerPacket::SetInvisible { .. } => 87,
            ServerPacket::MeditateToggle => 88,
            ServerPacket::BlindNoMore => 89,
            ServerPacket::DumbNoMore => 90,
            ServerPacket::SendSkills { .. } => 91,
            ServerPacket::TrainerCreatureList { .. } => 92,
            ServerPacket::GuildNews { .. } => 93,
            ServerPacket::OfferDetails { .. } => 94,
            ServerPacket::Pong => 95,
            ServerPacket::UpdateTagAndStatus { .. } => 96,
            ServerPacket::SpawnList { .. } => 97,
            ServerPacket::ShowSOSForm { .. } => 98,
            ServerPacket::ShowMOTDEditionForm { .. } => 99,
            ServerPacket::ShowGMPanelForm => 100,
            ServerPacket::UserNameList { .. } => 101,
            ServerPacket::AddPJ { .. } => 102,
            ServerPacket::ShowAccount => 103,
            ServerPacket::AlianceProposalsList { .. } => 104,
            ServerPacket::PeaceProposalsList { .. } => 105,
            ServerPacket::CharacterInfo { .. } => 106,
            ServerPacket::GuildLeaderInfo { .. } => 107,
            ServerPacket::GuildDetails { .. } => 108,
            ServerPacket::Fuerza { .. } => 109,
            ServerPacket::Agilidad { .. } => 110,
            ServerPacket::ParticleCreate { .. } => 111,
            ServerPacket::CharParticleCreate { .. } => 112,
            ServerPacket::CharParticleCreateAlt { .. } => 112,
            ServerPacket::DestParticle { .. } => 113,
            ServerPacket::DestCharParticle { .. } => 114,
        }
    }

    /// Escribe el paquete en la cola, byte a byte como el VB6.
    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            ServerPacket::Logged => {}
            ServerPacket::RemoveDialogs => {}
            ServerPacket::RemoveCharDialog { char_index } => {
                q.write_integer(*char_index)?;
            }
            ServerPacket::NavigateToggle => {}
            ServerPacket::EquitateToggle => {}
            ServerPacket::Disconnect => {}
            ServerPacket::CommerceEnd => {}
            ServerPacket::BankEnd => {}
            ServerPacket::CommerceInit => {}
            ServerPacket::BankInit => {}
            ServerPacket::UserCommerceInit => {}
            ServerPacket::UserCommerceEnd => {}
            ServerPacket::ShowBlacksmithForm => {}
            ServerPacket::ShowCarpenterForm => {}
            ServerPacket::NPCSwing => {}
            ServerPacket::NPCKillUser => {}
            ServerPacket::BlockedWithShieldUser => {}
            ServerPacket::BlockedWithShieldOther => {}
            ServerPacket::UserSwing => {}
            ServerPacket::UpdateNeeded => {}
            ServerPacket::SafeModeOn => {}
            ServerPacket::SafeModeOff => {}
            ServerPacket::ResuscitationSafeOn => {}
            ServerPacket::ResuscitationSafeOff => {}
            ServerPacket::NobilityLost => {}
            ServerPacket::CantUseWhileMeditating => {}
            ServerPacket::UpdateSta { min_sta } => {
                q.write_integer(*min_sta)?;
            }
            ServerPacket::UpdateMana { min_man } => {
                q.write_integer(*min_man)?;
            }
            ServerPacket::UpdateHP { min_hp } => {
                q.write_integer(*min_hp)?;
            }
            ServerPacket::UpdateGold { gld } => {
                q.write_long(*gld)?;
            }
            ServerPacket::UpdateExp { exp } => {
                q.write_long(*exp)?;
            }
            ServerPacket::ChangeMap {
                map,
                version,
                map_name,
            } => {
                q.write_integer(*map)?;
                q.write_integer(*version)?;
                q.write_ascii_string(map_name)?;
            }
            ServerPacket::PosUpdate { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::NPCHitUser { target, damage } => {
                q.write_byte(*target)?;
                q.write_integer(*damage)?;
            }
            ServerPacket::UserHitNPC { damage } => {
                q.write_long(*damage)?;
            }
            ServerPacket::UserAttackedSwing { char_index } => {
                q.write_integer(*char_index)?;
            }
            ServerPacket::UserHittedByUser {
                attacker_char,
                target,
                damage,
            } => {
                q.write_integer(*attacker_char)?;
                q.write_byte(*target)?;
                q.write_integer(*damage)?;
            }
            ServerPacket::UserHittedUser {
                attacked_char,
                target,
                damage,
            } => {
                q.write_integer(*attacked_char)?;
                q.write_byte(*target)?;
                q.write_integer(*damage)?;
            }
            ServerPacket::ChatOverHead {
                chat,
                char_index,
                red,
                green,
                blue,
            } => {
                q.write_ascii_string(chat)?;
                q.write_integer(*char_index)?;
                q.write_byte(*red)?;
                q.write_byte(*green)?;
                q.write_byte(*blue)?;
            }
            ServerPacket::ConsoleMsg {
                chat,
                console,
                font_index,
            } => {
                q.write_ascii_string(chat)?;
                q.write_byte(*console)?;
                q.write_byte(*font_index)?;
            }
            ServerPacket::GuildChat { chat } => {
                q.write_ascii_string(chat)?;
            }
            ServerPacket::ShowMessageBox { message } => {
                q.write_ascii_string(message)?;
            }
            ServerPacket::UserIndexInServer { user_index } => {
                q.write_integer(*user_index)?;
            }
            ServerPacket::UserCharIndexInServer { char_index } => {
                q.write_integer(*char_index)?;
            }
            ServerPacket::CharacterCreate {
                char_index,
                body,
                head,
                heading,
                x,
                y,
                weapon,
                shield,
                helmet,
                fx,
                fx_loops,
                name,
                criminal,
                privileges,
            } => {
                q.write_integer(*char_index)?;
                q.write_integer(*body)?;
                q.write_integer(*head)?;
                q.write_byte(*heading)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
                q.write_integer(*weapon)?;
                q.write_integer(*shield)?;
                q.write_integer(*helmet)?;
                q.write_integer(*fx)?;
                q.write_integer(*fx_loops)?;
                q.write_ascii_string(name)?;
                q.write_byte(*criminal)?;
                q.write_byte(*privileges)?;
            }
            ServerPacket::CharacterRemove { char_index } => {
                q.write_integer(*char_index)?;
            }
            ServerPacket::CharacterMove { char_index, x, y } => {
                q.write_integer(*char_index)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::ForceCharMove { direccion } => {
                q.write_byte(*direccion)?;
            }
            ServerPacket::CharacterChange {
                char_index,
                body,
                head,
                heading,
                weapon,
                shield,
                helmet,
                fx,
                fx_loops,
            } => {
                q.write_integer(*char_index)?;
                q.write_integer(*body)?;
                q.write_integer(*head)?;
                q.write_byte(*heading)?;
                q.write_integer(*weapon)?;
                q.write_integer(*shield)?;
                q.write_integer(*helmet)?;
                q.write_integer(*fx)?;
                q.write_integer(*fx_loops)?;
            }
            ServerPacket::CharStatus { char_index, priv_ } => {
                q.write_integer(*char_index)?;
                q.write_integer(*priv_)?;
            }
            ServerPacket::ObjectCreate {
                x,
                y,
                grh_index,
                name,
            } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
                q.write_integer(*grh_index)?;
                q.write_ascii_string(name)?;
            }
            ServerPacket::ObjectDelete { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::BlockPosition { x, y, blocked } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
                q.write_boolean(*blocked)?;
            }
            ServerPacket::PlayMidi { midi, loops } => {
                q.write_byte(*midi)?;
                q.write_integer(*loops)?;
            }
            ServerPacket::PlayWave { wave, x, y } => {
                q.write_byte(*wave)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::GuildList { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::AreaChanged { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::PauseToggle => {}
            ServerPacket::RainToggle => {}
            ServerPacket::CreateFX {
                char_index,
                fx,
                fx_loops,
            } => {
                q.write_integer(*char_index)?;
                q.write_integer(*fx)?;
                q.write_integer(*fx_loops)?;
            }
            ServerPacket::UpdateUserStats {
                max_hp,
                min_hp,
                max_man,
                min_man,
                max_sta,
                min_sta,
                gld,
                elv,
                elu,
                exp,
            } => {
                q.write_integer(*max_hp)?;
                q.write_integer(*min_hp)?;
                q.write_integer(*max_man)?;
                q.write_integer(*min_man)?;
                q.write_integer(*max_sta)?;
                q.write_integer(*min_sta)?;
                q.write_long(*gld)?;
                q.write_byte(*elv)?;
                q.write_long(*elu)?;
                q.write_long(*exp)?;
            }
            ServerPacket::WorkRequestTarget { skill } => {
                q.write_byte(*skill)?;
            }
            ServerPacket::ChangeInventorySlot {
                slot,
                obj_index,
                name,
                amount,
                equipped,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                sale_price,
                can_use,
            } => {
                q.write_byte(*slot)?;
                q.write_integer(*obj_index)?;
                q.write_ascii_string(name)?;
                q.write_integer(*amount)?;
                q.write_boolean(*equipped)?;
                q.write_integer(*grh_index)?;
                q.write_byte(*obj_type)?;
                q.write_integer(*max_hit)?;
                q.write_integer(*min_hit)?;
                q.write_integer(*def)?;
                q.write_single(*sale_price)?;
                q.write_byte(*can_use)?;
            }
            ServerPacket::ChangeBankSlot {
                slot,
                obj_index,
                name,
                amount,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                valor,
            } => {
                q.write_byte(*slot)?;
                q.write_integer(*obj_index)?;
                q.write_ascii_string(name)?;
                q.write_integer(*amount)?;
                q.write_integer(*grh_index)?;
                q.write_byte(*obj_type)?;
                q.write_integer(*max_hit)?;
                q.write_integer(*min_hit)?;
                q.write_integer(*def)?;
                q.write_long(*valor)?;
            }
            ServerPacket::ChangeSpellSlot {
                slot,
                spell_index,
                name,
            } => {
                q.write_byte(*slot)?;
                q.write_integer(*spell_index)?;
                q.write_ascii_string(name)?;
            }
            ServerPacket::Atributes {
                user_atributos,
                user_atributos2,
                user_atributos3,
                user_atributos4,
                user_atributos5,
            } => {
                q.write_byte(*user_atributos)?;
                q.write_byte(*user_atributos2)?;
                q.write_byte(*user_atributos3)?;
                q.write_byte(*user_atributos4)?;
                q.write_byte(*user_atributos5)?;
            }
            ServerPacket::BlacksmithWeapons { items } => {
                q.write_integer(items.len() as i16)?;
                for it in items {
                    q.write_ascii_string(&it.name)?;
                    q.write_integer(it.ling_h)?;
                    q.write_integer(it.ling_p)?;
                    q.write_integer(it.ling_o)?;
                    q.write_integer(it.index)?;
                }
            }
            ServerPacket::BlacksmithArmors { items } => {
                q.write_integer(items.len() as i16)?;
                for it in items {
                    q.write_ascii_string(&it.name)?;
                    q.write_integer(it.ling_h)?;
                    q.write_integer(it.ling_p)?;
                    q.write_integer(it.ling_o)?;
                    q.write_integer(it.index)?;
                }
            }
            ServerPacket::CarpenterObjects { items } => {
                q.write_integer(items.len() as i16)?;
                for it in items {
                    q.write_ascii_string(&it.name)?;
                    q.write_integer(it.madera)?;
                    q.write_integer(it.index)?;
                }
            }
            ServerPacket::RestOK => {}
            ServerPacket::ErrorMsg { message } => {
                q.write_ascii_string(message)?;
            }
            ServerPacket::Blind => {}
            ServerPacket::Dumb => {}
            ServerPacket::ShowSignal {
                texto,
                grh_secundario,
            } => {
                q.write_ascii_string(texto)?;
                q.write_integer(*grh_secundario)?;
            }
            ServerPacket::ChangeNPCInventorySlot {
                slot,
                name,
                amount,
                price,
                grh_index,
                obj_index,
                obj_type,
                max_hit,
                min_hit,
                def,
            } => {
                q.write_byte(*slot)?;
                q.write_ascii_string(name)?;
                q.write_integer(*amount)?;
                q.write_single(*price)?;
                q.write_integer(*grh_index)?;
                q.write_integer(*obj_index)?;
                q.write_byte(*obj_type)?;
                q.write_integer(*max_hit)?;
                q.write_integer(*min_hit)?;
                q.write_integer(*def)?;
            }
            ServerPacket::ShowGuildFundationForm => {}
            ServerPacket::ParalizeOK => {}
            ServerPacket::ShowUserRequest { details } => {
                q.write_ascii_string(details)?;
            }
            ServerPacket::TradeOK => {}
            ServerPacket::BankOK => {}
            ServerPacket::ChangeUserTradeSlot {
                obj_index,
                name,
                amount,
                grh_index,
                obj_type,
                max_hit,
                min_hit,
                def,
                sale_price,
            } => {
                q.write_integer(*obj_index)?;
                q.write_ascii_string(name)?;
                q.write_long(*amount)?;
                q.write_integer(*grh_index)?;
                q.write_byte(*obj_type)?;
                q.write_integer(*max_hit)?;
                q.write_integer(*min_hit)?;
                q.write_integer(*def)?;
                q.write_long(*sale_price)?;
            }
            ServerPacket::SendNight { night } => {
                q.write_boolean(*night)?;
            }
            ServerPacket::UpdateHungerAndThirst {
                max_agu,
                min_agu,
                max_ham,
                min_ham,
            } => {
                q.write_byte(*max_agu)?;
                q.write_byte(*min_agu)?;
                q.write_byte(*max_ham)?;
                q.write_byte(*min_ham)?;
            }
            ServerPacket::MiniStats {
                ciudadanos_matados,
                renegados_matados,
                republicanos_matados,
                armada_matados,
                caos_matados,
                milicianos_matados,
                usuarios_matados,
                np_cs_muertos,
                clase,
                raza,
                genero,
                skill_pts,
            } => {
                q.write_long(*ciudadanos_matados)?;
                q.write_long(*renegados_matados)?;
                q.write_long(*republicanos_matados)?;
                q.write_long(*armada_matados)?;
                q.write_long(*caos_matados)?;
                q.write_long(*milicianos_matados)?;
                q.write_long(*usuarios_matados)?;
                q.write_integer(*np_cs_muertos)?;
                q.write_byte(*clase)?;
                q.write_byte(*raza)?;
                q.write_byte(*genero)?;
                q.write_integer(*skill_pts)?;
            }
            ServerPacket::AddForumMsg { title, message } => {
                q.write_ascii_string(title)?;
                q.write_ascii_string(message)?;
            }
            ServerPacket::ShowForumForm => {}
            ServerPacket::ShowCorreo => {}
            ServerPacket::SetInvisible {
                char_index,
                invisible,
            } => {
                q.write_integer(*char_index)?;
                q.write_boolean(*invisible)?;
            }
            ServerPacket::MeditateToggle => {}
            ServerPacket::BlindNoMore => {}
            ServerPacket::DumbNoMore => {}
            ServerPacket::SendSkills { skills } => {
                for s in skills {
                    q.write_byte(*s)?;
                }
            }
            ServerPacket::TrainerCreatureList { str } => {
                q.write_ascii_string(str)?;
            }
            ServerPacket::GuildNews {
                guild_news,
                tmp,
                tmp2,
            } => {
                q.write_ascii_string(guild_news)?;
                q.write_ascii_string(tmp)?;
                q.write_ascii_string(tmp2)?;
            }
            ServerPacket::OfferDetails { details } => {
                q.write_ascii_string(details)?;
            }
            ServerPacket::Pong => {}
            ServerPacket::UpdateTagAndStatus {
                char_index,
                is_criminal,
                tag,
            } => {
                q.write_integer(*char_index)?;
                q.write_boolean(*is_criminal)?;
                q.write_ascii_string(tag)?;
            }
            ServerPacket::SpawnList { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::ShowSOSForm { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::ShowMOTDEditionForm { current_motd } => {
                q.write_ascii_string(current_motd)?;
            }
            ServerPacket::ShowGMPanelForm => {}
            ServerPacket::UserNameList { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::AddPJ {
                index,
                name_user,
                head,
                body,
                casco,
                weapon,
                shield,
                nivel,
                asd2,
                clase,
                color,
            } => {
                q.write_byte(*index)?;
                q.write_ascii_string(name_user)?;
                q.write_integer(*head)?;
                q.write_integer(*body)?;
                q.write_byte(*casco)?;
                q.write_byte(*weapon)?;
                q.write_byte(*shield)?;
                q.write_byte(*nivel)?;
                q.write_integer(*asd2)?;
                q.write_byte(*clase)?;
                q.write_byte(*color)?;
            }
            ServerPacket::ShowAccount => {}
            ServerPacket::AlianceProposalsList { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::PeaceProposalsList { tmp } => {
                q.write_ascii_string(tmp)?;
            }
            ServerPacket::CharacterInfo {
                char_name,
                race,
                class,
                gender,
                level,
                gold,
                bank,
                reputation,
                previous_petitions,
                current_guild,
                previous_guilds,
                royal_army,
                caos_legion,
                citicens_killed,
                criminals_killed,
            } => {
                q.write_ascii_string(char_name)?;
                q.write_byte(*race)?;
                q.write_byte(*class)?;
                q.write_byte(*gender)?;
                q.write_byte(*level)?;
                q.write_long(*gold)?;
                q.write_long(*bank)?;
                q.write_long(*reputation)?;
                q.write_ascii_string(previous_petitions)?;
                q.write_ascii_string(current_guild)?;
                q.write_ascii_string(previous_guilds)?;
                q.write_boolean(*royal_army)?;
                q.write_boolean(*caos_legion)?;
                q.write_long(*citicens_killed)?;
                q.write_long(*criminals_killed)?;
            }
            ServerPacket::GuildLeaderInfo {
                tmp,
                tmp2,
                guild_news,
                tmp3,
            } => {
                q.write_ascii_string(tmp)?;
                q.write_ascii_string(tmp2)?;
                q.write_ascii_string(guild_news)?;
                q.write_ascii_string(tmp3)?;
            }
            ServerPacket::GuildDetails {
                guild_name,
                founder,
                foundation_date,
                leader,
                url,
                member_count,
                elections_open,
                alignment,
                enemies_count,
                allies_count,
                antifaction_points,
                temp,
                guild_desc,
            } => {
                q.write_ascii_string(guild_name)?;
                q.write_ascii_string(founder)?;
                q.write_ascii_string(foundation_date)?;
                q.write_ascii_string(leader)?;
                q.write_ascii_string(url)?;
                q.write_integer(*member_count)?;
                q.write_boolean(*elections_open)?;
                q.write_ascii_string(alignment)?;
                q.write_integer(*enemies_count)?;
                q.write_integer(*allies_count)?;
                q.write_ascii_string(antifaction_points)?;
                q.write_ascii_string(temp)?;
                q.write_ascii_string(guild_desc)?;
            }
            ServerPacket::Fuerza { user_atributos } => {
                q.write_byte(*user_atributos)?;
            }
            ServerPacket::Agilidad { user_atributos } => {
                q.write_byte(*user_atributos)?;
            }
            ServerPacket::ParticleCreate { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ServerPacket::CharParticleCreate {
                particle,
                char_index,
            } => {
                q.write_integer(*particle)?;
                q.write_integer(*char_index)?;
            }
            ServerPacket::CharParticleCreateAlt {
                particle,
                life,
                char_index,
            } => {
                q.write_integer(*particle)?;
                q.write_integer(*life)?;
                q.write_integer(*char_index)?;
            }
            ServerPacket::DestParticle { x, y, particle } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
                q.write_integer(*particle)?;
            }
            ServerPacket::DestCharParticle {
                particle,
                char_index,
            } => {
                q.write_integer(*particle)?;
                q.write_integer(*char_index)?;
            }
        }
        Ok(())
    }

    /// Decodifica con el formato de la **primera** variante de cada ID (cliente falso).
    pub fn decode(r: &mut Reader<'_>) -> QResult<Option<ServerPacket>> {
        let id = r.byte()?;
        Ok(Some(match id {
            0 => ServerPacket::Logged,
            1 => ServerPacket::RemoveDialogs,
            2 => {
                let char_index = r.integer()?;
                ServerPacket::RemoveCharDialog { char_index }
            }
            3 => ServerPacket::NavigateToggle,
            4 => ServerPacket::EquitateToggle,
            5 => ServerPacket::Disconnect,
            6 => ServerPacket::CommerceEnd,
            7 => ServerPacket::BankEnd,
            8 => ServerPacket::CommerceInit,
            9 => ServerPacket::BankInit,
            10 => ServerPacket::UserCommerceInit,
            11 => ServerPacket::UserCommerceEnd,
            12 => ServerPacket::ShowBlacksmithForm,
            13 => ServerPacket::ShowCarpenterForm,
            14 => ServerPacket::NPCSwing,
            15 => ServerPacket::NPCKillUser,
            16 => ServerPacket::BlockedWithShieldUser,
            17 => ServerPacket::BlockedWithShieldOther,
            18 => ServerPacket::UserSwing,
            19 => ServerPacket::UpdateNeeded,
            20 => ServerPacket::SafeModeOn,
            21 => ServerPacket::SafeModeOff,
            22 => ServerPacket::ResuscitationSafeOn,
            23 => ServerPacket::ResuscitationSafeOff,
            24 => ServerPacket::NobilityLost,
            25 => ServerPacket::CantUseWhileMeditating,
            26 => {
                let min_sta = r.integer()?;
                ServerPacket::UpdateSta { min_sta }
            }
            27 => {
                let min_man = r.integer()?;
                ServerPacket::UpdateMana { min_man }
            }
            28 => {
                let min_hp = r.integer()?;
                ServerPacket::UpdateHP { min_hp }
            }
            29 => {
                let gld = r.long()?;
                ServerPacket::UpdateGold { gld }
            }
            30 => {
                let exp = r.long()?;
                ServerPacket::UpdateExp { exp }
            }
            31 => {
                let map = r.integer()?;
                let version = r.integer()?;
                let map_name = r.string()?;
                ServerPacket::ChangeMap {
                    map,
                    version,
                    map_name,
                }
            }
            32 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::PosUpdate { x, y }
            }
            33 => {
                let target = r.byte()?;
                let damage = r.integer()?;
                ServerPacket::NPCHitUser { target, damage }
            }
            34 => {
                let damage = r.long()?;
                ServerPacket::UserHitNPC { damage }
            }
            35 => {
                let char_index = r.integer()?;
                ServerPacket::UserAttackedSwing { char_index }
            }
            36 => {
                let attacker_char = r.integer()?;
                let target = r.byte()?;
                let damage = r.integer()?;
                ServerPacket::UserHittedByUser {
                    attacker_char,
                    target,
                    damage,
                }
            }
            37 => {
                let attacked_char = r.integer()?;
                let target = r.byte()?;
                let damage = r.integer()?;
                ServerPacket::UserHittedUser {
                    attacked_char,
                    target,
                    damage,
                }
            }
            38 => {
                let chat = r.string()?;
                let char_index = r.integer()?;
                let red = r.byte()?;
                let green = r.byte()?;
                let blue = r.byte()?;
                ServerPacket::ChatOverHead {
                    chat,
                    char_index,
                    red,
                    green,
                    blue,
                }
            }
            39 => {
                let chat = r.string()?;
                let console = r.byte()?;
                let font_index = r.byte()?;
                ServerPacket::ConsoleMsg {
                    chat,
                    console,
                    font_index,
                }
            }
            40 => {
                let chat = r.string()?;
                ServerPacket::GuildChat { chat }
            }
            41 => {
                let message = r.string()?;
                ServerPacket::ShowMessageBox { message }
            }
            42 => {
                let user_index = r.integer()?;
                ServerPacket::UserIndexInServer { user_index }
            }
            43 => {
                let char_index = r.integer()?;
                ServerPacket::UserCharIndexInServer { char_index }
            }
            44 => {
                let char_index = r.integer()?;
                let body = r.integer()?;
                let head = r.integer()?;
                let heading = r.byte()?;
                let x = r.byte()?;
                let y = r.byte()?;
                let weapon = r.integer()?;
                let shield = r.integer()?;
                let helmet = r.integer()?;
                let fx = r.integer()?;
                let fx_loops = r.integer()?;
                let name = r.string()?;
                let criminal = r.byte()?;
                let privileges = r.byte()?;
                ServerPacket::CharacterCreate {
                    char_index,
                    body,
                    head,
                    heading,
                    x,
                    y,
                    weapon,
                    shield,
                    helmet,
                    fx,
                    fx_loops,
                    name,
                    criminal,
                    privileges,
                }
            }
            45 => {
                let char_index = r.integer()?;
                ServerPacket::CharacterRemove { char_index }
            }
            46 => {
                let char_index = r.integer()?;
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::CharacterMove { char_index, x, y }
            }
            47 => {
                let direccion = r.byte()?;
                ServerPacket::ForceCharMove { direccion }
            }
            48 => {
                let char_index = r.integer()?;
                let body = r.integer()?;
                let head = r.integer()?;
                let heading = r.byte()?;
                let weapon = r.integer()?;
                let shield = r.integer()?;
                let helmet = r.integer()?;
                let fx = r.integer()?;
                let fx_loops = r.integer()?;
                ServerPacket::CharacterChange {
                    char_index,
                    body,
                    head,
                    heading,
                    weapon,
                    shield,
                    helmet,
                    fx,
                    fx_loops,
                }
            }
            49 => {
                let char_index = r.integer()?;
                let priv_ = r.integer()?;
                ServerPacket::CharStatus { char_index, priv_ }
            }
            50 => {
                let x = r.byte()?;
                let y = r.byte()?;
                let grh_index = r.integer()?;
                let name = r.string()?;
                ServerPacket::ObjectCreate {
                    x,
                    y,
                    grh_index,
                    name,
                }
            }
            51 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::ObjectDelete { x, y }
            }
            52 => {
                let x = r.byte()?;
                let y = r.byte()?;
                let blocked = r.boolean()?;
                ServerPacket::BlockPosition { x, y, blocked }
            }
            53 => {
                let midi = r.byte()?;
                let loops = r.integer()?;
                ServerPacket::PlayMidi { midi, loops }
            }
            54 => {
                let wave = r.byte()?;
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::PlayWave { wave, x, y }
            }
            55 => {
                let tmp = r.string()?;
                ServerPacket::GuildList { tmp }
            }
            56 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::AreaChanged { x, y }
            }
            57 => ServerPacket::PauseToggle,
            58 => ServerPacket::RainToggle,
            59 => {
                let char_index = r.integer()?;
                let fx = r.integer()?;
                let fx_loops = r.integer()?;
                ServerPacket::CreateFX {
                    char_index,
                    fx,
                    fx_loops,
                }
            }
            60 => {
                let max_hp = r.integer()?;
                let min_hp = r.integer()?;
                let max_man = r.integer()?;
                let min_man = r.integer()?;
                let max_sta = r.integer()?;
                let min_sta = r.integer()?;
                let gld = r.long()?;
                let elv = r.byte()?;
                let elu = r.long()?;
                let exp = r.long()?;
                ServerPacket::UpdateUserStats {
                    max_hp,
                    min_hp,
                    max_man,
                    min_man,
                    max_sta,
                    min_sta,
                    gld,
                    elv,
                    elu,
                    exp,
                }
            }
            61 => {
                let skill = r.byte()?;
                ServerPacket::WorkRequestTarget { skill }
            }
            62 => {
                let slot = r.byte()?;
                let obj_index = r.integer()?;
                let name = r.string()?;
                let amount = r.integer()?;
                let equipped = r.boolean()?;
                let grh_index = r.integer()?;
                let obj_type = r.byte()?;
                let max_hit = r.integer()?;
                let min_hit = r.integer()?;
                let def = r.integer()?;
                let sale_price = r.single()?;
                let can_use = r.byte()?;
                ServerPacket::ChangeInventorySlot {
                    slot,
                    obj_index,
                    name,
                    amount,
                    equipped,
                    grh_index,
                    obj_type,
                    max_hit,
                    min_hit,
                    def,
                    sale_price,
                    can_use,
                }
            }
            63 => {
                let slot = r.byte()?;
                let obj_index = r.integer()?;
                let name = r.string()?;
                let amount = r.integer()?;
                let grh_index = r.integer()?;
                let obj_type = r.byte()?;
                let max_hit = r.integer()?;
                let min_hit = r.integer()?;
                let def = r.integer()?;
                let valor = r.long()?;
                ServerPacket::ChangeBankSlot {
                    slot,
                    obj_index,
                    name,
                    amount,
                    grh_index,
                    obj_type,
                    max_hit,
                    min_hit,
                    def,
                    valor,
                }
            }
            64 => {
                let slot = r.byte()?;
                let spell_index = r.integer()?;
                let name = r.string()?;
                ServerPacket::ChangeSpellSlot {
                    slot,
                    spell_index,
                    name,
                }
            }
            65 => {
                let user_atributos = r.byte()?;
                let user_atributos2 = r.byte()?;
                let user_atributos3 = r.byte()?;
                let user_atributos4 = r.byte()?;
                let user_atributos5 = r.byte()?;
                ServerPacket::Atributes {
                    user_atributos,
                    user_atributos2,
                    user_atributos3,
                    user_atributos4,
                    user_atributos5,
                }
            }
            66 => {
                let n = r.integer()?;
                let mut items = Vec::new();
                for _ in 0..n.max(0) {
                    items.push(SmithItem {
                        name: r.string()?,
                        ling_h: r.integer()?,
                        ling_p: r.integer()?,
                        ling_o: r.integer()?,
                        index: r.integer()?,
                    });
                }
                ServerPacket::BlacksmithWeapons { items }
            }
            67 => {
                let n = r.integer()?;
                let mut items = Vec::new();
                for _ in 0..n.max(0) {
                    items.push(SmithItem {
                        name: r.string()?,
                        ling_h: r.integer()?,
                        ling_p: r.integer()?,
                        ling_o: r.integer()?,
                        index: r.integer()?,
                    });
                }
                ServerPacket::BlacksmithArmors { items }
            }
            68 => {
                let n = r.integer()?;
                let mut items = Vec::new();
                for _ in 0..n.max(0) {
                    items.push(CarpItem {
                        name: r.string()?,
                        madera: r.integer()?,
                        index: r.integer()?,
                    });
                }
                ServerPacket::CarpenterObjects { items }
            }
            69 => ServerPacket::RestOK,
            70 => {
                let message = r.string()?;
                ServerPacket::ErrorMsg { message }
            }
            71 => ServerPacket::Blind,
            72 => ServerPacket::Dumb,
            73 => {
                let texto = r.string()?;
                let grh_secundario = r.integer()?;
                ServerPacket::ShowSignal {
                    texto,
                    grh_secundario,
                }
            }
            74 => {
                let slot = r.byte()?;
                let name = r.string()?;
                let amount = r.integer()?;
                let price = r.single()?;
                let grh_index = r.integer()?;
                let obj_index = r.integer()?;
                let obj_type = r.byte()?;
                let max_hit = r.integer()?;
                let min_hit = r.integer()?;
                let def = r.integer()?;
                ServerPacket::ChangeNPCInventorySlot {
                    slot,
                    name,
                    amount,
                    price,
                    grh_index,
                    obj_index,
                    obj_type,
                    max_hit,
                    min_hit,
                    def,
                }
            }
            75 => ServerPacket::ShowGuildFundationForm,
            76 => ServerPacket::ParalizeOK,
            77 => {
                let details = r.string()?;
                ServerPacket::ShowUserRequest { details }
            }
            78 => ServerPacket::TradeOK,
            79 => ServerPacket::BankOK,
            80 => {
                let obj_index = r.integer()?;
                let name = r.string()?;
                let amount = r.long()?;
                let grh_index = r.integer()?;
                let obj_type = r.byte()?;
                let max_hit = r.integer()?;
                let min_hit = r.integer()?;
                let def = r.integer()?;
                let sale_price = r.long()?;
                ServerPacket::ChangeUserTradeSlot {
                    obj_index,
                    name,
                    amount,
                    grh_index,
                    obj_type,
                    max_hit,
                    min_hit,
                    def,
                    sale_price,
                }
            }
            81 => {
                let night = r.boolean()?;
                ServerPacket::SendNight { night }
            }
            82 => {
                let max_agu = r.byte()?;
                let min_agu = r.byte()?;
                let max_ham = r.byte()?;
                let min_ham = r.byte()?;
                ServerPacket::UpdateHungerAndThirst {
                    max_agu,
                    min_agu,
                    max_ham,
                    min_ham,
                }
            }
            83 => {
                let ciudadanos_matados = r.long()?;
                let renegados_matados = r.long()?;
                let republicanos_matados = r.long()?;
                let armada_matados = r.long()?;
                let caos_matados = r.long()?;
                let milicianos_matados = r.long()?;
                let usuarios_matados = r.long()?;
                let np_cs_muertos = r.integer()?;
                let clase = r.byte()?;
                let raza = r.byte()?;
                let genero = r.byte()?;
                let skill_pts = r.integer()?;
                ServerPacket::MiniStats {
                    ciudadanos_matados,
                    renegados_matados,
                    republicanos_matados,
                    armada_matados,
                    caos_matados,
                    milicianos_matados,
                    usuarios_matados,
                    np_cs_muertos,
                    clase,
                    raza,
                    genero,
                    skill_pts,
                }
            }
            84 => {
                let title = r.string()?;
                let message = r.string()?;
                ServerPacket::AddForumMsg { title, message }
            }
            85 => ServerPacket::ShowForumForm,
            86 => ServerPacket::ShowCorreo,
            87 => {
                let char_index = r.integer()?;
                let invisible = r.boolean()?;
                ServerPacket::SetInvisible {
                    char_index,
                    invisible,
                }
            }
            88 => ServerPacket::MeditateToggle,
            89 => ServerPacket::BlindNoMore,
            90 => ServerPacket::DumbNoMore,
            91 => {
                let mut skills = [0u8; 27];
                for s in skills.iter_mut() {
                    *s = r.byte()?;
                }
                ServerPacket::SendSkills { skills }
            }
            92 => {
                let str = r.string()?;
                ServerPacket::TrainerCreatureList { str }
            }
            93 => {
                let guild_news = r.string()?;
                let tmp = r.string()?;
                let tmp2 = r.string()?;
                ServerPacket::GuildNews {
                    guild_news,
                    tmp,
                    tmp2,
                }
            }
            94 => {
                let details = r.string()?;
                ServerPacket::OfferDetails { details }
            }
            95 => ServerPacket::Pong,
            96 => {
                let char_index = r.integer()?;
                let is_criminal = r.boolean()?;
                let tag = r.string()?;
                ServerPacket::UpdateTagAndStatus {
                    char_index,
                    is_criminal,
                    tag,
                }
            }
            97 => {
                let tmp = r.string()?;
                ServerPacket::SpawnList { tmp }
            }
            98 => {
                let tmp = r.string()?;
                ServerPacket::ShowSOSForm { tmp }
            }
            99 => {
                let current_motd = r.string()?;
                ServerPacket::ShowMOTDEditionForm { current_motd }
            }
            100 => ServerPacket::ShowGMPanelForm,
            101 => {
                let tmp = r.string()?;
                ServerPacket::UserNameList { tmp }
            }
            102 => {
                let index = r.byte()?;
                let name_user = r.string()?;
                let head = r.integer()?;
                let body = r.integer()?;
                let casco = r.byte()?;
                let weapon = r.byte()?;
                let shield = r.byte()?;
                let nivel = r.byte()?;
                let asd2 = r.integer()?;
                let clase = r.byte()?;
                let color = r.byte()?;
                ServerPacket::AddPJ {
                    index,
                    name_user,
                    head,
                    body,
                    casco,
                    weapon,
                    shield,
                    nivel,
                    asd2,
                    clase,
                    color,
                }
            }
            103 => ServerPacket::ShowAccount,
            104 => {
                let tmp = r.string()?;
                ServerPacket::AlianceProposalsList { tmp }
            }
            105 => {
                let tmp = r.string()?;
                ServerPacket::PeaceProposalsList { tmp }
            }
            106 => {
                let char_name = r.string()?;
                let race = r.byte()?;
                let class = r.byte()?;
                let gender = r.byte()?;
                let level = r.byte()?;
                let gold = r.long()?;
                let bank = r.long()?;
                let reputation = r.long()?;
                let previous_petitions = r.string()?;
                let current_guild = r.string()?;
                let previous_guilds = r.string()?;
                let royal_army = r.boolean()?;
                let caos_legion = r.boolean()?;
                let citicens_killed = r.long()?;
                let criminals_killed = r.long()?;
                ServerPacket::CharacterInfo {
                    char_name,
                    race,
                    class,
                    gender,
                    level,
                    gold,
                    bank,
                    reputation,
                    previous_petitions,
                    current_guild,
                    previous_guilds,
                    royal_army,
                    caos_legion,
                    citicens_killed,
                    criminals_killed,
                }
            }
            107 => {
                let tmp = r.string()?;
                let tmp2 = r.string()?;
                let guild_news = r.string()?;
                let tmp3 = r.string()?;
                ServerPacket::GuildLeaderInfo {
                    tmp,
                    tmp2,
                    guild_news,
                    tmp3,
                }
            }
            108 => {
                let guild_name = r.string()?;
                let founder = r.string()?;
                let foundation_date = r.string()?;
                let leader = r.string()?;
                let url = r.string()?;
                let member_count = r.integer()?;
                let elections_open = r.boolean()?;
                let alignment = r.string()?;
                let enemies_count = r.integer()?;
                let allies_count = r.integer()?;
                let antifaction_points = r.string()?;
                let temp = r.string()?;
                let guild_desc = r.string()?;
                ServerPacket::GuildDetails {
                    guild_name,
                    founder,
                    foundation_date,
                    leader,
                    url,
                    member_count,
                    elections_open,
                    alignment,
                    enemies_count,
                    allies_count,
                    antifaction_points,
                    temp,
                    guild_desc,
                }
            }
            109 => {
                let user_atributos = r.byte()?;
                ServerPacket::Fuerza { user_atributos }
            }
            110 => {
                let user_atributos = r.byte()?;
                ServerPacket::Agilidad { user_atributos }
            }
            111 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ServerPacket::ParticleCreate { x, y }
            }
            112 => {
                let particle = r.integer()?;
                let char_index = r.integer()?;
                ServerPacket::CharParticleCreate {
                    particle,
                    char_index,
                }
            }
            113 => {
                let x = r.byte()?;
                let y = r.byte()?;
                let particle = r.integer()?;
                ServerPacket::DestParticle { x, y, particle }
            }
            114 => {
                let particle = r.integer()?;
                let char_index = r.integer()?;
                ServerPacket::DestCharParticle {
                    particle,
                    char_index,
                }
            }
            _ => return Ok(None),
        }))
    }
}
